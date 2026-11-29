#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn set_bim_key_refuses_a_conflicting_multi_selection() {
    let (mut app, mut session) = bim_app(vec![
        (
            1,
            one_property(
                "wall-1",
                "Pset_A",
                "Size",
                BimValue::Real {
                    value: 1.0,
                    ifc_type: None,
                    unit: Some("m".into()),
                },
                BimEvidence::Declared,
            ),
        ),
        (
            2,
            one_property(
                "wall-2",
                "Pset_B",
                "Width",
                BimValue::Real {
                    value: 2.0,
                    ifc_type: None,
                    unit: Some("m".into()),
                },
                BimEvidence::Declared,
            ),
        ),
    ]);
    session.selection.replace([ref_of(1), ref_of(2)]);
    let before = revision(&app);

    let error = set_property(&mut app, &mut session, "bim.pset.0.0", "3").unwrap_err();
    assert!(
        format!("{error:?}").contains("property.bim_conflict"),
        "got {error:?}"
    );
    assert_eq!(revision(&app), before, "no partial write");
    assert_eq!(
        stored_value(&app, 1, "bim.pset.0.0"),
        BimValue::Real {
            value: 1.0,
            ifc_type: None,
            unit: Some("m".into()),
        }
    );
    assert_eq!(
        stored_value(&app, 2, "bim.pset.0.0"),
        BimValue::Real {
            value: 2.0,
            ifc_type: None,
            unit: Some("m".into()),
        }
    );
    assert!(!app.can_undo(&DocumentId(1)));

    // The read side agrees: the same key is a mixed, non-editable row.
    let drawing = stored_drawing(&app);
    let properties = SelectionProperties::extract(&drawing, &session.selection);
    let row = properties
        .rows
        .iter()
        .find(|row| row.key == "bim.pset.0.0")
        .expect("the shared slot is listed");
    assert!(!row.editable, "a conflicting slot cannot be edited");
}
#[test]
pub(crate) fn set_bim_key_refuses_a_non_bim_selection() {
    // Entity 1 carries a BIM block, entity 2 never had one.
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    builder
        .insert_layer(Layer {
            id: LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .unwrap();
    builder
        .insert_entity(ent(
            1,
            SemanticGeometry::Line {
                start: point(0.0, 0.0),
                end: point(1.0, 0.0),
            },
            0,
        ))
        .unwrap();
    builder
        .insert_entity(ent(
            2,
            SemanticGeometry::Line {
                start: point(0.0, 1.0),
                end: point(1.0, 1.0),
            },
            1,
        ))
        .unwrap();
    builder
        .set_entity_bim(EntityId(1), all_variants("wall-1"))
        .unwrap();
    let drawing = builder.finish().unwrap();
    let mut app = Application::new();
    app.workspace.documents.insert(
        DocumentId(1),
        Document {
            id: DocumentId(1),
            drawing: Arc::new(drawing),
            identity: DocumentIdentity::Sha256([7u8; 32]),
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
    let before = revision(&app);

    // A selection containing one BIM and one plain element refuses as a whole.
    session.selection.replace([ref_of(1), ref_of(2)]);
    let error = set_property(&mut app, &mut session, "bim.pset.0.0", "false").unwrap_err();
    assert!(
        format!("{error:?}").contains("property.unsupported_key"),
        "got {error:?}"
    );
    assert_eq!(
        revision(&app),
        before,
        "the BIM element is not partially written"
    );
    assert_eq!(stored_value(&app, 1, "bim.pset.0.0"), BimValue::Bool(true));
    assert!(!app.can_undo(&DocumentId(1)));

    // The plain element alone is the same named refusal.
    session.selection.replace([ref_of(2)]);
    let error = set_property(&mut app, &mut session, "bim.pset.0.0", "false").unwrap_err();
    assert!(
        format!("{error:?}").contains("property.unsupported_key"),
        "got {error:?}"
    );
}
#[test]
pub(crate) fn set_bim_key_reports_unchanged_without_an_undo_entry() {
    let (mut app, mut session) = bim_app(vec![(1, all_variants("wall-1"))]);
    session.selection.replace([ref_of(1)]);
    let before = revision(&app);

    let outcome = set_property(&mut app, &mut session, "bim.pset.0.3", "original").expect("no-op");
    assert!(outcome.changes.is_none(), "a no-op publishes no ChangeSet");
    assert!(outcome
        .diagnostics
        .iter()
        .any(|diagnostic| diagnostic.code == "property.unchanged"));
    assert_eq!(revision(&app), before, "no revision bump");
    assert!(!app.can_undo(&DocumentId(1)), "no undo entry");
}
#[test]
pub(crate) fn undo_and_redo_restore_the_bim_value() {
    let (mut app, mut session) = bim_app(vec![(1, all_variants("wall-1"))]);
    session.selection.replace([ref_of(1)]);
    set_property(&mut app, &mut session, "bim.pset.0.3", "edited").expect("write");
    assert_eq!(
        stored_value(&app, 1, "bim.pset.0.3"),
        BimValue::Text("edited".into())
    );
    let edited = revision(&app);

    let undo_outcome = undo(&mut app, &mut session);
    assert_eq!(
        stored_value(&app, 1, "bim.pset.0.3"),
        BimValue::Text("original".into()),
        "undo restores the stored value"
    );
    let undo_changes = undo_outcome.changes.expect("undo publishes a ChangeSet");
    assert_eq!(undo_changes.after, Revision(edited.0 + 1), "one revision");
    assert!(
        !undo_changes.scope.shards.is_empty(),
        "undo still dirties the element shard"
    );

    let redo_outcome = redo(&mut app, &mut session);
    assert_eq!(
        stored_value(&app, 1, "bim.pset.0.3"),
        BimValue::Text("edited".into()),
        "redo restores the edit"
    );
    let redo_changes = redo_outcome.changes.expect("redo publishes a ChangeSet");
    assert_eq!(redo_changes.after, Revision(edited.0 + 2), "one revision");
    assert!(!redo_changes.scope.shards.is_empty());
}
#[test]
pub(crate) fn set_bim_key_is_refused_in_viewer_mode() {
    let (mut app, mut session) = bim_app_in(vec![(1, all_variants("wall-1"))], AppMode::Viewer);
    session.selection.replace([ref_of(1)]);
    let before = revision(&app);

    let error = set_property(&mut app, &mut session, "bim.pset.0.3", "edited").unwrap_err();
    assert!(
        matches!(error, CadError::PermissionDenied),
        "a viewer session cannot write, got {error:?}"
    );
    assert_eq!(revision(&app), before);
    assert_eq!(
        stored_value(&app, 1, "bim.pset.0.3"),
        BimValue::Text("original".into())
    );
    assert!(!app.can_undo(&DocumentId(1)));
}
#[test]
pub(crate) fn set_bim_key_on_a_heuristic_element_is_allowed_and_keeps_the_evidence() {
    let (mut app, mut session) = bim_app(vec![(
        1,
        one_property(
            "wall-1",
            "Pset_Heuristic",
            "Note",
            BimValue::Text("guess".into()),
            BimEvidence::Heuristic,
        ),
    )]);
    session.selection.replace([ref_of(1)]);

    set_property(&mut app, &mut session, "bim.pset.0.0", "corrected").expect("heuristic edit");
    assert_eq!(
        stored_value(&app, 1, "bim.pset.0.0"),
        BimValue::Text("corrected".into())
    );
    assert_eq!(
        stored_evidence(&app, 1),
        BimEvidence::Heuristic,
        "editing a value must not promote or erase its provenance"
    );
}
#[test]
pub(crate) fn set_bim_key_refuses_a_block_instance_member_or_sub_element() {
    let (mut app, mut session) = bim_app(vec![(1, all_variants("wall-1"))]);
    let before = revision(&app);

    let instance_member = SelectionRef {
        instance: InstancePath(vec![EntityId(3)]),
        ..ref_of(1)
    };
    let sub_element = SelectionRef {
        sub_element: Some(cad_domain::SubElementId {
            source_key: "face:0".into(),
            topology_revision: Revision(0),
        }),
        ..ref_of(1)
    };
    for bad in [instance_member, sub_element] {
        session.selection.replace([bad]);
        let error = set_property(&mut app, &mut session, "bim.pset.0.3", "edited").unwrap_err();
        assert!(
            format!("{error:?}").contains("property.not_addressable"),
            "got {error:?}"
        );
    }
    assert_eq!(revision(&app), before);
    assert_eq!(
        stored_value(&app, 1, "bim.pset.0.3"),
        BimValue::Text("original".into())
    );
    assert!(!app.can_undo(&DocumentId(1)));
}
