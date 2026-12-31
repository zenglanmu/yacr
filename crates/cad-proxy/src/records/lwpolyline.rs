//! Type 33 lightweight polyline record (DWG bit-coded payload).
//!
//! Layout reference: acadrust 0.7.0 `entities/proxy_graphics/lwpolyline.rs`.
//! The bit stream is decoded strictly; OCS points are mapped to world space
//! with the AutoCAD arbitrary-axis frame (the same frame
//! `cad_geometry::arbitrary_axis` builds) and a `-Z` extrusion flips the bulge
//! signs because the mirrored plane is viewed from +Z.

use cad_domain::{CadError, CadResult, Point3, SemanticGeometry};

use crate::{DecodeLimits, ReplayState};

use super::input::{corrupt, need, retain};
use super::{
    LWPLOYLINE_BULGE_COUNT, LWPLOYLINE_FLAGS, LWPLOYLINE_NEGATIVE_WIDTH,
    LWPLOYLINE_PER_VERTEX_WIDTH, LWPLOYLINE_THICKNESS, LWPLOYLINE_TOO_SHORT, LWPLOYLINE_VERTEX_IDS,
    LWPLOYLINE_ZERO_EXTRUSION,
};

// ---- Type 33: lightweight polyline (DWG bit-coded payload) ----

struct LwPolylineData {
    flags: u16,
    const_width: Option<f64>,
    elevation: Option<f64>,
    thickness: Option<f64>,
    extrusion: Option<Point3>,
    points: Vec<[f64; 2]>,
    bulges: Vec<f64>,
    vertex_ids: Vec<i32>,
    widths: Vec<[f64; 2]>,
}

struct Bits<'a> {
    data: &'a [u8],
    pos: usize,
}

impl Bits<'_> {
    fn bits(&mut self, count: usize) -> Option<u64> {
        let end = self.pos.checked_add(count)?;
        if end > self.data.len().checked_mul(8)? {
            return None;
        }
        let mut value = 0u64;
        for index in self.pos..end {
            value = (value << 1) | u64::from((self.data[index / 8] >> (7 - index % 8)) & 1);
        }
        self.pos = end;
        Some(value)
    }

    fn byte(&mut self) -> Option<u8> {
        Some(self.bits(8)? as u8)
    }

    fn bit_short(&mut self) -> Option<u16> {
        Some(match self.bits(2)? {
            0 => u16::from(self.byte()?) | (u16::from(self.byte()?) << 8),
            1 => u16::from(self.byte()?),
            2 => 0,
            _ => 256,
        })
    }

    fn bit_long(&mut self) -> Option<i32> {
        Some(match self.bits(2)? {
            0 => i32::from_le_bytes([self.byte()?, self.byte()?, self.byte()?, self.byte()?]),
            1 => i32::from(self.byte()?),
            2 => 0,
            _ => return None,
        })
    }

    fn raw_double(&mut self) -> Option<f64> {
        let mut bytes = [0u8; 8];
        for byte in &mut bytes {
            *byte = self.byte()?;
        }
        Some(f64::from_le_bytes(bytes))
    }

    fn bit_double(&mut self) -> Option<f64> {
        match self.bits(2)? {
            0 => self.raw_double(),
            1 => Some(1.0),
            2 => Some(0.0),
            _ => None,
        }
    }

    fn default_double(&mut self, default: f64) -> Option<f64> {
        let mut bytes = default.to_le_bytes();
        match self.bits(2)? {
            0 => return Some(default),
            1 => {
                for byte in &mut bytes[..4] {
                    *byte = self.byte()?;
                }
            }
            2 => {
                bytes[4] = self.byte()?;
                bytes[5] = self.byte()?;
                for byte in &mut bytes[..4] {
                    *byte = self.byte()?;
                }
            }
            _ => return self.raw_double(),
        }
        Some(f64::from_le_bytes(bytes))
    }
}

