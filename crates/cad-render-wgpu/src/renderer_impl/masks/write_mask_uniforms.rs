#![allow(unused_imports, unused_macros)]
use super::*;

/// Write the per-mask uniform slots and return `(fill_slot, frame_slot)` per
/// resident mask plus the next free slot.
///
/// The fill slot carries this frame's clear colour (ADR 0022 D1); a framed mask
/// gets a second slot carrying the resolved `MaskBatch::frame` colour and its own
/// `f64` origin. Both go through the same camera-relative subtraction as a batch.
pub(crate) fn write_mask_uniforms(
    masks: &[GpuMask],
    uniforms: &mut UniformArena,
    projection: &FrameProjection,
    clear_color: [f32; 4],
    light: [f32; 4],
    wpp_bits: u32,
    start_slot: usize,
) -> (Vec<(u32, Option<u32>)>, usize) {
    let mut next_slot = start_slot;
    // One slot per resident fill, plus one slot per
    // **framed** mask carrying the frame colour. Each uses its own `f64`
    // origin through the same camera-relative subtraction as a batch. The
    // fill tint IS this frame's clear colour, so a mask paints the configured
    // background (ADR 0022 D1) and the representation layer never names a
    // colour; the frame tint is the resolved `MaskBatch::frame` colour.
    // `key_flags` is zero for the fill and carries only the AA ramp width for
    // the frame: a mask carries no pick key.
    let mut mask_slots: Vec<(u32, Option<u32>)> = Vec::with_capacity(masks.len());
    let clear_color_value = clear_color;
    for mask in masks {
        let fill_slot = next_slot as u32;
        let matrix = projection.batch_matrix_f64(mask.origin);
        let uniform = uniform_bytes(&matrix, clear_color_value, [0, 0, 0, 0], light);
        uniforms.write_slot(next_slot, &uniform);
        next_slot += 1;
        let frame_slot = match mask.frame_color {
            Some(color) if mask.frame_vertex_count > 0 => {
                let slot = next_slot as u32;
                let matrix = projection.batch_matrix_f64(mask.frame_origin);
                // The frame reuses the AA line shader: `key_flags.z` is the
                // world-units-per-pixel ramp width (`bitcast<f32>`), exactly
                // like every other line draw.
                let uniform = uniform_bytes(
                    &matrix,
                    [color[0], color[1], color[2], 1.0],
                    [0, 0, wpp_bits, 0],
                    light,
                );
                uniforms.write_slot(next_slot, &uniform);
                next_slot += 1;
                Some(slot)
            }
            _ => None,
        };
        mask_slots.push((fill_slot, frame_slot));
    }
    (mask_slots, next_slot)
}
/// Submit one mask boundary frame: bind its own uniform slot, then draw the
/// pre-expanded anti-aliased quads.
///
/// The frame paints **after** the fill (the caller draws fills first) in the
/// same `depth_compare: Always` pass, so it is never covered by the mask it
/// outlines. It carries no pick key.
pub(crate) fn draw_mask_frame(
    pass: &mut wgpu::RenderPass<'_>,
    state: &mut EncodeState,
    mask: &GpuMask,
    bind_group: &wgpu::BindGroup,
    uniform_offset: u32,
) {
    let Some(vertices) = mask.frame_vertices.as_ref() else {
        return;
    };
    if mask.frame_vertex_count == 0 {
        return;
    }
    state.set_bind_group0(pass, bind_group, uniform_offset);
    state.set_vertex_buffer(pass, 0, vertices);
    pass.draw(0..mask.frame_vertex_count, 0..1);
}
/// The visible world rect of one frame, used to size an inverted mask's ring.
///
/// The orthographic camera gives the exact rect from its centre and world units
/// per pixel. A perspective camera has no single world-plane rect for a flat
/// entity, so this returns a deliberately generous square around the camera
/// position at [`MASK_PERSPECTIVE_MARGIN`] times the focus-plane half-extent; a
/// mask plane seen obliquely could still need more, which is a named limitation,
/// not a silently assumed exactness.
pub(crate) fn mask_view_coverage(
    projection: FrameProjection,
    target_size: (u32, u32),
    camera_position: [f32; 3],
) -> MaskCoverage {
    match projection {
        FrameProjection::Ortho {
            center,
            world_per_px,
            ..
        } => {
            let half_w = world_per_px * f64::from(target_size.0.max(1)) * 0.5;
            let half_h = world_per_px * f64::from(target_size.1.max(1)) * 0.5;
            MaskCoverage::new(
                [center[0] - half_w, center[1] - half_h],
                [center[0] + half_w, center[1] + half_h],
            )
        }
        FrameProjection::Perspective { world_per_px, .. } => {
            let half = world_per_px
                * f64::from(target_size.0.max(target_size.1).max(1))
                * MASK_PERSPECTIVE_MARGIN;
            MaskCoverage::around(
                [f64::from(camera_position[0]), f64::from(camera_position[1])],
                half.max(1.0),
            )
        }
    }
}
/// Tessellate one mask boundary into a world-space triangle list.
///
/// Uses the shared even-odd fill (`fill_rings`): rings are projected to XY, the
/// band decomposition handles concave contours and holes without a fan, and the
/// area cross-check refuses a self-intersecting boundary instead of filling it
/// wrongly. The error strings are mask-specific (the shared `FillError::reason`
/// talks about hatch boundaries).
pub(crate) fn mask_fill(polygon: &[Point3]) -> Result<Vec<[f64; 3]>, String> {
    fill_mask_rings(polygon, None)
}
/// Tessellate the **complement** of `polygon` inside `ring`.
///
/// Even-odd over `[ring, polygon]` fills exactly the points that are inside the
/// ring but outside the polygon, i.e. the inverted mask region within the visible
/// area. `ring` must strictly contain the boundary (the caller builds it from the
/// union of the view and the boundary bounds).
pub(crate) fn inverted_mask_fill(
    polygon: &[Point3],
    ring: MaskCoverage,
) -> Result<Vec<[f64; 3]>, String> {
    let ring = vec![
        [ring.min[0], ring.min[1]],
        [ring.max[0], ring.min[1]],
        [ring.max[0], ring.max[1]],
        [ring.min[0], ring.max[1]],
    ];
    fill_mask_rings(polygon, Some(ring))
}
/// Shared fill: `ring` (already in XY) is prepended when present, so the even-odd
/// rule turns the boundary into a hole of that ring.
pub(crate) fn fill_mask_rings(
    polygon: &[Point3],
    ring: Option<Vec<[f64; 2]>>,
) -> Result<Vec<[f64; 3]>, String> {
    use cad_domain::hatch::{fill_rings, FillError};
    if polygon.len() < 3 {
        return Err("wipeout mask boundary has fewer than three vertices".to_string());
    }
    let boundary: Vec<[f64; 2]> = polygon.iter().map(|point| [point.x, point.y]).collect();
    let mut rings: Vec<Vec<[f64; 2]>> = Vec::with_capacity(2);
    if let Some(ring) = ring {
        rings.push(ring);
    }
    rings.push(boundary);
    let fill = fill_rings(&rings).map_err(|error| match error {
        FillError::Empty => "wipeout mask boundary has no usable ring".to_string(),
        FillError::Budget { points, limit } => {
            format!("wipeout mask boundary has {points} points, over the {limit} point budget")
        }
        FillError::TooComplex => {
            "wipeout mask fill needs too many triangles to triangulate safely".to_string()
        }
        FillError::Degenerate => {
            "wipeout mask boundary is degenerate or self-intersecting; the fill is not drawn"
                .to_string()
        }
    })?;
    let count = polygon.len() as f64;
    let z = polygon.iter().map(|point| point.z).sum::<f64>() / count;
    let mut triangles = Vec::with_capacity(fill.triangles.len() * 3);
    for triangle in &fill.triangles {
        for &index in triangle {
            let vertex = fill.vertices[index as usize];
            triangles.push([vertex[0], vertex[1], z]);
        }
    }
    Ok(triangles)
}
