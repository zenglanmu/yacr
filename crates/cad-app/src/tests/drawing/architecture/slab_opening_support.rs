//! Fixtures and the recording modeler shared by the slab-opening tests.
//!
//! The modeler answers an extrusion with the axis-aligned prism it describes
//! and records the real `ExtrudeProfile`/`Subtract` requests; the fixtures build
//! FLOOR/ROOF slabs through the command path or a direct box B-rep host.

#![allow(unused_imports, unused_macros)]
use super::*;

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use crate::app_arch::{real_property, text_property};
use cad_db::{BimPropertySet, BimSource, LayerAttributes};
use cad_domain::{
    Body3d, BodyDisplay, BodyExact, BodyKind, BrepCurve, BrepData, BrepFace, BrepLoop, BrepShell,
    BrepSurface, CadError, Completeness, Mesh, Precision, Registration,
};
use cad_kernel_adapter::{
    brep_bounds, BooleanOp, ModelerCapabilities, ModelerPrimitives, SolidModeler, SolidOperation,
    SolidOutcome, SolidProduct, SolidRequest, SolidResult,
};

pub(super) fn refusal_text(error: CadError) -> String {
    match error {
        CadError::InvalidInput(text) | CadError::Unsupported(text) => text,
        other => panic!("expected a named refusal, got {other:?}"),
    }
}

pub(super) fn undo_depth(app: &Application) -> usize {
    app.history
        .get(&DocumentId(1))
        .map(|history| history.undo_depth())
        .unwrap_or(0)
}

pub(super) fn floor_opening_input(cx: f64, cy: f64, width: f64, depth: f64) -> CommandPayload {
    CommandPayload::Architecture(ArchCommand::FloorOpening(SlabOpeningInput {
        center_x: cx,
        center_y: cy,
        width,
        depth,
    }))
}

pub(super) fn roof_opening_input(cx: f64, cy: f64, width: f64, depth: f64) -> CommandPayload {
    CommandPayload::Architecture(ArchCommand::RoofOpening(SlabOpeningInput {
        center_x: cx,
        center_y: cy,
        width,
        depth,
    }))
}

pub(super) fn wall_opening_input(
    offset: f64,
    width: f64,
    height: f64,
    sill: f64,
) -> CommandPayload {
    CommandPayload::Architecture(ArchCommand::Opening(HostedOpeningInput {
        offset,
        width,
        height,
        sill,
    }))
}

pub(super) fn assert_point_near(actual: Point3, expected: (f64, f64, f64)) {
    assert!(
        (actual.x - expected.0).abs() < 1e-9
            && (actual.y - expected.1).abs() < 1e-9
            && (actual.z - expected.2).abs() < 1e-9,
        "{actual:?} vs {expected:?}"
    );
}

pub(super) fn assert_bounds_near(
    actual: (Point3, Point3),
    expected: ((f64, f64, f64), (f64, f64, f64)),
) {
    assert_point_near(actual.0, expected.0);
    assert_point_near(actual.1, expected.1);
}

// ---------------------------------------------------------------- modeler ---

#[derive(Debug, Clone)]
pub(super) enum KernelCall {
    Extrude {
        direction: Point3,
        distance: f64,
        points: Vec<Point3>,
    },
    Subtract {
        left_bounds: (Point3, Point3),
        right_bounds: (Point3, Point3),
    },
}

/// Answers an extrusion with the axis-aligned prism it describes and a
/// subtract with its left operand unchanged, while recording every request.
pub(super) struct SlabOpeningModeler {
    calls: Arc<Mutex<Vec<KernelCall>>>,
}

