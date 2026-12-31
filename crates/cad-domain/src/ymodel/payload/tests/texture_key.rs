#![allow(unused_imports, unused_macros)]
use super::*;

/// The canonical texture key the mesh sample references (ADR-0038 D4).
pub(crate) const TEXTURE_KEY: &str = "4c2f2e0a5f3d9b7c1e8a6d4b2c0f9e71.png";
pub(crate) fn p(x: f64, y: f64, z: f64) -> Point3 {
    Point3 { x, y, z }
}
pub(crate) fn origin() -> Point3 {
    p(0.0, 0.0, 0.0)
}
pub(crate) fn z_axis() -> Point3 {
    p(0.0, 0.0, 1.0)
}
/// `encode → text → parse → decode → encode` must be a fixed point.
pub(crate) fn assert_round_trips(geometry: &SemanticGeometry) {
    let first = encode(geometry);
    let type_key = first
        .get("class")
        .and_then(Value::as_str)
        .expect("class key")
        .to_string();
    assert_keys_match(&type_key, &first);
    let text = serde_json::to_string(&first).expect("serialize");
    let parsed: Value = serde_json::from_str(&text).expect("parse");
    let decoded = decode(&parsed).unwrap_or_else(|error| panic!("{type_key}: {error}"));
    let second = encode(&decoded);
    assert_eq!(first, second, "{type_key} is not a payload fixed point");
    assert_eq!(
        decoded, *geometry,
        "{type_key} decoded to a different value"
    );
}
/// The encoded keys (minus `class`) are exactly the descriptor's field names.
pub(crate) fn assert_keys_match(type_key: &str, value: &Value) {
    let class: &ClassDescriptor =
        by_type_key(type_key).unwrap_or_else(|| panic!("no descriptor for {type_key}"));
    let mut expected: BTreeSet<&str> = class.fields.iter().map(|field| field.name).collect();
    let object = value.as_object().expect("payload object");
    let actual: BTreeSet<&str> = object
        .keys()
        .map(String::as_str)
        .filter(|key| *key != "class")
        .collect();
    // ADR-0055: `cad:Insert.attributes` is omitted when empty (a minor-13 row),
    // so the descriptor's field is allowed to be absent on an ordinary insert.
    if type_key == "cad:Insert" && !object.contains_key("attributes") {
        expected.remove("attributes");
    }
    // Minor 15: `cad:Text.mirrored` is omitted when false (the default), so an
    // ordinary run is the eleven-field minor-14 object.
    if type_key == "cad:Text" && !object.contains_key("mirrored") {
        expected.remove("mirrored");
    }
    // Minor 64: `cad:Hatch.assoc` is omitted on a non-associative hatch, so an
    // ordinary hatch keeps the pre-64 nine-field object.
    if type_key == "cad:Hatch" && !object.contains_key("assoc") {
        expected.remove("assoc");
    }
    // Minor 124: `cad:Dimension.assoc` is omitted on a non-associative
    // dimension, so an ordinary dimension keeps the pre-124 eight-field object.
    if type_key == "cad:Dimension" && !object.contains_key("assoc") {
        expected.remove("assoc");
    }
    // Minor 127: `cad:Dimension.jog`/`breaks` are omitted when there is no jog
    // / no break, so an ordinary dimension keeps the pre-127 field set.
    if type_key == "cad:Dimension" && !object.contains_key("jog") {
        expected.remove("jog");
    }
    if type_key == "cad:Dimension" && !object.contains_key("breaks") {
        expected.remove("breaks");
    }
    // Minor 116: `cad:AttributeDefinition.single_line_value` is omitted when
    // None, so an attribute with no separate single-line value keeps its
    // earlier payload.
    if type_key == "cad:AttributeDefinition" && !object.contains_key("single_line_value") {
        expected.remove("single_line_value");
    }
    assert_eq!(
        actual, expected,
        "{type_key} payload fields disagree with its descriptor"
    );
    assert!(object.contains_key("class"), "{type_key} has no class key");
}

