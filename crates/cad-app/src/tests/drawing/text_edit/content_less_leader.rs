#![allow(unused_imports, unused_macros)]
use super::*;

/// A content-less MULTILEADER (the migrated `172 = 0` shape).
pub(crate) fn content_less_leader() -> SemanticGeometry {
    let (geometry, _) = MultiLeaderGeometry::from_import(MultiLeaderParts {
        style: MLeaderStyleValues {
            path_type: MLeaderPathType::StraightLineSegments,
            enable_landing: true,
            enable_dogleg: true,
            landing_distance: 2.0,
            landing_gap: 0.1,
            arrowhead_size: 0.5,
            text_height: 0.2,
            text_style: StyleId(0),
            text_style_name: "Standard".into(),
            text_font: None,
            scale_factor: 1.0,
            text_angle_type: MLeaderTextAngle::Horizontal,
        },
        style_name: "Standard".into(),
        override_mask: 0,
        content: MLeaderContent::None,
        text: MLeaderText {
            string: String::new(),
            location: p3(10.0, 5.0, 0.0),
            rotation: 0.0,
            height: 0.2,
            width: 0.0,
            attachment_point: 2,
            left_attachment: 2,
        },
        roots: vec![MLeaderRoot {
            leader_index: 0,
            landing_point: p3(10.0, 5.0, 0.0),
            dogleg_vector: p3(1.0, 0.0, 0.0),
            dogleg_length: 2.0,
        }],
        lines: vec![MLeaderLine {
            root_index: 0,
            index: 0,
            points: vec![p3(0.0, 0.0, 0.0), p3(8.0, 0.0, 0.0)],
            path_type: MLeaderPathType::StraightLineSegments,
            override_flags: 0,
            arrowhead_size: 0.5,
            arrowhead_handle: None,
        }],
        reserved: MLeaderReserved::default(),
        plane: PlaneFrame::default(),
    });
    SemanticGeometry::MultiLeader(Box::new(geometry))
}
pub(crate) fn text_of(app: &Application, id: u128) -> String {
    match stored_entity(app, id).geometry {
        SemanticGeometry::Text { text, .. } => text,
        other => panic!("expected text, got {other:?}"),
    }
}
/// The stored MULTILEADER and its display's text children.
pub(crate) fn leader_state(app: &Application, id: u128) -> (MultiLeaderGeometry, Vec<String>) {
    match stored_entity(app, id).geometry {
        SemanticGeometry::MultiLeader(leader) => {
            let texts = leader
                .display()
                .iter()
                .filter_map(|child| match child {
                    SemanticGeometry::Text { text, .. } => Some(text.clone()),
                    _ => None,
                })
                .collect();
            (*leader, texts)
        }
        other => panic!("expected a multileader, got {other:?}"),
    }
}
#[test]
pub(crate) fn textedit_on_a_multileader_writes_one_transaction_and_a_consistent_display() {
    let (mut app, mut session) = text_app();
    let created = execute(
        &mut app,
        &mut session,
        CommandId::MLeader,
        CommandPayload::MLeader {
            arrow: p3(0.0, 0.0, 0.0),
            landing: p3(10.0, 2.0, 0.0),
            bends: None,
            text: "OLD".into(),
            style_name: None,
            dogleg_length: None,
            dogleg_angle: None,
            attachment: None,
            text_angle: None,
            path_type: None,
            content: None,
        },
    )
    .unwrap();
    let entity = created.objects[0].0;
    let (before, before_texts) = leader_state(&app, entity);
    assert_eq!(before_texts, vec!["OLD".to_string()]);
    let rev = revision(&app);
    let undo = app.history[&DocumentId(1)].undo_depth();

    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::TextEdit,
        CommandPayload::TextEdit {
            target: ref_of(entity),
            text: "NEW".into(),
        },
    )
    .unwrap();

    assert_eq!(outcome.objects, vec![ObjectId(entity)]);
    let changes = outcome.changes.expect("change set");
    assert_eq!(changes.before, rev);
    assert_eq!(changes.after.0, rev.0 + 1, "exactly one revision bump");
    assert_eq!(changes.changes.len(), 1, "one transaction");
    assert_eq!(
        app.history[&DocumentId(1)].undo_depth(),
        undo + 1,
        "one undo step"
    );

    let (after, after_texts) = leader_state(&app, entity);
    assert_eq!(after.text().string, "NEW");
    // The invariant `update_entity` does not enforce: the stored display was
    // rebuilt, so it shows the new string instead of the old one.
    assert_eq!(after_texts, vec!["NEW".to_string()]);
    assert_eq!(after.display().len(), before.display().len());
    // Nothing else changed.
    assert_eq!(after.override_mask(), before.override_mask());
    assert_eq!(after.style(), before.style());
    assert_eq!(after.style_name(), before.style_name());
    assert_eq!(after.text().width, before.text().width);
    assert_eq!(after.text().location, before.text().location);
    assert_eq!(after.text().rotation, before.text().rotation);
    assert_eq!(after.text().height, before.text().height);
    assert_eq!(
        after.text().attachment_point,
        before.text().attachment_point
    );
    assert_eq!(after.text().left_attachment, before.text().left_attachment);
    assert_eq!(after.roots(), before.roots());
    assert_eq!(after.lines(), before.lines());

    // Undo restores both the string and the derived display.
    execute(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .unwrap();
    let (undone, undone_texts) = leader_state(&app, entity);
    assert_eq!(undone.text().string, "OLD");
    assert_eq!(undone_texts, vec!["OLD".to_string()]);
}
#[test]
pub(crate) fn textedit_refuses_a_content_less_multileader_by_name() {
    let mut b = DrawingDatabaseBuilder::new(DatabaseId(1));
    b.insert_layer(Layer {
        id: LayerId(0),
        name: "0".into(),
        visible: true,
    })
    .unwrap();
    b.insert_entity(ent(7, content_less_leader(), 0)).unwrap();
    let drawing = b.finish().unwrap();
    let mut app = Application::new();
    app.workspace.documents.insert(
        DocumentId(1),
        Document {
            id: DocumentId(1),
            drawing: Arc::new(drawing),
            identity: DocumentIdentity::Sha256([9u8; 32]),
            units: UnitContext::drawing_units(),
            resource_keys: Vec::new(),
            compat: Vec::new(),
            sources: Vec::new(),
            persistence: crate::PersistenceState::untitled(),
        },
    );
    app.workspace.viewports.insert(
        ViewportId(1),
        Viewport::new(ViewportId(1), DocumentId(1), [800.0, 600.0]),
    );
    let mut session = SessionState::new(DocumentId(1), AppMode::Work);
    let rev = revision(&app);

    let error = execute(
        &mut app,
        &mut session,
        CommandId::TextEdit,
        CommandPayload::TextEdit {
            target: ref_of(7),
            text: "NEW".into(),
        },
    )
    .unwrap_err();
    let message = format!("{error:?}");
    assert!(
        message.contains("textedit.mleader_content_not_text"),
        "{message}"
    );
    assert_eq!(revision(&app), rev, "nothing written");
    assert!(!app.can_undo(&DocumentId(1)), "no transaction opened");
}
#[test]
pub(crate) fn mtext_converts_every_newline_form_to_paragraph_breaks() {
    let (mut app, mut session) = mtext_app();
    execute(
        &mut app,
        &mut session,
        CommandId::TextEdit,
        CommandPayload::TextEdit {
            target: ref_of(7),
            text: "A\r\nB\rC\nD".into(),
        },
    )
    .unwrap();
    assert_eq!(text_of(&app, 7), "A\\PB\\PC\\PD");
    // Undo restores the raw stored string.
    execute(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .unwrap();
    assert_eq!(text_of(&app, 7), "OLD");
}
#[test]
pub(crate) fn mtext_passes_every_other_control_code_through_verbatim() {
    let (mut app, mut session) = mtext_app();
    let draft = "{\\fArial|b1;bold} plain \\W0.8;wide \\H2.5;tall 100% \\S1^2;";
    execute(
        &mut app,
        &mut session,
        CommandId::TextEdit,
        CommandPayload::TextEdit {
            target: ref_of(7),
            text: draft.into(),
        },
    )
    .unwrap();
    assert_eq!(text_of(&app, 7), draft);
}
#[test]
pub(crate) fn text_refuses_a_newline_draft_and_writes_nothing() {
    let (mut app, mut session) = text_app();
    let rev = revision(&app);
    for draft in ["A\nB", "A\rB", "A\r\nB"] {
        let error = execute(
            &mut app,
            &mut session,
            CommandId::TextEdit,
            CommandPayload::TextEdit {
                target: ref_of(7),
                text: draft.into(),
            },
        )
        .unwrap_err();
        let message = format!("{error:?}");
        assert!(message.contains("textedit.newline_text"), "{message}");
        assert_eq!(revision(&app), rev, "{draft:?}: nothing written");
    }
    assert_eq!(text_of(&app, 7), "OLD");
    assert!(!app.can_undo(&DocumentId(1)), "no transaction was opened");
}
#[test]
pub(crate) fn text_keeps_other_control_codes_verbatim() {
    let (mut app, mut session) = text_app();
    // TEXT does not interpret `\P` either, but the dialog only *writes* the
    // codes the user typed; nothing is rewritten.
    let draft = "{brackets} \\W0.8; \\P literal";
    execute(
        &mut app,
        &mut session,
        CommandId::TextEdit,
        CommandPayload::TextEdit {
            target: ref_of(7),
            text: draft.into(),
        },
    )
    .unwrap();
    assert_eq!(text_of(&app, 7), draft);
}
#[test]
pub(crate) fn textedit_preserves_the_wrap_boundary() {
    // A MLEADER-derived text carries a width boundary (group 43). Editing the
    // string must keep it: dropping it here would silently re-flow the
    // annotation even though the user only changed the words.
    let mut wrapped = text_geometry("OLD AND LONG");
    let SemanticGeometry::Text { wrap_width, .. } = &mut wrapped else {
        panic!("the fixture is a text");
    };
    *wrap_width = Some(4.0);
    let (mut app, mut session) = text_app_with(wrapped);

    execute(
        &mut app,
        &mut session,
        CommandId::TextEdit,
        CommandPayload::TextEdit {
            target: ref_of(7),
            text: "NEW".into(),
        },
    )
    .unwrap();

    match stored_entity(&app, 7).geometry {
        SemanticGeometry::Text {
            text, wrap_width, ..
        } => {
            assert_eq!(text, "NEW");
            assert_eq!(wrap_width, Some(4.0), "the boundary survives the edit");
        }
        other => panic!("expected text, got {other:?}"),
    }
}
