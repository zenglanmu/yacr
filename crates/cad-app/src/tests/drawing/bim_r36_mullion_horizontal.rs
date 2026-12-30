//! Round-36 BIM horizontal mullions:
//! `MULLIONH <x> <y> <z> <length> <height> <depth> [name...]`.
//!
//! `MULLIONH` creates one model-space `AcDb3dSolid` body whose cross-section
//! is the rectangle on the YZ plane at `x`,
//! `(y ± depth/2, z ± height/2)` (depth along Y, height along Z, corners
//! counter-clockwise about `+X`), extruded along `+X` by `length`. The
//! exact-solid kernel is replaced by the shared fake extrude modeler, so these
//! contracts pin validation, section order, extrusion arguments, one
//! transaction/undo step and the declared BIM identity independently of the
//! kernel. Every refusal checks zero revision, zero entity/BIM change and zero
//! undo step.
//!
//! Wiring note: the registration change adds `mod bim_r36_mullion_horizontal;`
//! to `tests/drawing/mod.rs` and the shared `CommandId::MullionH` /
//! `ArchCommand::MullionH` / `MullionHInput` / table / dispatch / parser entries.

#![allow(unused_imports, unused_macros)]
use super::bim_r1_foundation::{
    assert_native_element, assert_real, assert_text, drawing, execute, p, undo_depth,
};
use super::extrude_profile::with_modeler;
use super::solids::unit_box;
use super::*;
use crate::command_payload::{MullionHInput, MullionInput};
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

const SEED_LINE: u128 = 36_001;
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

