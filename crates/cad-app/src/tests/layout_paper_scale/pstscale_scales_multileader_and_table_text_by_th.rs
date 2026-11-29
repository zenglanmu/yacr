#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn pstscale_scales_multileader_and_table_text_by_the_viewport_factor() {
    let (mut app, mut session) = fixture(vec![
        leader(20, SpaceId::Paper(LayoutId(1)), 0.2),
        table(21, SpaceId::Paper(LayoutId(1))),
    ]);
    select(&mut session, &[20, 21]);
    let before = revision(&app);
    let depth = undo_depth(&app);

    let outcome = app
        .execute(&mut session, command_with(ExtendedCommandId::PstScale))
        .expect("PSTSCALE scales the multileader and the table text");
    assert_eq!(
        outcome
            .diagnostics
            .iter()
            .map(|diagnostic| diagnostic.code.as_str())
            .collect::<Vec<_>>(),
        vec!["pstscale.applied"]
    );
    assert_eq!(revision(&app), Revision(before.0 + 1), "one revision");
    assert_eq!(undo_depth(&app), depth + 1, "one undo step");

    match geometry(&app, 20) {
        SemanticGeometry::MultiLeader(leader) => {
            // 1:100 ⇒ paper units per model unit = 0.01.
            assert_near(leader.text().height, 0.002, "the multileader text height");
            assert_near(
                leader.style().text_height,
                0.002,
                "the style snapshot's text height",
            );
            assert_eq!(
                leader.text().width,
                0.0,
                "the no-width sentinel stays 0, never scaled away"
            );
            assert_eq!(leader.roots().len(), 1, "the leader structure is untouched");
            assert_eq!(leader.lines().len(), 1);
            assert_eq!(leader.text().string, "note", "the string is untouched");
        }
        other => panic!("the entity stays a MULTILEADER, got {other:?}"),
    }

    match geometry(&app, 21) {
        SemanticGeometry::Table(table) => {
            for (row, cells) in table.rows().iter().enumerate() {
                for (column, cell) in cells.cells.iter().enumerate() {
                    assert_near(
                        cell.text_height,
                        0.025,
                        &format!("cell ({row}, {column}) text height"),
                    );
                    assert_eq!(cell.text, if column == 0 { "id" } else { "name" });
                }
            }
            assert_near(
                table.style().text_height,
                0.025,
                "the table style snapshot text height",
            );
            assert_eq!(table.columns()[0].width, 4.0, "column widths are untouched");
            assert_eq!(table.rows()[0].height, 3.0, "row heights are untouched");
        }
        other => panic!("the entity stays a TABLE, got {other:?}"),
    }

    // Undo restores every stored length.
    app.execute(&mut session, command(CommandId::Undo, CommandPayload::None))
        .expect("undo replays the scale");
    match geometry(&app, 20) {
        SemanticGeometry::MultiLeader(leader) => {
            assert_near(leader.text().height, 0.2, "undo restores the text height");
            assert_near(leader.style().text_height, 0.2, "…and the style snapshot");
        }
        other => panic!("the entity stays a MULTILEADER, got {other:?}"),
    }
    match geometry(&app, 21) {
        SemanticGeometry::Table(table) => {
            assert_near(
                table.rows()[0].cells[0].text_height,
                2.5,
                "…and cell heights",
            );
        }
        other => panic!("the entity stays a TABLE, got {other:?}"),
    }
}
#[test]
pub(crate) fn psbscale_scales_the_same_compound_annotation_text() {
    let (mut app, mut session) = fixture(vec![
        leader(20, SpaceId::Paper(LayoutId(1)), 0.2),
        table(21, SpaceId::Paper(LayoutId(1))),
        block(22, SpaceId::Paper(LayoutId(1))),
    ]);
    select(&mut session, &[20, 21, 22]);
    let outcome = app
        .execute(&mut session, command_with(ExtendedCommandId::PsbScale))
        .expect("PSBSCALE scales block references and annotation text");
    assert_eq!(
        outcome
            .diagnostics
            .iter()
            .map(|diagnostic| diagnostic.code.as_str())
            .collect::<Vec<_>>(),
        vec!["psbscale.applied"]
    );
    match geometry(&app, 20) {
        SemanticGeometry::MultiLeader(leader) => {
            assert_near(leader.text().height, 0.002, "the multileader text height");
        }
        other => panic!("the entity stays a MULTILEADER, got {other:?}"),
    }
    match geometry(&app, 21) {
        SemanticGeometry::Table(table) => {
            assert_near(
                table.rows()[0].cells[0].text_height,
                0.025,
                "the cell height",
            );
        }
        other => panic!("the entity stays a TABLE, got {other:?}"),
    }
    match geometry(&app, 22) {
        SemanticGeometry::Insert { transform, .. } => {
            assert_near(transform.matrix[0][0], 0.01, "the block scale");
        }
        other => panic!("the entity stays an INSERT, got {other:?}"),
    }
}
#[test]
pub(crate) fn the_two_scale_domains_stay_named_and_disjoint() {
    let (mut app, mut session) = fixture(vec![
        text(30, SpaceId::Paper(LayoutId(1))),
        block(31, SpaceId::Paper(LayoutId(1))),
        line(32, SpaceId::Paper(LayoutId(1))),
    ]);
    let before = revision(&app);

    // A standalone TEXT belongs to PSTSCALE, not to PSBSCALE.
    select(&mut session, &[30]);
    let plain_text = refusal(app.execute(&mut session, command_with(ExtendedCommandId::PsbScale)));
    assert!(plain_text.contains("psbscale.not_block"), "{plain_text}");

    // A block reference belongs to PSBSCALE, not to PSTSCALE.
    select(&mut session, &[31]);
    let insert = refusal(app.execute(&mut session, command_with(ExtendedCommandId::PstScale)));
    assert!(insert.contains("pstscale.not_text"), "{insert}");

    // A LINE carries no scalable text under either name.
    select(&mut session, &[32]);
    let line_psb = refusal(app.execute(&mut session, command_with(ExtendedCommandId::PsbScale)));
    assert!(line_psb.contains("psbscale.not_block"), "{line_psb}");
    let line_pst = refusal(app.execute(&mut session, command_with(ExtendedCommandId::PstScale)));
    assert!(line_pst.contains("pstscale.not_text"), "{line_pst}");

    assert_eq!(revision(&app), before, "a refusal writes nothing");
    assert_eq!(undo_depth(&app), 0, "a refusal records no history");
}
