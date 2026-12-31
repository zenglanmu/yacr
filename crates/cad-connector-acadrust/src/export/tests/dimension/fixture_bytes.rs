#![allow(unused_imports, unused_macros)]
use super::*;

pub(crate) fn fixture_bytes(path: &str) -> Arc<[u8]> {
    let root = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let bytes = std::fs::read(root.join(path)).expect("fixture readable");
    Arc::from(bytes.into_boxed_slice())
}
pub(crate) fn dimensions(db: &DrawingDatabase) -> Vec<DimensionGeometry> {
    db.entities()
        .filter_map(|e| match &e.geometry {
            SemanticGeometry::Dimension(d) => Some((**d).clone()),
            _ => None,
        })
        .collect()
}
pub(crate) fn style_values() -> DimensionStyleValues {
    DimensionStyleValues {
        text_format: Default::default(),
        arrow_size: 2.5,
        ext_offset: 0.625,
        ext_beyond: 1.25,
        text_height: 2.5,
        text_gap: 0.625,
        center_mark: 0.0,
        dim_line_increment: 3.75,
        text_vertical: 1,
        text_vertical_position: 0.0,
        suppress_ext1: false,
        suppress_ext2: false,
        suppress_dim1: false,
        suppress_dim2: false,
        linear_factor: 1.0,
        decimals: 4,
        rounding: 0.0,
        postfix: String::new(),
        zero_suppression: 0,
        linear_unit_format: 2,
        decimal_separator: 46,
        text_style_name: "Standard".to_string(),
        text_style: StyleId(0),
        text_font: None,
    }
}
pub(crate) fn aligned_definition() -> DimensionDefinition {
    DimensionDefinition {
        kind: DimensionKind::Aligned,
        points: DimensionPoints::Linear {
            first: p(-21.0, 0.0, 0.0),
            second: p(21.0, 0.0, 0.0),
            dimension_line: p(-21.0, -30.0, 0.0),
        },
        text_middle: p(0.0, 0.0, 0.0),
        text_rotation: 0.0,
        normal: p(0.0, 0.0, 1.0),
    }
}
pub(crate) fn angular_definition() -> DimensionDefinition {
    DimensionDefinition {
        kind: DimensionKind::Angular3Pt,
        points: DimensionPoints::Angular3Pt {
            vertex: p(0.0, 0.0, 0.0),
            first: p(10.0, 0.0, 0.0),
            second: p(0.0, 10.0, 0.0),
            arc_point: p(5.0, 5.0, 0.0),
        },
        text_middle: p(0.0, 0.0, 0.0),
        text_rotation: 0.0,
        normal: p(0.0, 0.0, 1.0),
    }
}
/// A rounded, order-stable rendering of a dimension's definition points plus its
/// group-11 middle point and group-53 rotation, for round-trip comparison.
pub(crate) fn rounded_definition(d: &DimensionGeometry) -> String {
    let r = |p: Point3| format!("{:.6},{:.6},{:.6}", p.x, p.y, p.z);
    let definition = d.definition();
    let points = match &definition.points {
        DimensionPoints::Linear {
            first,
            second,
            dimension_line,
        } => format!("Linear {} {} {}", r(*first), r(*second), r(*dimension_line)),
        DimensionPoints::Radial {
            center,
            point_on_arc,
            leader_length,
        } => format!(
            "Radial {} {} {:.6}",
            r(*center),
            r(*point_on_arc),
            leader_length
        ),
        DimensionPoints::Angular2Ln {
            line1_start,
            line1_end,
            line2_start,
            line2_end,
            arc_point,
        } => format!(
            "Angular2Ln {} {} {} {} {}",
            r(*line1_start),
            r(*line1_end),
            r(*line2_start),
            r(*line2_end),
            r(*arc_point)
        ),
        DimensionPoints::Angular3Pt {
            vertex,
            first,
            second,
            arc_point,
        } => format!(
            "Angular3Pt {} {} {} {}",
            r(*vertex),
            r(*first),
            r(*second),
            r(*arc_point)
        ),
        DimensionPoints::Ordinate {
            feature,
            leader_end,
            base,
        } => format!("Ordinate {} {} {}", r(*feature), r(*leader_end), r(*base)),
        DimensionPoints::ArcLength {
            center,
            first_extension,
            second_extension,
            arc_point,
            first_leader,
            second_leader,
        } => format!(
            "ArcLength {} {} {} {} {} {}",
            r(*center),
            r(*first_extension),
            r(*second_extension),
            r(*arc_point),
            r(*first_leader),
            r(*second_leader)
        ),
        DimensionPoints::LargeRadial {
            definition,
            chord,
            override_center,
            jog,
        } => format!(
            "LargeRadial {} {} {} {}",
            r(*definition),
            r(*chord),
            r(*override_center),
            r(*jog)
        ),
    };
    format!(
        "{} | 11={} | 53={:.6}",
        points,
        r(definition.text_middle),
        definition.text_rotation
    )
}
/// The `(group 70, group 42)` pairs of every DIMENSION record in draw order.
pub(crate) fn dimension_records(bytes: &[u8]) -> Vec<(i64, f64)> {
    let text = String::from_utf8_lossy(bytes);
    let lines: Vec<&str> = text.lines().collect();
    let mut records = Vec::new();
    let mut i = 0;
    while i + 1 < lines.len() {
        if lines[i].trim() == "0" && lines[i + 1].trim() == "DIMENSION" {
            let mut flags = None;
            let mut measurement = None;
            let mut j = i + 2;
            while j + 1 < lines.len() {
                let code = lines[j].trim();
                if code == "0" {
                    break;
                }
                match code {
                    "70" if flags.is_none() => {
                        flags = Some(lines[j + 1].trim().parse().expect("group 70 integer"))
                    }
                    "42" => {
                        measurement = Some(lines[j + 1].trim().parse().expect("group 42 double"))
                    }
                    _ => {}
                }
                j += 2;
            }
            records.push((
                flags.expect("DIMENSION group 70"),
                measurement.expect("DIMENSION group 42"),
            ));
        }
        i += 1;
    }
    records
}
/// The group-70 type flags of the first DIMENSION record in the ENTITIES section.
pub(crate) fn dimension_group_70(bytes: &[u8]) -> i64 {
    let text = String::from_utf8_lossy(bytes);
    let lines: Vec<&str> = text.lines().collect();
    let mut i = 0;
    while i + 1 < lines.len() {
        if lines[i].trim() == "0" && lines[i + 1].trim() == "DIMENSION" {
            let mut j = i + 2;
            while j + 1 < lines.len() {
                let code = lines[j].trim();
                if code == "0" {
                    break;
                }
                if code == "70" {
                    return lines[j + 1].trim().parse().expect("group 70 is an integer");
                }
                j += 2;
            }
        }
        i += 1;
    }
    panic!("no DIMENSION group 70 found in the exported bytes");
}
/// ADR 0017 F.1: the block-less DIMENSION fixture survives an export/re-import
/// as a DIMENSION, with kind, definition points, style name and text override
/// preserved.
#[test]
pub(crate) fn blockless_dimensions_round_trip_as_dimensions() {
    let imported = import_bytes(&fixture_bytes("fixtures/dxf/qcad-flange/flange.dxf"));
    let before = dimensions(&imported);
    assert!(!before.is_empty(), "the flange fixture carries DIMENSIONs");

    let (bytes, report) = export_db(&imported);
    let reimported = import_bytes(&bytes);
    let after = dimensions(&reimported);

    assert_eq!(
        after.len(),
        before.len(),
        "every dimension survives the round trip as a DIMENSION"
    );
    // Compare as multisets of (kind, rounded measurement, style name,
    // definition points + group-11/group-53, text override).
    let key = |d: &DimensionGeometry| {
        (
            format!("{:?}", d.kind()),
            (d.measurement() * 1e6).round() as i64,
            d.style_name().to_string(),
            rounded_definition(d),
            d.text_override().map(str::to_string),
        )
    };
    let mut a: Vec<_> = before.iter().map(key).collect();
    let mut b: Vec<_> = after.iter().map(key).collect();
    a.sort();
    b.sort();
    assert_eq!(
        a, b,
        "kind/measurement/style/definition-points/override preserved"
    );
    assert!(
        report.counts.converted >= before.len(),
        "each dimension is recorded as converted"
    );
}
/// P5e re-verified against acadrust 0.6.5: the committed QCAD fixture's angular
/// dimensions (group 70 = `34`/`162`, group 42 in **radians**) survive
/// import→export→re-import with kind, style and measurement, and the re-exported
/// group 42 is still the radian value.
///
/// This fixture's dimensions are **block members** placed by INSERTs, so the
/// definition points are block-local before and world-space after the export
/// (INSERT expansion bakes the placement, a documented lossy export behaviour);
/// point preservation is asserted by the block-less flange test instead.
#[test]
pub(crate) fn qcad_angular_dimensions_round_trip_with_radian_group_42() {
    let is_angular = |d: &DimensionGeometry| {
        matches!(
            d.kind(),
            DimensionKind::Angular2Ln | DimensionKind::Angular3Pt
        )
    };
    let imported = import_bytes(&fixture_bytes("fixtures/dxf/qcad-examples/entities.dxf"));
    let before: Vec<_> = dimensions(&imported)
        .into_iter()
        .filter(is_angular)
        .collect();
    assert!(
        !before.is_empty(),
        "the QCAD fixture carries angular dimensions"
    );

    let (bytes, _report) = export_db(&imported);
    let reimported = import_bytes(&bytes);
    let after: Vec<_> = dimensions(&reimported)
        .into_iter()
        .filter(is_angular)
        .collect();
    assert_eq!(
        after.len(),
        before.len(),
        "every angular dimension survives the round trip"
    );

    let key = |d: &DimensionGeometry| {
        (
            format!("{:?}", d.kind()),
            (d.measurement() * 1e6).round() as i64,
            d.style_name().to_string(),
        )
    };
    let mut a: Vec<_> = before.iter().map(key).collect();
    let mut b: Vec<_> = after.iter().map(key).collect();
    a.sort();
    b.sort();
    assert_eq!(a, b, "kind/measurement/style preserved");

    // The written group 42 must stay in radians: every angular DIMENSION record
    // carries one of the imported measurements converted with `to_radians`.
    let mut written: Vec<i64> = dimension_records(&bytes)
        .into_iter()
        .filter(|(flags, _)| matches!(flags & 0x0F, 2 | 5))
        .map(|(_, measurement)| (measurement * 1e6).round() as i64)
        .collect();
    let mut expected: Vec<i64> = before
        .iter()
        .map(|d| (d.measurement().to_radians() * 1e6).round() as i64)
        .collect();
    written.sort();
    expected.sort();
    assert_eq!(
        written, expected,
        "angular group 42 is written in radians for every subtype"
    );
}
/// ADR 0017 F.1: the ExportReport carries the declared shape (content block,
/// DIMSTYLE record, group 42, and the 51/52/71/72 + bit-32 dispositions).
#[test]
pub(crate) fn dimension_export_report_declares_its_shape() {
    let definition = aligned_definition();
    let dimension =
        DimensionGeometry::synthesized(definition, "Standard".to_string(), style_values(), None)
            .expect("synthesized");
    let (_bytes, report) = export_one(SemanticGeometry::Dimension(Box::new(dimension)));

    // Each conversion reason is its own entry under the same code.
    let text = report
        .entries
        .iter()
        .filter(|e| e.code == "export.converted.dimension")
        .map(|e| e.message.as_str())
        .collect::<Vec<_>>()
        .join("\n");
    assert!(!text.is_empty(), "a dimension conversion entry exists");
    for needle in [
        "content block",
        "group 42",
        "DIMSTYLE record",
        "group 51/52",
        "group 71/72",
        "group 70 bit 32",
        "bit 128",
        "ACAD_DIMASSOC",
        "NOT-IMPLEMENTED",
    ] {
        assert!(
            text.contains(needle),
            "report message missing '{needle}': {text}"
        );
    }
}
/// ADR 0017 A.3 / review N1: the export forces the world-Z normal, so a `-Z`
/// extrusion dimension's group 210 is dropped and declared in the report.
#[test]
pub(crate) fn negative_z_normal_reports_the_group_210_drop() {
    let mut definition = aligned_definition();
    definition.normal = p(0.0, 0.0, -1.0);
    let dimension =
        DimensionGeometry::synthesized(definition, "Standard".to_string(), style_values(), None)
            .expect("synthesized");
    let (_bytes, report) = export_one(SemanticGeometry::Dimension(Box::new(dimension)));
    let text = report
        .entries
        .iter()
        .filter(|e| e.code == "export.converted.dimension")
        .map(|e| e.message.as_str())
        .collect::<Vec<_>>()
        .join("\n");
    assert!(
        text.contains("group 210"),
        "the report must declare the group 210 drop: {text}"
    );
}
/// ADR 0017 F.1: the generated content block's members are the `display`
/// children, and the DIMENSION references it (group 2) with group 42 written.
#[test]
pub(crate) fn dimension_content_block_matches_display() {
    let definition = aligned_definition();
    let dimension = DimensionGeometry::synthesized(
        definition.clone(),
        "Standard".to_string(),
        style_values(),
        None,
    )
    .expect("synthesized");
    let display = dimension.display().to_vec();
    let (bytes, _report) = export_one(SemanticGeometry::Dimension(Box::new(dimension)));

    // Read back with our own reader: a DIMENSION with a block name, a written
    // measurement, and a block whose members are the display children.
    let entities = read_entities(&bytes);
    let dxf_dimension = entities
        .iter()
        .find_map(|e| match e {
            EntityType::Dimension(d) => Some(d),
            _ => None,
        })
        .expect("a DIMENSION was written");
    let base = dxf_dimension.base();
    assert!(!base.block_name.is_empty(), "group 2 block name written");
    assert!(
        (base.actual_measurement - 42.0).abs() < 1e-9,
        "group 42 measurement written: {}",
        base.actual_measurement
    );
    assert_eq!(base.style_name, "Standard", "group 3 style name written");

    // The content block exists and holds the display members, member for
    // member (not just the same count).
    let members = read_block_members(&bytes, &base.block_name);
    let expected: Vec<String> = display.iter().map(display_descriptor).collect();
    let actual: Vec<String> = members.iter().map(member_descriptor).collect();
    assert_eq!(
        actual, expected,
        "content block members match the display member for member"
    );
}

