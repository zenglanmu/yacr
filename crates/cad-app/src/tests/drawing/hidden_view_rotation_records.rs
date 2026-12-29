//! Rotation-record lifecycle and persistence for
//! `DRAWVIEW ... HIDDEN ROTATE <deg>`: stale-record clearing on unrotated
//! redraw, the combined visible+hidden centre helper contract, and a
//! snapshot/reinstall round trip that keeps the visible-layer keyed record and
//! the rotated pair geometry for `DRAWMODELITEMS`.

#![allow(unused_imports, unused_macros)]
use super::hidden_view_selection_helpers::*;
use super::hidden_view_selection_helpers::{revision, viewport_transform};
use super::view_curves_helpers::*;
use super::*;

use crate::host::HostController;
use crate::PersistenceState;
use cad_db::{DrawingDatabaseBuilder, Layer, TableKind};

fn hidden_rotated_input(direction: &str, scale: f64, rotate: Option<f64>) -> CommandPayload {
    CommandPayload::DrawingView(crate::DrawingViewInput {
        direction: direction.into(),
        scale,
        rotate,
        hidden: true,
    })
}

fn run_hidden_rotated(
    app: &mut Application,
    session: &mut SessionState,
    direction: &str,
    scale: f64,
    rotate: Option<f64>,
) -> CadResult<CommandOutcome> {
    run(
        app,
        session,
        CommandId::DrawView,
        hidden_rotated_input(direction, scale, rotate),
    )
}

fn make_hidden_rotation_app(entities: Vec<DbEntity>) -> (Application, SessionState) {
    let (mut app, mut session) = sheet_app(entities);
    make_sheet(&mut app, &mut session);
    (app, session)
}

fn assert_same_matrix(matrix: [[f64; 4]; 4], expected: [[f64; 4]; 4], what: &str) {
    for (row, expected_row) in matrix.iter().zip(expected.iter()) {
        for (column, (got, want)) in row.iter().zip(expected_row.iter()).enumerate() {
            assert!(
                close(*got, *want),
                "{what}: column {column} got {got} vs {want}"
            );
        }
    }
}

#[test]
fn hidden_rotation_helper_uses_the_combined_visible_hidden_bounds_centre() {
    let mut visible = entity(
        1,
        "AcDbLine",
        line_geometry((0.0, 0.0, 0.0), (10.0, 0.0, 0.0)),
        1000,
    );
    visible.layer = LayerId(1);
    let mut hidden = entity(
        2,
        "AcDbLine",
        line_geometry((20.0, 0.0, 0.0), (30.0, 10.0, 0.0)),
        900,
    );
    hidden.layer = LayerId(2);
    let original_hidden = hidden.clone();
    let mut copies = vec![visible.clone(), hidden.clone()];

    assert_eq!(
        crate::app_drawing_view_hlr_rotation::rotate_hidden_copies(&mut copies, None)
            .expect("no rotation"),
        None
    );
    assert_eq!(copies, vec![visible.clone(), original_hidden.clone()]);

    let rotation =
        crate::app_drawing_view_hlr_rotation::rotate_hidden_copies(&mut copies, Some(90.0))
            .expect("rotate");
    // Combined bounds are x 0..30, y 0..10 -> centre (15, 5); neither layer's
    // own centre ((5, 0) or (25, 5)) would reproduce these endpoints.
    assert_eq!(rotation, Some((90.0, (15.0, 5.0))));
    assert_segment(
        &copies[0].geometry,
        ((20.0, -10.0), (20.0, 0.0)),
        "visible line rotated about the combined centre",
    );
    assert_segment(
        &copies[1].geometry,
        ((10.0, 20.0), (20.0, 10.0)),
        "hidden line rotated about the combined centre",
    );
    assert_eq!(copies[0].layer, LayerId(1));
    assert_eq!(copies[1].layer, LayerId(2));
    assert_eq!(copies[0].draw_order, 1000);
    assert_eq!(copies[1].draw_order, 900);
    assert_eq!(copies[0].object.type_key, "AcDbLine");
    assert_eq!(copies[1].object.type_key, "AcDbLine");
}

