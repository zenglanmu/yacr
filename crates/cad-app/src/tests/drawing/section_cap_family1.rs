//! `SECTIONVIEW` hatch cap when family 1 itself reaches `HATCH_CAP`.
//!
//! `ANSI32` and `ANSI37` append family 1 before family 2 and share one
//! 40-candidate-line cap. When family 1 alone fills the cap while another
//! family-1 candidate line still lies inside the section rectangle, the
//! result reports `truncated = true` and family 2 is never appended. When
//! family 1 ends under the cap, family 2 still runs and reports truncation
//! independently. `ANSI31` stays the historical single family.

use super::*;
use crate::app_drawing_section_hatch::{section_hatch, HatchSegment, HATCH_CAP};
use crate::tests::inquiry::app_from_builder;
use crate::SectionPattern;

const EPS: f64 = 1e-9;

fn assert_close(actual: f64, expected: f64, what: &str) {
    assert!(
        (actual - expected).abs() < EPS,
        "{what}: {actual} vs {expected}"
    );
}

fn outline(x0: f64, x1: f64, y0: f64, y1: f64) -> [HatchSegment; 4] {
    [
        ((x0, y0), (x1, y0)),
        ((x1, y0), (x1, y1)),
        ((x1, y1), (x0, y1)),
        ((x0, y1), (x0, y0)),
    ]
}

fn grouped_lines(hatch: &[HatchSegment]) -> Vec<(f64, Vec<HatchSegment>)> {
    let mut groups: Vec<(f64, Vec<HatchSegment>)> = Vec::new();
    for &segment in hatch {
        let y = segment.0 .1;
        if let Some((last_y, segments)) = groups.last_mut() {
            if (y - *last_y).abs() < EPS {
                segments.push(segment);
                continue;
            }
        }
        groups.push((y, vec![segment]));
    }
    groups
}

#[test]
fn ansi32_family1_hitting_the_cap_sets_truncated_and_skips_family2() {
    let geometry = section_hatch(
        (0.0, 1.0),
        (0.0, 100.0),
        0.0,
        0.05,
        Some(SectionPattern::Ansi32),
    );
    assert!(geometry.truncated, "family 1 itself hit the 40-line cap");
    assert_eq!(geometry.segments[..4], outline(0.0, 1.0, 0.0, 100.0));
    let step = 100.0 / 8.0 / std::f64::consts::SQRT_2 * 0.05;
    let family_step = 3.0 * step;
    let phase = std::f64::consts::SQRT_2 * step;
    // Width 1 gives two dashes per candidate line (dash=step, gap=step/2);
    // 40 candidate lines are kept and family 2 is never appended.
    let hatch = &geometry.segments[4..];
    assert_eq!(hatch.len(), 40 * 2, "40 family-1 candidates x 2 dashes");
    let groups = grouped_lines(hatch);
    assert_eq!(groups.len(), HATCH_CAP, "40 candidate lines emitted");
    for (index, (y, dashes)) in groups.iter().enumerate() {
        assert_close(
            *y,
            index as f64 * family_step,
            &format!("candidate line {index} is family-1 y"),
        );
        assert_eq!(dashes.len(), 2, "line {index} dash count");
    }
    // Family 2's phase-shifted lines never appear.
    assert!(
        groups
            .iter()
            .all(|(y, _)| (y - phase).abs() > EPS && (y - (phase + family_step)).abs() > EPS),
        "no family-2 line at the sqrt(2)*step phase"
    );
    // The next family-1 candidate still lies inside the 100-high rectangle.
    let next = 40.0 * family_step;
    assert!(next > 0.0 && next < 100.0, "next family-1 y={next}");
}

