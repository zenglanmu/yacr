//! `FLATSHOT`: selected 3D bodies/meshes -> one static 2D block.
//!
//! The command projects the current selection along the live viewport camera's
//! view direction with the shared `MAKE2D`/`DRAWVIEW HIDDEN` HLR pass, writes
//! visible + `DASHED` hidden `LINE` members into a new `FLATSHOT` block, and
//! inserts one model-space reference at the projected bounds centre. These
//! contracts pin the top/ISO projections, the block/layer/linetype rows, the
//! one-step undo/redo, the name fallbacks and every named refusal (zero write).

use super::hidden_view_selection_helpers::box_mesh;
use super::view_curves_helpers::{
    close, drawing, entity, layer_entities, line_geometry, point3, run, sheet_app, sorted_segment,
};
use super::*;
use crate::tests::inquiry::app_from_builder;
use cad_db::{BlockDefinition, DrawingDatabaseBuilder, Layer, Layout, LineType};
use cad_domain::{LinetypeId, LinetypePattern};

fn box_sheet_body() -> SemanticGeometry {
    SemanticGeometry::Body3d(Box::new(Body3d {
        kind: BodyKind::Sheet,
        exact: BodyExact::Unavailable {
            reason: "synthetic FLATSHOT fixture".into(),
        },
        display: BodyDisplay {
            mesh: box_mesh(),
            edges: Vec::new(),
            tolerance: None,
            precision: Precision::Analytic,
            completeness: Completeness::Complete,
        },
    }))
}

fn wire_body(points: &[Point3]) -> SemanticGeometry {
    SemanticGeometry::Body3d(Box::new(Body3d {
        kind: BodyKind::Wire,
        exact: BodyExact::Unavailable {
            reason: "synthetic FLATSHOT wire fixture".into(),
        },
        display: BodyDisplay {
            mesh: Mesh::default(),
            edges: vec![points.to_vec()],
            tolerance: None,
            precision: Precision::Analytic,
            completeness: Completeness::Complete,
        },
    }))
}

fn select(session: &mut SessionState, ids: &[u128]) {
    session.selection.replace(
        ids.iter()
            .map(|id| SelectionRef {
                document: DocumentId(1),
                entity: EntityId(*id),
                instance: InstancePath::default(),
                sub_element: None,
            })
            .collect::<Vec<SelectionRef>>(),
    );
}

fn flatshot(app: &mut Application, session: &mut SessionState) -> CadResult<CommandOutcome> {
    run(app, session, CommandId::FlatShot, CommandPayload::None)
}

fn dashed_rows(app: &Application) -> Vec<cad_db::LineType> {
    drawing(app)
        .linetypes()
        .filter(|linetype| linetype.name.eq_ignore_ascii_case("DASHED"))
        .cloned()
        .collect()
}

fn assert_refused(app: &mut Application, session: &mut SessionState, code: &str) {
    let revision_before = drawing(app).revision();
    let entities_before = drawing(app).entity_count();
    let layers_before = drawing(app).layers().count();
    let linetypes_before = drawing(app).linetypes().count();
    let error = flatshot(app, session).expect_err("FLATSHOT must refuse");
    let message = format!("{error}");
    assert!(message.contains(code), "expected {code}, got {message}");
    assert_eq!(
        drawing(app).revision(),
        revision_before,
        "{code}: a refusal writes nothing"
    );
    assert_eq!(
        drawing(app).entity_count(),
        entities_before,
        "{code}: a refusal writes no entity"
    );
    assert_eq!(
        drawing(app).layers().count(),
        layers_before,
        "{code}: a refusal writes no layer"
    );
    assert_eq!(
        drawing(app).linetypes().count(),
        linetypes_before,
        "{code}: a refusal writes no linetype"
    );
    assert!(
        drawing(app).block_by_name("FLATSHOT").is_none(),
        "{code}: a refusal writes no block"
    );
}

