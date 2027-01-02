#![windows_subsystem = "windows"]
use desktop_todo_maintenance::{apply, elevation, lifecycle, native, paths::Paths, probation, Error, ErrorKind, Result};
fn run() -> Result<()> {
    // Per-user product: an elevated helper targets the wrong profile/HKCU
    // under over-the-shoulder elevation and needs elevation for nothing.
    // Refused before any gate, receipt, filesystem, or registry side effect.
    elevation::refuse_elevated_execution()?;
    let paths = Paths::resolve()?;
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.as_slice() {
        [mode] if mode == "--uninstall" => {
            #[cfg(feature = "qa")]
            if std::env::var("DTW_MAINTENANCE_QA_ID").is_ok() {
                // QA interception of the production --uninstall entry point,
                // keeping the same runner handoff: this image must exit before
                // anything deletes the installed helper.
                if native::runner_handoff(&paths)? {
                    return Ok(());
                }
                // Running as the session runner now. With a data choice set,
                // the real uninstall transaction runs unattended (consent
                // replaced by the explicit env choice); without one, the
                // handoff probe stops before any deletion.
                return match std::env::var("DTW_MAINTENANCE_QA_UNINSTALL_DATA")
                    .as_deref()
                {
                    Ok("keep") => {
                        qa_unattended_uninstall(&paths, lifecycle::DataMode::KeepUserData)
                    }
                    Ok("remove") => {
                        qa_unattended_uninstall(&paths, lifecycle::DataMode::RemoveUserData)
                    }
                    _ => qa_handoff_probe(&paths),
                };
            }
            native::uninstall(&paths)
        }
        [mode] if mode == "--install" => install(&paths, true),
        [mode, flag] if mode == "--install" && flag == "--no-start-menu-shortcut" => install(&paths, false),
        // The frozen update transaction (Phase 2D-A/2D-B): strict frozen
        // argument form only — `--update --session-id <UUID>
        // --expected-manifest-sha256 <64 hex>`. The installed helper binds
        // the live caller, validates everything independently, journals the
        // handoff intent, transitions the receipt to `Updating`, then
        // delegates to a verified session runner which performs the
        // backup/replace transaction and continues through the probation
        // launch, HealthAck acceptance and the commit/rollback decision.
        [mode, flag1, session_id, flag2, digest]
            if mode == "--update"
                && flag1 == "--session-id"
                && flag2 == "--expected-manifest-sha256" =>
        {
            apply::update_entry(&paths, session_id, digest)?;
            Ok(())
        }
        // The frozen recovery entrypoint (Phase 2D-B, executed): classify
        // the interrupted transaction from the receipt, the durable journal
        // and the actual files, then perform exactly the frozen-safe action
        // the classification names — resume apply/probation, observe
        // probation, resume commit or rollback, finalize a terminal receipt,
        // bounded cleanup, or mark `recovery-required` on inconsistency.
        // Ambiguous evidence is never guessed through.
        [mode, flag, session_id] if mode == "--recover" && flag == "--session-id" => {
            if apply::delegate_recovery(&paths, session_id)? {
                return Ok(());
            }
            let report = probation::recover_and_execute(&paths, session_id)?;
            native::message(&report, false);
            Ok(())
        }
        #[cfg(feature = "qa")]
        [mode, choice] if mode == "--qa-uninstall" && std::env::var("DTW_MAINTENANCE_QA_ID").is_ok() => {
            let data = match choice.as_str() { "keep" => lifecycle::DataMode::KeepUserData, "remove" => lifecycle::DataMode::RemoveUserData, _ => return Err(Error::new(ErrorKind::InvalidInstallation, "QA data choice must be keep/remove")) };
            let _gate = desktop_todo_maintenance::lock::Gate::acquire(&paths)?;
            lifecycle::uninstall_locked(&paths, data)?; Ok(())
        }
        _ => Err(Error::new(ErrorKind::InvalidInstallation, "Supported modes: --install [--no-start-menu-shortcut], --uninstall, --update --session-id <UUID> --expected-manifest-sha256 <64 hex>, --recover --session-id <UUID>.")),
    }
}

/// QA-only uninstall handoff seam: proves the chain "helper received --uninstall,
/// gate acquired, the running app's shared lease is released" and stops before
/// any deletion.
#[cfg(feature = "qa")]
fn qa_handoff_probe(paths: &Paths) -> Result<()> {
    let _gate = desktop_todo_maintenance::lock::Gate::acquire(paths)?;
    // The quitting app may still hold the shared lease for a moment; the real
    // uninstall flow retries the same way.
    let mut lease = None;
    for _ in 0..40 {
        match desktop_todo_maintenance::lock::exclusive_app(paths) {
            Ok(acquired) => {
                lease = Some(acquired);
                break;
            }
            Err(_) => std::thread::sleep(std::time::Duration::from_millis(250)),
        }
    }
    let Some(_lease) = lease else {
        return Err(Error::new(
            ErrorKind::MainProcessStillRunning,
            "qa handoff: the app lease never released",
        ));
    };
    desktop_todo_maintenance::paths::atomic_write(
        &paths.state().join("qa-handoff-marker.txt"),
        b"gate + exclusive lease acquired; no deletion performed\n",
    )?;
    Ok(())
}

/// QA-only unattended uninstall: the real `uninstall_locked` transaction with
/// the native consent UI replaced by the explicit env data choice. Waits for
/// the quitting app to release its lease exactly like the native retry loop.
#[cfg(feature = "qa")]
fn qa_unattended_uninstall(paths: &Paths, data: lifecycle::DataMode) -> Result<()> {
    let _gate = desktop_todo_maintenance::lock::Gate::acquire(paths)?;
    let mut ready = Err(Error::new(
        ErrorKind::MainProcessStillRunning,
        "qa uninstall: the app lease never released",
    ));
    for _ in 0..120 {
        ready = desktop_todo_maintenance::lock::exclusive_app(paths)
            .and_then(|_lease| lifecycle::require_no_legacy_processes(paths));
        if ready.is_ok() {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(250));
    }
    ready?;
    // The transaction is idempotent and resumable. Without the native consent
    // dialog's natural delay, a real-time protection service can hold the
    // freshly exited helper image for a moment; wait for it and resume rather
    // than leaving the transaction half-done in the sandbox.
    let mut outcome = lifecycle::uninstall_locked(paths, data);
    for _ in 0..10 {
        if outcome.is_ok() {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(500));
        outcome = lifecycle::uninstall_locked(paths, data);
    }
    outcome?;
    desktop_todo_maintenance::paths::atomic_write(
        &paths.state().join("qa-uninstall-complete.txt"),
        format!("unattended uninstall completed: {data:?}\n").as_bytes(),
    )?;
    Ok(())
}
fn install(paths: &Paths, shortcut: bool) -> Result<()> {
    let executable = std::env::current_exe()?;
    let source = executable
        .parent()
        .ok_or_else(|| Error::new(ErrorKind::UnsafePath, "No package directory"))?;
    lifecycle::install(paths, source, shortcut)?;
    Ok(())
}
fn main() {
    if let Err(error) = run() {
        #[cfg(feature = "qa")]
        if std::env::var("DTW_MAINTENANCE_QA_ID").is_ok() {
            eprintln!("{error}");
            std::process::exit(1);
        }
        native::message(&format!("{error}\n\nIf cleanup was interrupted, run the maintenance helper from the original trusted package again. Local recovery logs are under the app's maintenance directory."), true);
        std::process::exit(1);
    }
}
