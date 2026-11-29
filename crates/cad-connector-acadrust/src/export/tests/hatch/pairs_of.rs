#![allow(unused_imports, unused_macros)]
use super::*;

pub(crate) fn pairs_of(bytes: &[u8]) -> Vec<(String, String)> {
    let text = std::str::from_utf8(bytes).expect("ASCII DXF is valid UTF-8");
    let lines: Vec<&str> = text.lines().collect();
    let mut pairs = Vec::new();
    let mut index = 0;
    while index + 1 < lines.len() {
        pairs.push((
            lines[index].trim().to_string(),
            lines[index + 1].trim().to_string(),
        ));
        index += 2;
    }
    pairs
}
/// The group pairs of every `HATCH` record, in entity order.
pub(crate) fn hatch_records(bytes: &[u8]) -> Vec<Vec<(String, String)>> {
    let pairs = pairs_of(bytes);
    let mut records = Vec::new();
    let mut index = 0;
    while index < pairs.len() {
        if pairs[index] == ("0".to_string(), "HATCH".to_string()) {
            let mut record = Vec::new();
            index += 1;
            while index < pairs.len() && pairs[index].0 != "0" {
                record.push(pairs[index].clone());
                index += 1;
            }
            records.push(record);
        } else {
            index += 1;
        }
    }
    records
}
pub(crate) fn hatch_record(bytes: &[u8]) -> Vec<(String, String)> {
    hatch_records(bytes)
        .into_iter()
        .next()
        .expect("the export wrote a HATCH record")
}
pub(crate) fn values(record: &[(String, String)], code: &str) -> Vec<String> {
    record
        .iter()
        .filter(|(group, _)| group == code)
        .map(|(_, value)| value.clone())
        .collect()
}
pub(crate) fn single(record: &[(String, String)], code: &str) -> String {
    let found = values(record, code);
    assert_eq!(
        found.len(),
        1,
        "expected exactly one group {code}, got {found:?}"
    );
    found[0].clone()
}
pub(crate) fn number(record: &[(String, String)], code: &str) -> f64 {
    single(record, code)
        .parse()
        .unwrap_or_else(|_| panic!("group {code} is not a number"))
}
pub(crate) fn integer(record: &[(String, String)], code: &str) -> i64 {
    single(record, code)
        .parse()
        .unwrap_or_else(|_| panic!("group {code} is not an integer"))
}

