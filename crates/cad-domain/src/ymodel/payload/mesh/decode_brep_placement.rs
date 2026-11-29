#![allow(unused_imports, unused_macros)]
use super::*;

pub(crate) fn decode_brep_placement(value: &Value) -> Result<BrepPlacement, PayloadError> {
    let mut reader = ObjectReader::new(value, "placement")?;
    let rows = decode_f64_matrix(&reader.take("matrix")?, 3, 3, "placement.matrix")?;
    let translation = reader.point3("translation")?;
    let scale = reader.f64("scale")?;
    reader.finish()?;
    let mut matrix = [[0.0f64; 3]; 3];
    for (row_index, row) in rows.iter().enumerate() {
        for (column, cell) in row.iter().enumerate() {
            matrix[row_index][column] = *cell;
        }
    }
    Ok(BrepPlacement {
        matrix,
        translation,
        scale,
    })
}
pub(crate) fn encode_brep_shell(shell: &BrepShell) -> Value {
    fields(vec![
        ("id", Value::from(shell.id)),
        (
            "faces",
            Value::Array(shell.faces.iter().map(encode_brep_face).collect()),
        ),
    ])
}
pub(crate) fn decode_brep_shell(value: &Value) -> Result<BrepShell, PayloadError> {
    let mut reader = ObjectReader::new(value, "shell")?;
    let id = reader.u32("id")?;
    let raw_faces = reader.take("faces")?;
    let faces = match &raw_faces {
        Value::Array(items) => items
            .iter()
            .map(decode_brep_face)
            .collect::<Result<_, _>>()?,
        _ => {
            return Err(PayloadError::new("shell.faces: expected an array"));
        }
    };
    reader.finish()?;
    Ok(BrepShell { id, faces })
}
pub(crate) fn encode_brep_face(face: &BrepFace) -> Value {
    let mut map = Map::new();
    map.insert("id".to_string(), Value::from(face.id));
    map.insert("surface".to_string(), encode_brep_surface(&face.surface));
    map.insert("reversed".to_string(), Value::Bool(face.reversed));
    map.insert(
        "loops".to_string(),
        Value::Array(face.loops.iter().map(encode_brep_loop).collect()),
    );
    map.insert(
        "domain".to_string(),
        face.domain.map_or(Value::Null, |domain| {
            Value::Array(vec![
                json::encode_f64x2(domain[0]),
                json::encode_f64x2(domain[1]),
            ])
        }),
    );
    map.insert(
        "tolerance".to_string(),
        json::encode_opt_f64(face.tolerance),
    );
    Value::Object(map)
}
pub(crate) fn decode_brep_face(value: &Value) -> Result<BrepFace, PayloadError> {
    let mut reader = ObjectReader::new(value, "face")?;
    let id = reader.u32("id")?;
    let surface = decode_brep_surface(&reader.take("surface")?)?;
    let reversed = reader.bool("reversed")?;
    let raw_loops = reader.take("loops")?;
    let loops = match &raw_loops {
        Value::Array(items) => items
            .iter()
            .map(decode_brep_loop)
            .collect::<Result<_, _>>()?,
        _ => {
            return Err(PayloadError::new("face.loops: expected an array"));
        }
    };
    let domain = match reader.take("domain")? {
        Value::Null => None,
        value => {
            let Value::Array(bounds) = &value else {
                return Err(PayloadError::new(
                    "face.domain: expected null or two parameter pairs",
                ));
            };
            if bounds.len() != 2 {
                return Err(PayloadError::new(
                    "face.domain: expected null or two parameter pairs",
                ));
            }
            Some([
                json::decode_f64x2(&bounds[0]).map_err(PayloadError::from)?,
                json::decode_f64x2(&bounds[1]).map_err(PayloadError::from)?,
            ])
        }
    };
    let tolerance = reader.opt_f64("tolerance")?;
    reader.finish()?;
    Ok(BrepFace {
        id,
        surface,
        reversed,
        loops,
        domain,
        tolerance,
    })
}
pub(crate) fn encode_brep_loop(loop_: &BrepLoop) -> Value {
    fields(vec![(
        "edges",
        Value::Array(loop_.edges.iter().map(encode_brep_curve).collect()),
    )])
}
pub(crate) fn decode_brep_loop(value: &Value) -> Result<BrepLoop, PayloadError> {
    let mut reader = ObjectReader::new(value, "loop")?;
    let raw_edges = reader.take("edges")?;
    let edges = match &raw_edges {
        Value::Array(items) => items
            .iter()
            .map(decode_brep_curve)
            .collect::<Result<_, _>>()?,
        _ => {
            return Err(PayloadError::new("loop.edges: expected an array"));
        }
    };
    reader.finish()?;
    Ok(BrepLoop { edges })
}
pub(crate) fn encode_brep_surface(surface: &BrepSurface) -> Value {
    match surface {
        BrepSurface::Plane {
            origin,
            normal,
            u_dir,
        } => fields(vec![
            ("kind", Value::String("plane".to_string())),
            ("origin", json::encode_point3(*origin)),
            ("normal", json::encode_point3(*normal)),
            ("u_dir", json::encode_point3(*u_dir)),
        ]),
        BrepSurface::Sphere {
            center,
            radius,
            u_dir,
            pole,
        } => fields(vec![
            ("kind", Value::String("sphere".to_string())),
            ("center", json::encode_point3(*center)),
            ("radius", json::encode_f64(*radius)),
            ("u_dir", json::encode_point3(*u_dir)),
            ("pole", json::encode_point3(*pole)),
        ]),
        BrepSurface::Torus {
            center,
            normal,
            major_radius,
            minor_radius,
            u_dir,
        } => fields(vec![
            ("kind", Value::String("torus".to_string())),
            ("center", json::encode_point3(*center)),
            ("normal", json::encode_point3(*normal)),
            ("major_radius", json::encode_f64(*major_radius)),
            ("minor_radius", json::encode_f64(*minor_radius)),
            ("u_dir", json::encode_point3(*u_dir)),
        ]),
        BrepSurface::Cylinder {
            origin,
            axis,
            ref_dir,
            radius,
        } => fields(vec![
            ("kind", Value::String("cylinder".to_string())),
            ("origin", json::encode_point3(*origin)),
            ("axis", json::encode_point3(*axis)),
            ("ref_dir", json::encode_point3(*ref_dir)),
            ("radius", json::encode_f64(*radius)),
        ]),
        BrepSurface::Cone {
            origin,
            axis,
            ref_dir,
            radius,
            sin_half_angle,
            cos_half_angle,
        } => fields(vec![
            ("kind", Value::String("cone".to_string())),
            ("origin", json::encode_point3(*origin)),
            ("axis", json::encode_point3(*axis)),
            ("ref_dir", json::encode_point3(*ref_dir)),
            ("radius", json::encode_f64(*radius)),
            ("sin_half_angle", json::encode_f64(*sin_half_angle)),
            ("cos_half_angle", json::encode_f64(*cos_half_angle)),
        ]),
        BrepSurface::Nurbs {
            u_knots,
            v_knots,
            points,
        } => fields(vec![
            ("kind", Value::String("nurbs".to_string())),
            ("u_knots", super::super::basic::encode_vec_f64(u_knots)),
            ("v_knots", super::super::basic::encode_vec_f64(v_knots)),
            (
                "points",
                Value::Array(
                    points
                        .iter()
                        .map(|row| {
                            Value::Array(
                                row.iter()
                                    .map(|point| {
                                        Value::Array(
                                            point
                                                .iter()
                                                .map(|value| json::encode_f64(*value))
                                                .collect(),
                                        )
                                    })
                                    .collect(),
                            )
                        })
                        .collect(),
                ),
            ),
        ]),
        BrepSurface::Unsupported { type_key } => fields(vec![
            ("kind", Value::String("unsupported".to_string())),
            ("type_key", Value::String(type_key.clone())),
        ]),
    }
}
pub(crate) fn decode_brep_surface(value: &Value) -> Result<BrepSurface, PayloadError> {
    let mut reader = ObjectReader::new(value, "surface")?;
    let kind = reader.string("kind")?;
    let surface = match kind.as_str() {
        "plane" => BrepSurface::Plane {
            origin: reader.point3("origin")?,
            normal: reader.point3("normal")?,
            u_dir: reader.point3("u_dir")?,
        },
        "sphere" => BrepSurface::Sphere {
            center: reader.point3("center")?,
            radius: reader.f64("radius")?,
            u_dir: reader.point3("u_dir")?,
            pole: reader.point3("pole")?,
        },
        "torus" => BrepSurface::Torus {
            center: reader.point3("center")?,
            normal: reader.point3("normal")?,
            major_radius: reader.f64("major_radius")?,
            minor_radius: reader.f64("minor_radius")?,
            u_dir: reader.point3("u_dir")?,
        },
        "cylinder" => BrepSurface::Cylinder {
            origin: reader.point3("origin")?,
            axis: reader.point3("axis")?,
            ref_dir: reader.point3("ref_dir")?,
            radius: reader.f64("radius")?,
        },
        "cone" => BrepSurface::Cone {
            origin: reader.point3("origin")?,
            axis: reader.point3("axis")?,
            ref_dir: reader.point3("ref_dir")?,
            radius: reader.f64("radius")?,
            sin_half_angle: reader.f64("sin_half_angle")?,
            cos_half_angle: reader.f64("cos_half_angle")?,
        },
        "nurbs" => {
            let u_knots = reader.vec_f64("u_knots")?;
            let v_knots = reader.vec_f64("v_knots")?;
            let raw_points = reader.take("points")?;
            let Value::Array(rows) = &raw_points else {
                return Err(PayloadError::new("surface.points: expected an array"));
            };
            let mut points = Vec::with_capacity(rows.len());
            for row in rows {
                let Value::Array(cells) = row else {
                    return Err(PayloadError::new(
                        "surface.points: expected rows of four-number arrays",
                    ));
                };
                let mut cells_out = Vec::with_capacity(cells.len());
                for cell in cells {
                    let Value::Array(values) = cell else {
                        return Err(PayloadError::new(
                            "surface.points: expected a four-number array",
                        ));
                    };
                    if values.len() != 4 {
                        return Err(PayloadError::new(
                            "surface.points: expected a four-number array",
                        ));
                    }
                    cells_out.push([
                        json::decode_f64(&values[0]).map_err(PayloadError::from)?,
                        json::decode_f64(&values[1]).map_err(PayloadError::from)?,
                        json::decode_f64(&values[2]).map_err(PayloadError::from)?,
                        json::decode_f64(&values[3]).map_err(PayloadError::from)?,
                    ]);
                }
                points.push(cells_out);
            }
            BrepSurface::Nurbs {
                u_knots,
                v_knots,
                points,
            }
        }
        "unsupported" => BrepSurface::Unsupported {
            type_key: reader.string("type_key")?,
        },
        other => {
            return Err(PayloadError::new(format!(
                "surface.kind: unknown surface {other:?}"
            )));
        }
    };
    reader.finish()?;
    Ok(surface)
}
pub(crate) fn encode_brep_curve(curve: &BrepCurve) -> Value {
    match curve {
        BrepCurve::Line { start, end } => fields(vec![
            ("kind", Value::String("line".to_string())),
            ("start", json::encode_point3(*start)),
            ("end", json::encode_point3(*end)),
        ]),
        BrepCurve::Circle {
            center,
            normal,
            u_dir,
            radius,
        } => fields(vec![
            ("kind", Value::String("circle".to_string())),
            ("center", json::encode_point3(*center)),
            ("normal", json::encode_point3(*normal)),
            ("u_dir", json::encode_point3(*u_dir)),
            ("radius", json::encode_f64(*radius)),
        ]),
        BrepCurve::Arc {
            center,
            normal,
            u_dir,
            radius,
            start,
            end,
        } => fields(vec![
            ("kind", Value::String("arc".to_string())),
            ("center", json::encode_point3(*center)),
            ("normal", json::encode_point3(*normal)),
            ("u_dir", json::encode_point3(*u_dir)),
            ("radius", json::encode_f64(*radius)),
            ("start", json::encode_point3(*start)),
            ("end", json::encode_point3(*end)),
        ]),
        BrepCurve::Unsupported { type_key } => fields(vec![
            ("kind", Value::String("unsupported".to_string())),
            ("type_key", Value::String(type_key.clone())),
        ]),
    }
}
pub(crate) fn decode_brep_curve(value: &Value) -> Result<BrepCurve, PayloadError> {
    let mut reader = ObjectReader::new(value, "curve")?;
    let kind = reader.string("kind")?;
    let curve = match kind.as_str() {
        "line" => BrepCurve::Line {
            start: reader.point3("start")?,
            end: reader.point3("end")?,
        },
        "circle" => BrepCurve::Circle {
            center: reader.point3("center")?,
            normal: reader.point3("normal")?,
            u_dir: reader.point3("u_dir")?,
            radius: reader.f64("radius")?,
        },
        "arc" => BrepCurve::Arc {
            center: reader.point3("center")?,
            normal: reader.point3("normal")?,
            u_dir: reader.point3("u_dir")?,
            radius: reader.f64("radius")?,
            start: reader.point3("start")?,
            end: reader.point3("end")?,
        },
        "unsupported" => BrepCurve::Unsupported {
            type_key: reader.string("type_key")?,
        },
        other => {
            return Err(PayloadError::new(format!(
                "curve.kind: unknown curve {other:?}"
            )));
        }
    };
    reader.finish()?;
    Ok(curve)
}