#[test]
fn redrawing_a_hidden_view_without_rotation_clears_the_stale_record() {
    for redraw in [None, Some(0.0)] {
        let (mut app, mut session) = make_hidden_rotation_app(hidden_fixture());
        run_hidden_rotated(&mut app, &mut session, "FRONT", 1.0, Some(90.0))
            .expect("FRONT HIDDEN ROTATE 90");
        let layout = active_layout(&session);
        let visible = layer_id(&app, "VIEW_FRONT");
        assert_eq!(
            app.drawing_view_rotations
                .get(&(DocumentId(1), layout, visible))
                .copied(),
            Some((90.0, (15.0, 5.0)))
        );
        run(
            &mut app,
            &mut session,
            CommandId::Undo,
            CommandPayload::None,
        )
        .expect("undo hidden view");
        let next_layer = drawing(&app).next_layer_id().0;
        let future_visible = LayerId(next_layer + 1);
        app.drawing_view_rotations
            .insert((DocumentId(1), layout, future_visible), (45.0, (1.0, 2.0)));
        run_hidden_rotated(&mut app, &mut session, "FRONT", 1.0, redraw)
            .unwrap_or_else(|error| panic!("redraw {redraw:?}: {error}"));
        assert!(
            !app.drawing_view_rotations
                .contains_key(&(DocumentId(1), layout, future_visible)),
            "redraw {redraw:?}: the stale visible-layer record is removed"
        );
        assert!(
            !app.drawing_view_rotations.contains_key(&(
                DocumentId(1),
                layout,
                layer_id(&app, "VIEW_HIDDEN_FRONT")
            )),
            "redraw {redraw:?}: the hidden layer has no record"
        );
        assert_eq!(
            layer_id(&app, "VIEW_FRONT"),
            future_visible,
            "redraw {redraw:?}: the current visible layer is the cleaned future key"
        );
        assert_eq!(
            app.drawing_view_rotations
                .get(&(DocumentId(1), layout, layer_id(&app, "VIEW_FRONT")))
                .copied(),
            None,
            "redraw {redraw:?}: the redrawn visible layer records no rotation"
        );
        let copy = layer_entities(drawing(&app), "VIEW_FRONT")[0].id.0;
        let transform = viewport_transform(&app, &session, 1);
        let ((ax, ay), (bx, by), (tx, ty)) =
            expected_dimension_line(&transform, point3(20.0, 0.0, 0.0), point3(30.0, 10.0, 0.0));
        select(&mut session, &[copy]);
        let outcome = run(
            &mut app,
            &mut session,
            CommandId::DrawModelItems,
            CommandPayload::None,
        )
        .expect("DRAWMODELITEMS after unrotated redraw");
        let written = written_entities(&app, &outcome);
        assert_has_line(&written, (ax, ay), (bx, by), "unrotated redraw");
        assert_has_text(&written, "14.14", (tx, ty), "unrotated redraw");
    }
}