/// R58: the bounded association record (`cad:Dimension.assoc`) is a
/// `.ymodel`-only record. A DXF/DWG export of an associated dimension carries a
/// named `export.dimension.association_dropped` note (no `ACAD_DIMASSOC` is
/// written), and the conversion message says the record was dropped instead of
/// claiming the dimension is non-associative.
#[test]
pub(crate) fn associative_dimension_export_names_the_dropped_association() {
    let definition = DimensionDefinition {
        kind: DimensionKind::Radius,
        points: DimensionPoints::Radial {
            center: p(0.0, 0.0, 0.0),
            point_on_arc: p(5.0, 0.0, 0.0),
            leader_length: 0.0,
        },
        text_middle: p(0.0, 0.0, 0.0),
        text_rotation: 0.0,
        normal: p(0.0, 0.0, 1.0),
    };
    let dimension =
        DimensionGeometry::synthesized(definition, "Standard".to_string(), style_values(), None)
            .expect("synthesized")
            .with_associativity(Some(cad_domain::DimensionAssociativity::new(
                cad_domain::EntityId(7),
                cad_domain::DimensionAssocAnchor::CenterRadius,
            )))
            .expect("valid association");
    let (_bytes, report) = export_one(SemanticGeometry::Dimension(Box::new(dimension)));
    let note = report
        .notes
        .iter()
        .find(|note| note.code == "export.dimension.association_dropped")
        .expect("the dropped association is named");
    assert!(
        note.message.contains("source entity 7"),
        "the note names the source: {}",
        note.message
    );
    assert!(
        note.message.contains("center_radius"),
        "the note names the anchor: {}",
        note.message
    );
    let text = report
        .entries
        .iter()
        .filter(|e| e.code == "export.converted.dimension")
        .map(|e| e.message.as_str())
        .collect::<Vec<_>>()
        .join("\n");
    assert!(
        text.contains("bounded association record dropped"),
        "the conversion message does not claim the dimension is non-associative: {text}"
    );
}

