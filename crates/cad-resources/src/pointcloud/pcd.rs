//! Point Cloud Library (PCD) decoding: `DATA ascii` and `DATA binary`.
//!
//! `binary_compressed` is explicitly refused as unsupported compression.

use super::*;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum PcdType {
    F,
    U,
    I,
}

impl PcdType {
    fn parse(token: &str) -> Option<Self> {
        match token {
            "F" | "f" => Some(PcdType::F),
            "U" | "u" => Some(PcdType::U),
            "I" | "i" => Some(PcdType::I),
            _ => None,
        }
    }
}

#[derive(Debug, Clone)]
struct Field {
    name: String,
    size: usize,
    ty: PcdType,
    count: usize,
    column_offset: usize,
    byte_offset: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum DataMode {
    Ascii,
    Binary,
}

struct Header {
    fields: Vec<Field>,
    points: usize,
    mode: DataMode,
    data_start: usize,
    stride: usize,
    total_columns: usize,
    x: usize,
    y: usize,
    z: usize,
    rgb: Option<usize>,
    intensity: Option<usize>,
}

fn next_line(bytes: &[u8], pos: usize) -> Option<(&[u8], usize)> {
    if pos >= bytes.len() {
        return None;
    }
    let rest = &bytes[pos..];
    match rest.iter().position(|&b| b == b'\n') {
        Some(index) => {
            let mut line = &rest[..index];
            if line.last() == Some(&b'\r') {
                line = &line[..line.len() - 1];
            }
            Some((line, pos + index + 1))
        }
        None => {
            let mut line = rest;
            if line.last() == Some(&b'\r') {
                line = &line[..line.len() - 1];
            }
            Some((line, bytes.len()))
        }
    }
}

pub(super) fn looks_like_pcd(bytes: &[u8]) -> bool {
    let prefix_len = bytes.len().min(65_536);
    let text = String::from_utf8_lossy(&bytes[..prefix_len]);
    let mut saw_fields = false;
    let mut saw_points = false;
    for line in text.lines().take(64) {
        let line = line.trim().trim_start_matches('\u{feff}');
        if line.starts_with("# .PCD") {
            return true;
        }
        let key = line.split_ascii_whitespace().next().unwrap_or("");
        if key.eq_ignore_ascii_case("FIELDS") {
            saw_fields = true;
        } else if key.eq_ignore_ascii_case("POINTS") {
            saw_points = true;
        } else if key.eq_ignore_ascii_case("DATA") {
            return saw_fields && saw_points;
        }
    }
    false
}

fn validate_field_layout(ty: PcdType, size: usize) -> CadResult<()> {
    let valid = match ty {
        PcdType::F => matches!(size, 4 | 8),
        PcdType::U | PcdType::I => matches!(size, 1 | 2 | 4 | 8),
    };
    if valid {
        Ok(())
    } else {
        Err(err_corrupt(format!(
            "pcd field has unsupported TYPE/SIZE combination ({ty:?}, {size})"
        )))
    }
}

fn parse_header(bytes: &[u8]) -> CadResult<Header> {
    let mut pos = 0;
    let mut fields: Option<Vec<String>> = None;
    let mut sizes: Option<Vec<usize>> = None;
    let mut types: Option<Vec<PcdType>> = None;
    let mut counts: Option<Vec<usize>> = None;
    let mut points: Option<usize> = None;
    let mut mode: Option<DataMode> = None;
    let mut data_start = bytes.len();

    while let Some((line_bytes, next)) = next_line(bytes, pos) {
        pos = next;
        let line = std::str::from_utf8(line_bytes)
            .map_err(|_| err_corrupt("pcd header line is not valid UTF-8"))?
            .trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let tokens: Vec<&str> = line.split_ascii_whitespace().collect();
        let key = tokens.first().copied().unwrap_or("");
        if key.eq_ignore_ascii_case("FIELDS") || key.eq_ignore_ascii_case("COLUMNS") {
            fields = Some(tokens[1..].iter().map(|s| s.to_string()).collect());
        } else if key.eq_ignore_ascii_case("SIZE") {
            let mut parsed = Vec::new();
            for token in &tokens[1..] {
                parsed.push(
                    token
                        .parse::<usize>()
                        .map_err(|_| err_corrupt(format!("invalid pcd SIZE '{token}'")))?,
                );
            }
            sizes = Some(parsed);
        } else if key.eq_ignore_ascii_case("TYPE") {
            let mut parsed = Vec::new();
            for token in &tokens[1..] {
                parsed.push(PcdType::parse(token).ok_or_else(|| {
                    err_unsupported_format(format!("unknown pcd TYPE '{token}'"))
                })?);
            }
            types = Some(parsed);
        } else if key.eq_ignore_ascii_case("COUNT") {
            let mut parsed = Vec::new();
            for token in &tokens[1..] {
                parsed.push(
                    token
                        .parse::<usize>()
                        .map_err(|_| err_corrupt(format!("invalid pcd COUNT '{token}'")))?,
                );
            }
            counts = Some(parsed);
        } else if key.eq_ignore_ascii_case("POINTS") {
            let token = tokens
                .get(1)
                .ok_or_else(|| err_corrupt("pcd POINTS line is incomplete"))?;
            let count = token
                .parse::<u64>()
                .map_err(|_| err_corrupt(format!("invalid pcd POINTS '{token}'")))?;
            if count > POINT_CLOUD_MAX_POINTS as u64 {
                return Err(err_limit(format!(
                    "pcd header declares {count} points, limit is {POINT_CLOUD_MAX_POINTS}"
                )));
            }
            points = Some(count as usize);
        } else if key.eq_ignore_ascii_case("DATA") {
            let token = tokens
                .get(1)
                .ok_or_else(|| err_corrupt("pcd DATA line is incomplete"))?;
            mode = Some(match token.to_ascii_lowercase().as_str() {
                "ascii" => DataMode::Ascii,
                "binary" => DataMode::Binary,
                "binary_compressed" => {
                    return Err(err_unsupported_compression(
                        "pcd DATA binary_compressed is not supported",
                    ))
                }
                other => {
                    return Err(err_unsupported_format(format!(
                        "pcd DATA mode '{other}' is not supported"
                    )))
                }
            });
            data_start = pos;
            break;
        }
    }

    let names = fields.ok_or_else(|| err_corrupt("pcd header is missing FIELDS"))?;
    let sizes = sizes.ok_or_else(|| err_corrupt("pcd header is missing SIZE"))?;
    let types = types.ok_or_else(|| err_corrupt("pcd header is missing TYPE"))?;
    let points = points.ok_or_else(|| err_corrupt("pcd header is missing POINTS"))?;
    let mode = mode.ok_or_else(|| err_corrupt("pcd header is missing DATA"))?;
    let counts = match counts {
        Some(counts) => counts,
        None => vec![1; names.len()],
    };
    if names.is_empty()
        || names.len() != sizes.len()
        || names.len() != types.len()
        || names.len() != counts.len()
    {
        return Err(err_corrupt(format!(
            "pcd header field arrays disagree: FIELDS={} SIZE={} TYPE={} COUNT={}",
            names.len(),
            sizes.len(),
            types.len(),
            counts.len()
        )));
    }
    let mut parsed_fields = Vec::with_capacity(names.len());
    let mut byte_offset = 0usize;
    let mut column_offset = 0usize;
    for index in 0..names.len() {
        validate_field_layout(types[index], sizes[index])?;
        if counts[index] == 0 {
            return Err(err_corrupt(format!(
                "pcd field '{}' has COUNT 0",
                names[index]
            )));
        }
        let bytes_len = sizes[index]
            .checked_mul(counts[index])
            .ok_or_else(|| err_corrupt("pcd field byte size overflow"))?;
        parsed_fields.push(Field {
            name: names[index].clone(),
            size: sizes[index],
            ty: types[index],
            count: counts[index],
            column_offset,
            byte_offset,
        });
        byte_offset = byte_offset
            .checked_add(bytes_len)
            .ok_or_else(|| err_corrupt("pcd point stride overflow"))?;
        column_offset = column_offset
            .checked_add(counts[index])
            .ok_or_else(|| err_corrupt("pcd column count overflow"))?;
    }
    let find = |wanted: &[&str]| -> Option<usize> {
        parsed_fields
            .iter()
            .position(|field| wanted.iter().any(|w| field.name.eq_ignore_ascii_case(w)))
    };
    let x = find(&["x"]).ok_or_else(|| {
        err_unsupported_format("pcd header is missing the x field required for geometry")
    })?;
    let y = find(&["y"]).ok_or_else(|| {
        err_unsupported_format("pcd header is missing the y field required for geometry")
    })?;
    let z = find(&["z"]).ok_or_else(|| {
        err_unsupported_format("pcd header is missing the z field required for geometry")
    })?;
    let rgb = find(&["rgb"]).or_else(|| find(&["rgba"]));
    let intensity = find(&["intensity"]).or_else(|| find(&["scalar"]));
    Ok(Header {
        fields: parsed_fields,
        points,
        mode,
        data_start,
        stride: byte_offset,
        total_columns: column_offset,
        x,
        y,
        z,
        rgb,
        intensity,
    })
}

fn pcd_scalar_to_u8(value: f64, ty: PcdType, size: usize) -> u8 {
    if ty == PcdType::F {
        if (0.0..=1.0).contains(&value) {
            (value * 255.0).round().clamp(0.0, 255.0) as u8
        } else {
            value.round().clamp(0.0, 255.0) as u8
        }
    } else if size == 1 || value <= 255.0 {
        value.round().clamp(0.0, 255.0) as u8
    } else {
        (value.clamp(0.0, 65535.0) / 65535.0 * 255.0).round() as u8
    }
}

fn scalar_from_binary(slice: &[u8], ty: PcdType, size: usize) -> CadResult<f64> {
    if slice.len() < size {
        return Err(err_corrupt("pcd binary point truncated"));
    }
    let value = match (ty, size) {
        (PcdType::F, 4) => f32::from_le_bytes([slice[0], slice[1], slice[2], slice[3]]) as f64,
        (PcdType::F, 8) => f64::from_le_bytes([
            slice[0], slice[1], slice[2], slice[3], slice[4], slice[5], slice[6], slice[7],
        ]),
        (PcdType::U, 1) => slice[0] as f64,
        (PcdType::U, 2) => u16::from_le_bytes([slice[0], slice[1]]) as f64,
        (PcdType::U, 4) => u32::from_le_bytes([slice[0], slice[1], slice[2], slice[3]]) as f64,
        (PcdType::U, 8) => u64::from_le_bytes([
            slice[0], slice[1], slice[2], slice[3], slice[4], slice[5], slice[6], slice[7],
        ]) as f64,
        (PcdType::I, 1) => slice[0] as i8 as f64,
        (PcdType::I, 2) => i16::from_le_bytes([slice[0], slice[1]]) as f64,
        (PcdType::I, 4) => i32::from_le_bytes([slice[0], slice[1], slice[2], slice[3]]) as f64,
        (PcdType::I, 8) => i64::from_le_bytes([
            slice[0], slice[1], slice[2], slice[3], slice[4], slice[5], slice[6], slice[7],
        ]) as f64,
        _ => {
            return Err(err_corrupt(format!(
                "pcd field has unsupported TYPE/SIZE ({ty:?}, {size})"
            )))
        }
    };
    if !value.is_finite() {
        return Err(err_corrupt("pcd value is not finite"));
    }
    Ok(value)
}

fn scalar_from_ascii(token: &str, ty: PcdType, size: usize) -> CadResult<f64> {
    let value = token
        .parse::<f64>()
        .map_err(|_| err_corrupt(format!("invalid pcd ascii number '{token}'")))?;
    if !value.is_finite() {
        return Err(err_corrupt(format!(
            "pcd ascii value '{token}' is not finite"
        )));
    }
    if ty == PcdType::F && size == 4 {
        Ok(value as f32 as f64)
    } else {
        Ok(value)
    }
}

fn packed_from_ascii(token: &str, ty: PcdType, size: usize) -> CadResult<u32> {
    match (ty, size) {
        (PcdType::F, 4) => {
            let value = token
                .parse::<f32>()
                .map_err(|_| err_corrupt(format!("invalid pcd rgb value '{token}'")))?;
            if !value.is_finite() {
                return Err(err_corrupt("pcd rgb value is not finite"));
            }
            Ok(value.to_bits())
        }
        _ => {
            if let Ok(unsigned) = token.parse::<u64>() {
                Ok(unsigned as u32)
            } else if let Ok(signed) = token.parse::<i64>() {
                Ok(signed as u32)
            } else {
                let value = token
                    .parse::<f64>()
                    .map_err(|_| err_corrupt(format!("invalid pcd rgb value '{token}'")))?;
                if !value.is_finite() {
                    return Err(err_corrupt("pcd rgb value is not finite"));
                }
                Ok(value as u32)
            }
        }
    }
}

fn packed_from_binary(slice: &[u8], size: usize) -> CadResult<u32> {
    if slice.len() < size {
        return Err(err_corrupt("pcd binary rgb field truncated"));
    }
    let packed = match size {
        1 => slice[0] as u32,
        2 => u16::from_le_bytes([slice[0], slice[1]]) as u32,
        4 => u32::from_le_bytes([slice[0], slice[1], slice[2], slice[3]]),
        8 => {
            let value = u64::from_le_bytes([
                slice[0], slice[1], slice[2], slice[3], slice[4], slice[5], slice[6], slice[7],
            ]);
            value as u32
        }
        _ => return Err(err_corrupt("pcd rgb field has unsupported SIZE")),
    };
    Ok(packed)
}

fn unpack_rgb(packed: u32) -> [u8; 3] {
    [
        ((packed >> 16) & 0xff) as u8,
        ((packed >> 8) & 0xff) as u8,
        (packed & 0xff) as u8,
    ]
}

pub(super) fn decode_pcd(bytes: &[u8]) -> CadResult<DecodedPointCloud> {
    let header = parse_header(bytes)?;
    let mut builder = PointCloudBuilder::new(PointCloudFormat::Pcd, Some(header.points))?;
    builder.note(format!(
        "pcd {} with {} fields",
        match header.mode {
            DataMode::Ascii => "ascii",
            DataMode::Binary => "binary",
        },
        header.fields.len()
    ));
    if header.points == 0 {
        return builder.finish();
    }
    let data = bytes
        .get(header.data_start..)
        .ok_or_else(|| err_corrupt("pcd data offset past end of file"))?;
    match header.mode {
        DataMode::Ascii => {
            let text = std::str::from_utf8(data)
                .map_err(|_| err_corrupt("pcd ascii body is not valid UTF-8"))?;
            let mut rows = 0usize;
            for (line_no, raw_line) in text.lines().enumerate() {
                let line = raw_line.split('#').next().unwrap_or("").trim();
                if line.is_empty() {
                    continue;
                }
                if rows >= header.points {
                    return Err(err_corrupt(format!(
                        "pcd ascii has more rows than header POINTS {}",
                        header.points
                    )));
                }
                let tokens: Vec<&str> = line.split_ascii_whitespace().collect();
                if tokens.len() < header.total_columns {
                    return Err(err_corrupt(format!(
                        "pcd ascii line {} has {} columns, expected {}",
                        line_no + 1,
                        tokens.len(),
                        header.total_columns
                    )));
                }
                let token_for = |index: usize| -> CadResult<&str> {
                    let field = &header.fields[index];
                    tokens.get(field.column_offset).copied().ok_or_else(|| {
                        err_corrupt(format!("pcd ascii line {} is truncated", line_no + 1))
                    })
                };
                let scalar_for = |index: usize| -> CadResult<f64> {
                    let field = &header.fields[index];
                    scalar_from_ascii(token_for(index)?, field.ty, field.size)
                };
                let x = scalar_for(header.x)?;
                let y = scalar_for(header.y)?;
                let z = scalar_for(header.z)?;
                let color = if let Some(index) = header.rgb {
                    let field = &header.fields[index];
                    let packed = packed_from_ascii(token_for(index)?, field.ty, field.size)?;
                    Some(unpack_rgb(packed))
                } else if let Some(index) = header.intensity {
                    let field = &header.fields[index];
                    let value = scalar_for(index)?;
                    let gray = pcd_scalar_to_u8(value, field.ty, field.size);
                    Some([gray, gray, gray])
                } else {
                    None
                };
                builder.push(Point3 { x, y, z }, color)?;
                rows += 1;
            }
            if rows < header.points {
                return Err(err_corrupt(format!(
                    "pcd ascii is truncated: header POINTS {}, found {rows} rows",
                    header.points
                )));
            }
        }
        DataMode::Binary => {
            if header.stride == 0 {
                return Err(err_corrupt("pcd binary point stride is zero"));
            }
            let expected = header
                .points
                .checked_mul(header.stride)
                .ok_or_else(|| err_corrupt("pcd binary payload size overflow"))?;
            if data.len() < expected {
                return Err(err_corrupt(format!(
                    "pcd binary payload truncated: need {expected} bytes, have {}",
                    data.len()
                )));
            }
            for index in 0..header.points {
                let start = index * header.stride;
                let record = &data[start..start + header.stride];
                let scalar_for = |field_index: usize| -> CadResult<f64> {
                    let field = &header.fields[field_index];
                    scalar_from_binary(
                        &record[field.byte_offset..field.byte_offset + field.size],
                        field.ty,
                        field.size,
                    )
                };
                let x = scalar_for(header.x)?;
                let y = scalar_for(header.y)?;
                let z = scalar_for(header.z)?;
                let color = if let Some(field_index) = header.rgb {
                    let field = &header.fields[field_index];
                    let bytes_len = field.size.saturating_mul(field.count);
                    let slice_end = field.byte_offset.saturating_add(bytes_len);
                    let slice = record
                        .get(field.byte_offset..slice_end)
                        .ok_or_else(|| err_corrupt("pcd binary rgb field truncated"))?;
                    Some(unpack_rgb(packed_from_binary(slice, field.size)?))
                } else if let Some(field_index) = header.intensity {
                    let field = &header.fields[field_index];
                    let value = scalar_for(field_index)?;
                    let gray = pcd_scalar_to_u8(value, field.ty, field.size);
                    Some([gray, gray, gray])
                } else {
                    None
                };
                builder.push(Point3 { x, y, z }, color)?;
            }
        }
    }
    builder.finish()
}