// ---------------------------------------------------------------------------
// The one-sample-per-variant contract.
// ---------------------------------------------------------------------------
/// Every `SemanticGeometry` variant, with one representative sample.
pub(crate) fn samples() -> Vec<SemanticGeometry> {
    vec![
        SemanticGeometry::Line {
            start: origin(),
            end: p(1.0, 2.0, 3.0),
        },
        SemanticGeometry::Polyline {
            points: vec![origin(), p(1.0, 0.0, 0.0), p(1.0, 1.0, 0.0)],
            bulges: vec![0.0, 0.5, 0.0],
            closed: true,
            width: 0.25,
        },
        SemanticGeometry::Circle {
            center: origin(),
            normal: z_axis(),
            radius: 2.0,
        },
        SemanticGeometry::Arc {
            center: origin(),
            normal: z_axis(),
            radius: 2.0,
            start: 0.25,
            sweep: 1.75,
        },
        SemanticGeometry::Ellipse {
            center: origin(),
            normal: z_axis(),
            major_axis: p(3.0, 0.0, 0.0),
            ratio: 0.5,
            start: 0.0,
            sweep: 6.0,
        },
        SemanticGeometry::Spline {
            degree: 3,
            knots: vec![0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0],
            control_points: vec![
                origin(),
                p(1.0, 1.0, 0.0),
                p(2.0, 0.0, 0.0),
                p(3.0, 0.0, 0.0),
            ],
            weights: vec![1.0, 2.0, 2.0, 1.0],
            closed: false,
        },
        SemanticGeometry::Point(p(4.0, 5.0, 6.0)),
        SemanticGeometry::Mesh(mesh_sample()),
        SemanticGeometry::Body3d(Box::new(body_sample())),
        SemanticGeometry::Insert {
            block: BlockId(3),
            transform: Transform3 {
                matrix: [
                    [2.0, 0.0, 0.0, 10.0],
                    [0.0, 2.0, 0.0, 20.0],
                    [0.0, 0.0, 2.0, 30.0],
                    [0.0, 0.0, 0.0, 1.0],
                ],
            },
            attributes: Vec::new(),
        },
        text_sample(),
        SemanticGeometry::Shape {
            shape_name: "BOX".to_string(),
            code: 7,
            position: p(1.0, 1.0, 0.0),
            size: 2.5,
            rotation: 0.5,
            font: Some("ltypeshp.shx".to_string()),
        },
        SemanticGeometry::Opaque {
            type_key: "AcDbUnknown".to_string(),
            version: 2,
            payload: vec![0x00, 0x01, 0x7f, 0x80, 0xff],
        },
        SemanticGeometry::Compound(vec![
            SemanticGeometry::Line {
                start: origin(),
                end: p(1.0, 1.0, 1.0),
            },
            SemanticGeometry::Mask {
                boundary: vec![origin(), p(1.0, 0.0, 0.0), p(1.0, 1.0, 0.0)],
                inverted: true,
            },
        ]),
        SemanticGeometry::Dimension(Box::new(dimension_sample())),
        SemanticGeometry::Hatch(Box::new(hatch_sample())),
        SemanticGeometry::MultiLeader(Box::new(mleader_sample())),
        SemanticGeometry::Table(Box::new(table_sample())),
        image_sample(),
        SemanticGeometry::Mask {
            boundary: vec![
                origin(),
                p(2.0, 0.0, 0.0),
                p(2.0, 2.0, 0.0),
                p(0.0, 2.0, 0.0),
            ],
            inverted: false,
        },
        attribute_definition_sample(),
        pointcloud_sample(),
    ]
}
#[test]
pub(crate) fn all_twenty_two_variants_are_a_payload_fixed_point() {
    let samples = samples();
    assert_eq!(samples.len(), 22, "one sample per SemanticGeometry variant");
    let mut seen = BTreeSet::new();
    for geometry in &samples {
        assert_round_trips(geometry);
        let type_key = encode(geometry)
            .get("class")
            .and_then(Value::as_str)
            .expect("class")
            .to_string();
        assert!(seen.insert(type_key), "duplicate class in the sample list");
    }
    assert_eq!(seen.len(), 22);
    // Every geometry class in the registry is covered.
    let registered: BTreeSet<&str> = crate::ymodel::descriptor::CLASSES
        .iter()
        .filter(|class| class.id.schema() == crate::ymodel::descriptor::GEOMETRY_SCHEMA)
        .map(|class| class.type_key)
        .collect();
    let seen_refs: BTreeSet<&str> = seen.iter().map(String::as_str).collect();
    assert_eq!(seen_refs, registered);
}