fn mullionh_payload(
    x: f64,
    y: f64,
    z: f64,
    length: f64,
    height: f64,
    depth: f64,
    name: Option<&str>,
) -> CommandPayload {
    CommandPayload::Architecture(ArchCommand::MullionH(MullionHInput {
        x,
        y,
        z,
        length,
        height,
        depth,
        name: name.map(str::to_string),
    }))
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
    let error = execute(app, session, CommandId::MullionH, payload).expect_err("must refuse");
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

fn line_edge(curve: &BrepCurve) -> (Point3, Point3) {
    match curve {
        BrepCurve::Line { start, end } => (*start, *end),
        other => panic!("straight edge expected, got {other:?}"),
    }
}

/// The section is a closed four-line loop through the expected corners in the
/// given order.
fn assert_profile(profile: &[BrepCurve], expected: &[Point3; 4]) {
    assert_eq!(profile.len(), 4, "a mullion section has four edges");
    for (index, curve) in profile.iter().enumerate() {
        let BrepCurve::Line { start, end } = curve else {
            panic!("a mullion section is made of straight lines, got {curve:?}");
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
            type_key: "test.blocking-mullionh-boolean".into(),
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

/// A disjoint copy of a closed shell shifted along X.
fn shifted_shell(mut shell: cad_domain::BrepShell, id: u32, dx: f64) -> cad_domain::BrepShell {
    shell.id = id;
    for face in &mut shell.faces {
        if let cad_domain::BrepSurface::Plane { origin, .. } = &mut face.surface {
            origin.x += dx;
        }
        for edge in face.loops.iter_mut().flat_map(|l| l.edges.iter_mut()) {
            if let BrepCurve::Line { start, end } = edge {
                start.x += dx;
                end.x += dx;
            }
        }
    }
    shell
}

/// A modeler that answers with two disjoint closed unit boxes (shifted along X),
/// so the answer tessellates cleanly but is not a single closed solid.
struct TwoShellModeler;

impl SolidModeler for TwoShellModeler {
    fn registration(&self) -> Registration {
        Registration {
            type_key: "test.two-shell-mullionh".into(),
            version: 1,
            priority: 1,
            entity_types: vec!["3DSOLID".into()],
            capabilities: vec!["extrude.profile".into()],
        }
    }

    fn capabilities(&self) -> ModelerCapabilities {
        ModelerCapabilities {
            primitives: ModelerPrimitives::default(),
            booleans: false,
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
        assert!(matches!(
            request.operation,
            SolidOperation::ExtrudeProfile { .. }
        ));
        let mut brep = unit_box();
        let shell = shifted_shell(brep.shells[0].clone(), 1, 2.0);
        brep.shells.push(shell);
        Ok(SolidResult {
            stamp: request.stamp.clone(),
            outcome: SolidOutcome::Success(SolidProduct::Body {
                brep,
                diagnostics: Vec::new(),
            }),
        })
    }
}
fn create_seed_mullion_h(app: &mut Application, session: &mut SessionState) -> EntityId {
    let outcome = execute(
        app,
        session,
        CommandId::MullionH,
        mullionh_payload(1.0, 2.0, 0.0, 3.0, 0.4, 0.2, Some("Seed Mullion H")),
    )
    .expect("seed MULLIONH");
    EntityId(outcome.objects[0].0)
}
#[test]
fn mullionh_creates_one_exact_horizontal_solid_with_bim_and_one_undo() {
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
        CommandId::MullionH,
        mullionh_payload(10.0, 20.0, 2.0, 4.0, 0.5, 0.25, Some("Mullion H A")),
    )
    .expect("MULLIONH");

    assert_eq!(
        outcome.objects.len(),
        1,
        "one created horizontal mullion entity"
    );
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
        assert_eq!(calls.len(), 1, "one extrusion for one horizontal mullion");
        let call = &calls[0];
        assert_eq!(call.curves, 4);
        assert_eq!(call.direction, p(1.0, 0.0, 0.0), "horizontal extrusion");
        assert_eq!(call.distance, 4.0);
        assert_profile(
            &call.profile,
            &[
                p(10.0, 20.0 - 0.125, 2.0 - 0.25),
                p(10.0, 20.0 + 0.125, 2.0 - 0.25),
                p(10.0, 20.0 + 0.125, 2.0 + 0.25),
                p(10.0, 20.0 - 0.125, 2.0 + 0.25),
            ],
        );
        // The section lies in the YZ plane at x, counter-clockwise about +X:
        // the first edge runs along +Y, the second along +Z.
        for curve in &call.profile {
            let (start, end) = line_edge(curve);
            assert_eq!(start.x, 10.0, "section corner on the YZ plane at x");
            assert_eq!(end.x, 10.0, "section corner on the YZ plane at x");
        }
        let (first_start, first_end) = line_edge(&call.profile[0]);
        assert!(
            first_end.y - first_start.y > 0.0,
            "first edge runs along +Y"
        );
        let (second_start, second_end) = line_edge(&call.profile[1]);
        assert!(
            second_end.z - second_start.z > 0.0,
            "second edge runs along +Z"
        );
        let e1 = [
            first_end.x - first_start.x,
            first_end.y - first_start.y,
            first_end.z - first_start.z,
        ];
        let e2 = [
            second_end.x - second_start.x,
            second_end.y - second_start.y,
            second_end.z - second_start.z,
        ];
        let normal_x = e1[1] * e2[2] - e1[2] * e2[1];
        assert!(
            normal_x > 0.0,
            "the section is counter-clockwise about +X (normal x = {normal_x})"
        );
    }
    let element = drawing(&app)
        .bim_element(id)
        .expect("the mullion carries BIM identity");
    assert_native_element(element, "mullion", "Mullion H A");
    assert_text(element, "Identity Data", "Category", "mullion");
    assert_text(element, "Identity Data", "Name", "Mullion H A");
    assert_text(element, "Identity Data", "Title", "Mullion H A");
    for (name, expected) in [
        ("X", 10.0),
        ("Y", 20.0),
        ("Z", 2.0),
        ("Length", 4.0),
        ("Height", 0.5),
        ("Depth", 0.25),
        ("Volume", 0.5),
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
        "MULLIONH",
        "Mullion H A",
        "at (10, 20, 2)",
        "length 4",
        "height 0.5",
        "depth 0.25",
        "volume 0.5",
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
    assert_native_element(restored_element, "mullion", "Mullion H A");
    assert_real(restored_element, "Dimensions", "Volume", 0.5);
    assert_eq!(undo_depth(&app), before.undo + 1);
}
#[test]
fn mullionh_names_explicit_auto_shared_with_vertical_and_duplicates() {
    let (mut app, mut session) = app_with(vec![seed_line()]);
    let calls = with_modeler(&mut app);
    // A vertical mullion already occupies the shared `mullion` category count.
    execute(
        &mut app,
        &mut session,
        CommandId::Mullion,
        mullion_payload(0.0, 0.0, 0.0, 1.0, 0.2, 0.1, Some("Vertical Existing")),
    )
    .expect("seed MULLION");
    let create = |app: &mut Application,
                  session: &mut SessionState,
                  name: Option<&str>|
     -> (EntityId, String) {
        let outcome = execute(
            app,
            session,
            CommandId::MullionH,
            mullionh_payload(0.0, 0.0, 0.0, 2.0, 0.3, 0.15, name),
        )
        .expect("MULLIONH");
        let id = EntityId(outcome.objects[0].0);
        let element = drawing(app).bim_element(id).expect("BIM identity");
        let stored = element.name.clone().expect("element name");
        (id, stored)
    };
    let (first, first_name) = create(&mut app, &mut session, None);
    assert_eq!(
        first_name, "Mullion 2",
        "auto name counts the existing vertical mullion"
    );
    assert_text(
        drawing(&app).bim_element(first).unwrap(),
        "Identity Data",
        "Name",
        "Mullion 2",
    );
    assert_text(
        drawing(&app).bim_element(first).unwrap(),
        "Identity Data",
        "Title",
        "Mullion 2",
    );
    let (_, second_name) = create(&mut app, &mut session, None);
    assert_eq!(second_name, "Mullion 3");
    let (third, third_name) = create(&mut app, &mut session, Some("  Lobby Horizontal  "));
    assert_eq!(third_name, "Lobby Horizontal", "the stored name is trimmed");
    assert_text(
        drawing(&app).bim_element(third).unwrap(),
        "Identity Data",
        "Name",
        "Lobby Horizontal",
    );
    let (fourth, fourth_name) = create(&mut app, &mut session, Some("Lobby Horizontal"));
    assert_eq!(
        fourth_name, "Lobby Horizontal",
        "explicit duplicate horizontal names are allowed"
    );
    assert_ne!(third, fourth);
    let (_, fifth_name) = create(&mut app, &mut session, Some("Vertical Existing"));
    assert_eq!(
        fifth_name, "Vertical Existing",
        "an explicit horizontal name may duplicate a vertical one"
    );
    let (_, sixth_name) = create(&mut app, &mut session, None);
    assert_eq!(
        sixth_name, "Mullion 7",
        "auto_name counts every stored mullion row, vertical and horizontal"
    );
    let sixty_four = "h".repeat(64);
    let (_, seventh_name) = create(&mut app, &mut session, Some(sixty_four.as_str()));
    assert_eq!(seventh_name, sixty_four, "a 64-character name is accepted");
    assert_eq!(category_ids(drawing(&app), "mullion").len(), 8);
    assert_eq!(calls.lock().unwrap().len(), 8);
    assert_eq!(undo_depth(&app), 8);
}
#[test]
fn mullionh_refuses_bad_coordinates_sizes_names_and_payloads() {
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
                mullionh_payload(value, 0.0, 0.0, 1.0, 0.2, 0.1, Some("H")),
                "mullionh.x",
            ),
            (
                mullionh_payload(0.0, value, 0.0, 1.0, 0.2, 0.1, Some("H")),
                "mullionh.y",
            ),
            (
                mullionh_payload(0.0, 0.0, value, 1.0, 0.2, 0.1, Some("H")),
                "mullionh.z",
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
            mullionh_payload(0.0, 0.0, 0.0, value, 0.2, 0.1, Some("H")),
            mullionh_payload(0.0, 0.0, 0.0, 1.0, value, 0.1, Some("H")),
            mullionh_payload(0.0, 0.0, 0.0, 1.0, 0.2, value, Some("H")),
        ] {
            refuse(&mut app, &mut session, payload, "mullionh.size");
        }
    }
    let long_name = "x".repeat(65);
    for name in ["", "   ", "bad\nname", "\t", long_name.as_str()] {
        refuse(
            &mut app,
            &mut session,
            mullionh_payload(0.0, 0.0, 0.0, 1.0, 0.2, 0.1, Some(name)),
            "mullionh.name",
        );
    }
    refuse(
        &mut app,
        &mut session,
        CommandPayload::None,
        "mullionh.payload",
    );
    refuse(
        &mut app,
        &mut session,
        CommandPayload::Architecture(ArchCommand::Level(LevelInput {
            elevation: 0.0,
            name: None,
        })),
        "mullionh.payload",
    );
    refuse(
        &mut app,
        &mut session,
        mullion_payload(0.0, 0.0, 0.0, 1.0, 0.2, 0.1, None),
        "mullionh.payload",
    );
    assert!(
        calls.lock().unwrap().is_empty(),
        "no refusal reaches the modeler"
    );
    assert_eq!(undo_depth(&app), 0);
}
#[test]
fn mullionh_accepts_the_inclusive_extent_bounds() {
    let (mut app, mut session) = app_with(vec![seed_line()]);
    let calls = with_modeler(&mut app);
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::MullionH,
        mullionh_payload(
            1_000_000.0,
            -1_000_000.0,
            1_000_000.0,
            1_000_000.0,
            1_000_000.0,
            1_000_000.0,
            Some("Boundary H"),
        ),
    )
    .expect("MULLIONH at the inclusive bounds");
    let id = EntityId(outcome.objects[0].0);
    let element = drawing(&app).bim_element(id).expect("BIM identity");
    assert_text(element, "Identity Data", "Name", "Boundary H");
    for (name, expected) in [
        ("X", 1_000_000.0),
        ("Y", -1_000_000.0),
        ("Z", 1_000_000.0),
        ("Length", 1_000_000.0),
        ("Height", 1_000_000.0),
        ("Depth", 1_000_000.0),
        ("Volume", 1e18),
    ] {
        assert_real(element, "Dimensions", name, expected);
    }
    let calls = calls.lock().unwrap();
    assert_eq!(calls.len(), 1);
    assert_eq!(calls[0].curves, 4);
    assert_eq!(calls[0].distance, 1_000_000.0);
    assert_eq!(calls[0].direction, p(1.0, 0.0, 0.0));
    assert_profile(
        &calls[0].profile,
        &[
            p(1_000_000.0, -1_500_000.0, 500_000.0),
            p(1_000_000.0, -500_000.0, 500_000.0),
            p(1_000_000.0, -500_000.0, 1_500_000.0),
            p(1_000_000.0, -1_500_000.0, 1_500_000.0),
        ],
    );
}
#[test]
fn mullionh_refuses_without_a_modeler_and_while_the_kernel_is_busy() {
    let (mut app, mut session) = app_with(vec![seed_line()]);
    refuse(
        &mut app,
        &mut session,
        mullionh_payload(0.0, 0.0, 0.0, 1.0, 0.2, 0.1, None),
        "unsupported-runtime: solid-modeler",
    );
    let calls = with_modeler(&mut app);
    let seed = create_seed_mullion_h(&mut app, &mut session);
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
        CommandId::MullionH,
        mullionh_payload(0.0, 0.0, 0.0, 1.0, 0.2, 0.1, Some("Busy H")),
    )
    .expect_err("kernel busy");
    let text = format!("{error:?}");
    assert!(text.contains("mullionh.kernel_busy"), "{text}");
    assert!(
        text.contains("a solid boolean is running; wait for it to settle"),
        "{text}"
    );
    assert_eq!(state(&app), before, "a busy kernel writes nothing");
    assert_eq!(
        calls.lock().unwrap().len(),
        1,
        "the busy horizontal mullion never reaches the modeler"
    );
    release.store(true, Ordering::SeqCst);
    app.abort_solid_boolean();
}
#[test]
fn mullionh_refuses_a_non_single_closed_solid_answer_without_writing() {
    let (mut app, mut session) = app_with(vec![seed_line()]);
    app.set_solid_modeler(Some(Arc::new(TwoShellModeler)));
    let before = state(&app);
    let error = execute(
        &mut app,
        &mut session,
        CommandId::MullionH,
        mullionh_payload(0.0, 0.0, 0.0, 1.0, 0.2, 0.1, Some("TwoShell")),
    )
    .expect_err("must refuse a two-shell answer");
    let text = format!("{error:?}");
    assert!(text.contains("mullionh.solid"), "{text}");
    assert_eq!(state(&app), before, "a bad solid answer writes nothing");
    assert_eq!(undo_depth(&app), 0, "a bad solid answer adds no undo step");
}
#[test]
fn mullionh_round_trips_through_snapshot_and_reopen() {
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
                CommandId::MullionH,
                mullionh_payload(3.0, 4.0, 1.0, 6.0, 0.5, 0.2, Some("Roundtrip Mullion H")),
            ),
        )
        .expect("MULLIONH");
    assert_eq!(outcome.objects.len(), 1);
    let id = EntityId(outcome.objects[0].0);
    assert_eq!(calls.lock().unwrap().len(), 1);
    let snapshot = host.snapshot_document().expect("snapshot");
    let mut reopened = HostController::with_blank_document([800.0, 600.0]).expect("reopen");
    reopened
        .install_snapshot(
            &snapshot,
            PersistenceState::untitled(),
            Some("mullionh.ymodel".into()),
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
    assert_native_element(element, "mullion", "Roundtrip Mullion H");
    assert_text(element, "Identity Data", "Category", "mullion");
    assert_text(element, "Identity Data", "Name", "Roundtrip Mullion H");
    assert_text(element, "Identity Data", "Title", "Roundtrip Mullion H");
    for (name, expected) in [
        ("X", 3.0),
        ("Y", 4.0),
        ("Z", 1.0),
        ("Length", 6.0),
        ("Height", 0.5),
        ("Depth", 0.2),
        ("Volume", 0.6),
    ] {
        assert_real(element, "Dimensions", name, expected);
    }
    assert_eq!(db.entities().count(), 2, "the seed line plus the mullion");
}
#[test]
fn vertical_and_horizontal_mullions_extrude_on_different_axes() {
    let (mut app, mut session) = app_with(vec![seed_line()]);
    let calls = with_modeler(&mut app);
    execute(
        &mut app,
        &mut session,
        CommandId::Mullion,
        mullion_payload(1.0, 2.0, 3.0, 4.0, 5.0, 6.0, None),
    )
    .expect("MULLION");
    execute(
        &mut app,
        &mut session,
        CommandId::MullionH,
        mullionh_payload(1.0, 2.0, 3.0, 7.0, 5.0, 6.0, None),
    )
    .expect("MULLIONH");
    {
        let calls = calls.lock().unwrap();
        assert_eq!(calls.len(), 2);
        let vertical = &calls[0];
        let horizontal = &calls[1];
        assert_eq!(
            vertical.direction,
            p(0.0, 0.0, 1.0),
            "the vertical mullion runs along +Z"
        );
        assert_eq!(
            horizontal.direction,
            p(1.0, 0.0, 0.0),
            "the horizontal mullion runs along +X"
        );
        assert_eq!(vertical.distance, 4.0, "vertical length is its height");
        assert_eq!(horizontal.distance, 7.0, "horizontal length is its length");
        // Vertical section: XY plane at z = 3, width 5 along X, depth 6 along Y.
        assert_eq!(vertical.curves, 4);
        for curve in &vertical.profile {
            let (start, end) = line_edge(curve);
            assert_eq!(start.z, 3.0, "vertical section lies in the XY plane at z");
            assert_eq!(end.z, 3.0, "vertical section lies in the XY plane at z");
        }
        assert_profile(
            &vertical.profile,
            &[
                p(1.0 - 2.5, 2.0 - 3.0, 3.0),
                p(1.0 + 2.5, 2.0 - 3.0, 3.0),
                p(1.0 + 2.5, 2.0 + 3.0, 3.0),
                p(1.0 - 2.5, 2.0 + 3.0, 3.0),
            ],
        );

        // Horizontal section: YZ plane at x = 1, depth 6 along Y, height 5 along Z.
        assert_eq!(horizontal.curves, 4);
        for curve in &horizontal.profile {
            let (start, end) = line_edge(curve);
            assert_eq!(start.x, 1.0, "horizontal section lies in the YZ plane at x");
            assert_eq!(end.x, 1.0, "horizontal section lies in the YZ plane at x");
        }
        assert_profile(
            &horizontal.profile,
            &[
                p(1.0, 2.0 - 3.0, 3.0 - 2.5),
                p(1.0, 2.0 + 3.0, 3.0 - 2.5),
                p(1.0, 2.0 + 3.0, 3.0 + 2.5),
                p(1.0, 2.0 - 3.0, 3.0 + 2.5),
            ],
        );

        let (v0, v1) = line_edge(&vertical.profile[0]);
        let (h0, h1) = line_edge(&horizontal.profile[0]);
        assert!(
            v1.x > v0.x && (v1.y - v0.y).abs() < 1e-9,
            "the vertical footprint's first edge runs along +X"
        );
        assert!(
            h1.y > h0.y && (h1.x - h0.x).abs() < 1e-9,
            "the horizontal section's first edge runs along +Y"
        );
    }

    let db = drawing(&app);
    assert_eq!(
        category_ids(db, "mullion").len(),
        2,
        "vertical and horizontal mullions share the `mullion` category"
    );
    assert_eq!(
        db.bim_elements()
            .values()
            .filter(|element| element.name.as_deref() == Some("Mullion 1"))
            .count(),
        1
    );
    assert_eq!(
        db.bim_elements()
            .values()
            .filter(|element| element.name.as_deref() == Some("Mullion 2"))
            .count(),
        1
    );
    assert_eq!(undo_depth(&app), 2);
}
