#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn a_rotated_pattern_writes_the_raw_rows_and_the_rotated_hatch_angle() {
    // ADR U-1/U-7: the writer emits the *definition*, never `families()` output.
    // A hatch rotated after import keeps its raw definition rows and records the
    // rotation in group 52 only. Writing `families()` instead would bake the
    // angle and scale into the rows and, with `77=1`, double the row count.
    let angle = 10.0_f64.to_radians();
    let spec = Spec {
        fill: pattern_fill("CUSTOM_RIDGE", angle, 2.5, true),
        pattern_type: cad_domain::HatchPatternType::Custom,
        ..Spec::default()
    };
    let SemanticGeometry::Hatch(hatch) = build(spec) else {
        panic!("expected a hatch geometry");
    };
    let rotated = hatch
        .transformed(&rotation_z(25.0_f64.to_radians()))
        .expect("an in-plane rotation is a similarity");
    let (bytes, report) = export_one(SemanticGeometry::Hatch(Box::new(rotated.clone())));
    let record = hatch_record(&bytes);

    // Group 52 carries the rotated hatch-level angle; group 41 is untouched.
    assert!((number(&record, "52") - (10.0 + 25.0)).abs() < 1e-9);
    assert!((number(&record, "41") - 2.5).abs() < 1e-9);
    // One raw row, not the two families a `double` pattern composes to.
    assert_eq!(integer(&record, "78"), 1, "raw definition rows only");
    assert_eq!(integer(&record, "77"), 1, "the raw double flag");
    // The row carries the rotated, scaled definition (rows are evaluated in the
    // file, ADR 0018 §B.7) — but still exactly one row, not the two families a
    // `double` pattern composes to.
    let composed = (10.0 + 25.0_f64).to_radians();
    assert!((number(&record, "53") - (0.25 + composed).to_degrees()).abs() < 1e-9);
    let base = [2.5 * 0.5, 2.5 * 0.25];
    assert!(
        (number(&record, "43") - (composed.cos() * base[0] - composed.sin() * base[1])).abs()
            < 1e-9
    );
    assert!(
        (number(&record, "44") - (composed.sin() * base[0] + composed.cos() * base[1])).abs()
            < 1e-9
    );
    assert!((number(&record, "45") + composed.sin() * 2.5 * 1.5).abs() < 1e-9);
    assert!((number(&record, "46") - composed.cos() * 2.5 * 1.5).abs() < 1e-9);
    assert_eq!(values(&record, "49"), vec!["1.25", "-0.625"]);
    // The rotated hatch's own families come back out of the written record.
    let after = single_hatch(&bytes);
    let HatchFill::Pattern(after_pattern) = after.fill() else {
        panic!("expected a pattern fill");
    };
    let HatchFill::Pattern(rotated_pattern) = rotated.fill() else {
        panic!("expected a pattern fill");
    };
    assert_eq!(
        after_pattern.families().len(),
        rotated_pattern.families().len()
    );
    for (a, b) in rotated_pattern
        .families()
        .iter()
        .zip(&after_pattern.families())
    {
        assert!((a.angle - b.angle).abs() < 1e-9, "{a:?} vs {b:?}");
        assert!((a.base[0] - b.base[0]).abs() < 1e-9, "{a:?} vs {b:?}");
        assert!((a.offset[1] - b.offset[1]).abs() < 1e-9, "{a:?} vs {b:?}");
    }
    assert!(report.entries.iter().any(|entry| {
        entry.code == "export.converted.hatch" && entry.message.contains("1 definition row")
    }));
}
#[test]
pub(crate) fn seeds_are_written_after_the_98_count() {
    let spec = Spec {
        seeds: vec![[1.5, 2.5], [3.0, 4.0]],
        ..Spec::default()
    };
    let (bytes, _) = export_one(build(spec));
    let record = hatch_record(&bytes);
    assert_eq!(integer(&record, "98"), 2);
    let foot = record
        .iter()
        .position(|(group, value)| group == "98" && value == "2")
        .expect("seed count");
    let tail: Vec<(String, String)> = record[foot + 1..].to_vec();
    assert_eq!(
        tail,
        vec![
            ("10".to_string(), "1.5".to_string()),
            ("20".to_string(), "2.5".to_string()),
            ("10".to_string(), "3.0".to_string()),
            ("20".to_string(), "4.0".to_string()),
        ],
        "the seed points follow the 98 count"
    );
}
#[test]
pub(crate) fn the_gradient_block_is_written_exactly_for_a_gradient_fill() {
    let (solid_bytes, _) = export_one(build(Spec::default()));
    let solid = hatch_record(&solid_bytes);
    for code in [
        "450", "451", "460", "461", "452", "462", "453", "463", "470",
    ] {
        assert!(
            values(&solid, code).is_empty(),
            "a solid fill must not write group {code}"
        );
    }

    let spec = Spec {
        fill: gradient_fill(),
        ..Spec::default()
    };
    let (bytes, report) = export_one(build(spec));
    let record = hatch_record(&bytes);
    assert_eq!(
        integer(&record, "71"),
        0,
        "associativity is never preserved"
    );
    assert_eq!(integer(&record, "70"), 1, "a gradient is a solid fill");
    assert_eq!(integer(&record, "450"), 1);
    assert_eq!(integer(&record, "451"), 7, "reserved value round-trips");
    assert!(
        (number(&record, "460") - 0.75).abs() < 1e-12,
        "opaque angle"
    );
    assert!((number(&record, "461") - 0.25).abs() < 1e-12);
    assert_eq!(integer(&record, "452"), 0, "two-colour gradient");
    assert_eq!(integer(&record, "453"), 2);
    assert_eq!(values(&record, "463"), vec!["0.0", "1.0"]);
    assert_eq!(values(&record, "470"), vec!["LINEAR"]);
    // 63 + 421 per stop: the RGB payload survives, the names cannot.
    assert_eq!(values(&record, "63").len(), 2);
    assert_eq!(values(&record, "421").len(), 2);
    assert!(report.entries.iter().any(|entry| {
        entry.code == "export.converted.hatch" && entry.message.contains("colour names")
    }));
}

