//! Round-31 BIM vertical mullions:
//! `MULLION <x> <y> <z> <height> <width> <depth> [name...]`.
//!
//! `MULLION` creates one model-space `AcDb3dSolid` body whose footprint is the
//! rectangle `[x-width/2, x+width/2] x [y-depth/2, y+depth/2]` on the plane
//! `z` (width along X, depth along Y, corners counter-clockwise about `+Z`),
//! extruded along `+Z` by `height`. The exact-solid kernel is replaced by the
//! shared fake extrude modeler, so these contracts pin validation, footprint
//! order, extrusion arguments, one transaction/undo step and the declared BIM
//! identity independently of the kernel. Every refusal checks zero revision,
//! zero entity/BIM change and zero undo step.
//!
//! Wiring note: the registration change adds `mod bim_r31_mullion;` to
//! `tests/drawing/mod.rs` and the shared `CommandId`/`ArchCommand`/table/
//! dispatch/parser entries.

#![allow(unused_imports, unused_macros)]
use super::bim_r1_foundation::{
    assert_native_element, assert_real, assert_text, drawing, execute, p, undo_depth,
};
use super::extrude_profile::with_modeler;
use super::solids::unit_box;
use super::*;
use crate::command_payload::MullionInput;
use crate::host::HostController;
use crate::tasks::{SolidBooleanOperand, SolidBooleanPlan};
use crate::tests::inquiry::app_from_builder;
use crate::PersistenceState;
use cad_db::{DbEntity, DrawingDatabase, DrawingDatabaseBuilder, Layer};
use cad_domain::{
    BodyKind, BrepCurve, DatabaseId, DocumentId, EntityId, LayerId, Point3, Registration, Revision,
    SemanticGeometry, SpaceId,
};
use cad_kernel_adapter::{
    BooleanOp, ModelerCapabilities, ModelerPrimitives, SolidModeler, SolidOperation, SolidOutcome,
    SolidProduct, SolidRequest, SolidResult,
};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::Duration;

const SEED_LINE: u128 = 31_001;
const MULLION_LAYER: LayerId = LayerId(7);

/// One pre-existing model LINE at draw order 5, so the new body's draw order
/// follows a non-zero model maximum.
fn seed_line() -> DbEntity {
    ent(
        SEED_LINE,
        SemanticGeometry::Line {
            start: p(0.0, 0.0, 0.0),
            end: p(1.0, 0.0, 0.0),
        },
        5,
    )
}

/// Layers 0 and 7 (`MULLIONS`) plus the supplied entities on layer 0.
fn app_with(entities: Vec<DbEntity>) -> (Application, SessionState) {
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    for (id, name) in [(LayerId(0), "0"), (MULLION_LAYER, "MULLIONS")] {
        builder
            .insert_layer(Layer {
                id,
                name: name.into(),
                visible: true,
            })
            .unwrap();
    }
    for entity in entities {
        builder.insert_entity(entity).unwrap();
    }
    let (app, session, _) = app_from_builder(builder);
    (app, session)
}

fn mullion_payload(
    x: f64,
    y: f64,
    z: f64,
    height: f64,
    width: f64,
    depth: f64,
    name: Option<&str>,
) -> CommandPayload {
    CommandPayload::Architecture(ArchCommand::Mullion(MullionInput {
        x,
        y,
        z,
        height,
        width,
        depth,
        name: name.map(str::to_string),
    }))
}

#[derive(Debug, Clone, PartialEq)]
struct State {
    revision: Revision,
    entities: Vec<EntityId>,
    bims: Vec<EntityId>,
    undo: usize,
    redo: usize,
}

fn state(app: &Application) -> State {
    let db = drawing(app);
    let (undo, redo) = app
        .history
        .get(&DocumentId(1))
        .map(|history| (history.undo_depth(), history.redo_depth()))
        .unwrap_or((0, 0));
    State {
        revision: db.revision(),
        entities: db.entities().map(|entity| entity.id).collect(),
        bims: db.bim_elements().keys().copied().collect(),
        undo,
        redo,
    }
}

