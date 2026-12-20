//! The typed `-XREF DETACH <name...>` line, at the grammar/router boundary.
//!
//! `-XREF` stays the canonical selector: a bare `-XREF` keeps its read-only
//! report, and only the `DETACH <name...>` argument form reaches the typed
//! dispatch. The grammar is quote-aware; an argument outside it is refused
//! before any IPC with the stable `xref.detach_invalid_argument` reason.

use super::super::*;
use crate::session::xref_arguments::{
    invalid_dash_xref_argument_reason, parse_dash_xref_argument, DASH_XREF_SELECTOR,
};

#[test]
fn parses_detach_names_quote_aware_with_the_d_abbreviation() {
    assert_eq!(
        parse_dash_xref_argument("DETACH XREF-A"),
        Some(vec!["XREF-A".to_string()])
    );
    assert_eq!(
        parse_dash_xref_argument("detach \"SITE PLAN\" XREF-B"),
        Some(vec!["SITE PLAN".to_string(), "XREF-B".to_string()])
    );
    assert_eq!(
        parse_dash_xref_argument("  D \"A B\" C  "),
        Some(vec!["A B".to_string(), "C".to_string()])
    );
    // Duplicates are kept for the application to apply once.
    assert_eq!(
        parse_dash_xref_argument("DETACH XREF-A XREF-A"),
        Some(vec!["XREF-A".to_string(), "XREF-A".to_string()])
    );
}

#[test]
fn refuses_missing_names_unbalanced_quotes_and_other_options() {
    assert_eq!(parse_dash_xref_argument("DETACH"), None);
    assert_eq!(parse_dash_xref_argument("DETACH \"\""), None);
    assert_eq!(parse_dash_xref_argument("DETACH \"unbalanced"), None);
    assert_eq!(parse_dash_xref_argument("BIND XREF-A"), None);
    assert_eq!(parse_dash_xref_argument("RELOAD XREF-A"), None);
    let reason = invalid_dash_xref_argument_reason("-XREF DETACH");
    assert!(reason.contains("xref.detach_invalid_argument"), "{reason}");
    assert!(reason.contains("Nothing was changed"), "{reason}");
}

#[test]
fn typed_line_is_admitted_only_with_a_detach_argument() {
    assert_eq!(
        typed_command_argument("-XREF DETACH XREF-A"),
        Some((DASH_XREF_SELECTOR, "DETACH XREF-A"))
    );
    assert_eq!(
        typed_command_argument("-XREF DETACH \"SITE PLAN\""),
        Some((DASH_XREF_SELECTOR, "DETACH \"SITE PLAN\""))
    );
    // A bare `-XREF` stays a name-only command (the read-only report) and the
    // non-dash `XREF` takes no argument form.
    assert_eq!(typed_command_argument("-XREF"), None);
    assert_eq!(typed_command_argument("XREF DETACH XREF-A"), None);
    assert_eq!(
        crate::shell::check_command(true, false, 0, "-XREF DETACH XREF-A").as_deref(),
        Ok("-XREF DETACH XREF-A")
    );
    assert_eq!(
        crate::shell::check_command(true, false, 0, "-XREF").as_deref(),
        Ok("-XREF")
    );
    assert!(
        ARGUMENT_SELECTORS.contains(&DASH_XREF_SELECTOR),
        "-XREF's argument form is in the admission list"
    );
}
