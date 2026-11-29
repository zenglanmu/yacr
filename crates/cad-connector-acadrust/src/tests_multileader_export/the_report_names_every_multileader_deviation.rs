#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn the_report_names_every_multileader_deviation() {
    let (_, report) = export_one(SemanticGeometry::MultiLeader(Box::new(rich_multileader())));
    let messages: Vec<&str> = report
        .entries
        .iter()
        .filter(|entry| entry.code == "export.converted.multileader")
        .map(|entry| entry.message.as_str())
        .collect();

    for expected in [
        "91/341/171",
        "90 property-override mask is written verbatim",
        "resolved effective values snapshot",
        "not a verbatim round-trip",
        "seed values",
        "background-fill",
        "column-layout",
        "break data",
        "arrowhead block handle 2A",
        "linetype handles are written verbatim",
    ] {
        assert!(
            messages.iter().any(|message| message.contains(expected)),
            "missing '{expected}' in {messages:?}"
        );
    }

    assert_eq!(report.counts.converted, 1);
    assert_eq!(report.counts.dropped, 0);
    assert!(
        matches!(report.completeness, Completeness::Partial(_)),
        "a MULTILEADER export is never Complete: {:?}",
        report.completeness
    );
    assert!(
        !report
            .entries
            .iter()
            .any(|entry| entry.code.starts_with("export.dropped.")),
        "{:?}",
        report.entries
    );
}
/// B2: the parsed source groups the model never reads are a standing named
/// deviation — the writer cannot detect them per entity, so it declares them on
/// every MULTILEADER it converts.
#[test]
pub(crate) fn the_report_names_the_parsed_groups_the_model_never_reads() {
    let (_, report) = export_one(SemanticGeometry::MultiLeader(Box::new(rich_multileader())));
    let messages: Vec<&str> = report
        .entries
        .iter()
        .filter(|entry| entry.code == "export.converted.multileader")
        .map(|entry| entry.message.as_str())
        .collect();

    assert!(
        messages
            .iter()
            .any(|message| message.contains("written as acadrust defaults")
                && message.contains("not round-tripped")),
        "{messages:?}"
    );
    for expected in [
        "text frame (292)",
        "annotation scale (293)",
        "text direction negative (294)",
        "text align in IPE (178)",
        "extend leader to text (295)",
        "text boundary height (44)",
        "text height automatic (293)",
        "word break (295)",
    ] {
        assert!(
            messages.iter().any(|message| message.contains(expected)),
            "missing '{expected}' in {messages:?}"
        );
    }
    // `174`/`175` (the text angle type) are modelled now, so they must not be
    // declared unmodelled any more.
    assert!(
        !messages
            .iter()
            .any(|message| message.contains("text angle type (174)")),
        "the text angle type is modelled and round-trips: {messages:?}"
    );
}

