//! The architecture commands: `WALL`, `LEVEL`, `GRIDLINE`, `ROOM`.
//!
//! The exact-solid kernel is replaced by the shared fake extrude modeler, so
//! these contracts pin the command layer (validation, one revision, one undo
//! step, BIM identity) independently of the kernel. A carrier with no modeler
//! must refuse by name and write nothing.

#![allow(unused_imports, unused_macros)]
use super::extrude_profile::{with_modeler, ExtrudeCall};
use super::*;

mod levels;
mod openings;
mod slab_opening_support;
mod slab_openings;
use crate::app_arch::{real_property, text_property};
use crate::tests::inquiry::app_from_builder;
use cad_db::{BimElement, BimValue};
use cad_domain::Registration;

fn p(x: f64, y: f64, z: f64) -> Point3 {
    Point3 { x, y, z }
}

fn line(id: u128, start: Point3, end: Point3) -> DbEntity {
    DbEntity {
        object: DbObject {
            id: ObjectId(id),
            type_key: "AcDbLine".into(),
            revision: Revision(0),
            source_handle: None,
        },
        id: EntityId(id),
        layer: LayerId(0),
        space: SpaceId::Model,
        geometry: SemanticGeometry::Line { start, end },
        draw_order: id as i64,
    }
}

fn ref_of(entity: u128) -> SelectionRef {
    SelectionRef {
        document: DocumentId(1),
        entity: EntityId(entity),
        instance: InstancePath::default(),
        sub_element: None,
    }
}