#[test]
fn ansi37_family1_hitting_the_cap_sets_truncated_and_skips_family2() {
    let geometry = section_hatch(
        (0.0, 1.0),
        (0.0, 100.0),
        0.0,
        0.05,
        Some(SectionPattern::Ansi37),
    );
    assert!(geometry.truncated, "family 1 itself hit the 40-line cap");
    assert_eq!(geometry.segments[..4], outline(0.0, 1.0, 0.0, 100.0));
    let step = 100.0 / 8.0 / std::f64::consts::SQRT_2 * 0.05;
    let hatch = &geometry.segments[4..];
    assert_eq!(hatch.len(), HATCH_CAP, "40 family-1 candidates only");
    for (index, &((x1, y1), (x2, y2))) in hatch.iter().enumerate() {
        // Family 1 at angle 0°: horizontal spans across the full width.
        assert_close(y1, y2, &format!("line {index} is horizontal"));
        assert_close(x1, 0.0, &format!("line {index} left"));
        assert_close(x2, 1.0, &format!("line {index} right"));
        assert_close(y1, index as f64 * step, &format!("line {index} y"));
    }
    // The crossing family 2 (angle 90°) would be vertical; none is present.
    assert!(
        hatch
            .iter()
            .all(|&((_x1, y1), (_x2, y2))| (y1 - y2).abs() < EPS),
        "no vertical family-2 line"
    );
    // The next family-1 candidate still lies inside the 100-high rectangle.
    let next = 40.0 * step;
    assert!(next > 0.0 && next < 100.0, "next family-1 y={next}");
}

#[test]
fn family1_under_the_cap_still_appends_family2_until_family2_caps() {
    let step = 12.5 / std::f64::consts::SQRT_2 * 0.25;
    // ANSI37: 19 horizontal family-1 lines then 21 vertical family-2 lines.
    let geometry = section_hatch(
        (0.0, 100.0),
        (0.0, 40.0),
        0.0,
        0.25,
        Some(SectionPattern::Ansi37),
    );
    assert!(geometry.truncated, "family 2 hits the shared cap");
    let hatch = &geometry.segments[4..];
    assert_eq!(hatch.len(), HATCH_CAP);
    let family1 = 19usize;
    for (k, &((x1, y1), (x2, y2))) in hatch[..family1].iter().enumerate() {
        assert_close(y1, k as f64 * step, "family 1 y");
        assert_close(y2, k as f64 * step, "family 1 y");
        assert_close(x1, 0.0, "family 1 left");
        assert_close(x2, 100.0, "family 1 right");
    }
    for (j, &((x1, y1), (x2, y2))) in hatch[family1..].iter().enumerate() {
        assert_close(x1, 100.0 - j as f64 * step, "family 2 x");
        assert_close(x2, 100.0 - j as f64 * step, "family 2 x");
        assert_close(y1, 0.0, "family 2 bottom");
        assert_close(y2, 40.0, "family 2 top");
    }
    assert!(100.0 - 21.0 * step > 0.0, "next family-2 candidate inside");

    // ANSI32: 38 family-1 candidates then 2 phase-shifted family-2 lines.
    let step = 12.5 / std::f64::consts::SQRT_2 * 0.1;
    let family_step = 3.0 * step;
    let phase = std::f64::consts::SQRT_2 * step;
    let geometry = section_hatch(
        (0.0, 10.0),
        (0.0, 100.0),
        0.0,
        0.1,
        Some(SectionPattern::Ansi32),
    );
    assert!(geometry.truncated, "family 2 hits the shared cap");
    let hatch = &geometry.segments[4..];
    assert_eq!(hatch.len(), HATCH_CAP * 8, "40 candidates x 8 dashes");
    let groups = grouped_lines(hatch);
    assert_eq!(groups.len(), HATCH_CAP);
    for (index, (y, dashes)) in groups.iter().enumerate() {
        let expected_y = if index < 38 {
            index as f64 * family_step
        } else {
            phase + (index - 38) as f64 * family_step
        };
        assert_close(*y, expected_y, &format!("candidate line {index} y"));
        assert_eq!(dashes.len(), 8, "line {index} dash count");
    }
    assert!(phase + 2.0 * family_step > 0.0 && phase + 2.0 * family_step < 100.0);
}