fn read_lw_array_count(
    bits: &mut Bits<'_>,
    present: bool,
    min_bits_per_entry: usize,
    bit_limit: usize,
    max_vertices: usize,
) -> CadResult<usize> {
    if !present {
        return Ok(0);
    }
    let raw = need(bits.bit_long(), "array count")?;
    if raw < 0 {
        return Err(corrupt("proxy LwPolyline has a negative array count"));
    }
    let count = raw as usize;
    if count
        .checked_mul(min_bits_per_entry)
        .is_none_or(|needed| needed > bit_limit)
    {
        return Err(corrupt(
            "proxy LwPolyline array count cannot fit in its bit stream",
        ));
    }
    if count > max_vertices {
        return Err(CadError::Unsupported(format!(
            "proxy LwPolyline array count {count} exceeds the vertex limit of {max_vertices}"
        )));
    }
    Ok(count)
}

fn parse_lwpolyline(data: &[u8], limits: &DecodeLimits) -> CadResult<LwPolylineData> {
    if data.len() < 4 {
        return Err(corrupt(
            "proxy LwPolyline record is truncated before its length",
        ));
    }
    let length = u32::from_le_bytes([data[0], data[1], data[2], data[3]]) as usize;
    let stream_end = match 4usize.checked_add(length) {
        Some(end) if end <= data.len() => end,
        _ => {
            return Err(corrupt(
                "proxy LwPolyline bit-stream length exceeds the payload",
            ))
        }
    };
    if data.len() - stream_end > 3 {
        return Err(corrupt(
            "proxy LwPolyline record has trailing bytes after its bit stream",
        ));
    }
    let bit_limit = length
        .checked_mul(8)
        .ok_or_else(|| corrupt("proxy LwPolyline bit-stream length overflows"))?;
    let mut bits = Bits {
        data: &data[4..stream_end],
        pos: 0,
    };
    let flags = need(bits.bit_short(), "flags")?;
    let const_width = if flags & 4 != 0 {
        Some(need(bits.bit_double(), "constant width")?)
    } else {
        None
    };
    let elevation = if flags & 8 != 0 {
        Some(need(bits.bit_double(), "elevation")?)
    } else {
        None
    };
    let thickness = if flags & 2 != 0 {
        Some(need(bits.bit_double(), "thickness")?)
    } else {
        None
    };
    let extrusion = if flags & 1 != 0 {
        let x = need(bits.bit_double(), "extrusion")?;
        let y = need(bits.bit_double(), "extrusion")?;
        let z = need(bits.bit_double(), "extrusion")?;
        Some(Point3 { x, y, z })
    } else {
        None
    };
    let raw_count = need(bits.bit_long(), "point count")?;
    if raw_count <= 0 {
        return Err(corrupt("proxy LwPolyline must contain at least one point"));
    }
    let count = raw_count as usize;
    let max_points = 1 + bit_limit.saturating_sub(128) / 4;
    if count > max_points {
        return Err(corrupt(
            "proxy LwPolyline point count cannot fit in its bit stream",
        ));
    }
    if count > limits.max_vertices {
        return Err(CadError::Unsupported(format!(
            "proxy LwPolyline declares {count} points, over the vertex limit of {}",
            limits.max_vertices
        )));
    }
    let bulge_count = read_lw_array_count(
        &mut bits,
        flags & 16 != 0,
        2,
        bit_limit,
        limits.max_vertices,
    )?;
    let id_count = read_lw_array_count(
        &mut bits,
        flags & 1024 != 0,
        2,
        bit_limit,
        limits.max_vertices,
    )?;
    let width_count = read_lw_array_count(
        &mut bits,
        flags & 32 != 0,
        4,
        bit_limit,
        limits.max_vertices,
    )?;
    let mut points: Vec<[f64; 2]> = Vec::with_capacity(count.min(4096));
    let mut previous: Option<[f64; 2]> = None;
    for _ in 0..count {
        let point = match previous {
            None => [
                need(bits.raw_double(), "first point")?,
                need(bits.raw_double(), "first point")?,
            ],
            Some(previous) => [
                need(bits.default_double(previous[0]), "point x")?,
                need(bits.default_double(previous[1]), "point y")?,
            ],
        };
        points.push(point);
        previous = Some(point);
    }
    let mut bulges = Vec::with_capacity(bulge_count.min(4096));
    for _ in 0..bulge_count {
        bulges.push(need(bits.bit_double(), "bulge")?);
    }
    let mut vertex_ids = Vec::with_capacity(id_count.min(4096));
    for _ in 0..id_count {
        vertex_ids.push(need(bits.bit_long(), "vertex id")?);
    }
    let mut widths = Vec::with_capacity(width_count.min(4096));
    for _ in 0..width_count {
        let start = need(bits.bit_double(), "width")?;
        let end = need(bits.bit_double(), "width")?;
        widths.push([start, end]);
    }
    let finite = points.iter().flatten().all(|value| value.is_finite())
        && bulges.iter().all(|value| value.is_finite())
        && widths.iter().flatten().all(|value| value.is_finite())
        && const_width.is_none_or(|value| value.is_finite())
        && elevation.is_none_or(|value| value.is_finite())
        && thickness.is_none_or(|value| value.is_finite())
        && extrusion
            .is_none_or(|value| value.x.is_finite() && value.y.is_finite() && value.z.is_finite());
    if !finite {
        return Err(corrupt("proxy LwPolyline contains a non-finite value"));
    }
    Ok(LwPolylineData {
        flags,
        const_width,
        elevation,
        thickness,
        extrusion,
        points,
        bulges,
        vertex_ids,
        widths,
    })
}

