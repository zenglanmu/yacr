
#[test]
fn the_insert_component_session_line_admits_options_and_names_the_grammar_refusal() {
    let session = blank_session();
    // A well-formed line (with or without the optional pairs) passes the
    // session grammar and reaches the host's block resolution: the blank demo
    // has no component block to place.
    for (argument, text) in [
        ("PART_A 10 20", "INSERTCOMPONENT PART_A 10 20"),
        ("PART_A 10 20 Z 5", "INSERTCOMPONENT PART_A 10 20 Z 5"),
        ("10 20 Z 5 ROTATE 90", "INSERTCOMPONENT 10 20 Z 5 ROTATE 90"),
        (
            "PART_A 10 20 SCALE 2",
            "INSERTCOMPONENT PART_A 10 20 SCALE 2",
        ),
        (
            "PART_A 10 20 Z 5 ROTATE 90 SCALE 2",
            "INSERTCOMPONENT PART_A 10 20 Z 5 ROTATE 90 SCALE 2",
        ),
        (
            "10 20 SCALE 2 ROTATE 90 Z 5",
            "INSERTCOMPONENT 10 20 SCALE 2 ROTATE 90 Z 5",
        ),
        (
            "Weldment Bracket 10 20 ROTATE 90 Z 5",
            "INSERTCOMPONENT Weldment Bracket 10 20 ROTATE 90 Z 5",
        ),
        ("Z 1 2", "INSERTCOMPONENT Z 1 2"),
        ("SCALE 1 2", "INSERTCOMPONENT SCALE 1 2"),
    ] {
        let error = session
            .insertcomponent_argument(argument, text)
            .unwrap_err();
        assert!(
            error.contains("insertcomponent.no_block"),
            "the valid line reaches the host: {text}: {error}"
        );
    }
    for (argument, text) in [
        ("", "INSERTCOMPONENT"),
        ("10 20 Z", "INSERTCOMPONENT 10 20 Z"),
        ("10 20 ROTATE", "INSERTCOMPONENT 10 20 ROTATE"),
        ("10 20 Z 5 Z 6", "INSERTCOMPONENT 10 20 Z 5 Z 6"),
        (
            "10 20 ROTATE 90 ROTATE 0",
            "INSERTCOMPONENT 10 20 ROTATE 90 ROTATE 0",
        ),
        ("10 20 Z NaN", "INSERTCOMPONENT 10 20 Z NaN"),
        ("10 20 ROTATE inf", "INSERTCOMPONENT 10 20 ROTATE inf"),
        ("10 20 FOO 5", "INSERTCOMPONENT 10 20 FOO 5"),
        ("10 20 SCALE", "INSERTCOMPONENT 10 20 SCALE"),
        ("10 20 SCALE NaN", "INSERTCOMPONENT 10 20 SCALE NaN"),
        ("10 20 SCALE inf", "INSERTCOMPONENT 10 20 SCALE inf"),
        (
            "10 20 SCALE 2 SCALE 3",
            "INSERTCOMPONENT 10 20 SCALE 2 SCALE 3",
        ),
    ] {
        let error = session
            .insertcomponent_argument(argument, text)
            .unwrap_err();
        assert!(
            error.contains("insertcomponent.invalid"),
            "the invalid line is named locally: {text}: {error}"
        );
        assert!(
            !error.contains("insertcomponent.no_block"),
            "the invalid line never reaches the host: {text}: {error}"
        );
    }
    let error = session
        .insertcomponent_argument("", "INSERTCOMPONENT")
        .unwrap_err();
    assert!(
        error.contains("[<name>] <x> <y> [Z <z>] [ROTATE <deg>] [SCALE <factor>]"),
        "the form message names the optional pairs: {error}"
    );
    // Non-positive SCALE is accepted by the finite-number grammar and refused
    // by the host before block resolution.
    for (argument, text) in [
        ("10 20 SCALE 0", "INSERTCOMPONENT 10 20 SCALE 0"),
        ("10 20 SCALE -2", "INSERTCOMPONENT 10 20 SCALE -2"),
    ] {
        let error = session
            .insertcomponent_argument(argument, text)
            .unwrap_err();
        assert!(
            error.contains("insertcomponent.scale"),
            "the host names the non-positive scale: {text}: {error}"
        );
        assert!(
            !error.contains("insertcomponent.no_block"),
            "the refused scale never reaches block resolution: {text}: {error}"
        );
    }
}