fn app() -> (Application, SessionState) {
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    builder
        .insert_layer(Layer {
            id: LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .unwrap();
    let (app, session, _) = app_from_builder(builder);
    (app, session)
}

fn execute(
    app: &mut Application,
    session: &mut SessionState,
    id: CommandId,
    payload: CommandPayload,
) -> CadResult<CommandOutcome> {
    app.execute(
        session,
        Command {
            schema_version: 1,
            id,
            document: DocumentId(1),
            viewport: ViewportId(1),
            payload,
        },
    )
}

fn refresh(
    app: &mut Application,
    session: &mut SessionState,
    id: CommandId,
) -> CadResult<CommandOutcome> {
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
}

fn drawing(app: &Application) -> &DrawingDatabase {
    &app.workspace.documents[&DocumentId(1)].drawing
}

#[test]
fn wall_creates_one_solid_with_bim_identity_in_one_undo() {
    let (mut app, mut session) = app();
    let calls = with_modeler(&mut app);
    let before = drawing(&app).revision();
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::Wall,
        CommandPayload::Architecture(ArchCommand::Wall(WallInput {
            start: p(0.0, 0.0, 0.0),
            end: p(6.0, 0.0, 0.0),
            thickness: 0.2,
            height: 3.0,
            name: Some("Wall A".into()),
        })),
    )
    .expect("WALL");

    assert_eq!(drawing(&app).revision(), Revision(before.0 + 1));
    assert_eq!(app.history[&DocumentId(1)].undo_depth(), 1);
    assert_eq!(outcome.objects.len(), 1, "one body row");
    let id = EntityId(outcome.objects[0].0);
    let entity = drawing(&app).entity(id).expect("wall body");
    assert_eq!(entity.object.type_key, "AcDb3dSolid");
    assert!(matches!(entity.geometry, SemanticGeometry::Body3d(_)));
    // The footprint is the wall rectangle, extruded by its height.
    let calls = calls.lock().unwrap();
    assert_eq!(calls.len(), 1);
    assert_eq!(calls[0].curves, 4);
    assert_eq!(calls[0].distance, 3.0);
    assert_eq!(calls[0].direction, p(0.0, 0.0, 1.0));
    drop(calls);

    let element = drawing(&app).bim_element(id).expect("bim identity");
    assert_eq!(element.category.as_deref(), Some("wall"));
    assert_eq!(element.name.as_deref(), Some("Wall A"));
    assert_eq!(element.source.connector, "native");
    let dimensions = element
        .psets
        .iter()
        .find(|set| set.name == "Dimensions")
        .expect("dimensions pset");
    let value = |name: &str| {
        dimensions
            .properties
            .iter()
            .find(|property| property.name == name)
            .map(|property| &property.value)
    };
    assert_eq!(
        value("Length"),
        Some(&BimValue::Real {
            value: 6.0,
            ifc_type: None,
            unit: None
        })
    );
    assert_eq!(
        value("Area"),
        Some(&BimValue::Real {
            value: 18.0,
            ifc_type: None,
            unit: None
        })
    );

    // Undo removes the entity row and its BIM block together; redo restores both.
    refresh(&mut app, &mut session, CommandId::Undo).expect("undo");
    assert!(drawing(&app).entity(id).is_none());
    assert!(drawing(&app).bim_element(id).is_none());
    refresh(&mut app, &mut session, CommandId::Redo).expect("redo");
    assert!(drawing(&app).entity(id).is_some());
    assert_eq!(
        drawing(&app)
            .bim_element(id)
            .and_then(|element| element.name.as_deref()),
        Some("Wall A")
    );
}

#[test]
fn bare_wall_without_a_selection_starts_the_two_point_capture_and_commits_a_wall() {
    use crate::host::HostController;

    let mut controller = HostController::with_blank_document([800.0, 600.0]).unwrap();
    controller
        .application
        .set_solid_modeler(Some(std::sync::Arc::new(FakeOpeningModeler)));
    let before = controller.drawing().unwrap().entity_count();

    controller
        .execute(Command {
            schema_version: 1,
            id: CommandId::Wall,
            document: controller.document_id,
            viewport: controller.viewport_id,
            payload: CommandPayload::None,
        })
        .expect("WALL starts the interactive capture");

    assert_eq!(controller.session.draw_command(), Some(CommandId::Wall));
    assert_eq!(controller.session.draw_kind(), Some(DrawToolKind::Line));
    assert!(matches!(
        controller.session.tool,
        crate::ToolState::Drawing(_)
    ));

    controller.capture_tool_point(p(0.0, 0.0, 0.0)).unwrap();
    controller.capture_tool_point(p(4.0, 0.0, 0.0)).unwrap();
    let outcome = controller
        .confirm_draw()
        .expect("the captured wall commits");

    assert_eq!(outcome.objects.len(), 1, "one wall body");
    let after = controller.drawing().unwrap();
    assert_eq!(after.entity_count(), before + 1);
    let body = EntityId(outcome.objects[0].0);
    assert_eq!(
        after
            .bim_elements()
            .get(&body)
            .and_then(|element| element.category.as_deref()),
        Some("wall"),
        "the captured wall carries its BIM identity"
    );
}

#[test]
fn multiple_wall_reopens_the_wall_capture_not_the_line_capture() {
    use crate::host::HostController;

    let mut controller = HostController::with_blank_document([800.0, 600.0]).unwrap();
    controller
        .application
        .set_solid_modeler(Some(std::sync::Arc::new(FakeOpeningModeler)));
    controller
        .execute(Command {
            schema_version: 1,
            id: CommandId::Multiple,
            document: controller.document_id,
            viewport: controller.viewport_id,
            payload: CommandPayload::None,
        })
        .expect("MULTIPLE arms the next capture");

    controller
        .execute(Command {
            schema_version: 1,
            id: CommandId::Wall,
            document: controller.document_id,
            viewport: controller.viewport_id,
            payload: CommandPayload::None,
        })
        .expect("WALL starts the interactive capture");

    controller.capture_tool_point(p(0.0, 0.0, 0.0)).unwrap();
    controller.capture_tool_point(p(3.0, 0.0, 0.0)).unwrap();
    let outcome = controller.confirm_draw().expect("the wall commits");

    assert!(
        outcome
            .diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == "multiple.repeated"),
        "the repeat is reported: {:?}",
        outcome.diagnostics
    );
    assert_eq!(controller.session.draw_command(), Some(CommandId::Wall));
    assert!(matches!(
        controller.session.tool,
        crate::ToolState::Drawing(_)
    ));
}

