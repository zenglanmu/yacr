//! Round-11 BIM: `OPENINGPROFILESLAB <FLOOR|ROOF> <x> <y> <width> <depth>
//! <CIRCLE|ELLIPSE>` cuts a non-rectangular opening into the selected
//! floor/roof slab.
//!
//! The fixture host is a direct `3 x 2 x 0.2` slab box (`z -0.2..0`) with
//! stored BIM psets (`Dimensions.Thickness = 0.2`, `Area = 6.0`, `Level`).
//! The fake modeler records the `ExtrudeProfile` cutter and the `Subtract`
//! boolean, answering the extrusion with the prism its profile describes and
//! the subtract with the unit box, so the host geometry replacement is
//! observable. The tests pin the command layer (validation, exact circle /
//! 64-segment ellipse cutter, vertical extrusion through the full thickness,
//! top-face marker, BIM psets, one transaction/undo step, restore on undo,
//! replay on redo) independently of the exact kernel.
//!
//! `CIRCLE` cutters are exact (one `BrepCurve::Circle` curve) and report
//! `approximate=false`; the `ELLIPSE` cutter is the documented 64-segment
//! polygon approximation and reports `approximate=true`. Every refusal happens
//! before the kernel runs: zero revision, zero entity row, zero undo entry and
//! zero modeler call.

#![allow(unused_imports, unused_macros)]
use super::solids::unit_box;
use super::*;

use crate::app_arch::{real_property, text_property};
use crate::command_payload::OpeningProfileSlabInput;
use crate::tests::inquiry::app_from_builder;
use cad_db::{
    BimElement, BimPropertySet, BimSource, DbEntity, DbObject, DrawingDatabaseBuilder, Layer,
};
use cad_domain::{
    Body3d, BodyDisplay, BodyExact, BodyKind, BrepCurve, BrepData, BrepShell, CadError,
    Completeness, InstancePath, Mesh, Precision, Registration, SubElementId,
};
use cad_kernel_adapter::{
    brep_bounds, BooleanOp, ModelerCapabilities, ModelerPrimitives, SolidModeler, SolidOperation,
    SolidOutcome, SolidProduct, SolidRequest, SolidResult,
};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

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

