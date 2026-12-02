#![allow(unused_imports, unused_macros)]
use super::*;

/// A refused body with no display mesh still names its own code: the wire branch
/// and the drop branch must not fall back to a blanket "unsupported in DWG".
#[test]
pub(crate) fn refused_bodies_without_a_display_mesh_keep_their_own_code() {
    // Edges only (no facets), and a body that cannot be written: the wire branch.
    let wire = solid_body_with_display(
        BrepData {
            shells: Vec::new(),
            placement: None,
            tolerance: None,
            kernel_record: None,
        },
        Mesh::default(),
        vec![vec![p(0.0, 0.0, 0.0), p(1.0, 0.0, 0.0)]],
    );
    for format in BOTH_FORMATS {
        let (bytes, report) = export_db_format(&db_with(vec![wire.clone()]), format);
        assert!(
            report
                .entries
                .iter()
                .any(|entry| entry.code == "acis.no_shell_not_written"),
            "{format:?}: the wire branch names the ACIS refusal: {:?}",
            report.entries
        );
        assert_eq!(report.counts.converted, 1, "{format:?}: one geometry");
        let document = read_export(&bytes, format);
        let solids = document
            .model_space_entities()
            .filter(|entity| matches!(entity, EntityType::Solid3D(_)))
            .count();
        assert_eq!(solids, 0, "{format:?}: no 3DSOLID is fabricated");
    }

    // Nothing drawable at all: the drop branch.
    let empty = solid_body_with_display(
        BrepData {
            shells: Vec::new(),
            placement: None,
            tolerance: None,
            kernel_record: None,
        },
        Mesh::default(),
        Vec::new(),
    );
    for format in BOTH_FORMATS {
        let (bytes, report) = export_db_format(&db_with(vec![empty.clone()]), format);
        assert!(
            report
                .entries
                .iter()
                .any(|entry| entry.code == "acis.no_shell_not_written"),
            "{format:?}: the drop branch names the ACIS refusal: {:?}",
            report.entries
        );
        assert_eq!(report.counts.dropped, 1, "{format:?}: one geometry");
        assert_eq!(
            read_export(&bytes, format).model_space_entities().count(),
            0,
            "{format:?}: a body with nothing to draw writes no entity"
        );
    }
}
/// A `3DSOLID` written inside a `BLOCK_RECORD` must still pin the DXF file to
/// AC1024 and keep its SAT text inline: the version is a document header, and
/// the block member is drained into the document before the writer runs.
#[test]
pub(crate) fn a_solid_inside_a_written_block_still_switches_the_file_to_ac1024() {
    let (bytes, report) = export_db(&db_with_blocked_solid());
    let text = String::from_utf8_lossy(&bytes);
    assert!(
        text.contains("3DSOLID"),
        "the block member is written as a 3DSOLID"
    );
    assert!(
        text.contains("AC1024"),
        "the whole file is AC1024 because a 3DSOLID is present"
    );
    assert!(
        !text.contains("ACDSDATA"),
        "inline SAT text, never an ACDSDATA SAB blob"
    );
    assert!(
        report
            .notes
            .iter()
            .any(|note| note.code == "export.note.acis_sat_text_version"),
        "the version choice is declared: {:?}",
        report.notes
    );

    let document = read_document(&bytes);
    let members = block_entities(&document, "BOXBLOCK");
    assert_eq!(members.len(), 1, "one member in the block definition");
    match &members[0] {
        EntityType::Solid3D(solid) => {
            assert!(
                !solid.acis_data.is_binary,
                "the block-embedded payload stays SAT text"
            );
            assert!(
                !solid.acis_data.sat_data.is_empty(),
                "the block-embedded 3DSOLID carries its payload inline"
            );
            assert!(
                solid.acis_data.parse().is_some(),
                "the block-embedded payload parses as SAT"
            );
        }
        other => panic!("expected a 3DSOLID block member, got {other:?}"),
    }
}
/// The same block-embedded solid in a DWG: the payload is a SAB blob in AcDs,
/// and the file stays AC1032.
#[test]
pub(crate) fn a_solid_inside_a_written_block_carries_its_sab_in_the_dwg() {
    let (bytes, report) = export_db_format(&db_with_blocked_solid(), ExportFormat::Dwg);
    assert!(
        report
            .notes
            .iter()
            .any(|note| note.code == "export.note.acis_sab_dwg"),
        "the DWG payload note is declared: {:?}",
        report.notes
    );
    assert!(
        !report
            .notes
            .iter()
            .any(|note| note.code == "export.note.acis_sat_text_version"),
        "the AC1024 pin never fires for a DWG: {:?}",
        report.notes
    );
    let document = read_export(&bytes, ExportFormat::Dwg);
    assert_eq!(document.version, acadrust::DxfVersion::AC1032);
    assert!(
        document
            .notifications
            .iter()
            .any(|notification| notification.message.starts_with("AcDs: attached")),
        "the reader attached the block member's payload from the AcDs section: {:?}",
        document.notifications.iter().collect::<Vec<_>>()
    );
    let members = block_entities(&document, "BOXBLOCK");
    assert_eq!(members.len(), 1, "one member in the block definition");
    match &members[0] {
        EntityType::Solid3D(solid) => {
            assert!(
                solid.acis_data.is_binary && !solid.acis_data.sab_data.is_empty(),
                "the block-embedded DWG payload is a SAB blob"
            );
            let parsed = lift_solid(solid);
            assert_eq!(parsed.face_count(), 6, "the exact six-face box");
        }
        other => panic!("expected a 3DSOLID block member, got {other:?}"),
    }
}
/// The version switch is not a per-entity choice: a drawing with a solid *and*
/// ordinary entities still pins DXF to AC1024 and writes no ACDSDATA, while the
/// DWG keeps its own version, carries the note and keeps both entities.
#[test]
pub(crate) fn a_mixed_document_with_a_solid_and_mtext_pins_ac1024() {
    let geometry = vec![
        solid_body(box_brep(1.0, 1.0, 1.0)),
        SemanticGeometry::Text {
            text: "line one\\Pline two".into(),
            position: p(0.0, 0.0, 2.0),
            style: StyleId(0),
            height: 2.5,
            rotation: 0.0,
            font: None,
            h_align: TextAlignH::Left,
            v_align: TextAlignV::Baseline,
            wrap_width: None,
            width_factor: 1.0,
            line_spacing: TextLineSpacing::default(),
            mirrored: false,
        },
        SemanticGeometry::Polyline {
            points: vec![p(0.0, 0.0, 0.0), p(4.0, 0.0, 0.0), p(4.0, 4.0, 0.0)],
            bulges: vec![0.0; 3],
            closed: true,
            width: 0.0,
        },
    ];
    let database = db_with(geometry);

    // DXF: AC1024, inline SAT text, no ACDSDATA.
    let (bytes, report) = export_db(&database);
    let text = String::from_utf8_lossy(&bytes);
    assert!(text.contains("AC1024"), "the file is AC1024");
    assert!(!text.contains("ACDSDATA"), "no ACDSDATA section is written");
    assert!(text.contains("MTEXT"), "the MTEXT record is written");
    assert!(text.contains("3DSOLID"), "the 3DSOLID record is written");
    assert!(
        report
            .notes
            .iter()
            .any(|note| note.code == "export.note.acis_sat_text_version"),
        "the version note accompanies the mixed document: {:?}",
        report.notes
    );
    assert!(
        !report
            .notes
            .iter()
            .any(|note| note.code == "export.note.acis_sab_dwg"),
        "a DXF export never carries the DWG payload note: {:?}",
        report.notes
    );

    let document = read_document(&bytes);
    let solids = document
        .model_space_entities()
        .filter(|entity| matches!(entity, EntityType::Solid3D(_)))
        .count();
    assert_eq!(solids, 1);
    assert!(
        document
            .model_space_entities()
            .any(|entity| matches!(entity, EntityType::MText(_))),
        "the MTEXT survives next to the 3DSOLID"
    );

    // DWG: its own version, the SAB note, the same two entities.
    let (bytes, report) = export_db_format(&database, ExportFormat::Dwg);
    assert!(
        report
            .notes
            .iter()
            .any(|note| note.code == "export.note.acis_sab_dwg"),
        "the DWG payload note accompanies the mixed document: {:?}",
        report.notes
    );
    assert!(
        !report
            .notes
            .iter()
            .any(|note| note.code == "export.note.acis_sat_text_version"),
        "the DXF version pin never leaks into the DWG: {:?}",
        report.notes
    );
    let document = read_export(&bytes, ExportFormat::Dwg);
    assert_eq!(
        document.version,
        acadrust::DxfVersion::AC1032,
        "the DWG keeps the document's own version"
    );
    assert_eq!(
        solid_and_polyface_counts(&document),
        (1, 0),
        "the exact 3DSOLID replaces the display cache"
    );
    assert!(
        document
            .model_space_entities()
            .any(|entity| matches!(entity, EntityType::MText(_))),
        "the MTEXT survives next to the 3DSOLID in the DWG"
    );
}
