#![allow(unused_imports, unused_macros)]
use super::*;

pub(crate) fn encode_mesh(mesh: &Mesh) -> Value {
    object(
        "cad:Mesh",
        vec![
            (
                "vertices",
                super::super::basic::encode_vec_point3(&mesh.vertices),
            ),
            (
                "triangles",
                Value::Array(
                    mesh.triangles
                        .iter()
                        .map(|triangle| {
                            Value::Array(triangle.iter().map(|index| Value::from(*index)).collect())
                        })
                        .collect(),
                ),
            ),
            (
                "normals",
                super::super::basic::encode_vec_point3(&mesh.normals),
            ),
            (
                "face_sources",
                Value::Array(
                    mesh.face_sources
                        .iter()
                        .map(|source| source.as_ref().map_or(Value::Null, encode_sub_element))
                        .collect(),
                ),
            ),
            (
                "colors",
                Value::Array(
                    mesh.colors
                        .iter()
                        .map(|color| {
                            Value::Array(color.iter().map(|byte| Value::from(*byte)).collect())
                        })
                        .collect(),
                ),
            ),
            // ADR-0038 D4: the two texture fields are written last. A writer of
            // this build always emits both (`[]` / `null` for "none"), so the
            // reader's absent-field default only ever applies to a minor-2
            // archive.
            (
                "uvs",
                Value::Array(mesh.uvs.iter().map(|uv| json::encode_f64x2(*uv)).collect()),
            ),
            (
                "texture",
                mesh.texture
                    .as_ref()
                    .map_or(Value::Null, |key| Value::String(key.clone())),
            ),
            // ADR-0039 D2: `null` for "the source declared no PBR". Always
            // written, so only a minor-3 archive reaches the reader's
            // absent-key default.
            (
                "pbr",
                mesh.pbr.as_ref().map_or(Value::Null, mesh_pbr::encode),
            ),
        ],
    )
}
pub(crate) fn decode_mesh(value: &Value) -> Result<Mesh, PayloadError> {
    let mut reader = ObjectReader::payload(value, "cad:Mesh")?;
    let vertices = reader.vec_point3("vertices")?;
    let triangles = reader.vec_u32x3("triangles")?;
    let normals = reader.vec_point3("normals")?;
    let raw_sources = reader.take("face_sources")?;
    let face_sources = match &raw_sources {
        Value::Array(items) => items
            .iter()
            .map(|item| match item {
                Value::Null => Ok(None),
                value => decode_sub_element(value).map(Some),
            })
            .collect::<Result<Vec<_>, PayloadError>>()?,
        _ => {
            return Err(PayloadError::new(
                "cad:Mesh.face_sources: expected an array of records",
            ));
        }
    };
    let colors = reader.u8x3_list("colors")?;
    // The format's defaulting exception (ADR-0038 D4, extended by ADR-0039 D2):
    // a minor-2 archive has neither `uvs`/`texture`, and a minor-3 archive has no
    // `pbr`, so the three read as "no UV" / "none" / "no PBR". Every other field
    // above stays required, which is what
    // `a_missing_required_mesh_field_is_still_refused` pins.
    let uvs = reader.vec_f64x2_if_present("uvs")?;
    let texture = reader.string_if_present("texture")?;
    let pbr = match reader.raw_if_present("pbr") {
        None | Some(Value::Null) => None,
        Some(value) => Some(mesh_pbr::decode(&value)?),
    };
    reader.finish()?;
    Ok(Mesh {
        vertices,
        triangles,
        normals,
        face_sources,
        colors,
        uvs,
        texture,
        pbr,
    })
}
pub(crate) fn encode_sub_element(source: &SubElementId) -> Value {
    let mut map = Map::new();
    map.insert(
        "source_key".to_string(),
        Value::String(source.source_key.clone()),
    );
    map.insert(
        "topology_revision".to_string(),
        Value::from(source.topology_revision.0),
    );
    Value::Object(map)
}
pub(crate) fn decode_sub_element(value: &Value) -> Result<SubElementId, PayloadError> {
    let mut reader = ObjectReader::new(value, "sub_element")?;
    let source_key = reader.string("source_key")?;
    let topology_revision = reader.u64("topology_revision")?;
    reader.finish()?;
    Ok(SubElementId {
        source_key,
        topology_revision: crate::Revision(topology_revision),
    })
}

