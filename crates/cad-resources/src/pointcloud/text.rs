//! Text point-cloud decoding: XYZ/ASC, CSV, PTS and PTX.

use super::*;

#[derive(Debug, Clone, Copy)]
struct Num {
    value: f64,
    float_syntax: bool,
}

fn parse_num(token: &str) -> Option<Num> {
    let value = token.parse::<f64>().ok()?;
    let float_syntax = token.contains(['.', 'e', 'E']);
    Some(Num {
        value,
        float_syntax,
    })
}

fn parse_tokens(line: &str, delimiter: Option<char>) -> CadResult<Vec<Num>> {
    let raw: Vec<&str> = match delimiter {
        Some(delimiter) => line.split(delimiter).map(str::trim).collect(),
        None => line.split_ascii_whitespace().collect(),
    };
    let mut tokens = Vec::with_capacity(raw.len());
    for token in raw {
        if token.is_empty() {
            continue;
        }
        let parsed = parse_num(token)
            .ok_or_else(|| err_corrupt(format!("invalid point-cloud number '{token}'")))?;
        tokens.push(parsed);
    }
    Ok(tokens)
}

fn numeric_values(line: &str, delimiter: Option<char>) -> Option<Vec<f64>> {
    let raw: Vec<&str> = match delimiter {
        Some(delimiter) => line.split(delimiter).map(str::trim).collect(),
        None => line.split_ascii_whitespace().collect(),
    };
    let mut values = Vec::new();
    for token in raw {
        if token.is_empty() {
            continue;
        }
        let parsed = parse_num(token)?;
        if !parsed.value.is_finite() {
            return None;
        }
        values.push(parsed.value);
    }
    Some(values)
}

fn looks_like_header(fields: &[&str]) -> bool {
    if fields.len() < 3 {
        return false;
    }
    let clean: Vec<String> = fields
        .iter()
        .take(3)
        .map(|field| {
            field
                .trim()
                .trim_matches('"')
                .trim_matches('\'')
                .to_ascii_lowercase()
        })
        .collect();
    clean[0] == "x" && clean[1] == "y" && clean[2] == "z"
}

/// Meaningful text lines: valid UTF-8, BOM stripped, comments and blank lines
/// removed. Line numbers are kept for error messages.
fn text_lines(bytes: &[u8]) -> CadResult<Vec<(usize, &str)>> {
    let text = std::str::from_utf8(bytes)
        .map_err(|_| err_corrupt("point-cloud text is not valid UTF-8"))?;
    let text = text.strip_prefix('\u{feff}').unwrap_or(text);
    let mut lines = Vec::new();
    for (index, raw) in text.lines().enumerate() {
        let line = raw.split('#').next().unwrap_or("").trim();
        if !line.is_empty() {
            lines.push((index + 1, line));
        }
    }
    Ok(lines)
}

pub(super) fn detect_text(bytes: &[u8]) -> Option<PointCloudFormat> {
    let text = std::str::from_utf8(bytes).ok()?;
    let text = text.strip_prefix('\u{feff}').unwrap_or(text);
    let lines: Vec<&str> = text
        .lines()
        .map(|line| line.split('#').next().unwrap_or("").trim())
        .filter(|line| !line.is_empty())
        .collect();
    if lines.is_empty() {
        return None;
    }
    let first = lines[0];
    let first_ws: Vec<&str> = first.split_ascii_whitespace().collect();

    // Leading integer count: PTX (matrix follows) or PTS (points follow).
    if first_ws.len() == 1 && first_ws[0].parse::<usize>().is_ok() {
        if lines.len() >= 5 {
            let matrix_rows: Vec<Vec<f64>> = (1..=4)
                .map(|row| numeric_values(lines[row], None))
                .collect::<Option<Vec<_>>>()?;
            let matrix_ok = matrix_rows.iter().all(|row| row.len() == 4);
            if matrix_ok {
                let last_row = &matrix_rows[3];
                let bottom_row_ok = last_row[..3].iter().all(|value| value.abs() <= 1e-9)
                    && (last_row[3] - 1.0).abs() <= 1e-9;
                if bottom_row_ok {
                    return Some(PointCloudFormat::Ptx);
                }
            }
        }
        if lines.len() >= 2 {
            if let Some(values) = numeric_values(lines[1], None) {
                if values.len() >= 3 {
                    return Some(PointCloudFormat::Pts);
                }
            }
        }
        return None;
    }

    // Delimited rows (CSV). A header row `x,y,z` is also claimed as CSV.
    if first.contains(',') || first.contains(';') {
        let delimiter = if first.contains(';') { ';' } else { ',' };
        let fields: Vec<&str> = first
            .split(delimiter)
            .map(str::trim)
            .filter(|field| !field.is_empty())
            .collect();
        if fields.len() >= 3 {
            let all_numeric = fields
                .iter()
                .all(|field| parse_num(field).is_some_and(|num| num.value.is_finite()));
            if all_numeric || looks_like_header(&fields) {
                return Some(PointCloudFormat::Csv);
            }
        }
    }

    if first_ws.len() >= 3 {
        let numeric_prefix = first_ws
            .iter()
            .take(3)
            .all(|token| parse_num(token).is_some_and(|num| num.value.is_finite()));
        if numeric_prefix {
            if first_ws.len() == 7 {
                return Some(PointCloudFormat::Pts);
            }
            return Some(PointCloudFormat::Xyz);
        }
    }
    None
}