// ---------------------------------------------------------------------------
// Import -> export -> import round trips.
// ---------------------------------------------------------------------------
pub(crate) fn single_hatch(bytes: &[u8]) -> HatchGeometry {
    let database = import_bytes(bytes);
    let found = database
        .entities()
        .find_map(|entity| match &entity.geometry {
            SemanticGeometry::Hatch(hatch) => Some(hatch.as_ref().clone()),
            _ => None,
        })
        .expect("the export re-imports as a HATCH");
    found
}
#[test]
pub(crate) fn a_pattern_hatch_round_trips_style_type_seeds_bits_and_rows() {
    let spec = Spec {
        loops: vec![
            with_edges(rect(0.0, 0.0, 10.0, 10.0, EXTERNAL), 0.0, 0.0, 10.0, 10.0),
            with_edges(rect(2.0, 2.0, 8.0, 8.0, 0), 2.0, 2.0, 8.0, 8.0),
        ],
        style: HatchStyle::Outer,
        fill: pattern_fill("CUSTOM_RIDGE", 0.5, 2.5, true),
        seeds: vec![[1.5, 2.5], [3.0, 4.0]],
        pattern_type: cad_domain::HatchPatternType::Custom,
        elevation: 2.0,
        ..Spec::default()
    };
    let (bytes, _) = export_one(build(spec));
    let after = single_hatch(&bytes);

    assert_eq!(after.style(), HatchStyle::Outer);
    assert_eq!(after.pattern_type(), cad_domain::HatchPatternType::Custom);
    assert_eq!(after.seeds(), &[[1.5, 2.5], [3.0, 4.0]]);
    assert_eq!(after.loops().len(), 2);
    assert_eq!(after.loops()[0].flags.bits(), EXTERNAL, "raw 92 bits");
    assert_eq!(after.loops()[1].flags.bits(), 0);
    assert!((after.plane().elevation - 2.0).abs() < 1e-9);
    let HatchFill::Pattern(pattern) = after.fill() else {
        panic!("expected a pattern fill, got {:?}", after.fill());
    };
    assert_eq!(pattern.name, "CUSTOM_RIDGE");
    assert!((pattern.angle - 0.5).abs() < 1e-12);
    assert!((pattern.scale - 2.5).abs() < 1e-12);
    assert!(pattern.double);
    assert_eq!(pattern.lines.len(), 1);
    let row = &pattern.lines[0];
    assert!((row.angle - 0.25).abs() < 1e-12);
    assert!((row.base_x - 0.5).abs() < 1e-12);
    assert!((row.base_y - 0.25).abs() < 1e-12);
    assert!((row.offset_x - 0.0).abs() < 1e-12);
    assert!((row.offset_y - 1.5).abs() < 1e-12);
    assert_eq!(row.dashes, vec![0.5, -0.25]);
    // The analytic edges are still analytic (the export did not resample them).
    assert_eq!(
        after.loops()[0].source_edges.as_ref().map(Vec::len),
        Some(4)
    );
}
#[test]
pub(crate) fn a_gradient_hatch_round_trips_its_name_reserved_angle_and_stops() {
    let spec = Spec {
        fill: gradient_fill(),
        ..Spec::default()
    };
    let (bytes, _) = export_one(build(spec));
    let after = single_hatch(&bytes);
    let HatchFill::Gradient(gradient) = after.fill() else {
        panic!("expected a gradient fill, got {:?}", after.fill());
    };
    match gradient {
        HatchGradient::TwoColor {
            name,
            reserved,
            angle_raw,
            shift,
            stops,
        } => {
            assert_eq!(name, "LINEAR");
            assert_eq!(*reserved, 7);
            assert!((*angle_raw - 0.75).abs() < 1e-12);
            assert!((*shift - 0.25).abs() < 1e-12);
            assert_eq!(stops.len(), 2);
            assert!((stops[0].value - 0.0).abs() < 1e-12);
            assert_eq!(stops[0].rgb, [255, 0, 0]);
            assert_eq!(stops[1].rgb, [0, 0, 255]);
        }
        other => panic!("expected a two-colour gradient, got {other:?}"),
    }
}

