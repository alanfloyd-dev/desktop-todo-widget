# desktop-todo-widget v1.3.0 (unreleased engineering draft)

This section prepares the source tree for the future `v1.3.0-rc1` candidate. It is not a release announcement. The candidate still requires an authorized clean build, production signing, and qualification before publication.

## Highlights

- **Componentized dashboard.** Todo, Review, Weather, and Shortcuts use extracted modules and controllers behind the existing shared serial queue. The module registry, layout spans, and collapse behavior preserve the current dashboard.
- **Decomposed Settings.** About, Appearance, General, Modules, and Weather sections keep their existing settings and behavior in focused panels.
- **Optional GitHub widget.** Public followers/stars, authored issue and pull-request totals, and today's public commits are available only after the user configures a username and enables the hidden-by-default module. Requests are unauthenticated, bounded, cached, and rate-limit aware. GitHub configuration and cache data are additive and rollback-safe for the reviewed v1.2.x runtime.
- **Stronger maintenance recovery.** Recovery delegates to an independently verified runner, the maintenance gate remains held through settlement, Helper replacement uses a bounded conflict ladder, and installation receipts are fully validated before handoff.
- **Clearer failure reporting.** Install failures render inside the retained update offer. Maintenance contention diagnostics distinguish gate acquisition, application-lease acquisition, and legacy-process detection while preserving available native error detail.
- **Provider ordering correction.** Gitee enumeration explicitly requests newest-first order so the bounded scan remains useful as release history grows. Trust roots and verification are unchanged.
- **Data compatibility.** v1.3 cache migrations are additive (`CREATE TABLE IF NOT EXISTS`); existing tasks, categories, quick links, weather data, and settings remain in place. The reviewed v1.2.2 runtime can reopen the resulting schema and preserves unknown v1.3 settings members through its flattened settings model.

## Updating

The exact production v1.2.x updater admits only reviewed same-minor patch hops and its v1.2.2 source also compiles the reviewed v1.2.x→v1.3.y bridge. The production v1.3.0 source admits only same-minor patch hops; it does not inherit a 1.2.x→1.3.x exception or authorize future minor-version hops. Prerelease visibility and migration from legacy updates are covered by the qualification strategy and operator policy; no prerelease discovery is enabled in default production builds.

---

# desktop-todo-widget v1.2.1

Usability and updater-surface release: the first release with an in-app "Check for updates" entry, built on the signed update chain that shipped in v1.2.0.

## Highlights

- **Check for updates, in the app.** Settings gains an "Updates" section: it shows the installed version, checks the release providers for a newer version, and — when one exists — offers to download and install it. The download is verified against the signed manifest and staged through the same maintenance helper and transaction machinery v1.2.0 introduced; the app restarts through the helper to apply the update. The live controls exist only on a managed production install; in development builds and the browser preview the section stays visible but inert (disabled controls, never reaching the update backend).
- **Weather refresh.** The weather card on the main surface has a small refresh button in its top-right corner that re-fetches the current conditions immediately. A failed refresh keeps the previous data on the card.
- **Security maintenance.** Frontend dependencies were updated to resolve known vulnerabilities; no behavior change is intended from them.
- **Nothing else changes visually.** Rendering, modes, and features are otherwise unchanged.

## Updating to v1.2.1

v1.2.0 shipped the update engine but no in-app check/download surface, so an installed v1.2.0 cannot update itself to v1.2.1: download the ZIP from GitHub or Gitee, verify the published `.sha256` if you wish, and run `install.ps1` — the same manual trusted install used for v1.2.0. Your managed installation, tasks, and settings are preserved; a v1.1.x copy is adopted the same way. From v1.2.1 on, future same-series updates can be checked and installed from inside the app.

## Compatibility

- Windows 11 is currently validated. Windows 10 compatibility is not yet formally validated.
- WebView2 Runtime is required.
- Known environment note (non-blocking, unchanged from v1.2.0): in VMware Windows environments, Desktop-mode transparency may adjust only the material's darkness; Normal and Floating modes are unaffected.

## Data and privacy

- Everything stays local: no account, no sync, and no intentional upload. Weather is the only remote call, and only for a location you configure.
- Install, update, and uninstall need no administrator privileges and do not modify machine-wide settings.
- Uninstalling preserves your data unless you explicitly ask for it to be removed.

---