#[test]
fn the_explode_assembly_selector_and_direction_grammar_are_real() {
    assert_eq!(
        normalize_command("EXPLODEASSEMBLY"),
        Some(CommandId::Extended(ExtendedCommandId::ExplodeAssembly))
    );
    assert_eq!(
        normalize_command("explodeassembly"),
        Some(CommandId::Extended(ExtendedCommandId::ExplodeAssembly))
    );
    assert!(ARGUMENT_SELECTORS.contains(&"EXPLODEASSEMBLY"));
    assert_eq!(
        typed_command_argument("EXPLODEASSEMBLY 1 2 3"),
        Some(("EXPLODEASSEMBLY", "1 2 3"))
    );
    // The bare selector is not a typed line; it keeps the radial payload-free path.
    assert_eq!(typed_command_argument("EXPLODEASSEMBLY"), None);

    assert_eq!(
        parse_explodeassembly_argument("1 2 3"),
        Ok(ExplodeInput {
            dx: 1.0,
            dy: 2.0,
            dz: 3.0
        })
    );
    assert_eq!(
        parse_explodeassembly_argument("  -1.5  2.25\t-0.5 "),
        Ok(ExplodeInput {
            dx: -1.5,
            dy: 2.25,
            dz: -0.5
        })
    );
    assert_eq!(
        parse_explodeassembly_argument("0 0 0"),
        Ok(ExplodeInput {
            dx: 0.0,
            dy: 0.0,
            dz: 0.0
        }),
        "the zero vector is admitted by the grammar and refused by the host"
    );
    for refused in [
        "", "1", "1 2", "1 2 3 4", "1 x 3", "x 2 3", "1 2 NaN", "1 inf 3", "1 2 3e1",
    ] {
        assert!(
            parse_explodeassembly_argument(refused).is_err(),
            "{refused:?}"
        );
    }

    let session = blank_session();
    let error = session
        .explodeassembly_argument("1 2 3", "EXPLODEASSEMBLY 1 2 3")
        .unwrap_err();
    assert!(
        error.contains("explode.selection_required"),
        "a valid direction reaches the host selection gate: {error}"
    );
    let error = session
        .explodeassembly_argument("0 0 0", "EXPLODEASSEMBLY 0 0 0")
        .unwrap_err();
    assert!(
        error.contains("explode.direction_invalid"),
        "the zero vector is refused by the host: {error}"
    );
    let error = session
        .explodeassembly_argument("1 2", "EXPLODEASSEMBLY 1 2")
        .unwrap_err();
    assert!(
        error.starts_with("explode.argument:")
            && error.contains("EXPLODEASSEMBLY takes three finite numbers dx dy dz")
            && error.contains("got EXPLODEASSEMBLY 1 2"),
        "the grammar names the shape and echoes the line: {error}"
    );
    let error = session.command("EXPLODEASSEMBLY").unwrap_err();
    assert!(
        error.contains("explode.distance_invalid"),
        "a bare selector still reaches the radial host path: {error}"
    );
}

#[test]
fn the_mirror_component_selector_and_plane_grammar_are_real_and_work_only() {
    assert_eq!(
        normalize_command("MIRRORCOMPONENT"),
        Some(CommandId::MirrorComponent)
    );
    assert_eq!(
        normalize_command("mirrorcomponent"),
        Some(CommandId::MirrorComponent)
    );
    assert_eq!(
        canonical_command_name("MIRRORCOMPONENT"),
        Some("MIRRORCOMPONENT")
    );
    assert!(CommandId::MirrorComponent.requires_work_mode());
    assert!(ARGUMENT_SELECTORS.contains(&"MIRRORCOMPONENT"));
    // The bare selector is not a typed line; it reaches the host payload
    // refusal instead of guessing a plane.
    assert_eq!(typed_command_argument("MIRRORCOMPONENT"), None);
    assert_eq!(
        typed_command_argument("MIRRORCOMPONENT X 2.5"),
        Some(("MIRRORCOMPONENT", "X 2.5"))
    );

    assert_eq!(
        parse_mirrorcomponent_argument("X"),
        Ok(MirrorComponentInput {
            plane: WorldAxis::X,
            offset: None
        })
    );
    assert_eq!(
        parse_mirrorcomponent_argument("x"),
        Ok(MirrorComponentInput {
            plane: WorldAxis::X,
            offset: None
        }),
        "the plane token is case-insensitive"
    );
    assert_eq!(
        parse_mirrorcomponent_argument("Z 2.5"),
        Ok(MirrorComponentInput {
            plane: WorldAxis::Z,
            offset: Some(2.5)
        })
    );
    assert_eq!(
        parse_mirrorcomponent_argument("Y -3"),
        Ok(MirrorComponentInput {
            plane: WorldAxis::Y,
            offset: Some(-3.0)
        }),
        "a negative offset is admitted"
    );
    assert_eq!(
        parse_mirrorcomponent_argument("  y   +4.25 "),
        Ok(MirrorComponentInput {
            plane: WorldAxis::Y,
            offset: Some(4.25)
        })
    );
    for refused in [
        "", " ", "W", "XX", "X Y", "X 1 2", "X abc", "X NaN", "X inf", "X 1e3", "X 5.", "X .5",
    ] {
        assert!(
            parse_mirrorcomponent_argument(refused).is_err(),
            "{refused:?}"
        );
    }
    let too_large = format!("X {}", "9".repeat(400));
    assert!(
        parse_mirrorcomponent_argument(&too_large).is_err(),
        "a magnitude that overflows to a non-finite f64 is refused"
    );

    let session = blank_session();
    let error = session
        .mirrorcomponent_argument("X", "MIRRORCOMPONENT X")
        .unwrap_err();
    assert!(
        error.contains("mirrorcomponent.selection"),
        "a valid line reaches the host selection gate: {error}"
    );
    let error = session
        .mirrorcomponent_argument("W", "MIRRORCOMPONENT W")
        .unwrap_err();
    assert!(
        error.contains("mirrorcomponent.argument"),
        "the grammar refusal is named locally: {error}"
    );
}
