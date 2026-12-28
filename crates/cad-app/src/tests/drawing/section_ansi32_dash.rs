//! `SECTIONVIEW ... PATTERN ANSI32`: dashed parallel hatch families.
//!
//! `ANSI32` keeps the two parallel families at `3 * step` normal spacing with
//! the second shifted by `sqrt(2) * step`, but each candidate line is split
//! into dashes of `step` separated by gaps of `step / 2` (the built-in `.pat`
//! `0.375 / .125 / -.0625` ratio). The dash phase is anchored at the pattern
//! origin via the global line parameter `t = p · direction` (including
//! negative `t`), clipped to the section rectangle, and the `HATCH_CAP` of 40
//! counts candidate lines rather than dash segments.

use super::*;
use crate::app_drawing_section_hatch::{section_hatch, HatchGeometry, HatchSegment, HATCH_CAP};
use crate::tests::inquiry::app_from_builder;
use crate::SectionPattern;

const EPS: f64 = 1e-9;

fn assert_close(actual: f64, expected: f64, what: &str) {
    assert!(
        (actual - expected).abs() < EPS,
        "{what}: {actual} vs {expected}"
    );
}

fn ansi32_hatch(
    x0: f64,
    x1: f64,
    y0: f64,
    y1: f64,
    angle_deg: f64,
    scale: f64,
) -> HatchGeometry {
    section_hatch(
        (x0, x1),
        (y0, y1),
        angle_deg,
        scale,
        Some(SectionPattern::Ansi32),
    )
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
fn ansi32_zero_angle_dashes_use_step_and_half_step_gap_with_family_phase() {
    let geometry = ansi32_hatch(0.0, 100.0, 0.0, 40.0, 0.0, 1.0);
    assert!(!geometry.truncated);
    assert_eq!(geometry.segments[..4], outline(0.0, 100.0, 0.0, 40.0));
    let step = 12.5 / std::f64::consts::SQRT_2;
    let dash = step;
    let gap = step / 2.0;
    let period = dash + gap;
    let expected_y = [
        0.0,
        3.0 * step,
        std::f64::consts::SQRT_2 * step,
        std::f64::consts::SQRT_2 * step + 3.0 * step,
    ];
    let hatch = &geometry.segments[4..];
    assert_eq!(hatch.len(), 4 * 8, "4 candidate lines x 8 dashes");
    for (line, &y) in expected_y.iter().enumerate() {
        let dashes = &hatch[line * 8..(line + 1) * 8];
        for (j, &((x1, y1), (x2, y2))) in dashes.iter().enumerate() {
            assert_close(y1, y, &format!("line {line} dash {j} y1"));
            assert_close(y2, y, &format!("line {line} dash {j} y2"));
            assert!(x2 > x1 + EPS, "line {line} dash {j} has positive length");
            assert!(
                (-EPS..=100.0 + EPS).contains(&x1) && (-EPS..=100.0 + EPS).contains(&x2),
                "line {line} dash {j} inside the rectangle"
            );
            assert_close(
                x1,
                j as f64 * period,
                &format!("line {line} dash {j} start"),
            );
            let expected_end = if j == 7 {
                100.0
            } else {
                j as f64 * period + dash
            };
            assert_close(
                x2,
                expected_end,
                &format!("line {line} dash {j} end"),
            );
            if j == 0 {
                assert_close(x2 - x1, dash, &format!("line {line} first dash length"));
            } else if j == 7 {
                assert_close(
                    x2 - x1,
                    100.0 - 7.0 * period,
                    &format!("line {line} clipped last dash length"),
                );
            } else {
                assert_close(x2 - x1, dash, &format!("line {line} dash {j} length"));
            }
        }
        for pair in dashes.windows(2) {
            assert_close(
                pair[1].0 .0 - pair[0].1 .0,
                gap,
                &format!("line {line} dash gap"),
            );
        }
    }
    assert_close(expected_y[1] - expected_y[0], 3.0 * step, "family 1 spacing");
    assert_close(expected_y[3] - expected_y[2], 3.0 * step, "family 2 spacing");
    assert_close(
        expected_y[2] - expected_y[0],
        std::f64::consts::SQRT_2 * step,
        "family 2 phase from offset_low",
    );
    assert_eq!(geometry.segments.len(), 4 + 32);
}

#[test]
fn ansi32_angle_and_scale_keep_the_dash_and_gap_ratio() {
    let angle = 45.0_f64;
    let scale = 2.0_f64;
    let geometry = ansi32_hatch(0.0, 100.0, 0.0, 40.0, angle, scale);
    assert!(!geometry.truncated);
    let step = 12.5 / std::f64::consts::SQRT_2 * scale;
    let dash = step;
    let gap = step / 2.0;
    let period = dash + gap;
    let theta = angle.to_radians();
    let direction = (theta.cos(), theta.sin());
    let normal = (-direction.1, direction.0);
    let offset_low = [(0.0, 0.0), (100.0, 0.0), (100.0, 40.0), (0.0, 40.0)]
        .iter()
        .map(|&(x, y)| normal.0 * x + normal.1 * y)
        .fold(f64::INFINITY, f64::min);
    let expected_offsets = [
        offset_low + 3.0 * step,
        offset_low + std::f64::consts::SQRT_2 * step,
        offset_low + std::f64::consts::SQRT_2 * step + 3.0 * step,
    ];
    let counts = [2usize, 2, 2];
    let hatch = &geometry.segments[4..];
    assert_eq!(hatch.len(), 6, "3 candidate lines split into 2 + 2 + 2 dashes");
    let mut index = 0;
    for (line, (&line_offset, &count)) in expected_offsets.iter().zip(counts.iter()).enumerate() {
        let mut previous_end: Option<f64> = None;
        for j in 0..count {
            let ((x1, y1), (x2, y2)) = hatch[index];
            index += 1;
            for (x, y) in [(x1, y1), (x2, y2)] {
                assert_close(
                    normal.0 * x + normal.1 * y,
                    line_offset,
                    &format!("line {line} dash {j} normal offset"),
                );
                assert!(
                    (-EPS..=100.0 + EPS).contains(&x) && (-EPS..=40.0 + EPS).contains(&y),
                    "endpoint ({x}, {y}) outside the section rectangle"
                );
            }
            let dx = x2 - x1;
            let dy = y2 - y1;
            let length = (dx * dx + dy * dy).sqrt();
            assert!(length > EPS, "line {line} dash {j} has positive length");
            assert_close(
                dx * direction.0 + dy * direction.1,
                length,
                &format!("line {line} dash {j} direction"),
            );
            let t1 = x1 * direction.0 + y1 * direction.1;
            let t2 = x2 * direction.0 + y2 * direction.1;
            assert!(t2 > t1 + EPS, "line {line} dash {j} ascends in t");
            // The dash start lands exactly on `k * period` in the
            // implementation; the projection back to `t` can round a few
            // ulps below it, so tolerate that when picking the slot.
            let k = (t1 / period + 1e-9).floor();
            assert!(
                t1 >= k * period - EPS && t2 <= k * period + dash + EPS,
                "line {line} dash {j} [{t1}, {t2}] outside dash [{}, {}]",
                k * period,
                k * period + dash
            );
            assert!(
                t2 - t1 <= dash + EPS,
                "line {line} dash {j} is at most step"
            );
            let on_boundary = |(x, y): (f64, f64)| {
                x.abs() < EPS
                    || (x - 100.0).abs() < EPS
                    || y.abs() < EPS
                    || (y - 40.0).abs() < EPS
            };
            if !on_boundary((x1, y1)) && !on_boundary((x2, y2)) {
                assert_close(
                    t2 - t1,
                    dash,
                    &format!("line {line} dash {j} length"),
                );
            }
            if let Some(previous) = previous_end {
                assert_close(
                    t1 - previous,
                    gap,
                    &format!("line {line} dash {j} gap"),
                );
            }
            previous_end = Some(t2);
        }
    }
}

#[test]
fn ansi32_clips_first_and_last_dashes_to_the_rectangle_without_zero_length_segments() {
    let geometry = ansi32_hatch(1.0, 100.0, 0.0, 40.0, 0.0, 1.0);
    assert!(!geometry.truncated);
    let spacing = 99.0 / 8.0;
    let step = spacing / std::f64::consts::SQRT_2;
    let gap = step / 2.0;
    let period = step + gap;
    let expected_y = [
        0.0,
        3.0 * step,
        std::f64::consts::SQRT_2 * step,
        std::f64::consts::SQRT_2 * step + 3.0 * step,
    ];
    let hatch = &geometry.segments[4..];
    assert_eq!(hatch.len(), 32);
    for (line, &y) in expected_y.iter().enumerate() {
        let dashes = &hatch[line * 8..(line + 1) * 8];
        for (j, &((x1, y1), (x2, y2))) in dashes.iter().enumerate() {
            assert_close(y1, y, &format!("line {line} dash {j} y1"));
            assert_close(y2, y, &format!("line {line} dash {j} y2"));
            assert!(x2 > x1 + EPS, "line {line} dash {j} has positive length");
            assert!(
                (1.0 - EPS..=100.0 + EPS).contains(&x1)
                    && (1.0 - EPS..=100.0 + EPS).contains(&x2),
                "line {line} dash {j} stays inside the clipped rectangle"
            );
            let expected_start = if j == 0 {
                1.0
            } else {
                j as f64 * period
            };
            let expected_end = if j == 7 {
                100.0
            } else {
                j as f64 * period + step
            };
            assert_close(
                x1,
                expected_start,
                &format!("line {line} dash {j} start"),
            );
            assert_close(x2, expected_end, &format!("line {line} dash {j} end"));
            if j == 0 {
                assert_close(
                    x2 - x1,
                    step - 1.0,
                    &format!("line {line} clipped first dash length"),
                );
                assert!(x2 - x1 < step, "first dash is shorter than step");
            } else if j == 7 {
                assert_close(
                    x2 - x1,
                    100.0 - 7.0 * period,
                    &format!("line {line} clipped last dash length"),
                );
                assert!(x2 - x1 < step, "last dash is shorter than step");
            } else {
                assert_close(x2 - x1, step, &format!("line {line} dash {j} length"));
            }
        }
        for pair in dashes.windows(2) {
            assert_close(
                pair[1].0 .0 - pair[0].1 .0,
                gap,
                &format!("line {line} dash gap"),
            );
            assert!(
                pair[0].0 .0 < pair[1].0 .0,
                "line {line} dashes stay in ascending order"
            );
        }
    }
}

#[test]
fn ansi32_anchors_the_dash_phase_at_the_origin_for_negative_t() {
    let geometry = ansi32_hatch(-50.0, 50.0, 0.0, 40.0, 0.0, 1.0);
    assert!(!geometry.truncated);
    let step = 12.5 / std::f64::consts::SQRT_2;
    let gap = step / 2.0;
    let period = step + gap;
    let expected_y = [
        0.0,
        3.0 * step,
        std::f64::consts::SQRT_2 * step,
        std::f64::consts::SQRT_2 * step + 3.0 * step,
    ];
    let hatch = &geometry.segments[4..];
    assert_eq!(hatch.len(), 32);
    for (line, &y) in expected_y.iter().enumerate() {
        let dashes = &hatch[line * 8..(line + 1) * 8];
        // floor(-50 / period) = -4: dash slots k = -4..=3.
        assert_close(
            dashes[0].0 .0,
            -50.0,
            &format!("line {line} clipped first dash start"),
        );
        assert_close(
            dashes[0].1 .0,
            -4.0 * period + step,
            &format!("line {line} clipped first dash end"),
        );
        assert_close(
            dashes[0].1 .0 - dashes[0].0 .0,
            (-4.0 * period + step) - (-50.0),
            &format!("line {line} clipped first dash length"),
        );
        for (j, &((x1, y1), (x2, y2))) in dashes.iter().enumerate().skip(1) {
            let k = j as i64 - 4;
            assert_close(y1, y, &format!("line {line} dash {j} y1"));
            assert_close(y2, y, &format!("line {line} dash {j} y2"));
            assert_close(
                x1,
                k as f64 * period,
                &format!("line {line} dash {j} start at k*period"),
            );
            assert_close(
                x2,
                k as f64 * period + step,
                &format!("line {line} dash {j} end at k*period+step"),
            );
            assert_close(
                x2 - x1,
                step,
                &format!("line {line} dash {j} length"),
            );
        }
        // The k = 0 dash starts exactly at the pattern origin t = 0.
        assert_close(
            dashes[4].0 .0,
            0.0,
            &format!("line {line} dash k=0 starts at the origin"),
        );
        assert_close(
            dashes[4].1 .0,
            step,
            &format!("line {line} dash k=0 ends at step"),
        );
        for pair in dashes.windows(2) {
            assert_close(
                pair[1].0 .0 - pair[0].1 .0,
                gap,
                &format!("line {line} dash gap"),
            );
        }
    }
}

#[test]
fn ansi32_cap_counts_candidate_lines_not_dash_segments() {
    assert_eq!(HATCH_CAP, 40);
    // Under the cap: 7 candidate lines x 16 dashes = 112 segments.
    let under = ansi32_hatch(0.0, 100.0, 0.0, 40.0, 0.0, 0.5);
    assert!(!under.truncated);
    let step = 12.5 / std::f64::consts::SQRT_2 * 0.5;
    let family_step = 3.0 * step;
    let phase = std::f64::consts::SQRT_2 * step;
    let period = step * 1.5;
    let hatch = &under.segments[4..];
    assert_eq!(hatch.len(), 7 * 16);
    assert!(hatch.len() > HATCH_CAP, "dash segments may exceed the cap");
    let expected_y = [
        0.0,
        family_step,
        2.0 * family_step,
        3.0 * family_step,
        phase,
        phase + family_step,
        phase + 2.0 * family_step,
    ];
    for (line, &y) in expected_y.iter().enumerate() {
        let dashes = &hatch[line * 16..(line + 1) * 16];
        for (j, &((x1, y1), (x2, y2))) in dashes.iter().enumerate() {
            assert_close(y1, y, &format!("line {line} dash {j} y1"));
            assert_close(y2, y, &format!("line {line} dash {j} y2"));
            assert_close(
                x1,
                j as f64 * period,
                &format!("line {line} dash {j} start"),
            );
            let expected_end = if j == 15 {
                100.0
            } else {
                j as f64 * period + step
            };
            assert_close(
                x2,
                expected_end,
                &format!("line {line} dash {j} end"),
            );
        }
    }
    // Over the cap: family 1 fills 38 candidates, family 2 emits 2 more and
    // then hits the cap (40 candidate lines x 8 dashes = 320 segments).
    let over = ansi32_hatch(0.0, 10.0, 0.0, 100.0, 0.0, 0.1);
    assert!(over.truncated);
    let step = 12.5 / std::f64::consts::SQRT_2 * 0.1;
    let family_step = 3.0 * step;
    let phase = std::f64::consts::SQRT_2 * step;
    let period = step * 1.5;
    let hatch = &over.segments[4..];
    assert_eq!(hatch.len(), 40 * 8);
    let groups = grouped_lines(hatch);
    assert_eq!(groups.len(), HATCH_CAP, "40 candidate lines emitted");
    for (line, (y, dashes)) in groups.iter().enumerate() {
        let expected_y = if line < 38 {
            line as f64 * family_step
        } else {
            phase + (line - 38) as f64 * family_step
        };
        assert_close(
            *y,
            expected_y,
            &format!("candidate line {line} y"),
        );
        assert_eq!(dashes.len(), 8, "line {line} dash count");
        for (j, &((x1, y1), (x2, y2))) in dashes.iter().enumerate() {
            assert_close(y1, *y, &format!("line {line} dash {j} y1"));
            assert_close(y2, *y, &format!("line {line} dash {j} y2"));
            assert_close(
                x1,
                j as f64 * period,
                &format!("line {line} dash {j} start"),
            );
            let expected_end = if j == 7 {
                10.0
            } else {
                j as f64 * period + step
            };
            assert_close(
                x2,
                expected_end,
                &format!("line {line} dash {j} end"),
            );
        }
    }
    let next = phase + 2.0 * family_step;
    assert!(next < 100.0, "next candidate y={next}");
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

fn cut_with_scale(
    app: &mut Application,
    session: &mut SessionState,
    max_x: f64,
    max_y: f64,
    angle_deg: f64,
    scale: f64,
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
                pattern: Some(SectionPattern::Ansi32),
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
fn ansi32_command_keeps_the_truncated_diagnostic_and_dash_segments_under_the_cap() {
    // Under the cap: 7 candidate lines x 16 dashes = 112 segments, no
    // `drawing.section_hatch_truncated` diagnostic.
    let (mut app, mut session) = section_app([100.0, 60.0, 40.0]);
    execute(&mut app, &mut session, CommandId::MakeDrawing);
    let outcome =
        cut_with_scale(&mut app, &mut session, 100.0, 60.0, 0.0, 0.5).expect("section");
    assert_eq!(outcome.diagnostics.len(), 1);
    assert_eq!(outcome.diagnostics[0].code, "drawing.section_created");
    assert!(
        outcome.diagnostics[0]
            .message
            .contains("hatch 0 deg, scale 0.5"),
        "{}",
        outcome.diagnostics[0].message
    );
    let hatch = hatch_segments(&app);
    assert_eq!(hatch.len(), 7 * 16, "112 dash segments");
    assert!(hatch.len() > HATCH_CAP, "dash segments exceed the line cap");
    let step = 12.5 / std::f64::consts::SQRT_2 * 0.5;
    let family_step = 3.0 * step;
    let phase = std::f64::consts::SQRT_2 * step;
    let groups = grouped_lines(&hatch);
    assert_eq!(groups.len(), 7, "candidate lines, not dashes, count");
    for (line, (y, dashes)) in groups.iter().enumerate() {
        let expected_y = if line < 4 {
            line as f64 * family_step
        } else {
            phase + (line - 4) as f64 * family_step
        };
        assert_close(*y, expected_y, &format!("candidate line {line} y"));
        assert_eq!(dashes.len(), 16, "line {line} dash count");
    }
    assert!(outcome
        .diagnostics
        .iter()
        .all(|diagnostic| diagnostic.code != "drawing.section_hatch_truncated"));
    assert_eq!(outcome.diagnostics[0].code, "drawing.section_created");

    // Over the cap: 38 family-1 candidates + 2 family-2 candidates = 40
    // candidate lines x 8 dashes = 320 segments, with the unchanged
    // `drawing.section_hatch_truncated` code and message.
    let (mut app, mut session) = section_app([10.0, 60.0, 100.0]);
    execute(&mut app, &mut session, CommandId::MakeDrawing);
    let outcome =
        cut_with_scale(&mut app, &mut session, 10.0, 60.0, 0.0, 0.1).expect("section");
    assert_eq!(outcome.diagnostics.len(), 2);
    assert_eq!(outcome.diagnostics[0].code, "drawing.section_created");
    assert!(
        outcome.diagnostics[0]
            .message
            .contains("(325 rows, hatch 0 deg, scale 0.1)"),
        "{}",
        outcome.diagnostics[0].message
    );
    assert_eq!(
        outcome.diagnostics[1].code,
        "drawing.section_hatch_truncated"
    );
    assert_eq!(
        outcome.diagnostics[1].message,
        "SECTIONVIEW: the hatch was capped at 40 lines (angle 0 deg, scale 0.1); \
         increase SCALE to draw fewer, longer-spaced lines"
    );
    let hatch = hatch_segments(&app);
    assert_eq!(hatch.len(), 40 * 8, "320 dash segments");
    let step = 12.5 / std::f64::consts::SQRT_2 * 0.1;
    let family_step = 3.0 * step;
    let phase = std::f64::consts::SQRT_2 * step;
    let groups = grouped_lines(&hatch);
    assert_eq!(groups.len(), HATCH_CAP, "40 candidate lines");
    for (line, (y, dashes)) in groups.iter().enumerate() {
        let expected_y = if line < 38 {
            line as f64 * family_step
        } else {
            phase + (line - 38) as f64 * family_step
        };
        assert_close(
            *y,
            expected_y,
            &format!("candidate line {line} y"),
        );
        assert_eq!(dashes.len(), 8, "line {line} dash count");
    }
    let next = phase + 2.0 * family_step;
    assert!(next > 0.0 && next < 100.0, "next candidate y={next}");
    assert_eq!(section_rows(&app).len(), 4 + 40 * 8);
}

#[test]
fn ansi31_and_ansi37_keep_their_historical_geometry() {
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
        assert!(
            (y2 - x2 - (y1 - x1)).abs() < EPS,
            "ANSI31 line slope +1"
        );
    }
    let ansi37 = section_hatch(
        (0.0, 100.0),
        (0.0, 40.0),
        45.0,
        1.0,
        Some(SectionPattern::Ansi37),
    );
    assert!(!ansi37.truncated);
    assert_eq!(ansi37.segments[..4], ansi31.segments[..4]);
    assert_eq!(ansi37.segments.len(), 4 + 22, "11 + 11 crossing lines");
    assert_eq!(&ansi37.segments[4..15], single);
    for &((x1, y1), (x2, y2)) in &ansi37.segments[15..] {
        assert!(
            (y2 + x2 - (y1 + x1)).abs() < EPS,
            "ANSI37 crossing family slope -1"
        );
    }
}