// ---------------------------------------------------------------------------
// Nested alternatives the one-per-class samples do not reach.
// ---------------------------------------------------------------------------
#[test]
pub(crate) fn nested_alternatives_round_trip() {
    // A solid-hatch pattern fill with definition rows.
    let pattern = HatchGeometry::from_persisted(
        vec![hatch_loop_sample()],
        HatchPlane::default(),
        HatchStyle::Normal,
        HatchFill::Pattern(HatchPattern {
            name: "ANSI31".to_string(),
            angle: 0.5,
            scale: 1.5,
            double: true,
            lines: vec![HatchPatternLine {
                angle: 0.25,
                base_x: 1.0,
                base_y: 2.0,
                offset_x: 3.0,
                offset_y: 4.0,
                dashes: vec![1.0, -0.5, 0.25],
            }],
        }),
        Vec::new(),
        None,
        HatchPatternType::Predefined,
        [0.0, 0.0],
        None,
        Vec::new(),
    );
    assert_round_trips(&SemanticGeometry::Hatch(Box::new(pattern)));

    // A tolerance-content multileader with the `Text` content kind.
    let tolerance = mleader_with_content(MLeaderContent::Tolerance(MLeaderToleranceContent {
        text: "|0.05|A|B".to_string(),
        height: 2.5,
    }));
    assert_round_trips(&SemanticGeometry::MultiLeader(Box::new(tolerance)));

    // Radial dimension points and the synthesized display provenance.
    let radial = DimensionGeometry::from_persisted(
        DimensionDefinition {
            kind: DimensionKind::Radius,
            points: DimensionPoints::Radial {
                center: origin(),
                point_on_arc: p(2.0, 0.0, 0.0),
                leader_length: 3.0,
            },
            text_middle: origin(),
            text_rotation: 0.0,
            normal: z_axis(),
        },
        "Standard".to_string(),
        dimension_style_sample(),
        2.0,
        None,
        Vec::new(),
        TextAlignH::Left,
        DisplaySource::Synthesized,
        None,
        None,
        Vec::new(),
    );
    assert_round_trips(&SemanticGeometry::Dimension(Box::new(radial)));

    // A body with missing exact geometry keeps its reason.
    let unavailable = Body3d::from_persisted(
        BodyKind::Unknown,
        BodyExact::Unavailable {
            reason: "unparsed SAT payload".to_string(),
        },
        BodyDisplay {
            mesh: Mesh::default(),
            edges: Vec::new(),
            tolerance: None,
            precision: Precision::Analytic,
            completeness: Completeness::Missing(vec!["exact geometry".to_string()]),
        },
    );
    assert_round_trips(&SemanticGeometry::Body3d(Box::new(unavailable)));

    // An image with no clip and no file.
    let bare_image = SemanticGeometry::Image {
        origin: origin(),
        u: p(1.0, 0.0, 0.0),
        v: p(0.0, 1.0, 0.0),
        pixels: [1.0, 2.0],
        file: None,
        clip: None,
        visible: true,
        adjust: ImageAdjust::default(),
    };
    assert_round_trips(&bare_image);

    // A point cloud whose resource is unresolved (`null` on disk).
    let bare_pointcloud = SemanticGeometry::PointCloud {
        resource: None,
        transform: Transform3::identity(),
        bounds_min: origin(),
        bounds_max: origin(),
        point_count: 1,
        visible: true,
    };
    assert_round_trips(&bare_pointcloud);
}
/// ADR-0055: the value array is a fixed point; an absent key is an empty list
/// (a minor-13 insert) and an explicit `null` is refused, never guessed.
#[test]
pub(crate) fn insert_attributes_round_trip_and_absent_means_empty() {
    let with_values = insert_with_attributes_sample();
    assert_round_trips(&with_values);

    let encoded = encode(&with_values);
    let object = encoded.as_object().expect("insert object");
    assert!(object.contains_key("attributes"), "{object:?}");

    let mut bare = object.clone();
    bare.remove("attributes");
    let decoded = decode(&Value::Object(bare)).expect("a minor-13 insert decodes");
    let SemanticGeometry::Insert { attributes, .. } = decoded else {
        panic!("expected an insert");
    };
    assert!(attributes.is_empty(), "absent attributes mean no values");

    let mut nulled = object.clone();
    nulled.insert("attributes".to_string(), Value::Null);
    let error = decode(&Value::Object(nulled)).expect_err("null attributes are refused");
    assert!(error.message().contains("attributes"), "{error}");
}
pub(crate) fn mleader_with_content(content: MLeaderContent) -> MultiLeaderGeometry {
    let geometry = mleader_sample();
    // Rebuild with another content by going through the same restore path.
    MultiLeaderGeometry::from_persisted(
        geometry.style().clone(),
        geometry.style_name().to_string(),
        geometry.override_mask(),
        content,
        geometry.text().clone(),
        geometry.roots().to_vec(),
        geometry.lines().to_vec(),
        geometry.reserved().clone(),
        geometry.plane(),
        geometry.display().to_vec(),
    )
}