impl SolidModeler for SlabOpeningModeler {
    fn registration(&self) -> Registration {
        Registration {
            type_key: "test.slab-opening".into(),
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
                let points: Vec<Point3> = profile
                    .iter()
                    .map(|curve| match curve {
                        BrepCurve::Line { start, .. } => *start,
                        other => panic!("expected a straight profile, got {other:?}"),
                    })
                    .collect();
                self.calls.lock().unwrap().push(KernelCall::Extrude {
                    direction: *direction,
                    distance: *distance,
                    points: points.clone(),
                });
                Ok(SolidResult {
                    stamp: request.stamp.clone(),
                    outcome: SolidOutcome::Success(SolidProduct::Body {
                        brep: prism_brep(&points, *direction, *distance),
                        diagnostics: Vec::new(),
                    }),
                })
            }
            SolidOperation::Boolean { op, left, right } => {
                assert!(
                    matches!(op, BooleanOp::Subtract),
                    "slab openings only ask for Subtract"
                );
                let left_bounds = brep_bounds(left).expect("left bounds");
                let right_bounds = brep_bounds(right).expect("right bounds");
                self.calls.lock().unwrap().push(KernelCall::Subtract {
                    left_bounds,
                    right_bounds,
                });
                Ok(SolidResult {
                    stamp: request.stamp.clone(),
                    outcome: SolidOutcome::Success(SolidProduct::Body {
                        brep: (*left).clone(),
                        diagnostics: Vec::new(),
                    }),
                })
            }
            other => panic!("unexpected operation {other:?}"),
        }
    }
}

fn vsub(a: Point3, b: Point3) -> Point3 {
    p(a.x - b.x, a.y - b.y, a.z - b.z)
}

fn vcross(a: Point3, b: Point3) -> Point3 {
    p(
        a.y * b.z - a.z * b.y,
        a.z * b.x - a.x * b.z,
        a.x * b.y - a.y * b.x,
    )
}

fn vunit(v: Point3) -> Point3 {
    let length = (v.x * v.x + v.y * v.y + v.z * v.z).sqrt();
    if length > 1e-12 {
        p(v.x / length, v.y / length, v.z / length)
    } else {
        p(0.0, 0.0, 0.0)
    }
}

fn plane_face(id: u32, cycle: &[Point3]) -> BrepFace {
    let origin = cycle[0];
    let u_dir = cycle
        .iter()
        .map(|corner| vunit(vsub(*corner, origin)))
        .find(|direction| {
            direction.x * direction.x + direction.y * direction.y + direction.z * direction.z > 0.0
        })
        .unwrap_or(p(1.0, 0.0, 0.0));
    let normal = vunit(vcross(vsub(cycle[1], origin), vsub(cycle[2], origin)));
    let edges = (0..cycle.len())
        .map(|i| BrepCurve::Line {
            start: cycle[i],
            end: cycle[(i + 1) % cycle.len()],
        })
        .collect();
    BrepFace {
        id,
        surface: BrepSurface::Plane {
            origin,
            normal,
            u_dir,
        },
        reversed: false,
        loops: vec![BrepLoop { edges }],
        tolerance: None,
        domain: None,
    }
}

