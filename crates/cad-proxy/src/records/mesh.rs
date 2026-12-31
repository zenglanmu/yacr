//! Typed Mesh (type 8) and Shell (type 9) records: display meshes, not B-Reps.

use cad_domain::{CadResult, Mesh, SemanticGeometry};

use crate::{ReplayState, RetainedRecord};

use super::input::{corrupt, read_point_count, retain, Input};
use super::{
    MESH_EMPTY, MESH_PARTIAL, MESH_TRAITS_RETAINED, SHELL_EMPTY, SHELL_HOLES, SHELL_PARTIAL,
    SHELL_SHORT_FACE, SHELL_TRAITS_RETAINED,
};

pub(super) fn decode_mesh(
    data: &[u8],
    state: &mut ReplayState,
) -> CadResult<Vec<SemanticGeometry>> {
    let mut input = Input::new(data);
    let rows = input.word()?;
    let columns = input.word()?;
    let count = (rows as usize)
        .checked_mul(columns as usize)
        .ok_or_else(|| corrupt("proxy Mesh grid size overflows"))?;
    if count > data.len().saturating_sub(8) / 24 {
        return Err(corrupt(
            "proxy Mesh vertex count exceeds the payload length",
        ));
    }
    let mut vertices = Vec::with_capacity(count.min(4096));
    for _ in 0..count {
        vertices.push(input.point()?);
    }
    let traits = input.rest().to_vec();
    if rows < 2 || columns < 2 {
        retain(state, 8, "Mesh", MESH_EMPTY, data);
        if !traits.is_empty() {
            state.retained.push(RetainedRecord {
                record_type: 8,
                name: "Mesh traits".to_string(),
                reason: MESH_TRAITS_RETAINED.to_string(),
                data: traits,
            });
            state.note_partial(MESH_TRAITS_RETAINED);
        }
        return Ok(Vec::new());
    }
    let rows = rows as usize;
    let columns = columns as usize;
    let mut triangles = Vec::new();
    for row in 0..rows - 1 {
        for column in 0..columns - 1 {
            let first = (row * columns + column) as u32;
            let second = first + 1;
            let third = first + columns as u32 + 1;
            let fourth = first + columns as u32;
            triangles.push([first, second, third]);
            triangles.push([first, third, fourth]);
        }
    }
    state.note_partial(MESH_PARTIAL);
    if !traits.is_empty() {
        state.retained.push(RetainedRecord {
            record_type: 8,
            name: "Mesh traits".to_string(),
            reason: MESH_TRAITS_RETAINED.to_string(),
            data: traits,
        });
        state.note_partial(MESH_TRAITS_RETAINED);
    }
    Ok(vec![SemanticGeometry::Mesh(Mesh {
        vertices,
        triangles,
        normals: Vec::new(),
        face_sources: Vec::new(),
        colors: Vec::new(),
        uvs: Vec::new(),
        texture: None,
        pbr: None,
    })])
}

pub(super) fn decode_shell(
    data: &[u8],
    state: &mut ReplayState,
) -> CadResult<Vec<SemanticGeometry>> {
    let mut input = Input::new(data);
    let count = read_point_count(&mut input)?;
    let mut vertices = Vec::with_capacity(count.min(4096));
    for _ in 0..count {
        vertices.push(input.point()?);
    }
    let entries = input.word()? as usize;
    if entries > data.len().saturating_sub(input.offset) / 4 {
        return Err(corrupt(
            "proxy Shell face-list count exceeds the payload length",
        ));
    }
    let mut face_list = Vec::with_capacity(entries.min(4096));
    for _ in 0..entries {
        face_list.push(input.word()? as i32);
    }
    let traits = input.rest().to_vec();
    let mut groups: Vec<(bool, Vec<usize>)> = Vec::new();
    let mut had_holes = false;
    let mut had_short_face = false;
    let mut at = 0usize;
    while at < entries {
        let raw = face_list[at];
        at += 1;
        let n = raw.unsigned_abs() as usize;
        if n > entries - at {
            return Err(corrupt(
                "proxy Shell face-list entry overruns the face list",
            ));
        }
        if raw < 0 {
            // A negative count is a hole loop belonging to the preceding face.
            if let Some(last) = groups.last_mut() {
                last.0 = true;
            } else {
                had_holes = true;
            }
            at += n;
            continue;
        }
        let mut ring: Vec<usize> = Vec::with_capacity(n.min(4096));
        for offset in 0..n {
            let index = face_list[at + offset];
            if index < 0 || index as usize >= vertices.len() {
                return Err(corrupt(
                    "proxy Shell face references a vertex outside the vertex list",
                ));
            }
            ring.push(index as usize);
        }
        at += n;
        groups.push((false, ring));
    }
    let mut triangles: Vec<[u32; 3]> = Vec::new();
    for (has_hole, ring) in groups {
        if has_hole {
            had_holes = true;
            continue;
        }
        if ring.len() < 3 {
            had_short_face = true;
            continue;
        }
        for pair in ring[1..].windows(2) {
            let (first, second, third) = (ring[0], pair[0], pair[1]);
            if first != second && second != third && first != third {
                triangles.push([first as u32, second as u32, third as u32]);
            }
        }
    }
    state.note_partial(SHELL_PARTIAL);
    if had_holes {
        state.note_partial(SHELL_HOLES);
    }
    if had_short_face {
        state.note_partial(SHELL_SHORT_FACE);
    }
    if !traits.is_empty() {
        state.retained.push(RetainedRecord {
            record_type: 9,
            name: "Shell traits".to_string(),
            reason: SHELL_TRAITS_RETAINED.to_string(),
            data: traits,
        });
        state.note_partial(SHELL_TRAITS_RETAINED);
    }
    if triangles.is_empty() {
        retain(state, 9, "Shell", SHELL_EMPTY, data);
        return Ok(Vec::new());
    }
    Ok(vec![SemanticGeometry::Mesh(Mesh {
        vertices,
        triangles,
        normals: Vec::new(),
        face_sources: Vec::new(),
        colors: Vec::new(),
        uvs: Vec::new(),
        texture: None,
        pbr: None,
    })])
}
