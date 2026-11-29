#![allow(unused_imports, unused_macros)]
use super::*;

pub(crate) fn bridge_visible(
    merged: &[ProjectedVertex],
    hole: &[ProjectedVertex],
    merged_index: usize,
    hole_index: usize,
) -> bool {
    let a = merged[merged_index].point;
    let b = hole[hole_index].point;
    let midpoint = [(a[0] + b[0]) * 0.5, (a[1] + b[1]) * 0.5];
    let merged_coords: Vec<[f64; 2]> = merged.iter().map(|vertex| vertex.point).collect();
    let hole_coords: Vec<[f64; 2]> = hole.iter().map(|vertex| vertex.point).collect();
    if !point_in_polygon(midpoint, &merged_coords) || point_in_polygon(midpoint, &hole_coords) {
        return false;
    }
    for (index, vertex) in merged.iter().enumerate() {
        if index == merged_index || same_point(vertex.point, a) || same_point(vertex.point, b) {
            continue;
        }
        if point_on_segment(vertex.point, a, b) {
            return false;
        }
    }
    for (index, vertex) in hole.iter().enumerate() {
        if index == hole_index || same_point(vertex.point, a) || same_point(vertex.point, b) {
            continue;
        }
        if point_on_segment(vertex.point, a, b) {
            return false;
        }
    }
    for (index, vertex) in merged.iter().enumerate() {
        let next = merged[(index + 1) % merged.len()].point;
        if same_point(vertex.point, a) || same_point(next, a) {
            continue;
        }
        if proper_cross(vertex.point, next, a, b) {
            return false;
        }
    }
    for (index, vertex) in hole.iter().enumerate() {
        let next = hole[(index + 1) % hole.len()].point;
        if same_point(vertex.point, b) || same_point(next, b) {
            continue;
        }
        if proper_cross(vertex.point, next, a, b) {
            return false;
        }
    }
    true
}
/// Ear clipping that tolerates the duplicated vertices a keyhole bridge adds.
pub(crate) fn ear_clip_merged(points: &[[f64; 2]]) -> Option<Vec<[usize; 3]>> {
    let count = points.len();
    if count < 3 {
        return None;
    }
    let mut order: Vec<usize> = (0..count).collect();
    let area = signed_area(points);
    let flipped = area < 0.0;
    if flipped {
        order.reverse();
    }
    let mut result = Vec::with_capacity(count - 2);
    let mut guard = count.saturating_mul(count).saturating_add(4);
    while order.len() > 3 {
        guard = guard.checked_sub(1)?;
        let len = order.len();
        let mut ear = None;
        for index in 0..len {
            let prev = order[(index + len - 1) % len];
            let current = order[index];
            let next = order[(index + 1) % len];
            if cross2(points[prev], points[current], points[next]) <= 1e-12 {
                continue;
            }
            let mut contains = false;
            for other in &order {
                if *other == prev || *other == current || *other == next {
                    continue;
                }
                // A keyhole bridge duplicates the two endpoints; the copy must
                // not block the ear it belongs to.
                if same_point(points[*other], points[prev])
                    || same_point(points[*other], points[current])
                    || same_point(points[*other], points[next])
                {
                    continue;
                }
                if point_in_triangle(points[*other], points[prev], points[current], points[next]) {
                    contains = true;
                    break;
                }
            }
            if !contains {
                ear = Some((index, [prev, current, next]));
                break;
            }
        }
        let (index, triangle) = ear?;
        result.push(triangle);
        order.remove(index);
    }
    result.push([order[0], order[1], order[2]]);
    if flipped {
        for triangle in &mut result {
            triangle.swap(0, 1);
        }
    }
    Some(result)
}
pub(crate) fn same_point(a: [f64; 2], b: [f64; 2]) -> bool {
    (a[0] - b[0]).abs() <= 1e-12 && (a[1] - b[1]).abs() <= 1e-12
}
pub(crate) fn point_on_segment(point: [f64; 2], a: [f64; 2], b: [f64; 2]) -> bool {
    if cross2(a, b, point).abs() > 1e-12 {
        return false;
    }
    point[0] >= a[0].min(b[0]) - 1e-12
        && point[0] <= a[0].max(b[0]) + 1e-12
        && point[1] >= a[1].min(b[1]) - 1e-12
        && point[1] <= a[1].max(b[1]) + 1e-12
}
pub(crate) fn proper_cross(a: [f64; 2], b: [f64; 2], c: [f64; 2], d: [f64; 2]) -> bool {
    let d1 = cross2(c, d, a);
    let d2 = cross2(c, d, b);
    let d3 = cross2(a, b, c);
    let d4 = cross2(a, b, d);
    ((d1 > 1e-12 && d2 < -1e-12) || (d1 < -1e-12 && d2 > 1e-12))
        && ((d3 > 1e-12 && d4 < -1e-12) || (d3 < -1e-12 && d4 > 1e-12))
}
pub(crate) fn point_in_polygon(point: [f64; 2], polygon: &[[f64; 2]]) -> bool {
    let mut inside = false;
    let mut j = polygon.len() - 1;
    for i in 0..polygon.len() {
        let a = polygon[i];
        let b = polygon[j];
        if (a[1] > point[1]) != (b[1] > point[1]) {
            let x = (b[0] - a[0]) * (point[1] - a[1]) / (b[1] - a[1]) + a[0];
            if point[0] < x {
                inside = !inside;
            }
        }
        j = i;
    }
    inside
}
