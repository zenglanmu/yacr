//! ASPRS LAS 1.0–1.4 point-data decoding (uncompressed record formats 0–10).

use super::*;

fn u16_at(bytes: &[u8], offset: usize) -> CadResult<u16> {
    let slice = bytes
        .get(offset..offset + 2)
        .ok_or_else(|| err_corrupt("las header truncated"))?;
    Ok(u16::from_le_bytes([slice[0], slice[1]]))
}

fn u32_at(bytes: &[u8], offset: usize) -> CadResult<u32> {
    let slice = bytes
        .get(offset..offset + 4)
        .ok_or_else(|| err_corrupt("las header truncated"))?;
    Ok(u32::from_le_bytes([slice[0], slice[1], slice[2], slice[3]]))
}

fn u64_at(bytes: &[u8], offset: usize) -> CadResult<u64> {
    let slice = bytes
        .get(offset..offset + 8)
        .ok_or_else(|| err_corrupt("las header truncated"))?;
    Ok(u64::from_le_bytes([
        slice[0], slice[1], slice[2], slice[3], slice[4], slice[5], slice[6], slice[7],
    ]))
}

fn f64_at(bytes: &[u8], offset: usize) -> CadResult<f64> {
    let slice = bytes
        .get(offset..offset + 8)
        .ok_or_else(|| err_corrupt("las header truncated"))?;
    Ok(f64::from_le_bytes([
        slice[0], slice[1], slice[2], slice[3], slice[4], slice[5], slice[6], slice[7],
    ]))
}

fn i32_at(bytes: &[u8], offset: usize) -> CadResult<i32> {
    let slice = bytes
        .get(offset..offset + 4)
        .ok_or_else(|| err_corrupt("las header truncated"))?;
    Ok(i32::from_le_bytes([slice[0], slice[1], slice[2], slice[3]]))
}

/// Minimum point-record length for each record format 0–10.
fn min_record_length(format: u8) -> Option<usize> {
    match format {
        0 => Some(20),
        1 => Some(28),
        2 => Some(26),
        3 => Some(34),
        4 => Some(57),
        5 => Some(63),
        6 => Some(30),
        7 => Some(36),
        8 => Some(38),
        9 => Some(59),
        10 => Some(67),
        _ => None,
    }
}

/// Byte offset of the 3×u16 RGB triple within the point record.
fn rgb_offset(format: u8) -> Option<usize> {
    match format {
        2 => Some(20),
        3 | 5 => Some(28),
        7 | 8 | 10 => Some(30),
        _ => None,
    }
}

fn scale_u16(raw: u16) -> u8 {
    if raw == 0 {
        0
    } else if raw == u16::MAX {
        255
    } else {
        ((raw as f64 / u16::MAX as f64) * 255.0).round() as u8
    }
}

pub(super) fn decode_las(bytes: &[u8]) -> CadResult<DecodedPointCloud> {
    if !bytes.starts_with(b"LASF") {
        return Err(err_corrupt("las magic 'LASF' not found"));
    }
    if bytes.len() < 227 {
        return Err(err_corrupt(format!(
            "las header truncated ({} bytes, need 227)",
            bytes.len()
        )));
    }
    let version_major = bytes[24];
    let version_minor = bytes[25];
    if version_major != 1 || version_minor > 4 {
        return Err(err_unsupported_format(format!(
            "las version {version_major}.{version_minor} is not 1.0-1.4"
        )));
    }
    let global_encoding = u16_at(bytes, 6)?;
    let header_size = u16_at(bytes, 94)? as usize;
    if header_size < 227 {
        return Err(err_corrupt(format!(
            "las header size {header_size} is smaller than 227"
        )));
    }
    if header_size > bytes.len() {
        return Err(err_corrupt(format!(
            "las header truncated (declared {header_size} bytes, have {})",
            bytes.len()
        )));
    }
    let point_offset = u32_at(bytes, 96)? as usize;
    let raw_format = bytes[104];
    // LAZ sets the high bit of the point data record format byte; the global
    // encoding bit 0 is also treated as a declared compression flag here.
    if raw_format & 0x80 != 0 || global_encoding & 0x0001 != 0 {
        return Err(err_unsupported_compression(
            "compressed LAZ point records are not supported",
        ));
    }
    let format = raw_format;
    if format > 10 {
        return Err(err_unsupported_format(format!(
            "las point format {format} is not supported"
        )));
    }
    let record_length = u16_at(bytes, 105)? as usize;
    let min_len = min_record_length(format).unwrap_or(usize::MAX);
    if record_length < min_len {
        return Err(err_corrupt(format!(
            "las point record length {record_length} is smaller than {min_len} for format {format}"
        )));
    }
    let legacy_count = u32_at(bytes, 107)? as u64;
    let count = if version_minor >= 4 && header_size >= 375 {
        let extended = u64_at(bytes, 247)?;
        if extended > 0 {
            extended
        } else {
            legacy_count
        }
    } else {
        legacy_count
    };
    if count > POINT_CLOUD_MAX_POINTS as u64 {
        return Err(err_limit(format!(
            "las header declares {count} points, limit is {POINT_CLOUD_MAX_POINTS}"
        )));
    }
    let count = count as usize;

    let x_scale = f64_at(bytes, 131)?;
    let y_scale = f64_at(bytes, 139)?;
    let z_scale = f64_at(bytes, 147)?;
    let x_offset = f64_at(bytes, 155)?;
    let y_offset = f64_at(bytes, 163)?;
    let z_offset = f64_at(bytes, 171)?;
    if ![x_scale, y_scale, z_scale, x_offset, y_offset, z_offset]
        .iter()
        .all(|value| value.is_finite())
    {
        return Err(err_corrupt("las scale/offset is not finite"));
    }

    let mut builder = PointCloudBuilder::new(PointCloudFormat::Las, Some(count))?;
    builder.note(format!("las version {version_major}.{version_minor}"));
    builder.note(format!("las point format {format}"));
    if count == 0 {
        return builder.finish();
    }
    if point_offset > bytes.len() {
        return Err(err_corrupt(format!(
            "las point data offset {point_offset} is past end of file ({})",
            bytes.len()
        )));
    }
    let payload_len = count
        .checked_mul(record_length)
        .ok_or_else(|| err_corrupt("las point data size overflow"))?;
    let end = point_offset
        .checked_add(payload_len)
        .ok_or_else(|| err_corrupt("las point data end overflow"))?;
    if end > bytes.len() {
        return Err(err_corrupt(format!(
            "las point data truncated: need {end} bytes, have {}",
            bytes.len()
        )));
    }
    let rgb_at = rgb_offset(format);
    for index in 0..count {
        let start = point_offset + index * record_length;
        let record = &bytes[start..start + record_length];
        let x = i32_at(record, 0)? as f64 * x_scale + x_offset;
        let y = i32_at(record, 4)? as f64 * y_scale + y_offset;
        let z = i32_at(record, 8)? as f64 * z_scale + z_offset;
        let intensity = u16::from_le_bytes([record[12], record[13]]);
        let color = match rgb_at {
            Some(offset) => {
                let red = u16::from_le_bytes([record[offset], record[offset + 1]]);
                let green = u16::from_le_bytes([record[offset + 2], record[offset + 3]]);
                let blue = u16::from_le_bytes([record[offset + 4], record[offset + 5]]);
                [scale_u16(red), scale_u16(green), scale_u16(blue)]
            }
            None => {
                let gray = scale_u16(intensity);
                [gray, gray, gray]
            }
        };
        builder.push(Point3 { x, y, z }, Some(color))?;
    }
    builder.note("las classification and return fields ignored for geometry");
    builder.finish()
}
