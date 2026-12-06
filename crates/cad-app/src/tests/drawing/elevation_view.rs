//! `ELEVATION`: one named elevation view defined from the model bounds.

#![allow(unused_imports, unused_macros)]
use super::*;
use crate::tests::inquiry::{app_from_builder, command as inquiry_command};

fn app_with_model() -> (Application, SessionState) {
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    builder
        .insert_layer(Layer {
            id: LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .unwrap();
    builder
        .insert_entity(DbEntity {
            object: DbObject {
                id: ObjectId(1),
                type_key: "AcDbLine".into(),
                revision: Revision(0),
                source_handle: None,
            },
            id: EntityId(1),
            layer: LayerId(0),
            space: SpaceId::Model,
            geometry: SemanticGeometry::Line {
                start: Point3 {
                    x: 0.0,
                    y: 0.0,
                    z: 0.0,
                },
                end: Point3 {
                    x: 10.0,
                    y: 4.0,
                    z: 3.0,
                },
            },
            draw_order: 0,
        })
        .unwrap();
    let (app, session, _) = app_from_builder(builder);
    (app, session)
}

fn elevation(name: &str, direction: &str) -> CommandPayload {
    CommandPayload::Architecture(ArchCommand::ElevationView(ElevationInput {
        name: name.to_string(),
        direction: direction.to_string(),
    }))
}

#[test]
fn elevation_stores_a_named_view_framing_the_model_and_undoes() {
    let (mut app, mut session) = app_with_model();
    let before = app.workspace.documents[&DocumentId(1)].drawing.revision();
    app.execute(
        &mut session,
        inquiry_command(CommandId::Elevation, elevation("Front", "FRONT")),
    )
    .expect("ELEVATION");

    let drawing = &app.workspace.documents[&DocumentId(1)].drawing;
    assert_eq!(drawing.revision(), Revision(before.0 + 1));
    let view = drawing
        .named_views()
        .views()
        .find(|view| view.name == "Front")
        .expect("stored elevation");
    assert!(view.is_3d, "an elevation is a 3D observation view");
    assert_eq!(view.camera.up.z, 1.0);
    // The 3D render path requires perspective; an orthographic 3D frame is
    // refused by the presenter, so the stored camera must be perspective.
    assert!(matches!(
        view.camera.projection,
        cad_domain::ViewProjection::Perspective { .. }
    ));
    assert_eq!(view.space, SpaceId::Model);

    // The command defines the view; it does not move the current viewport.
    assert_eq!(app.history[&DocumentId(1)].undo_depth(), 1);
    app.execute(
        &mut session,
        inquiry_command(CommandId::Undo, CommandPayload::None),
    )
    .expect("undo");
    assert!(app.workspace.documents[&DocumentId(1)]
        .drawing
        .named_views()
        .resolve("Front")
        .is_none());
}

#[test]
fn elevation_refuses_an_unknown_direction() {
    let (mut app, mut session) = app_with_model();
    let error = app
        .execute(
            &mut session,
            inquiry_command(CommandId::Elevation, elevation("Bad", "SIDEWAYS")),
        )
        .expect_err("unknown direction");
    assert!(
        format!("{error:?}").contains("elevation.direction"),
        "{error:?}"
    );
    assert!(app.workspace.documents[&DocumentId(1)]
        .drawing
        .named_views()
        .resolve("Bad")
        .is_none());
}