fn refuse(
    app: &mut Application,
    session: &mut SessionState,
    payload: CommandPayload,
    marker: &str,
) {
    let before = state(app);
    let error = execute(app, session, CommandId::Mullion, payload).expect_err("must refuse");
    let text = format!("{error:?}");
    assert!(text.contains(marker), "expected `{marker}` in {text}");
    assert_eq!(state(app), before, "refusal writes nothing");
}

fn category_ids(db: &DrawingDatabase, category: &str) -> Vec<EntityId> {
    db.bim_elements()
        .iter()
        .filter(|(_, element)| element.category.as_deref() == Some(category))
        .map(|(id, _)| *id)
        .collect()
}

fn assert_points_close(actual: &[Point3], expected: &[Point3]) {
    assert_eq!(actual.len(), expected.len(), "point count");
    for (index, (a, e)) in actual.iter().zip(expected).enumerate() {
        let delta = (a.x - e.x)
            .abs()
            .max((a.y - e.y).abs())
            .max((a.z - e.z).abs());
        assert!(
            delta <= 1e-9,
            "point {index}: expected ({}, {}, {}), got ({}, {}, {})",
            e.x,
            e.y,
            e.z,
            a.x,
            a.y,
            a.z
        );
    }
}

/// The footprint is a closed four-line loop through the expected corners in
/// the given order.
fn assert_profile(profile: &[BrepCurve], expected: &[Point3; 4]) {
    assert_eq!(profile.len(), 4, "a mullion footprint has four edges");
    for (index, curve) in profile.iter().enumerate() {
        let BrepCurve::Line { start, end } = curve else {
            panic!("a mullion footprint is made of straight lines, got {curve:?}");
        };
        assert_points_close(
            &[*start, *end],
            &[expected[index], expected[(index + 1) % 4]],
        );
    }
}

fn host_command(
    document: DocumentId,
    viewport: ViewportId,
    id: CommandId,
    payload: CommandPayload,
) -> Command {
    Command {
        schema_version: 1,
        id,
        document,
        viewport,
        payload,
    }
}

/// A modeler whose boolean blocks until `release` is set, so a real background
/// boolean holds the kernel slot without a real kernel.
struct BlockingBooleanModeler {
    release: Arc<AtomicBool>,
}

impl SolidModeler for BlockingBooleanModeler {
    fn registration(&self) -> Registration {
        Registration {
            type_key: "test.blocking-mullion-boolean".into(),
            version: 1,
            priority: 1,
            entity_types: vec!["3DSOLID".into()],
            capabilities: vec!["booleans".into()],
        }
    }

    fn capabilities(&self) -> ModelerCapabilities {
        ModelerCapabilities {
            primitives: ModelerPrimitives::default(),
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
        request: &SolidRequest<'_>,
        _cancelled: &(dyn Fn() -> bool + Sync),
    ) -> CadResult<SolidResult> {
        assert!(matches!(request.operation, SolidOperation::Boolean { .. }));
        while !self.release.load(Ordering::SeqCst) {
            std::thread::sleep(Duration::from_millis(1));
        }
        Ok(SolidResult {
            stamp: request.stamp.clone(),
            outcome: SolidOutcome::Success(SolidProduct::Body {
                brep: unit_box(),
                diagnostics: Vec::new(),
            }),
        })
    }
}

fn create_seed_mullion(app: &mut Application, session: &mut SessionState) -> EntityId {
    let outcome = execute(
        app,
        session,
        CommandId::Mullion,
        mullion_payload(1.0, 2.0, 0.0, 3.0, 0.4, 0.2, Some("Seed Mullion")),
    )
    .expect("seed MULLION");
    EntityId(outcome.objects[0].0)
}

#[test]
fn mullion_creates_one_exact_solid_with_bim_and_one_undo() {
    let (mut app, mut session) = app_with(vec![seed_line()]);
    session.active_layer = MULLION_LAYER;
    let calls = with_modeler(&mut app);
    execute(
        &mut app,
        &mut session,
        CommandId::Level,
        CommandPayload::Architecture(ArchCommand::Level(LevelInput {
            elevation: 2.0,
            name: Some("Roof Level".into()),
        })),
    )
    .expect("LEVEL");
    let before = state(&app);
    let max_order = drawing(&app)
        .entities()
        .map(|entity| entity.draw_order)
        .max()
        .expect("a seeded drawing has entities");

    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::Mullion,
        mullion_payload(10.0, 20.0, 2.0, 3.0, 0.5, 0.25, Some("Mullion A")),
    )
    .expect("MULLION");