#[test]
fn wall_without_a_solid_modeler_refuses_by_name_and_writes_nothing() {
    let (mut app, mut session) = app();
    let before = drawing(&app).revision();
    let error = execute(
        &mut app,
        &mut session,
        CommandId::Wall,
        CommandPayload::Architecture(ArchCommand::Wall(WallInput {
            start: p(0.0, 0.0, 0.0),
            end: p(1.0, 0.0, 0.0),
            thickness: 0.2,
            height: 3.0,
            name: None,
        })),
    )
    .expect_err("no modeler");
    let text = match error {
        CadError::Unsupported(text) => text,
        other => panic!("expected Unsupported, got {other:?}"),
    };
    assert!(
        text.contains("unsupported-runtime: solid-modeler"),
        "{text}"
    );
    assert_eq!(drawing(&app).revision(), before);
    assert_eq!(
        app.history
            .get(&DocumentId(1))
            .map(|history| history.undo_depth())
            .unwrap_or(0),
        0
    );
}

#[test]
fn wall_refuses_a_zero_length_baseline_before_staging() {
    let (mut app, mut session) = app();
    let calls = with_modeler(&mut app);
    let before = drawing(&app).revision();
    let error = execute(
        &mut app,
        &mut session,
        CommandId::Wall,
        CommandPayload::Architecture(ArchCommand::Wall(WallInput {
            start: p(2.0, 2.0, 0.0),
            end: p(2.0, 2.0, 0.0),
            thickness: 0.2,
            height: 3.0,
            name: None,
        })),
    )
    .expect_err("degenerate baseline");
    assert!(format!("{error:?}").contains("wall.length"), "{error:?}");
    assert_eq!(drawing(&app).revision(), before);
    assert!(calls.lock().unwrap().is_empty());
}

#[test]
fn level_creates_a_named_datum_line_and_label() {
    let (mut app, mut session) = app();
    let before = drawing(&app).revision();
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::Level,
        CommandPayload::Architecture(ArchCommand::Level(LevelInput {
            elevation: 3.5,
            name: Some("L1".into()),
        })),
    )
    .expect("LEVEL");
    assert_eq!(drawing(&app).revision(), Revision(before.0 + 1));
    assert_eq!(outcome.objects.len(), 2, "datum line + label");
    let id = EntityId(outcome.objects[0].0);
    let element = drawing(&app).bim_element(id).expect("level identity");
    assert_eq!(element.category.as_deref(), Some("level"));
    assert_eq!(element.name.as_deref(), Some("L1"));
    let elevation = element
        .psets
        .iter()
        .flat_map(|set| set.properties.iter())
        .find(|property| property.name == "Elevation")
        .map(|property| property.value.clone());
    assert_eq!(
        elevation,
        Some(BimValue::Real {
            value: 3.5,
            ifc_type: None,
            unit: None
        })
    );
}

#[test]
fn gridline_creates_a_named_line_with_a_bubble_label() {
    let (mut app, mut session) = app();
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::GridLine,
        CommandPayload::Architecture(ArchCommand::Grid(GridInput {
            start: p(0.0, 0.0, 0.0),
            end: p(0.0, 10.0, 0.0),
            name: Some("A".into()),
        })),
    )
    .expect("GRIDLINE");
    assert_eq!(outcome.objects.len(), 2);
    let element = drawing(&app)
        .bim_element(EntityId(outcome.objects[0].0))
        .expect("grid identity");
    assert_eq!(element.category.as_deref(), Some("grid"));
    assert_eq!(element.name.as_deref(), Some("A"));
}

#[test]
fn room_binds_the_selected_closed_boundary_and_reports_its_area() {
    let (mut app, mut session) = app();
    // A 3 x 2 rectangle at z = 0, as four selected lines.
    let lines = [
        line(901, p(0.0, 0.0, 0.0), p(3.0, 0.0, 0.0)),
        line(902, p(3.0, 0.0, 0.0), p(3.0, 2.0, 0.0)),
        line(903, p(3.0, 2.0, 0.0), p(0.0, 2.0, 0.0)),
        line(904, p(0.0, 2.0, 0.0), p(0.0, 0.0, 0.0)),
    ];
    {
        let drawing = Arc::make_mut(
            &mut app
                .workspace
                .documents
                .get_mut(&DocumentId(1))
                .unwrap()
                .drawing,
        );
        let mut staged = drawing
            .begin_drawing_transaction("fixture", TransactionId(77))
            .expect("fixture transaction");
        for entity in lines {
            staged.insert_entity(entity).expect("fixture row");
        }
        staged.commit().expect("fixture commit");
    }
    session.selection = SelectionSet::from_refs((0..4u128).map(|index| ref_of(901 + index)));
    let before = drawing(&app).revision();
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::Room,
        CommandPayload::Architecture(ArchCommand::Room(RoomInput {
            name: "Office 101".into(),
        })),
    )
    .expect("ROOM");
    assert_eq!(drawing(&app).revision(), Revision(before.0 + 1));
    assert_eq!(outcome.objects.len(), 2, "boundary + area label");
    let element = drawing(&app)
        .bim_element(EntityId(outcome.objects[0].0))
        .expect("room identity");
    assert_eq!(element.category.as_deref(), Some("room"));
    let area = element
        .psets
        .iter()
        .flat_map(|set| set.properties.iter())
        .find(|property| property.name == "Area")
        .map(|property| property.value.clone());
    assert_eq!(
        area,
        Some(BimValue::Real {
            value: 6.0,
            ifc_type: None,
            unit: None
        })
    );
}

