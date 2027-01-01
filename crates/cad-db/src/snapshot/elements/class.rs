#![allow(unused_imports, unused_macros)]
use super::*;

/// The class key of this row. Part of the format.
pub(crate) const CLASS: &str = CAD_ELEMENT.type_key;
/// One decoded element row.
#[derive(Debug)]
pub(crate) struct DecodedElement {
    pub entity: DbEntity,
    pub attributes: Option<EntityRenderAttributes>,
    pub invisible: bool,
    /// `None` for a minor ≤ 5 row and for an element without BIM data.
    pub bim: Option<BimElement>,
    /// `None` for a minor ≤ 7 row and for an element without bindings.
    pub params: Option<ParamBindings>,
    /// `None` for a minor ≤ 121 row and for an element without projected
    /// per-INSERT dynamic-block parameters.
    pub dynamic_parameters: Option<Vec<DynamicBlockParameter>>,
    /// `None` for a minor ≤ 131 row and for an element without a retained
    /// construct-line record (`XLINE` / `RAY`).
    pub construct_line: Option<ConstructLine>,
}
/// Encode one element row.
///
/// The element's own persistent id is written into the payload: an entry must be
/// readable on its own (`unzip -p ... | jq`) without decoding a filename. Keys
/// are sorted by `serde_json`'s `BTreeMap`, so the output is deterministic.
///
/// `bim` is written **only** when the element has BIM data (ADR-0042 D2): an
/// absent block leaves the key out entirely, so the row keeps the shape a
/// minor-5 reader accepts.
pub(crate) fn encode(
    entity: &DbEntity,
    attributes: Option<&EntityRenderAttributes>,
    invisible: bool,
    bim: Option<&BimElement>,
    params: Option<&ParamBindings>,
    dynamic_parameters: Option<&[DynamicBlockParameter]>,
    construct_line: Option<&ConstructLine>,
) -> Result<Value, SnapshotError> {
    let type_key = Value::String(entity.object.type_key.clone());
    let space = encode_space(&entity.space);
    let layer = encode_id(entity.layer.persistent());
    let source_handle = entity
        .object
        .source_handle
        .as_deref()
        .map_or(Value::Null, |handle| Value::String(handle.to_string()));
    let render_attributes = attributes.map_or(Value::Null, encode_render_attributes);
    let mut row = fields(vec![
        ("class", Value::String(CLASS.to_string())),
        ("id", encode_id(entity.id.persistent())),
        ("type_key", type_key),
        ("space", space),
        ("layer", layer),
        ("source_handle", source_handle),
        ("invisible", Value::Bool(invisible)),
        ("render_attributes", render_attributes),
        ("geometry", payload::encode(&entity.geometry)),
    ]);
    if let Some(bim) = bim {
        match &mut row {
            Value::Object(map) => {
                map.insert("bim".to_string(), bim::encode(bim)?);
            }
            _ => unreachable!("`fields` builds an object"),
        }
    }
    // ADR-0043 D7: the block is written only when the element has bindings, so
    // a document without parametric data keeps the shape a minor-7 reader
    // accepts and `"params": null` is never produced. An empty map is no block:
    // writing `{}` would stamp the minor-8 tier for nothing.
    if let Some(params) = params.filter(|bindings| !bindings.is_empty()) {
        match &mut row {
            Value::Object(map) => {
                map.insert("params".to_string(), parameters::encode_bindings(params));
            }
            _ => unreachable!("`fields` builds an object"),
        }
    }
    // Minor 122: the per-INSERT read-only dynamic-block parameter list is
    // written only when the element has one, so an ordinary element keeps the
    // shape a minor-121 reader accepts and no `"dynamic_parameters": null` is
    // ever produced. An empty list is no block.
    if let Some(parameters) = dynamic_parameters.filter(|parameters| !parameters.is_empty()) {
        match &mut row {
            Value::Object(map) => {
                map.insert(
                    "dynamic_parameters".to_string(),
                    Value::Array(
                        parameters
                            .iter()
                            .map(crate::snapshot::tables::encode_dynamic_parameter)
                            .collect(),
                    ),
                );
            }
            _ => unreachable!("`fields` builds an object"),
        }
    }
    // Minor 132: the retained true semantics of an XLINE/RAY entity are written
    // only when the element carries a construct record, so every ordinary
    // element keeps the exact shape a minor-131 reader accepts and no
    // `"construct": null` is ever produced.
    if let Some(construct) = construct_line {
        match &mut row {
            Value::Object(map) => {
                map.insert("construct".to_string(), encode_construct(construct));
            }
            _ => unreachable!("`fields` builds an object"),
        }
    }
    Ok(row)
}
/// Decode one element row.
///
/// Strict: an absent required field, an unknown extra field, an unknown `class`
/// or tag, a wrong JSON type and an id of the wrong family are all errors named
/// after the field.
pub(crate) fn decode(value: &Value) -> Result<DecodedElement, SnapshotError> {
    let mut reader = Reader::new(value, CLASS)?;
    let class = reader.class()?.to_string();
    if class != CLASS {
        return Err(SnapshotError::invalid(format!(
            "{CLASS}: unknown class {class:?} (the row must be {CLASS:?})"
        )));
    }
    let _ = reader.take("class")?;

    let id = EntityId::from_seq(reader.id("id", IdKind::Entity)?);
    let type_key = reader.string("type_key")?;
    let space = reader.take_space("space")?;
    let layer = LayerId::from_seq(reader.id("layer", IdKind::Layer)?);
    let source_handle = reader.opt_string("source_handle")?;
    let invisible = reader.bool("invisible")?;
    let attributes = reader.take_render_attributes("render_attributes")?;

    let geometry_value = reader.take("geometry")?;
    let geometry = payload::decode(&geometry_value)
        .map_err(|error| SnapshotError::invalid(format!("{CLASS}.geometry: {error}")))?;

    // ADR-0042 D2/D6: the block is optional. An absent key is `None` (a minor
    // ≤ 5 row); a present key must be a complete `bim` object — `"bim": null` is
    // refused rather than treated as "no data", so this writer never produces a
    // shape the reader would have to guess about.
    let bim = match reader.opt_take("bim") {
        None => None,
        Some(value) => Some(bim::decode(&value).map_err(super::super::bim::prefixed)?),
    };

    // ADR-0043 D7: same optional-block rule as `bim`. An absent key is `None`
    // (a minor ≤ 7 row); a present key must be an object — `"params": null` is
    // refused rather than treated as "no bindings".
    let params = match reader.opt_take("params") {
        None => None,
        Some(Value::Null) => {
            return Err(reader.error("params: expected an object, not null"));
        }
        Some(value) => Some(parameters::decode_bindings(
            &value,
            format!("{}.params", reader.context()),
        )?),
    };

    // Minor 122: the per-INSERT read-only dynamic-block parameter list is
    // optional. An absent key is `None` (a minor ≤ 121 row); a present key
    // must be an array of projected parameter descriptors — `"dynamic_parameters":
    // null` is refused rather than treated as "no list".
    let dynamic_parameters = match reader.opt_take("dynamic_parameters") {
        None => None,
        Some(Value::Null) => {
            return Err(reader.error("dynamic_parameters: expected an array, not null"));
        }
        Some(Value::Array(items)) => Some(
            items
                .iter()
                .map(crate::snapshot::tables::decode_dynamic_parameter)
                .collect::<Result<Vec<_>, String>>()
                .map_err(|error| reader.error(format!("dynamic_parameters: {error}")))?,
        ),
        Some(_) => {
            return Err(reader.error("dynamic_parameters: expected an array"));
        }
    };

    // Minor 132: the retained construct-line record is optional. An absent key
    // is `None` (a minor ≤ 131 row, or any element that is not a stored
    // XLINE/RAY with retained semantics); a present key must be a complete
    // `{base, direction, ray}` object — `"construct": null` is refused. The
    // record must be finite with a non-degenerate direction (normalized on
    // decode) and its `ray` flag must agree with the element's `type_key`.
    let construct_line = match reader.opt_take("construct") {
        None => None,
        Some(Value::Null) => {
            return Err(reader.error("construct: expected an object, not null"));
        }
        Some(value) => {
            let construct = decode_construct(&value)
                .map_err(|error| reader.error(format!("construct: {error}")))?;
            if !construct.matches_type_key(&type_key) {
                return Err(reader.error(format!(
                    "construct: ray={} does not match type_key {type_key:?} (expected {})",
                    construct.ray,
                    construct.type_key()
                )));
            }
            Some(construct)
        }
    };

    reader.finish()?;

    Ok(DecodedElement {
        entity: DbEntity {
            object: DbObject {
                // `ObjectId` shares the entity sequence space, so it mirrors the
                // element id instead of being stored twice.
                id: ObjectId::from_seq(id.0),
                type_key,
                // Runtime only: seeded from the snapshot revision on load.
                revision: Revision(0),
                source_handle,
            },
            id,
            layer,
            space,
            geometry,
            // Runtime only: draw order is a display cache rebuilt from id order.
            draw_order: 0,
        },
        attributes,
        invisible,
        bim,
        params,
        dynamic_parameters,
        construct_line,
    })
}

