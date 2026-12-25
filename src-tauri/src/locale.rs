//! Product UI language resolution.
//!
//! Supports four user choices — System, English, Simplified Chinese, and
//! Traditional Chinese — and deliberately does not implement a general locale
//! framework: no region fallback chains, no per-region variants.
//!
//! The persisted choice lives in `ProductSettings.language`; the concrete
//! language is derived from that choice plus the operating system locale. The
//! same derivation is used for the native menus here and, through
//! `ProductViewState.systemLocale`, by the frontend, so both surfaces agree.

use serde::{Deserialize, Serialize};

/// The user's persisted language preference.
///
/// The serialized names are the BCP-47-shaped tags the frontend persists and
/// renders (`system`, `en`, `zh-Hans`, `zh-Hant`), so the settings document has
/// one spelling
/// for each language instead of a Rust-side and a JavaScript-side variant.
#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Eq, Serialize)]
pub enum Language {
    /// Follow the operating system locale. This is the v1 default.
    #[default]
    #[serde(rename = "system")]
    System,
    /// Force English regardless of the system locale.
    #[serde(rename = "en")]
    English,
    /// Force Simplified Chinese regardless of the system locale.
    #[serde(rename = "zh-Hans")]
    SimplifiedChinese,
    /// Force Traditional Chinese regardless of the system locale.
    #[serde(rename = "zh-Hant")]
    TraditionalChinese,
}

/// A concrete language the UI can be rendered in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ActiveLanguage {
    English,
    SimplifiedChinese,
    TraditionalChinese,
}

impl Language {
    /// Resolves the concrete UI language for this preference.
    pub fn resolve(self, system_locale: &str) -> ActiveLanguage {
        match self {
            Self::English => ActiveLanguage::English,
            Self::SimplifiedChinese => ActiveLanguage::SimplifiedChinese,
            Self::TraditionalChinese => ActiveLanguage::TraditionalChinese,
            Self::System => {
                if is_simplified_chinese_locale(system_locale) {
                    ActiveLanguage::SimplifiedChinese
                } else if is_traditional_chinese_locale(system_locale) {
                    ActiveLanguage::TraditionalChinese
                } else {
                    ActiveLanguage::English
                }
            }
        }
    }
}

/// True when a BCP-47 tag names a Simplified Chinese UI.
///
/// `zh-CN` and `zh-SG` are the two Simplified Chinese regions; every other
/// `zh-Hans*` script tag is Simplified Chinese by declaration. Script subtags
/// win over a conflicting region (`zh-Hans-TW` is still Simplified).
pub fn is_simplified_chinese_locale(locale: &str) -> bool {
    let trimmed = locale.trim();
    if trimmed.is_empty() {
        return false;
    }
    // Accept POSIX forms such as `zh_CN.UTF-8` or `zh_CN@euro` as well as
    // BCP-47 forms such as `zh-Hans-CN`.
    let trimmed = trimmed.split(['.', '@']).next().unwrap_or(trimmed);
    let primary = trimmed
        .split(['-', '_'])
        .next()
        .unwrap_or_default()
        .to_ascii_lowercase();
    if primary != "zh" {
        return false;
    }
    let subtags: Vec<String> = trimmed
        .split(['-', '_'])
        .skip(1)
        .map(|subtag| subtag.to_ascii_lowercase())
        .collect();
    if subtags.iter().any(|subtag| subtag == "hant") {
        return false;
    }
    if subtags.iter().any(|subtag| subtag == "hans") {
        return true;
    }
    subtags
        .iter()
        .any(|subtag| subtag == "cn" || subtag == "sg")
}

/// True when a BCP-47 tag names a Traditional Chinese UI.
///
/// `zh-Hant*` is Traditional Chinese by declaration; `zh-TW`, `zh-HK`, and
/// `zh-MO` are the Traditional Chinese regions. A `zh-Hans` script subtag wins
/// over a conflicting region (`zh-Hans-TW` is still Simplified).
pub fn is_traditional_chinese_locale(locale: &str) -> bool {
    let trimmed = locale.trim();
    if trimmed.is_empty() {
        return false;
    }
    let trimmed = trimmed.split(['.', '@']).next().unwrap_or(trimmed);
    let primary = trimmed
        .split(['-', '_'])
        .next()
        .unwrap_or_default()
        .to_ascii_lowercase();
    if primary != "zh" {
        return false;
    }
    let subtags: Vec<String> = trimmed
        .split(['-', '_'])
        .skip(1)
        .map(|subtag| subtag.to_ascii_lowercase())
        .collect();
    if subtags.iter().any(|subtag| subtag == "hans") {
        return false;
    }
    if subtags.iter().any(|subtag| subtag == "hant") {
        return true;
    }
    subtags
        .iter()
        .any(|subtag| subtag == "tw" || subtag == "hk" || subtag == "mo")
}