#[test]
fn family1_and_family2_under_the_cap_keep_their_outputs_and_truncated_false() {
    // ANSI32 angle 0, scale 0.5: 4 family-1 lines + 3 family-2 lines.
    let geometry = section_hatch(
        (0.0, 100.0),
        (0.0, 40.0),
        0.0,
        0.5,
        Some(SectionPattern::Ansi32),
    );
    assert!(!geometry.truncated);
    let step = 12.5 / std::f64::consts::SQRT_2 * 0.5;
    let family_step = 3.0 * step;
    let phase = std::f64::consts::SQRT_2 * step;
    let hatch = &geometry.segments[4..];
    assert_eq!(hatch.len(), 7 * 16, "7 candidates x 16 dashes");
    let groups = grouped_lines(hatch);
    assert_eq!(groups.len(), 7);
    let expected_y = [
        0.0,
        family_step,
        2.0 * family_step,
        3.0 * family_step,
        phase,
        phase + family_step,
        phase + 2.0 * family_step,
    ];
    for (index, (y, dashes)) in groups.iter().enumerate() {
        assert_close(*y, expected_y[index], &format!("ANSI32 line {index} y"));
        assert_eq!(dashes.len(), 16, "ANSI32 line {index} dash count");
    }

    // ANSI37 angle 45, scale 1: 11 + 11 solid lines, unchanged.
    let geometry = section_hatch(
        (0.0, 100.0),
        (0.0, 40.0),
        45.0,
        1.0,
        Some(SectionPattern::Ansi37),
    );
    assert!(!geometry.truncated);
    assert_eq!(geometry.segments[..4], outline(0.0, 100.0, 0.0, 40.0));
    let hatch = &geometry.segments[4..];
    assert_eq!(hatch.len(), 22, "11 + 11 crossing lines");
    for &((x1, y1), (x2, y2)) in &hatch[..11] {
        assert_close(y1 - x1, y2 - x2, "family 1 slope +1");
    }
    for &((x1, y1), (x2, y2)) in &hatch[11..] {
        assert_close(y1 + x1, y2 + x2, "family 2 slope -1");
    }
}

#[test]
fn ansi31_single_family_geometry_and_cap_are_unchanged() {
    // Historical default: 11 lines, first/last endpoints bit-for-bit.
    let ansi31 = section_hatch(
        (0.0, 100.0),
        (0.0, 40.0),
        45.0,
        1.0,
        Some(SectionPattern::Ansi31),
    );
    let omitted = section_hatch((0.0, 100.0), (0.0, 40.0), 45.0, 1.0, None);
    assert!(!ansi31.truncated);
    assert_eq!(ansi31.segments, omitted.segments);
    assert_eq!(ansi31.segments[..4], outline(0.0, 100.0, 0.0, 40.0));
    let single = &ansi31.segments[4..];
    assert_eq!(single.len(), 11, "historical default single family");
    assert_eq!(single[0], ((87.5, 0.0), (100.0, 12.5)));
    assert_eq!(single[10], ((0.0, 37.5), (2.5, 40.0)));
    for &((x1, y1), (x2, y2)) in single {
        assert_close(y2 - x2, y1 - x1, "ANSI31 line slope +1");
    }
    // ANSI31 alone still caps at 40 and reports truncation.
    let capped = section_hatch(
        (0.0, 100.0),
        (0.0, 40.0),
        0.0,
        0.1,
        Some(SectionPattern::Ansi31),
    );
    assert!(capped.truncated);
    let step = 12.5 / std::f64::consts::SQRT_2 * 0.1;
    let hatch = &capped.segments[4..];
    assert_eq!(hatch.len(), HATCH_CAP);
    for (k, &((x1, y1), (x2, y2))) in hatch.iter().enumerate() {
        assert_close(y1, k as f64 * step, "ANSI31 capped y");
        assert_close(y2, k as f64 * step, "ANSI31 capped y");
        assert_close(x1, 0.0, "ANSI31 capped left");
        assert_close(x2, 100.0, "ANSI31 capped right");
    }
}

fn box_body(id: u128, max: [f64; 3]) -> DbEntity {
    let mut mesh = Mesh::default();
    for x in [0.0, max[0]] {
        for y in [0.0, max[1]] {
            for z in [0.0, max[2]] {
                mesh.vertices.push(p3(x, y, z));
            }
        }
    }
    DbEntity {
        object: DbObject {
            id: ObjectId(id),
            type_key: "AcDb3dSolid".into(),
            revision: Revision(0),
            source_handle: None,
        },
        id: EntityId(id),
        layer: LayerId(0),
        space: SpaceId::Model,
        geometry: SemanticGeometry::Body3d(Box::new(Body3d {
            kind: BodyKind::Unknown,
            exact: BodyExact::Unavailable {
                reason: "display-only section fixture".into(),
            },
            display: BodyDisplay {
                mesh,
                edges: Vec::new(),
                tolerance: None,
                precision: Precision::Approximate { error_bound: None },
                completeness: Completeness::Partial(vec!["display-only section fixture".into()]),
            },
        })),
        draw_order: id as i64,
    }
}

