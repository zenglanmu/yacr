#![allow(unused_imports, unused_macros)]
use super::*;

/// Parse and validate one plugin `YANE` semantics frame (ADR-0030 D8).
///
/// Bound checks, magic/ABI/token/generation, UTF-8 JSON, `kind: "tch"` and the
/// row `schema` are enforced here; the host then resolves handles to entity ids.
/// A trailing byte, a non-object row or an unknown schema is refused rather than
/// repaired.
pub fn parse_semantics_frame(
    bytes: &[u8],
    token: u64,
    generation: u64,
) -> Result<Vec<serde_json::Value>, String> {
    if bytes.len() > MAX_SEMANTICS_BYTES {
        return Err("vendor.semantics.payload_too_large".to_string());
    }
    let mut cursor = Cursor::new(bytes);
    if cursor.u32()? != SEMANTICS_RESULT_MAGIC {
        return Err("vendor.semantics.bad_magic".to_string());
    }
    let abi = cursor.u32()?;
    if abi != VENDOR_ABI_VERSION {
        return Err(format!("vendor.semantics.unsupported_abi: {abi}"));
    }
    if cursor.u64()? != token {
        return Err("vendor.semantics.frame_token_mismatch".to_string());
    }
    if cursor.u64()? != generation {
        return Err("vendor.semantics.frame_generation_mismatch".to_string());
    }
    let count = cursor.u32()? as usize;
    if count > MAX_SEMANTICS_ROWS {
        return Err("vendor.semantics.too_many_rows".to_string());
    }
    let mut rows = Vec::with_capacity(count);
    for _ in 0..count {
        let _key = cursor.u64()?;
        let _source_handle = cursor.u64()?;
        let length = cursor.u32()? as usize;
        if length == 0 || length > MAX_SEMANTICS_ROW_BYTES {
            return Err("vendor.semantics.row_too_large".to_string());
        }
        let raw = cursor.bytes(length)?;
        let text =
            std::str::from_utf8(raw).map_err(|_| "vendor.semantics.row_not_utf8".to_string())?;
        let value: serde_json::Value = serde_json::from_str(text)
            .map_err(|error| format!("vendor.semantics.row_json: {error}"))?;
        let object = value
            .as_object()
            .ok_or_else(|| "vendor.semantics.row_not_object".to_string())?;
        if object.get("kind").and_then(serde_json::Value::as_str) != Some("tch") {
            return Err("vendor.semantics.invalid_kind".to_string());
        }
        let schema = object
            .get("schema")
            .and_then(serde_json::Value::as_u64)
            .ok_or_else(|| "vendor.semantics.invalid_schema".to_string())?;
        if schema > MAX_SEMANTICS_SCHEMA {
            return Err(format!("vendor.semantics.unsupported_schema: {schema}"));
        }
        rows.push(value);
    }
    if cursor.remaining() != 0 {
        return Err("vendor.semantics.trailing_bytes".to_string());
    }
    Ok(rows)
}
pub(crate) fn parse_result_frame(bytes: &[u8]) -> Result<ParsedResult, String> {
    if bytes.len() > MAX_RESULT_BYTES {
        return Err("vendor.payload_too_large".to_string());
    }
    let mut cursor = Cursor::new(bytes);
    let magic = cursor.u32()?;
    if magic != RESULT_MAGIC {
        return Err("vendor.bad_magic".to_string());
    }
    let abi = cursor.u32()?;
    if abi != VENDOR_ABI_VERSION {
        return Err(format!("vendor.unsupported_abi: {abi}"));
    }
    let token = cursor.u64()?;
    let generation = cursor.u64()?;
    let status = cursor.u32()?;
    let applied = cursor.u32()?;
    let count = cursor.u32()?;
    if count as usize > MAX_DIAGNOSTICS {
        return Err("vendor.too_many_diagnostics".to_string());
    }
    let mut diagnostics = Vec::with_capacity(count as usize);
    for _ in 0..count {
        let length = cursor.u16()? as usize;
        if length > MAX_DIAGNOSTIC_BYTES {
            return Err("vendor.diagnostic_too_long".to_string());
        }
        let text = std::str::from_utf8(cursor.bytes(length)?)
            .map_err(|_| "vendor.diagnostic_not_utf8".to_string())?;
        diagnostics.push(text.to_string());
    }
    let entity_count = cursor.u32()? as usize;
    if entity_count > MAX_ENTITY_GROUPS {
        return Err("vendor.too_many_entities".to_string());
    }
    let mut primitives = Vec::with_capacity(entity_count);
    let mut total = 0usize;
    for _ in 0..entity_count {
        let handle = cursor.u64()?;
        let primitive_count = cursor.u32()? as usize;
        if primitive_count > MAX_PRIMITIVE_COUNT {
            return Err("vendor.too_many_primitives".to_string());
        }
        total = total.saturating_add(primitive_count);
        if total > MAX_PRIMITIVE_COUNT {
            return Err("vendor.too_many_primitives".to_string());
        }
        let mut entity = Vec::with_capacity(primitive_count);
        for _ in 0..primitive_count {
            let kind = cursor.u8()?;
            entity.push(parse_primitive(&mut cursor, kind)?);
        }
        primitives.push(VendorEntityPrimitives {
            handle,
            primitives: entity,
        });
    }
    if cursor.remaining() != 0 {
        return Err("vendor.trailing_bytes".to_string());
    }
    Ok(ParsedResult {
        token,
        generation,
        status,
        applied,
        diagnostics,
        primitives,
    })
}
pub(crate) fn parse_primitive(
    cursor: &mut Cursor<'_>,
    kind: u8,
) -> Result<VendorPrimitive, String> {
    match kind {
        0 | 1 => {
            let point_count = cursor.u32()? as usize;
            if point_count > MAX_PRIMITIVE_POINTS {
                return Err("vendor.too_many_points".to_string());
            }
            if point_count < 2 || (kind == 1 && !point_count.is_multiple_of(2)) {
                return Err("vendor.invalid_point_count".to_string());
            }
            let mut points = Vec::with_capacity(point_count);
            for _ in 0..point_count {
                let x = cursor.f64()?;
                let y = cursor.f64()?;
                let z = cursor.f64()?;
                points.push(point(x, y, z)?);
            }
            if kind == 0 {
                Ok(VendorPrimitive::Lines(points))
            } else {
                Ok(VendorPrimitive::Segments(points))
            }
        }
        2 => {
            let center = point(cursor.f64()?, cursor.f64()?, cursor.f64()?)?;
            let radius = cursor.f64()?;
            let start = cursor.f64()?;
            let sweep = cursor.f64()?;
            if !finite(radius) || radius <= 0.0 || !finite(start) || !finite(sweep) || sweep == 0.0
            {
                return Err("vendor.invalid_arc".to_string());
            }
            Ok(VendorPrimitive::Arc {
                center,
                radius,
                start,
                sweep,
            })
        }
        3 => {
            let center = point(cursor.f64()?, cursor.f64()?, cursor.f64()?)?;
            let radius = cursor.f64()?;
            if !finite(radius) || radius <= 0.0 {
                return Err("vendor.invalid_circle".to_string());
            }
            Ok(VendorPrimitive::Circle { center, radius })
        }
        4 => {
            let origin = point(cursor.f64()?, cursor.f64()?, cursor.f64()?)?;
            let height = cursor.f64()?;
            let rotation = cursor.f64()?;
            let wrap_width = cursor.f64()?;
            let attachment = cursor.u8()?;
            let length = cursor.u16()? as usize;
            if length == 0 || length > MAX_TEXT_BYTES {
                return Err("vendor.invalid_text_length".to_string());
            }
            let text = std::str::from_utf8(cursor.bytes(length)?)
                .map_err(|_| "vendor.text_not_utf8".to_string())?
                .to_string();
            if text.is_empty()
                || !finite(height)
                || height <= 0.0
                || !finite(rotation)
                || !finite(wrap_width)
                || wrap_width < 0.0
                || !(1..=9).contains(&attachment)
            {
                return Err("vendor.invalid_text".to_string());
            }
            Ok(VendorPrimitive::Text(VendorText {
                origin,
                height,
                rotation,
                wrap_width: (wrap_width > 0.0).then_some(wrap_width),
                attachment,
                text,
            }))
        }
        5 => {
            let block = cursor.u64()?;
            let origin = point(cursor.f64()?, cursor.f64()?, cursor.f64()?)?;
            let scale = point(cursor.f64()?, cursor.f64()?, cursor.f64()?)?;
            let rotation = cursor.f64()?;
            if block == 0
                || !finite(rotation)
                || [scale.x, scale.y, scale.z]
                    .iter()
                    .any(|value| !finite(*value) || *value == 0.0 || value.abs() > MAX_BLOCK_SCALE)
            {
                return Err("vendor.invalid_block".to_string());
            }
            Ok(VendorPrimitive::Block {
                block,
                origin,
                scale,
                rotation,
            })
        }
        6 => {
            let block = cursor.u64()?;
            let origin = point(cursor.f64()?, cursor.f64()?, cursor.f64()?)?;
            let x_axis = point(cursor.f64()?, cursor.f64()?, cursor.f64()?)?;
            let y_axis = point(cursor.f64()?, cursor.f64()?, cursor.f64()?)?;
            let z_axis = point(cursor.f64()?, cursor.f64()?, cursor.f64()?)?;
            let axes = [x_axis, y_axis, z_axis];
            let bounded = axes.iter().all(|axis| {
                [axis.x, axis.y, axis.z]
                    .iter()
                    .all(|value| finite(*value) && value.abs() <= MAX_BLOCK_SCALE)
            });
            // The columns of the 3x3 linear basis; a zero/singular basis cannot
            // map the block's geometry and is refused rather than approximated.
            let determinant = x_axis.x * (y_axis.y * z_axis.z - y_axis.z * z_axis.y)
                - y_axis.x * (x_axis.y * z_axis.z - x_axis.z * z_axis.y)
                + z_axis.x * (x_axis.y * y_axis.z - x_axis.z * y_axis.y);
            if block == 0
                || !bounded
                || !determinant.is_finite()
                || determinant.abs() <= MIN_BLOCK_AFFINE_DETERMINANT
            {
                return Err("vendor.invalid_block_affine".to_string());
            }
            Ok(VendorPrimitive::BlockAffine {
                block,
                origin,
                x_axis,
                y_axis,
                z_axis,
            })
        }
        7 => {
            let block = cursor.u64()?;
            let origin = point(cursor.f64()?, cursor.f64()?, cursor.f64()?)?;
            let target_size = point(cursor.f64()?, cursor.f64()?, cursor.f64()?)?;
            let rotation = cursor.f64()?;
            let anchor = cursor.u8()?;
            let flags = cursor.u8()?;
            if block == 0
                || anchor > MAX_BLOCK_FIT_ANCHOR
                || flags & !BLOCK_FIT_KNOWN_FLAGS != 0
                || !finite(rotation)
            {
                return Err("vendor.invalid_block_fit".to_string());
            }
            Ok(VendorPrimitive::BlockFit {
                block,
                origin,
                target_size,
                rotation,
                anchor,
                flags,
            })
        }
        other => Err(format!("vendor.unsupported_primitive: {other}")),
    }
}
/// Minimum absolute determinant of a kind-6 affine basis (mirrors the plugin).
const MIN_BLOCK_AFFINE_DETERMINANT: f64 = 1.0e-12;
/// A tiny little-endian reader with exact bounds.
pub(crate) struct Cursor<'a> {
    bytes: &'a [u8],
    position: usize,
}
impl<'a> Cursor<'a> {
    fn new(bytes: &'a [u8]) -> Self {
        Self { bytes, position: 0 }
    }