/// Native menu labels.
///
/// The native tray/context menu is the one product surface that is not built
/// from the frontend catalog, so its handful of fixed labels live here. They
/// mirror the frontend keys `menu.*`, and the same Chinese wording is used in
/// both places.
pub struct NativeLabels {
    /// The product identity shown as the tray/context-menu heading. One of the
    /// few UI surfaces where the product may name itself: the user has to be able
    /// to tell what is resident in the notification area and find the project.
    pub product_name: &'static str,
    /// Opens the project page in the system default browser.
    pub github: &'static str,
    /// Restores the widget, which is the only way back once it has no taskbar
    /// button of its own.
    pub show_widget: &'static str,
    pub window_mode: &'static str,
    pub sidebar: &'static str,
    pub floating: &'static str,
    pub desktop: &'static str,
    pub side: &'static str,
    pub left: &'static str,
    pub right: &'static str,
    pub lock_position: &'static str,
    pub always_on_top: &'static str,
    pub expand_floating: &'static str,
    pub collapse_floating: &'static str,
    pub settings: &'static str,
    pub quit: &'static str,
}

/// The product identity used by the native menus and the tray tooltip.
///
/// This is the public product name, and it matches `tauri.conf.json`'s
/// `productName`. It is deliberately **not** derived from the executable or the
/// app-data directory: the crate/binary name, the app-data folder
/// (`net.alanfloyd.desktop`) and the tray id keep their pre-release
/// `alan-desktop` spelling for storage and upgrade compatibility, which is why
/// this constant exists rather than reading a path. See `docs/data-model.md`.
pub const PRODUCT_NAME: &str = "desktop-todo-widget";

const ENGLISH_LABELS: NativeLabels = NativeLabels {
    product_name: PRODUCT_NAME,
    github: "GitHub ↗",
    show_widget: "Show widget",
    window_mode: "Window mode",
    sidebar: "Sidebar",
    floating: "Floating",
    desktop: "Desktop",
    side: "Side",
    left: "Left",
    right: "Right",
    lock_position: "Lock position",
    always_on_top: "Always on top",
    expand_floating: "Expand Floating",
    collapse_floating: "Collapse to Orb",
    settings: "Settings",
    quit: "Quit",
};

const SIMPLIFIED_CHINESE_LABELS: NativeLabels = NativeLabels {
    product_name: PRODUCT_NAME,
    github: "GitHub ↗",
    show_widget: "显示小组件",
    window_mode: "窗口模式",
    sidebar: "侧边栏",
    floating: "悬浮",
    desktop: "桌面",
    side: "停靠方向",
    left: "左侧",
    right: "右侧",
    lock_position: "锁定位置",
    always_on_top: "始终置顶",
    expand_floating: "展开悬浮窗",
    collapse_floating: "折叠为悬浮球",
    settings: "设置",
    quit: "退出",
};

const TRADITIONAL_CHINESE_LABELS: NativeLabels = NativeLabels {
    product_name: PRODUCT_NAME,
    github: "GitHub ↗",
    show_widget: "顯示小工具",
    window_mode: "視窗模式",
    sidebar: "側邊欄",
    floating: "懸浮",
    desktop: "桌面",
    side: "停靠方向",
    left: "左側",
    right: "右側",
    lock_position: "鎖定位置",
    always_on_top: "永遠置頂",
    expand_floating: "展開懸浮窗",
    collapse_floating: "折疊為懸浮球",
    settings: "設定",
    quit: "結束",
};

impl ActiveLanguage {
    /// Fixed labels for the native menus.
    pub fn labels(self) -> &'static NativeLabels {
        match self {
            Self::English => &ENGLISH_LABELS,
            Self::SimplifiedChinese => &SIMPLIFIED_CHINESE_LABELS,
            Self::TraditionalChinese => &TRADITIONAL_CHINESE_LABELS,
        }
    }
}

/// The operating system's preferred UI locale, read from the platform once per
/// process and cached.
///
/// An OS display-language change requires an application restart to be picked
/// up, which matches how the rest of the product treats startup-time platform
/// facts. Only the language subtag matters for v1, so an unreadable or
/// unexpected value simply yields an empty string and resolves to English
/// instead of failing startup.
pub fn system_locale() -> &'static str {
    static CACHED: std::sync::OnceLock<String> = std::sync::OnceLock::new();
    CACHED.get_or_init(|| platform_locale().unwrap_or_default())
}