// ---------------------------------------------------------------------------
// Fixture round trips (ADR G.3).
// ---------------------------------------------------------------------------
pub(crate) fn fixture_bytes(path: &str) -> Arc<[u8]> {
    let root = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let bytes = std::fs::read(root.join(path)).expect("fixture readable");
    Arc::from(bytes.into_boxed_slice())
}
pub(crate) fn all_hatches(database: &DrawingDatabase) -> Vec<&HatchGeometry> {
    database
        .entities()
        .filter_map(|entity| match &entity.geometry {
            SemanticGeometry::Hatch(hatch) => Some(hatch.as_ref()),
            SemanticGeometry::Compound(_) => panic!("a hatch imported/exported as a Compound"),
            _ => None,
        })
        .collect()
}
pub(crate) fn sorted_loop_counts(database: &DrawingDatabase) -> Vec<usize> {
    let mut counts: Vec<usize> = all_hatches(database)
        .iter()
        .map(|hatch| hatch.loops().len())
        .collect();
    counts.sort_unstable();
    counts
}
pub(crate) fn assert_hatch_type_keys(database: &DrawingDatabase) {
    for entity in database.entities() {
        if matches!(entity.geometry, SemanticGeometry::Hatch(_)) {
            assert_eq!(entity.object.type_key, "AcDbHatch");
        }
    }
}
#[test]
pub(crate) fn flange_hatches_survive_the_export_as_hatches() {
    let imported = import_bytes(&fixture_bytes("fixtures/dxf/qcad-flange/flange.dxf"));
    let before = sorted_loop_counts(&imported);
    assert_eq!(before, vec![1, 5, 6, 7, 7, 8]);
    assert_hatch_type_keys(&imported);
    assert_eq!(all_hatches(&imported).len(), 6, "all six stay first-class");

    // Five of the six flange hatches live in the `Title` block, which is only
    // referenced from paper-space layouts; v1 exports model space, so only the
    // model-space hatch is written and the unreferenced block is declared.
    let (bytes, report) = export_db(&imported);
    assert_eq!(hatch_records(&bytes).len(), 1);
    assert!(report
        .entries
        .iter()
        .any(|entry| entry.code == "export.dropped.unreferenced_block"));
    let reimported = import_bytes(&bytes);
    assert_eq!(sorted_loop_counts(&reimported), vec![1]);
    assert_hatch_type_keys(&reimported);

    // The model-space hatch is the `76=0` one carrying `78=1`: it keeps its
    // definition row, name, scale and pattern type.
    let user_defined: Vec<&HatchGeometry> = all_hatches(&reimported)
        .into_iter()
        .filter(|hatch| hatch.pattern_type() == cad_domain::HatchPatternType::UserDefined)
        .collect();
    assert_eq!(user_defined.len(), 1);
    let HatchFill::Pattern(pattern) = user_defined[0].fill() else {
        panic!("expected the user-defined hatch to stay a pattern");
    };
    assert_eq!(pattern.name, "ANSI31");
    assert_eq!(pattern.lines.len(), 1, "78=1 is written back");
    assert!((pattern.scale - 0.5).abs() < 1e-12);
}
#[test]
pub(crate) fn isometric_grid_solid_hatch_survives_the_export() {
    let imported = import_bytes(&fixture_bytes(
        "fixtures/dxf/qcad-examples/isometric_grid.dxf",
    ));
    let before = sorted_loop_counts(&imported);
    assert_eq!(before, vec![1, 9]);

    let (bytes, _) = export_db(&imported);
    assert_eq!(hatch_records(&bytes).len(), 2);
    let reimported = import_bytes(&bytes);
    assert_eq!(sorted_loop_counts(&reimported), before);
    assert_hatch_type_keys(&reimported);
    // The nine-loop SOLID is a pattern-free solid with no definition rows.
    let nine = all_hatches(&reimported)
        .into_iter()
        .find(|hatch| hatch.loops().len() == 9)
        .expect("the nine-loop hatch");
    assert!(matches!(nine.fill(), HatchFill::Solid));
}
/// ADR G.4/N5: every committed QCAD fixture is style `75=0`, so the `Outer` and
/// `Ignore` styles can only be exercised by a synthetic drawing. This fixture
/// carries a three-level nested set twice (one `Outer`, one `Ignore`) and two
/// disjoint outer loops.
#[test]
pub(crate) fn the_multi_style_fixture_imports_fills_and_round_trips() {
    let imported = import_bytes(&fixture_bytes("fixtures/dxf/hatch-styles/multi-style.dxf"));
    let hatches = all_hatches(&imported);
    assert_eq!(hatches.len(), 3);
    assert_hatch_type_keys(&imported);

    let mut styles: Vec<HatchStyle> = hatches.iter().map(|hatch| hatch.style()).collect();
    styles.sort_by_key(|style| format!("{style:?}"));
    assert_eq!(
        styles,
        vec![HatchStyle::Ignore, HatchStyle::Normal, HatchStyle::Outer]
    );

    // The nested set is three levels deep; the disjoint hatch has two loops.
    let mut counts: Vec<usize> = hatches.iter().map(|hatch| hatch.loops().len()).collect();
    counts.sort_unstable();
    assert_eq!(counts, vec![2, 3, 3]);

    // Style semantics on the real file: Normal 64 + 4, Outer 64, Ignore 100.
    let area_by_style = |style: HatchStyle| -> f64 {
        let hatch = hatches
            .iter()
            .find(|hatch| hatch.style() == style)
            .expect("style present");
        display_area(hatch)
    };
    assert!((area_by_style(HatchStyle::Outer) - 6400.0).abs() < 1e-6);
    assert!((area_by_style(HatchStyle::Ignore) - 10_000.0).abs() < 1e-6);
    assert!((area_by_style(HatchStyle::Normal) - 200.0).abs() < 1e-6);

    let (bytes, _) = export_db(&imported);
    assert_eq!(hatch_records(&bytes).len(), 3);
    let reimported = import_bytes(&bytes);
    let mut after: Vec<HatchStyle> = all_hatches(&reimported)
        .iter()
        .map(|hatch| hatch.style())
        .collect();
    after.sort_by_key(|style| format!("{style:?}"));
    assert_eq!(after, styles, "75 round-trips");
    assert_eq!(sorted_loop_counts(&reimported), counts);
    assert_hatch_type_keys(&reimported);
}
pub(crate) fn display_area(hatch: &HatchGeometry) -> f64 {
    hatch
        .display()
        .iter()
        .map(|geometry| match geometry {
            SemanticGeometry::Mesh(mesh) => mesh
                .triangles
                .iter()
                .map(|triangle| {
                    let a = mesh.vertices[triangle[0] as usize];
                    let b = mesh.vertices[triangle[1] as usize];
                    let c = mesh.vertices[triangle[2] as usize];
                    let ab = [b.x - a.x, b.y - a.y, b.z - a.z];
                    let ac = [c.x - a.x, c.y - a.y, c.z - a.z];
                    let cross = [
                        ab[1] * ac[2] - ab[2] * ac[1],
                        ab[2] * ac[0] - ab[0] * ac[2],
                        ab[0] * ac[1] - ab[1] * ac[0],
                    ];
                    (cross[0] * cross[0] + cross[1] * cross[1] + cross[2] * cross[2]).sqrt() / 2.0
                })
                .sum(),
            _ => 0.0,
        })
        .sum()
}

// ---------------------------------------------------------------------------
// Pattern origin (the HATCHEDIT ORIGIN phase displacement).
// ---------------------------------------------------------------------------
