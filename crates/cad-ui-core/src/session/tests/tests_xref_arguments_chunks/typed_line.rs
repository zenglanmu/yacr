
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
