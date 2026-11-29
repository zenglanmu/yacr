//! Message catalogs and locale resolution (N01, spec v2.0 §3.5).
//!
//! The JSON files under `crates/cad-ui-core/i18n/` are the **single source of
//! truth** for user-facing text. A requested locale is resolved to one of the
//! stable locales ([`Locale::ZhCn`], [`Locale::En`]) and a [`MessageCatalog`] is
//! selected from it; the UI never embeds a second copy of the strings. This is
//! the shared, UI-framework-free half of the N01 contract (the earlier
//! desktop-UI crate used to own it; the catalogs now live here).
//!
//! Doctrine for N01 is documented in `docs/i18n.md`. In short:
//!
//! - catalogs are parsed from `include_str!` at startup (no per-frame parsing);
//! - `en-US`, `en_GB`, `zh-Hans`, … normalise onto the stable locales;
//! - an unsupported locale falls back to `en` with a *recorded reason*, not
//!   silently, and no call ever returns an empty string;
//! - key/placeholder parity between the two catalogs is enforced by unit tests
//!   and by `scripts/check-i18n.py` (CI).

#![allow(unused_imports, unused_macros)]
use std::collections::BTreeMap;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn catalogs_have_matching_keys() {
        let zh = Locale::ZhCn.catalog();
        let en = Locale::En.catalog();
        let zh_keys: Vec<_> = zh.keys().collect();
        let en_keys: Vec<_> = en.keys().collect();
        assert_eq!(zh_keys, en_keys, "catalog keys must match exactly");
        assert!(!zh.is_empty(), "zh-CN catalog must not be empty");
        assert!(!en.is_empty(), "en catalog must not be empty");
    }

    #[test]
    fn catalogs_have_matching_placeholders() {
        let zh = Locale::ZhCn.catalog();
        let en = Locale::En.catalog();
        for key in zh.keys() {
            let zh_ph = placeholders(zh.get(key).expect("zh key"));
            let en_ph = placeholders(en.get(key).expect("en key"));
            assert_eq!(zh_ph, en_ph, "placeholder mismatch for {key}");
        }
    }

    #[test]
    fn normalize_accepts_regions_and_case() {
        for tag in ["en-US", "en_US", "EN-us", "en-GB", "en"] {
            let resolved = resolve_locale(tag);
            assert_eq!(resolved.locale, Locale::En, "tag {tag}");
        }
        for tag in ["zh-CN", "zh_CN", "zh-Hans-CN", "ZH-cn", "zh"] {
            let resolved = resolve_locale(tag);
            assert_eq!(resolved.locale, Locale::ZhCn, "tag {tag}");
        }
        // A region means the tag was not already the stable form.
        assert_eq!(
            resolve_locale("en-US").fallback,
            Some(FallbackReason::Normalised)
        );
        assert_eq!(resolve_locale("en").fallback, None);
        assert_eq!(resolve_locale("zh-CN").fallback, None);
    }

    #[test]
    fn unsupported_and_malformed_fall_back_to_en() {
        for tag in [
            "de-DE", "fr", "ja-JP", "", "-", "--", "123", "zhx", "zh-TW", "zh-Hant",
        ] {
            let resolved = resolve_locale(tag);
            assert_eq!(resolved.locale, Locale::En, "tag {tag:?}");
            assert!(
                resolved.fallback.is_some(),
                "tag {tag:?} must record a fallback reason"
            );
        }
        assert_eq!(
            resolve_locale("de-DE").fallback,
            Some(FallbackReason::Unsupported)
        );
        assert_eq!(resolve_locale("").fallback, Some(FallbackReason::Malformed));
        assert_eq!(
            resolve_locale("123").fallback,
            Some(FallbackReason::Malformed)
        );
    }

    #[test]
    fn system_tag_mapping_is_one_table_for_hosts_and_env() {
        for tag in [
            "zh",
            "zh-CN",
            "zh_CN",
            "zh-Hans",
            "zh-Hans-CN",
            "zh-SG",
            "ZH-cn",
        ] {
            assert_eq!(supported_locale_for(tag), Some(Locale::ZhCn), "tag {tag:?}");
        }
        for tag in ["en", "en-US", "en_GB", "EN-us"] {
            assert_eq!(supported_locale_for(tag), Some(Locale::En), "tag {tag:?}");
        }
        // No Hant catalog exists, so Traditional Chinese is not served Simplified.
        for tag in ["zh-TW", "zh_TW.UTF-8", "zh-Hant", "zh-HK", "zh-MO"] {
            assert_eq!(supported_locale_for(tag), None, "tag {tag:?}");
        }
        for tag in ["fr", "fr_FR.UTF-8", "de", "ja-JP", "", "C", "POSIX"] {
            assert_eq!(supported_locale_for(tag), None, "tag {tag:?}");
        }
    }

    #[test]
    fn env_locale_follows_posix_precedence_and_falls_back_to_en() {
        let env = |pairs: &[(&str, &str)]| {
            let pairs: Vec<(String, String)> = pairs
                .iter()
                .map(|(name, value)| (name.to_string(), value.to_string()))
                .collect();
            move |key: &str| {
                pairs
                    .iter()
                    .find(|(name, _)| name.as_str() == key)
                    .map(|(_, value)| value.clone())
            }
        };
        // LC_ALL wins over every lower variable.
        assert_eq!(
            locale_from_env(env(&[
                ("LC_ALL", "zh_CN.UTF-8"),
                ("LC_MESSAGES", "en_US.UTF-8"),
                ("LANG", "en_US.UTF-8"),
            ])),
            Locale::ZhCn
        );
        assert_eq!(
            locale_from_env(env(&[("LC_ALL", "en_US.UTF-8"), ("LANG", "zh_CN.UTF-8"),])),
            Locale::En
        );
        // LC_MESSAGES wins over LANGUAGE and LANG; empty values are unset.
        assert_eq!(
            locale_from_env(env(&[
                ("LC_ALL", ""),
                ("LC_MESSAGES", "zh_CN.UTF-8"),
                ("LANGUAGE", "en_US:de_DE"),
                ("LANG", "en_US.UTF-8"),
            ])),
            Locale::ZhCn
        );
        // LANGUAGE is a colon-separated preference list: the first entry wins.
        assert_eq!(
            locale_from_env(env(&[("LANGUAGE", "zh_CN:en_US"), ("LANG", "en_US.UTF-8")])),
            Locale::ZhCn
        );
        assert_eq!(
            locale_from_env(env(&[("LANGUAGE", "en_US:zh_CN"), ("LANG", "zh_CN.UTF-8")])),
            Locale::En
        );
        // A set-but-unsupported system language is English, not Chinese: the
        // higher-precedence variable is authoritative and does not fall through.
        assert_eq!(
            locale_from_env(env(&[("LC_ALL", "fr_FR.UTF-8"), ("LANG", "zh_CN.UTF-8"),])),
            Locale::En
        );
        assert_eq!(locale_from_env(env(&[("LANG", "C")])), Locale::En);
        assert_eq!(locale_from_env(env(&[("LANG", "POSIX")])), Locale::En);
        assert_eq!(locale_from_env(env(&[])), Locale::En);
        assert_eq!(locale_from_env(env(&[("LANG", "zh_TW.UTF-8")])), Locale::En);
    }

    #[test]
    fn missing_key_never_renders_empty() {
        let source = MessageSource::for_locale(Locale::En);
        let message = source.message("does.not.exist", &[]);
        assert!(!message.is_found());
        assert_eq!(message.missing_key(), Some("does.not.exist"));
        assert_eq!(message.text(), "\u{27e6}does.not.exist\u{27e7}");
        assert!(!message.text().is_empty());
    }

    #[test]
    fn known_keys_resolve_in_both_locales() {
        for locale in Locale::ALL {
            let source = MessageSource::for_locale(locale);
            let message = source.message("units.unknown", &[]);
            assert!(message.is_found(), "units.unknown missing in {locale:?}");
            assert!(!message.text().is_empty());
        }
        assert_eq!(
            MessageSource::for_locale(Locale::ZhCn).text("units.unknown", &[]),
            "图纸单位"
        );
        assert_eq!(
            MessageSource::for_locale(Locale::En).text("units.unknown", &[]),
            "Drawing units"
        );
    }

    #[test]
    fn runtime_switch_changes_language() {
        let mut source = MessageSource::default();
        assert_eq!(source.locale(), Locale::En);
        let resolution = source.set_locale("zh-Hans-CN");
        assert_eq!(source.locale(), Locale::ZhCn);
        assert_eq!(resolution.fallback, Some(FallbackReason::Normalised));
        assert_eq!(source.text("file.open", &[]), "打开图纸");
        // Switching to an unsupported language reports the fallback (English).
        let resolution = source.set_locale("de");
        assert_eq!(source.locale(), Locale::En);
        assert_eq!(resolution.fallback, Some(FallbackReason::Unsupported));
        assert_eq!(source.text("file.open", &[]), "Open drawing");
        // An unshipped Chinese variant is not silently served Simplified.
        let resolution = source.set_locale("zh-TW");
        assert_eq!(source.locale(), Locale::En);
        assert_eq!(resolution.fallback, Some(FallbackReason::Unsupported));
    }

    #[test]
    fn placeholders_are_substituted_and_unknown_ones_survive() {
        assert_eq!(
            format_message(
                "已打开 {name}: {state}",
                &[("name", "a.dwg"), ("state", "ok")]
            ),
            "已打开 a.dwg: ok"
        );
        assert_eq!(format_message("{a}{b}", &[("a", "1")]), "1{b}");
        assert_eq!(format_message("literal \\{brace}", &[]), "literal {brace}");
        assert_eq!(format_message("\\{a}{b}", &[("b", "2")]), "{a}2");
        assert_eq!(format_message("no placeholders", &[]), "no placeholders");
    }

    #[test]
    fn placeholder_collection_is_ordered_and_unique() {
        assert_eq!(placeholders("{a} {b} {a}"), vec!["a", "b"]);
        assert_eq!(placeholders("none"), Vec::<String>::new());
        assert_eq!(placeholders("\\{x}"), Vec::<String>::new());
    }

    #[test]
    fn embedded_catalogs_parse_as_flat_json() {
        // A brace containing a real placeholder must not confuse the parser.
        let catalog = MessageCatalog::parse(r#"{ "k": "v {p}", "n": "a\\b" }"#);
        assert_eq!(catalog.len(), 2);
        assert_eq!(catalog.get("k"), Some("v {p}"));
        assert_eq!(catalog.get("n"), Some("a\\b"));
    }

    /// The host-resolved tag is always one of the shipped catalog tags, never a
    /// raw request, and the injected literal carries that exact tag so the
    /// native labels and the chrome cannot diverge.
    ///
    /// The native-label side of this contract (the same tag selecting the same
    /// `UseOpenDialogLabels` catalog) is pinned by the host that owns those
    /// labels.
    #[test]
    fn the_host_tag_is_resolved_and_injected_verbatim() {
        for request in [
            "zh-CN",
            "en",
            "zh_CN.UTF-8",
            "zh-Hans-CN",
            "en-US",
            "fr",
            "zh-TW",
            "C",
            "",
        ] {
            let tag = resolve_locale(request).locale.tag();
            assert!(matches!(tag, "zh-CN" | "en"), "{request:?} -> {tag}");
            assert_eq!(
                host_locale_script_for(tag),
                format!("window.__YACR_HOST_LOCALE__ = {tag:?};"),
                "{request:?}"
            );
        }
    }

    #[test]
    fn the_injection_is_a_literal_assignment_for_both_tags() {
        assert_eq!(
            host_locale_script_for("zh-CN"),
            "window.__YACR_HOST_LOCALE__ = \"zh-CN\";"
        );
        assert_eq!(
            host_locale_script_for("en"),
            "window.__YACR_HOST_LOCALE__ = \"en\";"
        );
    }

    #[test]
    fn the_injected_literal_cannot_break_out_of_the_assignment() {
        assert_eq!(
            host_locale_script_for("a\"b"),
            "window.__YACR_HOST_LOCALE__ = \"a\\\"b\";"
        );
        assert_eq!(
            host_locale_script_for("a\\b"),
            "window.__YACR_HOST_LOCALE__ = \"a\\\\b\";"
        );
        assert_eq!(
            host_locale_script_for("a\nb"),
            "window.__YACR_HOST_LOCALE__ = \"a\\nb\";"
        );
    }
}
mod from_request;
mod zh_cn_json;
pub(crate) use from_request::{parse_flat_json_object, parse_json_string, skip_ws};
pub(crate) use zh_cn_json::{canonical_tag_for, js_string_literal, split_primary};
pub use zh_cn_json::{
    format_message, host_locale_script, host_locale_script_for, host_locale_tag, locale_from_env,
    placeholders, resolve_locale, supported_locale_for, FallbackReason, Locale, LocaleResolution,
    Message, MessageCatalog, MessageSource, DEFAULT_TAG, EN_JSON, EN_TAG, LOCALE_ENV_VARS,
    ZH_CN_JSON, ZH_CN_TAG,
};
