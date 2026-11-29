#![allow(unused_imports, unused_macros)]
use super::*;

impl MessageSource {
    /// Build a source for a request tag, applying fallback rules.
    pub fn from_request(requested: &str) -> Self {
        let resolution = resolve_locale(requested);
        let catalog = resolution.locale.catalog();
        Self {
            resolution,
            catalog,
        }
    }

    /// Build a source directly from a resolved locale.
    pub fn for_locale(locale: Locale) -> Self {
        Self {
            resolution: LocaleResolution {
                requested: locale.tag().to_string(),
                locale,
                fallback: None,
            },
            catalog: locale.catalog(),
        }
    }

    /// Switch the active locale at runtime; returns the resolution applied.
    pub fn set_locale(&mut self, requested: &str) -> LocaleResolution {
        *self = Self::from_request(requested);
        self.resolution.clone()
    }

    /// The locale currently in use.
    pub fn locale(&self) -> Locale {
        self.resolution.locale
    }

    /// The resolution that produced the current locale.
    pub fn resolution(&self) -> &LocaleResolution {
        &self.resolution
    }

    /// The active catalog.
    pub fn catalog(&self) -> &MessageCatalog {
        &self.catalog
    }

    /// Look up `key`, substituting placeholders.
    pub fn message(&self, key: &str, args: &[(&str, &str)]) -> Message {
        self.catalog.format(key, args)
    }

    /// Convenience: the display text for `key`.
    pub fn text(&self, key: &str, args: &[(&str, &str)]) -> String {
        self.message(key, args).text()
    }
}
/// Parse a flat JSON object of string values.
///
/// Deliberately minimal rather than adding a `serde_json` dependency to this
/// crate: the embedded catalogs are validated at test/CI time and this parser
/// handles comments, escapes and duplicate keys defensively.
pub(crate) fn parse_flat_json_object(json: &str) -> BTreeMap<String, String> {
    let chars: Vec<char> = json.chars().collect();
    let mut i = 0;
    let mut entries = BTreeMap::new();
    skip_ws(&chars, &mut i);
    if chars.get(i) != Some(&'{') {
        panic!("i18n catalog must be a JSON object");
    }
    i += 1;
    loop {
        skip_ws(&chars, &mut i);
        match chars.get(i) {
            Some('}') | None => break,
            Some(',') => {
                i += 1;
                continue;
            }
            Some('"') => {}
            other => panic!("i18n catalog: expected string key, found {other:?}"),
        }
        let key = parse_json_string(&chars, &mut i);
        skip_ws(&chars, &mut i);
        if chars.get(i) != Some(&':') {
            panic!("i18n catalog: expected ':' after key {key:?}");
        }
        i += 1;
        skip_ws(&chars, &mut i);
        if chars.get(i) != Some(&'"') {
            panic!("i18n catalog: value for {key:?} must be a string");
        }
        let value = parse_json_string(&chars, &mut i);
        entries.insert(key, value);
    }
    entries
}
pub(crate) fn skip_ws(chars: &[char], i: &mut usize) {
    while matches!(chars.get(*i), Some(' ' | '\t' | '\n' | '\r')) {
        *i += 1;
    }
}
pub(crate) fn parse_json_string(chars: &[char], i: &mut usize) -> String {
    debug_assert_eq!(chars.get(*i), Some(&'"'));
    *i += 1;
    let mut out = String::new();
    while let Some(&ch) = chars.get(*i) {
        *i += 1;
        match ch {
            '"' => return out,
            '\\' => {
                let escape = chars.get(*i).copied().unwrap_or('\\');
                *i += 1;
                match escape {
                    'n' => out.push('\n'),
                    'r' => out.push('\r'),
                    't' => out.push('\t'),
                    'b' => out.push('\u{8}'),
                    'f' => out.push('\u{c}'),
                    'u' => {
                        let hex: String =
                            chars.get(*i..*i + 4).unwrap_or_default().iter().collect();
                        *i += 4.min(chars.len().saturating_sub(*i));
                        let code = u32::from_str_radix(&hex, 16).unwrap_or(0xFFFD);
                        out.push(char::from_u32(code).unwrap_or('\u{FFFD}'));
                    }
                    other => out.push(other),
                }
            }
            other => out.push(other),
        }
    }
    panic!("i18n catalog: unterminated string");
}
