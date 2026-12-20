#![allow(unused_imports, unused_macros)]
use super::*;

const KEY: &str = "4c2f2e0a5f3d9b7c1e8a6d4b2c0f9e71.png";

#[test]
pub(crate) fn new_material_creates_a_fresh_row_in_one_undo_step() {
    let (mut app, mut session) = app_with(vec![line(7)], None);
    let before = revision(&app);
    let outcome = edit_material(
        &mut app,
        &mut session,
        MaterialCommand::New {
            name: "Steel".into(),
            color: [10, 20, 30],
            transparency: 0.25,
        },
    )
    .expect("MATERIAL NEW");
    let row = materials(&app)
        .resolve("Steel")
        .cloned()
        .expect("the new row");
    assert_eq!(row.color, [10, 20, 30]);
    assert!((row.transparency - 0.25).abs() < 1e-12);
    assert!(row.texture.is_none());
    assert!(materials(&app).assignments().is_empty());
    assert!(materials(&app).face_assignments().is_empty());
    assert_eq!(revision(&app), Revision(before.0 + 1));
    let diagnostic = outcome
        .diagnostics
        .iter()
        .find(|diagnostic| diagnostic.code == "material.edited")
        .expect("the write is named");
    assert!(
        diagnostic.message.contains("MATERIAL NEW Steel"),
        "{}",
        diagnostic.message
    );
    app.execute(&mut session, command(CommandId::Undo, CommandPayload::None))
        .expect("undo");
    assert!(materials(&app).resolve("Steel").is_none());
}

#[test]
pub(crate) fn new_and_copy_refusals_are_named_and_write_nothing() {
    let (mut app, mut session) = app_with(vec![line(7)], None);
    edit_material(
        &mut app,
        &mut session,
        MaterialCommand::New {
            name: "Steel".into(),
            color: [10, 20, 30],
            transparency: 0.0,
        },
    )
    .expect("fixture row");
    let before = revision(&app);
    let depth = app.history[&DocumentId(1)].undo_depth();
    let too_long = "M".repeat(cad_domain::material::MAX_MATERIAL_NAME_CHARS + 1);
    let cases: Vec<(MaterialCommand, &str)> = vec![
        (
            MaterialCommand::New {
                name: "Steel".into(),
                color: [1, 2, 3],
                transparency: 0.0,
            },
            "material.duplicate_name:",
        ),
        (
            MaterialCommand::New {
                name: "steel".into(),
                color: [1, 2, 3],
                transparency: 0.0,
            },
            "material.duplicate_name:",
        ),
        (
            MaterialCommand::New {
                name: "   ".into(),
                color: [1, 2, 3],
                transparency: 0.0,
            },
            "material.name_invalid:",
        ),
        (
            MaterialCommand::New {
                name: too_long.clone(),
                color: [1, 2, 3],
                transparency: 0.0,
            },
            "material.name_invalid:",
        ),
        (
            MaterialCommand::New {
                name: "Wet".into(),
                color: [1, 2, 3],
                transparency: 1.5,
            },
            "material.transparency_invalid:",
        ),
        (
            MaterialCommand::Copy {
                name: "Steel".into(),
                new_name: "Steel".into(),
            },
            "material.duplicate_name:",
        ),
        (
            MaterialCommand::Copy {
                name: "Steel".into(),
                new_name: "steel".into(),
            },
            "material.duplicate_name:",
        ),
        (
            MaterialCommand::Copy {
                name: "Missing".into(),
                new_name: "Copy".into(),
            },
            "material.unknown:",
        ),
        (
            MaterialCommand::Copy {
                name: "Missing".into(),
                new_name: too_long,
            },
            "material.unknown:",
        ),
    ];
    for (edit, prefix) in cases {
        let text = refusal_text(edit_material(&mut app, &mut session, edit).unwrap_err());
        assert!(text.starts_with(prefix), "{prefix} expected, got {text}");
    }
    // `COPY <target>` with a bad target name is refused by the domain rules
    // before the table write, never silently trimmed into a valid row.
    let text = refusal_text(
        edit_material(
            &mut app,
            &mut session,
            MaterialCommand::Copy {
                name: "Steel".into(),
                new_name: "   ".into(),
            },
        )
        .unwrap_err(),
    );
    assert!(text.starts_with("material.name_invalid:"), "{text}");
    assert_eq!(revision(&app), before);
    assert_eq!(app.history[&DocumentId(1)].undo_depth(), depth);
    assert_eq!(materials(&app).len(), 1);
}

