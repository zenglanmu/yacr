#![allow(unused_imports, unused_macros)]
use super::*;

/// Entity helper: a text-bearing entity on layer 0 with the given type key.
fn text_entity(id: u128, type_key: &str, geometry: SemanticGeometry) -> DbEntity {
    entity_typed(id, type_key, geometry, LayerId(0))
}

/// A text carrying every non-neutral formatting value the domain stores.
fn rich_text_geometry(text: &str) -> SemanticGeometry {
    SemanticGeometry::Text {
        text: text.into(),
        position: Point3 {
            x: 10.0,
            y: 20.0,
            z: 0.0,
        },
        style: StyleId(0),
        height: 2.5,
        rotation: std::f64::consts::FRAC_PI_4,
        font: Some("arial.ttf".into()),
        h_align: cad_domain::TextAlignH::Center,
        v_align: cad_domain::TextAlignV::Middle,
        wrap_width: Some(12.5),
        width_factor: 0.75,
        line_spacing: cad_domain::TextLineSpacing {
            factor: 1.5,
            style: cad_domain::TextLineSpacingStyle::Exactly,
        },
        mirrored: false,
    }
}

fn database_with(entities: Vec<DbEntity>) -> DrawingDatabase {
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    builder
        .insert_layer(Layer {
            id: LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .unwrap();
    for entity in entities {
        builder.insert_entity(entity).unwrap();
    }
    builder.finish().unwrap()
}

const TEXT_ROW_KEYS: [&str; 5] = [
    "rotation",
    "attachment",
    "width_factor",
    "line_spacing",
    "wrap_width",
];

#[test]
pub(crate) fn text_rows_report_the_five_stored_formatting_fields() {
    let db = database_with(vec![text_entity(
        1,
        "AcDbMText",
        rich_text_geometry("NOTE"),
    )]);
    let reference = ref_of(DocumentId(1), EntityId(1));
    let props = SelectionProperties::extract(&db, &SelectionSet::from_refs([reference.clone()]));
    let row = |key: &str| {
        props
            .rows
            .iter()
            .find(|row| row.key == key)
            .unwrap_or_else(|| panic!("missing row {key}"))
    };

    // Stored radians (π/4) are shown as degrees; the vertical/horizontal pair
    // and both line-spacing halves use the payload's own wire tokens.
    assert_eq!(row("rotation").value.as_deref(), Some("45.000000"));
    assert_eq!(row("attachment").value.as_deref(), Some("center/middle"));
    assert_eq!(row("width_factor").value.as_deref(), Some("0.750000"));
    assert_eq!(
        row("line_spacing").value.as_deref(),
        Some("1.500000 exactly")
    );
    assert_eq!(row("wrap_width").value.as_deref(), Some("12.500000"));

    // The pre-existing content rows still carry their own values.
    assert_eq!(row("text").value.as_deref(), Some("NOTE"));
    assert_eq!(
        row("position").value.as_deref(),
        Some("10.000000, 20.000000, 0.000000")
    );
    assert_eq!(row("height").value.as_deref(), Some("2.500000"));
    assert_eq!(row("font").value.as_deref(), Some("arial.ttf"));

    // All five are read-only text properties: no editor path, no fabricated
    // write capability, and the shared editability rule refuses every key.
    let entity = db.entity(EntityId(1)).unwrap();
    for key in TEXT_ROW_KEYS {
        let row = row(key);
        assert_eq!(row.group, PropertyGroup::Text, "{key} belongs to Text");
        assert!(!row.mixed, "{key} is a single selection value");
        assert!(!row.editable, "{key} must stay read-only in this lane");
        assert!(
            !property_row_editable(&db, &reference, entity, key),
            "{key} must stay read-only in this lane"
        );
    }
    assert_eq!(row("rotation").kind, PropertyKind::Number);
    assert_eq!(row("width_factor").kind, PropertyKind::Number);
}

#[test]
pub(crate) fn text_rows_report_the_neutral_stored_values_verbatim() {
    let db = database_with(vec![text_entity(2, "AcDbText", text_geometry("ONE"))]);
    let props = SelectionProperties::extract(
        &db,
        &SelectionSet::from_refs([ref_of(DocumentId(1), EntityId(2))]),
    );
    let row = |key: &str| props.rows.iter().find(|row| row.key == key).unwrap();
    assert_eq!(row("rotation").value.as_deref(), Some("0.000000"));
    assert_eq!(row("attachment").value.as_deref(), Some("left/baseline"));
    assert_eq!(row("width_factor").value.as_deref(), Some("1.000000"));
    assert_eq!(
        row("line_spacing").value.as_deref(),
        Some("1.000000 at_least")
    );
    // `None` is the stored "no wrap boundary"; it is reported as such, not
    // invented as a width.
    assert_eq!(row("wrap_width").value.as_deref(), Some("none"));
}

#[test]
pub(crate) fn multi_text_selection_keeps_shared_values_and_marks_the_rest_mixed() {
    // Entity 1: π/4, center/middle, 0.75, 1.5 exactly, wrap 12.5.
    // Entity 3: same attachment and wrap width, neutral rotation/width/spacing.
    let third_geometry = SemanticGeometry::Text {
        text: "OTHER".into(),
        position: Point3 {
            x: 0.0,
            y: 0.0,
            z: 0.0,
        },
        style: StyleId(0),
        height: 2.5,
        rotation: 0.0,
        font: None,
        h_align: cad_domain::TextAlignH::Center,
        v_align: cad_domain::TextAlignV::Middle,
        wrap_width: Some(12.5),
        width_factor: 1.0,
        line_spacing: cad_domain::TextLineSpacing::default(),
        mirrored: false,
    };
    // Rebuild so entity 3 carries the shared pair.
    let db = database_with(vec![
        text_entity(1, "AcDbMText", rich_text_geometry("NOTE")),
        text_entity(3, "AcDbMText", third_geometry),
    ]);
    let set = SelectionSet::from_refs([
        ref_of(DocumentId(1), EntityId(1)),
        ref_of(DocumentId(1), EntityId(3)),
    ]);
    let props = SelectionProperties::extract(&db, &set);
    let row = |key: &str| {
        props
            .rows
            .iter()
            .find(|row| row.key == key)
            .unwrap_or_else(|| panic!("missing row {key}"))
    };

    // Shared values stay real values.
    assert_eq!(row("attachment").value.as_deref(), Some("center/middle"));
    assert!(!row("attachment").mixed);
    assert_eq!(row("wrap_width").value.as_deref(), Some("12.500000"));
    assert!(!row("wrap_width").mixed);
    assert_eq!(row("layer").value.as_deref(), Some("0 (0)"));

    // Differing values become explicit mixed rows with no fabricated value.
    for key in ["rotation", "width_factor", "line_spacing"] {
        let mixed = row(key);
        assert!(mixed.mixed, "{key} differs across the selection");
        assert_eq!(mixed.value, None, "{key} carries no value when mixed");
        assert!(props.mixed_keys.iter().any(|entry| entry == key));
        assert!(!mixed.editable);
    }
    // Text content differs as well (existing mixed semantics).
    assert!(row("text").mixed);
    assert_eq!(row("text").value, None);
}