fn section_app(max: [f64; 3]) -> (Application, SessionState) {
    let mut b = DrawingDatabaseBuilder::new(DatabaseId(1));
    b.insert_layer(Layer {
        id: LayerId(0),
        name: "0".into(),
        visible: true,
    })
    .unwrap();
    for (id, start, end, order) in [
        (1u128, (0.0, 0.0), (max[0], 0.0), 1i64),
        (2, (max[0], 0.0), (max[0], max[1]), 2),
        (3, (max[0], max[1]), (0.0, max[1]), 3),
        (4, (0.0, max[1]), (0.0, 0.0), 4),
    ] {
        b.insert_entity(ent(
            id,
            SemanticGeometry::Line {
                start: point(start.0, start.1),
                end: point(end.0, end.1),
            },
            order,
        ))
        .unwrap();
    }
    b.insert_entity(box_body(10, max)).unwrap();
    let (app, session, _) = app_from_builder(b);
    (app, session)
}

fn execute(app: &mut Application, session: &mut SessionState, id: CommandId) {
    app.execute(
        session,
        Command {
            schema_version: 1,
            id,
            document: DocumentId(1),
            viewport: ViewportId(1),
            payload: CommandPayload::None,
        },
    )
    .expect("command");
}

fn cut_with(
    app: &mut Application,
    session: &mut SessionState,
    max_x: f64,
    max_y: f64,
    angle_deg: f64,
    scale: f64,
    pattern: SectionPattern,
) -> CadResult<CommandOutcome> {
    app.execute(
        session,
        Command {
            schema_version: 1,
            id: CommandId::SectionView,
            document: DocumentId(1),
            viewport: ViewportId(1),
            payload: CommandPayload::SectionView(crate::SectionViewInput {
                start: [0.0, max_y / 2.0],
                end: [max_x, max_y / 2.0],
                hatch_angle_deg: Some(angle_deg),
                hatch_scale: Some(scale),
                view_scale: None,
                pattern: Some(pattern),
            }),
        },
    )
}

fn section_rows(app: &Application) -> Vec<(f64, f64, f64, f64, i64)> {
    let drawing = &app.workspace.documents[&DocumentId(1)].drawing;
    let layer = drawing
        .layers()
        .find(|layer| layer.name.starts_with("SECTION_"))
        .expect("section layer");
    let mut rows: Vec<(f64, f64, f64, f64, i64)> = drawing
        .entities()
        .filter(|entity| entity.layer == layer.id && entity.space == SpaceId::Model)
        .filter_map(|entity| match &entity.geometry {
            SemanticGeometry::Line { start, end } => {
                Some((start.x, start.y, end.x, end.y, entity.draw_order))
            }
            _ => None,
        })
        .collect();
    rows.sort_by_key(|row| row.4);
    rows
}

fn hatch_segments(app: &Application) -> Vec<HatchSegment> {
    section_rows(app)
        .into_iter()
        .skip(4)
        .map(|(x1, y1, x2, y2, _)| ((x1, y1), (x2, y2)))
        .collect()
}

