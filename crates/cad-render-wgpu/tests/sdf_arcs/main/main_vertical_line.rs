#![allow(unused_imports, unused_macros)]
use super::*;

/// A vertical `Lines` batch (one 2-vertex segment) at world `x`, spanning
/// `-half..half` in `y`, with an explicit alpha and colour.
pub(crate) fn vertical_line(
    x: f64,
    half: f64,
    alpha: f32,
    color: [f32; 3],
    entity: u128,
) -> RenderBatch {
    let mut batch = straight_lines(
        Point3 {
            x: 0.0,
            y: 0.0,
            z: 0.0,
        },
        vec![[x, -half, 0.0], [x, half, 0.0]],
        entity,
    );
    batch.alpha = alpha;
    batch.color = color;
    batch.color_unresolved = false;
    batch
}
/// Core-ink mask of a frame: one boolean per pixel, true where the linear
/// coverage reaches the pickable/`0.5` threshold. Two captures of the same scene
/// (differing only in stroke rendering mode) must produce the same mask.
pub(crate) fn core_mask(image: &RgbaImage) -> Vec<bool> {
    image
        .pixels
        .as_chunks::<4>()
        .0
        .iter()
        .map(|p| coverage(p[0]) >= 0.5)
        .collect()
}
/// The number of 8-connected components of a `SIZE x SIZE` boolean mask
/// (row-major). Used to prove two frames cover the same strokes.
pub(crate) fn mask_components(mask: &[bool]) -> usize {
    let n = SIZE as usize;
    let mut seen = vec![false; mask.len()];
    let mut stack = Vec::new();
    let mut components = 0usize;
    for start in 0..mask.len() {
        if !mask[start] || seen[start] {
            continue;
        }
        components += 1;
        seen[start] = true;
        stack.push(start);
        while let Some(i) = stack.pop() {
            let x = i % n;
            let y = i / n;
            for dy in -1i64..=1 {
                for dx in -1i64..=1 {
                    if dx == 0 && dy == 0 {
                        continue;
                    }
                    let nx = x as i64 + dx;
                    let ny = y as i64 + dy;
                    if nx < 0 || ny < 0 || nx >= n as i64 || ny >= n as i64 {
                        continue;
                    }
                    let j = ny as usize * n + nx as usize;
                    if mask[j] && !seen[j] {
                        seen[j] = true;
                        stack.push(j);
                    }
                }
            }
        }
    }
    components
}
