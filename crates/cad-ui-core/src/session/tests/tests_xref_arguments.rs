//! The typed `-XREF DETACH|UNLOAD|RELOAD|PATH` line, at the grammar/router
//! boundary.
//!
//! `-XREF` stays the canonical selector: a bare `-XREF` keeps its read-only
//! report, and only the `DETACH <name...>` / `UNLOAD <name...>` argument forms
//! reach the typed dispatch. The grammar is quote-aware; an argument outside it
//! is refused before any IPC with the stable `xref.detach_invalid_argument`
//! reason.

use super::super::*;
use crate::session::xref_arguments::DashXrefArgument;
use crate::session::xref_arguments::{
    invalid_dash_xref_argument_reason, parse_dash_xref_argument, DASH_XREF_SELECTOR,
};

#[test]
fn parses_detach_names_quote_aware_with_the_d_abbreviation() {
    assert_eq!(
        parse_dash_xref_argument("DETACH XREF-A"),
        Some(DashXrefArgument::Detach(vec!["XREF-A".to_string()]))
    );
    assert_eq!(
        parse_dash_xref_argument("detach \"SITE PLAN\" XREF-B"),
        Some(DashXrefArgument::Detach(vec![
            "SITE PLAN".to_string(),
            "XREF-B".to_string()
        ]))
    );
    assert_eq!(
        parse_dash_xref_argument("  D \"A B\" C  "),
        Some(DashXrefArgument::Detach(vec![
            "A B".to_string(),
            "C".to_string()
        ]))
    );
    // Duplicates are kept for the application to apply once.
    assert_eq!(
        parse_dash_xref_argument("DETACH XREF-A XREF-A"),
        Some(DashXrefArgument::Detach(vec![
            "XREF-A".to_string(),
            "XREF-A".to_string()
        ]))
    );
}

#[test]
fn parses_unload_names_quote_aware_with_the_u_abbreviation() {
    assert_eq!(
        parse_dash_xref_argument("UNLOAD XREF-A"),
        Some(DashXrefArgument::Unload(vec!["XREF-A".to_string()]))
    );
    assert_eq!(
        parse_dash_xref_argument("unload \"SITE PLAN\" XREF-B"),
        Some(DashXrefArgument::Unload(vec![
            "SITE PLAN".to_string(),
            "XREF-B".to_string()
        ]))
    );
    assert_eq!(
        parse_dash_xref_argument("  U \"A B\" C  "),
        Some(DashXrefArgument::Unload(vec![
            "A B".to_string(),
            "C".to_string()
        ]))
    );
    // Duplicates are kept for the application to apply once.
    assert_eq!(
        parse_dash_xref_argument("UNLOAD XREF-A XREF-A"),
        Some(DashXrefArgument::Unload(vec![
            "XREF-A".to_string(),
            "XREF-A".to_string()
        ]))
    );
}

#[test]
fn refuses_missing_names_unbalanced_quotes_and_other_options() {
    assert_eq!(parse_dash_xref_argument("DETACH"), None);
    assert_eq!(parse_dash_xref_argument("DETACH \"\""), None);
    assert_eq!(parse_dash_xref_argument("DETACH \"unbalanced"), None);
    assert_eq!(parse_dash_xref_argument("UNLOAD"), None);
    assert_eq!(parse_dash_xref_argument("UNLOAD \"\""), None);
    assert_eq!(parse_dash_xref_argument("UNLOAD \"unbalanced"), None);
    assert_eq!(parse_dash_xref_argument("BIND XREF-A"), None);
    assert_eq!(parse_dash_xref_argument("RELOAD"), None);
    assert_eq!(parse_dash_xref_argument("RELOAD \"\""), None);
    assert_eq!(parse_dash_xref_argument("RELOAD \"unbalanced"), None);
    assert_eq!(parse_dash_xref_argument("R"), None);
    assert_eq!(parse_dash_xref_argument("PATH XREF-A"), None);
    assert_eq!(parse_dash_xref_argument("PATH XREF-A new.dwg extra"), None);
    assert_eq!(parse_dash_xref_argument("PATH \"\" new.dwg"), None);
    assert_eq!(parse_dash_xref_argument("PATH XREF-A \"\""), None);
    assert_eq!(parse_dash_xref_argument("PATH XREF-A \"unbalanced"), None);
    assert_eq!(parse_dash_xref_argument("ATTACH XREF-A new.dwg"), None);
    let reason = invalid_dash_xref_argument_reason("-XREF DETACH");
    assert!(reason.contains("xref.detach_invalid_argument"), "{reason}");
    assert!(reason.contains("Nothing was changed"), "{reason}");
    assert!(reason.contains("UNLOAD"), "{reason}");
    assert!(reason.contains("RELOAD"), "{reason}");
    assert!(reason.contains("PATH"), "{reason}");
}