fn profile_slab_input(
    host_kind: &str,
    x: f64,
    y: f64,
    width: f64,
    depth: f64,
    shape: &str,
) -> CommandPayload {
    CommandPayload::Architecture(ArchCommand::OpeningProfileSlab(OpeningProfileSlabInput {
        host_kind: host_kind.to_string(),
        x,
        y,
        width,
        depth,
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

fn assert_bounds(actual: (Point3, Point3), expected: ((f64, f64, f64), (f64, f64, f64))) {
    assert_point(actual.0, expected.0);
    assert_point(actual.1, expected.1);
}

// ---------------------------------------------------------------- fixtures ---

fn box_brep(x0: f64, y0: f64, z0: f64, x1: f64, y1: f64, z1: f64) -> BrepData {
    let corners = [
        p(x0, y0, z0),
        p(x1, y0, z0),
        p(x1, y1, z0),
        p(x0, y1, z0),
        p(x0, y0, z1),
        p(x1, y0, z1),
        p(x1, y1, z1),
        p(x0, y1, z1),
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
            super::solids::plane_face(id as u32, &points)
        })
        .collect();
    BrepData {
        shells: vec![BrepShell { id: 0, faces }],
        placement: None,
        tolerance: None,
        kernel_record: None,
    }
}

/// The fixture slab's original exact body: `[0,3] x [0,2] x [-0.2,0]`,
/// distinct from the unit box the fake modeler answers the subtract with.
fn original_slab_brep() -> BrepData {
    box_brep(0.0, 0.0, -0.2, 3.0, 2.0, 0.0)
}

fn slab_body(brep: BrepData) -> SemanticGeometry {
    let body = Body3d {
        kind: BodyKind::Solid,
        exact: BodyExact::Exact(Box::new(brep)),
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

/// A floor/roof slab element with stored `Dimensions.Thickness`/`Area`, an
/// identity and a `Level` pset to copy.
fn slab_element_with(category: &str, name: &str, thickness: f64, area: Option<f64>) -> BimElement {
    let mut dimensions = vec![real_property("Thickness", thickness)];
    if let Some(area) = area {
        dimensions.push(real_property("Area", area));
        dimensions.push(real_property("Volume", area * thickness));
    }
    BimElement {
        category: Some(category.into()),
        name: Some(name.into()),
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
                properties: dimensions,
            },
            BimPropertySet {
                name: "Identity Data".into(),
                properties: vec![
                    text_property("Category", category),
                    text_property("Name", name),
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

fn slab_element(category: &str, name: &str) -> BimElement {
    slab_element_with(category, name, 0.2, Some(6.0))
}

// ---------------------------------------------------------------- modeler ---

#[derive(Debug, Clone)]
enum SlabCall {
    Extrude {
        profile: Vec<BrepCurve>,
        direction: Point3,
        distance: f64,
    },
    Subtract {
        left_bounds: (Point3, Point3),
        right_bounds: (Point3, Point3),
    },
}

/// Answers an extrusion with the axis-aligned prism its profile describes and
/// a subtract with the unit box, recording every request.
struct SlabProfileModeler {
    calls: Arc<Mutex<Vec<SlabCall>>>,
}

fn extruded_bounds(profile: &[BrepCurve], direction: Point3, distance: f64) -> (Point3, Point3) {
    let mut min = p(f64::INFINITY, f64::INFINITY, f64::INFINITY);
    let mut max = p(f64::NEG_INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY);
    {
        let mut grow = |q: Point3| {
            min.x = min.x.min(q.x);
            min.y = min.y.min(q.y);
            min.z = min.z.min(q.z);
            max.x = max.x.max(q.x);
            max.y = max.y.max(q.y);
            max.z = max.z.max(q.z);
        };
        for curve in profile {
            match curve {
                BrepCurve::Line { start, end } => {
                    grow(*start);
                    grow(*end);
                }
                BrepCurve::Circle {
                    center,
                    normal,
                    radius,
                    ..
                } => {
                    assert!(normal.z.abs() > 0.999, "planar circle in XY expected");
                    grow(p(center.x - radius, center.y - radius, center.z));
                    grow(p(center.x + radius, center.y + radius, center.z));
                }
                other => panic!("unexpected profile curve {other:?}"),
            }
        }
    }
    let delta = p(
        direction.x * distance,
        direction.y * distance,
        direction.z * distance,
    );
    let lo = p(
        min.x.min(min.x + delta.x),
        min.y.min(min.y + delta.y),
        min.z.min(min.z + delta.z),
    );
    let hi = p(
        max.x.max(max.x + delta.x),
        max.y.max(max.y + delta.y),
        max.z.max(max.z + delta.z),
    );
    (lo, hi)
}

impl SolidModeler for SlabProfileModeler {
    fn registration(&self) -> Registration {
        Registration {
            type_key: "test.slab-profile-opening".into(),
            version: 1,
            priority: 1,
            entity_types: vec!["3DSOLID".into()],
            capabilities: vec!["extrude.profile".into(), "booleans".into()],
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
        match &request.operation {
            SolidOperation::ExtrudeProfile {
                profile,
                direction,
                distance,
            } => {
                self.calls.lock().unwrap().push(SlabCall::Extrude {
                    profile: (*profile).to_vec(),
                    direction: *direction,
                    distance: *distance,
                });
                let (lo, hi) = extruded_bounds(*profile, *direction, *distance);
                Ok(SolidResult {
                    stamp: request.stamp.clone(),
                    outcome: SolidOutcome::Success(SolidProduct::Body {
                        brep: box_brep(lo.x, lo.y, lo.z, hi.x, hi.y, hi.z),
                        diagnostics: Vec::new(),
                    }),
                })
            }
            SolidOperation::Boolean { op, left, right } => {
                assert!(
                    matches!(op, BooleanOp::Subtract),
                    "slab profile openings only ask for Subtract"
                );
                let left_bounds = brep_bounds(left).expect("left bounds");
                let right_bounds = brep_bounds(right).expect("right bounds");
                self.calls.lock().unwrap().push(SlabCall::Subtract {
                    left_bounds,
                    right_bounds,
                });
                Ok(SolidResult {
                    stamp: request.stamp.clone(),
                    outcome: SolidOutcome::Success(SolidProduct::Body {
                        brep: unit_box(),
                        diagnostics: Vec::new(),
                    }),
                })
            }
            other => panic!("unexpected operation {other:?}"),
        }
    }
}

fn app_with_slab(
    _category: &str,
    element: Option<BimElement>,
) -> (Application, SessionState, Arc<Mutex<Vec<SlabCall>>>) {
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
                id: ObjectId(20),
                type_key: "AcDb3dSolid".into(),
                revision: Revision(0),
                source_handle: None,
            },
            id: EntityId(20),
            layer: LayerId(0),
            space: SpaceId::Model,
            geometry: slab_body(original_slab_brep()),
            draw_order: 0,
        })
        .unwrap();
    if let Some(element) = element {
        builder.set_entity_bim(EntityId(20), element).unwrap();
    }
    let (mut app, session, _) = app_from_builder(builder);
    let calls = Arc::new(Mutex::new(Vec::new()));
    app.set_solid_modeler(Some(Arc::new(SlabProfileModeler {
        calls: calls.clone(),
    })));
    (app, session, calls)
}

fn app_with_floor() -> (Application, SessionState, Arc<Mutex<Vec<SlabCall>>>) {
    app_with_slab("floor", Some(slab_element("floor", "Floor 1")))
}

fn app_with_roof() -> (Application, SessionState, Arc<Mutex<Vec<SlabCall>>>) {
    app_with_slab("roof", Some(slab_element("roof", "Roof 1")))
}

fn slab_brep(app: &Application) -> BrepData {
    let slab = drawing(app).entity(EntityId(20)).expect("slab row");
    match &slab.geometry {
        SemanticGeometry::Body3d(body) => body.exact_brep().cloned().expect("exact slab brep"),
        other => panic!("expected a slab body, got {other:?}"),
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
    slab_kind: &'static str,
    shape: &'static str,
    host_name: &'static str,
    center_x: f64,
    center_y: f64,
    width: f64,
    depth: f64,
    volume: f64,
    approximate: bool,
    marker_segments: usize,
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
        "the cut slab + the boundary marker"
    );
    assert_eq!(outcome.objects[0], ObjectId(20));
    assert!(outcome.changes.is_some(), "the change set is reported");
    let marker = EntityId(outcome.objects[1].0);

    // The host slab body was replaced by the subtract answer and differs from
    // the fixture's original body.
    let slab_after = slab_brep(app);
    assert_ne!(
        slab_after, expect.original_brep,
        "the host slab geometry changed"
    );
    assert_eq!(
        slab_after,
        unit_box(),
        "the modeler's subtract answer became the slab body"
    );

    // The boundary marker is a closed horizontal polyline on the host's
    // layer/space.
    let entity = db.entity(marker).expect("marker row");
    assert_eq!(entity.object.type_key, "AcDbPolyline");
    assert_eq!(entity.layer, LayerId(0));
    assert_eq!(entity.space, SpaceId::Model);
    assert_eq!(entity.draw_order, 1);
    assert_eq!(
        polyline_points(app, marker).len(),
        expect.marker_segments,
        "boundary marker segment count"
    );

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
        element.pset_text("Identity Data", "SlabKind"),
        Some(expect.slab_kind)
    );
    assert_eq!(
        element.pset_text("Identity Data", "HostEntityId"),
        Some("20")
    );
    assert_eq!(
        element.pset_text("Identity Data", "HostName"),
        Some(expect.host_name)
    );
    for set in ["Dimensions", "Opening Data"] {
        assert_eq!(
            element.pset_real(set, "Width"),
            Some(expect.width),
            "{set} width"
        );
        assert_eq!(
            element.pset_real(set, "Depth"),
            Some(expect.depth),
            "{set} depth"
        );
        assert_eq!(
            element.pset_text(set, "Shape"),
            Some(expect.shape),
            "{set} shape"
        );
        assert_eq!(
            element.pset_text(set, "SlabKind"),
            Some(expect.slab_kind),
            "{set} slab kind"
        );
    }
    assert_eq!(
        element.pset_real("Opening Data", "CenterX"),
        Some(expect.center_x)
    );
    assert_eq!(
        element.pset_real("Opening Data", "CenterY"),
        Some(expect.center_y)
    );
    assert_eq!(element.pset_text("Opening Data", "HostId"), Some("20"));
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

    // The applied diagnostic names the opening, slab kind, shape, centre,
    // dimensions, host and approximation flag.
    let diagnostic = outcome
        .diagnostics
        .iter()
        .find(|diagnostic| diagnostic.code == "openingslabprofile.applied")
        .expect("openingslabprofile.applied diagnostic");
    assert_eq!(diagnostic.object, Some(ObjectId(marker.0)));
    let message = &diagnostic.message;
    for needle in [
        "Opening 1".to_string(),
        format!("slab={}", expect.slab_kind),
        format!("shape={}", expect.shape),
        format!("center_x={}", expect.center_x),
        format!("center_y={}", expect.center_y),
        format!("width={}", expect.width),
        format!("depth={}", expect.depth),
        "host=20".to_string(),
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
        slab_brep(app),
        *original,
        "undo restores the slab's original exact geometry"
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
    assert_eq!(slab_brep(app), unit_box(), "redo re-applies the cut");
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
    calls: &Arc<Mutex<Vec<SlabCall>>>,
    payload: CommandPayload,
    code: &str,
) -> String {
    let before_revision = drawing(app).revision();
    let before_entities = drawing(app).entity_count();
    let error =
        execute(app, session, CommandId::OpeningProfileSlab, payload).expect_err("must refuse");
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

fn expect_selected_refusal(
    app: &mut Application,
    session: &mut SessionState,
    calls: &Arc<Mutex<Vec<SlabCall>>>,
    selection: SelectionSet,
    payload: CommandPayload,
    code: &str,
) -> String {
    session.selection = selection;
    expect_refusal(app, session, calls, payload, code)
}

// ------------------------------------------------------------------ shapes ---

#[test]
fn openingslabprofile_cuts_a_floor_circle_with_an_exact_cylinder_cutter() {
    let (mut app, mut session, calls) = app_with_floor();
    session.selection = SelectionSet::from_refs([ref_of(20)]);
    let original = slab_brep(&app);
    let before = drawing(&app).revision();
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::OpeningProfileSlab,
        profile_slab_input("floor", 1.5, 1.0, 0.6, 0.6, "CiRcLe"),
    )
    .expect("OPENINGPROFILESLAB FLOOR CIRCLE (mixed case tokens)");
    let marker = assert_applied(
        &app,
        &outcome,
        Expect {
            slab_kind: "floor",
            shape: "CIRCLE",
            host_name: "Floor 1",
            center_x: 1.5,
            center_y: 1.0,
            width: 0.6,
            depth: 0.6,
            volume: std::f64::consts::PI * 0.3 * 0.3 * 0.2,
            approximate: false,
            marker_segments: 32,
            before_revision: before,
            original_brep: original.clone(),
        },
    );
    {
        let calls = calls.lock().unwrap();
        assert_eq!(calls.len(), 2, "one cutter extrusion + one subtract");
        let SlabCall::Extrude {
            profile,
            direction,
            distance,
        } = &calls[0]
        else {
            panic!("the first call must be the cutter extrusion");
        };
        assert_eq!(*profile.len(), 1, "one exact full-circle profile curve");
        assert_point(*direction, (0.0, 0.0, 1.0));
        assert!((distance - 0.3).abs() < 1e-12, "thickness 0.2 + 2 margins");
        let [BrepCurve::Circle {
            center,
            normal,
            u_dir,
            radius,
        }] = profile.as_slice()
        else {
            panic!("the circle cutter is exactly one Circle curve: {profile:?}");
        };
        // The cutter plane is 0.05 below the slab bottom z = -0.2.
        assert_point(*center, (1.5, 1.0, -0.25));
        assert_point(*normal, (0.0, 0.0, 1.0));
        assert_point(*u_dir, (1.0, 0.0, 0.0));
        assert!((radius - 0.3).abs() < 1e-12);

        let SlabCall::Subtract {
            left_bounds,
            right_bounds,
        } = &calls[1]
        else {
            panic!("the second call must be the subtract");
        };
        assert_bounds(*left_bounds, ((0.0, 0.0, -0.2), (3.0, 2.0, 0.0)));
        assert_bounds(*right_bounds, ((1.2, 0.7, -0.25), (1.8, 1.3, 0.05)));
    }
    let points = polyline_points(&app, marker);
    assert_eq!(points.len(), 32, "a 32-segment closed circular outline");
    for point in &points {
        assert!((point.z - 0.0).abs() < 1e-9, "marker on the top face z=0");
        let radius = ((point.x - 1.5).powi(2) + (point.y - 1.0).powi(2)).sqrt();
        assert!((radius - 0.3).abs() < 1e-9, "{point:?}");
    }
    let min_x = points.iter().map(|q| q.x).fold(f64::INFINITY, f64::min);
    let max_x = points.iter().map(|q| q.x).fold(f64::NEG_INFINITY, f64::max);
    let min_y = points.iter().map(|q| q.y).fold(f64::INFINITY, f64::min);
    let max_y = points.iter().map(|q| q.y).fold(f64::NEG_INFINITY, f64::max);
    assert!(
        (min_x - 1.2).abs() < 1e-9 && (max_x - 1.8).abs() < 1e-9,
        "{min_x}..{max_x}"
    );
    assert!(
        (min_y - 0.7).abs() < 1e-9 && (max_y - 1.3).abs() < 1e-9,
        "{min_y}..{max_y}"
    );

    assert_undo_redo(&mut app, &mut session, marker, &original);
}

#[test]
fn openingslabprofile_cuts_a_roof_ellipse_with_the_documented_64_segment_polygon() {
    let (mut app, mut session, calls) = app_with_roof();
    session.selection = SelectionSet::from_refs([ref_of(20)]);
    let original = slab_brep(&app);
    let before = drawing(&app).revision();
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::OpeningProfileSlab,
        profile_slab_input("Roof", 1.5, 1.0, 1.0, 0.6, "eLLiPsE"),
    )
    .expect("OPENINGPROFILESLAB ROOF ELLIPSE (mixed case tokens)");
    // The disclosed 64-segment polygon approximation of the ellipse with
    // semi-axes 0.5 and 0.3.
    let polygon_area = 0.5 * 64.0 * 0.5 * 0.3 * (std::f64::consts::TAU / 64.0).sin();
    let marker = assert_applied(
        &app,
        &outcome,
        Expect {
            slab_kind: "roof",
            shape: "ELLIPSE",
            host_name: "Roof 1",
            center_x: 1.5,
            center_y: 1.0,
            width: 1.0,
            depth: 0.6,
            volume: polygon_area * 0.2,
            approximate: true,
            marker_segments: 64,
            before_revision: before,
            original_brep: original.clone(),
        },
    );
    {
        let calls = calls.lock().unwrap();
        assert_eq!(calls.len(), 2);
        let SlabCall::Extrude {
            profile,
            direction,
            distance,
        } = &calls[0]
        else {
            panic!("the first call must be the cutter extrusion");
        };
        assert_eq!(profile.len(), 64, "the bounded 64-segment ellipse polygon");
        assert_point(*direction, (0.0, 0.0, 1.0));
        assert!((distance - 0.3).abs() < 1e-12);
        assert!(
            profile
                .iter()
                .all(|curve| matches!(curve, BrepCurve::Line { .. })),
            "the approximate cutter is a closed line polygon"
        );
        // Vertices lie on the ellipse ((x-1.5)/0.5)^2 + ((y-1.0)/0.3)^2 = 1,
        // on the plane 0.05 below the slab bottom, and the loop closes.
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
                assert!((point.z + 0.25).abs() < 1e-9, "{point:?}");
                let unit = ((point.x - 1.5) / 0.5).powi(2) + ((point.y - 1.0) / 0.3).powi(2);
                assert!((unit - 1.0).abs() < 1e-9, "{point:?}");
            }
        }
        let SlabCall::Subtract {
            left_bounds,
            right_bounds,
        } = &calls[1]
        else {
            panic!("the second call must be the subtract");
        };
        assert_bounds(*left_bounds, ((0.0, 0.0, -0.2), (3.0, 2.0, 0.0)));
        assert_bounds(*right_bounds, ((1.0, 0.7, -0.25), (2.0, 1.3, 0.05)));
    }
    let points = polyline_points(&app, marker);
    assert_eq!(points.len(), 64, "a 64-segment closed elliptical outline");
    for point in &points {
        assert!((point.z - 0.0).abs() < 1e-9, "marker on the top face z=0");
        let unit = ((point.x - 1.5) / 0.5).powi(2) + ((point.y - 1.0) / 0.3).powi(2);
        assert!((unit - 1.0).abs() < 1e-9, "{point:?}");
    }
    let min_x = points.iter().map(|q| q.x).fold(f64::INFINITY, f64::min);
    let max_x = points.iter().map(|q| q.x).fold(f64::NEG_INFINITY, f64::max);
    let min_y = points.iter().map(|q| q.y).fold(f64::INFINITY, f64::min);
    let max_y = points.iter().map(|q| q.y).fold(f64::NEG_INFINITY, f64::max);
    assert!(
        (min_x - 1.0).abs() < 1e-9 && (max_x - 2.0).abs() < 1e-9,
        "{min_x}..{max_x}"
    );
    assert!(
        (min_y - 0.7).abs() < 1e-9 && (max_y - 1.3).abs() < 1e-9,
        "{min_y}..{max_y}"
    );

    assert_undo_redo(&mut app, &mut session, marker, &original);
}

include!("bim_r11_opening_profile_slab/refusals.rs");