// ---------------------------------------------------------------------------
// Body3d and its parts.
// ---------------------------------------------------------------------------
pub(crate) fn encode_body(body: &Body3d) -> Value {
    object(
        "cad:Body3d",
        vec![
            ("kind", encode_body_kind(&body.kind)),
            ("exact", encode_body_exact(&body.exact)),
            ("display", encode_body_display(&body.display)),
        ],
    )
}
pub(crate) fn decode_body(value: &Value) -> Result<SemanticGeometry, PayloadError> {
    let mut reader = ObjectReader::payload(value, "cad:Body3d")?;
    let kind = decode_body_kind(&reader.take("kind")?)?;
    let exact = decode_body_exact(&reader.take("exact")?)?;
    let display = decode_body_display(&reader.take("display")?)?;
    reader.finish()?;
    Ok(SemanticGeometry::Body3d(Box::new(Body3d::from_persisted(
        kind, exact, display,
    ))))
}
pub(crate) fn encode_body_kind(kind: &BodyKind) -> Value {
    Value::String(
        match kind {
            BodyKind::Wire => "wire",
            BodyKind::Sheet => "sheet",
            BodyKind::Solid => "solid",
            BodyKind::Unknown => "unknown",
        }
        .to_string(),
    )
}
pub(crate) fn decode_body_kind(value: &Value) -> Result<BodyKind, PayloadError> {
    match value {
        Value::String(token) => match token.as_str() {
            "wire" => Ok(BodyKind::Wire),
            "sheet" => Ok(BodyKind::Sheet),
            "solid" => Ok(BodyKind::Solid),
            "unknown" => Ok(BodyKind::Unknown),
            other => Err(PayloadError::new(format!(
                "cad:Body3d.kind: unknown body kind {other:?}"
            ))),
        },
        _ => Err(PayloadError::new(
            "cad:Body3d.kind: expected a string token",
        )),
    }
}
pub(crate) fn encode_body_exact(exact: &BodyExact) -> Value {
    match exact {
        BodyExact::Exact(brep) => fields(vec![
            ("state", Value::String("exact".to_string())),
            ("brep", encode_brep(brep)),
        ]),
        BodyExact::Unavailable { reason } => fields(vec![
            ("state", Value::String("unavailable".to_string())),
            ("reason", Value::String(reason.clone())),
        ]),
    }
}
pub(crate) fn decode_body_exact(value: &Value) -> Result<BodyExact, PayloadError> {
    let mut reader = ObjectReader::new(value, "cad:Body3d.exact")?;
    let state = reader.string("state")?;
    let exact = match state.as_str() {
        "exact" => {
            let brep = decode_brep(&reader.take("brep")?)?;
            reader.finish()?;
            BodyExact::Exact(Box::new(brep))
        }
        "unavailable" => {
            let reason = reader.string("reason")?;
            reader.finish()?;
            BodyExact::Unavailable { reason }
        }
        other => {
            return Err(PayloadError::new(format!(
                "cad:Body3d.exact.state: unknown state {other:?}"
            )));
        }
    };
    Ok(exact)
}
pub(crate) fn encode_body_display(display: &BodyDisplay) -> Value {
    fields(vec![
        ("mesh", encode_mesh(&display.mesh)),
        (
            "edges",
            Value::Array(
                display
                    .edges
                    .iter()
                    .map(|edge| super::super::basic::encode_vec_point3(edge))
                    .collect(),
            ),
        ),
        ("tolerance", json::encode_opt_f64(display.tolerance)),
        ("precision", encode_precision(&display.precision)),
        ("completeness", encode_completeness(&display.completeness)),
    ])
}
pub(crate) fn decode_body_display(value: &Value) -> Result<BodyDisplay, PayloadError> {
    let mut reader = ObjectReader::new(value, "cad:Body3d.display")?;
    let mesh = decode_mesh(&reader.take("mesh")?)?;
    let raw_edges = reader.take("edges")?;
    let edges = match &raw_edges {
        Value::Array(items) => items
            .iter()
            .map(decode_points)
            .collect::<Result<Vec<_>, PayloadError>>()?,
        _ => {
            return Err(PayloadError::new(
                "cad:Body3d.display.edges: expected an array of point arrays",
            ));
        }
    };
    let tolerance = reader.opt_f64("tolerance")?;
    let precision = decode_precision(&reader.take("precision")?)?;
    let completeness = decode_completeness(&reader.take("completeness")?)?;
    reader.finish()?;
    Ok(BodyDisplay {
        mesh,
        edges,
        tolerance,
        precision,
        completeness,
    })
}
/// Decode a bare array of points (a body-display edge).
pub(crate) fn decode_points(value: &Value) -> Result<Vec<Point3>, PayloadError> {
    let Value::Array(items) = value else {
        return Err(PayloadError::new("edge: expected an array of points"));
    };
    items
        .iter()
        .map(|item| json::decode_point3(item).map_err(PayloadError::from))
        .collect()
}
pub(crate) fn encode_precision(precision: &Precision) -> Value {
    match precision {
        Precision::Analytic => fields(vec![("kind", Value::String("analytic".to_string()))]),
        Precision::Approximate { error_bound } => fields(vec![
            ("kind", Value::String("approximate".to_string())),
            ("error_bound", json::encode_opt_f64(*error_bound)),
        ]),
        Precision::Unknown => fields(vec![("kind", Value::String("unknown".to_string()))]),
    }
}
pub(crate) fn decode_precision(value: &Value) -> Result<Precision, PayloadError> {
    let mut reader = ObjectReader::new(value, "precision")?;
    let kind = reader.string("kind")?;
    let precision = match kind.as_str() {
        "analytic" => Precision::Analytic,
        "approximate" => {
            let error_bound = reader.opt_f64("error_bound")?;
            Precision::Approximate { error_bound }
        }
        "unknown" => Precision::Unknown,
        other => {
            return Err(PayloadError::new(format!(
                "precision.kind: unknown precision {other:?}"
            )));
        }
    };
    reader.finish()?;
    Ok(precision)
}
pub(crate) fn encode_completeness(completeness: &Completeness) -> Value {
    let (kind, reasons) = match completeness {
        Completeness::Complete => ("complete", None),
        Completeness::Partial(reasons) => ("partial", Some(reasons)),
        Completeness::Missing(reasons) => ("missing", Some(reasons)),
        Completeness::Unverified => ("unverified", None),
    };
    let mut entries = vec![("kind", Value::String(kind.to_string()))];
    if let Some(reasons) = reasons {
        entries.push((
            "reasons",
            Value::Array(
                reasons
                    .iter()
                    .map(|reason| Value::String(reason.clone()))
                    .collect(),
            ),
        ));
    }
    fields(entries)
}
pub(crate) fn decode_completeness(value: &Value) -> Result<Completeness, PayloadError> {
    let mut reader = ObjectReader::new(value, "completeness")?;
    let kind = reader.string("kind")?;
    let completeness = match kind.as_str() {
        "complete" => Completeness::Complete,
        "partial" => Completeness::Partial(reader.vec_string("reasons")?),
        "missing" => Completeness::Missing(reader.vec_string("reasons")?),
        "unverified" => Completeness::Unverified,
        other => {
            return Err(PayloadError::new(format!(
                "completeness.kind: unknown completeness {other:?}"
            )));
        }
    };
    reader.finish()?;
    Ok(completeness)
}

