//! The typed `-XREF DETACH|UNLOAD|BIND|INSERT|RELOAD|PATH|ATTACH` line, at the grammar/router
//! boundary.
//!
//! `-XREF` stays the canonical selector: a bare `-XREF` keeps its read-only
//! report, and only the typed argument forms reach the dispatch. The grammar is
//! quote-aware; an argument outside it is refused before any IPC with the
//! stable `xref.detach_invalid_argument` reason.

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
fn parses_bind_names_quote_aware_with_the_b_abbreviation() {
    assert_eq!(
        parse_dash_xref_argument("BIND XREF-A"),
        Some(DashXrefArgument::Bind(vec!["XREF-A".to_string()]))
    );
    assert_eq!(
        parse_dash_xref_argument("bind \"SITE PLAN\" XREF-B"),
        Some(DashXrefArgument::Bind(vec![
            "SITE PLAN".to_string(),
            "XREF-B".to_string()
        ]))
    );
    assert_eq!(
        parse_dash_xref_argument("  B \"A B\" C  "),
        Some(DashXrefArgument::Bind(vec![
            "A B".to_string(),
            "C".to_string()
        ]))
    );
    // Duplicates are kept for the application to apply once.
    assert_eq!(
        parse_dash_xref_argument("BIND XREF-A XREF-A"),
        Some(DashXrefArgument::Bind(vec![
            "XREF-A".to_string(),
            "XREF-A".to_string()
        ]))
    );
    assert_eq!(parse_dash_xref_argument("BIND"), None);
    assert_eq!(parse_dash_xref_argument("BIND \"\""), None);
    assert_eq!(parse_dash_xref_argument("BIND \"unbalanced"), None);
    assert_eq!(parse_dash_xref_argument("B"), None);
}