#[test]
fn family1_cap_command_reports_truncated_and_keeps_one_step_undo() {
    for (pattern, scale, expected_hatch, expected_rows) in [
        (SectionPattern::Ansi37, 0.1_f64, 40usize, 45usize),
        (SectionPattern::Ansi32, 0.05_f64, 640usize, 645usize),
    ] {
        // Body 10 x 60 x 100 cut along X at y=30 gives a 10 x 100 section
        // rectangle (model X x Z) so family 1 alone exceeds 40 candidates.
        let (mut app, mut session) = section_app([10.0, 60.0, 100.0]);
        execute(&mut app, &mut session, CommandId::MakeDrawing);
        let layout_id = app.workspace.documents[&DocumentId(1)]
            .drawing
            .layouts()
            .next()
            .expect("sheet")
            .id;
        let before_cut = app.workspace.documents[&DocumentId(1)].drawing.revision();
        let outcome =
            cut_with(&mut app, &mut session, 10.0, 60.0, 0.0, scale, pattern).expect("section");
        assert_eq!(outcome.diagnostics.len(), 2);
        assert_eq!(outcome.diagnostics[0].code, "drawing.section_created");
        assert!(
            outcome.diagnostics[0].message.contains(&format!(
                "({expected_rows} rows, hatch 0 deg, scale {scale})"
            )),
            "{}",
            outcome.diagnostics[0].message
        );
        assert_eq!(
            outcome.diagnostics[1].code,
            "drawing.section_hatch_truncated"
        );
        assert_eq!(
            outcome.diagnostics[1].message,
            format!(
                "SECTIONVIEW: the hatch was capped at 40 lines (angle 0 deg, scale {scale}); \
                 increase SCALE to draw fewer, longer-spaced lines"
            )
        );
        let hatch = hatch_segments(&app);
        assert_eq!(hatch.len(), expected_hatch);
        for &((x1, y1), (x2, y2)) in &hatch {
            assert_close(y1, y2, "family 1 stays horizontal");
            assert!(x1 >= -EPS && x2 <= 10.0 + EPS, "dash inside the rectangle");
        }
        let step = 12.5 / std::f64::consts::SQRT_2 * scale;
        let family_step = match pattern {
            SectionPattern::Ansi32 => 3.0 * step,
            SectionPattern::Ansi37 => step,
            SectionPattern::Ansi31 => unreachable!("only ANSI32/ANSI37 are looped"),
        };
        let groups = grouped_lines(&hatch);
        assert_eq!(groups.len(), HATCH_CAP, "40 family-1 candidates");
        for (index, (y, dashes)) in groups.iter().enumerate() {
            assert_close(
                *y,
                index as f64 * family_step,
                &format!("command line {index} y"),
            );
            let expected_dashes = match pattern {
                SectionPattern::Ansi32 => 16,
                SectionPattern::Ansi37 => 1,
                SectionPattern::Ansi31 => unreachable!("only ANSI32/ANSI37 are looped"),
            };
            assert_eq!(dashes.len(), expected_dashes, "line {index} dash count");
        }
        let rows = section_rows(&app);
        assert_eq!(rows.len(), 4 + expected_hatch);
        let expected_orders: Vec<i64> = (6000..6000 + rows.len() as i64).collect();
        assert_eq!(
            rows.iter().map(|row| row.4).collect::<Vec<_>>(),
            expected_orders,
            "outline + hatch orders stay contiguous from 6000"
        );
        let drawing = app.workspace.documents[&DocumentId(1)].drawing.clone();
        let sheet = drawing.layout(layout_id).expect("sheet");
        assert_eq!(sheet.viewports.len(), 2, "base + section viewports");
        assert!(drawing
            .layers()
            .any(|layer| layer.name.starts_with("SECTION_")));
        assert!(drawing
            .layers()
            .any(|layer| layer.name.starts_with("CUTMARK_")));
        assert!(drawing.entities().any(|entity| matches!(
            &entity.geometry,
            SemanticGeometry::Text { text, .. } if text == "SECTION A-A"
        )));
        assert_eq!(
            drawing.revision(),
            Revision(before_cut.0 + 1),
            "the truncated patterned section is a single command step"
        );
        execute(&mut app, &mut session, CommandId::Undo);
        let drawing = app.workspace.documents[&DocumentId(1)].drawing.clone();
        assert_eq!(drawing.layout(layout_id).expect("sheet").viewports.len(), 1);
        assert!(!drawing
            .layers()
            .any(|layer| layer.name.starts_with("SECTION_")));
        assert!(!drawing
            .layers()
            .any(|layer| layer.name.starts_with("CUTMARK_")));
        assert_eq!(
            drawing.revision(),
            Revision(before_cut.0 + 2),
            "the command and its undo each bump the revision once"
        );
    }
}