/// R60: the `DIMJOGLINE` jog and `DIMBREAK` gap records are `.ymodel`-only
/// records. A DXF/DWG export of a decorated dimension names both drops
/// (`export.dimension.jog_dropped` / `export.dimension.break_dropped`) and says
/// the generated content block still carries the drawn segments instead of
/// claiming the dimension is undecorated.
#[test]
pub(crate) fn jog_and_break_dimension_export_names_the_dropped_records() {
    let definition = DimensionDefinition {
        kind: DimensionKind::Linear { rotation: 0.0 },
        points: DimensionPoints::Linear {
            first: p(0.0, 0.0, 0.0),
            second: p(10.0, 0.0, 0.0),
            dimension_line: p(5.0, -5.0, 0.0),
        },
        text_middle: p(0.0, 0.0, 0.0),
        text_rotation: 0.0,
        normal: p(0.0, 0.0, 1.0),
    };
    let dimension =
        DimensionGeometry::synthesized(definition, "Standard".to_string(), style_values(), None)
            .expect("synthesized")
            .with_line_decorations(
                Some(cad_domain::DimensionJog::new(p(5.0, -5.0, 0.0), 2.5).expect("jog")),
                vec![cad_domain::DimensionBreak::new(
                    cad_domain::DimensionBreakTarget::DimensionLine,
                    p(4.5, -5.0, 0.0),
                    p(5.5, -5.0, 0.0),
                )
                .expect("break")],
            )
            .expect("decorations apply");
    let (_bytes, report) = export_one(SemanticGeometry::Dimension(Box::new(dimension)));

    let jog_note = report
        .notes
        .iter()
        .find(|note| note.code == "export.dimension.jog_dropped")
        .expect("the dropped jog record is named");
    assert!(
        jog_note.message.contains("height 2.5"),
        "the note names the jog height: {}",
        jog_note.message
    );
    assert!(
        jog_note.message.contains("drawn jog segments"),
        "the note says the content block keeps the drawn segments: {}",
        jog_note.message
    );
    let break_note = report
        .notes
        .iter()
        .find(|note| note.code == "export.dimension.break_dropped")
        .expect("the dropped break records are named");
    assert!(
        break_note
            .message
            .contains("1 DIMBREAK gap record(s) dropped"),
        "the note names the gap count: {}",
        break_note.message
    );
    let text = report
        .entries
        .iter()
        .filter(|entry| entry.code == "export.converted.dimension")
        .map(|entry| entry.message.as_str())
        .collect::<Vec<_>>()
        .join("\n");
    assert!(
        text.contains("DIMJOGLINE jog record dropped")
            && text.contains("1 DIMBREAK gap record(s) dropped"),
        "the conversion message names both dropped records: {text}"
    );
}