// ---------------------------------------------------------------------------
// Domain hatch builders.
// ---------------------------------------------------------------------------
pub(crate) const EXTERNAL: u32 = HatchLoopFlags::EXTERNAL;
pub(crate) const DERIVED: u32 = HatchLoopFlags::DERIVED;
pub(crate) const POLYLINE: u32 = HatchLoopFlags::POLYLINE;
pub(crate) fn rect(x0: f64, y0: f64, x1: f64, y1: f64, flags: u32) -> HatchLoop {
    HatchLoop {
        points: vec![[x0, y0], [x1, y0], [x1, y1], [x0, y1]],
        bulges: vec![0.0; 4],
        flags: HatchLoopFlags(flags),
        source_edges: None,
    }
}
/// The four analytic line edges of a rectangle (the shape the importer keeps for
/// an edge-form path).
pub(crate) fn rect_edges(x0: f64, y0: f64, x1: f64, y1: f64) -> Vec<HatchBoundaryEdge> {
    let corners = [[x0, y0], [x1, y0], [x1, y1], [x0, y1]];
    (0..4)
        .map(|index| HatchBoundaryEdge::Line {
            start: corners[index],
            end: corners[(index + 1) % 4],
        })
        .collect()
}
pub(crate) fn with_edges(mut loop_: HatchLoop, x0: f64, y0: f64, x1: f64, y1: f64) -> HatchLoop {
    loop_.source_edges = Some(rect_edges(x0, y0, x1, y1));
    loop_
}
pub(crate) struct Spec {
    pub(crate) loops: Vec<HatchLoop>,
    pub(crate) style: HatchStyle,
    pub(crate) fill: HatchFill,
    pub(crate) seeds: Vec<[f64; 2]>,
    pub(crate) pixel_size: Option<f64>,
    pub(crate) pattern_type: cad_domain::HatchPatternType,
    pub(crate) elevation: f64,
}
impl Default for Spec {
    fn default() -> Self {
        Spec {
            loops: vec![rect(0.0, 0.0, 10.0, 10.0, EXTERNAL)],
            style: HatchStyle::Normal,
            fill: HatchFill::Solid,
            seeds: Vec::new(),
            pixel_size: None,
            pattern_type: cad_domain::HatchPatternType::Predefined,
            elevation: 0.0,
        }
    }
}
/// Build a hatch through the import constructor so no creation-path rejection
/// interferes with the export contract (styles, raw bits, seeds are all free).
pub(crate) fn build(spec: Spec) -> SemanticGeometry {
    let (hatch, _) = HatchGeometry::from_import(
        spec.loops,
        HatchPlane::new(p(0.0, 0.0, 1.0), spec.elevation),
        spec.style,
        spec.fill,
        spec.seeds,
        spec.pixel_size,
        spec.pattern_type,
    );
    SemanticGeometry::Hatch(Box::new(hatch))
}
pub(crate) fn pattern_fill(name: &str, angle: f64, scale: f64, double: bool) -> HatchFill {
    HatchFill::Pattern(HatchPattern {
        name: name.to_string(),
        angle,
        scale,
        double,
        lines: vec![HatchPatternLine {
            angle: 0.25,
            base_x: 0.5,
            base_y: 0.25,
            offset_x: 0.0,
            offset_y: 1.5,
            dashes: vec![0.5, -0.25],
        }],
    })
}
pub(crate) fn gradient_fill() -> HatchFill {
    HatchFill::Gradient(HatchGradient::TwoColor {
        name: "LINEAR".into(),
        reserved: 7,
        angle_raw: 0.75,
        shift: 0.25,
        stops: vec![
            GradientStop {
                value: 0.0,
                rgb: [255, 0, 0],
            },
            GradientStop {
                value: 1.0,
                rgb: [0, 0, 255],
            },
        ],
    })
}