#[test]
fn parses_insert_names_quote_aware_with_the_i_abbreviation() {
    assert_eq!(
        parse_dash_xref_argument("INSERT XREF-A"),
        Some(DashXrefArgument::Insert(vec!["XREF-A".to_string()]))
    );
    assert_eq!(
        parse_dash_xref_argument("insert \"SITE PLAN\" XREF-B"),
        Some(DashXrefArgument::Insert(vec![
            "SITE PLAN".to_string(),
            "XREF-B".to_string()
        ]))
    );
    assert_eq!(
        parse_dash_xref_argument("  I \"A B\" C  "),
        Some(DashXrefArgument::Insert(vec![
            "A B".to_string(),
            "C".to_string()
        ]))
    );
    // Duplicates are kept for the application to apply once.
    assert_eq!(
        parse_dash_xref_argument("INSERT XREF-A XREF-A"),
        Some(DashXrefArgument::Insert(vec![
            "XREF-A".to_string(),
            "XREF-A".to_string()
        ]))
    );
    assert_eq!(parse_dash_xref_argument("INSERT"), None);
    assert_eq!(parse_dash_xref_argument("INSERT \"\""), None);
    assert_eq!(parse_dash_xref_argument("INSERT \"unbalanced"), None);
    assert_eq!(parse_dash_xref_argument("I"), None);
    // Attach's tail `INSERT x y [z]` option still parses as part of ATTACH,
    // not as the top-level INSERT action.
    assert!(matches!(
        parse_dash_xref_argument("ATTACH SITE site.dxf INSERT 1 2 3"),
        Some(DashXrefArgument::Attach { .. })
    ));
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
    assert_eq!(parse_dash_xref_argument("RELOAD"), None);
    assert_eq!(parse_dash_xref_argument("RELOAD \"\""), None);
    assert_eq!(parse_dash_xref_argument("RELOAD \"unbalanced"), None);
    assert_eq!(parse_dash_xref_argument("R"), None);
    assert_eq!(parse_dash_xref_argument("PATH XREF-A"), None);
    assert_eq!(parse_dash_xref_argument("PATH XREF-A new.dwg extra"), None);
    assert_eq!(parse_dash_xref_argument("PATH \"\" new.dwg"), None);
    assert_eq!(parse_dash_xref_argument("PATH XREF-A \"\""), None);
    assert_eq!(parse_dash_xref_argument("PATH XREF-A \"unbalanced"), None);
    // Attach needs a name and a path; an option with a missing value or an
    // unknown keyword is outside the grammar.
    assert_eq!(parse_dash_xref_argument("ATTACH"), None);
    assert_eq!(parse_dash_xref_argument("ATTACH XREF-A"), None);
    assert_eq!(parse_dash_xref_argument("ATTACH \"\" new.dwg"), None);
    assert_eq!(parse_dash_xref_argument("ATTACH XREF-A \"\""), None);
    assert_eq!(
        parse_dash_xref_argument("ATTACH \"unbalanced new.dwg"),
        None
    );
    assert_eq!(
        parse_dash_xref_argument("ATTACH XREF-A new.dwg SCALE"),
        None
    );
    assert_eq!(
        parse_dash_xref_argument("ATTACH XREF-A new.dwg SCALE bad"),
        None
    );
    assert_eq!(
        parse_dash_xref_argument("ATTACH XREF-A new.dwg SCALE 2 SCALE 3"),
        None
    );
    assert_eq!(
        parse_dash_xref_argument("ATTACH XREF-A new.dwg ROTATE"),
        None
    );
    assert_eq!(
        parse_dash_xref_argument("ATTACH XREF-A new.dwg INSERT 1"),
        None
    );
    assert_eq!(
        parse_dash_xref_argument("ATTACH XREF-A new.dwg INSERT 1 2 3 4"),
        None
    );
    assert_eq!(
        parse_dash_xref_argument("ATTACH XREF-A new.dwg ATTACH OVERLAY"),
        None
    );
    assert_eq!(
        parse_dash_xref_argument("ATTACH XREF-A new.dwg BOGUS"),
        None
    );
    assert_eq!(
        parse_dash_xref_argument("ATTACH XREF-A new.dwg SCALE NaN"),
        None
    );
    assert_eq!(
        parse_dash_xref_argument("ATTACH XREF-A new.dwg INSERT 1 NaN"),
        None
    );
    let reason = invalid_dash_xref_argument_reason("-XREF DETACH");
    assert!(reason.contains("xref.detach_invalid_argument"), "{reason}");
    assert!(reason.contains("Nothing was changed"), "{reason}");
    assert!(reason.contains("UNLOAD"), "{reason}");
    assert!(reason.contains("BIND"), "{reason}");
    assert!(reason.contains("INSERT <name...>"), "{reason}");
    assert!(reason.contains("RELOAD"), "{reason}");
    assert!(reason.contains("PATH"), "{reason}");
    assert!(reason.contains("ATTACH"), "{reason}");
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
            path_type: None,
        })
    );
    assert_eq!(
        parse_dash_xref_argument("path \"SITE PLAN\" \"refs\\new file.dwg\""),
        Some(DashXrefArgument::Path {
            name: "SITE PLAN".to_string(),
            path: "refs\\new file.dwg".to_string(),
            path_type: None,
        })
    );
    assert_eq!(
        parse_dash_xref_argument("  P \"A B\" C  "),
        Some(DashXrefArgument::Path {
            name: "A B".to_string(),
            path: "C".to_string(),
            path_type: None,
        })
    );
}

#[test]
fn parses_attach_defaults_options_and_quotes() {
    assert_eq!(
        parse_dash_xref_argument("ATTACH XREF-A refs/base.dxf"),
        Some(DashXrefArgument::Attach {
            name: "XREF-A".to_string(),
            path: "refs/base.dxf".to_string(),
            overlay: false,
            scale: [1.0, 1.0, 1.0],
            rotation_degrees: 0.0,
            insertion: [0.0, 0.0, 0.0],
            path_type: None,
        })
    );
    assert_eq!(
        parse_dash_xref_argument(
            "attach \"SITE PLAN\" \"refs\\site plan.dwg\" OVERLAY SCALE 2.5 ROTATE -30 INSERT 10 20"
        ),
        Some(DashXrefArgument::Attach {
            name: "SITE PLAN".to_string(),
            path: "refs\\site plan.dwg".to_string(),
            overlay: true,
            scale: [2.5, 2.5, 2.5],
            rotation_degrees: -30.0,
            insertion: [10.0, 20.0, 0.0],
            path_type: None,
        })
    );
    assert_eq!(
        parse_dash_xref_argument("  A \"A B\" C ATTACH SCALE 2 INSERT 1.5 2.5 ROTATE 45  "),
        Some(DashXrefArgument::Attach {
            name: "A B".to_string(),
            path: "C".to_string(),
            overlay: false,
            scale: [2.0, 2.0, 2.0],
            rotation_degrees: 45.0,
            insertion: [1.5, 2.5, 0.0],
            path_type: None,
        })
    );
}