/// Encode one construct record: `{"base": point, "direction": point, "ray": bool}`.
///
/// Points use the shared `{"x","y","z"}` codec, so a legacy non-finite value
/// survives the `$f64` escape even though the writer never produces one (a
/// construct record is validated finite before it reaches the database).
pub(crate) fn encode_construct(construct: &ConstructLine) -> Value {
    fields(vec![
        ("base", json::encode_point3(construct.base)),
        ("direction", json::encode_point3(construct.direction)),
        ("ray", Value::Bool(construct.ray)),
    ])
}

/// Strictly decode one construct record. Every non-finite value, a degenerate
/// direction and an unknown/missing field are refused by name; the direction is
/// normalized to a unit vector through [`ConstructLine::from_base_direction`].
pub(crate) fn decode_construct(value: &Value) -> Result<ConstructLine, String> {
    let Some(object) = value.as_object() else {
        return Err("expected an object".into());
    };
    for key in object.keys() {
        if !matches!(key.as_str(), "base" | "direction" | "ray") {
            return Err(format!("unknown field {key:?}"));
        }
    }
    let base_value = object.get("base").ok_or("missing field \"base\"")?;
    let direction_value = object
        .get("direction")
        .ok_or("missing field \"direction\"")?;
    let ray = object
        .get("ray")
        .ok_or("missing field \"ray\"")?
        .as_bool()
        .ok_or("ray: expected a boolean")?;
    let base = json::decode_point3(base_value).map_err(|error| format!("base: {error}"))?;
    let direction =
        json::decode_point3(direction_value).map_err(|error| format!("direction: {error}"))?;
    ConstructLine::from_base_direction(base, direction, ray).map_err(|error| error.to_string())
}
pub(crate) fn encode_id(id: PersistentId) -> Value {
    Value::Number(Number::from(id.raw()))
}
pub(crate) fn encode_space(space: &SpaceId) -> Value {
    match space {
        SpaceId::Model => variant("model", Vec::new()),
        SpaceId::Paper(layout) => variant("paper", vec![("id", encode_id(layout.persistent()))]),
        SpaceId::Block(block) => variant("block", vec![("id", encode_id(block.persistent()))]),
    }
}
pub(crate) fn encode_render_attributes(attributes: &EntityRenderAttributes) -> Value {
    let linetype_scale = json::encode_f64(attributes.linetype_scale);
    let geometry_source = encode_geometry_source(&attributes.geometry_source);
    let clip = attributes.clip.as_ref().map_or(Value::Null, encode_clip);
    // `linetype_scale` uses the shared codec, so NaN survives as `$f64:"nan"`.
    let mut row = fields(vec![
        ("transparency", encode_transparency(attributes.transparency)),
        ("color", encode_color(attributes.color)),
        ("lineweight", encode_lineweight(attributes.lineweight)),
        ("linetype", encode_linetype(&attributes.linetype)),
        ("linetype_scale", linetype_scale),
        ("geometry_source", geometry_source),
        ("annotative", encode_annotative(&attributes.annotative)),
        ("clip", clip),
    ]);
    // Soften is written **only when set**, so an unsoftened element keeps the
    // shape a minor-20 reader accepts.
    if let Some(angle) = attributes.soften {
        if let Value::Object(map) = &mut row {
            map.insert("soften".to_string(), json::encode_f64(angle));
        }
    }
    // Construction is likewise written **only when true**, so an ordinary
    // element keeps the shape a minor-80 reader accepts.
    if attributes.construction {
        if let Value::Object(map) = &mut row {
            map.insert("construction".to_string(), Value::Bool(true));
        }
    }
    row
}
pub(crate) fn encode_transparency(value: EntityTransparency) -> Value {
    match value {
        EntityTransparency::Explicit(opacity) => variant(
            "explicit",
            vec![("value", json::encode_f64(opacity as f64))],
        ),
        EntityTransparency::ByBlock => variant("byblock", Vec::new()),
        EntityTransparency::ByLayer => variant("bylayer", Vec::new()),
    }
}
pub(crate) fn encode_color(value: EntityColor) -> Value {
    match value {
        EntityColor::Explicit([r, g, b]) => {
            let channels = vec![Value::from(r), Value::from(g), Value::from(b)];
            variant("explicit", vec![("value", Value::Array(channels))])
        }
        EntityColor::ByBlock => variant("byblock", Vec::new()),
        EntityColor::ByLayer => variant("bylayer", Vec::new()),
    }
}
pub(crate) fn encode_lineweight(value: EntityLineWeight) -> Value {
    match value {
        EntityLineWeight::Explicit(millimeters) => variant(
            "explicit",
            vec![("value", json::encode_f64(millimeters as f64))],
        ),
        EntityLineWeight::Default => variant("default", Vec::new()),
        EntityLineWeight::ByBlock => variant("byblock", Vec::new()),
        EntityLineWeight::ByLayer => variant("bylayer", Vec::new()),
    }
}
pub(crate) fn encode_linetype(value: &EntityLineType) -> Value {
    match value {
        EntityLineType::Explicit {
            name,
            pattern,
            scale,
        } => {
            let elements = pattern.elements.iter().copied().map(json::encode_f64);
            let pattern = fields(vec![
                ("elements", Value::Array(elements.collect())),
                ("cycle", json::encode_f64(pattern.cycle)),
            ]);
            variant(
                "explicit",
                vec![
                    ("name", Value::String(name.clone())),
                    ("pattern", pattern),
                    ("scale", json::encode_f64(*scale)),
                ],
            )
        }
        EntityLineType::ByBlock => variant("byblock", Vec::new()),
        EntityLineType::ByLayer => variant("bylayer", Vec::new()),
    }
}
pub(crate) fn encode_geometry_source(source: &GeometrySource) -> Value {
    let kind = match source {
        GeometrySource::Analytic => "analytic",
        GeometrySource::DirectMesh => "direct_mesh",
        GeometrySource::ProxyCache => "proxy_cache",
        GeometrySource::KernelMesh => "kernel_mesh",
        GeometrySource::UserPoints => "user_points",
    };
    variant(kind, Vec::new())
}
pub(crate) fn encode_annotative(value: &AnnotativeAttributes) -> Value {
    let overrides = value.overrides.iter().map(encode_annotative_override);
    fields(vec![
        ("annotative", Value::Bool(value.annotative)),
        ("overrides", Value::Array(overrides.collect())),
    ])
}
pub(crate) fn encode_annotative_override(value: &AnnotativeScaleOverride) -> Value {
    let height = value.placement.height.map_or(Value::Null, json::encode_f64);
    let placement = fields(vec![
        ("position", json::encode_point3(value.placement.position)),
        ("rotation", json::encode_f64(value.placement.rotation)),
        ("height", height),
    ]);
    fields(vec![
        ("scale", Value::String(value.scale.clone())),
        ("placement", placement),
    ])
}
pub(crate) fn encode_clip(clip: &BlockClip) -> Value {
    let vertices = Value::Array(
        clip.vertices
            .iter()
            .map(|v| json::encode_f64x2(*v))
            .collect(),
    );
    fields(vec![
        ("vertices", vertices),
        ("inside", Value::Bool(clip.inside)),
        ("visible", Value::Bool(clip.visible)),
        (
            "front_clip",
            clip.front_clip.map_or(Value::Null, json::encode_f64),
        ),
        (
            "back_clip",
            clip.back_clip.map_or(Value::Null, json::encode_f64),
        ),
    ])
}
/// A plain JSON object with exactly the given fields (no `class` key).
pub(crate) fn fields(entries: Vec<(&str, Value)>) -> Value {
    let mut map = Map::new();
    for (name, value) in entries {
        let previous = map.insert(name.to_string(), value);
        debug_assert!(previous.is_none(), "duplicate object field {name}");
    }
    Value::Object(map)
}
/// A tagged enum variant: `{"kind": <kind>, <fields…>}`.
pub(crate) fn variant(kind: &str, entries: Vec<(&str, Value)>) -> Value {
    let mut map = Map::new();
    map.insert("kind".to_string(), Value::String(kind.to_string()));
    for (name, value) in entries {
        let previous = map.insert(name.to_string(), value);
        debug_assert!(previous.is_none(), "duplicate variant field {name}");
    }
    Value::Object(map)
}
/// A strict reader for one JSON object: fields are taken by name and
/// [`Reader::finish`] refuses anything left over.
///
/// `pub(crate)` because the two BIM codecs (`snapshot/bim.rs` and
/// `snapshot/elements/bim.rs`) reuse it: one strict-reader implementation, so
/// the element block and the definition rows cannot disagree about what "extra
/// field" or "wrong type" means.
pub(crate) struct Reader {
    pub(crate) map: Map<String, Value>,
    pub(crate) context: String,
}