// ---------------------------------------------------------------------------
// Effective round trip.
// ---------------------------------------------------------------------------
pub(crate) fn approx(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-9
}
pub(crate) fn approx_point(a: Point3, b: Point3) -> bool {
    approx(a.x, b.x) && approx(a.y, b.y) && approx(a.z, b.z)
}
#[test]
pub(crate) fn multileader_round_trips_its_effective_fields_through_acadrust() {
    let source = rich_multileader();
    let (bytes, _) = export_one(SemanticGeometry::MultiLeader(Box::new(source.clone())));

    // 1. The written file is readable by acadrust and still has one
    //    MULTILEADER with the expected structure.
    let document = DxfReader::from_reader(Cursor::new(bytes.clone()))
        .expect("reader")
        .read()
        .expect("written DXF parses");
    let written = document
        .entities()
        .find_map(|entity| match entity {
            EntityType::MultiLeader(multileader) => Some(multileader.as_ref()),
            _ => None,
        })
        .expect("one MULTILEADER entity");
    assert_eq!(written.context.leader_roots.len(), 2);
    assert_eq!(written.total_leader_line_count(), 3);
    assert_eq!(written.property_override_flags.bits(), 0x0001_0210);
    assert_eq!(
        written.content_type,
        acadrust::entities::LeaderContentType::MText
    );
    assert_eq!(written.context.text_string, "Note");
    assert!(
        document.objects.values().any(|object| matches!(
            object,
            acadrust::objects::ObjectType::MultiLeaderStyle(style) if style.name == "Standard"
        )),
        "the style object is readable"
    );

    // 2. Re-import and compare the **effective** fields. Masked-out raw values
    //    are not asserted to be byte-identical: P7b-1 stores the resolved
    //    snapshot, so the source raw record is not reconstructed (deviation 1).
    let reimported = import_bytes(&bytes);
    let geometry = reimported
        .entities()
        .find_map(|entity| match &entity.geometry {
            SemanticGeometry::MultiLeader(multileader) => Some(multileader.as_ref()),
            _ => None,
        })
        .expect("re-imported MULTILEADER variant");

    assert_eq!(geometry.override_mask(), source.override_mask());
    assert_eq!(geometry.style_name(), source.style_name());
    assert_eq!(geometry.content(), source.content());

    let style = geometry.style();
    let expected_style = source.style();
    assert_eq!(style.path_type, expected_style.path_type);
    assert_eq!(style.enable_landing, expected_style.enable_landing);
    assert_eq!(style.enable_dogleg, expected_style.enable_dogleg);
    assert!(approx(
        style.landing_distance,
        expected_style.landing_distance
    ));
    assert!(approx(style.landing_gap, expected_style.landing_gap));
    assert!(approx(style.arrowhead_size, expected_style.arrowhead_size));
    assert!(approx(style.text_height, expected_style.text_height));
    assert!(approx(style.scale_factor, expected_style.scale_factor));
    assert_eq!(style.text_style_name, expected_style.text_style_name);

    let text = geometry.text();
    let expected_text = source.text();
    assert_eq!(text.string, expected_text.string);
    assert!(approx_point(text.location, expected_text.location));
    assert!(approx(text.rotation, expected_text.rotation));
    assert!(approx(text.height, expected_text.height));
    assert!(approx(text.width, expected_text.width));
    assert_eq!(text.attachment_point, expected_text.attachment_point);
    assert_eq!(text.left_attachment, expected_text.left_attachment);

    assert_eq!(geometry.roots().len(), source.roots().len());
    for (actual, expected) in geometry.roots().iter().zip(source.roots()) {
        assert_eq!(actual.leader_index, expected.leader_index);
        assert!(approx_point(actual.landing_point, expected.landing_point));
        assert!(approx_point(actual.dogleg_vector, expected.dogleg_vector));
        assert!(approx(actual.dogleg_length, expected.dogleg_length));
    }

    assert_eq!(geometry.lines().len(), source.lines().len());
    for (actual, expected) in geometry.lines().iter().zip(source.lines()) {
        assert_eq!(actual.root_index, expected.root_index);
        assert_eq!(actual.index, expected.index);
        assert_eq!(actual.points.len(), expected.points.len());
        for (a, b) in actual.points.iter().zip(&expected.points) {
            assert!(approx_point(*a, *b), "{a:?} != {b:?}");
        }
        assert_eq!(actual.path_type, expected.path_type);
        assert_eq!(actual.override_flags, expected.override_flags);
        assert!(approx(actual.arrowhead_size, expected.arrowhead_size));
        assert_eq!(actual.arrowhead_handle, expected.arrowhead_handle);
    }

    // Preserved-but-unrendered data is written once and comes back verbatim.
    let reserved = geometry.reserved();
    let expected_reserved = source.reserved();
    assert_eq!(reserved.roots, expected_reserved.roots);
    assert_eq!(reserved.lines, expected_reserved.lines);
    assert_eq!(reserved.background, expected_reserved.background);
    assert_eq!(reserved.columns, expected_reserved.columns);

    let plane = geometry.plane();
    let expected_plane = source.plane();
    assert!(approx_point(plane.origin, expected_plane.origin));
    assert!(approx_point(plane.u, expected_plane.u));
    assert!(approx_point(plane.v, expected_plane.v));
    assert_eq!(plane.normal_reversed, expected_plane.normal_reversed);
}
#[test]
pub(crate) fn a_contentless_multileader_writes_172_zero_and_round_trips() {
    let (bytes, _) = export_one(SemanticGeometry::MultiLeader(Box::new(
        contentless_multileader(),
    )));
    let all = records(&pairs(&bytes));
    let body = bodies(&all, "MULTILEADER").remove(0);
    assert_eq!(value(tail(body), 172), Some("0"), "content type None");
    // With no text content there is no string group at all.
    assert!(
        !values(body, 304)
            .iter()
            .any(|value| !value.starts_with("LEADER_LINE")),
        "{:?}",
        values(body, 304)
    );

    let reimported = import_bytes(&bytes);
    let geometry = reimported
        .entities()
        .find_map(|entity| match &entity.geometry {
            SemanticGeometry::MultiLeader(multileader) => Some(multileader.as_ref()),
            _ => None,
        })
        .expect("contentless MULTILEADER re-imports");
    assert_eq!(*geometry.content(), MLeaderContent::None);
    assert_eq!(geometry.override_mask(), 0);
    assert_eq!(geometry.lines().len(), 1);
}