#[test]
fn parses_per_axis_scale_and_three_dimensional_insertion() {
    // `SCALE sx sy sz` applies independent factors; `INSERT x y z` carries Z.
    assert_eq!(
        parse_dash_xref_argument("ATTACH SITE site.dxf SCALE 2 3 4 INSERT 10 20 30"),
        Some(DashXrefArgument::Attach {
            name: "SITE".to_string(),
            path: "site.dxf".to_string(),
            overlay: false,
            scale: [2.0, 3.0, 4.0],
            rotation_degrees: 0.0,
            insertion: [10.0, 20.0, 30.0],
            path_type: None,
        })
    );
    assert_eq!(
        parse_dash_xref_argument(
            "attach \"SITE PLAN\" \"refs\\site.dwg\" OVERLAY SCALE 0.5 1.5 2.5 ROTATE -30 \
             INSERT -1.5 2.5 3.5"
        ),
        Some(DashXrefArgument::Attach {
            name: "SITE PLAN".to_string(),
            path: "refs\\site.dwg".to_string(),
            overlay: true,
            scale: [0.5, 1.5, 2.5],
            rotation_degrees: -30.0,
            insertion: [-1.5, 2.5, 3.5],
            path_type: None,
        })
    );
    // The original uniform `SCALE s` fills all three axes; the original
    // `INSERT x y` keeps `Z = 0`.
    assert_eq!(
        parse_dash_xref_argument("ATTACH SITE site.dxf SCALE 2 INSERT 1 2"),
        Some(DashXrefArgument::Attach {
            name: "SITE".to_string(),
            path: "site.dxf".to_string(),
            overlay: false,
            scale: [2.0, 2.0, 2.0],
            rotation_degrees: 0.0,
            insertion: [1.0, 2.0, 0.0],
            path_type: None,
        })
    );
    // Mixed per-axis scale with the two-value insertion and vice versa.
    assert_eq!(
        parse_dash_xref_argument("ATTACH SITE site.dxf SCALE 2 3 4 INSERT 1 2"),
        Some(DashXrefArgument::Attach {
            name: "SITE".to_string(),
            path: "site.dxf".to_string(),
            overlay: false,
            scale: [2.0, 3.0, 4.0],
            rotation_degrees: 0.0,
            insertion: [1.0, 2.0, 0.0],
            path_type: None,
        })
    );
    assert_eq!(
        parse_dash_xref_argument("ATTACH SITE site.dxf INSERT 1 2 3 SCALE 2"),
        Some(DashXrefArgument::Attach {
            name: "SITE".to_string(),
            path: "site.dxf".to_string(),
            overlay: false,
            scale: [2.0, 2.0, 2.0],
            rotation_degrees: 0.0,
            insertion: [1.0, 2.0, 3.0],
            path_type: None,
        })
    );
    // Two values are neither the uniform nor the per-axis spelling; extra
    // values after a complete option are unknown tokens.
    assert_eq!(
        parse_dash_xref_argument("ATTACH SITE site.dxf SCALE 2 3"),
        None
    );
    assert_eq!(
        parse_dash_xref_argument("ATTACH SITE site.dxf SCALE 2 3 4 5"),
        None
    );
    assert_eq!(
        parse_dash_xref_argument("ATTACH SITE site.dxf INSERT 1 2 3 4"),
        None
    );
    assert_eq!(
        parse_dash_xref_argument("ATTACH SITE site.dxf SCALE 2 3 NaN"),
        None
    );
    assert_eq!(
        parse_dash_xref_argument("ATTACH SITE site.dxf INSERT 1 2 NaN"),
        None
    );
    assert_eq!(
        parse_dash_xref_argument("ATTACH SITE site.dxf SCALE 2 3 4 SCALE 5 6 7"),
        None
    );
    assert_eq!(
        parse_dash_xref_argument("ATTACH SITE site.dxf INSERT 1 2 3 INSERT 4 5 6"),
        None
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
        typed_command_argument("-XREF BIND XREF-A"),
        Some((DASH_XREF_SELECTOR, "BIND XREF-A"))
    );
    assert_eq!(
        typed_command_argument("-XREF B \"SITE PLAN\" OTHER"),
        Some((DASH_XREF_SELECTOR, "B \"SITE PLAN\" OTHER"))
    );
    assert_eq!(
        typed_command_argument("-XREF INSERT XREF-A"),
        Some((DASH_XREF_SELECTOR, "INSERT XREF-A"))
    );
    assert_eq!(
        typed_command_argument("-XREF I \"SITE PLAN\" OTHER"),
        Some((DASH_XREF_SELECTOR, "I \"SITE PLAN\" OTHER"))
    );
    assert_eq!(
        crate::shell::check_command(true, false, 0, "-XREF INSERT XREF-A").as_deref(),
        Ok("-XREF INSERT XREF-A")
    );
    assert_eq!(
        crate::shell::check_command(true, false, 0, "-XREF BIND XREF-A").as_deref(),
        Ok("-XREF BIND XREF-A")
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
    assert_eq!(
        typed_command_argument("-XREF ATTACH XREF-A refs/base.dxf"),
        Some((DASH_XREF_SELECTOR, "ATTACH XREF-A refs/base.dxf"))
    );
    assert_eq!(
        typed_command_argument("-XREF A \"SITE PLAN\" \"refs\\site plan.dwg\" OVERLAY SCALE 2"),
        Some((
            DASH_XREF_SELECTOR,
            "A \"SITE PLAN\" \"refs\\site plan.dwg\" OVERLAY SCALE 2"
        ))
    );
    assert_eq!(
        typed_command_argument("-XREF ATTACH SITE site.dxf SCALE 2 3 4 INSERT 1 2 3"),
        Some((
            DASH_XREF_SELECTOR,
            "ATTACH SITE site.dxf SCALE 2 3 4 INSERT 1 2 3"
        ))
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
        crate::shell::check_command(true, false, 0, "-XREF ATTACH XREF-A refs/base.dxf").as_deref(),
        Ok("-XREF ATTACH XREF-A refs/base.dxf")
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

#[test]
fn parses_the_optional_pathtype_on_attach_and_path_and_refuses_unknown_tokens() {
    use cad_app::XrefPathType;
    assert_eq!(
        parse_dash_xref_argument("ATTACH SITE site.dxf PATHTYPE RELATIVE"),
        Some(DashXrefArgument::Attach {
            name: "SITE".to_string(),
            path: "site.dxf".to_string(),
            overlay: false,
            scale: [1.0, 1.0, 1.0],
            rotation_degrees: 0.0,
            insertion: [0.0, 0.0, 0.0],
            path_type: Some(XrefPathType::Relative),
        })
    );
    assert_eq!(
        parse_dash_xref_argument("ATTACH SITE site.dxf OVERLAY SCALE 2 PATHTYPE NONE"),
        Some(DashXrefArgument::Attach {
            name: "SITE".to_string(),
            path: "site.dxf".to_string(),
            overlay: true,
            scale: [2.0, 2.0, 2.0],
            rotation_degrees: 0.0,
            insertion: [0.0, 0.0, 0.0],
            path_type: Some(XrefPathType::None),
        })
    );
    assert_eq!(
        parse_dash_xref_argument("ATTACH SITE site.dxf PATHTYPE full"),
        Some(DashXrefArgument::Attach {
            name: "SITE".to_string(),
            path: "site.dxf".to_string(),
            overlay: false,
            scale: [1.0, 1.0, 1.0],
            rotation_degrees: 0.0,
            insertion: [0.0, 0.0, 0.0],
            path_type: Some(XrefPathType::Full),
        }),
        "the PATHTYPE token is case-insensitive"
    );
    assert_eq!(
        parse_dash_xref_argument("PATH XREF-A refs/new.dwg PATHTYPE FULL"),
        Some(DashXrefArgument::Path {
            name: "XREF-A".to_string(),
            path: "refs/new.dwg".to_string(),
            path_type: Some(XrefPathType::Full),
        })
    );
    assert_eq!(
        parse_dash_xref_argument("PATH XREF-A refs/new.dwg PATHTYPE relative"),
        Some(DashXrefArgument::Path {
            name: "XREF-A".to_string(),
            path: "refs/new.dwg".to_string(),
            path_type: Some(XrefPathType::Relative),
        })
    );
    for bad in [
        "ATTACH SITE site.dxf PATHTYPE",
        "ATTACH SITE site.dxf PATHTYPE BOGUS",
        "ATTACH SITE site.dxf PATHTYPE FULL PATHTYPE NONE",
        "PATH XREF-A refs/new.dwg PATHTYPE",
        "PATH XREF-A refs/new.dwg PATHTYPE BOGUS",
        "PATH XREF-A refs/new.dwg BOGUS FULL",
    ] {
        assert_eq!(
            parse_dash_xref_argument(bad),
            None,
            "{bad} is outside the grammar"
        );
    }
}