fn rgb_from_nums(nums: &[Num]) -> CadResult<[u8; 3]> {
    for num in nums {
        if !num.value.is_finite() {
            return Err(err_corrupt("non-finite colour component"));
        }
    }
    let unit_range = nums.iter().all(|num| (0.0..=1.0).contains(&num.value))
        && nums.iter().any(|num| num.float_syntax);
    let scale = if unit_range { 255.0 } else { 1.0 };
    let mut rgb = [0u8; 3];
    for (slot, num) in rgb.iter_mut().zip(nums.iter()) {
        *slot = (num.value * scale).round().clamp(0.0, 255.0) as u8;
    }
    Ok(rgb)
}

fn intensity_to_u8(num: Num) -> CadResult<u8> {
    if !num.value.is_finite() {
        return Err(err_corrupt("non-finite intensity"));
    }
    let value = num.value;
    let gray = if num.float_syntax && (0.0..=1.0).contains(&value) {
        (value * 255.0).round()
    } else if value <= 255.0 {
        value.round()
    } else {
        (value.clamp(0.0, 65535.0) / 65535.0 * 255.0).round()
    };
    Ok(gray.clamp(0.0, 255.0) as u8)
}

fn row_from_nums(nums: &[Num]) -> CadResult<(Point3, Option<[u8; 3]>)> {
    if !matches!(nums.len(), 3 | 4 | 6 | 7) {
        return Err(err_corrupt(format!(
            "unsupported point row column count {} (expected 3, 4, 6 or 7)",
            nums.len()
        )));
    }
    let point = Point3 {
        x: nums[0].value,
        y: nums[1].value,
        z: nums[2].value,
    };
    if !point.x.is_finite() || !point.y.is_finite() || !point.z.is_finite() {
        return Err(err_corrupt("non-finite coordinate"));
    }
    let color = match nums.len() {
        3 => None,
        4 => {
            let gray = intensity_to_u8(nums[3])?;
            Some([gray, gray, gray])
        }
        6 => Some(rgb_from_nums(&nums[3..6])?),
        7 => Some(rgb_from_nums(&nums[4..7])?),
        _ => unreachable!(),
    };
    Ok((point, color))
}

pub(super) fn decode_text(bytes: &[u8], format: PointCloudFormat) -> CadResult<DecodedPointCloud> {
    let lines = text_lines(bytes)?;
    if lines.is_empty() {
        return Err(err_empty(format!(
            "{} contains no point rows",
            format.label()
        )));
    }
    match format {
        PointCloudFormat::Ptx => decode_ptx(&lines),
        PointCloudFormat::Pts => decode_pts(&lines),
        PointCloudFormat::Xyz => decode_xyz(&lines),
        PointCloudFormat::Csv => decode_csv_lines(&lines),
        _ => Err(err_unsupported_format(format!(
            "{} is not a text point-cloud format",
            format.label()
        ))),
    }
}

fn decode_xyz(lines: &[(usize, &str)]) -> CadResult<DecodedPointCloud> {
    let mut builder = PointCloudBuilder::new(PointCloudFormat::Xyz, None)?;
    for &(line_no, line) in lines {
        let nums =
            parse_tokens(line, None).map_err(|e| err_corrupt(format!("line {line_no}: {e}")))?;
        let (point, color) =
            row_from_nums(&nums).map_err(|e| err_corrupt(format!("line {line_no}: {e}")))?;
        builder.push(point, color)?;
    }
    builder.finish()
}