// ---------------------------------------------------------------------------
// No regression.
// ---------------------------------------------------------------------------
#[test]
pub(crate) fn a_compound_still_flattens_and_never_becomes_a_multileader() {
    let (bytes, report) = export_one(SemanticGeometry::Compound(vec![
        SemanticGeometry::Line {
            start: p(0.0, 0.0, 0.0),
            end: p(1.0, 0.0, 0.0),
        },
        SemanticGeometry::Circle {
            center: p(1.0, 1.0, 0.0),
            normal: p(0.0, 0.0, 1.0),
            radius: 0.5,
        },
    ]));
    let all = records(&pairs(&bytes));
    assert!(bodies(&all, "MULTILEADER").is_empty());
    assert_eq!(bodies(&all, "LINE").len(), 1);
    assert_eq!(bodies(&all, "CIRCLE").len(), 1);
    assert!(
        report
            .entries
            .iter()
            .any(|entry| entry.code == "export.converted.compound"),
        "{:?}",
        report.entries
    );
    assert!(
        !report
            .entries
            .iter()
            .any(|entry| entry.code == "export.converted.multileader"),
        "{:?}",
        report.entries
    );
}

// ---------------------------------------------------------------------------
// Insert placement: rigid stays an entity, scale/mirror flattens.
// ---------------------------------------------------------------------------
/// A rigid placement (translation here) is still baked into a real
/// `MULTILEADER`, never flattened.
#[test]
pub(crate) fn a_rigidly_placed_multileader_stays_a_real_multileader() {
    let db = db_with_block(
        SemanticGeometry::MultiLeader(Box::new(straight_multileader())),
        Transform3::translation(p(5.0, 3.0, 0.0)),
    );
    let (bytes, report) = export_db(&db);
    let all = records(&pairs(&bytes));
    assert_eq!(bodies(&all, "MULTILEADER").len(), 1);
    assert!(bodies(&all, "LWPOLYLINE").is_empty());
    assert!(
        !report
            .entries
            .iter()
            .any(|entry| entry.code == "export.converted.multileader_flattened"),
        "{:?}",
        report.entries
    );

    let reimported = import_bytes(&bytes);
    let geometry = reimported
        .entities()
        .find_map(|entity| match &entity.geometry {
            SemanticGeometry::MultiLeader(multileader) => Some(multileader.as_ref()),
            _ => None,
        })
        .expect("the rigid placement keeps the MULTILEADER");
    assert_eq!(geometry.roots()[0].landing_point, p(15.0, 5.0, 0.0));
    assert_eq!(geometry.lines()[0].points[0], p(5.0, 3.0, 0.0));
}
/// A scaling insert cannot be baked into the entity (decision C.5), so the
/// multileader survives as its display primitives — the same conversion the
/// pre-P7b `Compound` path gave it — rather than vanishing.
#[test]
pub(crate) fn a_scaled_insert_placement_flattens_the_multileader_instead_of_dropping_it() {
    let db = db_with_block(
        SemanticGeometry::MultiLeader(Box::new(straight_multileader())),
        Transform3::scale(2.0),
    );
    let (bytes, report) = export_db(&db);
    let all = records(&pairs(&bytes));
    let kinds: Vec<&str> = all.iter().map(|(name, _)| name.as_str()).collect();
    assert!(!kinds.contains(&"MULTILEADER"), "{kinds:?}");

    // Display: leader polyline (3 vertices), arrowhead mesh, dogleg line, text.
    let polylines = bodies(&all, "LWPOLYLINE");
    assert_eq!(polylines.len(), 1, "{kinds:?}");
    assert_eq!(values(polylines[0], 10), vec!["0.0", "10.0", "18.0"]);
    // The arrowhead mesh is a polyface mesh: `POLYLINE` + VERTEX records
    // (three vertices and one face record), not a record named `POLYFACE`.
    assert_eq!(bodies(&all, "POLYLINE").len(), 1, "{kinds:?}");
    assert_eq!(bodies(&all, "VERTEX").len(), 4, "{kinds:?}");
    assert_eq!(bodies(&all, "LINE").len(), 1, "{kinds:?}");
    let texts = bodies(&all, "TEXT");
    assert_eq!(texts.len(), 1, "{kinds:?}");
    assert_eq!(value(texts[0], 40), Some("0.36"), "text height is scaled");

    assert!(
        report.entries.iter().any(|entry| {
            entry.code == "export.converted.multileader_flattened"
                && entry
                    .message
                    .contains("flattened to its display primitives")
                && entry
                    .message
                    .contains("no longer a MULTILEADER on round trip")
        }),
        "{:?}",
        report.entries
    );
    assert!(
        !report
            .entries
            .iter()
            .any(|entry| entry.code == "export.dropped.multileader"),
        "{:?}",
        report.entries
    );
}
