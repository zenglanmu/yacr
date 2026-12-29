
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
