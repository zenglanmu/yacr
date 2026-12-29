//! Round-10 BIM: `OPENINGPROFILE <offset> <width> <height> <sill>
//! <CIRCLE|ELLIPSE|ARCH>` cuts a non-rectangular opening into the selected
//! wall.
//!
//! The fixture wall is `[0,1] x [0,0.1] x [0,1]` in stored BIM psets (baseline
//! `(0,0)-(1,0)`, thickness `0.1`, height `1.0`, base `0.0`). The fake cut
//! modeler records the `ExtrudeProfile` cutter and the `Subtract` boolean and
//! answers both with the shared unit box, so the tests pin the command layer
//! (validation, cutter profile, marker, BIM psets, one transaction/undo step,
//! restore on undo, replay on redo) independently of the exact kernel.
//!
//! `CIRCLE` and `ARCH` cutters are exact (circle/arc profiles) and report
//! `approximate=false`; the `ELLIPSE` cutter is the documented 64-segment
//! polygon approximation and reports `approximate=true`. Every refusal happens
//! before the kernel runs: zero revision, zero entity row, zero undo entry and
//! zero modeler call.

#![allow(unused_imports, unused_macros)]
use super::extrude_profile::{CutCall, FakeCutModeler};
use super::solids::{plane_face, unit_box};
use super::*;

use crate::app_arch::{real_property, text_property};
use crate::tests::inquiry::app_from_builder;
use cad_db::{
    BimElement, BimPropertySet, BimSource, DbEntity, DbObject, DrawingDatabaseBuilder, Layer,
};
use cad_domain::{
    Body3d, BodyDisplay, BodyExact, BodyKind, BrepCurve, BrepData, BrepShell, CadError,
    Completeness, InstancePath, Mesh, Precision, SubElementId,
};
use std::sync::{Arc, Mutex};

fn p(x: f64, y: f64, z: f64) -> Point3 {
    Point3 { x, y, z }
}

fn drawing(app: &Application) -> &cad_db::DrawingDatabase {
    &app.workspace.documents[&DocumentId(1)].drawing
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

fn undo_depth(app: &Application) -> usize {
    app.history
        .get(&DocumentId(1))
        .map(|history| history.undo_depth())
        .unwrap_or(0)
}

fn refusal_text(error: CadError) -> String {
    match error {
        CadError::InvalidInput(text) | CadError::Unsupported(text) => text,
        other => panic!("expected a named refusal, got {other:?}"),
    }
}

fn profile_input(offset: f64, width: f64, height: f64, sill: f64, shape: &str) -> CommandPayload {
    CommandPayload::Architecture(ArchCommand::OpeningProfile(OpeningProfileInput {
        offset,
        width,
        height,
        sill,
        shape: shape.to_string(),
    }))
}

fn assert_point(actual: Point3, expected: (f64, f64, f64)) {
    assert!(
        (actual.x - expected.0).abs() < 1e-9
            && (actual.y - expected.1).abs() < 1e-9
            && (actual.z - expected.2).abs() < 1e-9,
        "{actual:?} vs {expected:?}"
    );
}

// ---------------------------------------------------------------- fixtures ---

fn wall_element() -> BimElement {
    BimElement {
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
            BimPropertySet {
                name: "Level".into(),
                properties: vec![
                    text_property("Id", "7"),
                    text_property("Name", "Level 1"),
                    real_property("BaseOffset", 0.0),
                ],
            },
        ],
        evidence: cad_db::BimEvidence::Declared,
    }
}

/// The fixture wall's original exact body: a 2x2x2 box, distinct from the
/// unit box the fake modeler answers the boolean with, so replacing the wall
/// geometry is observable.
fn box_brep(extent: f64) -> BrepData {
    let corners = [
        p(0.0, 0.0, 0.0),
        p(extent, 0.0, 0.0),
        p(extent, extent, 0.0),
        p(0.0, extent, 0.0),
        p(0.0, 0.0, extent),
        p(extent, 0.0, extent),
        p(extent, extent, extent),
        p(0.0, extent, extent),
    ];
    let cycles: [&[usize]; 6] = [
        &[0, 3, 2, 1],
        &[4, 5, 6, 7],
        &[0, 1, 5, 4],
        &[1, 2, 6, 5],
        &[2, 3, 7, 6],
        &[3, 0, 4, 7],
    ];
    let faces = cycles
        .iter()
        .enumerate()
        .map(|(id, cycle)| {
            let points: Vec<Point3> = cycle.iter().map(|&index| corners[index]).collect();
            plane_face(id as u32, &points)
        })
        .collect();
    BrepData {
        shells: vec![BrepShell { id: 0, faces }],
        placement: None,
        tolerance: None,
        kernel_record: None,
    }
}