// ---------------------------------------------------------------- openings ---

struct FakeOpeningModeler;

impl cad_kernel_adapter::SolidModeler for FakeOpeningModeler {
    fn registration(&self) -> Registration {
        Registration {
            type_key: "test.fake-opening".into(),
            version: 1,
            priority: 1,
            entity_types: vec!["3DSOLID".into()],
            capabilities: vec!["extrude.profile".into(), "booleans".into()],
        }
    }

    fn capabilities(&self) -> cad_kernel_adapter::ModelerCapabilities {
        cad_kernel_adapter::ModelerCapabilities {
            primitives: cad_kernel_adapter::ModelerPrimitives::default(),
            booleans: true,
            mass_properties: false,
            chamfer: false,
            offset_face: false,
            extrude_profile: true,
            revolve_profile: false,
            fillet: false,
            shell: false,
            nurbs: false,
        }
    }

    fn execute(
        &self,
        request: &cad_kernel_adapter::SolidRequest<'_>,
        _cancelled: &(dyn Fn() -> bool + Sync),
    ) -> CadResult<cad_kernel_adapter::SolidResult> {
        match request.operation {
            cad_kernel_adapter::SolidOperation::ExtrudeProfile { .. }
            | cad_kernel_adapter::SolidOperation::Boolean { .. } => {
                Ok(cad_kernel_adapter::SolidResult {
                    stamp: request.stamp.clone(),
                    outcome: cad_kernel_adapter::SolidOutcome::Success(
                        cad_kernel_adapter::SolidProduct::Body {
                            brep: super::solids::unit_box(),
                            diagnostics: Vec::new(),
                        },
                    ),
                })
            }
            other => panic!("unexpected operation {other:?}"),
        }
    }
}

fn wall_element() -> BimElement {
    use cad_db::{BimPropertySet, BimSource};
    cad_db::BimElement {
        category: Some("wall".into()),
        name: Some("Wall 1".into()),
        source: BimSource {
            connector: "native".into(),
            document_id: None,
            id: None,
            native_id: None,
        },
        level: None,
        element_type: None,
        material: None,
        psets: vec![
            BimPropertySet {
                name: "Dimensions".into(),
                properties: vec![
                    real_property("Thickness", 0.1),
                    real_property("Height", 1.0),
                    real_property("BaseOffset", 0.0),
                ],
            },
            BimPropertySet {
                name: "Identity Data".into(),
                properties: vec![
                    real_property("StartX", 0.0),
                    real_property("StartY", 0.0),
                    real_property("EndX", 1.0),
                    real_property("EndY", 0.0),
                ],
            },
        ],
        evidence: cad_db::BimEvidence::Declared,
    }
}

