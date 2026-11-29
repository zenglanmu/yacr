#![allow(unused_imports, unused_macros)]
use super::*;

/// Raw catalog sources. Kept `pub` so packaging/documentation tooling and the
/// i18n contract stay intact.
pub const ZH_CN_JSON: &str = include_str!("../../i18n/zh-CN.json");
pub const EN_JSON: &str = include_str!("../../i18n/en.json");
/// Locale tag used by [`Locale::ZhCn`].
pub const ZH_CN_TAG: &str = "zh-CN";
/// Locale tag used by [`Locale::En`].
pub const EN_TAG: &str = "en";
/// Locale used when the request cannot be satisfied: English is the shipped
/// fallback, so a system language this build does not have never lands on a
/// language the user did not ask for.
pub const DEFAULT_TAG: &str = EN_TAG;
/// A stable, selectable UI locale.
///
/// Only locales with a complete catalog are members. `en-US` and other English
/// variants are *inputs* that normalise onto [`Locale::En`]; they are not
/// separate members.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Locale {
    /// Simplified Chinese.
    ZhCn,
    /// English (any region).
    En,
}
impl Locale {
    /// The canonical BCP-47-ish tag this locale is reported as.
    pub const fn tag(self) -> &'static str {
        match self {
            Locale::ZhCn => ZH_CN_TAG,
            Locale::En => EN_TAG,
        }
    }

    /// All locales that have a complete, shipped catalog.
    pub const ALL: [Locale; 2] = [Locale::ZhCn, Locale::En];

    /// The catalog for this locale.
    pub fn catalog(self) -> MessageCatalog {
        match self {
            Locale::ZhCn => MessageCatalog::parse(ZH_CN_JSON),
            Locale::En => MessageCatalog::parse(EN_JSON),
        }
    }
}
/// Why a requested locale tag did not resolve to itself.
///
/// Kept explicit so a host can log/surface it rather than showing a silently
/// wrong language (N01 §5.2.1 "可诊断策略").
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FallbackReason {
    /// The tag carried a region/script (e.g. `en-US`) and was normalised.
    Normalised,
    /// The requested language or variant has no catalog (e.g. `de-DE`, `zh-TW`).
    Unsupported,
    /// The tag was empty or malformed (e.g. `""`, `"--"`).
    Malformed,
}
/// The outcome of resolving a requested locale tag.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LocaleResolution {
    /// Requested tag, verbatim (trimmed) for diagnostics.
    pub requested: String,
    /// Locale actually selected.
    pub locale: Locale,
    /// `None` when the request mapped exactly; otherwise why it did not.
    pub fallback: Option<FallbackReason>,
}
/// Resolve a requested locale tag to a shipped catalog.
///
/// Accepts `en-US`, `en_US`, `EN-us`, `zh-Hans-CN`, `zh-CN`, … and the default
/// `en`. Unsupported or malformed input (including `zz`, `zh-TW`, `zh-Hant`)
/// resolves to [`Locale::En`] with a [`FallbackReason`]. This function never
/// fails and never returns "no locale".
pub fn resolve_locale(requested: &str) -> LocaleResolution {
    let trimmed = requested.trim();
    let malformed = split_primary(trimmed).is_none();
    let Some(locale) = supported_locale_for(trimmed) else {
        return LocaleResolution {
            requested: trimmed.to_string(),
            locale: Locale::En,
            fallback: Some(if malformed {
                FallbackReason::Malformed
            } else {
                FallbackReason::Unsupported
            }),
        };
    };
    // The canonical, stable tag resolves exactly; anything with a region or
    // script (e.g. `en-US`, `zh-Hans-CN`) is a normalisation, so the host can
    // tell "asked for en" apart from "asked for en-US and got en".
    let exact = canonical_tag_for(locale) == trimmed;
    LocaleResolution {
        requested: trimmed.to_string(),
        locale,
        fallback: (!exact).then_some(FallbackReason::Normalised),
    }
}
/// Map a POSIX/BCP-47 locale tag to a shipped catalog, or `None` when this
/// build has none.
///
/// This is the single mapping table shared by the React UI (`systemLocaleFor`)
/// and by [`locale_from_env`]. Codeset and modifier suffixes (`zh_CN.UTF-8`,
/// `sr_RS@latin`) are stripped first.
///
/// `en`/`en-*` select English; `zh`, `zh-CN`, `zh-Hans` and any other
/// Simplified-Chinese region select `zh-CN`. A Hant script or a Traditional
/// region (`zh-TW`, `zh-HK`, `zh-MO`) yields `None`: no Hant catalog exists, so
/// Traditional Chinese is not silently served Simplified.
pub fn supported_locale_for(tag: &str) -> Option<Locale> {
    let base = tag.trim().split(['.', '@']).next().unwrap_or("");
    let mut parts = base.split(['-', '_']);
    let primary = parts.next()?;
    if primary.is_empty() || !primary.chars().all(|c| c.is_ascii_alphabetic()) {
        return None;
    }
    match primary.to_ascii_lowercase().as_str() {
        "en" => Some(Locale::En),
        "zh" => {
            let traditional = parts.any(|part| {
                let part = part.to_ascii_lowercase();
                matches!(part.as_str(), "hant" | "tw" | "hk" | "mo")
            });
            (!traditional).then_some(Locale::ZhCn)
        }
        _ => None,
    }
}
/// Environment variables consulted for the system UI language, highest first.
///
/// This is the POSIX precedence order; an empty value is treated as unset.
pub const LOCALE_ENV_VARS: [&str; 4] = ["LC_ALL", "LC_MESSAGES", "LANGUAGE", "LANG"];
/// The locale a system environment selects, from a variable lookup.
///
/// Pure so the host wiring and its tests share one implementation. Only the
/// **highest-precedence non-empty** variable is consulted: if it names a
/// language this build does not ship (e.g. `fr_FR.UTF-8`) the answer is English,
/// it does not silently fall through to a different variable. `LANGUAGE` is a
/// colon-separated preference list, so its first entry wins. `C`, `POSIX`, an
/// empty value or a missing variable all resolve to [`Locale::En`].
pub fn locale_from_env(get: impl Fn(&str) -> Option<String>) -> Locale {
    for var in LOCALE_ENV_VARS {
        let Some(raw) = get(var) else { continue };
        let value = if var == "LANGUAGE" {
            raw.split(':').map(str::trim).find(|part| !part.is_empty())
        } else {
            let trimmed = raw.trim();
            (!trimmed.is_empty()).then_some(trimmed)
        };
        let Some(value) = value else { continue };
        return supported_locale_for(value).unwrap_or(Locale::En);
    }
    Locale::En
}
/// The locale tag the host resolved for this process, in canonical catalog form
/// (`zh-CN` or `en`).
///
/// `YACR_LOCALE` wins when set (and is itself resolved through the shared table);
/// otherwise the POSIX precedence (`LC_ALL`, `LC_MESSAGES`, `LANGUAGE`, `LANG`)
/// selects the system language. The result is always **resolved**: an
/// unsupported request (`fr`, `zh-TW`) is English, never a raw environment string
/// handed to the WebView, and the native labels and the injected chrome can
/// therefore never disagree.
pub fn host_locale_tag() -> &'static str {
    match std::env::var("YACR_LOCALE") {
        Ok(requested) => resolve_locale(&requested).locale.tag(),
        Err(_) => locale_from_env(|key| std::env::var(key).ok()).tag(),
    }
}
/// Initialization script: hand the host-resolved tag to the document before load.
pub fn host_locale_script() -> String {
    host_locale_script_for(host_locale_tag())
}
/// The literal injected for `tag`: `window.__YACR_HOST_LOCALE__ = "<tag>";`.
///
/// An `initialization_script` runs before any document script in the main frame,
/// so the chrome reads the same resolved locale the native labels were built
/// from. The value is escaped defensively ([`js_string_literal`]), so the script
/// is always a valid assignment regardless of caller input.
pub fn host_locale_script_for(tag: &str) -> String {
    format!("window.__YACR_HOST_LOCALE__ = {};", js_string_literal(tag))
}
/// Quote `value` as a JavaScript string literal.
///
/// The shipped tags are plain ASCII, but the literal is escaped defensively so a
/// caller-supplied tag can never break out of the assignment. Deliberately
/// hand-written rather than adding a `serde_json` dependency to this crate (see
/// [`parse_flat_json_object`] for the same doctrine).
pub(crate) fn js_string_literal(value: &str) -> String {
    let mut out = String::with_capacity(value.len() + 2);
    out.push('"');
    for ch in value.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            control if (control as u32) < 0x20 => {
                out.push_str(&format!("\\u{:04x}", control as u32));
            }
            other => out.push(other),
        }
    }
    out.push('"');
    out
}
/// The exact canonical spelling of a locale tag, compared case-sensitively by
/// [`resolve_locale`] against the trimmed request.
pub(crate) fn canonical_tag_for(locale: Locale) -> &'static str {
    locale.tag()
}
/// Lower-case the primary subtag of `tag`.
///
/// Returns `None` when the primary subtag is absent or not alphabetic, which is
/// how `""`, `"-"` and `"--"` are rejected.
pub(crate) fn split_primary(tag: &str) -> Option<String> {
    let primary = tag.split(['-', '_']).next()?;
    if primary.is_empty() || !primary.chars().all(|c| c.is_ascii_alphabetic()) {
        return None;
    }
    Some(primary.to_ascii_lowercase())
}
/// A parsed message catalog: stable key → display string.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MessageCatalog {
    entries: BTreeMap<String, String>,
}
impl MessageCatalog {
    /// Parse a JSON object of `"key": "value"` pairs.
    ///
    /// Panics only on a malformed *embedded* catalog, which is a build-time bug
    /// caught by the unit tests; runtime input never goes through here.
    pub fn parse(json: &str) -> Self {
        Self {
            entries: parse_flat_json_object(json),
        }
    }

