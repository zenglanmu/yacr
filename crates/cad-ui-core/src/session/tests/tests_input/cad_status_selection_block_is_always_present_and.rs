#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn cad_status_selection_block_is_always_present_and_honest() {
    let session = session(Rc::new(FakeFiles {
        events: RefCell::new(Vec::new()),
    }));
    // Empty.
    let empty = session.snapshot(None, None, 0).selection;
    assert_eq!(empty, CadSelection::empty());
    assert_eq!(empty.count, 0);
    assert!(empty.empty);
    assert!(empty.rows.is_empty() && empty.mixed_keys.is_empty());

    let (entities, document) = {
        let c = session.core.controller.borrow();
        let drawing = c.drawing().expect("the demo document");
        let mut ids: Vec<_> = drawing.model_space().iter().map(|e| e.id).collect();
        ids.truncate(2);
        (ids, c.document_id)
    };
    assert_eq!(entities.len(), 2, "the demo document has ≥2 entities");
    let refs: Vec<_> = entities
        .iter()
        .map(|entity| cad_app::selection::model_ref(document, *entity))
        .collect();

    // Single: the rows mirror the application's own property extraction.
    session
        .core
        .controller
        .borrow_mut()
        .session
        .selection
        .replace([refs[0].clone()]);
    let single = session.snapshot(None, None, 0).selection;
    let expected = {
        let c = session.core.controller.borrow();
        let drawing = c.drawing().unwrap();
        cad_app::SelectionProperties::extract(&drawing, &c.session.selection)
    };
    assert_eq!(single.count, 1);
    assert!(!single.empty);
    assert_eq!(single.count as usize, expected.count);
    assert_eq!(single.rows.len(), expected.rows.len());
    for (wire, row) in single.rows.iter().zip(expected.rows.iter()) {
        assert_eq!(wire.key, row.key, "the machine key is carried verbatim");
        assert_eq!(wire.value, row.value);
    }
    assert!(
        single.rows.iter().any(|row| row.key == "id")
            && single.rows.iter().any(|row| row.key == "type"),
        "identity rows are the stable machine keys: {:?}",
        single.rows
    );
    assert!(
        single.mixed_keys.is_empty(),
        "a single selection has no mixed keys"
    );

    // Multi: the intersection of the row keys, with mixed markers where the
    // values differ and `mixedKeys` derived from exactly those rows.
    session
        .core
        .controller
        .borrow_mut()
        .session
        .selection
        .replace(refs.clone());
    let multi = session.snapshot(None, None, 0).selection;
    assert_eq!(multi.count, 2);
    assert!(!multi.empty);
    assert!(
        !multi.rows.is_empty(),
        "a multi-selection lists its common properties"
    );
    assert!(
        multi
            .rows
            .iter()
            .all(|row| row.value.is_none() == row.mixed),
        "a row has a value exactly when it is not mixed: {:?}",
        multi.rows
    );
    let mixed_keys: Vec<String> = multi
        .rows
        .iter()
        .filter(|row| row.mixed)
        .map(|row| row.key.clone())
        .collect();
    assert_eq!(
        multi.mixed_keys, mixed_keys,
        "mixedKeys must equal the keys of the mixed rows"
    );
    assert!(
        multi.mixed_keys.iter().any(|key| key == "id"),
        "the id machine key differs across distinct entities: {:?}",
        multi.mixed_keys
    );

    // Clearing it again is reflected by the next snapshot.
    session
        .core
        .controller
        .borrow_mut()
        .session
        .selection
        .clear();
    assert_eq!(session.snapshot(None, None, 0).selection.count, 0);
}
#[test]
pub(crate) fn cad_status_selection_block_does_not_fabricate_rows_for_a_foreign_ref() {
    let session = session(Rc::new(FakeFiles {
        events: RefCell::new(Vec::new()),
    }));
    // A ref that names an entity this document does not contain (a foreign or
    // deleted identity) must stay an honest `unresolved` report.
    let foreign = cad_domain::SelectionRef {
        document: cad_domain::DocumentId(4242),
        entity: cad_domain::EntityId(999_999),
        instance: cad_domain::InstancePath::default(),
        sub_element: None,
    };
    session
        .core
        .controller
        .borrow_mut()
        .session
        .selection
        .replace([foreign]);
    let selection = session.snapshot(None, None, 0).selection;
    assert_eq!(selection.count, 1);
    assert!(!selection.empty);
    let keys: Vec<&str> = selection.rows.iter().map(|row| row.key.as_str()).collect();
    assert_eq!(
        keys,
        vec!["id", "status"],
        "an unresolvable ref reports identity + status only"
    );
    assert_eq!(selection.rows[1].value.as_deref(), Some("unresolved"));
    for fabricated in ["type", "layer", "length", "radius", "start"] {
        assert!(
            !keys.contains(&fabricated),
            "no geometry row may be invented for an unresolved ref"
        );
    }
    assert!(selection.mixed_keys.is_empty());
}
#[test]
pub(crate) fn a_session_without_a_document_reports_an_honest_empty_selection_block() {
    let status = unsupported_status(Some("CAD is disabled".into()));
    assert_eq!(status.selection, CadSelection::empty());
    assert!(status.selection.empty);
    assert_eq!(status.selection.count, 0);
    assert!(status.selection.rows.is_empty());
    assert!(status.selection.mixed_keys.is_empty());
    assert!(
        !status.snap_enabled,
        "no session means no object-snap switch is advertised"
    );
}
#[test]
pub(crate) fn a_missing_property_source_never_hides_a_real_selection_behind_a_zero() {
    let session = session(Rc::new(FakeFiles {
        events: RefCell::new(Vec::new()),
    }));
    let (document, entity) = {
        let c = session.core.controller.borrow();
        let entity = c.drawing().expect("the demo document").model_space()[0].id;
        (c.document_id, entity)
    };
    session
        .core
        .controller
        .borrow_mut()
        .session
        .selection
        .replace([cad_app::selection::model_ref(document, entity)]);
    // Remove the document: the property extraction has no source any more.
    session
        .core
        .controller
        .borrow_mut()
        .application
        .workspace
        .documents
        .remove(&document);

    let status = session.snapshot(None, None, 0);
    assert_eq!(
        status.document_label, None,
        "the missing document is honest"
    );
    assert_eq!(
        status.selection.count, 1,
        "the real ref count must not be hidden behind a fabricated 0"
    );
    assert!(!status.selection.empty);
    assert!(
        status.selection.rows.is_empty(),
        "no property row may be invented without a property source"
    );
    assert!(status.selection.mixed_keys.is_empty());
}
#[test]
pub(crate) fn multi_selection_wire_rows_carry_group_kind_editable_and_options() {
    let mut layer = cad_app::PropertyRow::new("layer", "WALLS (1)");
    layer.editable = true;
    layer.options = vec!["0".to_string(), "WALLS".to_string()];
    let properties = cad_app::SelectionProperties {
        count: 2,
        rows: vec![cad_app::PropertyRow::mixed("id"), layer],
        mixed_keys: vec!["id".to_string()],
        text: None,
        text_multiline: false,
        empty: false,
    };

    let selection = CadSelection::from_properties(&properties);
    assert_eq!(selection.count, 2);
    assert_eq!(selection.rows.len(), 2);

    let id = &selection.rows[0];
    assert_eq!(id.key, "id");
    assert_eq!(
        id.value, None,
        "a mixed value is null, never an empty string"
    );
    assert!(id.mixed);
    assert_eq!(id.group, "entity");
    assert_eq!(id.kind, "text");
    assert!(!id.editable && id.options.is_empty());

    let layer = &selection.rows[1];
    assert_eq!(layer.value.as_deref(), Some("WALLS (1)"));
    assert!(!layer.mixed);
    assert!(layer.editable);
    assert_eq!(layer.group, "entity");
    assert_eq!(layer.kind, "enum");
    assert_eq!(
        layer.options,
        vec!["0".to_string(), "WALLS".to_string()],
        "options are the real table names"
    );

    // One source of truth: `mixedKeys` is the keys of the mixed rows.
    let derived: Vec<String> = selection
        .rows
        .iter()
        .filter(|row| row.mixed)
        .map(|row| row.key.clone())
        .collect();
    assert_eq!(selection.mixed_keys, derived);
    assert_eq!(selection.mixed_keys, vec!["id".to_string()]);
}