// ---------------------------------------------------------------------------
// Strictness.
// ---------------------------------------------------------------------------
#[test]
pub(crate) fn unknown_class_is_refused() {
    let error = decode(&serde_json::json!({ "class": "cad:Nope" })).expect_err("unknown class");
    assert!(error.message().contains("cad:Nope"), "{error}");
}
#[test]
pub(crate) fn missing_and_extra_fields_are_refused() {
    let line = encode(&SemanticGeometry::Line {
        start: origin(),
        end: p(1.0, 0.0, 0.0),
    });

    let mut missing = line.as_object().expect("object").clone();
    missing.remove("end");
    let error = decode(&Value::Object(missing)).expect_err("missing field");
    assert!(error.message().contains("end"), "{error}");

    let mut extra = line.as_object().expect("object").clone();
    extra.insert("future_field".to_string(), Value::Bool(true));
    let error = decode(&Value::Object(extra)).expect_err("extra field");
    assert!(error.message().contains("future_field"), "{error}");
}
#[test]
pub(crate) fn a_mesh_without_uvs_texture_or_pbr_decodes_to_the_bare_state() {
    // A minor-2 archive (ADR-0038 D4): the two fields this build added in minor 3
    // are simply absent; a minor-3 archive additionally has no `pbr` (ADR-0039
    // D2). That is the format's ONLY defaulting exception, so the next test also
    // proves it does not extend to a required field.
    let mut mesh = encode(&SemanticGeometry::Mesh(mesh_sample()));
    let object = mesh.as_object_mut().expect("mesh payload object");
    object.remove("uvs");
    object.remove("texture");
    object.remove("pbr");
    assert!(
        !object.contains_key("uvs")
            && !object.contains_key("texture")
            && !object.contains_key("pbr"),
        "{object:?}"
    );

    let decoded = decode(&Value::Object(object.clone())).expect("a minor-2 mesh decodes");
    let SemanticGeometry::Mesh(decoded) = decoded else {
        panic!("expected a mesh");
    };
    assert!(decoded.uvs.is_empty(), "absent uvs means no UV");
    assert_eq!(decoded.texture, None, "absent texture means none");
    assert_eq!(
        decoded.pbr, None,
        "absent pbr means the source declared none"
    );
    assert_eq!(decoded.vertices.len(), 3);
}