    /// Number of keys in the catalog.
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    /// Whether the catalog has no keys (a CI failure condition).
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// Every key, sorted, for parity checks and tooling.
    pub fn keys(&self) -> impl Iterator<Item = &str> {
        self.entries.keys().map(String::as_str)
    }

    /// Look up a key verbatim.
    pub fn get(&self, key: &str) -> Option<&str> {
        self.entries.get(key).map(String::as_str)
    }

    /// Look up a key, substituting `{name}` placeholders.
    ///
    /// Unknown placeholders are left untouched so a typo is visible instead of
    /// producing a silently truncated label. See [`format_message`].
    pub fn format(&self, key: &str, args: &[(&str, &str)]) -> Message {
        match self.get(key) {
            Some(template) => Message::Found(format_message(template, args)),
            None => Message::Missing(key.to_string()),
        }
    }
}
/// The result of a message lookup.
///
/// A missing key is modelled explicitly and renders as the key itself, never as
/// an empty string (N01 §5.2.1).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Message {
    /// The key resolved; carries the formatted text.
    Found(String),
    /// The key is absent from the active catalog.
    Missing(String),
}
impl Message {
    /// Display text: the formatted value, or `"⟦key⟧"` for a missing key.
    ///
    /// Bracketing makes a missing key obvious in screenshots and logs instead of
    /// showing a blank control.
    pub fn text(&self) -> String {
        match self {
            Message::Found(text) => text.clone(),
            Message::Missing(key) => format!("\u{27e6}{key}\u{27e7}"),
        }
    }