    assert_eq!(outcome.objects.len(), 1, "one created mullion entity");
    let id = EntityId(outcome.objects[0].0);
    let after = state(&app);
    assert_eq!(after.revision, Revision(before.revision.0 + 1));
    assert_eq!(after.entities.len(), before.entities.len() + 1);
    assert_eq!(after.bims.len(), before.bims.len() + 1);
    assert_eq!((after.undo, after.redo), (before.undo + 1, 0));
    assert_eq!(undo_depth(&app), before.undo + 1);

    let entity = drawing(&app).entity(id).expect("created mullion row");
    assert_eq!(entity.object.type_key, "AcDb3dSolid");
    assert_eq!(entity.layer, MULLION_LAYER, "session active layer");
    assert_eq!(entity.space, SpaceId::Model);
    assert_eq!(entity.draw_order, max_order + 1, "model max + 1");
    let SemanticGeometry::Body3d(body) = &entity.geometry else {
        panic!("the mullion row is not a Body3d");
    };
    assert_eq!(body.kind, BodyKind::Solid);
    let brep = body
        .exact_brep()
        .expect("the mullion keeps its exact B-Rep");
    assert_eq!(brep.shells.len(), 1, "one connected closed shell");

    {
        let calls = calls.lock().unwrap();
        assert_eq!(calls.len(), 1, "one extrusion for one mullion");
        let call = &calls[0];
        assert_eq!(call.curves, 4);
        assert_eq!(call.direction, p(0.0, 0.0, 1.0), "vertical extrusion");
        assert_eq!(call.distance, 3.0);
        assert_profile(
            &call.profile,
            &[
                p(10.0 - 0.25, 20.0 - 0.125, 2.0),
                p(10.0 + 0.25, 20.0 - 0.125, 2.0),
                p(10.0 + 0.25, 20.0 + 0.125, 2.0),
                p(10.0 - 0.25, 20.0 + 0.125, 2.0),
            ],
        );
        // Counter-clockwise about +Z: first edge along +X, then +Y.
        let first = match &call.profile[0] {
            BrepCurve::Line { start, end } => (*end).x - start.x,
            other => panic!("straight edge expected, got {other:?}"),
        };
        assert!(first > 0.0, "the first footprint edge runs along +X");
    }

    let element = drawing(&app)
        .bim_element(id)
        .expect("the mullion carries BIM identity");
    assert_native_element(element, "mullion", "Mullion A");
    assert_text(element, "Identity Data", "Category", "mullion");
    assert_text(element, "Identity Data", "Name", "Mullion A");
    assert_text(element, "Identity Data", "Title", "Mullion A");
    for (name, expected) in [
        ("X", 10.0),
        ("Y", 20.0),
        ("Z", 2.0),
        ("Height", 3.0),
        ("Width", 0.5),
        ("Depth", 0.25),
        ("Volume", 0.375),
    ] {
        assert_real(element, "Dimensions", name, expected);
    }
    assert_text(element, "Level", "Name", "Roof Level");
    assert_real(element, "Level", "BaseOffset", 0.0);

    assert_eq!(outcome.diagnostics.len(), 1);
    let diagnostic = &outcome.diagnostics[0];
    assert_eq!(diagnostic.code, "mullion.created");
    assert_eq!(diagnostic.object, Some(outcome.objects[0]));
    let entity_needle = format!("entity {}", id.0);
    for needle in [
        "Mullion A",
        "at (10, 20, 2)",
        "width 0.5",
        "depth 0.25",
        "height 3",
        "volume 0.375",
        entity_needle.as_str(),
    ] {
        assert!(
            diagnostic.message.contains(needle),
            "missing `{needle}` in {}",
            diagnostic.message
        );
    }