pub(super) fn decode_lwpolyline(
    data: &[u8],
    state: &mut ReplayState,
    limits: &DecodeLimits,
) -> CadResult<Vec<SemanticGeometry>> {
    let polyline = parse_lwpolyline(data, limits)?;
    let point_count = polyline.points.len();
    if point_count < 2 {
        retain(state, 33, "LwPolyline", LWPLOYLINE_TOO_SHORT, data);
        return Ok(Vec::new());
    }
    let extrusion = polyline.extrusion.unwrap_or(Point3 {
        x: 0.0,
        y: 0.0,
        z: 1.0,
    });
    let length = extrusion.x.hypot(extrusion.y).hypot(extrusion.z);
    let extrusion = if length.is_finite() && length > 1e-24 {
        Point3 {
            x: extrusion.x / length,
            y: extrusion.y / length,
            z: extrusion.z / length,
        }
    } else {
        state.note_partial(LWPLOYLINE_ZERO_EXTRUSION);
        Point3 {
            x: 0.0,
            y: 0.0,
            z: 1.0,
        }
    };
    let is_world_z = extrusion.x.abs() <= 1e-9 && extrusion.y.abs() <= 1e-9;
    let elevation = polyline.elevation.unwrap_or(0.0);
    let points = if is_world_z && extrusion.z > 0.0 {
        polyline
            .points
            .iter()
            .map(|point| Point3 {
                x: point[0],
                y: point[1],
                z: elevation,
            })
            .collect()
    } else {
        ocs_points(extrusion, elevation, &polyline.points)
    };
    let mut bulges = if polyline.bulges.is_empty() {
        Vec::new()
    } else if polyline.bulges.len() == point_count {
        polyline.bulges.clone()
    } else {
        state.note_partial(LWPLOYLINE_BULGE_COUNT);
        let mut values = polyline.bulges.clone();
        values.resize(point_count, 0.0);
        values
    };
    if is_world_z && extrusion.z < 0.0 {
        for bulge in &mut bulges {
            *bulge = -*bulge;
        }
    }
    let mut width = 0.0;
    let widths_are_uniform = !polyline.widths.is_empty()
        && polyline.widths.len() == point_count
        && polyline
            .widths
            .iter()
            .all(|pair| pair[0] == pair[1] && pair[0] == polyline.widths[0][0]);
    if widths_are_uniform {
        width = polyline.widths[0][0];
    } else if !polyline.widths.is_empty() {
        state.note_partial(LWPLOYLINE_PER_VERTEX_WIDTH);
    }
    let fallback_width = if widths_are_uniform {
        None
    } else {
        polyline.const_width.filter(|value| *value >= 0.0)
    };
    if let Some(value) = fallback_width {
        width = value;
    }
    let negative_width = if width < 0.0 {
        width = 0.0;
        true
    } else {
        !widths_are_uniform && polyline.const_width.is_some_and(|value| value < 0.0)
    };
    if negative_width {
        state.note_partial(LWPLOYLINE_NEGATIVE_WIDTH);
    }
    if polyline.thickness.is_some_and(|value| value.abs() > 1e-12) {
        state.note_partial(LWPLOYLINE_THICKNESS);
    }
    if !polyline.vertex_ids.is_empty() {
        state.note_partial(LWPLOYLINE_VERTEX_IDS);
    }
    if polyline.flags & !(1 | 2 | 4 | 8 | 16 | 32 | 512 | 1024) != 0 {
        state.note_partial(LWPLOYLINE_FLAGS);
    }
    Ok(vec![SemanticGeometry::Polyline {
        points,
        bulges,
        closed: polyline.flags & 512 != 0,
        width,
    }])
}