    /// The missing key, if any.
    pub fn missing_key(&self) -> Option<&str> {
        match self {
            Message::Found(_) => None,
            Message::Missing(key) => Some(key),
        }
    }

    /// Whether the key resolved.
    pub fn is_found(&self) -> bool {
        matches!(self, Message::Found(_))
    }
}
/// Substitute `{name}` placeholders in `template`.
///
/// `\{{` is an escape for a literal `{`. A placeholder whose value is not
/// supplied is left as-is; placeholders are never removed.
pub fn format_message(template: &str, args: &[(&str, &str)]) -> String {
    let bytes = template.as_bytes();
    let mut out = String::with_capacity(template.len());
    let mut i = 0;
    while i < bytes.len() {
        match bytes[i] {
            b'\\' if bytes.get(i + 1) == Some(&b'{') => {
                out.push('{');
                i += 2;
            }
            b'{' => {
                if let Some(close) = template[i..].find('}') {
                    let name = &template[i + 1..i + close];
                    if let Some((_, value)) = args.iter().find(|(candidate, _)| *candidate == name)
                    {
                        out.push_str(value);
                    } else {
                        // Unknown placeholder: keep it visible (usually a typo).
                        out.push_str(&template[i..=i + close]);
                    }
                    i += close + 1;
                } else {
                    out.push('{');
                    i += 1;
                }
            }
            _ => {
                let ch = template[i..].chars().next().expect("in-bounds char");
                out.push(ch);
                i += ch.len_utf8();
            }
        }
    }
    out
}
/// Collect the placeholder names present in `template`, in order, de-duplicated.
pub fn placeholders(template: &str) -> Vec<String> {
    let bytes = template.as_bytes();
    let mut names = Vec::new();
    let mut i = 0;
    while i < bytes.len() {
        match bytes[i] {
            b'\\' if bytes.get(i + 1) == Some(&b'{') => i += 2,
            b'{' => {
                if let Some(close) = template[i..].find('}') {
                    let name = &template[i + 1..i + close];
                    if !name.is_empty() && !names.iter().any(|n| n == name) {
                        names.push(name.to_string());
                    }
                    i += close + 1;
                } else {
                    i += 1;
                }
            }
            _ => {
                let ch = template[i..].chars().next().expect("in-bounds char");
                i += ch.len_utf8();
            }
        }
    }
    names
}
/// The runtime message source: a selected locale plus its catalog.
///
/// This is the object UI chrome should hold in a `Rc<RefCell<_>>` so the shell
/// can be rebuilt when [`MessageSource::set_locale`] changes the language.
#[derive(Debug, Clone)]
pub struct MessageSource {
    pub(crate) resolution: LocaleResolution,
    pub(crate) catalog: MessageCatalog,
}
impl Default for MessageSource {
    fn default() -> Self {
        Self::for_locale(Locale::En)
    }
}