#[test]
fn parses_reload_names_quote_aware_with_the_r_abbreviation() {
    assert_eq!(
        parse_dash_xref_argument("RELOAD XREF-A"),
        Some(DashXrefArgument::Reload(vec!["XREF-A".to_string()]))
    );
    assert_eq!(
        parse_dash_xref_argument("reload \"SITE PLAN\" XREF-B"),
        Some(DashXrefArgument::Reload(vec![
            "SITE PLAN".to_string(),
            "XREF-B".to_string()
        ]))
    );
    assert_eq!(
        parse_dash_xref_argument("  R \"A B\" C  "),
        Some(DashXrefArgument::Reload(vec![
            "A B".to_string(),
            "C".to_string()
        ]))
    );
    // Duplicates are kept for the application to apply once.
    assert_eq!(
        parse_dash_xref_argument("RELOAD XREF-A XREF-A"),
        Some(DashXrefArgument::Reload(vec![
            "XREF-A".to_string(),
            "XREF-A".to_string()
        ]))
    );
}

#[test]
fn parses_change_path_pair_quote_aware_with_the_p_abbreviation() {
    assert_eq!(
        parse_dash_xref_argument("PATH XREF-A refs/new.dwg"),
        Some(DashXrefArgument::Path {
            name: "XREF-A".to_string(),
            path: "refs/new.dwg".to_string(),
        })
    );
    assert_eq!(
        parse_dash_xref_argument("path \"SITE PLAN\" \"refs\\new file.dwg\""),
        Some(DashXrefArgument::Path {
            name: "SITE PLAN".to_string(),
            path: "refs\\new file.dwg".to_string(),
        })
    );
    assert_eq!(
        parse_dash_xref_argument("  P \"A B\" C  "),
        Some(DashXrefArgument::Path {
            name: "A B".to_string(),
            path: "C".to_string(),
        })
    );
}

#[test]
fn typed_line_is_admitted_only_with_a_detach_or_unload_argument() {
    assert_eq!(
        typed_command_argument("-XREF DETACH XREF-A"),
        Some((DASH_XREF_SELECTOR, "DETACH XREF-A"))
    );
    assert_eq!(
        typed_command_argument("-XREF DETACH \"SITE PLAN\""),
        Some((DASH_XREF_SELECTOR, "DETACH \"SITE PLAN\""))
    );
    assert_eq!(
        typed_command_argument("-XREF UNLOAD XREF-A"),
        Some((DASH_XREF_SELECTOR, "UNLOAD XREF-A"))
    );
    assert_eq!(
        typed_command_argument("-XREF UNLOAD \"SITE PLAN\""),
        Some((DASH_XREF_SELECTOR, "UNLOAD \"SITE PLAN\""))
    );
    assert_eq!(
        typed_command_argument("-XREF RELOAD XREF-A"),
        Some((DASH_XREF_SELECTOR, "RELOAD XREF-A"))
    );
    assert_eq!(
        typed_command_argument("-XREF R \"SITE PLAN\""),
        Some((DASH_XREF_SELECTOR, "R \"SITE PLAN\""))
    );
    assert_eq!(
        typed_command_argument("-XREF PATH XREF-A refs/new.dwg"),
        Some((DASH_XREF_SELECTOR, "PATH XREF-A refs/new.dwg"))
    );
    assert_eq!(
        typed_command_argument("-XREF P XREF-A \"refs/new file.dwg\""),
        Some((DASH_XREF_SELECTOR, "P XREF-A \"refs/new file.dwg\""))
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
        crate::shell::check_command(true, false, 0, "-XREF UNLOAD XREF-A").as_deref(),
        Ok("-XREF UNLOAD XREF-A")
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
