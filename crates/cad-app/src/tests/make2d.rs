//! `MAKE2D`: a static 2D projection with tessellation-based hidden-line removal.

use super::*;
use crate::tests::inquiry::app_from_builder;
use cad_db::{DbEntity, DbObject};

fn p(x: f64, y: f64, z: f64) -> Point3 {
    Point3 { x, y, z }
}

/// A 10×10×10 box as display triangles plus its twelve real edges.
fn box_body(id: u128) -> DbEntity {
    let mut mesh = Mesh::default();
    for z in [0.0, 10.0] {
        for (x, y) in [(0.0, 0.0), (10.0, 0.0), (10.0, 10.0), (0.0, 10.0)] {
            mesh.vertices.push(p(x, y, z));
        }
    }
    mesh.triangles = vec![
        [0, 2, 1],
        [0, 3, 2],
        [4, 5, 6],
        [4, 6, 7],
        [0, 4, 7],
        [0, 7, 3],
        [1, 2, 6],
        [1, 6, 5],
        [0, 1, 5],
        [0, 5, 4],
        [3, 7, 6],
        [3, 6, 2],
    ];
    let edges = vec![
        vec![p(0.0, 0.0, 0.0), p(10.0, 0.0, 0.0)],
        vec![p(10.0, 0.0, 0.0), p(10.0, 10.0, 0.0)],
        vec![p(10.0, 10.0, 0.0), p(0.0, 10.0, 0.0)],
        vec![p(0.0, 10.0, 0.0), p(0.0, 0.0, 0.0)],
        vec![p(0.0, 0.0, 10.0), p(10.0, 0.0, 10.0)],
        vec![p(10.0, 0.0, 10.0), p(10.0, 10.0, 10.0)],
        vec![p(10.0, 10.0, 10.0), p(0.0, 10.0, 10.0)],
        vec![p(0.0, 10.0, 10.0), p(0.0, 0.0, 10.0)],
        vec![p(0.0, 0.0, 0.0), p(0.0, 0.0, 10.0)],
        vec![p(10.0, 0.0, 0.0), p(10.0, 0.0, 10.0)],
        vec![p(10.0, 10.0, 0.0), p(10.0, 10.0, 10.0)],
        vec![p(0.0, 10.0, 0.0), p(0.0, 10.0, 10.0)],
    ];
    DbEntity {
        object: DbObject {
            id: ObjectId(id),
            type_key: "AcDb3dSolid".into(),
            revision: Revision(0),
            source_handle: None,
        },
        id: EntityId(id),
        layer: LayerId(0),
        space: SpaceId::Model,
        geometry: SemanticGeometry::Body3d(Box::new(Body3d {
            kind: BodyKind::Unknown,
            exact: BodyExact::Unavailable {
                reason: "display-only Make2D fixture".into(),
            },
            display: BodyDisplay {
                mesh,
                edges,
                tolerance: None,
                precision: Precision::Approximate { error_bound: None },
                completeness: Completeness::Partial(vec!["display-only Make2D fixture".into()]),
            },
        })),
        draw_order: 1,
    }
}

fn execute(app: &mut Application, session: &mut SessionState, id: CommandId) {
    app.execute(
        session,
        Command {
            schema_version: 1,
            id,
            document: DocumentId(1),
            viewport: ViewportId(1),
            payload: CommandPayload::None,
        },
    )
    .expect("command");
}