fn wall_body() -> SemanticGeometry {
    let body = Body3d {
        kind: BodyKind::Solid,
        exact: BodyExact::Exact(Box::new(box_brep(2.0))),
        display: BodyDisplay {
            mesh: Mesh::default(),
            edges: Vec::new(),
            tolerance: None,
            precision: Precision::Analytic,
            completeness: Completeness::Complete,
        },
    };
    SemanticGeometry::Body3d(Box::new(body))
}

fn app_with_host(
    geometry: SemanticGeometry,
    element: Option<BimElement>,
) -> (Application, SessionState) {
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    builder
        .insert_layer(Layer {
            id: LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .unwrap();
    let type_key = crate::app_drawing::class_name(&geometry).to_string();
    builder
        .insert_entity(DbEntity {
            object: DbObject {
                id: ObjectId(10),
                type_key,
                revision: Revision(0),
                source_handle: None,
            },
            id: EntityId(10),
            layer: LayerId(0),
            space: SpaceId::Model,
            geometry,
            draw_order: 0,
        })
        .unwrap();
    if let Some(element) = element {
        builder.set_entity_bim(EntityId(10), element).unwrap();
    }
    let (app, session, _) = app_from_builder(builder);
    (app, session)
}

fn app_with_host_modeler(
    geometry: SemanticGeometry,
    element: Option<BimElement>,
) -> (Application, SessionState, Arc<Mutex<Vec<CutCall>>>) {
    let (mut app, session) = app_with_host(geometry, element);
    let calls = Arc::new(Mutex::new(Vec::new()));
    app.set_solid_modeler(Some(Arc::new(FakeCutModeler {
        calls: calls.clone(),
    })));
    (app, session, calls)
}

fn app_with_wall() -> (Application, SessionState, Arc<Mutex<Vec<CutCall>>>) {
    app_with_host_modeler(wall_body(), Some(wall_element()))
}

fn wall_brep(app: &Application) -> BrepData {
    let wall = drawing(app).entity(EntityId(10)).expect("wall row");
    match &wall.geometry {
        SemanticGeometry::Body3d(body) => body.exact_brep().cloned().expect("exact wall brep"),
        other => panic!("expected a wall body, got {other:?}"),
    }
}

fn polyline_points(app: &Application, marker: EntityId) -> Vec<Point3> {
    let entity = drawing(app).entity(marker).expect("marker row");
    assert_eq!(entity.object.type_key, "AcDbPolyline");
    let SemanticGeometry::Polyline {
        points,
        bulges,
        closed,
        width,
    } = &entity.geometry
    else {
        panic!("the opening marker is a closed polyline, not a solid");
    };
    assert!(*closed, "the boundary marker is a closed outline");
    assert!(bulges.is_empty());
    assert_eq!(*width, 0.0);
    points.clone()
}

// ------------------------------------------------------------ shared checks ---

struct Expect {
    shape: &'static str,
    offset: f64,
    width: f64,
    height: f64,
    sill: f64,
    volume: f64,
    approximate: bool,
    before_revision: Revision,
    original_brep: BrepData,
}

fn assert_applied(app: &Application, outcome: &CommandOutcome, expect: Expect) -> EntityId {
    let db = drawing(app);
    assert_eq!(
        db.revision(),
        Revision(expect.before_revision.0 + 1),
        "one revision"
    );
    assert_eq!(undo_depth(app), 1, "one undo step");
    assert_eq!(
        outcome.objects.len(),
        2,
        "the cut wall + the boundary marker"
    );
    assert_eq!(outcome.objects[0], ObjectId(10));
    assert!(outcome.changes.is_some(), "the change set is reported");
    let marker = EntityId(outcome.objects[1].0);

    // The host wall body was replaced by the subtract answer and differs from
    // the fixture's original body.
    let wall_after = wall_brep(app);
    assert_ne!(
        wall_after, expect.original_brep,
        "the host wall geometry changed"
    );
    assert_eq!(
        wall_after,
        unit_box(),
        "the modeler's subtract answer became the wall body"
    );

    // The boundary marker is a closed polyline on the host's layer/space.
    let entity = db.entity(marker).expect("marker row");
    assert_eq!(entity.object.type_key, "AcDbPolyline");
    assert_eq!(entity.layer, LayerId(0));
    assert_eq!(entity.space, SpaceId::Model);
    assert_eq!(entity.draw_order, 1);
    assert!(!polyline_points(app, marker).is_empty());

    // The opening BIM identity.
    let element = db.bim_element(marker).expect("opening identity");
    assert_eq!(element.category.as_deref(), Some("opening"));
    assert_eq!(element.name.as_deref(), Some("Opening 1"));
    assert_eq!(element.source.connector, "native");
    assert_eq!(
        element.pset_text("Identity Data", "Category"),
        Some("opening")
    );
    assert_eq!(
        element.pset_text("Identity Data", "Name"),
        Some("Opening 1")
    );
    assert_eq!(
        element.pset_text("Identity Data", "Shape"),
        Some(expect.shape)
    );
    assert_eq!(
        element.pset_text("Identity Data", "HostEntityId"),
        Some("10")
    );
    assert_eq!(
        element.pset_text("Identity Data", "HostName"),
        Some("Wall 1")
    );
    for set in ["Dimensions", "Opening Data"] {
        assert_eq!(
            element.pset_real(set, "Width"),
            Some(expect.width),
            "{set} width"
        );
        assert_eq!(
            element.pset_real(set, "Height"),
            Some(expect.height),
            "{set} height"
        );
        assert_eq!(
            element.pset_real(set, "Sill"),
            Some(expect.sill),
            "{set} sill"
        );
        assert_eq!(
            element.pset_real(set, "Offset"),
            Some(expect.offset),
            "{set} offset"
        );
        assert_eq!(
            element.pset_text(set, "Shape"),
            Some(expect.shape),
            "{set} shape"
        );
    }
    assert_eq!(element.pset_text("Opening Data", "HostId"), Some("10"));
    let volume = element
        .pset_real("Dimensions", "Volume")
        .expect("volume property");
    assert!(
        (volume - expect.volume).abs() < 1e-9,
        "volume {volume} vs {}",
        expect.volume
    );
    let approximation = if expect.approximate {
        "polygonal-64"
    } else {
        "exact"
    };
    assert_eq!(
        element.pset_text("Dimensions", "Approximation"),
        Some(approximation)
    );
    // The host's Level pset was copied.
    assert_eq!(element.pset_text("Level", "Id"), Some("7"));
    assert_eq!(element.pset_text("Level", "Name"), Some("Level 1"));
    assert_eq!(element.pset_real("Level", "BaseOffset"), Some(0.0));

    // The applied diagnostic names the opening, shape, dimensions, host and
    // approximation flag.
    let diagnostic = outcome
        .diagnostics
        .iter()
        .find(|diagnostic| diagnostic.code == "openingprofile.applied")
        .expect("openingprofile.applied diagnostic");
    assert_eq!(diagnostic.object, Some(ObjectId(marker.0)));
    let message = &diagnostic.message;
    for needle in [
        expect.shape.to_string(),
        "Opening 1".to_string(),
        format!("offset {}", expect.offset),
        format!("width {}", expect.width),
        format!("height {}", expect.height),
        format!("sill {}", expect.sill),
        "wall 10".to_string(),
        format!("approximate={}", expect.approximate),
    ] {
        assert!(
            message.contains(&needle),
            "diagnostic {message:?} must contain {needle:?}"
        );
    }
    marker
}

fn assert_undo_redo(
    app: &mut Application,
    session: &mut SessionState,
    marker: EntityId,
    original: &BrepData,
) {
    refresh(app, session, CommandId::Undo).expect("undo");
    assert!(
        drawing(app).entity(marker).is_none(),
        "undo removes the marker"
    );
    assert!(
        drawing(app).bim_element(marker).is_none(),
        "undo removes the opening BIM row"
    );
    assert_eq!(
        wall_brep(app),
        *original,
        "undo restores the wall's original exact geometry"
    );
    assert_eq!(undo_depth(app), 0);
    assert!(
        drawing(app)
            .bim_elements()
            .values()
            .all(|element| element.category.as_deref() != Some("opening")),
        "no opening BIM row survives the undo"
    );
    refresh(app, session, CommandId::Redo).expect("redo");
    assert_eq!(wall_brep(app), unit_box(), "redo re-applies the cut");
    assert!(
        drawing(app).entity(marker).is_some(),
        "redo restores the marker"
    );
    let element = drawing(app)
        .bim_element(marker)
        .expect("redo restores the opening BIM row");
    assert_eq!(element.category.as_deref(), Some("opening"));
    assert_eq!(element.name.as_deref(), Some("Opening 1"));
    assert_eq!(undo_depth(app), 1);
}

fn expect_refusal(
    app: &mut Application,
    session: &mut SessionState,
    calls: &Arc<Mutex<Vec<CutCall>>>,
    payload: CommandPayload,
    code: &str,
) -> String {
    let before_revision = drawing(app).revision();
    let before_entities = drawing(app).entity_count();
    let error = execute(app, session, CommandId::OpeningProfile, payload).expect_err("must refuse");
    let text = refusal_text(error);
    assert!(
        text.starts_with(&format!("{code}:")),
        "expected {code}, got {text}"
    );
    assert_eq!(
        drawing(app).revision(),
        before_revision,
        "{code} must not write"
    );
    assert_eq!(
        drawing(app).entity_count(),
        before_entities,
        "{code} must not insert a row"
    );
    assert_eq!(undo_depth(app), 0, "{code} must not record undo");
    assert!(
        calls.lock().unwrap().is_empty(),
        "{code} must not call the modeler"
    );
    assert!(
        drawing(app)
            .bim_elements()
            .values()
            .all(|element| element.category.as_deref() != Some("opening")),
        "{code} must not create an opening"
    );
    text
}

// ------------------------------------------------------------------ shapes ---

#[test]
fn openingprofile_cuts_an_exact_circular_opening_with_a_cylinder_cutter() {
    let (mut app, mut session, calls) = app_with_wall();
    session.selection = SelectionSet::from_refs([ref_of(10)]);
    let original = wall_brep(&app);
    let before = drawing(&app).revision();
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::OpeningProfile,
        profile_input(0.5, 0.2, 0.2, 0.1, "circle"),
    )
    .expect("OPENINGPROFILE CIRCLE (lowercase shape token)");
    let marker = assert_applied(
        &app,
        &outcome,
        Expect {
            shape: "CIRCLE",
            offset: 0.5,
            width: 0.2,
            height: 0.2,
            sill: 0.1,
            volume: std::f64::consts::PI * 0.1 * 0.1 * 0.1,
            approximate: false,
            before_revision: before,
            original_brep: original.clone(),
        },
    );
    {
        let calls = calls.lock().unwrap();
        assert_eq!(calls.len(), 2, "one cutter extrusion + one subtract");
        let CutCall::Extrude {
            curves,
            direction,
            distance,
            profile,
        } = &calls[0]
        else {
            panic!("the first call must be the cutter extrusion");
        };
        assert_eq!(*curves, 1, "one exact full-circle profile curve");
        assert_point(*direction, (0.0, 1.0, 0.0));
        assert!((distance - 0.2).abs() < 1e-12, "thickness 0.1 + 2 margins");
        let [BrepCurve::Circle {
            center,
            normal,
            u_dir,
            radius,
        }] = profile.as_slice()
        else {
            panic!("the circle cutter is exactly one Circle curve: {profile:?}");
        };
        // The cutter plane is 0.05 beyond the near face y = -0.05; the circle
        // centre sits at (offset, sill + height/2).
        assert_point(*center, (0.5, -0.1, 0.2));
        assert_point(*normal, (0.0, 1.0, 0.0));
        assert_point(*u_dir, (1.0, 0.0, 0.0));
        assert!((radius - 0.1).abs() < 1e-12);
        assert_eq!(calls[1], CutCall::Subtract);
    }
    let points = polyline_points(&app, marker);
    assert_eq!(points.len(), 32, "a 32-segment closed boundary outline");
    for point in &points {
        assert!((point.y + 0.05).abs() < 1e-9, "marker on the near face");
        let radius = ((point.x - 0.5).powi(2) + (point.z - 0.2).powi(2)).sqrt();
        assert!((radius - 0.1).abs() < 1e-9, "{point:?}");
    }
    let min_x = points.iter().map(|q| q.x).fold(f64::INFINITY, f64::min);
    let max_x = points.iter().map(|q| q.x).fold(f64::NEG_INFINITY, f64::max);
    let min_z = points.iter().map(|q| q.z).fold(f64::INFINITY, f64::min);
    let max_z = points.iter().map(|q| q.z).fold(f64::NEG_INFINITY, f64::max);
    assert!(
        (min_x - 0.4).abs() < 1e-9 && (max_x - 0.6).abs() < 1e-9,
        "{min_x}..{max_x}"
    );
    assert!(
        (min_z - 0.1).abs() < 1e-9 && (max_z - 0.3).abs() < 1e-9,
        "{min_z}..{max_z}"
    );

    assert_undo_redo(&mut app, &mut session, marker, &original);
}

#[test]
fn openingprofile_cuts_a_documented_polygonal_ellipse_and_reports_approximate() {
    let (mut app, mut session, calls) = app_with_wall();
    session.selection = SelectionSet::from_refs([ref_of(10)]);
    let original = wall_brep(&app);
    let before = drawing(&app).revision();
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::OpeningProfile,
        profile_input(0.5, 0.4, 0.2, 0.1, "ELLIPSE"),
    )
    .expect("OPENINGPROFILE ELLIPSE");
    // The disclosed 64-segment polygon approximation of the ellipse.
    let polygon_area = 0.5 * 64.0 * 0.2 * 0.1 * (std::f64::consts::TAU / 64.0).sin();
    let marker = assert_applied(
        &app,
        &outcome,
        Expect {
            shape: "ELLIPSE",
            offset: 0.5,
            width: 0.4,
            height: 0.2,
            sill: 0.1,
            volume: polygon_area * 0.1,
            approximate: true,
            before_revision: before,
            original_brep: original.clone(),
        },
    );
    {
        let calls = calls.lock().unwrap();
        assert_eq!(calls.len(), 2);
        let CutCall::Extrude {
            curves,
            direction,
            distance,
            profile,
        } = &calls[0]
        else {
            panic!("the first call must be the cutter extrusion");
        };
        assert_eq!(*curves, 64, "the bounded 64-segment ellipse polygon");
        assert_point(*direction, (0.0, 1.0, 0.0));
        assert!((distance - 0.2).abs() < 1e-12);
        assert!(
            profile
                .iter()
                .all(|curve| matches!(curve, BrepCurve::Line { .. })),
            "the approximate cutter is a closed line polygon"
        );
        // Vertices lie on the ellipse (x-0.5)^2/0.2^2 + (z-0.2)^2/0.1^2 = 1
        // and the loop closes last end == first start.
        let first = match &profile[0] {
            BrepCurve::Line { start, .. } => *start,
            other => panic!("expected a line, got {other:?}"),
        };
        let last = match &profile[63] {
            BrepCurve::Line { end, .. } => *end,
            other => panic!("expected a line, got {other:?}"),
        };
        assert_point(last, (first.x, first.y, first.z));
        for curve in profile {
            let BrepCurve::Line { start, end } = curve else {
                unreachable!()
            };
            for point in [start, end] {
                assert!((point.y + 0.1).abs() < 1e-9, "{point:?}");
                let unit = ((point.x - 0.5) / 0.2).powi(2) + ((point.z - 0.2) / 0.1).powi(2);
                assert!((unit - 1.0).abs() < 1e-9, "{point:?}");
            }
        }
        assert_eq!(calls[1], CutCall::Subtract);
    }
    let points = polyline_points(&app, marker);
    assert_eq!(points.len(), 32);
    for point in &points {
        assert!((point.y + 0.05).abs() < 1e-9);
        let unit = ((point.x - 0.5) / 0.2).powi(2) + ((point.z - 0.2) / 0.1).powi(2);
        assert!((unit - 1.0).abs() < 1e-9, "{point:?}");
    }
    assert_undo_redo(&mut app, &mut session, marker, &original);
}

