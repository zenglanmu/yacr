#![allow(unused_imports, unused_macros)]
use super::*;

/// A comparable descriptor for one exported block member.
pub(crate) fn member_descriptor(member: &EntityType) -> String {
    match member {
        EntityType::Line(l) => format!("Line {}->{}", vstr(l.start), vstr(l.end)),
        EntityType::Text(t) => format!("Text {}", t.value),
        EntityType::MText(m) => format!("Text {}", m.value),
        EntityType::PolyfaceMesh(_) => "Mesh".to_string(),
        _ => "other".to_string(),
    }
}
/// The same descriptor space for one display child.
pub(crate) fn display_descriptor(child: &SemanticGeometry) -> String {
    match child {
        SemanticGeometry::Line { start, end } => {
            format!(
                "Line {}->{}",
                vstr(Vector3::new(start.x, start.y, start.z)),
                vstr(Vector3::new(end.x, end.y, end.z))
            )
        }
        SemanticGeometry::Text { text, .. } => format!("Text {text}"),
        SemanticGeometry::Mesh(_) => "Mesh".to_string(),
        _ => "other".to_string(),
    }
}
pub(crate) fn vstr(v: Vector3) -> String {
    format!("{:.4},{:.4},{:.4}", v.x, v.y, v.z)
}
/// ADR 0017 F.1 (second leg): a picture-block dimension's re-imported `display`
/// equals the pre-export `display` member for member.
#[test]
pub(crate) fn picture_branch_display_round_trips_member_for_member() {
    let members = vec![
        SemanticGeometry::Line {
            start: p(0.0, 0.0, 0.0),
            end: p(10.0, 0.0, 0.0),
        },
        SemanticGeometry::Text {
            text: "42".to_string(),
            position: p(5.0, 1.0, 0.0),
            style: StyleId(0),
            height: 2.5,
            rotation: 0.0,
            // A real picture-block Text carries the resolved SHX font; the
            // importer resolves the exported STYLE table back to the same key.
            font: Some("txt".to_string()),
            h_align: TextAlignH::Center,
            v_align: TextAlignV::Middle,
            wrap_width: None,
            width_factor: 1.0,
            line_spacing: cad_domain::TextLineSpacing::default(),
            mirrored: false,
        },
    ];
    let dimension = DimensionGeometry::from_picture(
        aligned_definition(),
        "Standard".to_string(),
        style_values(),
        None,
        members.clone(),
    )
    .expect("from_picture");
    let db = db_with(vec![SemanticGeometry::Dimension(Box::new(dimension))]);
    let (bytes, _report) = export_db(&db);
    let reimported = import_bytes(&bytes);
    let after = dimensions(&reimported);
    assert_eq!(
        after.len(),
        1,
        "the picture dimension re-imports as a DIMENSION"
    );
    assert_eq!(
        after[0].display(),
        members.as_slice(),
        "re-imported display equals the pre-export display member for member"
    );
}
/// ADR 0017 F.1: the written group codes match the ADR's table (3, 42, 11, 1,
/// 13, 14, 10) for an aligned dimension.
#[test]
pub(crate) fn dimension_group_codes_round_trip() {
    let mut definition = aligned_definition();
    definition.text_middle = p(1.0, -2.0, 0.0);
    let dimension = DimensionGeometry::synthesized(
        definition,
        "Standard".to_string(),
        style_values(),
        Some("<> mm".to_string()),
    )
    .expect("synthesized");
    let (bytes, _report) = export_one(SemanticGeometry::Dimension(Box::new(dimension)));
    let entities = read_entities(&bytes);
    let dimension = entities
        .iter()
        .find_map(|e| match e {
            EntityType::Dimension(d) => Some(d),
            _ => None,
        })
        .expect("a DIMENSION was written");
    let base = dimension.base();
    assert_eq!(base.style_name, "Standard"); // group 3
    assert!((base.actual_measurement - 42.0).abs() < 1e-9); // group 42
    assert!((base.text_middle_point.x - 1.0).abs() < 1e-9); // group 11
    assert!((base.text_middle_point.y + 2.0).abs() < 1e-9); // group 11
    assert_eq!(base.text_override(), Some("<> mm")); // group 1
    match dimension.as_ref() {
        acadrust::entities::Dimension::Aligned(aligned) => {
            assert!((aligned.first_point.x + 21.0).abs() < 1e-9); // group 13
            assert!((aligned.second_point.x - 21.0).abs() < 1e-9); // group 14
            assert!((aligned.definition_point.y + 30.0).abs() < 1e-9); // group 10
        }
        other => panic!("expected an aligned dimension, got {other:?}"),
    }
}
/// ADR 0017 F.4 / review N3: the import→synthesis hand-off is pinned by checking
/// that an imported dimension's stored `display` is the synthesis of its own
/// stored `definition` + `style`, and that its drawn text is the measurement
/// formatted through the imported style.
///
/// This does **not** by itself prove the numbers match the pre-P5a import: both
/// paths call the one shared builder, so comparing them would be a tautology.
/// The unchanged-numbers evidence is the retained numeric synthesis tests.
#[test]
pub(crate) fn flange_dimension_display_is_the_synthesis_of_its_own_definition() {
    let imported = import_bytes(&fixture_bytes("fixtures/dxf/qcad-flange/flange.dxf"));
    let before = dimensions(&imported);
    assert!(!before.is_empty(), "the flange fixture carries DIMENSIONs");
    for dimension in &before {
        let rebuilt = DimensionGeometry::synthesized(
            dimension.definition().clone(),
            dimension.style_name().to_string(),
            dimension.style().clone(),
            dimension.text_override().map(str::to_string),
        )
        .expect("re-synthesized");
        assert_eq!(
            dimension.display(),
            rebuilt.display(),
            "display is the shared synthesis of the imported definition and style"
        );
        assert_eq!(dimension.measurement(), rebuilt.measurement());

        // Non-trivial hand-off check: the drawn text is the imported measurement
        // formatted through the imported style.
        let (prefix, suffix) = match dimension.kind() {
            DimensionKind::Radius => ("R", ""),
            DimensionKind::Diameter => ("\u{2300}", ""),
            DimensionKind::Angular2Ln | DimensionKind::Angular3Pt => ("", "\u{00B0}"),
            _ => ("", ""),
        };
        let expected = resolve_measurement_text(
            dimension.text_override(),
            prefix,
            suffix,
            dimension.measurement(),
            dimension.style(),
        );
        let drawn = dimension.display().iter().find_map(|child| match child {
            SemanticGeometry::Text { text, .. } => Some(text.clone()),
            _ => None,
        });
        assert_eq!(
            drawn.as_deref(),
            Some(expected.as_str()),
            "the drawn text must be the imported measurement through the imported style"
        );
    }
}
/// ADR 0017 A.5 / F.1: group 70 carries the subtype flag with the 0x80 (text
/// user-positioned) bit clear — our creations never user-position text.
///
/// acadrust **0.6.8** now always sets bit 32 (0x20) for a dimension it writes:
/// its comment says "the dimension's block is referenced by this dimension
/// only". That is true of the `*D…` content block this exporter generates for
/// every dimension, so the bit is correct, not a deviation. (0.6.5 had no way to
/// set it; ADR 0017 A.5 "bit 32 is not written" is superseded by this writer.)
#[test]
pub(crate) fn dimension_group_70_flags() {
    // The acadrust writer's per-kind constants: Aligned = 1, Linear = 0.
    let aligned = DimensionGeometry::synthesized(
        aligned_definition(),
        "Standard".to_string(),
        style_values(),
        None,
    )
    .expect("synthesized");
    let (bytes, _report) = export_one(SemanticGeometry::Dimension(Box::new(aligned)));
    let flags = dimension_group_70(&bytes);
    assert_eq!(flags & 0x0F, 1, "aligned subtype flag: {flags:#x}");
    assert_eq!(
        flags & 0x20,
        0x20,
        "bit 32 marks the dimension-owned block: {flags:#x}"
    );
    assert_eq!(flags & 0x80, 0, "0x80 must be clear: {flags:#x}");

    let mut linear_definition = aligned_definition();
    linear_definition.kind = DimensionKind::Linear { rotation: 0.0 };
    let linear = DimensionGeometry::synthesized(
        linear_definition,
        "Standard".to_string(),
        style_values(),
        None,
    )
    .expect("synthesized");
    let (bytes, _report) = export_one(SemanticGeometry::Dimension(Box::new(linear)));
    let flags = dimension_group_70(&bytes);
    assert_eq!(flags & 0x0F, 0, "linear subtype flag: {flags:#x}");
    assert_eq!(
        flags & 0x20,
        0x20,
        "bit 32 marks the dimension-owned block: {flags:#x}"
    );
    assert_eq!(flags & 0x80, 0, "0x80 must be clear: {flags:#x}");

    // Angular subtypes are the ones AutoCAD writes as 34/37 (2|32, 5|32) when
    // the dimension owns its `*D` block. Since acadrust 0.6.8 the writer sets
    // bit 32 itself, so the emitted flag is exactly 34 or 37 — the same shape
    // the old deviation record predicted.
    let angular_2ln = DimensionGeometry::synthesized(
        DimensionDefinition {
            kind: DimensionKind::Angular2Ln,
            points: DimensionPoints::Angular2Ln {
                line1_start: p(0.0, 0.0, 0.0),
                line1_end: p(10.0, 0.0, 0.0),
                line2_start: p(10.0, 0.0, 0.0),
                line2_end: p(10.0, 10.0, 0.0),
                arc_point: p(7.0, 2.0, 0.0),
            },
            text_middle: p(0.0, 0.0, 0.0),
            text_rotation: 0.0,
            normal: p(0.0, 0.0, 1.0),
        },
        "Standard".to_string(),
        style_values(),
        None,
    )
    .expect("synthesized");
    let (bytes, _report) = export_one(SemanticGeometry::Dimension(Box::new(angular_2ln)));
    let flags = dimension_group_70(&bytes);
    assert_eq!(
        flags, 34,
        "angular two-line subtype flag (2|32): {flags:#x}"
    );

    let angular_3pt = DimensionGeometry::synthesized(
        angular_definition(),
        "Standard".to_string(),
        style_values(),
        None,
    )
    .expect("synthesized");
    let (bytes, _report) = export_one(SemanticGeometry::Dimension(Box::new(angular_3pt)));
    let flags = dimension_group_70(&bytes);
    assert_eq!(
        flags, 37,
        "angular three-point subtype flag (5|32): {flags:#x}"
    );
}
/// P5e: group 42 is the DXF measurement unit. For an angular dimension that is
/// **radians** (the committed fixtures carry 0.785398 for 45 degrees), while the
/// drawn text stays in degrees. A degrees value written to group 42 would be a
/// silent unit corruption that no internal round trip would catch.
#[test]
pub(crate) fn angular_export_writes_group_42_in_radians_and_the_text_in_degrees() {
    let dimension = DimensionGeometry::synthesized(
        angular_definition(),
        "Standard".to_string(),
        style_values(),
        None,
    )
    .expect("synthesized");
    assert!(
        (dimension.measurement() - 90.0).abs() < 1e-9,
        "the drawn measurement is degrees: {}",
        dimension.measurement()
    );
    let (bytes, _report) = export_one(SemanticGeometry::Dimension(Box::new(dimension)));
    let entities = read_entities(&bytes);
    let dxf_dimension = entities
        .iter()
        .find_map(|e| match e {
            EntityType::Dimension(d) => Some(d),
            _ => None,
        })
        .expect("a DIMENSION was written");
    assert!(
        (dxf_dimension.base().actual_measurement - std::f64::consts::FRAC_PI_2).abs() < 1e-9,
        "group 42 is 90 degrees in radians: {}",
        dxf_dimension.base().actual_measurement
    );
    let drawn = read_block_members(&bytes, &dxf_dimension.base().block_name)
        .iter()
        .find_map(|member| match member {
            EntityType::MText(text) => Some(text.value.clone()),
            EntityType::Text(text) => Some(text.value.clone()),
            _ => None,
        })
        .expect("the content block carries the measurement text");
    assert!(
        drawn.contains("90"),
        "the drawn text stays in degrees: {drawn}"
    );
}
/// ADR 0017 F.1 / review B2: an Ordinate dimension's written group 42 equals the
/// drawn text, with a datum that is not at the origin (the pre-fix synthesis
/// drew `|feature.x|` while the writer recomputes `|feature - datum|`).
#[test]
pub(crate) fn ordinate_export_group_42_matches_the_drawn_text() {
    let definition = DimensionDefinition {
        kind: DimensionKind::Ordinate { x_ordinate: true },
        points: DimensionPoints::Ordinate {
            feature: p(15.0, 8.0, 0.0),
            leader_end: p(15.0, 12.0, 0.0),
            base: p(5.0, 5.0, 0.0),
        },
        text_middle: p(0.0, 0.0, 0.0),
        text_rotation: 0.0,
        normal: p(0.0, 0.0, 1.0),
    };
    let dimension =
        DimensionGeometry::synthesized(definition, "Standard".to_string(), style_values(), None)
            .expect("synthesized");
    assert!(
        (dimension.measurement() - 10.0).abs() < 1e-9,
        "datum-relative measurement = {}",
        dimension.measurement()
    );
    let (bytes, _report) = export_one(SemanticGeometry::Dimension(Box::new(dimension.clone())));
    let entities = read_entities(&bytes);
    let dxf_dimension = entities
        .iter()
        .find_map(|e| match e {
            EntityType::Dimension(d) => Some(d),
            _ => None,
        })
        .expect("a DIMENSION was written");
    let base = dxf_dimension.base();
    assert!(
        (base.actual_measurement - 10.0).abs() < 1e-9,
        "written group 42 = {}",
        base.actual_measurement
    );
    let drawn = dimension
        .display()
        .iter()
        .find_map(|child| match child {
            SemanticGeometry::Text { text, .. } => Some(text.clone()),
            _ => None,
        })
        .expect("text child");
    assert_eq!(drawn, "10.0000", "the drawn text must equal group 42");
    // The x-ordinate flag (0x40) is written.
    let flags = dimension_group_70(&bytes);
    assert_eq!(flags & 0x40, 0x40, "x-ordinate flag: {flags:#x}");
}
/// Read the members of a named block from exported bytes.
pub(crate) fn read_block_members(bytes: &[u8], block_name: &str) -> Vec<EntityType> {
    let document = DxfReader::from_reader(Cursor::new(bytes.to_vec()))
        .unwrap()
        .read()
        .unwrap();
    document
        .entities_in_block(block_name)
        .cloned()
        .collect::<Vec<_>>()
}
/// P5b (ADR 0017 B.2(b)): the exported DIMSTYLE record carries the snapshot-only
/// values too, not just the display-driving subset, so a re-reader resolves
/// group 3 without falling back to its own `Standard`.
#[test]
pub(crate) fn dimension_dimstyle_record_carries_the_snapshot_only_values() {
    let definition = aligned_definition();
    let dimension =
        DimensionGeometry::synthesized(definition, "Standard".to_string(), style_values(), None)
            .expect("synthesized");
    let (bytes, _report) = export_one(SemanticGeometry::Dimension(Box::new(dimension)));
    let document = DxfReader::from_reader(Cursor::new(bytes))
        .unwrap()
        .read()
        .unwrap();
    let style = document
        .dim_styles
        .get("Standard")
        .expect("the DIMSTYLE record is written");
    // B.2(a): the resolved snapshot.
    assert!((style.dimtxt - 2.5).abs() < 1e-9);
    assert!((style.dimasz - 2.5).abs() < 1e-9);
    // B.2(b): carried for export fidelity (from the pinned metric Standard).
    assert_eq!(style.dimlunit, 2);
    assert_eq!(style.dimdsep, 46);
    assert!(style.dimtih, "the corrected DIMTIH row");
    assert!(style.dimtoh, "the corrected DIMTOH row");
    assert!(style.dimtofl, "DIMTOFL is a single pinned value");
    assert!((style.dimdli - 3.75).abs() < 1e-9);
}