fn app_with_wall() -> (Application, SessionState) {
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    builder
        .insert_layer(Layer {
            id: LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .unwrap();
    let body = cad_domain::Body3d {
        kind: cad_domain::BodyKind::Solid,
        exact: cad_domain::BodyExact::Exact(Box::new(super::solids::unit_box())),
        display: cad_domain::BodyDisplay {
            mesh: cad_domain::Mesh::default(),
            edges: Vec::new(),
            tolerance: None,
            precision: cad_domain::Precision::Analytic,
            completeness: cad_domain::Completeness::Complete,
        },
    };
    builder
        .insert_entity(DbEntity {
            object: DbObject {
                id: ObjectId(10),
                type_key: "AcDb3dSolid".into(),
                revision: Revision(0),
                source_handle: None,
            },
            id: EntityId(10),
            layer: LayerId(0),
            space: SpaceId::Model,
            geometry: SemanticGeometry::Body3d(Box::new(body)),
            draw_order: 0,
        })
        .unwrap();
    builder
        .set_entity_bim(EntityId(10), wall_element())
        .unwrap();
    let (mut app, session, _) = app_from_builder(builder);
    app.set_solid_modeler(Some(Arc::new(FakeOpeningModeler)));
    (app, session)
}

#[test]
fn door_cuts_the_selected_wall_and_tags_the_leaf_in_one_undo_step() {
    let (mut app, mut session) = app_with_wall();
    session.selection = SelectionSet::from_refs([ref_of(10)]);
    let before = drawing(&app).revision();
    let outcome = execute(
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
    assert_eq!(drawing(&app).revision(), Revision(before.0 + 1));
    assert_eq!(app.history[&DocumentId(1)].undo_depth(), 1);
    assert_eq!(outcome.objects.len(), 2, "the cut wall + the leaf");
    let leaf = EntityId(outcome.objects[1].0);
    let element = drawing(&app).bim_element(leaf).expect("door identity");
    assert_eq!(element.category.as_deref(), Some("door"));
    assert_eq!(
        element
            .psets
            .iter()
            .flat_map(|set| set.properties.iter())
            .find(|property| property.name == "HostId")
            .map(|property| property.value.clone()),
        Some(BimValue::Text("10".into()))
    );

    // Undo restores the wall body and removes the leaf (one step).
    refresh(&mut app, &mut session, CommandId::Undo).expect("undo");
    assert!(drawing(&app).entity(leaf).is_none());
    assert!(drawing(&app).entity(EntityId(10)).is_some());
    assert!(drawing(&app).bim_element(leaf).is_none());
}

#[test]
fn a_native_door_draws_a_plan_symbol_at_the_cut() {
    let (mut app, mut session) = app_with_wall();
    session.selection = SelectionSet::from_refs([ref_of(10)]);
    let outcome = execute(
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
    let leaf = EntityId(outcome.objects[1].0);
    let (delta, _stats, _ranges) = crate::render_scene::build_scene_stats_with_vendor_indexed(
        drawing(&app),
        TaskStamp::new(DocumentId(1), 0),
        None,
        None,
        &crate::layers::LayerOverrideSet::new(),
        cad_representation::SpaceSelection::Model,
        None,
        crate::render_scene::DisplaySettings {
            plan_cut_micrometres: Some(500_000),
            ..crate::render_scene::DisplaySettings::default()
        },
        None,
    )
    .expect("scene");
    assert!(
        delta.added.iter().any(|batch| {
            batch.color == [0.2, 0.4, 0.75]
                && batch
                    .sources
                    .first()
                    .is_some_and(|source| source.entity == leaf)
        }),
        "the door's derived plan symbol is a line batch tied to the leaf"
    );
    assert!(
        delta
            .added
            .iter()
            .any(|batch| batch.color == [0.72, 0.72, 0.72]),
        "the wall cut reads as a poche fill, not only an outline"
    );
}

#[test]
fn door_refuses_a_selection_that_is_not_a_wall() {
    let (mut app, mut session) = app();
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::Door,
        CommandPayload::Architecture(ArchCommand::Door(HostedOpeningInput {
            offset: 0.5,
            width: 0.2,
            height: 0.6,
            sill: 0.0,
        })),
    );
    assert!(outcome.is_err(), "no selection must refuse");
}

#[test]
fn floor_extrudes_the_selected_profile_into_a_tagged_slab() {
    let (mut app, mut session) = app();
    let calls = with_modeler(&mut app);
    let lines = [
        line(911, p(0.0, 0.0, 0.0), p(3.0, 0.0, 0.0)),
        line(912, p(3.0, 0.0, 0.0), p(3.0, 2.0, 0.0)),
        line(913, p(3.0, 2.0, 0.0), p(0.0, 2.0, 0.0)),
        line(914, p(0.0, 2.0, 0.0), p(0.0, 0.0, 0.0)),
    ];
    {
        let drawing = Arc::make_mut(
            &mut app
                .workspace
                .documents
                .get_mut(&DocumentId(1))
                .unwrap()
                .drawing,
        );
        let mut staged = drawing
            .begin_drawing_transaction("fixture", TransactionId(78))
            .expect("fixture transaction");
        for entity in lines {
            staged.insert_entity(entity).expect("fixture row");
        }
        staged.commit().expect("fixture commit");
    }
    session.selection = SelectionSet::from_refs((0..4u128).map(|index| ref_of(911 + index)));
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::Floor,
        CommandPayload::Architecture(ArchCommand::Floor(SlabInput { thickness: 0.2 })),
    )
    .expect("FLOOR");
    assert_eq!(outcome.objects.len(), 1);
    let calls = calls.lock().unwrap();
    assert_eq!(calls.len(), 1);
    assert_eq!(calls[0].distance, 0.2);
    assert_eq!(calls[0].direction, p(0.0, 0.0, -1.0));
    drop(calls);
    let element = drawing(&app)
        .bim_element(EntityId(outcome.objects[0].0))
        .expect("floor identity");
    assert_eq!(element.category.as_deref(), Some("floor"));
    let volume = element
        .psets
        .iter()
        .flat_map(|set| set.properties.iter())
        .find(|property| property.name == "Volume")
        .map(|property| property.value.clone());
    match volume {
        Some(BimValue::Real { value, .. }) => assert!((value - 1.2).abs() < 1e-12, "{value}"),
        other => panic!("expected a real volume, got {other:?}"),
    }
}

#[test]
fn a_typed_wall_uses_the_opened_source_plan_elevation() {
    use cad_domain::{
        SourceSurface, SourceSurfaceKind, SourceSurfaceTable, SourceSurfaceView, ViewCamera,
        ViewProjection, WorkPlane,
    };

    let derived = SourceSurfaceView {
        camera: ViewCamera {
            eye: p(0.0, 0.0, 13.0),
            target: p(0.0, 0.0, 3.0),
            up: p(0.0, 1.0, 0.0),
            projection: ViewProjection::Orthographic { scale: 0.02 },
        },
        work_plane: WorkPlane {
            origin: p(0.0, 0.0, 3.0),
            u: p(1.0, 0.0, 0.0),
            v: p(0.0, 1.0, 0.0),
        },
    };
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    builder
        .insert_layer(Layer {
            id: LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .unwrap();
    builder
        .set_source_surfaces(
            SourceSurfaceTable::from_rows(vec![SourceSurface {
                id: 30,
                kind: SourceSurfaceKind::View,
                name: "Level 2".into(),
                number: None,
                parent: None,
                class: Some("DBViewPlan".into()),
                is_3d: Some(false),
                has_camera: false,
                source: "rvt".into(),
                restore: None,
                view: Some(derived),
            }])
            .expect("source table"),
        )
        .expect("install");
    let (mut app, mut session, _) = app_from_builder(builder);
    let _calls = with_modeler(&mut app);

    execute(
        &mut app,
        &mut session,
        CommandId::ViewSource,
        CommandPayload::ViewSource(30),
    )
    .expect("VIEWSOURCE");
    assert_eq!(
        app.workspace.viewports[&ViewportId(1)].work_plane.origin.z,
        3.0,
        "the opened source plan sets the level work plane"
    );

    // The typed payload carries z = 0; the command must adopt the work plane.
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::Wall,
        CommandPayload::Architecture(ArchCommand::Wall(WallInput {
            start: p(0.0, 0.0, 0.0),
            end: p(6.0, 0.0, 0.0),
            thickness: 0.2,
            height: 2.8,
            name: Some("Level 2 Wall".into()),
        })),
    )
    .expect("WALL");
    let id = EntityId(outcome.objects[0].0);
    let element = drawing(&app).bim_element(id).expect("BIM identity");
    let dimensions = element
        .psets
        .iter()
        .find(|set| set.name == "Dimensions")
        .expect("dimensions pset");
    let base = dimensions
        .properties
        .iter()
        .find(|property| property.name == "BaseOffset")
        .expect("BaseOffset");
    assert_eq!(
        base.value,
        BimValue::Real {
            value: 3.0,
            ifc_type: None,
            unit: None
        },
        "the wall base follows the opened plan's work plane, not z = 0"
    );
}