# desktop-todo-widget v1.2.0

The self-maintenance release: a signed update chain, a native maintenance helper, and a managed per-user install — with your data kept local and intact.

## Highlights

- **Signed update foundation.** Updates are authenticated end to end: release manifests are Ed25519-signed over their exact bytes against a compiled production trust root embedded in both executables, and every downloaded package is hash- and signature-verified before anything is staged or replaced.
- **Native maintenance helper.** A small offline helper (`desktop-todo-maintenance.exe`) owns installation, update, rollback, crash recovery, and uninstall as transactions — durable journals, backups, and automatic rollback if a replacement fails its post-launch health check. Ordinary app launches never mutate the installation.
- **Managed per-user install.** The optional install now records a receipt, registers in Windows Installed apps, reconciles the Start Menu shortcut, and can be uninstalled from the app's Settings or from Windows Settings — always per-user, never requiring administrator rights, and keeping your data unless you explicitly ask for removal.
- **v1.1.x adoption.** Installing v1.2.0 over an existing v1.1.x portable or script-installed copy adopts it as a managed install; tasks, settings, profiles, Quick Links, and history are preserved.
- **Nothing else changes visually.** Rendering, modes, and features are unchanged from v1.1.0; this release is about how the app is installed and maintained.

## Updating to v1.2.0

v1.1.0 predates the updater, so this first managed release is reached by a manual trusted install: download the ZIP from GitHub or Gitee, verify the published `.sha256` if you wish, and run `install.ps1` (or run the executable portably). The in-app updater interface is planned for a later release; the update engine itself ships in v1.2.0.

## Compatibility

- Windows 11 is currently validated. Windows 10 compatibility is not yet formally validated.
- WebView2 Runtime is required.
- Known environment note (non-blocking): in VMware Windows environments, Desktop-mode transparency may adjust only the material's darkness; Normal and Floating modes are unaffected.

## Data and privacy

- Everything stays local: no account, no sync, and no intentional upload. Weather is the only remote call, and only for a location you configure.
- Install, update, and uninstall need no administrator privileges and do not modify machine-wide settings.
- Uninstalling preserves your data unless you explicitly ask for it to be removed.

---

# desktop-todo-widget v1.1.0

Rendering architecture simplification and stability release.

### Highlights

- **Standard-only rendering architecture.** The widget now has a single windowed WebView2 backend. The experimental **Enhanced** backend (composition-hosted WebView2 with Native Acrylic/HostBackdrop) has been retired. It served one visual effect at the cost of a custom composition host, an accessibility trade-off, and heavy Windows environment sensitivity.
- **No more Windows App SDK runtime.** The self-contained runtime payload is gone from the build, the install directory, and the installer. The app needs only the WebView2 Runtime that is already part of Windows.
- **Upstream Wry restored.** The vendored, patched Wry copy was removed; the build uses the stock crates.io release again.
- **Leaner installs.** A fresh install places the executable (and optional documentation) only. Installs upgraded from v1.0.1 may keep the old runtime files until uninstall; the uninstaller recognizes and removes them.
- **Automatic settings migration.** Profiles saved with the Enhanced backend load normally, run on Standard, and are rewritten to the Standard value on first launch. No action is required, and nothing else in your profile changes.
- **Consistent product surface.** Mode names no longer carry material annotations (Sidebar / Floating / Desktop), the Settings gear in the expanded footer now sits next to your profile identity, and Glass, Solid, Gradient, Image, and Wallpaper remain the background options. All modes render their materials through the same CSS layers over a transparent window.
- **Clearer contribution boundaries.** The Windows native layer is documented as frozen-by-default, and the bilingual contribution guide now covers backend policy, testing expectations, repository hygiene, and AI-assisted work.

The net effect is reduced maintenance surface and fewer environment dependencies — this release does not claim performance changes.

### Compatibility

- Windows 11 is currently validated. Windows 10 compatibility is not yet formally validated.
- WebView2 Runtime is required.
- Desktop uses the documented translucent Graphite material instead of Glass; window backdrop effects need top-level HWND semantics and Desktop is hosted as a Shell child.

### Data and privacy

- Everything stays local: no account, no sync, and no intentional upload. Weather is the only remote call, and only for a location you configure.
- The install scripts need no administrator privileges and do not modify system-wide settings.
- Uninstalling preserves your data unless you explicitly ask for it to be removed.