fn make2d_app() -> (Application, SessionState) {
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    builder
        .insert_layer(Layer {
            id: LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .unwrap();
    builder.insert_entity(box_body(10)).unwrap();
    let (app, session, _) = app_from_builder(builder);
    (app, session)
}

fn run(
    app: &mut Application,
    session: &mut SessionState,
    direction: &str,
    cut: Option<f64>,
    hidden: bool,
) -> CadResult<CommandOutcome> {
    app.execute(
        session,
        Command {
            schema_version: 1,
            id: CommandId::Make2D,
            document: DocumentId(1),
            viewport: ViewportId(1),
            payload: CommandPayload::Make2D(crate::Make2DInput {
                direction: direction.into(),
                cut,
                hidden,
            }),
        },
    )
}

fn layer_entities(app: &Application, prefix: &str) -> Vec<DbEntity> {
    let drawing = app.workspace.documents[&DocumentId(1)].drawing.clone();
    let Some(layer) = drawing
        .layers()
        .find(|layer| layer.name.starts_with(prefix))
    else {
        return Vec::new();
    };
    drawing
        .entities()
        .filter(|entity| entity.layer == layer.id)
        .cloned()
        .collect()
}

#[test]
fn bare_make2d_uses_the_top_visible_default() {
    let (mut app, mut session) = make2d_app();
    let outcome = app
        .execute(
            &mut session,
            Command {
                schema_version: 1,
                id: CommandId::Make2D,
                document: DocumentId(1),
                viewport: ViewportId(1),
                payload: CommandPayload::None,
            },
        )
        .expect("bare MAKE2D");
    assert!(
        outcome
            .diagnostics
            .iter()
            .any(|row| row.code == "make2d.created"),
        "{:?}",
        outcome.diagnostics
    );
    assert!(!layer_entities(&app, "MAKE2D_VISIBLE").is_empty());
    assert!(layer_entities(&app, "MAKE2D_HIDDEN").is_empty());
}

#[test]
fn make2d_writes_visible_and_hidden_layers_with_flat_lines_and_undoes_once() {
    let (mut app, mut session) = make2d_app();
    let before = app.workspace.documents[&DocumentId(1)].drawing.revision();
    let outcome = run(&mut app, &mut session, "TOP", None, true).expect("MAKE2D");
    assert!(
        outcome
            .diagnostics
            .iter()
            .any(|row| row.code == "make2d.created"),
        "{:?}",
        outcome.diagnostics
    );
    let visible = layer_entities(&app, "MAKE2D_VISIBLE");
    let hidden = layer_entities(&app, "MAKE2D_HIDDEN");
    assert!(!visible.is_empty(), "the top face is visible");
    assert!(!hidden.is_empty(), "the bottom face is hidden by the top");
    let mut plane: Option<f64> = None;
    for entity in visible.iter().chain(hidden.iter()) {
        let SemanticGeometry::Polyline { points, .. } = &entity.geometry else {
            panic!("Make2D writes polylines");
        };
        for point in points {
            assert_eq!(*plane.get_or_insert(point.z), point.z, "one flat plane");
            assert!(point.z > 10.0, "the no-cut result sits outside the model");
        }
    }
    assert_eq!(
        app.workspace.documents[&DocumentId(1)].drawing.revision(),
        Revision(before.0 + 1)
    );
    execute(&mut app, &mut session, CommandId::Undo);
    let drawing = app.workspace.documents[&DocumentId(1)].drawing.clone();
    assert!(!drawing
        .layers()
        .any(|layer| layer.name.starts_with("MAKE2D_")));
    assert_eq!(
        drawing.entities().count(),
        1,
        "only the fixture body remains"
    );
}

#[test]
fn make2d_cut_removes_material_and_writes_a_section_layer() {
    let (mut app, mut session) = make2d_app();
    run(&mut app, &mut session, "TOP", Some(5.0), false).expect("MAKE2D");
    let visible = layer_entities(&app, "MAKE2D_VISIBLE");
    let section = layer_entities(&app, "MAKE2D_SECTION");
    assert!(!visible.is_empty(), "the lower half keeps its edges");
    assert!(!section.is_empty(), "the cut writes its boundary");
    assert!(
        layer_entities(&app, "MAKE2D_HIDDEN").is_empty(),
        "hidden lines were not requested"
    );
    // No retained vertex may be above the cut; the result is flat regardless.
    let drawing = app.workspace.documents[&DocumentId(1)].drawing.clone();
    let cut_layer = drawing
        .layers()
        .find(|layer| layer.name.starts_with("MAKE2D_SECTION"))
        .expect("section layer");
    for entity in drawing
        .entities()
        .filter(|entity| entity.layer == cut_layer.id)
    {
        let SemanticGeometry::Polyline { points, .. } = &entity.geometry else {
            panic!("section rows are polylines");
        };
        assert!(
            points.iter().all(|point| (point.z - 5.0).abs() < 1.0e-9),
            "a cut result sits on the section plane"
        );
    }
}

#[test]
fn make2d_refuses_an_unknown_direction_and_a_missing_model() {
    let (mut app, mut session) = make2d_app();
    let error = run(&mut app, &mut session, "ISOMETRIC", None, false).expect_err("direction");
    assert!(format!("{error}").contains("make2d.direction"), "{error}");

    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    builder
        .insert_layer(Layer {
            id: LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .unwrap();
    let (mut empty, mut empty_session, _) = app_from_builder(builder);
    let error = run(&mut empty, &mut empty_session, "TOP", None, false).expect_err("empty");
    assert!(format!("{error}").contains("make2d.empty"), "{error}");
}