// ---------------------------------------------------------------------------
// Byte-level group assertions.
// ---------------------------------------------------------------------------
#[test]
pub(crate) fn a_solid_hatch_is_written_as_a_real_hatch_with_71_zero_and_no_47() {
    let (bytes, report) = export_one(build(Spec::default()));
    assert_eq!(
        report.counts.converted, 1,
        "a hatch export always declares its conversions"
    );
    assert!(matches!(read_entities(&bytes)[0], EntityType::Hatch(_)));

    let record = hatch_record(&bytes);
    // Groups that identify the record.
    assert_eq!(single(&record, "2"), "SOLID");
    assert_eq!(integer(&record, "70"), 1, "solid fill");
    // ADR 0018 §0.4: associativity is not modelled, so 71 is always 0.
    assert_eq!(integer(&record, "71"), 0);
    assert_eq!(integer(&record, "91"), 1, "one boundary path");
    assert_eq!(
        integer(&record, "97"),
        0,
        "no boundary handles are ever written"
    );
    assert_eq!(integer(&record, "75"), 0, "Normal");
    assert_eq!(integer(&record, "76"), 1, "Predefined");
    // Elevation origin and normal.
    assert_eq!(number(&record, "30"), 0.0);
    assert_eq!(number(&record, "230"), 1.0);
    // No derived loop, so no pixel size (the writer couples the two).
    assert!(values(&record, "47").is_empty(), "47 must be absent");
    // No gradient block.
    assert!(values(&record, "450").is_empty());
}
#[test]
pub(crate) fn a_loop_without_source_edges_uses_the_polyline_path_form() {
    let (bytes, report) = export_one(build(Spec::default()));
    let record = hatch_record(&bytes);
    // 92 carries the raw external bit plus the polyline bit the path form needs.
    assert_eq!(integer(&record, "92"), (EXTERNAL | POLYLINE) as i64);
    assert_eq!(integer(&record, "72"), 0, "no bulges in this loop");
    assert_eq!(integer(&record, "73"), 1, "loops are implicitly closed");
    assert_eq!(integer(&record, "93"), 4);
    assert_eq!(values(&record, "10").len(), 5, "elevation + four vertices");
    assert!(values(&record, "42").is_empty(), "no 42 without a bulge");
    assert!(report.entries.iter().any(|entry| {
        entry.code == "export.converted.hatch" && entry.message.contains("no analytic source edges")
    }));
}
#[test]
pub(crate) fn a_loop_with_source_edges_uses_the_edge_form() {
    let spec = Spec {
        loops: vec![with_edges(
            rect(0.0, 0.0, 10.0, 10.0, EXTERNAL),
            0.0,
            0.0,
            10.0,
            10.0,
        )],
        ..Spec::default()
    };
    let (bytes, report) = export_one(build(spec));
    let record = hatch_record(&bytes);
    assert_eq!(integer(&record, "92"), EXTERNAL as i64, "no polyline bit");
    assert_eq!(integer(&record, "93"), 4, "four analytic edges");
    assert_eq!(values(&record, "72"), vec!["1"; 4], "line edges");
    // A line edge has no floating-point payload: only arcs/splines add 73/74.
    assert!(values(&record, "73").is_empty());
    assert_eq!(
        values(&record, "10").len(),
        5,
        "elevation + four start points"
    );
    assert!(
        !report
            .entries
            .iter()
            .any(|entry| entry.message.contains("sampled polyline")),
        "an analytic boundary is not a degradation"
    );
}
#[test]
pub(crate) fn group_47_appears_exactly_when_a_loop_is_derived() {
    let derived = Spec {
        loops: vec![rect(0.0, 0.0, 10.0, 10.0, EXTERNAL | DERIVED)],
        pixel_size: Some(0.25),
        ..Spec::default()
    };
    let (bytes, report) = export_one(build(derived));
    let record = hatch_record(&bytes);
    assert_eq!(
        integer(&record, "92"),
        (EXTERNAL | DERIVED | POLYLINE) as i64
    );
    assert_eq!(number(&record, "47"), 0.25);
    assert!(report
        .entries
        .iter()
        .any(|entry| entry.message.contains("group 47")));

    // A derived loop without a stored pixel size still writes 47 (the writer's
    // rule), as 0.0, and the report says the value was absent.
    let no_size = Spec {
        loops: vec![rect(0.0, 0.0, 10.0, 10.0, DERIVED)],
        ..Spec::default()
    };
    let (bytes, report) = export_one(build(no_size));
    assert_eq!(number(&hatch_record(&bytes), "47"), 0.0);
    assert!(report
        .entries
        .iter()
        .any(|entry| entry.message.contains("stored no pixel size")));

    // Without a derived loop the stored value is not written at all.
    let unused = Spec {
        pixel_size: Some(0.5),
        ..Spec::default()
    };
    let (bytes, report) = export_one(build(unused));
    assert!(values(&hatch_record(&bytes), "47").is_empty());
    assert!(report
        .entries
        .iter()
        .any(|entry| entry.message.contains("is not written")));
}
#[test]
pub(crate) fn a_pattern_hatch_writes_its_style_type_angle_scale_double_and_definition_rows() {
    let angle = 30.0_f64.to_radians();
    let spec = Spec {
        fill: pattern_fill("CUSTOM_RIDGE", angle, 2.5, true),
        style: HatchStyle::Outer,
        pattern_type: cad_domain::HatchPatternType::Custom,
        ..Spec::default()
    };
    let (bytes, report) = export_one(build(spec));
    let record = hatch_record(&bytes);

    assert_eq!(single(&record, "2"), "CUSTOM_RIDGE");
    assert_eq!(integer(&record, "70"), 0, "pattern fill, not solid");
    assert_eq!(
        integer(&record, "71"),
        0,
        "associativity is never preserved"
    );
    assert_eq!(integer(&record, "75"), 1, "Outer");
    assert_eq!(integer(&record, "76"), 2, "Custom");
    // The writer converts group 52 to degrees itself, so the domain keeps
    // radians and the file keeps the writer's convention.
    assert!((number(&record, "52") - 30.0).abs() < 1e-9);
    assert!((number(&record, "41") - 2.5).abs() < 1e-9);
    assert_eq!(integer(&record, "77"), 1, "double");
    assert_eq!(integer(&record, "78"), 1, "one definition row");
    // Rows are written **evaluated** (ADR 0018 §B.7): the file carries group
    // 41/52 *and* rows that already include them, so the written row is the
    // composed one, not the domain's pattern-space row.
    let expected_angle = 0.25 + angle;
    assert!((number(&record, "53") - expected_angle.to_degrees()).abs() < 1e-9);
    let base = [2.5 * 0.5, 2.5 * 0.25];
    assert!((number(&record, "43") - (angle.cos() * base[0] - angle.sin() * base[1])).abs() < 1e-9);
    assert!((number(&record, "44") - (angle.sin() * base[0] + angle.cos() * base[1])).abs() < 1e-9);
    let offset = [0.0, 2.5 * 1.5];
    assert!(
        (number(&record, "45") - (angle.cos() * offset[0] - angle.sin() * offset[1])).abs() < 1e-9
    );
    assert!(
        (number(&record, "46") - (angle.sin() * offset[0] + angle.cos() * offset[1])).abs() < 1e-9
    );
    assert_eq!(integer(&record, "79"), 2, "two dashes");
    assert_eq!(values(&record, "49"), vec!["1.25", "-0.625"]);
    // The exact contract: what the file says re-composes to the same families.
    let after = single_hatch(&bytes);
    let HatchFill::Pattern(after_pattern) = after.fill() else {
        panic!("expected a pattern fill");
    };
    let HatchFill::Pattern(source) = pattern_fill("CUSTOM_RIDGE", angle, 2.5, true) else {
        unreachable!()
    };
    let expected = source.families();
    let actual = after_pattern.families();
    assert_eq!(expected.len(), actual.len());
    for (a, b) in expected.iter().zip(&actual) {
        assert!((a.angle - b.angle).abs() < 1e-9, "{a:?} vs {b:?}");
        assert!((a.base[0] - b.base[0]).abs() < 1e-9, "{a:?} vs {b:?}");
        assert!((a.base[1] - b.base[1]).abs() < 1e-9, "{a:?} vs {b:?}");
        assert!((a.offset[0] - b.offset[0]).abs() < 1e-9, "{a:?} vs {b:?}");
        assert!((a.offset[1] - b.offset[1]).abs() < 1e-9, "{a:?} vs {b:?}");
        assert_eq!(a.dashes.len(), b.dashes.len());
    }
    // No clipped lines: the only 10/20 pairs are the elevation, the boundary
    // vertices and (zero) seeds.
    assert_eq!(values(&record, "98"), vec!["0"]);
    assert!(report
        .entries
        .iter()
        .any(|entry| entry.code == "export.converted.hatch"));
}
/// An in-plane rotation about world Z, applied to a hatch after import.
pub(crate) fn rotation_z(theta: f64) -> Transform3 {
    let (sin, cos) = theta.sin_cos();
    let mut matrix = Transform3::identity().matrix;
    matrix[0][0] = cos;
    matrix[0][1] = -sin;
    matrix[1][0] = sin;
    matrix[1][1] = cos;
    Transform3 { matrix }
}