fn app_with_linetype(linetype: Option<(&str, &[f64])>) -> (Application, SessionState) {
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    builder
        .insert_layer(Layer {
            id: LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .unwrap();
    if let Some((name, elements)) = linetype {
        builder
            .insert_linetype(LineType {
                id: LinetypeId(1),
                name: name.into(),
                pattern: LinetypePattern::from_elements(elements.iter().copied()),
                complex: false,
            })
            .unwrap();
    }
    builder
        .insert_entity(entity(10, "AcDbSurface", box_sheet_body(), 1))
        .unwrap();
    let (app, session, _) = app_from_builder(builder);
    (app, session)
}

#[test]
fn flatshot_top_view_writes_block_visible_hidden_lines_and_one_undo_step() {
    let (mut app, mut session) = sheet_app(vec![entity(10, "AcDbSurface", box_sheet_body(), 1)]);
    select(&mut session, &[10]);
    let revision_before = drawing(&app).revision();
    let entity_count_before = drawing(&app).entity_count();
    let source_before = drawing(&app)
        .entity(EntityId(10))
        .cloned()
        .expect("source body");

    let outcome = flatshot(&mut app, &mut session).expect("FLATSHOT");

    // One revision, one new object (the INSERT); the source is not touched.
    assert_eq!(drawing(&app).revision(), Revision(revision_before.0 + 1));
    assert_eq!(outcome.objects.len(), 1);
    let insert_id = outcome.objects[0].0;
    assert_eq!(
        drawing(&app).entity(EntityId(10)).cloned().expect("source"),
        source_before
    );
    assert_eq!(drawing(&app).entity_count(), entity_count_before + 9);

    // The block definition: FLATSHOT, base point == projected bounds centre.
    let block = drawing(&app)
        .block_by_name("FLATSHOT")
        .expect("FLATSHOT block")
        .clone();
    assert_eq!(
        block.entities.len(),
        8,
        "the top view of the box yields 4 visible + 4 hidden LINE members"
    );
    let metadata = drawing(&app)
        .block_metadata(block.id)
        .expect("block metadata");
    assert_eq!(metadata.name, "FLATSHOT");
    assert!(
        close(metadata.base_point.x, 5.0),
        "{:?}",
        metadata.base_point
    );
    assert!(
        close(metadata.base_point.y, 5.0),
        "{:?}",
        metadata.base_point
    );
    assert_eq!(metadata.base_point.z, 0.0);

    // Layers: visible default attributes, hidden references the created DASHED row.
    let visible_layer = drawing(&app)
        .layers()
        .find(|layer| layer.name == "FLATSHOT_VISIBLE")
        .expect("visible layer")
        .id;
    let hidden_layer = drawing(&app)
        .layers()
        .find(|layer| layer.name == "FLATSHOT_HIDDEN")
        .expect("hidden layer")
        .id;
    assert_eq!(
        drawing(&app).layer_attributes(visible_layer).linetype,
        "Continuous"
    );
    assert_eq!(
        drawing(&app).layer_attributes(hidden_layer).linetype,
        "DASHED"
    );
    let dashed = dashed_rows(&app);
    assert_eq!(dashed.len(), 1, "exactly one DASHED row is created");
    assert_eq!(dashed[0].name, "DASHED");
    assert_eq!(dashed[0].pattern.elements, vec![0.5, -0.25]);
    assert_eq!(dashed[0].pattern.cycle, 0.75);
    assert!(!dashed[0].complex);

    // The INSERT: model space, active layer, identity transform, selection.
    let insert = drawing(&app)
        .entity(EntityId(insert_id))
        .expect("insert")
        .clone();
    assert_eq!(insert.space, SpaceId::Model);
    assert_eq!(insert.layer, session.active_layer);
    let SemanticGeometry::Insert {
        block: referenced,
        transform,
        attributes,
    } = &insert.geometry
    else {
        panic!("expected INSERT, got {:?}", insert.geometry);
    };
    assert_eq!(*referenced, block.id);
    assert_eq!(*transform, Transform3::identity());
    assert!(attributes.is_empty());
    assert_eq!(session.selection.refs().len(), 1);
    assert_eq!(session.selection.refs()[0].entity, EntityId(insert_id));

    // Visible members: the 4 top-face perimeter lines at z=0 on the visible layer.
    let visible = layer_entities(drawing(&app), "FLATSHOT_VISIBLE");
    assert_eq!(visible.len(), 4);
    for row in &visible {
        assert_eq!(row.layer, visible_layer);
        assert_eq!(row.space, SpaceId::Block(block.id));
        assert_eq!(row.object.type_key, "AcDbLine");
        let SemanticGeometry::Line { start, end } = &row.geometry else {
            panic!("expected LINE, got {:?}", row.geometry);
        };
        assert_eq!(start.z, 0.0);
        assert_eq!(end.z, 0.0);
    }
    for expected in [
        ((0.0, 0.0), (10.0, 0.0)),
        ((0.0, 10.0), (10.0, 10.0)),
        ((0.0, 0.0), (0.0, 10.0)),
        ((10.0, 0.0), (10.0, 10.0)),
    ] {
        assert!(
            visible.iter().any(|row| {
                let got = sorted_segment(&row.geometry);
                close(got.0 .0, expected.0 .0)
                    && close(got.0 .1, expected.0 .1)
                    && close(got.1 .0, expected.1 .0)
                    && close(got.1 .1, expected.1 .1)
            }),
            "missing visible top edge {expected:?}"
        );
    }
    // Hidden members: the 4 bottom-face lines (same XY) on the hidden layer.
    let hidden = layer_entities(drawing(&app), "FLATSHOT_HIDDEN");
    assert_eq!(hidden.len(), 4);
    for row in &hidden {
        assert_eq!(row.layer, hidden_layer);
        assert_eq!(row.space, SpaceId::Block(block.id));
        assert_eq!(row.object.type_key, "AcDbLine");
    }

    // One undo removes the INSERT, members, block, layers and DASHED row.
    run(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .expect("undo");
    assert!(drawing(&app).block_by_name("FLATSHOT").is_none());
    assert!(!drawing(&app)
        .layers()
        .any(|layer| layer.name.starts_with("FLATSHOT_")));
    assert!(dashed_rows(&app).is_empty(), "undo removes DASHED");
    assert!(drawing(&app).entity(EntityId(insert_id)).is_none());
    assert_eq!(drawing(&app).entity_count(), entity_count_before);
    // Redo restores everything in one step.
    run(
        &mut app,
        &mut session,
        CommandId::Redo,
        CommandPayload::None,
    )
    .expect("redo");
    assert_eq!(
        drawing(&app)
            .block_by_name("FLATSHOT")
            .expect("block back")
            .entities
            .len(),
        8
    );
    assert!(drawing(&app).entity(EntityId(insert_id)).is_some());
    assert_eq!(dashed_rows(&app).len(), 1);
    assert_eq!(
        drawing(&app)
            .layer_attributes(
                drawing(&app)
                    .layers()
                    .find(|layer| layer.name == "FLATSHOT_HIDDEN")
                    .expect("hidden layer back")
                    .id
            )
            .linetype,
        "DASHED"
    );
}

#[test]
fn flatshot_uses_the_live_camera_view_direction() {
    // One wire edge (0,0,0)-(10,0,0). Under the isometric camera the paper axes
    // are u=(-1,1,0)/sqrt2, v=(-1,-1,2)/sqrt6, depth=(1,1,1)/sqrt3, so the edge
    // projects to (0,0)-(-10/sqrt2,-10/sqrt6).
    let (mut app, mut session) = sheet_app(vec![entity(
        10,
        "AcDbBody",
        wire_body(&[point3(0.0, 0.0, 0.0), point3(10.0, 0.0, 0.0)]),
        1,
    )]);
    app.workspace
        .viewports
        .get_mut(&ViewportId(1))
        .unwrap()
        .camera = Camera {
        eye: point3(10.0, 10.0, 10.0),
        target: point3(0.0, 0.0, 0.0),
        up: point3(0.0, 0.0, 1.0),
        projection: Projection::Orthographic { scale: 1.0 },
    };
    select(&mut session, &[10]);
    flatshot(&mut app, &mut session).expect("FLATSHOT ISO");

    let visible = layer_entities(drawing(&app), "FLATSHOT_VISIBLE");
    assert_eq!(
        visible.len(),
        1,
        "one wire edge projects to one visible LINE"
    );
    assert!(
        layer_entities(drawing(&app), "FLATSHOT_HIDDEN").is_empty(),
        "no occluders means no hidden line"
    );
    let sqrt2 = 2.0_f64.sqrt();
    let sqrt6 = 6.0_f64.sqrt();
    let got = sorted_segment(&visible[0].geometry);
    let mut want = [(0.0, 0.0), (-10.0 / sqrt2, -10.0 / sqrt6)];
    want.sort_by(|a, b| {
        a.0.partial_cmp(&b.0)
            .unwrap()
            .then(a.1.partial_cmp(&b.1).unwrap())
    });
    assert!(
        close(got.0 .0, want[0].0)
            && close(got.0 .1, want[0].1)
            && close(got.1 .0, want[1].0)
            && close(got.1 .1, want[1].1),
        "ISO projection mismatch: got {got:?}, want {want:?}"
    );
}

#[test]
fn flatshot_reuses_an_existing_dashed_row_and_never_overwrites_it() {
    let (mut app, mut session) = app_with_linetype(Some(("dashed", &[2.0, -1.0])));
    select(&mut session, &[10]);
    let before: Vec<cad_db::LineType> = drawing(&app).linetypes().cloned().collect();
    flatshot(&mut app, &mut session).expect("FLATSHOT");

    let hidden_layer = drawing(&app)
        .layers()
        .find(|layer| layer.name == "FLATSHOT_HIDDEN")
        .expect("hidden layer")
        .id;
    assert_eq!(
        drawing(&app).layer_attributes(hidden_layer).linetype,
        "dashed",
        "the existing row's actual spelling is stored on the layer"
    );
    let after: Vec<cad_db::LineType> = drawing(&app).linetypes().cloned().collect();
    assert_eq!(
        after, before,
        "the existing DASHED row and its pattern stay untouched"
    );

    run(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .expect("undo");
    let after_undo: Vec<cad_db::LineType> = drawing(&app).linetypes().cloned().collect();
    assert_eq!(
        after_undo, before,
        "undo never deletes the pre-existing linetype row"
    );
}

#[test]
fn flatshot_avoids_taken_block_and_layer_names() {
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    builder
        .insert_layer(Layer {
            id: LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .unwrap();
    builder
        .insert_layer(Layer {
            id: LayerId(3),
            name: "flatshot_visible".into(),
            visible: true,
        })
        .unwrap();
    builder
        .insert_block(BlockDefinition {
            id: BlockId(7),
            entities: Vec::new(),
            dynamic_visibility: None,
        })
        .unwrap();
    builder
        .set_block_metadata(BlockId(7), "FLATSHOT", point3(0.0, 0.0, 0.0))
        .unwrap();
    builder
        .insert_entity(entity(10, "AcDbSurface", box_sheet_body(), 1))
        .unwrap();
    let (mut app, mut session, _) = app_from_builder(builder);
    select(&mut session, &[10]);

    flatshot(&mut app, &mut session).expect("FLATSHOT");

    assert!(
        drawing(&app).block_by_name("FLATSHOT_2").is_some(),
        "the taken FLATSHOT name gets the next free numeric suffix"
    );
    assert_eq!(
        drawing(&app)
            .block_by_name("FLATSHOT")
            .expect("old block")
            .entities
            .len(),
        0,
        "the pre-existing block is not overwritten"
    );
    assert!(drawing(&app)
        .layers()
        .any(|layer| layer.name == "FLATSHOT_VISIBLE_2"));
    assert!(drawing(&app)
        .layers()
        .any(|layer| layer.name == "FLATSHOT_HIDDEN_2"));
    let user_layer = drawing(&app)
        .layers()
        .find(|layer| layer.name == "flatshot_visible")
        .expect("user layer")
        .id;
    assert_eq!(
        drawing(&app).layer_attributes(user_layer).linetype,
        "Continuous",
        "the pre-existing user layer is untouched"
    );
}

#[test]
fn flatshot_refuses_empty_non_3d_and_mixed_selections_without_writing() {
    // Empty selection.
    let (mut app, mut session) = sheet_app(vec![entity(10, "AcDbSurface", box_sheet_body(), 1)]);
    assert_refused(&mut app, &mut session, "flatshot.selection");

    // A 2D line only.
    let line = entity(
        11,
        "AcDbLine",
        line_geometry((0.0, 0.0, 0.0), (10.0, 0.0, 0.0)),
        2,
    );
    let (mut app, mut session) = sheet_app(vec![
        entity(10, "AcDbSurface", box_sheet_body(), 1),
        line.clone(),
    ]);
    select(&mut session, &[11]);
    assert_refused(&mut app, &mut session, "flatshot.unsupported_source");

    // Mixed selection: the supported body does not save the unsupported line.
    select(&mut session, &[10, 11]);
    assert_refused(&mut app, &mut session, "flatshot.unsupported_source");

    // A reference to an entity that does not exist.
    select(&mut session, &[99]);
    assert_refused(&mut app, &mut session, "flatshot.missing");
}

#[test]
fn flatshot_refuses_paper_space_and_non_addressable_references() {
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    builder
        .insert_layer(Layer {
            id: LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .unwrap();
    builder
        .insert_layout(Layout {
            id: LayoutId(1),
            name: "Sheet1".into(),
            viewports: Vec::new(),
        })
        .unwrap();
    let mut paper_body = entity(10, "AcDbSurface", box_sheet_body(), 1);
    paper_body.space = SpaceId::Paper(LayoutId(1));
    builder.insert_entity(paper_body).unwrap();
    builder
        .insert_entity(entity(11, "AcDbSurface", box_sheet_body(), 2))
        .unwrap();
    let (mut app, mut session, _) = app_from_builder(builder);

    select(&mut session, &[10]);
    assert_refused(&mut app, &mut session, "flatshot.not_model_space");

    select(&mut session, &[11]);
    session.selection.replace(vec![SelectionRef {
        document: DocumentId(1),
        entity: EntityId(11),
        instance: InstancePath(Vec::new()),
        sub_element: Some(SubElementId {
            source_key: "brep:face:0/0".into(),
            topology_revision: Revision(0),
        }),
    }]);
    assert_refused(&mut app, &mut session, "flatshot.not_addressable");

    session.selection.replace(vec![SelectionRef {
        document: DocumentId(1),
        entity: EntityId(11),
        instance: InstancePath(vec![EntityId(999)]),
        sub_element: None,
    }]);
    assert_refused(&mut app, &mut session, "flatshot.not_addressable");

    session.selection.replace(vec![SelectionRef {
        document: DocumentId(2),
        entity: EntityId(11),
        instance: InstancePath::default(),
        sub_element: None,
    }]);
    assert_refused(&mut app, &mut session, "flatshot.foreign_document");
}

#[test]
fn flatshot_refuses_a_missing_or_degenerate_view_basis_without_writing() {
    let (mut app, mut session) = sheet_app(vec![entity(10, "AcDbSurface", box_sheet_body(), 1)]);
    select(&mut session, &[10]);

    // A command whose viewport id is not in the workspace has no view direction.
    let revision_before = drawing(&app).revision();
    let error = app
        .execute(
            &mut session,
            Command {
                schema_version: 1,
                id: CommandId::FlatShot,
                document: DocumentId(1),
                viewport: ViewportId(99),
                payload: CommandPayload::None,
            },
        )
        .expect_err("no viewport must refuse");
    assert!(
        format!("{error}").contains("flatshot.view_unavailable"),
        "{error}"
    );
    assert_eq!(drawing(&app).revision(), revision_before);

    // A degenerate camera (eye == target) has no usable forward direction.
    let camera = app
        .workspace
        .viewports
        .get_mut(&ViewportId(1))
        .unwrap()
        .camera;
    app.workspace
        .viewports
        .get_mut(&ViewportId(1))
        .unwrap()
        .camera = Camera {
        eye: point3(0.0, 0.0, 0.0),
        target: point3(0.0, 0.0, 0.0),
        up: point3(0.0, 1.0, 0.0),
        projection: camera.projection,
    };
    assert_refused(&mut app, &mut session, "flatshot.view_unavailable");
}

#[test]
fn flatshot_refuses_an_over_budget_projection_without_writing() {
    // 2001 display edges exceed MAX_HIDDEN_EDGES (2000); the shared HLR pass
    // refuses by name and the command writes nothing (no truncation).
    let edges: Vec<Vec<Point3>> = (0..=crate::app_drawing_view_hlr::MAX_HIDDEN_EDGES)
        .map(|index| {
            let x = index as f64;
            vec![point3(x, 0.0, 0.0), point3(x + 0.5, 0.0, 0.0)]
        })
        .collect();
    let body = SemanticGeometry::Body3d(Box::new(Body3d {
        kind: BodyKind::Wire,
        exact: BodyExact::Unavailable {
            reason: "budget fixture".into(),
        },
        display: BodyDisplay {
            mesh: Mesh::default(),
            edges,
            tolerance: None,
            precision: Precision::Analytic,
            completeness: Completeness::Complete,
        },
    }));
    let (mut app, mut session) = sheet_app(vec![entity(10, "AcDbBody", body, 1)]);
    select(&mut session, &[10]);
    let revision_before = drawing(&app).revision();
    let error = flatshot(&mut app, &mut session).expect_err("over-budget FLATSHOT must refuse");
    let message = format!("{error}");
    assert!(message.contains("drawing.view_hlr_budget"), "{message}");
    assert!(message.contains("2001 edge segments"), "{message}");
    assert_eq!(drawing(&app).revision(), revision_before);
    assert!(drawing(&app).block_by_name("FLATSHOT").is_none());
    assert!(dashed_rows(&app).is_empty());
}

#[test]
fn flatshot_is_work_only() {
    let (mut app, _) = app_with_linetype(None);
    let mut session = SessionState::new(DocumentId(1), AppMode::Viewer);
    session.selection.replace(vec![SelectionRef {
        document: DocumentId(1),
        entity: EntityId(10),
        instance: InstancePath::default(),
        sub_element: None,
    }]);
    let revision_before = drawing(&app).revision();
    let error = flatshot(&mut app, &mut session).expect_err("Viewer must refuse FLATSHOT");
    assert!(
        matches!(error, CadError::PermissionDenied),
        "Viewer must refuse FLATSHOT, got {error:?}"
    );
    assert_eq!(drawing(&app).revision(), revision_before);
    assert!(drawing(&app).block_by_name("FLATSHOT").is_none());
}