/// The locale tag handed to the frontend for `System` resolution.
///
/// The frontend applies the same Chinese rules as [`Language::resolve`],
/// so exposing the raw system locale keeps a single source of truth instead of
/// duplicating locale detection in JavaScript. An empty string means the system
/// locale could not be read and resolves to English on both sides.
pub fn system_locale_hint() -> &'static str {
    system_locale()
}

#[cfg(target_os = "windows")]
fn platform_locale() -> Option<String> {
    windows_locale().or_else(posix_locale)
}

#[cfg(not(target_os = "windows"))]
fn platform_locale() -> Option<String> {
    posix_locale()
}

/// `LC_ALL`, `LC_MESSAGES`, then `LANG`, in POSIX precedence order.
fn posix_locale() -> Option<String> {
    for name in ["LC_ALL", "LC_MESSAGES", "LANG"] {
        let Ok(value) = std::env::var(name) else {
            continue;
        };
        let value = value.trim();
        if value.is_empty() || value == "C" || value == "POSIX" {
            continue;
        }
        // `en_US.UTF-8@euro` → `en_US`
        let value = value.split(['.', '@']).next().unwrap_or(value);
        if !value.is_empty() {
            return Some(value.to_string());
        }
    }
    None
}

#[cfg(target_os = "windows")]
fn windows_locale() -> Option<String> {
    use std::ffi::c_void;

    type Hkey = isize;
    const HKEY_CURRENT_USER: Hkey = 0x8000_0001_u32 as isize;
    const RRF_RT_REG_SZ: u32 = 0x0000_0002;
    const ERROR_MORE_DATA: i32 = 234;
    #[link(name = "Advapi32")]
    unsafe extern "system" {
        fn RegGetValueW(
            hkey: Hkey,
            sub_key: *const u16,
            value: *const u16,
            flags: u32,
            value_type: *mut u32,
            data: *mut c_void,
            data_size: *mut u32,
        ) -> i32;
    }
    let wide = |value: &str| {
        value
            .encode_utf16()
            .chain(std::iter::once(0))
            .collect::<Vec<_>>()
    };
    let read = |sub_key: &str, name: &str| -> Option<String> {
        let key = wide(sub_key);
        let name = wide(name);
        let mut buffer = vec![0_u16; 1_024];
        let mut bytes = (buffer.len() * std::mem::size_of::<u16>()) as u32;
        // SAFETY: the output buffer is writable for `bytes` bytes; both
        // registry strings are NUL-terminated. A larger-than-buffer value is
        // rejected below rather than read.
        let status = unsafe {
            RegGetValueW(
                HKEY_CURRENT_USER,
                key.as_ptr(),
                name.as_ptr(),
                RRF_RT_REG_SZ,
                std::ptr::null_mut(),
                buffer.as_mut_ptr().cast(),
                &mut bytes,
            )
        };
        if status == ERROR_MORE_DATA {
            return None;
        }
        if status != 0 {
            return None;
        }
        // `PreferredUILanguages` is a REG_MULTI_SZ list; the first entry is the
        // UI language. For a single REG_SZ the first NUL ends the value.
        let length = buffer
            .iter()
            .position(|value| *value == 0)
            .unwrap_or(buffer.len());
        let value = String::from_utf16_lossy(&buffer[..length]);
        let value = value.trim();
        (!value.is_empty()).then(|| value.to_string())
    };
    // `LocaleName` is the user's locale; `PreferredUILanguages` is the display
    // language list. Both are BCP-47, and the locale is the closer match for
    // the "System" UI language choice.
    read(r"Control Panel\International", "LocaleName")
        .or_else(|| read(r"Control Panel\Desktop", "PreferredUILanguages"))
        .or_else(posix_locale)
}

#[cfg(test)]
mod tests {
    use super::{is_simplified_chinese_locale, ActiveLanguage, Language};

    #[test]
    fn system_language_follows_simplified_chinese_locales() {
        for locale in [
            "zh-CN",
            "zh_CN",
            "zh-CN.UTF-8",
            "zh-SG",
            "zh-Hans",
            "zh-Hans-CN",
            "zh-Hans-TW",
            "ZH-cn",
        ] {
            assert_eq!(
                Language::System.resolve(locale),
                ActiveLanguage::SimplifiedChinese,
                "{locale} should resolve to Simplified Chinese"
            );
        }
    }

