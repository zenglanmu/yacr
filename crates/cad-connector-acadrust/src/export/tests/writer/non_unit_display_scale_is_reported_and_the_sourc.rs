#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn non_unit_display_scale_is_reported_and_the_source_unit_still_written() {
    let db = db_with(vec![SemanticGeometry::Point(p(0.0, 0.0, 0.0))]);
    let (bytes, report) = export_with_units(
        &db,
        UnitContext {
            source: Unit::Meter,
            display: Unit::Centimeter,
            display_per_source: Some(0.01),
            decimal_places: 3,
        },
    );
    let note = report
        .notes
        .iter()
        .find(|note| note.code == "export.note.units_scale")
        .expect("a 0.01 display scale cannot be expressed by $INSUNITS");
    assert!(
        note.message.contains("0.01"),
        "the note names the factor: {}",
        note.message
    );
    let doc = DxfReader::from_reader(Cursor::new(bytes))
        .unwrap()
        .read()
        .unwrap();
    assert_eq!(
        doc.header.insertion_units, 6,
        "$INSUNITS still names the source unit"
    );
}
#[test]
pub(crate) fn unit_display_scale_of_one_or_unknown_does_not_report_a_scale_note() {
    let db = db_with(vec![SemanticGeometry::Point(p(0.0, 0.0, 0.0))]);
    for factor in [Some(1.0), None] {
        let (_bytes, report) = export_with_units(
            &db,
            UnitContext {
                source: Unit::DrawingUnits,
                display: Unit::DrawingUnits,
                display_per_source: factor,
                decimal_places: 3,
            },
        );
        assert!(
            !report
                .notes
                .iter()
                .any(|note| note.code == "export.note.units_scale"),
            "factor {factor:?} must not report a scale note"
        );
    }
}
#[test]
pub(crate) fn entities_are_emitted_in_draw_order() {
    let mut builder = base_builder();
    for (id, x, order) in [(1u128, 20.0, 2i64), (2u128, 0.0, 0i64), (3u128, 10.0, 1i64)] {
        builder
            .insert_entity(entity(
                id,
                SemanticGeometry::Line {
                    start: p(x, 0.0, 0.0),
                    end: p(x + 1.0, 0.0, 0.0),
                },
                SpaceId::Model,
                order,
            ))
            .unwrap();
    }
    let db = builder.finish().unwrap();
    let (bytes, _) = export_db(&db);
    let starts: Vec<f64> = read_entities(&bytes)
        .iter()
        .filter_map(|e| match e {
            EntityType::Line(line) => Some(line.start.x),
            _ => None,
        })
        .collect();
    assert_eq!(starts, vec![0.0, 10.0, 20.0]);
}
