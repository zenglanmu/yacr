//! `COLORFILLLEGEND`: static room color-fill legends (round-2 BIM commands).
//!
//! Split from `bim_r2_legend.rs` for the file-size limit; the shared
//! `Harness` and material-tag fixtures live there and are imported here.

#![allow(unused_imports, unused_macros)]
use super::bim_r2_legend::{
    bim_element, legend, line_entity, real_area_pset, Harness, PALETTE_FIRST, PALETTE_SECOND,
};
use super::*;
use cad_db::{BimEvidence, BimValue};

#[test]
fn colorfilllegend_lists_rooms_with_swatches_texts_and_one_bim_element() {
    let entities = vec![
        line_entity(101, p3(0.0, 0.0, 0.0), p3(4.0, 0.0, 0.0)),
        line_entity(102, p3(4.0, 0.0, 0.0), p3(4.0, 3.0, 0.0)),
        line_entity(103, p3(4.0, 3.0, 0.0), p3(0.0, 3.0, 0.0)),
        line_entity(104, p3(0.0, 3.0, 0.0), p3(0.0, 0.0, 0.0)),
        line_entity(111, p3(0.0, 0.0, 0.0), p3(2.0, 0.0, 0.0)),
        line_entity(112, p3(2.0, 0.0, 0.0), p3(2.0, 5.0, 0.0)),
        line_entity(113, p3(2.0, 5.0, 0.0), p3(0.0, 5.0, 0.0)),
        line_entity(114, p3(0.0, 5.0, 0.0), p3(0.0, 0.0, 0.0)),
        line_entity(120, p3(0.0, 0.0, 0.0), p3(1.0, 0.0, 0.0)),
    ];
    let mut h = Harness::with(
        entities,
        vec![(120, bim_element(Some("room"), Some("No Area"), None))],
    );
    let room = |name: &str| {
        CommandPayload::Architecture(ArchCommand::Room(RoomInput { name: name.into() }))
    };
    h.select(&[101, 102, 103, 104]);
    h.run(CommandId::Room, room("Office")).expect("ROOM Office");
    h.select(&[111, 112, 113, 114]);
    h.run(CommandId::Room, room("Lobby")).expect("ROOM Lobby");
    let (before, undo_before) = (revision(&h.app), h.undo_depth());
    let rows_before = h.drawing().entities().count();
    assert_eq!(
        rows_before, 13,
        "8 lines + 1 skipped row + 2 rooms x 2 rows"
    );
    let outcome = h
        .run(
            CommandId::ColorFillLegend,
            legend(p3(20.0, 10.0, 0.0), Some("Room Legend")),
        )
        .expect("COLORFILLLEGEND");
    assert_eq!(revision(&h.app), Revision(before.0 + 1));
    assert_eq!(h.undo_depth(), undo_before + 1);
    assert_eq!(h.drawing().entities().count(), rows_before + 7);
    assert_eq!(outcome.objects.len(), 7, "title + 2 rows x 3 rows");
    let ids: Vec<EntityId> = outcome.objects.iter().map(|id| EntityId(id.0)).collect();
    let (title, title_pos, title_height) = h.text(ids[0]);
    assert_eq!(title, "Room Legend");
    assert_eq!(title_pos, p3(20.0, 10.5, 0.0));
    assert!((title_height - 0.8).abs() < 1e-12);
    let mesh0 = h.mesh(ids[1]);
    assert_eq!(
        mesh0.vertices,
        vec![
            p3(20.0, 10.0, 0.0),
            p3(20.9, 10.0, 0.0),
            p3(20.9, 9.1, 0.0),
            p3(20.0, 9.1, 0.0),
        ]
    );
    assert_eq!(mesh0.triangles, vec![[0, 1, 2], [0, 2, 3]]);
    assert_eq!(mesh0.colors, vec![PALETTE_FIRST; 4]);
    assert!(mesh0.normals.is_empty() && mesh0.face_sources.is_empty());
    assert!(mesh0.uvs.is_empty() && mesh0.texture.is_none() && mesh0.pbr.is_none());
    let mesh1 = h.mesh(ids[4]);
    assert_eq!(mesh1.colors, vec![PALETTE_SECOND; 4]);
    assert_eq!(mesh1.vertices[0], p3(20.0, 8.5, 0.0));
    let (name0, name0_pos, name0_height) = h.text(ids[2]);
    assert_eq!(name0, "Lobby");
    assert_eq!(name0_pos, p3(21.2, 9.25, 0.0));
    assert!((name0_height - 0.6).abs() < 1e-12);
    let (area0, area0_pos, _) = h.text(ids[3]);
    assert_eq!(area0, "10.00");
    assert_eq!(area0_pos, p3(25.0, 9.25, 0.0));
    assert_eq!(h.text(ids[5]).0, "Office");
    assert_eq!(h.text(ids[6]).0, "12.00");
    for swatch in [ids[1], ids[4]] {
        let entity = h.drawing().entity(swatch).expect("mesh row");
        assert_eq!(entity.object.type_key, crate::app_drawing::MESH_TYPE_KEY);
    }
    let element = h.drawing().bim_element(ids[0]).expect("legend identity");
    assert_eq!(element.category.as_deref(), Some("color_fill_legend"));
    assert_eq!(element.name.as_deref(), Some("Room Legend"));
    assert_eq!(element.source.connector, "native");
    assert_eq!(element.evidence, BimEvidence::Declared);
    assert_eq!(
        element.pset_text("Identity Data", "Category"),
        Some("color_fill_legend")
    );
    assert_eq!(
        element.pset_text("Identity Data", "Name"),
        Some("Room Legend")
    );
    assert_eq!(
        element.pset_value("Dimensions", "RowCount"),
        Some(&BimValue::Integer(2))
    );
    assert_eq!(element.pset_real("Dimensions", "TotalArea"), Some(22.0));
    for other in &ids[1..] {
        assert!(h.drawing().bim_element(*other).is_none());
    }
    assert_eq!(outcome.diagnostics.len(), 1);
    let created = &outcome.diagnostics[0];
    assert_eq!(created.code, "colorfilllegend.created");
    assert_eq!(created.object, outcome.objects.first().copied());
    assert!(created.message.contains("2 row(s)"));
    assert!(created.message.contains("22"));
    assert!(created.message.contains("1 room(s) skipped"));
    h.step(CommandId::Undo);
    assert_eq!(h.drawing().entities().count(), rows_before);
    for id in &ids {
        assert!(h.drawing().entity(*id).is_none());
        assert!(h.drawing().bim_element(*id).is_none());
    }
    let rooms = h
        .drawing()
        .bim_elements()
        .values()
        .filter(|element| element.category.as_deref() == Some("room"))
        .count();
    assert_eq!(rooms, 3, "two real rooms and the skipped row stay");
    h.step(CommandId::Redo);
    assert_eq!(h.drawing().entities().count(), rows_before + 7);
}

