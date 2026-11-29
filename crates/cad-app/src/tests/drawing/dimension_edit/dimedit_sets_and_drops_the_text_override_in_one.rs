#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn dimedit_sets_and_drops_the_text_override_in_one_undo_each() {
    let (mut app, mut session) = dimension_edit_app();
    select(&mut session, &[DIM_A, DIM_B]);
    let before = revision(&app);

    let out = execute(
        &mut app,
        &mut session,
        CommandId::DimEdit,
        edit_payload(DimEditCommand::Text("<> mm".into())),
    )
    .unwrap();
    assert_eq!(out.objects.len(), 2);
    assert_eq!(
        stored(&app, DIM_A).text_override(),
        Some("<> mm"),
        "group 1 stores the template verbatim"
    );
    assert_eq!(
        stored(&app, DIM_A).measurement(),
        10.0,
        "the measurement is unchanged"
    );
    assert_eq!(revision(&app).0, before.0 + 1);
    assert_eq!(undo_depth(&app), 1);

    execute(
        &mut app,
        &mut session,
        CommandId::DimEdit,
        edit_payload(DimEditCommand::Reset),
    )
    .unwrap();
    assert_eq!(stored(&app, DIM_A).text_override(), None);
    assert_eq!(undo_depth(&app), 2);

    let out = execute(
        &mut app,
        &mut session,
        CommandId::DimEdit,
        edit_payload(DimEditCommand::Reset),
    )
    .unwrap();
    assert_eq!(out.diagnostics[0].code, "dimedit.unchanged");
    assert!(out.changes.is_none());
    assert_eq!(undo_depth(&app), 2);

    let error = execute(
        &mut app,
        &mut session,
        CommandId::DimEdit,
        edit_payload(DimEditCommand::Text("   ".into())),
    )
    .unwrap_err();
    assert!(format!("{error}").contains("dimedit.bad_text"), "{error}");
    assert_eq!(revision(&app).0, before.0 + 2);
}
#[test]
pub(crate) fn dimedit_homes_rotates_and_refuses_oblique_by_name() {
    let (mut app, mut session) = dimension_edit_app();
    select(&mut session, &[DIM_A]);
    let before = revision(&app);

    // ROTATE writes group 53 in radians and keeps the override untouched.
    execute(
        &mut app,
        &mut session,
        CommandId::DimEdit,
        edit_payload(DimEditCommand::Text("<> mm".into())),
    )
    .unwrap();
    execute(
        &mut app,
        &mut session,
        CommandId::DimEdit,
        edit_payload(DimEditCommand::Rotate { degrees: 30.0 }),
    )
    .unwrap();
    let dimension = stored(&app, DIM_A);
    assert!(approx(
        dimension.definition().text_rotation,
        30.0_f64.to_radians()
    ));
    assert_eq!(dimension.text_override(), Some("<> mm"));
    assert_eq!(undo_depth(&app), 2);

    // HOME restores only the derived position.
    execute(
        &mut app,
        &mut session,
        CommandId::DimTextEdit,
        text_edit_payload(DimTextEditCommand::Move { x: 3.0, y: 4.0 }),
    )
    .unwrap();
    execute(
        &mut app,
        &mut session,
        CommandId::DimEdit,
        edit_payload(DimEditCommand::Home),
    )
    .unwrap();
    let dimension = stored(&app, DIM_A);
    assert_eq!(dimension.definition().text_middle, point(0.0, 0.0));
    assert!(approx(
        dimension.definition().text_rotation,
        30.0_f64.to_radians()
    ));
    assert_eq!(dimension.text_override(), Some("<> mm"));
    let after_home = revision(&app).0;

    // OBLIQUE names the missing extension-line oblique field and writes nothing.
    let undo_before = undo_depth(&app);
    let error = execute(
        &mut app,
        &mut session,
        CommandId::DimEdit,
        edit_payload(DimEditCommand::Oblique { degrees: 15.0 }),
    )
    .unwrap_err();
    let text = format!("{error}");
    assert!(text.contains("dimedit.oblique_unsupported"), "{text}");
    assert!(text.contains("oblique"), "{text}");

    // A non-finite rotation is a named refusal too.
    let error = execute(
        &mut app,
        &mut session,
        CommandId::DimEdit,
        edit_payload(DimEditCommand::Rotate {
            degrees: f64::INFINITY,
        }),
    )
    .unwrap_err();
    assert!(
        format!("{error}").contains("dimedit.bad_rotation"),
        "{error}"
    );

    assert_eq!(revision(&app).0, after_home);
    assert_eq!(undo_depth(&app), undo_before);
    assert!(revision(&app).0 > before.0);
}