    #[test]
    fn system_language_follows_traditional_chinese_locales() {
        for locale in ["zh-TW", "zh-HK", "zh-MO", "zh-Hant", "zh-Hant-HK", "zh_TW.UTF-8"] {
            assert_eq!(
                Language::System.resolve(locale),
                ActiveLanguage::TraditionalChinese,
                "{locale} should resolve to Traditional Chinese"
            );
        }
        // A Simplified script subtag wins over a Traditional region.
        assert_eq!(
            Language::System.resolve("zh-Hans-TW"),
            ActiveLanguage::SimplifiedChinese
        );
    }

    #[test]
    fn non_chinese_locales_resolve_to_english() {
        for locale in ["en-US", "ja-JP", "de-DE", "fr", "", "  "] {
            assert_eq!(Language::System.resolve(locale), ActiveLanguage::English);
        }
    }

    #[test]
    fn explicit_choice_overrides_the_system_locale() {
        assert_eq!(
            Language::English.resolve("zh-CN"),
            ActiveLanguage::English
        );
        assert_eq!(
            Language::SimplifiedChinese.resolve("en-US"),
            ActiveLanguage::SimplifiedChinese
        );
        assert_eq!(
            Language::TraditionalChinese.resolve("en-US"),
            ActiveLanguage::TraditionalChinese
        );
        // The default preference is System.
        assert_eq!(Language::default(), Language::System);
    }

    #[test]
    fn locale_helper_ignores_unknown_languages() {
        assert!(!is_simplified_chinese_locale("zhx-CN"));
        assert!(!is_simplified_chinese_locale("en-US"));
    }

    /// The persisted names are part of the settings contract with the frontend,
    /// which sends and reads `system` / `en` / `zh-Hans` / `zh-Hant`.
    #[test]
    fn language_serializes_with_the_frontend_tags() {
        for (language, tag) in [
            (Language::System, "\"system\""),
            (Language::English, "\"en\""),
            (Language::SimplifiedChinese, "\"zh-Hans\""),
            (Language::TraditionalChinese, "\"zh-Hant\""),
        ] {
            assert_eq!(serde_json::to_string(&language).expect("serialize"), tag);
            assert_eq!(
                serde_json::from_str::<Language>(tag).expect("deserialize"),
                language
            );
        }
        assert!(serde_json::from_str::<Language>("\"english\"").is_err());
    }

    /// Declared keys of one catalog object in `src/i18n/catalog.ts`.
    ///
    /// The catalogs are TypeScript, so they cannot be imported here; reading the
    /// source as text is what lets `cargo test` enforce the parity rule the
    /// product depends on. Only top-level `"key": "value"` lines are matched,
    /// which is the shape both catalogs use.
    fn catalog_keys(source: &str, start: &str, end: Option<&str>) -> Vec<String> {
        let from = source.find(start).expect("catalog start marker");
        let slice = match end {
            Some(marker) => {
                let to = source[from..].find(marker).expect("catalog end marker");
                &source[from..from + to]
            }
            None => &source[from..],
        };
        slice
            .lines()
            .filter_map(|line| {
                let line = line.trim();
                let rest = line.strip_prefix('"')?;
                let (key, _) = rest.split_once("\":")?;
                Some(key.to_string())
            })
            .collect()
    }

    /// The UI catalogs must declare exactly the same keys.
    ///
    /// A key present in only one language silently renders the English string (or
    /// the raw key) for the other, and an orphan key is dead copy nobody notices.
    /// Asserting the *same set* catches both directions, and the required-key list
    /// below catches a key being deleted from both. No frontend test runner exists
    /// in this repo, so this is where catalog parity is enforced.
    #[test]
    fn ui_catalogs_declare_the_same_keys() {
        let source = include_str!("../../src/i18n/catalog.ts");
        let english = catalog_keys(source, "export const en", Some("export const zhHans"));
        let chinese = catalog_keys(
            source,
            "export const zhHans",
            Some("export const zhHant"),
        );
        let traditional = catalog_keys(source, "export const zhHant", None);

        let to_set = |keys: &[String]| keys.iter().cloned().collect::<std::collections::BTreeSet<_>>();
        let english_keys = to_set(&english);
        let chinese_keys = to_set(&chinese);
        let traditional_keys = to_set(&traditional);

        let missing_in_chinese: Vec<&String> = english_keys.difference(&chinese_keys).collect();
        let missing_in_english: Vec<&String> = chinese_keys.difference(&english_keys).collect();
        assert!(
            missing_in_chinese.is_empty(),
            "missing from zh-Hans: {missing_in_chinese:?}"
        );
        assert!(
            missing_in_english.is_empty(),
            "missing from en: {missing_in_english:?}"
        );
        let missing_in_traditional: Vec<&String> =
            english_keys.difference(&traditional_keys).collect();
        let traditional_orphans: Vec<&String> =
            traditional_keys.difference(&english_keys).collect();
        assert!(
            missing_in_traditional.is_empty(),
            "missing from zh-Hant: {missing_in_traditional:?}"
        );
        assert!(
            traditional_orphans.is_empty(),
            "zh-Hant keys missing from en: {traditional_orphans:?}"
        );
        assert!(english_keys.len() > 200, "catalog parse looks wrong: {}", english_keys.len());

        // The copy this round touched. Each must exist in both catalogs, and the
        // product identity must not reappear in ordinary UI strings.
        for key in [
            "app.name",
            "orb.open",
            "task.addAriaLabel",
            "task.addSubmitAriaLabel",
            "quickLinks.heading",
            "quickLinks.empty",
        ] {
            assert!(english_keys.contains(key), "en is missing {key}");
            assert!(chinese_keys.contains(key), "zh-Hans is missing {key}");
            assert!(traditional_keys.contains(key), "zh-Hant is missing {key}");
        }
    }

