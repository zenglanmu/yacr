#![allow(unused_imports, unused_macros)]
use super::*;

/// Points that pin one boundary curve's parameter extent on a surface of
/// revolution: its ends, plus the arc's own bulge (a chord would cut it).
pub(crate) fn samples(curve: &BrepCurve) -> Vec<Point3> {
    match curve {
        BrepCurve::Line { start, end } => vec![*start, *end],
        BrepCurve::Circle { .. } => Vec::new(),
        BrepCurve::Arc {
            center,
            normal,
            u_dir,
            radius,
            start,
            end,
        } => {
            let normal = normalize(*normal);
            let x = normalize(*u_dir);
            let y = cross(normal, x);
            if !is_axis(normal) || !is_axis(x) {
                return vec![*start, *end];
            }
            let angle = |p: Point3| {
                let d = sub(p, *center);
                dot(d, y).atan2(dot(d, x))
            };
            let a0 = angle(*start);
            let sweep = {
                let delta = angle(*end) - a0;
                if delta > 0.0 {
                    delta
                } else {
                    delta + std::f64::consts::TAU
                }
            };
            let mut out = Vec::with_capacity(9);
            for step in 0..=8 {
                let t = a0 + sweep * f64::from(step) / 8.0;
                out.push(add(
                    *center,
                    add(mul(x, radius * t.cos()), mul(y, radius * t.sin())),
                ));
            }
            out
        }
        BrepCurve::Unsupported { .. } => Vec::new(),
    }
}
/// The exact NURBS form of `label` over `box` (in the label's parameters) and the
/// box in the form's parameters.
///
/// `solidcore`'s `eval::form` is the authority here: it lays the form on the
/// surface's own quarter grid, so a circle edge written by
/// [`circle_form`](super::super::arc::circle_form) shares this parameterisation and the
/// pcurves are exact by construction. `None` (an empty or over-long angle range,
/// a non-ring torus) is a named refusal, never a fallback.
pub(crate) fn form_of(
    face: &BrepFace,
    label: &Surface,
    box_: [[f64; 2]; 2],
) -> Result<(Surface, [[f64; 2]; 2]), LiftRefusal> {
    let (su, sv) = parameter_scale(face, label)?;
    let kernel = solidcore_convert::surface(label).map_err(|error| {
        LiftRefusal::unsupported(format!(
            "face {} has a surface the record conversion refuses: {error}",
            face.id
        ))
    })?;
    let (form, domain) = solidcore::eval::form::surface(&kernel, box_).ok_or_else(|| {
        LiftRefusal::unsupported(format!(
            "face {} cannot be written as an exact NURBS form over {box_:?} (an empty or \
             over-long parameter range, or a surface `eval::form` does not carry)",
            face.id
        ))
    })?;
    let form = solidcore_convert::record_surface(form).map_err(|error| {
        LiftRefusal::unsupported(format!(
            "face {}'s NURBS form cannot be written as a record surface: {error}",
            face.id
        ))
    })?;
    Ok((
        rescaled(face, form, su, sv)?,
        [
            [domain[0][0] * su, domain[0][1] * su],
            [domain[1][0] * sv, domain[1][1] * sv],
        ],
    ))
}
/// How much `eval::form`'s parameter is scaled per direction: `π/2` (one quarter
/// turn in radians) for each direction that is an **angle**, `1` for a length.
///
/// # What the scale buys — and what it does not
///
/// `eval::form` lays its arcs on the surface's quarter grid: one unit per quarter
/// turn, its parameter `q + quarter_u(ψ)` (see `solidcore::eval::form::param`).
/// That map is **not** the angle — inside a quarter, parameter `0.25` is
/// `0.357…` rad, not `0.393…` rad — and scaling its knots does not make it the
/// angle either; the interior stays the conic's parameter.
///
/// What the scale does buy is **units**: after it, one turn is `2π`, a quarter
/// turn is `π/2`, and the box ends are real quarter-turn angles. That is the unit
/// the rest of the seam uses — `solidcore`'s analytic `Domain::period` for these
/// surfaces is `2π`, and a seam use sits exactly one period from its twin — so the
/// box, the period and the seam jump agree, and a boundary at a quarter line lands
/// on a knot. (Measured without it: a cylinder's seam pcurve came out at `u = 2π`
/// while its rims were at `u = 4`, and a sphere's meridian started 0.65 mm off its
/// edge.)
///
/// Exactness of every pcurve emitted here rests on something else: each one is
/// constant-`u` or constant-`v`, or a **boundary circle relabelled onto the face's
/// own frame** (`curved::align_curved_frames`), which is what makes the kernel's
/// closed forms (`u0 + t` with `u0 = 0`) agree with this parameter term by term.
/// The form parameter is **not** the label's angle; nothing may treat it as one.
pub(crate) fn parameter_scale(face: &BrepFace, label: &Surface) -> Result<(f64, f64), LiftRefusal> {
    const QUARTER: f64 = std::f64::consts::FRAC_PI_2;
    Ok(match label {
        Surface::Cylinder { .. } => (QUARTER, 1.0),
        Surface::Cone { .. } => (QUARTER, 1.0),
        Surface::Sphere { .. } => (QUARTER, QUARTER),
        Surface::Torus { .. } => (QUARTER, QUARTER),
        _ => {
            return Err(LiftRefusal::unsupported(format!(
                "face {} carries a form on a label this build has no angle/length \
                 parameterisation for: {:?}",
                face.id, label
            )))
        }
    })
}
/// A record surface with its knot vectors (and the form's domain) multiplied by
/// `(su, sv)`.
///
/// Only a NURBS can be rescaled; anything else would pair an unscaled form with a
/// scaled domain, so it is a named refusal instead.
pub(crate) fn rescaled(
    face: &BrepFace,
    surface: Surface,
    su: f64,
    sv: f64,
) -> Result<Surface, LiftRefusal> {
    let scale = |knots: &mut Vec<f64>, factor: f64| {
        if factor != 1.0 {
            for knot in knots.iter_mut() {
                *knot *= factor;
            }
        }
    };
    Ok(match surface {
        Surface::Spline {
            mut u_knots,
            mut v_knots,
            points,
        } => {
            scale(&mut u_knots, su);
            scale(&mut v_knots, sv);
            Surface::Spline {
                u_knots,
                v_knots,
                points,
            }
        }
        Surface::RationalSpline {
            mut u_knots,
            mut v_knots,
            homogeneous,
        } => {
            scale(&mut u_knots, su);
            scale(&mut v_knots, sv);
            Surface::RationalSpline {
                u_knots,
                v_knots,
                homogeneous,
            }
        }
        other => {
            return Err(LiftRefusal::unsupported(format!(
                "face {}'s form is not a NURBS surface, so its parameters cannot be \
                 rescaled: {other:?}",
                face.id
            )))
        }
    })
}
/// A circle's or arc's exact NURBS form (a record `Curve`) over the angular span
/// `[t0, t1]`, with its interval **in the form's parameters**.
///
/// The record treats `Curve::Circle` as a label and keeps the geometry in the
/// edge's `nurbs`, so an arc is "circle label + form + interval + two vertices".
/// The form is `solidcore`'s own (the same quarter-grid parameterisation
/// [`form_of`] uses for the face it bounds), which is what makes the use's
/// pcurve exact instead of fitted.
pub(crate) fn circle_form(
    face: u32,
    center: Point3,
    normal: Point3,
    u_dir: Point3,
    radius: f64,
    span: [f64; 2],
) -> Result<(Curve, [f64; 2]), LiftRefusal> {
    let normal = normalize(normal);
    let x = normalize(sub(u_dir, mul(normal, dot(u_dir, normal))));
    if !is_axis(normal) || !is_axis(x) {
        return Err(LiftRefusal::placement(format!(
            "face {face} has a circular boundary with a degenerate frame"
        )));
    }
    let y = normalize(cross(normal, x));
    if !is_axis(y) || !radius.is_finite() || radius <= 0.0 {
        return Err(LiftRefusal::unsupported(format!(
            "face {face} has a circular boundary with radius {radius}; it must be finite and \
             positive"
        )));
    }
    let label = solidcore::eval::Curve::Circle {
        frame: solidcore::eval::Frame {
            origin: record_point(center),
            x_axis: record_point(x),
            y_axis: record_point(y),
        },
        radius,
    };
    circular_form(face, &label, span)
}
/// The exact record form (and its interval) of a circular boundary described by
/// the kernel's own `eval::Curve`, over an angular span in radians.
///
/// One quarter turn becomes `π/2`, so one turn is `2π` — the unit the face's box
/// and the analytic period use (see `parameter_scale`). The interior parameter
/// stays the conic's; the pcurve is exact because the label shares this grid
/// **and** the face's frame (see `curved::align_curved_frames`).
pub(crate) fn circular_form(
    face: u32,
    label: &solidcore::eval::Curve,
    span: [f64; 2],
) -> Result<(Curve, [f64; 2]), LiftRefusal> {
    let (form, interval) = solidcore::eval::form::curve(label, span).ok_or_else(|| {
        LiftRefusal::unsupported(format!(
            "face {face} has a circular boundary over {span:?} that has no exact NURBS form \
             (a non-positive span or more than one turn)"
        ))
    })?;
    let form = solidcore_convert::record_curve(form).map_err(|error| {
        LiftRefusal::unsupported(format!(
            "face {face}'s circular boundary form cannot be written as a record curve: {error}"
        ))
    })?;
    let Curve::RationalSpline { knots, homogeneous } = form else {
        // `eval::form::curve` builds a rational form for a circle or an arc; a
        // plain `Spline` cannot carry the conic, so writing one would be a
        // different curve.
        return Err(LiftRefusal::unsupported(format!(
            "face {face} has a circular boundary whose exact form is not a rational spline"
        )));
    };
    const QUARTER: f64 = std::f64::consts::FRAC_PI_2;
    let span_in_form = [interval[0] * QUARTER, interval[1] * QUARTER];
    let knots = knots.into_iter().map(|k| k * QUARTER).collect::<Vec<f64>>();
    // The record requires a use's pcurve to span exactly the edge's `interval`, and
    // `arc_pcurve` gets it by projecting the edge's form. So the form's own knot
    // span must **be** the trim. On the shared quarter grid that holds only when
    // both ends of the arc are on the grid (a whole turn always is). Off the grid
    // the form is still exact, but it would cover part of a quarter the edge does
    // not, so it is rebuilt on the arc's **own** ends below (exact on a plane,
    // where the pcurve is the affine image; a curved face then has no exact pcurve
    // and says so).
    let (first, last) = match (knots.first(), knots.last()) {
        (Some(first), Some(last)) => (*first, *last),
        _ => {
            return Err(LiftRefusal::unsupported(format!(
                "face {face} has a circular boundary whose form has no knot span"
            )))
        }
    };
    let slack = 1e-9 * (1.0 + first.abs().max(last.abs()));
    if (span_in_form[0] - first).abs() <= slack && (span_in_form[1] - last).abs() <= slack {
        return Ok((Curve::RationalSpline { knots, homogeneous }, span_in_form));
    }
    let (center, x, y, radius) = conic_frame(face, label)?;
    arc_on_its_own_arcs(face, center, x, y, radius, span)
}
/// A circle label's centre, in-plane axes and radius.
pub(crate) fn conic_frame(
    face: u32,
    label: &solidcore::eval::Curve,
) -> Result<(Point3, Point3, Point3, f64), LiftRefusal> {
    let solidcore::eval::Curve::Circle { frame, radius } = label else {
        return Err(LiftRefusal::unsupported(format!(
            "face {face} has a non-circular boundary where a circle was expected"
        )));
    };
    let center = point(frame.origin);
    let x = normalize(point(frame.x_axis));
    let y = normalize(point(frame.y_axis));
    if !is_axis(x) || !is_axis(y) || !radius.is_finite() || *radius <= 0.0 {
        return Err(LiftRefusal::placement(format!(
            "face {face} has a circular boundary with a degenerate frame"
        )));
    }
    Ok((center, x, y, *radius))
}
/// The exact rational quadratic of an arc **on its own knots**, one clamped
/// segment per quarter turn or less (the form the record's own kernel writes).
///
/// Used when the arc's ends are off the shared grid: its knot span is then the
/// trim itself, which is what a use's pcurve must span. The parameter between two
/// knots is the conic's, not the angle — that is what keeps it exact.
pub(crate) fn arc_on_its_own_arcs(
    face: u32,
    center: Point3,
    x: Point3,
    y: Point3,
    radius: f64,
    [start, end]: [f64; 2],
) -> Result<(Curve, [f64; 2]), LiftRefusal> {
    let sweep = end - start;
    if !sweep.is_finite() || sweep <= 1e-12 || sweep > std::f64::consts::TAU {
        return Err(LiftRefusal::unsupported(format!(
            "face {face} has a circular boundary sweeping {sweep} rad"
        )));
    }
    let at = |angle: f64| {
        add(
            center,
            add(mul(x, radius * angle.cos()), mul(y, radius * angle.sin())),
        )
    };
    let segments = ((sweep / std::f64::consts::FRAC_PI_2).ceil() as usize).max(1);
    let step = sweep / segments as f64;
    let weight = (0.5 * step).cos().max(1e-9);
    let mut knots = vec![start, start, start];
    let mut homogeneous = vec![[at(start).x, at(start).y, at(start).z, 1.0]];
    for index in 0..segments {
        let from = start + step * index as f64;
        let mid = from + 0.5 * step;
        let to = from + step;
        let control = add(
            center,
            add(
                mul(x, radius / weight * mid.cos()),
                mul(y, radius / weight * mid.sin()),
            ),
        );
        homogeneous.push([
            control.x * weight,
            control.y * weight,
            control.z * weight,
            weight,
        ]);
        let p = at(to);
        homogeneous.push([p.x, p.y, p.z, 1.0]);
        let repeats = if index + 1 < segments { 2 } else { 3 };
        for _ in 0..repeats {
            knots.push(to);
        }
    }
    Ok((Curve::RationalSpline { knots, homogeneous }, [start, end]))
}
