#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn color_linetype_lineweight_round_trip_through_db_and_projection() {
    let (mut app, mut session) = property_app();
    session.selection.replace([ref_of(1)]);

    // Color: ACI 7 is white; the canonical projection returns the index.
    set_property(&mut app, &mut session, "color", "aci:7").unwrap();
    assert_eq!(
        stored_attributes(&app, 1).color,
        EntityColor::Explicit([255, 255, 255])
    );
    let drawing = stored_drawing(&app);
    assert_eq!(
        property_value::property_value(&drawing, drawing.entity(EntityId(1)).unwrap(), "color")
            .as_deref(),
        Some("aci:7")
    );

    // A true colour not in the palette round-trips as #RRGGBB.
    set_property(&mut app, &mut session, "color", "#0a141e").unwrap();
    assert_eq!(
        stored_attributes(&app, 1).color,
        EntityColor::Explicit([10, 20, 30])
    );
    let drawing = stored_drawing(&app);
    assert_eq!(
        property_value::property_value(&drawing, drawing.entity(EntityId(1)).unwrap(), "color")
            .as_deref(),
        Some("#0A141E")
    );

    // Symbolic values are preserved, never resolved away.
    for (value, expected) in [
        ("ByLayer", EntityColor::ByLayer),
        ("ByBlock", EntityColor::ByBlock),
    ] {
        set_property(&mut app, &mut session, "color", value).unwrap();
        assert_eq!(stored_attributes(&app, 1).color, expected);
        let drawing = stored_drawing(&app);
        assert_eq!(
            property_value::property_value(&drawing, drawing.entity(EntityId(1)).unwrap(), "color")
                .as_deref(),
            Some(value)
        );
    }

    // Linetype: a named table entry stores the table's own pattern and keeps
    // the entity's scale (1.0 when the previous value was symbolic).
    set_property(&mut app, &mut session, "linetype", "DASHED").unwrap();
    let linetype = stored_attributes(&app, 1).linetype;
    assert_eq!(
        linetype,
        EntityLineType::Explicit {
            name: "DASHED".into(),
            pattern: LinetypePattern::from_elements([0.5, -0.25]),
            scale: 1.0,
        }
    );
    let drawing = stored_drawing(&app);
    assert_eq!(
        property_value::property_value(&drawing, drawing.entity(EntityId(1)).unwrap(), "linetype")
            .as_deref(),
        Some("DASHED")
    );

    // A symbolic linetype is preserved as such.
    set_property(&mut app, &mut session, "linetype", "ByBlock").unwrap();
    assert_eq!(stored_attributes(&app, 1).linetype, EntityLineType::ByBlock);
    let drawing = stored_drawing(&app);
    assert_eq!(
        property_value::property_value(&drawing, drawing.entity(EntityId(1)).unwrap(), "linetype")
            .as_deref(),
        Some("ByBlock")
    );

    // Lineweight: only the canonical millimetre list is accepted.
    let error = set_property(&mut app, &mut session, "lineweight", "0.37").unwrap_err();
    assert!(format!("{error:?}").contains("property.invalid_value"));
    set_property(&mut app, &mut session, "lineweight", "0.35").unwrap();
    assert_eq!(
        stored_attributes(&app, 1).lineweight,
        EntityLineWeight::Explicit(0.35)
    );
    let drawing = stored_drawing(&app);
    assert_eq!(
        property_value::property_value(
            &drawing,
            drawing.entity(EntityId(1)).unwrap(),
            "lineweight"
        )
        .as_deref(),
        Some("0.35")
    );

    set_property(&mut app, &mut session, "lineweight", "Default").unwrap();
    assert_eq!(
        stored_attributes(&app, 1).lineweight,
        EntityLineWeight::Default
    );
    let drawing = stored_drawing(&app);
    assert_eq!(
        property_value::property_value(
            &drawing,
            drawing.entity(EntityId(1)).unwrap(),
            "lineweight"
        )
        .as_deref(),
        Some("Default")
    );
}
#[test]
pub(crate) fn linetype_edit_preserves_an_existing_scale() {
    // The entity's own linetype scale is an entity value, not a table value, so
    // switching the named linetype keeps it.
    let attributes = EntityRenderAttributes {
        clip: None,
        linetype: EntityLineType::Explicit {
            name: "CONTINUOUS".into(),
            pattern: LinetypePattern::continuous(),
            scale: 2.5,
        },
        ..EntityRenderAttributes::default()
    };
    let (mut app, mut session) = property_app_with(Some(attributes));
    session.selection.replace([ref_of(1)]);

    set_property(&mut app, &mut session, "linetype", "DASHED").unwrap();
    assert_eq!(
        stored_attributes(&app, 1).linetype,
        EntityLineType::Explicit {
            name: "DASHED".into(),
            pattern: LinetypePattern::from_elements([0.5, -0.25]),
            scale: 2.5,
        }
    );
}
#[test]
pub(crate) fn change_propagation_marks_the_entity_for_a_representation_rebuild() {
    let (mut app, mut session) = property_app();
    session.selection.replace([ref_of(1)]);

    let outcome = set_property(&mut app, &mut session, "color", "aci:1").unwrap();
    let changes = outcome.changes.expect("the edit publishes a ChangeSet");
    let mask = changes
        .changes
        .iter()
        .find_map(|change| match change {
            cad_db::ObjectChange::Update(object, mask) if object.0 == 1 => Some(*mask),
            _ => None,
        })
        .expect("an update for entity 1");
    assert!(
        mask.contains(cad_db::ChangeMask::STYLE) && mask.invalidates_representation(),
        "a display-attribute edit is a style change: {mask:?}"
    );

    // The same mechanism the other edits use: the dependency index reports the
    // entity as a representation to rebuild.
    let mut index = DependencyIndex::default();
    let invalidation = index.invalidate(&changes).unwrap();
    assert!(!invalidation.rebuild_snapshot);
    assert!(invalidation
        .representations
        .contains(&cad_domain::ObjectId(1)));
}
#[test]
pub(crate) fn text_has_its_own_path_and_is_refused_here() {
    let (mut app, mut session) = property_app();
    session.selection.replace([ref_of(1)]);
    let before = revision(&app);

    let error = set_property(&mut app, &mut session, "text", "NEW").unwrap_err();
    assert!(
        format!("{error:?}").contains("property.unsupported_key"),
        "got {error:?}"
    );
    assert_eq!(revision(&app), before);
    assert!(!app.can_undo(&DocumentId(1)));

    let error = set_property(&mut app, &mut session, "id", "2").unwrap_err();
    assert!(format!("{error:?}").contains("property.unsupported_key"));
}
#[test]
pub(crate) fn empty_selection_is_refused_explicitly() {
    let (mut app, mut session) = property_app();
    let error = set_property(&mut app, &mut session, "layer", "WALLS").unwrap_err();
    assert!(format!("{error:?}").contains("property.selection_empty"));
    assert!(!app.can_undo(&DocumentId(1)));
}
#[test]
pub(crate) fn property_grammar_accepts_and_refuses_exactly() {
    // The grammar is also a standalone contract: canonical output parses back to
    // the same stored value.
    let (app, _) = property_app();
    let drawing = stored_drawing(&app);
    for (key, value) in [
        ("color", "aci:1"),
        ("color", "aci:256"),
        ("color", "aci:0"),
        ("color", "#0A141E"),
        ("linetype", "DASHED"),
        ("linetype", "ByLayer"),
        ("lineweight", "0.05"),
        ("lineweight", "ByBlock"),
        ("transparency", "42"),
        ("layer", "WALLS"),
    ] {
        property_value::parse(&drawing, key, value)
            .unwrap_or_else(|error| panic!("{key}={value} must parse: {error:?}"));
    }
    for (key, value) in [
        ("color", "aci:257"),
        ("color", "aci:-1"),
        ("color", "aci:+5"),
        ("color", "ACI:"),
        ("color", "#12345"),
        ("linetype", "NOPE"),
        ("lineweight", "2.12"),
        ("transparency", "91"),
        ("layer", "NOPE"),
    ] {
        assert!(
            property_value::parse(&drawing, key, value).is_err(),
            "{key}={value} must be refused"
        );
    }
}