    /// The new-task form has exactly one submit control, and it is the `＋`.
    ///
    /// v1 requires Enter and the visible `＋` to reach the same add path without a
    /// second "Add" affordance. The frontend has no component test runner, so this
    /// pins the structural half of that rule against the component source: the src
    /// must carry one submit control, it must be the glyph, and it must carry the
    /// accessible name the glyph cannot express.
    #[test]
    fn new_task_form_has_one_submit_control_and_it_is_the_glyph() {
        let source = include_str!("../../src/modules/todo/TodoPanel.vue");
        let form_start = source.find("class=\"task-add\"").expect("task-add form");
        let form = &source[form_start..];
        let form_end = form.find("</form>").expect("task-add form end");
        let form = &form[..form_end];

        let submit_controls = form.matches("type=\"submit\"").count();
        assert_eq!(
            submit_controls, 1,
            "the new-task form must have exactly one submit control"
        );

        let submit_at = form.find("type=\"submit\"").expect("submit control");
        // The control's own tag starts just before the attribute; the template
        // keeps attributes on separate lines, so this only needs the tag name.
        let tag_start = form[..submit_at].rfind('<').expect("submit control tag");
        let tag = form[tag_start..submit_at].trim();
        assert_eq!(tag, "<button", "the submit control must be a button");
        assert!(
            form[submit_at..].contains("＋"),
            "the submit control must render the visible ＋ glyph"
        );
        assert!(
            form[submit_at..].contains("task.addSubmitAriaLabel"),
            "the glyph must carry the accessible add label"
        );
        // The decorative span the affordance replaced must be gone, so there is no
        // second, non-interactive ＋ sitting next to the real one.
        assert!(
            !form.contains("aria-hidden=\"true\">＋"),
            "a decorative ＋ must not remain beside the submit control"
        );
    }

    /// No ordinary UI string may carry the pre-release personal product name.
    ///
    /// Tray/release metadata is exempt because it is not in this catalog, and the
    /// product identity itself is a single key that the next test pins.
    #[test]
    fn ui_catalog_does_not_leak_the_personal_product_name() {
        let source = include_str!("../../src/i18n/catalog.ts");
        let lowered = source.to_ascii_lowercase();
        assert!(
            !lowered.contains("alan desktop"),
            "a UI string still shows the personal product name"
        );
    }

    /// Every catalog value is non-empty, so a missing string cannot render blank.
    ///
    /// Multi-line values (`"key":\n  "first "\n  "second",`) are skipped by the
    /// line-based parse rather than misread as empty; `ui_catalogs_declare_the_same_keys`
    /// still covers those keys by name.
    #[test]
    fn ui_catalog_values_are_not_empty() {
        let source = include_str!("../../src/i18n/catalog.ts");
        let mut checked = 0;
        let mut skipped_multiline = 0;
        for line in source.lines() {
            let line = line.trim();
            let Some(rest) = line.strip_prefix('"') else {
                continue;
            };
            let Some((key, value)) = rest.split_once("\":") else {
                continue;
            };
            if key.contains(char::is_whitespace) {
                continue;
            }
            let value = value.trim();
            if value.is_empty() {
                // A value that starts on the next line is a concatenated string;
                // it is covered by name in the parity test instead.
                skipped_multiline += 1;
                continue;
            }
            let value = value.trim_end_matches(',').trim();
            assert!(
                value.starts_with('"') && value.len() > 2,
                "{key} has an empty or non-string value: {value}"
            );
            checked += 1;
        }
        assert!(checked > 200, "catalog parse looks wrong: {checked}");
        assert!(
            skipped_multiline < 20,
            "unexpectedly many concatenated values ({skipped_multiline}); the parse may be wrong"
        );
    }
}