// ---------------------------------------------------------------------------
// The neutral B-rep.
// ---------------------------------------------------------------------------
pub(crate) fn encode_brep(brep: &BrepData) -> Value {
    let mut map = Map::new();
    map.insert(
        "shells".to_string(),
        Value::Array(brep.shells.iter().map(encode_brep_shell).collect()),
    );
    map.insert(
        "placement".to_string(),
        brep.placement
            .as_ref()
            .map_or(Value::Null, encode_brep_placement),
    );
    map.insert(
        "tolerance".to_string(),
        json::encode_opt_f64(brep.tolerance),
    );
    if let Some(record) = &brep.kernel_record {
        map.insert("kernel_record".to_string(), record.clone());
    }
    Value::Object(map)
}
pub(crate) fn decode_brep(value: &Value) -> Result<BrepData, PayloadError> {
    let mut reader = ObjectReader::new(value, "brep")?;
    let raw_shells = reader.take("shells")?;
    let shells = match &raw_shells {
        Value::Array(items) => items
            .iter()
            .map(decode_brep_shell)
            .collect::<Result<_, _>>()?,
        _ => {
            return Err(PayloadError::new("brep.shells: expected an array"));
        }
    };
    let placement = match reader.take("placement")? {
        Value::Null => None,
        value => Some(decode_brep_placement(&value)?),
    };
    let tolerance = reader.opt_f64("tolerance")?;
    let kernel_record = match reader.opt_value("kernel_record") {
        Some(Value::Null) | None => None,
        Some(value) => Some(value),
    };
    reader.finish()?;
    Ok(BrepData {
        shells,
        placement,
        tolerance,
        kernel_record,
    })
}
pub(crate) fn encode_brep_placement(placement: &BrepPlacement) -> Value {
    let mut map = Map::new();
    map.insert(
        "matrix".to_string(),
        encode_f64_matrix(
            &placement
                .matrix
                .iter()
                .map(|row| &row[..])
                .collect::<Vec<_>>(),
        ),
    );
    map.insert(
        "translation".to_string(),
        json::encode_point3(placement.translation),
    );
    map.insert("scale".to_string(), json::encode_f64(placement.scale));
    Value::Object(map)
}
