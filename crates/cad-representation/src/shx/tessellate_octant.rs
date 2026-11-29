#![allow(unused_imports, unused_macros)]
use super::*;

pub(crate) fn tessellate_octant(
    center: [f64; 2],
    radius: f64,
    start: u8,
    count: u8,
    clockwise: bool,
) -> Vec<[f64; 2]> {
    let step = std::f64::consts::FRAC_PI_4;
    let start_angle = start as f64 * step;
    let sweep = (if count == 0 { 8 } else { count }) as f64 * step;
    tessellate_arc(
        center,
        radius,
        start_angle,
        start_angle - sweep,
        start_angle + sweep,
        clockwise,
    )
}
pub(crate) fn tessellate_arc(
    center: [f64; 2],
    radius: f64,
    start_angle: f64,
    cw_end: f64,
    ccw_end: f64,
    clockwise: bool,
) -> Vec<[f64; 2]> {
    let end = if clockwise { cw_end } else { ccw_end };
    let span = (end - start_angle).abs();
    let steps = (span / (std::f64::consts::PI / 18.0)).floor().max(1.0) as usize;
    let mut pts = Vec::with_capacity(steps + 1);
    pts.push([
        center[0] + radius * start_angle.cos(),
        center[1] + radius * start_angle.sin(),
    ]);
    for i in 1..steps {
        let t = i as f64 / steps as f64;
        let a = start_angle + (end - start_angle) * t;
        pts.push([center[0] + radius * a.cos(), center[1] + radius * a.sin()]);
    }
    pts.push([
        center[0] + radius * end.cos(),
        center[1] + radius * end.sin(),
    ]);
    pts
}
pub(crate) fn tessellate_bulge(start: [f64; 2], end: [f64; 2], bulge: f64) -> Vec<[f64; 2]> {
    let dx = end[0] - start[0];
    let dy = end[1] - start[1];
    let chord = (dx * dx + dy * dy).sqrt();
    if chord <= 1e-12 {
        return vec![start, end];
    }
    let b = bulge.clamp(-1.0, 1.0);
    let sweep = 4.0 * b.atan();
    let radius = chord / (2.0 * (sweep / 2.0).sin().abs()).max(1e-12);
    let mid = [(start[0] + end[0]) / 2.0, (start[1] + end[1]) / 2.0];
    let mut normal = [-dy / chord, dx / chord];
    normal[0] *= (radius * (sweep / 2.0).cos()).abs();
    normal[1] *= (radius * (sweep / 2.0).cos()).abs();
    let clockwise = b < 0.0;
    let center = if clockwise {
        [mid[0] - normal[0], mid[1] - normal[1]]
    } else {
        [mid[0] + normal[0], mid[1] + normal[1]]
    };
    let start_angle = (start[1] - center[1]).atan2(start[0] - center[0]);
    let end_angle = (end[1] - center[1]).atan2(end[0] - center[0]);
    tessellate_arc(center, radius, start_angle, end_angle, end_angle, clockwise)
}

// ---- byte helpers ----
pub(crate) fn read_u16(bytes: &[u8], pos: &mut usize) -> CadResult<u16> {
    if *pos + 2 > bytes.len() {
        return Err(CadError::CorruptData("SHX read past end".into()));
    }
    let v = u16::from_le_bytes([bytes[*pos], bytes[*pos + 1]]);
    *pos += 2;
    Ok(v)
}
pub(crate) fn read_i16(bytes: &[u8], pos: &mut usize) -> CadResult<i16> {
    Ok(read_u16(bytes, pos)? as i16)
}
pub(crate) fn read_i32(bytes: &[u8], pos: &mut usize) -> CadResult<i32> {
    Ok(read_u32(bytes, pos)? as i32)
}
pub(crate) fn read_u32(bytes: &[u8], pos: &mut usize) -> CadResult<u32> {
    if *pos + 4 > bytes.len() {
        return Err(CadError::CorruptData("SHX read past end".into()));
    }
    let v = u32::from_le_bytes([
        bytes[*pos],
        bytes[*pos + 1],
        bytes[*pos + 2],
        bytes[*pos + 3],
    ]);
    *pos += 4;
    Ok(v)
}
pub(crate) fn take<'a>(bytes: &'a [u8], pos: &mut usize, len: usize) -> CadResult<&'a [u8]> {
    if *pos + len > bytes.len() {
        return Err(CadError::CorruptData("SHX section is truncated".into()));
    }
    let slice = &bytes[*pos..*pos + len];
    *pos += len;
    Ok(slice)
}
pub(crate) fn strip_name(raw: &[u8]) -> Vec<u8> {
    match raw.iter().position(|&b| b == 0) {
        None => raw.to_vec(),
        Some(0) => raw.to_vec(),
        Some(idx) => raw[idx + 1..].to_vec(),
    }
}
pub(crate) fn sbyte(b: u8) -> f64 {
    ((b & 127) as i32 - if b & 128 != 0 { 128 } else { 0 }) as f64
}
pub(crate) fn parse_header(bytes: &[u8]) -> CadResult<(String, usize)> {
    let mut text = String::new();
    let mut pos = 0usize;
    while pos < bytes.len().saturating_sub(2) && text.len() < 1024 {
        let b = bytes[pos];
        pos += 1;
        if b == 13 {
            let save = pos;
            let r = bytes.get(pos).copied().unwrap_or(0);
            let h = bytes.get(pos + 1).copied().unwrap_or(0);
            if r == 10 && h == 26 {
                pos += 2;
                break;
            }
            pos = save;
        }
        text.push(b as char);
    }
    Ok((text.trim().to_string(), pos))
}
pub(crate) fn skip_code(data: &[u8], start: usize) -> usize {
    let mut i = start;
    if i >= data.len() {
        return i;
    }
    match data[i] {
        3 | 4 => i + 1,
        7 => i + 1,
        8 => i + 2,
        9 => {
            while i + 1 < data.len() {
                i += 1;
                let dx = data[i];
                i += 1;
                let dy = data[i];
                if dx == 0 && dy == 0 {
                    break;
                }
            }
            i
        }
        10 => i + 2,
        11 => i + 5,
        12 => i + 3,
        13 => {
            while i + 1 < data.len() {
                i += 1;
                let dx = data[i];
                i += 1;
                let dy = data[i];
                if dx == 0 && dy == 0 {
                    break;
                }
                i += 1;
            }
            i
        }
        _ => i,
    }
}
