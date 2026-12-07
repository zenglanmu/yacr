#![allow(unused_imports, unused_macros)]
use super::*;

fn level_element(app: &Application) -> Option<&BimElement> {
    drawing(app)
        .bim_elements()
        .values()
        .find(|element| element.category.as_deref() == Some("level"))
}

fn level_pset<'a>(element: &'a BimElement, set: &str, name: &str) -> Option<&'a BimValue> {
    element
        .psets
        .iter()
        .find(|candidate| candidate.name == set)?
        .properties
        .iter()
        .find(|property| property.name == name)
        .map(|property| &property.value)
}

fn level_line_id(app: &Application) -> EntityId {
    *drawing(app)
        .bim_elements()
        .iter()
        .find(|(_, element)| element.category.as_deref() == Some("level"))
        .expect("level element")
        .0
}

#[test]
fn leveledit_moves_renames_and_deletes_one_level_in_one_undo_step() {
    let (mut app, mut session) = app();
    execute(
        &mut app,
        &mut session,
        CommandId::Level,
        CommandPayload::Architecture(ArchCommand::Level(LevelInput {
            elevation: 0.0,
            name: Some("Level 1".into()),
        })),
    )
    .expect("LEVEL");
    let created_revision = drawing(&app).revision();
    assert_eq!(app.history[&DocumentId(1)].undo_depth(), 1);

    // Move: case-insensitive name lookup, one revision/undo step.
    let moved = execute(
        &mut app,
        &mut session,
        CommandId::LevelEdit,
        CommandPayload::Architecture(ArchCommand::LevelEdit(LevelEditInput::Elevation {
            name: "level 1".into(),
            elevation: 3.5,
        })),
    )
    .expect("LEVELEDIT ELEVATION");
    assert_eq!(moved.diagnostics[0].code, "leveledit.moved");
    assert_eq!(drawing(&app).revision(), Revision(created_revision.0 + 1));
    assert_eq!(app.history[&DocumentId(1)].undo_depth(), 2);
    let element = level_element(&app).expect("level element");
    assert_eq!(
        level_pset(element, "Level Data", "Elevation"),
        Some(&BimValue::Real {
            value: 3.5,
            ifc_type: None,
            unit: None
        })
    );
    let line = drawing(&app)
        .entity(level_line_id(&app))
        .expect("datum line");
    match &line.geometry {
        SemanticGeometry::Line { start, end } => {
            assert_eq!(start.z, 3.5);
            assert_eq!(end.z, 3.5);
        }
        other => panic!("level datum is not a LINE: {other:?}"),
    }
    assert!(drawing(&app).entities().any(|entity| {
        matches!(&entity.geometry, SemanticGeometry::Text { text, position, .. }
            if text == "Level 1 @ 3.5" && position.z == 3.5)
    }));

    // Undo restores the line, label and BIM pset together.
    execute(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .expect("undo the move");
    // Undo applies the inverse as a new revision; the stored state is what
    // matters, not the monotonic revision number.
    assert!(drawing(&app).revision().0 > created_revision.0);
    let element = level_element(&app).expect("level element after undo");
    assert_eq!(
        level_pset(element, "Level Data", "Elevation"),
        Some(&BimValue::Real {
            value: 0.0,
            ifc_type: None,
            unit: None
        })
    );
    assert!(drawing(&app).entities().any(|entity| {
        matches!(&entity.geometry, SemanticGeometry::Text { text, .. } if text == "Level 1 @ 0")
    }));

    // Rename updates the label and both name slots.
    execute(
        &mut app,
        &mut session,
        CommandId::LevelEdit,
        CommandPayload::Architecture(ArchCommand::LevelEdit(LevelEditInput::Rename {
            name: "Level 1".into(),
            new_name: "Ground".into(),
        })),
    )
    .expect("LEVELEDIT NAME");
    let element = level_element(&app).expect("renamed level");
    assert_eq!(element.name.as_deref(), Some("Ground"));
    assert_eq!(
        level_pset(element, "Level Data", "Name"),
        Some(&BimValue::Text("Ground".into()))
    );
    assert!(drawing(&app).entities().any(|entity| {
        matches!(&entity.geometry, SemanticGeometry::Text { text, .. } if text == "Ground @ 0")
    }));

    // Delete removes the line, label and BIM row; undo restores all three.
    execute(
        &mut app,
        &mut session,
        CommandId::LevelEdit,
        CommandPayload::Architecture(ArchCommand::LevelEdit(LevelEditInput::Delete {
            name: "Ground".into(),
        })),
    )
    .expect("LEVELEDIT DELETE");
    assert!(level_element(&app).is_none());
    assert!(!drawing(&app).entities().any(|entity| {
        matches!(&entity.geometry, SemanticGeometry::Text { text, .. } if text == "Ground @ 0")
    }));
    execute(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .expect("undo the delete");
    assert!(level_element(&app).is_some());
    assert!(drawing(&app).entities().any(|entity| {
        matches!(&entity.geometry, SemanticGeometry::Text { text, .. } if text == "Ground @ 0")
    }));
}

#[test]
fn leveledit_refuses_unknown_duplicate_and_invalid_inputs_without_writing() {
    let (mut app, mut session) = app();
    execute(
        &mut app,
        &mut session,
        CommandId::Level,
        CommandPayload::Architecture(ArchCommand::Level(LevelInput {
            elevation: 0.0,
            name: Some("Level 1".into()),
        })),
    )
    .expect("LEVEL");
    execute(
        &mut app,
        &mut session,
        CommandId::Level,
        CommandPayload::Architecture(ArchCommand::Level(LevelInput {
            elevation: 1.0,
            name: Some("Level 2".into()),
        })),
    )
    .expect("second LEVEL");
    let before = drawing(&app).revision();
    let undo_before = app.history[&DocumentId(1)].undo_depth();

    let duplicate = execute(
        &mut app,
        &mut session,
        CommandId::LevelEdit,
        CommandPayload::Architecture(ArchCommand::LevelEdit(LevelEditInput::Rename {
            name: "Level 1".into(),
            new_name: "Level 2".into(),
        })),
    )
    .expect_err("duplicate name");
    assert!(format!("{duplicate:?}").contains("leveledit.name_taken"));

    let unknown = execute(
        &mut app,
        &mut session,
        CommandId::LevelEdit,
        CommandPayload::Architecture(ArchCommand::LevelEdit(LevelEditInput::Elevation {
            name: "Missing".into(),
            elevation: 1.0,
        })),
    )
    .expect_err("unknown level");
    assert!(format!("{unknown:?}").contains("leveledit.unknown"));

    let bad = execute(
        &mut app,
        &mut session,
        CommandId::LevelEdit,
        CommandPayload::Architecture(ArchCommand::LevelEdit(LevelEditInput::Elevation {
            name: "Level 1".into(),
            elevation: f64::INFINITY,
        })),
    )
    .expect_err("non-finite elevation");
    assert!(format!("{bad:?}").contains("leveledit.elevation"));

    assert_eq!(drawing(&app).revision(), before);
    assert_eq!(app.history[&DocumentId(1)].undo_depth(), undo_before);
}

fn body_placement_z(entity: &DbEntity) -> Option<f64> {
    match &entity.geometry {
        SemanticGeometry::Body3d(body) => body
            .exact_brep()
            .and_then(|brep| brep.placement)
            .map(|placement| placement.translation.z),
        other => panic!("expected a body, got {other:?}"),
    }
}

#[test]
fn leveledit_moves_associated_wall_and_hosted_door_in_one_undo() {
    let (mut app, mut session) = app();
    app.set_solid_modeler(Some(Arc::new(FakeOpeningModeler)));
    let level = execute(
        &mut app,
        &mut session,
        CommandId::Level,
        CommandPayload::Architecture(ArchCommand::Level(LevelInput {
            elevation: 0.0,
            name: Some("Level 1".into()),
        })),
    )
    .expect("LEVEL");
    let level_key = level.objects[0].0.to_string();
    let wall = execute(
        &mut app,
        &mut session,
        CommandId::Wall,
        CommandPayload::Architecture(ArchCommand::Wall(WallInput {
            start: p(0.0, 0.0, 0.0),
            end: p(6.0, 0.0, 0.0),
            thickness: 0.2,
            height: 3.0,
            name: Some("Wall 1".into()),
        })),
    )
    .expect("WALL");
    let wall_id = EntityId(wall.objects[0].0);
    let wall_element = drawing(&app).bim_element(wall_id).expect("wall identity");
    assert_eq!(
        wall_element.pset_text("Level", "Id"),
        Some(level_key.as_str())
    );
    assert_eq!(wall_element.pset_real("Level", "BaseOffset"), Some(0.0));
    assert_eq!(
        body_placement_z(&drawing(&app).entity(wall_id).unwrap().clone()),
        None
    );

    session.selection = SelectionSet::from_refs([ref_of(wall_id.0)]);
    let door = execute(
        &mut app,
        &mut session,
        CommandId::Door,
        CommandPayload::Architecture(ArchCommand::Door(HostedOpeningInput {
            offset: 0.5,
            width: 0.2,
            height: 0.6,
            sill: 0.0,
        })),
    )
    .expect("DOOR");
    let leaf = EntityId(door.objects[1].0);
    let leaf_element = drawing(&app).bim_element(leaf).expect("door identity");
    assert_eq!(
        leaf_element.pset_text("Level", "Id"),
        Some(level_key.as_str())
    );
    assert_eq!(
        body_placement_z(&drawing(&app).entity(leaf).unwrap().clone()),
        None
    );

    let before = drawing(&app).revision();
    execute(
        &mut app,
        &mut session,
        CommandId::LevelEdit,
        CommandPayload::Architecture(ArchCommand::LevelEdit(LevelEditInput::Elevation {
            name: "Level 1".into(),
            elevation: 3.5,
        })),
    )
    .expect("LEVELEDIT ELEVATION");
    assert_eq!(drawing(&app).revision(), Revision(before.0 + 1));
    assert_eq!(
        body_placement_z(&drawing(&app).entity(wall_id).unwrap().clone()),
        Some(3.5),
        "the wall body follows the level"
    );
    assert_eq!(
        body_placement_z(&drawing(&app).entity(leaf).unwrap().clone()),
        Some(3.5),
        "the hosted door leaf follows the host wall"
    );
    let wall_element = drawing(&app).bim_element(wall_id).expect("wall identity");
    assert_eq!(
        wall_element.pset_real("Dimensions", "BaseOffset"),
        Some(3.5),
        "the wall's absolute base pset follows the level"
    );
    assert_eq!(
        wall_element.pset_real("Level", "BaseOffset"),
        Some(0.0),
        "the level-relative offset is unchanged"
    );
    assert_eq!(
        drawing(&app)
            .bim_element(EntityId(level.objects[0].0))
            .unwrap()
            .pset_real("Level Data", "Elevation"),
        Some(3.5)
    );

    // One undo restores the level datum and both bodies.
    execute(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .expect("undo the level move");
    assert_eq!(
        body_placement_z(&drawing(&app).entity(wall_id).unwrap().clone()),
        None
    );
    assert_eq!(
        body_placement_z(&drawing(&app).entity(leaf).unwrap().clone()),
        None
    );
    assert_eq!(
        drawing(&app)
            .bim_element(wall_id)
            .unwrap()
            .pset_real("Dimensions", "BaseOffset"),
        Some(0.0)
    );

    // Rename updates the associated wall's stored base constraint name.
    execute(
        &mut app,
        &mut session,
        CommandId::LevelEdit,
        CommandPayload::Architecture(ArchCommand::LevelEdit(LevelEditInput::Rename {
            name: "Level 1".into(),
            new_name: "Ground".into(),
        })),
    )
    .expect("LEVELEDIT NAME");
    assert_eq!(
        drawing(&app)
            .bim_element(wall_id)
            .unwrap()
            .pset_text("Level", "Name"),
        Some("Ground")
    );

    // Revit refuses to delete a level in use.
    let in_use = execute(
        &mut app,
        &mut session,
        CommandId::LevelEdit,
        CommandPayload::Architecture(ArchCommand::LevelEdit(LevelEditInput::Delete {
            name: "Ground".into(),
        })),
    )
    .expect_err("a level with components is in use");
    assert!(format!("{in_use:?}").contains("leveledit.in_use"));
}
