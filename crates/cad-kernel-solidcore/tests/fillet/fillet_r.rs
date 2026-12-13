#![allow(unused_imports, unused_macros)]
use super::*;

/// The round radius the test asks for (a tenth of the cube's side).
pub(crate) const R: f64 = 0.1;
/// The cube's side, so `V = SIDE³` and the removed prism is `(1 − π/4)·r²·SIDE`.
pub(crate) const SIDE: f64 = 1.0;
/// The relative accuracy the mass-properties operation is asked for.
pub(crate) const ACCURACY: f64 = 1e-6;
/// The volume of a unit cube with one full-length edge rounded by `radius`.
pub(crate) fn closed_form(radius: f64) -> f64 {
    SIDE * SIDE * SIDE - (1.0 - std::f64::consts::FRAC_PI_4) * radius * radius
}
pub(crate) fn p(x: f64, y: f64, z: f64) -> Point3 {
    Point3 { x, y, z }
}
pub(crate) fn cross(a: Point3, b: Point3) -> Point3 {
    p(
        a.y * b.z - a.z * b.y,
        a.z * b.x - a.x * b.z,
        a.x * b.y - a.y * b.x,
    )
}
pub(crate) fn unit(v: Point3) -> Point3 {
    let length = (v.x * v.x + v.y * v.y + v.z * v.z).sqrt();
    p(v.x / length, v.y / length, v.z / length)
}
pub(crate) fn point_of(values: [f64; 3]) -> Point3 {
    p(values[0], values[1], values[2])
}
/// The record's own name for a surface, for the label census.
pub(crate) fn label(surface: &Surface) -> &'static str {
    match surface {
        Surface::Plane { .. } => "plane",
        Surface::PlaneThrough { .. } => "plane-through",
        Surface::Cylinder { .. } => "cylinder",
        Surface::Cone { .. } => "cone",
        Surface::Sphere { .. } => "sphere",
        Surface::Torus { .. } => "torus",
        Surface::BallPatch { .. } => "ball-patch",
        Surface::Spline { .. } => "spline",
        Surface::RationalSpline { .. } => "rational-spline",
        Surface::PlacedRevolution { .. } => "placed-revolution",
        Surface::Blend { .. } => "blend",
        Surface::Sweep { .. } => "sweep",
    }
}
pub(crate) fn curve_label(curve: &Curve) -> &'static str {
    match curve {
        Curve::Line { .. } => "line",
        Curve::Circle { .. } => "circle",
        Curve::Ellipse { .. } => "ellipse",
        Curve::Polyline { .. } => "polyline",
        Curve::Spline { .. } => "spline",
        Curve::RationalSpline { .. } => "rational-spline",
        Curve::SurfaceIntersection { .. } => "surface-intersection",
    }
}
/// A blended body: the kernel `Body`, its record, and which edge was rounded.
pub(crate) struct Blended {
    pub(crate) body: Body,
    pub(crate) record: Record,
    pub(crate) made: Vec<usize>,
    pub(crate) edge: usize,
}
/// A unit cube, one straight edge rounded by `kind` at `radius`.
///
/// The edge is the first shared `Line` of the box record: the record's canonical
/// order makes that deterministic, and a full-length edge of a 1×1×1 cube is what
/// the closed form above describes.
pub(crate) fn rounded_cube(kind: Blend, radius: f64) -> Blended {
    let seed = match make_box([0.0, 0.0, 0.0], [SIDE, SIDE, SIDE]) {
        Ok(seed) => seed,
        Err(error) => panic!("the pinned kernel refused a unit box: {error:?}"),
    };
    let (record, _order) = match seed.to_record() {
        Ok(record) => record,
        Err(error) => panic!("the unit box has no record: {error:?}"),
    };
    let (body, order) = match Body::from_record(&record, false) {
        Ok(body) => body,
        Err(error) => panic!("the unit box record does not read back: {error:?}"),
    };
    let edge = record
        .edges
        .iter()
        .position(|edge| matches!(edge.curve, Curve::Line { .. }) && edge.uses.len() == 2)
        .expect("a box has shared straight edges");
    let blended = match blend_ordered(
        &body,
        &order,
        kind,
        &[edge],
        &[radius],
        &[],
        Corners::Filled,
        BlendOptions::default(),
    ) {
        Ok(blended) => blended,
        Err(error) => panic!("the pinned kernel refused {kind:?} at {radius}: {error:?}"),
    };
    let (after, _order) = match body.to_record() {
        Ok(record) => record,
        Err(error) => panic!("the blended body has no record: {error:?}"),
    };
    Blended {
        body,
        record: after,
        made: blended.made,
        edge,
    }
}
/// The label census of a record, in face order.
pub(crate) fn census(record: &Record) -> Vec<&'static str> {
    record
        .faces
        .iter()
        .map(|face| label(&face.surface))
        .collect()
}
/// The loop families of one face, in loop order (each use tagged with its curve).
pub(crate) fn loop_families(
    record: &Record,
    face: &solidcore_record::brep::Face,
) -> Vec<Vec<&'static str>> {
    face.loops
        .iter()
        .map(|loop_| match loop_ {
            Loop::Edges { edges } => edges
                .iter()
                .map(|use_| curve_label(&record.edges[use_.edge as usize].curve))
                .collect(),
            Loop::Vertex { .. } => vec!["vertex"],
        })
        .collect()
}
/// A loop's curve kinds as a cycle: the smallest rotation, so the loop's starting
/// use (which this pin moved) does not have to be pinned.
pub(crate) fn canonical_cycle(kinds: &[&'static str]) -> Vec<&'static str> {
    (0..kinds.len())
        .map(|offset| {
            (0..kinds.len())
                .map(|index| kinds[(offset + index) % kinds.len()])
                .collect::<Vec<_>>()
        })
        .min()
        .expect("a loop has at least one use")
}
/// The face's `Face.nurbs` net as a neutral NURBS surface.
pub(crate) fn net(surface: &Surface) -> BrepSurface {
    match surface {
        Surface::Spline {
            u_knots,
            v_knots,
            points,
        } => BrepSurface::Nurbs {
            u_knots: u_knots.clone(),
            v_knots: v_knots.clone(),
            // A `Spline` carries no weights: every one is exactly 1.
            points: points
                .iter()
                .map(|row| row.iter().map(|q| [q[0], q[1], q[2], 1.0]).collect())
                .collect(),
        },
        Surface::RationalSpline {
            u_knots,
            v_knots,
            homogeneous,
        } => BrepSurface::Nurbs {
            u_knots: u_knots.clone(),
            v_knots: v_knots.clone(),
            points: homogeneous.clone(),
        },
        other => panic!("the face's nurbs is not a net but a '{}'", label(other)),
    }
}
/// One record face's neutral surface, **as the reader maps it** (`record::surface`):
/// planes analytic and the round's cylinder label as itself. Any other label is a
/// measurement this file does not expect.
pub(crate) fn reader_surface(face: &solidcore_record::brep::Face) -> BrepSurface {
    match &face.surface {
        Surface::Plane {
            origin,
            u_axis,
            v_axis,
        } => {
            let u = point_of(*u_axis);
            BrepSurface::Plane {
                origin: point_of(*origin),
                normal: unit(cross(u, point_of(*v_axis))),
                u_dir: unit(u),
            }
        }
        // The only non-planar label a one-edge round of a box produces at this
        // pin: the kernel labels the round as the cylinder it is.
        Surface::Cylinder { frame, radius } => BrepSurface::Cylinder {
            origin: point_of(frame.origin),
            axis: unit(cross(
                unit(point_of(frame.x_axis)),
                unit(point_of(frame.y_axis)),
            )),
            ref_dir: unit(point_of(frame.x_axis)),
            radius: *radius,
        },
        other => panic!("an unexpected face label '{}'", label(other)),
    }
}
/// One record use as this crate's neutral curve (the reader's own orientation
/// rule, restated here because `record::curve` is private).
pub(crate) fn neutral_curve(record: &Record, use_: &OrientedEdge) -> BrepCurve {
    let edge = &record.edges[use_.edge as usize];
    let vertex = |index: usize| point_of(record.vertices[edge.vertices[index] as usize].point);
    match &edge.curve {
        Curve::Line { .. } => BrepCurve::Line {
            start: vertex(if use_.forward { 0 } else { 1 }),
            end: vertex(if use_.forward { 1 } else { 0 }),
        },
        Curve::Circle { frame, radius } => {
            let center = point_of(frame.origin);
            let x = unit(point_of(frame.x_axis));
            let normal = cross(x, point_of(frame.y_axis));
            if edge.vertices[0] == edge.vertices[1] {
                BrepCurve::Circle {
                    center,
                    normal: unit(normal),
                    u_dir: x,
                    radius: *radius,
                }
            } else if use_.forward {
                BrepCurve::Arc {
                    center,
                    normal: unit(normal),
                    u_dir: x,
                    radius: *radius,
                    start: vertex(0),
                    end: vertex(1),
                }
            } else {
                BrepCurve::Arc {
                    center,
                    normal: unit(p(-normal.x, -normal.y, -normal.z)),
                    u_dir: x,
                    radius: *radius,
                    start: vertex(1),
                    end: vertex(0),
                }
            }
        }
        other => panic!(
            "an unexpected boundary curve '{}' (the neutral model has no variant for it)",
            curve_label(other)
        ),
    }
}
/// The blend record as a neutral body: the reader's walk (bounded regions → face
/// shells → oriented faces → literal loops) with [`reader_surface`]'s mapping.
pub(crate) fn neutral(record: &Record) -> BrepData {
    let mut faces = Vec::new();
    for region in record.regions.iter().skip(1) {
        for &shell_index in &region.shells {
            let Shell::Faces { faces: uses, .. } = &record.shells[shell_index as usize] else {
                panic!("the blended body is not a face shell");
            };
            for use_ in uses {
                let face = &record.faces[use_.face as usize];
                let loops = face
                    .loops
                    .iter()
                    .map(|loop_| {
                        let Loop::Edges { edges } = loop_ else {
                            panic!("the blended body has a vertex loop");
                        };
                        BrepLoop {
                            edges: edges
                                .iter()
                                .map(|use_| neutral_curve(record, use_))
                                .collect(),
                        }
                    })
                    .collect();
                faces.push(BrepFace {
                    id: use_.face,
                    surface: reader_surface(face),
                    reversed: !use_.forward,
                    loops,
                    // The record's `(u, v)` box, verbatim: the only source of it.
                    domain: Some(face.domain),
                    tolerance: None,
                });
            }
        }
    }
    BrepData {
        shells: vec![BrepShell { id: 0, faces }],
        placement: None,
        tolerance: Some(record.tolerance),
        kernel_record: None,
    }
}
/// The same body with its round face carried as the record's **net** instead of its
/// label: the "map a blend to a NURBS form" hypothesis, kept as a refusal contract.
pub(crate) fn with_round_as_net(record: &Record) -> BrepData {
    let index = record
        .faces
        .iter()
        .position(|face| !matches!(face.surface, Surface::Plane { .. }))
        .expect("the blended body has one non-planar face: the round");
    let source = match record.faces[index].nurbs.as_ref() {
        Some(source) => net(source),
        None => panic!("the round face carries no net"),
    };
    let mut brep = neutral(record);
    // A neutral face's id is its record face index.
    for face in brep.shells.iter_mut().flat_map(|shell| &mut shell.faces) {
        if face.id == index as u32 {
            face.surface = source.clone();
        }
    }
    brep
}
/// Run one operation through the public modeler seam (the only public route to
/// this crate's `lift`/`from_record`).
pub(crate) fn run(operation: SolidOperation<'_>) -> SolidOutcome {
    let modeler = SolidCoreModeler::new();
    let request = SolidRequest {
        stamp: TaskStamp::new(DocumentId(1), 1),
        operation,
    };
    let result = execute_solid(&modeler, &request, &|| false)
        .expect("the request is well formed and nothing is cancelled");
    result.outcome
}
/// The mass properties of `brep`, asserting the seam produced them.
pub(crate) fn volume(brep: &BrepData) -> f64 {
    let outcome = run(SolidOperation::MassProperties { brep, density: 1.0 });
    match &outcome {
        SolidOutcome::Success(product) => match product.mass() {
            Some(mass) => mass.volume,
            None => panic!("mass properties returned no mass: {outcome:?}"),
        },
        other => panic!("mass properties were refused: {other:?}"),
    }
}
/// The stable code and verbatim detail of an `Unsupported` outcome.
pub(crate) fn refusal(outcome: &SolidOutcome) -> (&'static str, &str) {
    match outcome {
        SolidOutcome::Unsupported { reason } => (reason.code, reason.detail.as_str()),
        other => panic!("expected an Unsupported outcome, got {other:?}"),
    }
}
/// Assert a measured volume against the closed form at the requested relative
/// accuracy, naming both numbers when it misses.
pub(crate) fn assert_closed_form(measured: f64, expected: f64, what: &str) {
    let relative = (measured - expected).abs() / expected.abs();
    assert!(
        relative <= ACCURACY,
        "{what}: measured volume {measured:.15} against the closed form {expected:.15} \
         (relative {relative:.3e} > {ACCURACY:.0e}); this is a measurement, not a loose bound"
    );
}
/// Assert a measured volume bit-for-bit at the precision this pin reproduces it
/// (`1e-9` absolute), so a change in the kernel or the seam is not absorbed by the
/// `1e-6` closed-form tolerance above.
pub(crate) fn assert_pinned(measured: f64, pinned: f64, what: &str) {
    assert!(
        (measured - pinned).abs() <= 1e-9,
        "{what}: measured volume {measured:.15} is not the pinned {pinned:.15} (this pin's \
         measurement, not a tolerance)"
    );
}