    execute(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .expect("undo");
    assert!(drawing(&app).entity(id).is_none(), "undo removes the solid");
    assert!(
        drawing(&app).bim_element(id).is_none(),
        "undo removes BIM identity"
    );
    assert_eq!(drawing(&app).entities().count(), before.entities.len());
    assert_eq!(drawing(&app).bim_elements().len(), before.bims.len());
    assert_eq!(undo_depth(&app), before.undo);
    execute(
        &mut app,
        &mut session,
        CommandId::Redo,
        CommandPayload::None,
    )
    .expect("redo");
    let restored = drawing(&app).entity(id).expect("redo restores the solid");
    assert_eq!(restored.object.type_key, "AcDb3dSolid");
    let restored_element = drawing(&app)
        .bim_element(id)
        .expect("redo restores BIM identity");
    assert_native_element(restored_element, "mullion", "Mullion A");
    assert_real(restored_element, "Dimensions", "Volume", 0.375);
    assert_eq!(undo_depth(&app), before.undo + 1);
}

#[test]
fn mullion_names_explicit_auto_and_duplicates() {
    let (mut app, mut session) = app_with(vec![seed_line()]);
    let calls = with_modeler(&mut app);
    let create = |app: &mut Application,
                  session: &mut SessionState,
                  name: Option<&str>|
     -> (EntityId, String) {
        let outcome = execute(
            app,
            session,
            CommandId::Mullion,
            mullion_payload(0.0, 0.0, 0.0, 1.0, 0.2, 0.1, name),
        )
        .expect("MULLION");
        let id = EntityId(outcome.objects[0].0);
        let element = drawing(app).bim_element(id).expect("BIM identity");
        let stored = element.name.clone().expect("element name");
        (id, stored)
    };

    let (first, first_name) = create(&mut app, &mut session, None);
    assert_eq!(first_name, "Mullion 1");
    assert_text(
        drawing(&app).bim_element(first).unwrap(),
        "Identity Data",
        "Name",
        "Mullion 1",
    );
    assert_text(
        drawing(&app).bim_element(first).unwrap(),
        "Identity Data",
        "Title",
        "Mullion 1",
    );

    let (_, second_name) = create(&mut app, &mut session, None);
    assert_eq!(second_name, "Mullion 2");

    let (third, third_name) = create(&mut app, &mut session, Some("  Lobby Mullion  "));
    assert_eq!(third_name, "Lobby Mullion", "the stored name is trimmed");
    assert_text(
        drawing(&app).bim_element(third).unwrap(),
        "Identity Data",
        "Name",
        "Lobby Mullion",
    );

    let (fourth, fourth_name) = create(&mut app, &mut session, Some("Lobby Mullion"));
    assert_eq!(
        fourth_name, "Lobby Mullion",
        "explicit duplicate names are allowed"
    );
    assert_ne!(third, fourth);
    assert_eq!(category_ids(drawing(&app), "mullion").len(), 4);

    let (_, fifth_name) = create(&mut app, &mut session, None);
    assert_eq!(
        fifth_name, "Mullion 5",
        "auto_name counts every stored mullion row, named or auto"
    );

    let sixty_four = "m".repeat(64);
    let (_, sixth_name) = create(&mut app, &mut session, Some(sixty_four.as_str()));
    assert_eq!(sixth_name, sixty_four, "a 64-character name is accepted");

    assert_eq!(calls.lock().unwrap().len(), 6);
    assert_eq!(undo_depth(&app), 6);
}

#[test]
fn mullion_refuses_bad_coordinates_sizes_names_and_payloads() {
    let (mut app, mut session) = app_with(vec![seed_line()]);
    let calls = with_modeler(&mut app);

    for value in [
        f64::NAN,
        f64::INFINITY,
        f64::NEG_INFINITY,
        1_000_001.0,
        -1_000_001.0,
    ] {
        for (payload, marker) in [
            (
                mullion_payload(value, 0.0, 0.0, 1.0, 0.2, 0.1, Some("M")),
                "mullion.x",
            ),
            (
                mullion_payload(0.0, value, 0.0, 1.0, 0.2, 0.1, Some("M")),
                "mullion.y",
            ),
            (
                mullion_payload(0.0, 0.0, value, 1.0, 0.2, 0.1, Some("M")),
                "mullion.z",
            ),
        ] {
            refuse(&mut app, &mut session, payload, marker);
        }
    }

    for value in [
        0.0,
        -1.0,
        f64::NAN,
        f64::INFINITY,
        f64::NEG_INFINITY,
        1_000_001.0,
    ] {
        for payload in [
            mullion_payload(0.0, 0.0, 0.0, value, 0.2, 0.1, Some("M")),
            mullion_payload(0.0, 0.0, 0.0, 1.0, value, 0.1, Some("M")),
            mullion_payload(0.0, 0.0, 0.0, 1.0, 0.2, value, Some("M")),
        ] {
            refuse(&mut app, &mut session, payload, "mullion.size");
        }
    }

    let long_name = "x".repeat(65);
    for name in ["", "   ", "bad\nname", "\t", long_name.as_str()] {
        refuse(
            &mut app,
            &mut session,
            mullion_payload(0.0, 0.0, 0.0, 1.0, 0.2, 0.1, Some(name)),
            "mullion.name",
        );
    }

    refuse(
        &mut app,
        &mut session,
        CommandPayload::None,
        "mullion.payload",
    );
    refuse(
        &mut app,
        &mut session,
        CommandPayload::Architecture(ArchCommand::Level(LevelInput {
            elevation: 0.0,
            name: None,
        })),
        "mullion.payload",
    );

    assert!(
        calls.lock().unwrap().is_empty(),
        "no refusal reaches the modeler"
    );
    assert_eq!(undo_depth(&app), 0);
}

#[test]
fn mullion_accepts_the_inclusive_extent_bounds() {
    let (mut app, mut session) = app_with(vec![seed_line()]);
    let calls = with_modeler(&mut app);
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::Mullion,
        mullion_payload(
            1_000_000.0,
            -1_000_000.0,
            1_000_000.0,
            1_000_000.0,
            1_000_000.0,
            1_000_000.0,
            Some("Boundary"),
        ),
    )
    .expect("MULLION at the inclusive bounds");
    let id = EntityId(outcome.objects[0].0);
    let element = drawing(&app).bim_element(id).expect("BIM identity");
    assert_text(element, "Identity Data", "Name", "Boundary");
    for (name, expected) in [
        ("X", 1_000_000.0),
        ("Y", -1_000_000.0),
        ("Z", 1_000_000.0),
        ("Height", 1_000_000.0),
        ("Width", 1_000_000.0),
        ("Depth", 1_000_000.0),
        ("Volume", 1e18),
    ] {
        assert_real(element, "Dimensions", name, expected);
    }
    let calls = calls.lock().unwrap();
    assert_eq!(calls.len(), 1);
    assert_eq!(calls[0].curves, 4);
    assert_eq!(calls[0].distance, 1_000_000.0);
    assert_eq!(calls[0].direction, p(0.0, 0.0, 1.0));
}

