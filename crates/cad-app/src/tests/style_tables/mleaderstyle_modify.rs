
// ---------------------------------------------------------------------------
// Extended minor-70 fields: MODIFY grammar, refusal and NEW copy
// ---------------------------------------------------------------------------
#[test]
pub(crate) fn mleaderstyle_modify_writes_every_extended_field_and_refuses_bad_values() {
    let (mut app, mut session) = style_app();
    mleader_command(
        &mut app,
        &mut session,
        StyleTableOp::Create {
            name: "Fancy".into(),
            from: None,
        },
    )
    .expect("MLEADERSTYLE NEW");

    let extended: Vec<(String, String)> = vec![
        ("LEADER_COLOR".into(), "3".into()),
        ("LEADER_LINETYPE".into(), "BYLAYER".into()),
        ("LEADER_LINEWEIGHT".into(), "0.50".into()),
        ("ARROWHEAD_BLOCK".into(), "PART".into()),
        ("BREAK_SIZE".into(), "0.25".into()),
        ("MAX_LEADER_POINTS".into(), "4".into()),
        ("FIRST_SEGMENT_ANGLE".into(), "15".into()),
        ("SECOND_SEGMENT_ANGLE".into(), "30".into()),
        ("AUTO_LANDING".into(), "OFF".into()),
        ("ANNOTATIVE".into(), "ON".into()),
        ("SCALE_FACTOR".into(), "2".into()),
        ("DEFAULT_TEXT".into(), "A note".into()),
        ("TEXT_COLOR".into(), "#112233".into()),
        ("ALWAYS_LEFT_JUSTIFY".into(), "ON".into()),
        ("FRAME_TEXT".into(), "ON".into()),
        ("RIGHT_ATTACHMENT".into(), "2".into()),
        ("TOP_ATTACHMENT".into(), "9".into()),
        ("BOTTOM_ATTACHMENT".into(), "10".into()),
        ("BLOCK_NAME".into(), "PART".into()),
        ("BLOCK_CONNECTION".into(), "1".into()),
        ("BLOCK_COLOR".into(), "BYLAYER".into()),
        ("BLOCK_SCALE".into(), "0.5".into()),
    ];
    mleader_command(
        &mut app,
        &mut session,
        StyleTableOp::Modify {
            name: "Fancy".into(),
            assignments: extended,
        },
    )
    .expect("MLEADERSTYLE MODIFY extended");
    let row = drawing(&app)
        .mleader_style_by_name("Fancy")
        .unwrap()
        .clone();
    assert_eq!(row.leader_color.index, Some(3));
    assert_eq!(row.leader_linetype, "ByLayer");
    assert_eq!(row.leader_lineweight, "0.50");
    assert_eq!(row.arrowhead_block, "PART");
    assert!((row.break_size - 0.25).abs() < 1e-12);
    assert_eq!(row.max_leader_points, 4);
    assert!((row.first_segment_angle - 15.0).abs() < 1e-12);
    assert!((row.second_segment_angle - 30.0).abs() < 1e-12);
    assert!(!row.enable_landing);
    assert!(row.annotative);
    assert!((row.scale_factor - 2.0).abs() < 1e-12);
    assert_eq!(row.default_text, "A note");
    assert_eq!(row.text_color.true_color, Some(0x112233));
    assert!(row.text_always_left);
    assert!(row.text_frame);
    assert_eq!(row.right_attachment, 2);
    assert_eq!(row.top_attachment, 9);
    assert_eq!(row.bottom_attachment, 10);
    assert_eq!(row.block_name, "PART");
    assert_eq!(row.block_connection, 1);
    assert_eq!(row.block_color.index, Some(256));
    assert!((row.block_scale - 0.5).abs() < 1e-12);

    // Every refusal is named, writes nothing and adds no undo step.
    let before_revision = revision(&app);
    let before_undo = undo_depth(&app);
    for (field, value, code) in [
        ("BREAK_SIZE", "-1", "dimstyle.value_range"),
        ("MAX_LEADER_POINTS", "-1", "mleaderstyle.value_range"),
        ("SCALE_FACTOR", "0", "dimstyle.value_range"),
        ("BLOCK_SCALE", "0", "dimstyle.value_range"),
        ("RIGHT_ATTACHMENT", "11", "mleaderstyle.value_range"),
        ("TOP_ATTACHMENT", "2.5", "dimstyle.value_integer"),
        ("AUTO_LANDING", "MAYBE", "dimstyle.value_boolean"),
        ("LEADER_COLOR", "Red", "mleaderstyle.value_color"),
        ("TEXT_COLOR", "#12345", "mleaderstyle.value_color"),
        ("BLOCK_CONNECTION", "2", "mleaderstyle.value_range"),
        ("BLOCK_NAME", "MISSING", "mleaderstyle.unknown_block"),
        ("ARROWHEAD_BLOCK", "MISSING", "mleaderstyle.unknown_block"),
        (
            "LEADER_LINETYPE",
            "MISSING",
            "mleaderstyle.unknown_linetype",
        ),
        ("LEADER_LINEWEIGHT", "nope", "mleaderstyle.value_lineweight"),
    ] {
        let error = mleader_command(
            &mut app,
            &mut session,
            StyleTableOp::Modify {
                name: "Fancy".into(),
                assignments: vec![(field.into(), value.into())],
            },
        )
        .unwrap_err();
        let text = format!("{error}");
        assert!(text.contains(code), "{field}={value}: {text}");
        assert_eq!(revision(&app), before_revision, "{field}=\"{value}\" wrote");
        assert_eq!(
            undo_depth(&app),
            before_undo,
            "{field}=\"{value}\" added undo"
        );
    }

    // NEW copies every extended column from the base row.
    mleader_command(
        &mut app,
        &mut session,
        StyleTableOp::Create {
            name: "Copy".into(),
            from: Some("Fancy".into()),
        },
    )
    .expect("MLEADERSTYLE NEW from base");
    let copy = drawing(&app).mleader_style_by_name("Copy").unwrap();
    assert_eq!(copy.leader_color, row.leader_color);
    assert_eq!(copy.leader_linetype, row.leader_linetype);
    assert_eq!(copy.arrowhead_block, row.arrowhead_block);
    assert!((copy.break_size - row.break_size).abs() < 1e-12);
    assert_eq!(copy.max_leader_points, row.max_leader_points);
    assert_eq!(copy.enable_landing, row.enable_landing);
    assert_eq!(copy.annotative, row.annotative);
    assert_eq!(copy.default_text, row.default_text);
    assert_eq!(copy.text_color, row.text_color);
    assert_eq!(copy.bottom_attachment, row.bottom_attachment);
    assert_eq!(copy.block_name, row.block_name);
    assert_eq!(copy.block_color, row.block_color);
    assert!((copy.block_scale - row.block_scale).abs() < 1e-12);
}