fn host_with_hidden_fixture() -> HostController {
    let mut host = HostController::with_blank_document([800.0, 600.0]).expect("blank");
    let document = host.document_id;
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    builder
        .insert_layer(Layer {
            id: LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .unwrap();
    for entity in hidden_fixture() {
        builder.insert_entity(entity).unwrap();
    }
    host.application
        .workspace
        .documents
        .get_mut(&document)
        .expect("document")
        .drawing = std::sync::Arc::new(builder.finish().unwrap());
    host
}

fn host_execute(
    controller: &mut HostController,
    id: CommandId,
    payload: CommandPayload,
) -> CommandOutcome {
    let document = controller.document_id;
    let viewport = controller.viewport_id;
    controller
        .application
        .execute(
            &mut controller.session,
            Command {
                schema_version: 1,
                id,
                document,
                viewport,
                payload,
            },
        )
        .expect("command")
}

fn host_draw_model_items(
    controller: &mut HostController,
    layout: LayoutId,
    copy: EntityId,
) -> Vec<SemanticGeometry> {
    controller.session.active_space = SpaceId::Paper(layout);
    let document = controller.document_id;
    controller.session.selection.replace([SelectionRef {
        document,
        entity: copy,
        instance: InstancePath::default(),
        sub_element: None,
    }]);
    let outcome = host_execute(controller, CommandId::DrawModelItems, CommandPayload::None);
    let drawing = &controller.application.workspace.documents[&document].drawing;
    outcome
        .objects
        .iter()
        .map(|object| {
            drawing
                .entity(EntityId(object.0))
                .expect("written entity")
                .geometry
                .clone()
        })
        .collect()
}

#[test]
fn rotated_hidden_view_record_and_pair_geometry_survive_snapshot_reinstall() {
    let mut source = host_with_hidden_fixture();
    host_execute(&mut source, CommandId::MakeDrawing, CommandPayload::None);
    host_execute(
        &mut source,
        CommandId::DrawView,
        hidden_rotated_input("FRONT", 1.0, Some(90.0)),
    );
    let layout = match source.session.active_space {
        SpaceId::Paper(layout) => layout,
        other => panic!("active space must be a sheet, got {other:?}"),
    };
    let document = source.document_id;
    let drawing = &source.application.workspace.documents[&document].drawing;
    let visible_layer = drawing
        .layers()
        .find(|layer| layer.name == "VIEW_FRONT")
        .expect("VIEW_FRONT")
        .id;
    let hidden_layer = drawing
        .layers()
        .find(|layer| layer.name == "VIEW_HIDDEN_FRONT")
        .expect("VIEW_HIDDEN_FRONT")
        .id;
    let hidden_copy = drawing
        .entities()
        .find(|entity| entity.layer == hidden_layer && entity.space == SpaceId::Model)
        .expect("hidden copy row")
        .id;
    assert_eq!(
        source
            .application
            .drawing_view_rotations
            .get(&(document, layout, visible_layer))
            .copied(),
        Some((90.0, (15.0, 5.0)))
    );
    let snapshot = source.snapshot_document().expect("snapshot");
    let rows = snapshot
        .tables
        .get(TableKind::DrawingViewRotations)
        .expect("rotation rows");
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0]["layout"], serde_json::json!(layout.0 as u64));
    assert_eq!(rows[0]["layer"], serde_json::json!(visible_layer.0 as u64));
    assert_eq!(rows[0]["degrees"].as_f64(), Some(90.0));
    assert_eq!(rows[0]["center"], serde_json::json!([15.0, 5.0]));
    let before_visible = layer_entities(drawing, "VIEW_FRONT");
    let before_hidden = layer_entities(drawing, "VIEW_HIDDEN_FRONT");
    let before_items = host_draw_model_items(&mut source, layout, hidden_copy);
    assert!(
        before_items.iter().any(|geometry| matches!(
            geometry,
            SemanticGeometry::Text { text, .. } if text == "14.14"
        )),
        "the true model length is preserved before save"
    );

    let mut reopened = HostController::with_blank_document([800.0, 600.0]).expect("blank reopened");
    reopened
        .install_snapshot(
            &snapshot,
            PersistenceState::untitled(),
            Some("hidden-rotated.ymodel".into()),
        )
        .expect("install");
    assert_eq!(
        reopened
            .application
            .drawing_view_rotations
            .get(&(reopened.document_id, layout, visible_layer))
            .copied(),
        Some((90.0, (15.0, 5.0))),
        "install restores the visible-layer keyed record"
    );
    let reopened_drawing = reopened.drawing().expect("drawing");
    // `draw_order` is a runtime value: the snapshot decoder hydrates 0 for it
    // (see cad-db snapshot elements). Compare the persisted identity, layer,
    // space and rotated geometry instead of the live runtime draw order.
    let comparable = |rows: &[DbEntity]| -> Vec<(EntityId, LayerId, SpaceId, SemanticGeometry)> {
        rows.iter()
            .map(|row| (row.id, row.layer, row.space.clone(), row.geometry.clone()))
            .collect()
    };
    assert_eq!(
        comparable(&layer_entities(&reopened_drawing, "VIEW_FRONT")),
        comparable(&before_visible),
        "reopened visible rotated geometry"
    );
    assert_eq!(
        comparable(&layer_entities(&reopened_drawing, "VIEW_HIDDEN_FRONT")),
        comparable(&before_hidden),
        "reopened hidden rotated geometry"
    );
    assert_eq!(
        reopened_drawing.layer_attributes(hidden_layer).linetype,
        "DASHED",
        "reopened hidden layer keeps DASHED"
    );
    let reopened_layout = reopened_drawing.layout(layout).expect("layout").clone();
    let source_layout = source
        .application
        .workspace
        .documents
        .get(&document)
        .expect("document")
        .drawing
        .layout(layout)
        .expect("source layout")
        .clone();
    assert_eq!(
        reopened_layout.viewports.len(),
        source_layout.viewports.len()
    );
    for (before, after) in source_layout
        .viewports
        .iter()
        .zip(reopened_layout.viewports.iter())
    {
        assert_same_matrix(
            after.model_to_paper.matrix,
            before.model_to_paper.matrix,
            "reopened viewport fit",
        );
        assert_eq!(after.clip, before.clip);
    }
    let copy_after = reopened_drawing
        .entities()
        .find(|entity| entity.layer == hidden_layer && entity.space == SpaceId::Model)
        .expect("reopened hidden copy row")
        .id;
    let after_items = host_draw_model_items(&mut reopened, layout, copy_after);
    assert_eq!(
        after_items, before_items,
        "DRAWMODELITEMS on the hidden layer matches the pre-save rotated projection"
    );
}
