#![allow(unused_imports, unused_macros)]
use super::*;

/// Sutherland–Hodgman clip of a vertex polygon against a **convex**
/// counter-clockwise window.
///
/// New vertices are interpolated along the crossed edge but not snapped onto the
/// clip line: a general edge has no single coordinate to snap, so a clipped
/// vertex can sit within rounding error of the boundary. That is inside the
/// tolerance every later tolerance test uses and never leaks a whole triangle.
pub(crate) fn clip_vertices_to_window(
    input: Vec<ClipVertex>,
    window: &[[f64; 2]],
) -> Vec<ClipVertex> {
    let mut out = input;
    let count = window.len();
    for index in 0..count {
        if out.is_empty() {
            return out;
        }
        out = clip_vertices_to_edge(out, window[index], window[(index + 1) % count]);
    }
    out
}
pub(crate) fn clip_vertices_to_edge(
    input: Vec<ClipVertex>,
    a: [f64; 2],
    b: [f64; 2],
) -> Vec<ClipVertex> {
    if input.is_empty() {
        return Vec::new();
    }
    let side = |p: [f64; 2]| (b[0] - a[0]) * (p[1] - a[1]) - (b[1] - a[1]) * (p[0] - a[0]);
    let count = input.len();
    let mut out = Vec::with_capacity(count + 1);
    for index in 0..count {
        let current = input[index];
        let previous = input[(index + count - 1) % count];
        let current_side = side(current.pos);
        let previous_side = side(previous.pos);
        if current_side >= 0.0 {
            if previous_side < 0.0 {
                out.push(intersect_clip_vertices_line(
                    previous,
                    current,
                    previous_side,
                    current_side,
                ));
            }
            out.push(current);
        } else if previous_side >= 0.0 {
            out.push(intersect_clip_vertices_line(
                previous,
                current,
                previous_side,
                current_side,
            ));
        }
    }
    out
}
/// The vertex where `previous`–`current` meets the clipping line, from the two
/// signed side values.
pub(crate) fn intersect_clip_vertices_line(
    previous: ClipVertex,
    current: ClipVertex,
    previous_side: f64,
    current_side: f64,
) -> ClipVertex {
    let denominator = previous_side - current_side;
    let t = if denominator.abs() > 1e-300 {
        previous_side / denominator
    } else {
        0.0
    };
    previous.lerp(&current, t)
}