fn decode_pts(lines: &[(usize, &str)]) -> CadResult<DecodedPointCloud> {
    let first_ws: Vec<&str> = lines[0].1.split_ascii_whitespace().collect();
    let (declared, start) = if first_ws.len() == 1 && first_ws[0].parse::<usize>().is_ok() {
        let count = first_ws[0]
            .parse::<usize>()
            .map_err(|_| err_corrupt("invalid pts point count"))?;
        if count > POINT_CLOUD_MAX_POINTS {
            return Err(err_limit(format!(
                "pts header declares {count} points, limit is {POINT_CLOUD_MAX_POINTS}"
            )));
        }
        (Some(count), 1usize)
    } else {
        (None, 0usize)
    };
    let mut builder = PointCloudBuilder::new(PointCloudFormat::Pts, declared)?;
    if let Some(count) = declared {
        builder.note(format!("pts leading point count {count}"));
    }
    let mut parsed = 0usize;
    for &(line_no, line) in &lines[start..] {
        if let Some(count) = declared {
            if parsed >= count {
                return Err(err_corrupt(format!(
                    "pts has more point rows than the declared count {count}"
                )));
            }
        }
        let nums =
            parse_tokens(line, None).map_err(|e| err_corrupt(format!("line {line_no}: {e}")))?;
        let (point, color) =
            row_from_nums(&nums).map_err(|e| err_corrupt(format!("line {line_no}: {e}")))?;
        builder.push(point, color)?;
        parsed += 1;
    }
    if let Some(count) = declared {
        if parsed != count {
            return Err(err_corrupt(format!(
                "pts is truncated: declared {count} points, found {parsed}"
            )));
        }
    }
    builder.finish()
}

fn decode_ptx(lines: &[(usize, &str)]) -> CadResult<DecodedPointCloud> {
    let first_ws: Vec<&str> = lines[0].1.split_ascii_whitespace().collect();
    if first_ws.len() != 1 {
        return Err(err_corrupt("ptx first line must be the point count"));
    }
    let count = first_ws[0]
        .parse::<usize>()
        .map_err(|_| err_corrupt(format!("invalid ptx point count '{}'", first_ws[0])))?;
    if count > POINT_CLOUD_MAX_POINTS {
        return Err(err_limit(format!(
            "ptx header declares {count} points, limit is {POINT_CLOUD_MAX_POINTS}"
        )));
    }
    if count == 0 {
        return Err(err_empty("ptx declares 0 points"));
    }
    if lines.len() < 5 {
        return Err(err_corrupt("ptx header is truncated before the 4x4 matrix"));
    }
    for &(line_no, line) in &lines[1..5] {
        let values = numeric_values(line, None)
            .ok_or_else(|| err_corrupt(format!("ptx matrix line {line_no} is invalid")))?;
        if values.len() != 4 {
            return Err(err_corrupt(format!(
                "ptx matrix line {line_no} has {} values, expected 4",
                values.len()
            )));
        }
    }
    let point_lines = &lines[5..];
    if point_lines.len() < count {
        return Err(err_corrupt(format!(
            "ptx is truncated: declared {count} points, found {}",
            point_lines.len()
        )));
    }
    if point_lines.len() > count {
        return Err(err_corrupt(format!(
            "ptx has more point rows than the declared count {count}"
        )));
    }
    let mut builder = PointCloudBuilder::new(PointCloudFormat::Ptx, Some(count))?;
    builder.note("ptx 4x4 transformation matrix skipped");
    for &(line_no, line) in point_lines {
        let nums =
            parse_tokens(line, None).map_err(|e| err_corrupt(format!("line {line_no}: {e}")))?;
        let (point, color) =
            row_from_nums(&nums).map_err(|e| err_corrupt(format!("line {line_no}: {e}")))?;
        builder.push(point, color)?;
    }
    builder.finish()
}

pub(super) fn decode_csv(bytes: &[u8]) -> CadResult<DecodedPointCloud> {
    let lines = text_lines(bytes)?;
    if lines.is_empty() {
        return Err(err_empty("csv contains no point rows"));
    }
    decode_csv_lines(&lines)
}

fn decode_csv_lines(lines: &[(usize, &str)]) -> CadResult<DecodedPointCloud> {
    let first = lines[0].1;
    let delimiter = if first.contains(';') {
        ';'
    } else if first.contains(',') {
        ','
    } else {
        return Err(err_corrupt(
            "csv line has neither a comma nor a semicolon delimiter",
        ));
    };
    let mut builder = PointCloudBuilder::new(PointCloudFormat::Csv, None)?;
    let mut skipped_header = false;
    for (index, &(line_no, line)) in lines.iter().enumerate() {
        let fields: Vec<&str> = line.split(delimiter).map(str::trim).collect();
        if index == 0 && !skipped_header && looks_like_header(&fields) {
            skipped_header = true;
            continue;
        }
        let nums = parse_tokens(line, Some(delimiter))
            .map_err(|e| err_corrupt(format!("line {line_no}: {e}")))?;
        let (point, color) =
            row_from_nums(&nums).map_err(|e| err_corrupt(format!("line {line_no}: {e}")))?;
        builder.push(point, color)?;
    }
    if skipped_header {
        builder.note("csv header row skipped");
    }
    builder.finish()
}