/// The axis-aligned prism of a straight profile extruded along `direction` by
/// `distance` (the fixtures only extrude rectangles along ±Z).
fn prism_brep(points: &[Point3], direction: Point3, distance: f64) -> BrepData {
    let first = points.first().expect("profile points");
    let mut min = *first;
    let mut max = *first;
    for point in points {
        min.x = min.x.min(point.x);
        min.y = min.y.min(point.y);
        min.z = min.z.min(point.z);
        max.x = max.x.max(point.x);
        max.y = max.y.max(point.y);
        max.z = max.z.max(point.z);
    }
    let delta = p(
        direction.x * distance,
        direction.y * distance,
        direction.z * distance,
    );
    let (x_lo, x_hi) = (min.x.min(min.x + delta.x), max.x.max(max.x + delta.x));
    let (y_lo, y_hi) = (min.y.min(min.y + delta.y), max.y.max(max.y + delta.y));
    let (z_lo, z_hi) = (min.z.min(min.z + delta.z), max.z.max(max.z + delta.z));
    let corners = [
        p(x_lo, y_lo, z_lo),
        p(x_hi, y_lo, z_lo),
        p(x_hi, y_hi, z_lo),
        p(x_lo, y_hi, z_lo),
        p(x_lo, y_lo, z_hi),
        p(x_hi, y_lo, z_hi),
        p(x_hi, y_hi, z_hi),
        p(x_lo, y_hi, z_hi),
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

fn body_from_brep(brep: BrepData) -> Body3d {
    Body3d {
        kind: BodyKind::Solid,
        exact: BodyExact::Exact(Box::new(brep)),
        display: BodyDisplay {
            mesh: Mesh::default(),
            edges: Vec::new(),
            tolerance: None,
            precision: Precision::Analytic,
            completeness: Completeness::Complete,
        },
    }
}

// --------------------------------------------------------------- fixtures ---

pub(super) fn insert_profile_lines(app: &mut Application) {
    let lines = [
        line(911, p(0.0, 0.0, 0.0), p(3.0, 0.0, 0.0)),
        line(912, p(3.0, 0.0, 0.0), p(3.0, 2.0, 0.0)),
        line(913, p(3.0, 2.0, 0.0), p(0.0, 2.0, 0.0)),
        line(914, p(0.0, 2.0, 0.0), p(0.0, 0.0, 0.0)),
    ];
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

/// Create a LEVEL at z = 0, a 3 x 2 m rectangle profile, and a FLOOR (or ROOF)
/// slab through the recording modeler; returns the slab entity id and level id.
pub(super) fn app_with_created_slab(
    roof: bool,
) -> (
    Application,
    SessionState,
    EntityId,
    String,
    Arc<Mutex<Vec<KernelCall>>>,
) {
    let (mut app, mut session) = app();
    let calls = Arc::new(Mutex::new(Vec::new()));
    app.set_solid_modeler(Some(Arc::new(SlabOpeningModeler {
        calls: calls.clone(),
    })));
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
    insert_profile_lines(&mut app);
    session.selection = SelectionSet::from_refs((0..4u128).map(|index| ref_of(911 + index)));
    let payload = if roof {
        ArchCommand::Roof(SlabInput { thickness: 0.2 })
    } else {
        ArchCommand::Floor(SlabInput { thickness: 0.2 })
    };
    let slab = execute(
        &mut app,
        &mut session,
        if roof {
            CommandId::Roof
        } else {
            CommandId::Floor
        },
        CommandPayload::Architecture(payload),
    )
    .expect("slab");
    let slab_id = EntityId(slab.objects[0].0);
    calls.lock().unwrap().clear();
    (app, session, slab_id, level_key, calls)
}

fn floor_element(area: f64) -> cad_db::BimElement {
    cad_db::BimElement {
        category: Some("floor".into()),
        name: Some("Floor 1".into()),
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
                    real_property("Thickness", 0.2),
                    real_property("Area", area),
                    real_property("Volume", area * 0.2),
                ],
            },
            BimPropertySet {
                name: "Identity Data".into(),
                properties: vec![
                    text_property("Category", "floor"),
                    text_property("Name", "Floor 1"),
                ],
            },
        ],
        evidence: cad_db::BimEvidence::Declared,
    }
}

/// A direct 3 x 2 x 0.2 slab host fixture (z -0.2..0) with a chosen stored
/// `Dimensions.Area`; used for the non-rectangular, locked-layer and numeric
/// refusal contracts without depending on the slab command.
pub(super) fn app_with_box_floor(
    area: f64,
    locked: bool,
) -> (Application, SessionState, Arc<Mutex<Vec<KernelCall>>>) {
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    builder
        .insert_layer(Layer {
            id: LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .unwrap();
    if locked {
        builder
            .set_layer_attributes(
                LayerId(0),
                LayerAttributes {
                    locked: true,
                    ..LayerAttributes::default()
                },
            )
            .unwrap();
    }
    let corners = [
        p(0.0, 0.0, -0.2),
        p(3.0, 0.0, -0.2),
        p(3.0, 2.0, -0.2),
        p(0.0, 2.0, -0.2),
    ];
    let brep = prism_brep(&corners, p(0.0, 0.0, 1.0), 0.2);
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
            geometry: SemanticGeometry::Body3d(Box::new(body_from_brep(brep))),
            draw_order: 0,
        })
        .unwrap();
    builder
        .set_entity_bim(EntityId(20), floor_element(area))
        .unwrap();
    let (mut app, session, _) = app_from_builder(builder);
    let calls = Arc::new(Mutex::new(Vec::new()));
    app.set_solid_modeler(Some(Arc::new(SlabOpeningModeler {
        calls: calls.clone(),
    })));
    (app, session, calls)
}
