#![allow(unused_imports, unused_macros)]
use super::*;

/// A **full** cone (`radius_top = 0`) re-lifts and measures its apex band.
///
/// The reader maps the kernel's full cone as one base circle plus a degenerate
/// apex loop (a `BrepCurve::Unsupported` marker: the whole boundary is one point).
/// The writer turns that back into the generator the record can hold — two uses of
/// one ruling whose far end is the apex — so `MASSPROP` on a user-drawn `CONE`
/// answers with the closed form instead of a curve-family refusal.
#[test]
pub(crate) fn a_full_cone_measures_its_apex_band() {
    use std::f64::consts::PI;
    let modeler = SolidCoreModeler::new();
    let cone = body(execute(
        &modeler,
        SolidOperation::Primitive {
            spec: PrimitiveSpec::Cone {
                origin: p(0.0, 0.0, 0.0),
                radius_bottom: 1.0,
                radius_top: 0.0,
                height: 2.0,
            },
        },
    ));
    let measured = execute(
        &modeler,
        SolidOperation::MassProperties {
            brep: &cone,
            density: 1.0,
        },
    );
    let mass = measured
        .mass()
        .unwrap_or_else(|| panic!("a full cone must lift and measure: {measured:?}"));
    // V = πr²h/3 = 2π/3; A = πr² + πr·slant, slant = √(r² + h²) = √5.
    let volume = 2.0 * PI / 3.0;
    assert!(
        (mass.volume - volume).abs() <= 1e-6 * volume,
        "full-cone volume {} != {volume}",
        mass.volume
    );
    let area = PI * (1.0 + 5.0f64.sqrt());
    assert!(
        (mass.surface_area - area).abs() <= 1e-6 * area,
        "full-cone area {} != {area}",
        mass.surface_area
    );
    // A solid cone's centroid is a quarter of the height above its base (3h/4 from
    // the apex): the base is at z = 0 and the apex at z = 2 here.
    assert!(
        (mass.centroid.z - 0.5).abs() <= 1e-6,
        "centroid {:?}",
        mass.centroid
    );
}
/// A trimmed side face whose boundary is **off** the quarter-turn grid has no
/// exact pcurve this build can write, and says so by name.
///
/// Every exact pcurve on a labelled curved face rests on the boundary sharing the
/// face's quarter grid: a rim circle always does, a generator at a quarter-line
/// angle does, and a generator anywhere else does not (`solidcore`'s closed forms
/// speak in radians there while the face's parameter is the shared grid). Cutting
/// a cylinder with a rotated box puts the arcs and generators off that grid, so
/// the lift refuses with `solid.pcurve_not_exact` rather than fitting a trim.
#[test]
pub(crate) fn a_trimmed_face_cut_off_the_quarter_grid_is_refused_by_name() {
    let modeler = SolidCoreModeler::new();
    let cylinder = body(execute(
        &modeler,
        SolidOperation::Primitive {
            spec: PrimitiveSpec::Cylinder {
                origin: p(0.0, 0.0, 0.0),
                radius: 1.0,
                height: 2.0,
            },
        },
    ));
    let cutter = body(execute(
        &modeler,
        SolidOperation::Primitive {
            spec: box_spec(p(-2.0, -2.0, -1.0), 4.0, 2.0, 4.0),
        },
    ));
    // 0.3 rad about `z`: a quarter-line cut becomes an off-grid one.
    let (s, c) = 0.3f64.sin_cos();
    let rotated = body(execute(
        &modeler,
        SolidOperation::Transform {
            brep: &cutter,
            transform: &cad_domain::Transform3::from_basis(
                p(c, s, 0.0),
                p(-s, c, 0.0),
                p(0.0, 0.0, 0.0),
            ),
        },
    ));
    let cut = body(execute(
        &modeler,
        SolidOperation::Boolean {
            op: BooleanOp::Subtract,
            left: &cylinder,
            right: &rotated,
        },
    ));
    let measured = execute(
        &modeler,
        SolidOperation::MassProperties {
            brep: &cut,
            density: 1.0,
        },
    );
    assert!(
        measured.mass().is_none(),
        "an off-grid trim must not be measured with a fitted pcurve: {measured:?}"
    );
    let reason = measured
        .unsupported()
        .unwrap_or_else(|| panic!("the lift names the gap: {measured:?}"));
    assert_eq!(reason.code, "solid.pcurve_not_exact");
    assert!(
        reason.detail.contains("exact pcurve") && reason.detail.contains("quarter grid"),
        "the refusal names the exact-pcurve gap and its cause: {reason:?}"
    );
}