#[test]
fn openingprofile_cuts_an_exact_arched_opening_with_a_semicircular_head() {
    let (mut app, mut session, calls) = app_with_wall();
    session.selection = SelectionSet::from_refs([ref_of(10)]);
    let original = wall_brep(&app);
    let before = drawing(&app).revision();
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::OpeningProfile,
        profile_input(0.5, 0.4, 0.35, 0.1, "ARCH"),
    )
    .expect("OPENINGPROFILE ARCH");
    // Flat bottom width x springline (height - width/2) plus the semicircular
    // head of radius width/2.
    let arch_area = 0.4 * 0.15 + 0.5 * std::f64::consts::PI * 0.2 * 0.2;
    let marker = assert_applied(
        &app,
        &outcome,
        Expect {
            shape: "ARCH",
            offset: 0.5,
            width: 0.4,
            height: 0.35,
            sill: 0.1,
            volume: arch_area * 0.1,
            approximate: false,
            before_revision: before,
            original_brep: original.clone(),
        },
    );
    {
        let calls = calls.lock().unwrap();
        assert_eq!(calls.len(), 2);
        let CutCall::Extrude {
            curves,
            direction,
            distance,
            profile,
        } = &calls[0]
        else {
            panic!("the first call must be the cutter extrusion");
        };
        assert_eq!(*curves, 4, "two jambs + bottom edge + one exact arc");
        assert_point(*direction, (0.0, 1.0, 0.0));
        assert!((distance - 0.2).abs() < 1e-12);
        // Loop order: bottom right->left, left jamb up, head arc left->right
        // over the top, right jamb down (counter-clockwise about the normal).
        let BrepCurve::Line { start, end } = &profile[0] else {
            panic!("expected the bottom line");
        };
        assert_point(*start, (0.7, -0.1, 0.1));
        assert_point(*end, (0.3, -0.1, 0.1));
        let BrepCurve::Line { start, end } = &profile[1] else {
            panic!("expected the left jamb");
        };
        assert_point(*start, (0.3, -0.1, 0.1));
        assert_point(*end, (0.3, -0.1, 0.25));
        let BrepCurve::Arc {
            center,
            normal,
            u_dir,
            radius,
            start,
            end,
        } = &profile[2]
        else {
            panic!("expected the exact semicircular head arc");
        };
        assert_point(*center, (0.5, -0.1, 0.25));
        assert_point(*normal, (0.0, 1.0, 0.0));
        assert_point(*u_dir, (1.0, 0.0, 0.0));
        assert!((radius - 0.2).abs() < 1e-12);
        assert_point(*start, (0.3, -0.1, 0.25));
        assert_point(*end, (0.7, -0.1, 0.25));
        let BrepCurve::Line { start, end } = &profile[3] else {
            panic!("expected the right jamb");
        };
        assert_point(*start, (0.7, -0.1, 0.25));
        assert_point(*end, (0.7, -0.1, 0.1));
        assert_eq!(calls[1], CutCall::Subtract);
    }
    let points = polyline_points(&app, marker);
    assert_eq!(
        points.len(),
        19,
        "bottom-left, bottom-right, jamb + 16 arc steps"
    );
    assert_point(points[0], (0.3, -0.05, 0.1));
    assert_point(points[1], (0.7, -0.05, 0.1));
    assert_point(points[2], (0.7, -0.05, 0.25));
    assert_point(points[10], (0.5, -0.05, 0.45)); // the crown
    assert_point(points[18], (0.3, -0.05, 0.25)); // left springline
    for point in &points {
        assert!((point.y + 0.05).abs() < 1e-9);
        assert!(point.x >= 0.3 - 1e-9 && point.x <= 0.7 + 1e-9, "{point:?}");
        assert!(point.z >= 0.1 - 1e-9 && point.z <= 0.45 + 1e-9, "{point:?}");
    }
    assert_undo_redo(&mut app, &mut session, marker, &original);
}

include!("bim_r10_opening_profile_refuses.rs");