#[test]
fn mullion_refuses_without_a_modeler_and_while_the_kernel_is_busy() {
    let (mut app, mut session) = app_with(vec![seed_line()]);
    refuse(
        &mut app,
        &mut session,
        mullion_payload(0.0, 0.0, 0.0, 1.0, 0.2, 0.1, None),
        "unsupported-runtime: solid-modeler",
    );

    let calls = with_modeler(&mut app);
    let seed = create_seed_mullion(&mut app, &mut session);
    let seed_entity = drawing(&app).entity(seed).expect("seed mullion").clone();
    let seed_brep = match &seed_entity.geometry {
        SemanticGeometry::Body3d(body) => body.exact_brep().expect("exact seed brep").clone(),
        other => panic!("expected a Body3d, got {other:?}"),
    };
    let release = Arc::new(AtomicBool::new(false));
    let operands: Vec<SolidBooleanOperand> = (0..2)
        .map(|_| SolidBooleanOperand {
            id: seed_entity.id,
            revision: seed_entity.object.revision,
            brep: seed_brep.clone(),
            snapshot: seed_entity.clone(),
        })
        .collect();
    let plan = SolidBooleanPlan {
        document: DocumentId(1),
        op: BooleanOp::Union,
        layer: LayerId(0),
        space: SpaceId::Model,
        draw_order: 0,
        operands,
    };
    app.start_solid_boolean(
        plan,
        Arc::new(BlockingBooleanModeler {
            release: release.clone(),
        }),
    )
    .expect("hold the boolean slot");
    assert!(app.solid_boolean_running(), "the kernel slot is held");

    let before = state(&app);
    let error = execute(
        &mut app,
        &mut session,
        CommandId::Mullion,
        mullion_payload(0.0, 0.0, 0.0, 1.0, 0.2, 0.1, Some("Busy")),
    )
    .expect_err("kernel busy");
    let text = format!("{error:?}");
    assert!(text.contains("mullion.kernel_busy"), "{text}");
    assert!(
        text.contains("a solid boolean is running; wait for it to settle"),
        "{text}"
    );
    assert_eq!(state(&app), before, "a busy kernel writes nothing");
    assert_eq!(
        calls.lock().unwrap().len(),
        1,
        "the busy mullion never reaches the modeler"
    );

    release.store(true, Ordering::SeqCst);
    app.abort_solid_boolean();
}

