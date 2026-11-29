#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn reopening_a_bim_document_exposes_bim_property_rows() {
    let (core, _archive, files) = bim_core();
    open_bim_fixture(&core);
    let bytes = save(&core, &files);
    reopen(&core, &bytes);

    let wall = {
        let controller = core.controller.borrow();
        let drawing = controller.drawing().expect("the reopened document");
        drawing
            .bim_elements()
            .iter()
            .find(|(_, bim)| bim.source.id.as_deref() == Some(WALL_A_GLOBAL_ID))
            .map(|(id, _)| *id)
            .expect("Wall A still has a BIM block after reopen")
    };
    select_entity(&core, wall);

    let properties = core
        .controller
        .borrow()
        .selection_properties()
        .expect("one selected BIM element has properties");
    assert_eq!(properties.count, 1);

    for key in [
        "bim_category",
        "bim_level",
        "bim_type",
        "bim_material",
        "bim_source",
    ] {
        let row = properties.rows.iter().find(|row| row.key == key);
        let row = row.unwrap_or_else(|| {
            panic!(
                "missing {key} row; present keys: {:?}",
                properties
                    .rows
                    .iter()
                    .map(|row| row.key.to_string())
                    .collect::<Vec<_>>()
            )
        });
        let value = row
            .value
            .as_deref()
            .unwrap_or_else(|| panic!("{key} must carry the declared value"));
        assert!(!value.is_empty(), "{key} must not be blank");
        assert!(
            !has_cjk(value),
            "{key} must be source data, not localized copy: {value:?}"
        );
    }

    // The definition references resolve to the source's names, not to raw ids.
    let value_of = |key: &str| {
        properties
            .rows
            .iter()
            .find(|row| row.key == key)
            .and_then(|row| row.value.clone())
            .unwrap_or_default()
    };
    assert_eq!(value_of("bim_category"), "IfcWall");
    assert_eq!(value_of("bim_level"), "Level 0");
    assert_eq!(value_of("bim_type"), "Basic Wall 200mm");
    assert_eq!(value_of("bim_material"), "Concrete");

    // The PSet is per-property rows now: the two single-value properties are
    // emitted, the unsupported complex value is not (it was never stored).
    let dynamic: Vec<_> = properties
        .rows
        .iter()
        .filter(|row| row.key.starts_with("bim.pset."))
        .collect();
    assert_eq!(
        dynamic.len(),
        2,
        "Pset_WallCommon declares two single values"
    );
    for row in dynamic {
        assert!(
            row.value.as_deref().is_some_and(|value| !value.is_empty()),
            "{} must carry its declared value",
            row.key
        );
        let label = row.label.as_deref().expect("a dynamic row has a label");
        assert!(!has_cjk(label), "the label is source data: {label:?}");
        assert!(
            row.editable,
            "a directly addressed scalar property is editable (ADR-0042)"
        );
    }
}
#[test]
pub(crate) fn a_plain_mesh_element_has_no_bim_rows() {
    // Same document: an entity created after the BIM import carries no `bim`
    // block, so the panel must not show BIM rows for it.
    let (core, _archive, _files) = bim_core();
    open_bim_fixture(&core);
    let created = core
        .controller
        .borrow_mut()
        .create_line(p(0.0, 0.0), p(10.0, 0.0))
        .expect("a new line in the BIM document");
    let line = EntityId(created.objects.first().expect("the new line's id").0);
    {
        let controller = core.controller.borrow();
        let drawing = controller.drawing().expect("the BIM document");
        assert!(
            drawing.bim_element(line).is_none(),
            "the new line must have no BIM block"
        );
        assert!(
            !drawing.bim_elements().is_empty(),
            "the imported BIM elements are still there"
        );
    }
    select_entity(&core, line);
    let properties = core
        .controller
        .borrow()
        .selection_properties()
        .expect("the line has properties");
    let bim_keys: Vec<&str> = properties
        .rows
        .iter()
        .filter(|row| row.key.starts_with("bim_"))
        .map(|row| row.key.as_ref())
        .collect();
    assert!(
        bim_keys.is_empty(),
        "a plain element must not expose BIM rows: {bim_keys:?}"
    );

    // A plain mesh document (no BIM data at all): same answer for its mesh.
    let (mesh_core, _archive, _files) = bim_core();
    let stl = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/stl/synthetic-quad.stl");
    let bytes = std::fs::read(&stl).expect("committed STL fixture");
    mesh_core
        .deliver_external_open(FileTarget::from_path("/tmp/source.stl"), Arc::from(bytes))
        .expect("the STL fixture imports as a mesh document");
    let mesh = {
        let controller = mesh_core.controller.borrow();
        let drawing = controller.drawing().expect("the mesh document");
        assert!(
            drawing.bim_elements().is_empty(),
            "a plain STL import must not invent BIM data"
        );
        drawing
            .model_space()
            .first()
            .map(|entity| entity.id)
            .expect("the STL fixture has a mesh entity")
    };
    select_entity(&mesh_core, mesh);
    let properties = mesh_core
        .controller
        .borrow()
        .selection_properties()
        .expect("the mesh has properties");
    let bim_keys: Vec<&str> = properties
        .rows
        .iter()
        .filter(|row| row.key.starts_with("bim_"))
        .map(|row| row.key.as_ref())
        .collect();
    assert!(
        bim_keys.is_empty(),
        "a plain mesh must not expose BIM rows: {bim_keys:?}"
    );
}