#[test]
fn colorfilllegend_without_title_starts_with_the_first_swatch_and_auto_names() {
    let mut unnamed = bim_element(Some("room"), None, None);
    unnamed.psets = vec![real_area_pset(9.0)];
    let mut alpha = bim_element(Some("room"), Some("Alpha"), None);
    alpha.psets = vec![real_area_pset(4.5)];
    let mut h = Harness::with(
        vec![
            line_entity(201, p3(0.0, 0.0, 0.0), p3(1.0, 0.0, 0.0)),
            line_entity(202, p3(0.0, 0.0, 0.0), p3(1.0, 0.0, 0.0)),
        ],
        vec![(201, unnamed), (202, alpha)],
    );
    let outcome = h
        .run(CommandId::ColorFillLegend, legend(p3(0.0, 0.0, 0.0), None))
        .expect("COLORFILLLEGEND");
    assert_eq!(outcome.objects.len(), 6, "2 rows x 3; no title");
    let ids: Vec<EntityId> = outcome.objects.iter().map(|id| EntityId(id.0)).collect();
    assert_eq!(h.text(ids[1]).0, "Alpha");
    assert_eq!(h.text(ids[1]).1, p3(1.2, -0.75, 0.0));
    let (area0, area0_pos, _) = h.text(ids[2]);
    assert_eq!(area0, "4.50");
    assert_eq!(area0_pos, p3(5.0, -0.75, 0.0));
    assert_eq!(h.text(ids[4]).0, "Room 201");
    assert_eq!(h.text(ids[4]).1, p3(1.2, -2.25, 0.0));
    assert_eq!(h.text(ids[5]).0, "9.00");
    assert_eq!(h.mesh(ids[0]).colors, vec![PALETTE_FIRST; 4]);
    assert_eq!(h.mesh(ids[3]).colors, vec![PALETTE_SECOND; 4]);
    let element = h.drawing().bim_element(ids[0]).expect("legend identity");
    assert_eq!(element.category.as_deref(), Some("color_fill_legend"));
    assert_eq!(element.name.as_deref(), Some("ColorFillLegend 1"));
    assert_eq!(
        element.pset_text("Identity Data", "Name"),
        Some("ColorFillLegend 1")
    );
    assert_eq!(
        element.pset_value("Dimensions", "RowCount"),
        Some(&BimValue::Integer(2))
    );
    assert_eq!(element.pset_real("Dimensions", "TotalArea"), Some(13.5));
}

#[test]
fn colorfilllegend_refuses_empty_rooms_bad_origins_and_payloads_without_writing() {
    let mut empty = Harness::new();
    let cases = [
        (legend(p3(0.0, 0.0, 0.0), None), "colorfilllegend.empty"),
        (
            legend(p3(f64::NAN, 0.0, 0.0), None),
            "colorfilllegend.origin",
        ),
        (
            legend(p3(0.0, f64::INFINITY, 0.0), None),
            "colorfilllegend.origin",
        ),
        (legend(p3(1.0e7, 0.0, 0.0), None), "colorfilllegend.origin"),
        (legend(p3(0.0, 0.0, 1.0), None), "colorfilllegend.origin"),
        (CommandPayload::None, "colorfilllegend.payload"),
    ];
    for (payload, marker) in cases {
        empty.refuse(CommandId::ColorFillLegend, payload, marker);
    }
    let mut skipped = Harness::with(
        vec![line_entity(301, p3(0.0, 0.0, 0.0), p3(1.0, 0.0, 0.0))],
        vec![(301, bim_element(Some("room"), Some("No Area"), None))],
    );
    let payload = legend(p3(0.0, 0.0, 0.0), None);
    skipped.refuse(CommandId::ColorFillLegend, payload, "colorfilllegend.empty");
}