    fn bytes(&mut self, length: usize) -> Result<&'a [u8], String> {
        let end = self
            .position
            .checked_add(length)
            .ok_or_else(|| "vendor.truncated".to_string())?;
        if end > self.bytes.len() {
            return Err("vendor.truncated".to_string());
        }
        let slice = &self.bytes[self.position..end];
        self.position = end;
        Ok(slice)
    }

    fn u8(&mut self) -> Result<u8, String> {
        Ok(self.bytes(1)?[0])
    }

    fn u16(&mut self) -> Result<u16, String> {
        let bytes = self.bytes(2)?;
        Ok(u16::from_le_bytes([bytes[0], bytes[1]]))
    }

    fn f64(&mut self) -> Result<f64, String> {
        let bytes = self.bytes(8)?;
        let mut value = [0u8; 8];
        value.copy_from_slice(bytes);
        Ok(f64::from_le_bytes(value))
    }

    fn u32(&mut self) -> Result<u32, String> {
        let bytes = self.bytes(4)?;
        Ok(u32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]))
    }

    fn u64(&mut self) -> Result<u64, String> {
        let bytes = self.bytes(8)?;
        let mut value = [0u8; 8];
        value.copy_from_slice(bytes);
        Ok(u64::from_le_bytes(value))
    }

    fn remaining(&self) -> usize {
        self.bytes.len().saturating_sub(self.position)
    }
}
/// Decode standard base64 (padding optional, standard alphabet).
///
/// Public so the plugin manager can reuse the session's dependency-free codec
/// instead of adding a crate or a second implementation.
pub fn decode_base64(input: &str) -> Result<Vec<u8>, String> {
    const TABLE: [i8; 128] = {
        let mut table = [-1i8; 128];
        let mut index = 0usize;
        while index < 26 {
            table[b'A' as usize + index] = index as i8;
            table[b'a' as usize + index] = (26 + index) as i8;
            index += 1;
        }
        let mut digit = 0usize;
        while digit < 10 {
            table[b'0' as usize + digit] = (52 + digit) as i8;
            digit += 1;
        }
        table[b'+' as usize] = 62;
        table[b'/' as usize] = 63;
        table
    };
    let mut output = Vec::with_capacity(input.len().saturating_mul(3) / 4);
    let mut buffer = 0u32;
    let mut bits = 0u32;
    let mut padding = 0usize;
    for byte in input.bytes() {
        if byte == b'=' {
            padding += 1;
            continue;
        }
        if padding > 0 {
            return Err("padding before end".to_string());
        }
        let value = *TABLE
            .get(byte as usize)
            .ok_or_else(|| "invalid character".to_string())?;
        if value < 0 {
            return Err("invalid character".to_string());
        }
        buffer = (buffer << 6) | value as u32;
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            output.push((buffer >> bits) as u8);
            buffer &= (1 << bits) - 1;
        }
    }
    if padding > 2 {
        return Err("too much padding".to_string());
    }
    Ok(output)
}
/// Encode bytes as standard base64 with padding.
///
/// Public counterpart of [`decode_base64`]; shared by the plugin manager's
/// `read_entry` result so no base64 crate is needed.
pub fn encode_base64(bytes: &[u8]) -> String {
    const TABLE: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut output = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for chunk in bytes.chunks(3) {
        let mut buffer = 0u32;
        for (index, byte) in chunk.iter().enumerate() {
            buffer |= (*byte as u32) << (16 - index * 8);
        }
        let chars = match chunk.len() {
            1 => 2,
            2 => 3,
            _ => 4,
        };
        for index in 0..4 {
            if index < chars {
                let shift = 18 - index * 6;
                output.push(TABLE[((buffer >> shift) & 0x3f) as usize] as char);
            } else {
                output.push('=');
            }
        }
    }
    output
}
impl fmt::Display for VendorAck {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            formatter,
            "vendor-ack accepted={} applied={} diagnostics={}",
            self.accepted,
            self.applied,
            self.diagnostics.len()
        )
    }
}
impl CadSession {
    /// Install the vendor derived-representation snapshot for the next scene
    /// preparation. Display-only: `cad-db` stays authoritative.
    pub fn set_vendor_representations(
        &self,
        store: Option<Arc<cad_app::vendor::VendorRepresentationStore>>,
    ) {
        self.core.set_vendor_representations(store);
    }

    /// Install both the plan and world-space 3D snapshots for one settled pass.
    /// The host selects between them from the active viewport's projection mode.
    pub fn set_vendor_view_representations(
        &self,
        plan: Option<Arc<cad_app::vendor::VendorRepresentationStore>>,
        spatial: Option<Arc<cad_app::vendor::VendorRepresentationStore>>,
    ) {
        self.core.set_vendor_view_representations(plan, spatial);
    }
}
