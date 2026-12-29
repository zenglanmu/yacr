
pub(super) fn decode_ply(bytes: &[u8]) -> CadResult<DecodedPointCloud> {
    if !bytes.starts_with(b"ply") {
        return Err(err_corrupt("ply magic not found"));
    }
    let header = parse_header(bytes)?;
    let body = bytes
        .get(header.body_start..)
        .ok_or_else(|| err_corrupt("ply body offset past end of file"))?;
    let mut binary = match header.format {
        PlyFormat::BinaryLittle => Some(BinaryCursor {
            bytes: body,
            pos: 0,
            little: true,
        }),
        PlyFormat::BinaryBig => Some(BinaryCursor {
            bytes: body,
            pos: 0,
            little: false,
        }),
        PlyFormat::Ascii => None,
    };
    let mut ascii = if header.format == PlyFormat::Ascii {
        let text = std::str::from_utf8(body)
            .map_err(|_| err_corrupt("ply ascii body is not valid UTF-8"))?;
        Some(AsciiCursor { text, pos: 0 })
    } else {
        None
    };

    let mut builder: Option<PointCloudBuilder> = None;
    let mut ignored_faces = false;
    for element in &header.elements {
        let is_vertex = element.name.eq_ignore_ascii_case("vertex");
        if is_vertex {
            if builder.is_some() {
                return Err(err_corrupt("ply header has more than one vertex element"));
            }
            if element.count > POINT_CLOUD_MAX_POINTS {
                return Err(err_limit(format!(
                    "ply vertex element declares {} points, limit is {POINT_CLOUD_MAX_POINTS}",
                    element.count
                )));
            }
            let names: Vec<String> = element
                .properties
                .iter()
                .map(|p| p.name.to_ascii_lowercase())
                .collect();
            let has_xyz = ["x", "y", "z"]
                .iter()
                .all(|axis| names.iter().any(|name| name == axis));
            if !has_xyz {
                return Err(err_corrupt(
                    "ply vertex element is missing x/y/z properties",
                ));
            }
            builder = Some(PointCloudBuilder::new(
                PointCloudFormat::Ply,
                Some(element.count),
            )?);
        } else if element.count > 0 && element.name.eq_ignore_ascii_case("face") {
            ignored_faces = true;
        }

        for _ in 0..element.count {
            if is_vertex {
                let mut xyz = [None; 3];
                let mut rgb = [None; 3];
                let mut rgb_seen = [false; 3];
                let mut intensity: Option<(f64, PlyType)> = None;
                for property in &element.properties {
                    let name = property.name.to_ascii_lowercase();
                    match &property.kind {
                        PropertyKind::Scalar(ty) => {
                            let value = if let Some(cursor) = binary.as_mut() {
                                cursor.read(*ty)?
                            } else if let Some(cursor) = ascii.as_mut() {
                                cursor.next_f64()?
                            } else {
                                unreachable!()
                            };
                            match name.as_str() {
                                "x" => xyz[0] = Some(value),
                                "y" => xyz[1] = Some(value),
                                "z" => xyz[2] = Some(value),
                                "red" | "r" => {
                                    rgb[0] = Some(ply_color_component(value, *ty));
                                    rgb_seen[0] = true;
                                }
                                "green" | "g" => {
                                    rgb[1] = Some(ply_color_component(value, *ty));
                                    rgb_seen[1] = true;
                                }
                                "blue" | "b" => {
                                    rgb[2] = Some(ply_color_component(value, *ty));
                                    rgb_seen[2] = true;
                                }
                                "intensity" | "scalar"
                                    if intensity.is_none() || name == "intensity" =>
                                {
                                    intensity = Some((value, *ty));
                                }
                                _ => {}
                            }
                        }
                        PropertyKind::List { count, item } => {
                            let owner_count = if let Some(cursor) = binary.as_mut() {
                                cursor.read(*count)?
                            } else if let Some(cursor) = ascii.as_mut() {
                                cursor.next_f64()?
                            } else {
                                unreachable!()
                            };
                            if !owner_count.is_finite() || owner_count < 0.0 {
                                return Err(err_corrupt("ply list count is invalid"));
                            }
                            let list_len = owner_count as usize;
                            if list_len > body.len() {
                                return Err(err_corrupt("ply list length exceeds body size"));
                            }
                            for _ in 0..list_len {
                                if let Some(cursor) = binary.as_mut() {
                                    cursor.read(*item)?;
                                } else if let Some(cursor) = ascii.as_mut() {
                                    cursor.next_f64()?;
                                }
                            }
                        }
                    }
                }
                let x = xyz[0].ok_or_else(|| err_corrupt("ply vertex row missing x"))?;
                let y = xyz[1].ok_or_else(|| err_corrupt("ply vertex row missing y"))?;
                let z = xyz[2].ok_or_else(|| err_corrupt("ply vertex row missing z"))?;
                let has_rgb = rgb_seen[0] && rgb_seen[1] && rgb_seen[2];
                let color = if has_rgb {
                    Some([
                        rgb[0].unwrap_or(0),
                        rgb[1].unwrap_or(0),
                        rgb[2].unwrap_or(0),
                    ])
                } else if let Some((value, ty)) = intensity {
                    let gray = ply_scalar_to_u8(value, ty);
                    Some([gray, gray, gray])
                } else {
                    None
                };
                builder
                    .as_mut()
                    .ok_or_else(|| err_corrupt("ply vertex element missing"))?
                    .push(Point3 { x, y, z }, color)?;
            } else {
                // Skip non-vertex elements (faces, edges, ...) using the schema.
                for property in &element.properties {
                    match &property.kind {
                        PropertyKind::Scalar(ty) => {
                            if let Some(cursor) = binary.as_mut() {
                                cursor.skip(ty.size())?;
                            } else if let Some(cursor) = ascii.as_mut() {
                                cursor.next_f64()?;
                            }
                        }
                        PropertyKind::List { count, item } => {
                            let list_len = if let Some(cursor) = binary.as_mut() {
                                let raw = cursor.read(*count)?;
                                if !raw.is_finite() || raw < 0.0 {
                                    return Err(err_corrupt("ply list count is invalid"));
                                }
                                raw as usize
                            } else if let Some(cursor) = ascii.as_mut() {
                                let raw = cursor.next_f64()?;
                                if !raw.is_finite() || raw < 0.0 {
                                    return Err(err_corrupt("ply list count is invalid"));
                                }
                                raw as usize
                            } else {
                                0
                            };
                            if let Some(cursor) = binary.as_mut() {
                                let bytes_len = list_len
                                    .checked_mul(item.size())
                                    .ok_or_else(|| err_corrupt("ply list size overflow"))?;
                                cursor.skip(bytes_len)?;
                            } else if let Some(cursor) = ascii.as_mut() {
                                for _ in 0..list_len {
                                    cursor.next_f64()?;
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    let mut builder = builder.ok_or_else(|| err_corrupt("ply header has no vertex element"))?;
    if ignored_faces {
        builder.note("ply face element ignored for point-cloud decode");
    }
    builder.note(format!(
        "ply {}",
        match header.format {
            PlyFormat::Ascii => "ascii",
            PlyFormat::BinaryLittle => "binary_little_endian",
            PlyFormat::BinaryBig => "binary_big_endian",
        }
    ));
    builder.finish()
}