#[test]
pub(crate) fn copy_material_copies_values_and_texture_without_assignments() {
    let (mut app, mut session) = app_with_textures(vec![line(7)], &[KEY]);
    edit_material(
        &mut app,
        &mut session,
        MaterialCommand::New {
            name: "Source".into(),
            color: [7, 8, 9],
            transparency: 0.4,
        },
    )
    .expect("new");
    edit_material(
        &mut app,
        &mut session,
        MaterialCommand::Texture {
            name: "Source".into(),
            texture: Some(KEY.into()),
        },
    )
    .expect("texture");
    select(&mut app, &mut session, &[7]);
    paint(&mut app, &mut session, "Source").expect("paint");
    let source_seq = materials(&app).resolve("Source").unwrap().seq;
    let before = revision(&app);
    let outcome = edit_material(
        &mut app,
        &mut session,
        MaterialCommand::Copy {
            name: "Source".into(),
            new_name: "Copy".into(),
        },
    )
    .expect("MATERIAL COPY");
    let copy = materials(&app).resolve("Copy").cloned().expect("the copy");
    assert_ne!(copy.seq, source_seq);
    assert_eq!(copy.color, [7, 8, 9]);
    assert!((copy.transparency - 0.4).abs() < 1e-12);
    assert_eq!(copy.texture.as_deref(), Some(KEY));
    // The source keeps its paint; the copy starts with no entity/face paint.
    assert_eq!(
        materials(&app).assignments()[&EntityId(7)],
        source_seq,
        "the source keeps its assignment"
    );
    assert_eq!(materials(&app).assignments().len(), 1);
    assert!(materials(&app).face_assignments().is_empty());
    assert_eq!(revision(&app), Revision(before.0 + 1));
    let diagnostic = outcome
        .diagnostics
        .iter()
        .find(|diagnostic| diagnostic.code == "material.edited")
        .expect("the write is named");
    assert!(
        diagnostic.message.contains("MATERIAL COPY Source -> Copy"),
        "{}",
        diagnostic.message
    );
    app.execute(&mut session, command(CommandId::Undo, CommandPayload::None))
        .expect("undo");
    assert!(materials(&app).resolve("Copy").is_none());
    assert!(materials(&app).resolve("Source").is_some());
    assert_eq!(materials(&app).assignments()[&EntityId(7)], source_seq);
}

#[test]
pub(crate) fn copy_material_accepts_a_builtin_palette_source() {
    let (mut app, mut session) = app_with(vec![], None);
    edit_material(
        &mut app,
        &mut session,
        MaterialCommand::Copy {
            name: "Glass".into(),
            new_name: "Glass Copy".into(),
        },
    )
    .expect("copy a built-in");
    let row = materials(&app)
        .resolve("Glass Copy")
        .cloned()
        .expect("the copy");
    assert_eq!(row.color, [170, 220, 240]);
    assert!((row.transparency - 0.6).abs() < 1e-12);
    assert!(row.texture.is_none());
    assert!(materials(&app).assignments().is_empty());
}

#[test]
pub(crate) fn new_material_at_the_table_cap_is_refused_by_name() {
    let (mut app, mut session) = app_with(vec![], None);
    for index in 0..cad_domain::material::MATERIAL_CAP {
        edit_material(
            &mut app,
            &mut session,
            MaterialCommand::New {
                name: format!("M{index}"),
                color: [1, 2, 3],
                transparency: 0.0,
            },
        )
        .expect("fill");
    }
    let before = revision(&app);
    let depth = app.history[&DocumentId(1)].undo_depth();
    let text = refusal_text(
        edit_material(
            &mut app,
            &mut session,
            MaterialCommand::New {
                name: "Overflow".into(),
                color: [1, 2, 3],
                transparency: 0.0,
            },
        )
        .unwrap_err(),
    );
    assert!(text.starts_with("material.cap_exceeded:"), "{text}");
    let text = refusal_text(
        edit_material(
            &mut app,
            &mut session,
            MaterialCommand::Copy {
                name: "M0".into(),
                new_name: "Overflow Copy".into(),
            },
        )
        .unwrap_err(),
    );
    assert!(text.starts_with("material.cap_exceeded:"), "{text}");
    assert_eq!(revision(&app), before);
    assert_eq!(app.history[&DocumentId(1)].undo_depth(), depth);
    assert_eq!(materials(&app).len(), cad_domain::material::MATERIAL_CAP);
}

#[test]
pub(crate) fn matbrowseropen_and_mateditoropen_report_materials_without_writing() {
    let (mut app, mut session) = app_with(vec![line(7)], None);
    edit_material(
        &mut app,
        &mut session,
        MaterialCommand::New {
            name: "Steel".into(),
            color: [10, 20, 30],
            transparency: 0.0,
        },
    )
    .expect("fixture row");
    let before = revision(&app);
    let depth = app.history[&DocumentId(1)].undo_depth();
    session
        .switch_mode(AppMode::Viewer)
        .expect("Viewer is legal");
    for ext in [
        ExtendedCommandId::Matbrowseropen,
        ExtendedCommandId::Mateditoropen,
    ] {
        let outcome = app
            .execute(
                &mut session,
                command(CommandId::Extended(ext), CommandPayload::None),
            )
            .expect("the read-only report runs in Viewer too");
        let report = outcome
            .diagnostics
            .iter()
            .find(|diagnostic| diagnostic.code == "materials.listed")
            .expect("the report is named");
        assert!(report.message.contains("Steel"), "{}", report.message);
        assert_eq!(revision(&app), before);
        assert_eq!(app.history[&DocumentId(1)].undo_depth(), depth);
    }
}
