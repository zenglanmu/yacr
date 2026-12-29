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