fn normalize_or(value: Point3, fallback: Point3) -> Point3 {
    let length = value.x.hypot(value.y).hypot(value.z);
    if length.is_finite() && length > 1e-24 {
        Point3 {
            x: value.x / length,
            y: value.y / length,
            z: value.z / length,
        }
    } else {
        fallback
    }
}

fn cross(first: Point3, second: Point3) -> Point3 {
    Point3 {
        x: first.y * second.z - first.z * second.y,
        y: first.z * second.x - first.x * second.z,
        z: first.x * second.y - first.y * second.x,
    }
}

/// The AutoCAD arbitrary-axis frame (same construction as
/// `cad_geometry::arbitrary_axis`): `ax` is the in-plane X axis, `ay` the
/// in-plane Y axis and the normal is the frame's Z axis.
fn arbitrary_axis(normal: Point3) -> (Point3, Point3, Point3) {
    let unit = normalize_or(
        normal,
        Point3 {
            x: 0.0,
            y: 0.0,
            z: 1.0,
        },
    );
    const ONE_64TH: f64 = 1.0 / 64.0;
    let raw_x = if unit.x.abs() < ONE_64TH && unit.y.abs() < ONE_64TH {
        cross(
            Point3 {
                x: 0.0,
                y: 1.0,
                z: 0.0,
            },
            unit,
        )
    } else {
        cross(
            Point3 {
                x: 0.0,
                y: 0.0,
                z: 1.0,
            },
            unit,
        )
    };
    let x_axis = normalize_or(
        raw_x,
        Point3 {
            x: 1.0,
            y: 0.0,
            z: 0.0,
        },
    );
    let y_axis = normalize_or(
        cross(unit, x_axis),
        Point3 {
            x: 0.0,
            y: 1.0,
            z: 0.0,
        },
    );
    (x_axis, y_axis, unit)
}

fn ocs_points(normal: Point3, elevation: f64, points: &[[f64; 2]]) -> Vec<Point3> {
    let (x_axis, y_axis, z_axis) = arbitrary_axis(normal);
    points
        .iter()
        .map(|point| Point3 {
            x: x_axis.x * point[0] + y_axis.x * point[1] + z_axis.x * elevation,
            y: x_axis.y * point[0] + y_axis.y * point[1] + z_axis.y * elevation,
            z: x_axis.z * point[0] + y_axis.z * point[1] + z_axis.z * elevation,
        })
        .collect()
}