#[test]
fn mullion_round_trips_through_snapshot_and_reopen() {
    let mut host = HostController::with_blank_document([800.0, 600.0]).expect("blank");
    let document = host.document_id;
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    for (id, name) in [(LayerId(0), "0"), (MULLION_LAYER, "MULLIONS")] {
        builder
            .insert_layer(Layer {
                id,
                name: name.into(),
                visible: true,
            })
            .unwrap();
    }
    builder.insert_entity(seed_line()).unwrap();
    host.application
        .workspace
        .documents
        .get_mut(&document)
        .expect("document")
        .drawing = Arc::new(builder.finish().unwrap());
    host.session.active_layer = MULLION_LAYER;
    let calls = with_modeler(&mut host.application);
    let outcome = host
        .application
        .execute(
            &mut host.session,
            host_command(
                document,
                host.viewport_id,
                CommandId::Mullion,
                mullion_payload(3.0, 4.0, 1.0, 5.0, 0.4, 0.2, Some("Roundtrip Mullion")),
            ),
        )
        .expect("MULLION");
    assert_eq!(outcome.objects.len(), 1);
    let id = EntityId(outcome.objects[0].0);
    assert_eq!(calls.lock().unwrap().len(), 1);

    let snapshot = host.snapshot_document().expect("snapshot");
    let mut reopened = HostController::with_blank_document([800.0, 600.0]).expect("reopen");
    reopened
        .install_snapshot(
            &snapshot,
            PersistenceState::untitled(),
            Some("mullion.ymodel".into()),
        )
        .expect("install");

    let reopened_document = reopened.document_id;
    let db = &reopened.application.workspace.documents[&reopened_document].drawing;
    let ids = category_ids(db, "mullion");
    assert_eq!(ids, vec![id], "the persisted mullion keeps its entity id");
    let entity = db.entity(id).expect("reopened mullion row");
    assert_eq!(entity.object.type_key, "AcDb3dSolid");
    assert_eq!(entity.layer, MULLION_LAYER);
    assert_eq!(entity.space, SpaceId::Model);
    let SemanticGeometry::Body3d(body) = &entity.geometry else {
        panic!("expected a Body3d after reopen");
    };
    assert_eq!(body.kind, BodyKind::Solid);
    let brep = body.exact_brep().expect("reopened exact B-Rep");
    assert_eq!(brep.shells.len(), 1);
    let element = db.bim_element(id).expect("reopened BIM identity");
    assert_native_element(element, "mullion", "Roundtrip Mullion");
    assert_text(element, "Identity Data", "Category", "mullion");
    assert_text(element, "Identity Data", "Name", "Roundtrip Mullion");
    assert_text(element, "Identity Data", "Title", "Roundtrip Mullion");
    for (name, expected) in [
        ("X", 3.0),
        ("Y", 4.0),
        ("Z", 1.0),
        ("Height", 5.0),
        ("Width", 0.4),
        ("Depth", 0.2),
        ("Volume", 0.4),
    ] {
        assert_real(element, "Dimensions", name, expected);
    }
    assert_eq!(db.entities().count(), 2, "the seed line plus the mullion");
}
