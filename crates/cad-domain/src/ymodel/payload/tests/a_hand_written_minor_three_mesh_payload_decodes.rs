#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn a_hand_written_minor_three_mesh_payload_decodes_with_no_pbr() {
    // ADR-0039 D2 backward compatibility, spelled out instead of derived from
    // `encode`: this is the exact shape a minor-3 writer emits for a textured
    // mesh — every ordinal field plus `uvs`/`texture`, and no `pbr` key at all.
    let minor_three = serde_json::json!({
        "class": "cad:Mesh",
        "vertices": [
            {"x": 0.0, "y": 0.0, "z": 0.0},
            {"x": 1.0, "y": 0.0, "z": 0.0},
            {"x": 0.0, "y": 1.0, "z": 0.0}
        ],
        "triangles": [[0, 1, 2]],
        "normals": [
            {"x": 0.0, "y": 0.0, "z": 1.0},
            {"x": 0.0, "y": 0.0, "z": 1.0},
            {"x": 0.0, "y": 0.0, "z": 1.0}
        ],
        "face_sources": [null, null, null],
        "colors": [],
        "uvs": [[0.0, 0.0], [1.0, 0.0], [0.0, 1.0]],
        "texture": TEXTURE_KEY,
    });
    let decoded = decode(&minor_three).expect("a minor-3 mesh decodes");
    let SemanticGeometry::Mesh(decoded) = decoded else {
        panic!("expected a mesh");
    };
    assert_eq!(decoded.pbr, None, "minor 3 never wrote pbr");
    assert_eq!(decoded.texture.as_deref(), Some(TEXTURE_KEY));
    assert_eq!(decoded.uvs.len(), 3);

    // Re-saving writes the new key explicitly, so the upgrade is visible.
    let re_encoded = encode(&SemanticGeometry::Mesh(decoded));
    assert_eq!(re_encoded["pbr"], Value::Null);
}
#[test]
pub(crate) fn only_the_three_texture_fields_may_be_absent() {
    // The negative half of ADR-0038 D4 / ADR-0039 D2: every other `cad:Mesh`
    // field is still required, so the exception cannot spread by accident.
    for required in ["vertices", "triangles", "normals", "face_sources", "colors"] {
        let mut mesh = encode(&SemanticGeometry::Mesh(mesh_sample()));
        let object = mesh.as_object_mut().expect("mesh payload object");
        object.remove(required).expect("the field exists");
        let error = decode(&Value::Object(object.clone())).expect_err(required);
        assert!(
            error.message().contains(required),
            "{required}: {error} (the refusal must name the field)"
        );
    }
}
#[test]
pub(crate) fn uv_texture_and_pbr_round_trip_through_the_payload() {
    let mesh = mesh_sample();
    assert_eq!(mesh.uvs.len(), mesh.vertices.len());
    let pbr = mesh.pbr.clone().expect("the sample declares PBR");
    let encoded = encode(&SemanticGeometry::Mesh(mesh.clone()));
    assert_eq!(encoded["texture"], Value::String(TEXTURE_KEY.to_string()));
    assert!(encoded["uvs"].is_array());
    let object = encoded["pbr"].as_object().expect("the pbr object");
    assert_eq!(object.len(), 8, "every PBR field is written: {object:?}");
    assert_eq!(object["metallic"], Value::from(0.75));
    assert_eq!(object["roughness"], Value::from(0.25));
    assert_eq!(object["emissive"], serde_json::json!([0.0, 0.125, 0.5]));
    assert_eq!(
        object["normal_texture"],
        Value::String(pbr.normal_texture.clone().expect("normal map"))
    );
    let text = serde_json::to_string(&encoded).expect("serialize");
    let parsed: Value = serde_json::from_str(&text).expect("parse");
    let decoded = decode(&parsed).expect("decode");
    assert_eq!(decoded, SemanticGeometry::Mesh(mesh));
    let SemanticGeometry::Mesh(decoded) = decoded else {
        panic!("expected a mesh");
    };
    assert_eq!(decoded.pbr, Some(pbr));
}
#[test]
pub(crate) fn a_pbr_object_with_an_unknown_field_is_refused() {
    // The absent-key exception applies to `pbr` itself, never to the fields of
    // the nested object: a future minor that added a channel must be refused
    // rather than silently dropped on the next save.
    let mut mesh = encode(&SemanticGeometry::Mesh(mesh_sample()));
    let object = mesh.as_object_mut().expect("mesh payload object");
    let mut pbr = object["pbr"].as_object().expect("pbr object").clone();
    pbr.insert("clearcoat".to_string(), Value::from(1.0));
    object.insert("pbr".to_string(), Value::Object(pbr));
    let error = decode(&Value::Object(object.clone())).expect_err("unknown pbr field");
    assert!(error.message().contains("clearcoat"), "{error}");

    // A present object missing a required field is refused too (the exception is
    // about the *key* `pbr`, not about its contents).
    let object = mesh.as_object_mut().expect("mesh payload object");
    let mut pbr = object["pbr"].as_object().expect("pbr object").clone();
    pbr.remove("roughness").expect("the field exists");
    object.insert("pbr".to_string(), Value::Object(pbr));
    let error = decode(&Value::Object(object.clone())).expect_err("missing pbr field");
    assert!(error.message().contains("roughness"), "{error}");
}
#[test]
pub(crate) fn id_refs_must_belong_to_the_declared_family() {
    let insert = encode(&SemanticGeometry::Insert {
        block: BlockId(1),
        transform: Transform3::identity(),
        attributes: Vec::new(),
    });
    let mut object = insert.as_object().expect("object").clone();
    // A Style id where the descriptor declares a Block reference.
    object.insert(
        "block".to_string(),
        id_ref_value(crate::ymodel::IdKind::Style, 1),
    );
    let error = decode(&Value::Object(object)).expect_err("wrong family");
    assert!(error.message().contains("block"), "{error}");
}
#[test]
pub(crate) fn byte_payloads_are_lowercase_hex_only() {
    let opaque = encode(&SemanticGeometry::Opaque {
        type_key: "AcDbUnknown".to_string(),
        version: 1,
        payload: vec![0xab, 0xcd],
    });
    assert_eq!(
        opaque.get("payload").and_then(Value::as_str),
        Some("abcd"),
        "bytes are written as lowercase hex"
    );

    let mut object = opaque.as_object().expect("object").clone();
    object.insert("payload".to_string(), Value::String("ABCD".to_string()));
    let error = decode(&Value::Object(object)).expect_err("uppercase hex");
    assert!(error.message().contains("payload"), "{error}");
}
#[test]
pub(crate) fn non_finite_scalars_use_the_escape_inside_a_payload() {
    let line = encode(&SemanticGeometry::Line {
        start: Point3 {
            x: f64::INFINITY,
            y: f64::NAN,
            z: -0.0,
        },
        end: origin(),
    });
    assert_eq!(
        line["start"]["x"],
        serde_json::json!({ "$f64": "inf" }),
        "a non-finite coordinate is escaped, never dropped"
    );
    let text = serde_json::to_string(&line).expect("serialize");
    assert!(text.contains("\"$f64\":\"nan\""), "{text}");
    let parsed: Value = serde_json::from_str(&text).expect("parse");
    let decoded = decode(&parsed).expect("decode");
    let SemanticGeometry::Line { start, .. } = decoded else {
        panic!("expected a line");
    };
    assert!(start.x.is_infinite() && start.y.is_nan());
    assert_eq!(start.z.to_bits(), (-0.0f64).to_bits());
}
#[test]
pub(crate) fn a_non_finite_stored_measurement_is_persisted_verbatim() {
    // Phase 1 must save a legacy row's `NaN` through the escape rather than
    // refuse the file or write `0.0` (ADR-0037 D9). A structural equality
    // assertion cannot express this (`NaN != NaN`), so the contract checked
    // here is the encoded form and its fixed point.
    let mut dimension = dimension_sample();
    dimension = DimensionGeometry::from_persisted(
        dimension.definition().clone(),
        dimension.style_name().to_string(),
        dimension.style().clone(),
        f64::NAN,
        dimension.text_override().map(str::to_string),
        dimension.display().to_vec(),
        dimension.text_h_align(),
        dimension.display_source(),
        None,
        dimension.jog().cloned(),
        dimension.breaks().to_vec(),
    );
    let geometry = SemanticGeometry::Dimension(Box::new(dimension));
    let encoded = encode(&geometry);
    assert_eq!(
        encoded["measurement"],
        serde_json::json!({ "$f64": "nan" }),
        "a non-finite measurement round-trips through the escape"
    );
    let text = serde_json::to_string(&encoded).expect("serialize");
    let parsed: Value = serde_json::from_str(&text).expect("parse");
    let decoded = decode(&parsed).expect("decode");
    assert_eq!(encode(&decoded), encoded);
    let SemanticGeometry::Dimension(decoded) = decoded else {
        panic!("expected a dimension");
    };
    assert!(decoded.measurement().is_nan());
}
#[test]
pub(crate) fn table_display_appearance_must_match_geometry_len() {
    let value = encode(&SemanticGeometry::Table(Box::new(table_sample())));
    let mut object = value.as_object().expect("object").clone();
    let mut display = object
        .get("display")
        .and_then(Value::as_object)
        .expect("display")
        .clone();
    let appearance = display
        .get_mut("appearance")
        .and_then(Value::as_array_mut)
        .expect("appearance");
    appearance.pop();
    object.insert("display".to_string(), Value::Object(display));
    let error = decode(&Value::Object(object)).expect_err("length mismatch");
    assert!(error.message().contains("lockstep"), "{error}");
}
#[test]
pub(crate) fn text_mirror_flag_is_omitted_when_false_and_round_trips_when_true() {
    // Minor 15 contract: a readable run is byte-compatible with the minor-14
    // payload (no `mirrored` key); a mirrored run writes the key and decodes
    // back to the same value.
    let mut text = samples()
        .into_iter()
        .find(|geometry| matches!(geometry, SemanticGeometry::Text { .. }))
        .expect("the sample set has a Text");
    let off = encode(&text);
    assert!(
        off.get("mirrored").is_none(),
        "a readable run must not write the key: {off}"
    );
    let SemanticGeometry::Text { mirrored, .. } = &mut text else {
        unreachable!()
    };
    *mirrored = true;
    let on = encode(&text);
    assert_eq!(on.get("mirrored"), Some(&Value::Bool(true)));
    assert_keys_match("cad:Text", &on);
    let decoded = decode(&on).expect("mirrored text decodes");
    assert_eq!(decoded, text);
    let again = encode(&decoded);
    assert_eq!(on, again, "the mirrored payload is a fixed point");
}
