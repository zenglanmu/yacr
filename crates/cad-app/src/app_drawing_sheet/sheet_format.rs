//! `SHEETFORMAT <A4|A3|A2|A1|A0|ANSI_A|ANSI_B|ANSI_C|ANSI_D|ANSI_E> [ALL]`:
//! change the paper format of the active drawing sheet, or with `ALL` migrate
//! every drawing layout in the document.
//!
//! A sheet's paper format is not a stored layout field: the drawn frame is the
//! source of truth (`sheet_size`/`view_region`). This command recognises the
//! active sheet's format from the border LINE rows `create_sheet` wrote on
//! layer 0 in paper space: all four when the frame is complete, otherwise
//! whichever border template edges remain (see `current_sheet_format`). It
//! clears every standard template line of every sheet format (border, view-frame
//! and title block of the ISO A4 through A0 and ANSI_A through ANSI_E formats)
//! and writes the target format's template, so an overlapping or residual
//! standard frame never duplicates or survives the migration; non-template paper
//! lines are kept. For the three anchored title-block TEXT rows, the first row at
//! the old format's anchor (else the first row already at the target anchor, else
//! the first row at any standard anchor) becomes the field's one row at the
//! target anchor, and every other row at a standard format's anchor for that
//! field is deleted as stale.
//!
//! Every format's template geometry is generated from its exact paper width and
//! height: the 10 mm sheet border, the view-region frame at `(30, 60)` to
//! `(width - 20, height - 20)`, and a deterministic title block anchored to the
//! lower-right corner with its left edge at `width - 130`, right edge
//! `width - 10`, horizontal divisions at `y = 29` and `y = 48`, and vertical
//! division at `x = width - 130 + 63`. The title block therefore stays 120 mm
//! wide and 38 mm high on every format, including the ANSI formats. The ISO
//! A4-A0 coordinates and diagnostics are unchanged; ANSI_A is 279.4 x 215.9 mm
//! (distinct from A4's 297 x 210 mm), ANSI_B is 431.8 x 279.4 mm, ANSI_C is
//! 558.8 x 431.8 mm, ANSI_D is 863.6 x 558.8 mm and ANSI_E is 1117.6 x 863.6 mm.
//!
//! Text content is preserved verbatim (a custom title, the maintained
//! `SHEET n/N` page number, a custom scale). A field TEXT that no longer sits
//! at its old anchor (the user moved it) is not found and is left alone; a field
//! with no standard-anchor text at all is not moved and no new text is
//! fabricated. Existing model views, paper viewports and every other paper
//! entity keep their original coordinates: only the drawn standard template
//! lines migrate. `view_region` for the new format only affects views created
//! after the switch, and the migrated view-region frame lines bound the new
//! region.
//!
//! `SHEETFORMAT <current format>` is a zero-write no-op only when the sheet is
//! already clean: the layer-0 paper template lines are exactly the target's 14
//! segments (each once, no other standard format's line, no duplicate or
//! partial frame) and every title field has at most one TEXT on a standard
//! anchor and, when present, it sits at the target anchor. An overlapping,
//! duplicated, partial or stale-title sheet of the same recognised format is
//! cleaned by the same migration.
//!
//! One validated transaction, one revision and one undo step.
//!
//! `SHEETFORMAT <format> ALL` applies the same migration to every paper layout
//! in the document (layouts ordered by id). Each layout is recognised and
//! cleaned from its own `current_sheet_format`; a layout already clean at the
//! target is skipped. Any layout without a recognisable standard frame refuses
//! the whole command before any write. All layouts share one transaction, one
//! revision and one undo step; the active space is never changed, and the
//! command does not require an active paper sheet. A document with no layout
//! refuses with `drawing.no_sheet`.

#![allow(unused_imports, unused_macros)]
use super::*;

use crate::drawing_title::{anchor_matches, DrawingTitleField};
use crate::SheetFormat;
use cad_domain::{EntityId, LayoutId, ObjectId, SemanticGeometry, SpaceId};
use cad_history::{drawing_patch, DrawingPatch, DrawingUndoRecord};

/// A paper-space line segment as `(start, end)`.
pub(crate) type PaperSegment = ((f64, f64), (f64, f64));

/// The tolerance of every exact template match. `create_sheet` writes integer
/// millimetre coordinates, so this only absorbs floating-point noise.
const TEMPLATE_EPSILON: f64 = 1e-9;

/// The four sheet-border lines for `format`, in the order `create_sheet` writes
/// them: bottom, right, top, left.
pub(crate) fn border_segments(format: SheetFormat) -> [PaperSegment; 4] {
    let (w, h) = (format.width(), format.height());
    [
        ((10.0, 10.0), (w - 10.0, 10.0)),
        ((w - 10.0, 10.0), (w - 10.0, h - 10.0)),
        ((w - 10.0, h - 10.0), (10.0, h - 10.0)),
        ((10.0, h - 10.0), (10.0, 10.0)),
    ]
}

/// The four view-region frame lines for `format` (the `view_region` rectangle).
pub(crate) fn view_frame_segments(format: SheetFormat) -> [PaperSegment; 4] {
    let (view_min, view_max) = view_region(format.width(), format.height());
    [
        (view_min, (view_max.0, view_min.1)),
        ((view_max.0, view_min.1), view_max),
        (view_max, (view_min.0, view_max.1)),
        ((view_min.0, view_max.1), view_min),
    ]
}

/// The six title-block lines for `format`: outer box, one horizontal and one
/// vertical subdivision, anchored to the lower-right corner of the sheet.
pub(crate) fn title_block_segments(format: SheetFormat) -> [PaperSegment; 6] {
    let w = format.width();
    let title_left = w - 130.0;
    let title_right = w - 10.0;
    [
        ((title_left, 10.0), (title_right, 10.0)),
        ((title_right, 10.0), (title_right, 48.0)),
        ((title_right, 48.0), (title_left, 48.0)),
        ((title_left, 48.0), (title_left, 10.0)),
        ((title_left, 29.0), (title_right, 29.0)),
        ((title_left + 63.0, 10.0), (title_left + 63.0, 48.0)),
    ]
}

/// Every template line `create_sheet` writes for `format`, in `draw_order`
/// order: 4 border lines (orders 0-3), 4 view-region frame lines (4-7) and 6
/// title-block lines (8-13).
pub(crate) fn template_lines(format: SheetFormat) -> [PaperSegment; 14] {
    let mut lines = [((0.0, 0.0), (0.0, 0.0)); 14];
    lines[0..4].copy_from_slice(&border_segments(format));
    lines[4..8].copy_from_slice(&view_frame_segments(format));
    lines[8..14].copy_from_slice(&title_block_segments(format));
    lines
}

/// The paper-space line of one entity when it is a layer-0 LINE in the
/// layout's paper space (the only rows the standard frame is recognised from).
fn paper_line(entity: &DbEntity, layout: LayoutId) -> Option<PaperSegment> {
    if entity.space != SpaceId::Paper(layout) || entity.layer != cad_domain::LayerId(0) {
        return None;
    }
    match &entity.geometry {
        SemanticGeometry::Line { start, end } => Some(((start.x, start.y), (end.x, end.y))),
        _ => None,
    }
}

fn same_point(actual: (f64, f64), expected: (f64, f64)) -> bool {
    (actual.0 - expected.0).abs() <= TEMPLATE_EPSILON
        && (actual.1 - expected.1).abs() <= TEMPLATE_EPSILON
}

/// Whether a drawn paper line is `expected` in either direction.
fn same_segment(actual: PaperSegment, expected: PaperSegment) -> bool {
    (same_point(actual.0, expected.0) && same_point(actual.1, expected.1))
        || (same_point(actual.0, expected.1) && same_point(actual.1, expected.0))
}

fn has_standard_border(drawing: &DrawingDatabase, layout: LayoutId, format: SheetFormat) -> bool {
    border_segments(format).iter().all(|expected| {
        drawing
            .entities()
            .filter_map(|entity| paper_line(entity, layout))
            .any(|actual| same_segment(actual, *expected))
    })
}

/// Whether the layout is already a clean `target` sheet: no standard-template
/// line residue and no stale or duplicated standard-anchor title text.
///
/// The 140 standard template segments (10 formats x 14) are pairwise distinct,
/// so an entity matches at most one of them. The drawn standard template line
/// set is clean only when it has exactly 14 entities and every target segment
/// is matched by exactly one of them: a missing target line, a duplicated
/// line, and any other format's template line all fail. Non-template paper
/// lines (custom geometry) do not count.
///
/// For each title field, the TEXT rows on that field's standard anchors (all
/// ten format widths, regardless of layer) must be zero (the field is absent,
/// which is allowed) or exactly one at the target anchor. Duplicates and rows
/// left on another format's anchor fail; text dragged off every standard
/// anchor is not a field row and does not affect cleanliness.
fn sheet_format_is_clean(drawing: &DrawingDatabase, layout: LayoutId, target: SheetFormat) -> bool {
    let expected = template_lines(target);
    let standard_lines: Vec<PaperSegment> = drawing
        .entities()
        .filter_map(|entity| paper_line(entity, layout))
        .filter(|actual| {
            SheetFormat::ALL.into_iter().any(|format| {
                template_lines(format)
                    .iter()
                    .any(|segment| same_segment(*actual, *segment))
            })
        })
        .collect();
    if standard_lines.len() != expected.len() {
        return false;
    }
    if !expected.iter().all(|segment| {
        standard_lines
            .iter()
            .filter(|actual| same_segment(**actual, *segment))
            .count()
            == 1
    }) {
        return false;
    }
    DrawingTitleField::ALL.into_iter().all(|field| {
        let anchored: Vec<&DbEntity> = drawing
            .entities()
            .filter(|entity| entity.space == SpaceId::Paper(layout))
            .filter(|entity| match &entity.geometry {
                SemanticGeometry::Text { position, .. } => SheetFormat::ALL
                    .into_iter()
                    .any(|format| anchor_matches(position, field, format.width())),
                _ => false,
            })
            .collect();
        match anchored.as_slice() {
            [] => true,
            [only] => matches!(
                &only.geometry,
                SemanticGeometry::Text { position, .. }
                    if anchor_matches(position, field, target.width())
            ),
            _ => false,
        }
    })
}

/// The standard format of this layout's drawn frame, or `None` when no unique
/// border geometry identifies one.
///
/// A complete frame (all four border lines of a format) wins first, in
/// `SheetFormat::ALL` order: a sheet carrying more than one complete standard
/// frame reports the first complete frame in that order (A4 before A3, ...).
/// When no complete frame exists, the format is recognised from whichever
/// border template lines are drawn: each format counts the segments of
/// `border_segments(format)` present on the layout's layer-0 paper space
/// (either stored direction, `same_segment`), and the unique format with the
/// largest count (at least one) wins. A tie between formats, or no border
/// template line at all, returns `None`; the command then refuses with
/// `drawing.sheet_frame_missing`. View-frame, title-block and arbitrary paper
/// lines are not border template lines and never count.
///
/// The forty template border segments (10 formats x 4 edges) are pairwise
/// distinct, so any single border edge uniquely identifies its format: the
/// bottom and top edges have different widths or y, and the left and right
/// edges have different heights or x.
///
/// Public so the host status snapshot can project the active sheet's format
/// (`cad_status.sheetFormat`) from the same authoritative frame.
pub fn current_sheet_format(drawing: &DrawingDatabase, layout: LayoutId) -> Option<SheetFormat> {
    if let Some(format) = SheetFormat::ALL
        .into_iter()
        .find(|format| has_standard_border(drawing, layout, *format))
    {
        return Some(format);
    }
    let drawn: Vec<PaperSegment> = drawing
        .entities()
        .filter_map(|entity| paper_line(entity, layout))
        .collect();
    let counts: Vec<(SheetFormat, usize)> = SheetFormat::ALL
        .into_iter()
        .map(|format| {
            let matched = border_segments(format)
                .iter()
                .filter(|expected| drawn.iter().any(|actual| same_segment(*actual, **expected)))
                .count();
            (format, matched)
        })
        .collect();
    let most = counts
        .iter()
        .map(|(_, matched)| *matched)
        .max()
        .unwrap_or(0);
    if most == 0 {
        return None;
    }
    let mut winners = counts
        .iter()
        .filter(|(_, matched)| *matched == most)
        .map(|(format, _)| *format);
    let winner = winners.next()?;
    winners.next().is_none().then_some(winner)
}

/// Plan the per-layout migration shared by `SHEETFORMAT <format> ALL`: delete
/// every layer-0 paper LINE matching any of the 140 standard template segments,
/// keep or move each title field's source text to the target anchor and delete
/// its stale standard-anchor texts, and allocate the target's 14 template lines
/// from `candidate`. The planning reads the untouched `drawing`, so layouts are
/// independent; only the new line ids come from `candidate`.
fn plan_layout_sheet_format(
    drawing: &DrawingDatabase,
    candidate: &mut DrawingDatabase,
    layout: LayoutId,
    current: SheetFormat,
    target: SheetFormat,
) -> (
    Vec<(EntityId, DbEntity)>,
    Vec<(EntityId, DbEntity, DbEntity)>,
    Vec<DbEntity>,
) {
    let old_width = current.width();
    let new_width = target.width();
    let mut old_segments: Vec<PaperSegment> = Vec::new();
    for format in SheetFormat::ALL {
        old_segments.extend(template_lines(format));
    }
    let mut deleted: Vec<(EntityId, DbEntity)> = drawing
        .entities()
        .filter_map(|entity| {
            let actual = paper_line(entity, layout)?;
            old_segments
                .iter()
                .any(|expected| same_segment(actual, *expected))
                .then(|| (entity.id, entity.clone()))
        })
        .collect();

    let mut moved: Vec<(EntityId, DbEntity, DbEntity)> = Vec::new();
    for field in DrawingTitleField::ALL {
        let anchored: Vec<DbEntity> = drawing
            .entities()
            .filter(|entity| entity.space == SpaceId::Paper(layout))
            .filter(|entity| match &entity.geometry {
                SemanticGeometry::Text { position, .. } => SheetFormat::ALL
                    .into_iter()
                    .any(|format| anchor_matches(position, field, format.width())),
                _ => false,
            })
            .cloned()
            .collect();
        let source = anchored
            .iter()
            .find(|entity| match &entity.geometry {
                SemanticGeometry::Text { position, .. } => {
                    anchor_matches(position, field, old_width)
                }
                _ => false,
            })
            .or_else(|| {
                anchored.iter().find(|entity| match &entity.geometry {
                    SemanticGeometry::Text { position, .. } => {
                        anchor_matches(position, field, new_width)
                    }
                    _ => false,
                })
            })
            .or_else(|| anchored.first());
        let Some(before) = source.cloned() else {
            continue;
        };
        for entity in anchored.iter().filter(|entity| entity.id != before.id) {
            if !deleted.iter().any(|(existing, _)| *existing == entity.id) {
                deleted.push((entity.id, entity.clone()));
            }
        }
        let mut after = before.clone();
        if let SemanticGeometry::Text { position, .. } = &mut after.geometry {
            *position = field.anchor_on(new_width);
        }
        if after != before {
            moved.push((before.id, before, after));
        }
    }

    let mut inserted: Vec<DbEntity> = Vec::new();
    for (index, (a, b)) in template_lines(target).iter().enumerate() {
        let id = candidate.allocate_entity_id();
        inserted.push(line_entity(id, layout, *a, *b, index as i64));
    }
    (deleted, moved, inserted)
}

impl Application {
    /// `SHEETFORMAT <A4|A3|A2|A1|A0|ANSI_A|ANSI_B|ANSI_C|ANSI_D|ANSI_E> [ALL]`:
    /// migrate the active sheet's frame, view frame, title block and anchored
    /// title texts to the target paper format; `ALL` migrates every drawing
    /// layout instead.
    pub(crate) fn sheet_format(
        &mut self,
        session: &mut SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let target = match &command.payload {
            CommandPayload::SheetFormat(format) | CommandPayload::SheetFormatAll(format) => *format,
            _ => {
                return Err(invalid(
                    "drawing.sheet_format_payload",
                    "SHEETFORMAT takes a required sheet format A4, A3, A2, A1 or A0 \
                     or ANSI_A, ANSI_B, ANSI_C, ANSI_D or ANSI_E [ALL]",
                ))
            }
        };
        if matches!(&command.payload, CommandPayload::SheetFormatAll(_)) {
            return self.sheet_format_all(command, target);
        }
        let SpaceId::Paper(layout) = session.active_space else {
            return Err(invalid(
                "drawing.no_sheet",
                "SHEETFORMAT changes the active paper sheet; switch to a sheet first",
            ));
        };
        let document_id = command.document;
        let drawing = self.drawing(document_id)?.clone();
        let Some(current) = current_sheet_format(&drawing, layout) else {
            return Err(invalid(
                "drawing.sheet_frame_missing",
                "the active sheet has no standard frame",
            ));
        };
        if current == target && sheet_format_is_clean(&drawing, layout, target) {
            return Ok(CommandOutcome {
                objects: Vec::new(),
                changes: None,
                diagnostics: vec![Diagnostic {
                    object: None,
                    code: "drawing.sheet_format_unchanged".into(),
                    message: format!(
                        "SHEETFORMAT: layout {} is already {}",
                        layout.0,
                        target.token()
                    ),
                }],
                measurement: None,
                point_report: None,
            });
        }

        let old_width = current.width();
        let new_width = target.width();
        // Every standard format's template is stale: a sheet can carry more
        // than one complete or residual standard frame (copied, hand-drawn or
        // left behind by earlier behaviour), and any template line left in
        // place would duplicate or bloat the target frame. Match the union of
        // all ten standard templates (140 segments); a custom layer-0 paper
        // line is not any standard template line and stays.
        let mut old_segments: Vec<PaperSegment> = Vec::new();
        for format in SheetFormat::ALL {
            old_segments.extend(template_lines(format));
        }
        let mut deleted: Vec<(EntityId, DbEntity)> = drawing
            .entities()
            .filter_map(|entity| {
                let actual = paper_line(entity, layout)?;
                old_segments
                    .iter()
                    .any(|expected| same_segment(actual, *expected))
                    .then(|| (entity.id, entity.clone()))
            })
            .collect();

        // The field identity is the anchor (see `drawing_title`). The field's
        // source is, in order: the first TEXT at the old format's anchor, else
        // the first TEXT already at the target anchor, else the first TEXT at
        // any standard format's anchor. The source is kept or moved to the
        // target anchor, and every other TEXT at a standard format's anchor
        // for that field is deleted as stale. A field with no standard-anchor
        // text is left untouched (no text is invented, moved or deleted). A
        // title row the user dragged off every standard anchor is not found
        // and is skipped.
        let mut moved: Vec<(EntityId, DbEntity, DbEntity)> = Vec::new();
        for field in DrawingTitleField::ALL {
            let anchored: Vec<DbEntity> = drawing
                .entities()
                .filter(|entity| entity.space == SpaceId::Paper(layout))
                .filter(|entity| match &entity.geometry {
                    SemanticGeometry::Text { position, .. } => SheetFormat::ALL
                        .into_iter()
                        .any(|format| anchor_matches(position, field, format.width())),
                    _ => false,
                })
                .cloned()
                .collect();
            let source = anchored
                .iter()
                .find(|entity| match &entity.geometry {
                    SemanticGeometry::Text { position, .. } => {
                        anchor_matches(position, field, old_width)
                    }
                    _ => false,
                })
                .or_else(|| {
                    anchored.iter().find(|entity| match &entity.geometry {
                        SemanticGeometry::Text { position, .. } => {
                            anchor_matches(position, field, new_width)
                        }
                        _ => false,
                    })
                })
                .or_else(|| anchored.first());
            let Some(before) = source.cloned() else {
                continue;
            };
            for entity in anchored.iter().filter(|entity| entity.id != before.id) {
                if !deleted.iter().any(|(existing, _)| *existing == entity.id) {
                    deleted.push((entity.id, entity.clone()));
                }
            }
            let mut after = before.clone();
            if let SemanticGeometry::Text { position, .. } = &mut after.geometry {
                *position = field.anchor_on(new_width);
            }
            if after != before {
                moved.push((before.id, before, after));
            }
        }

        let mut candidate = drawing;
        let template = template_lines(target);
        // Every template line moves to the target format: border (orders 0-3),
        // view-region frame (4-7) and title block (8-13). A missing old line
        // simply matches nothing and is skipped; the target always writes 14.
        let mut inserted: Vec<DbEntity> = Vec::new();
        for (index, (a, b)) in template.iter().enumerate() {
            let id = candidate.allocate_entity_id();
            inserted.push(line_entity(id, layout, *a, *b, index as i64));
        }

        let transaction = next_transaction_id();
        let mut change_set = {
            let mut staged = candidate.begin_drawing_transaction("sheetformat", transaction)?;
            for (id, _) in &deleted {
                staged.delete_entity(*id)?;
            }
            for (_, _, after) in &moved {
                staged.update_entity(after.clone())?;
            }
            for entity in &inserted {
                staged.insert_entity(entity.clone())?;
            }
            staged.commit()?
        };
        // The new ids were allocated before the staged batch, so the database's
        // watermark diff cannot see them; the header (id counters) is dirty and
        // must be rewritten or a reopened document would reuse them.
        change_set.scope.header();

        let mut patches: Vec<DrawingPatch> = deleted
            .iter()
            .map(|(id, before)| drawing_patch(*id, Some(before.clone()), None))
            .collect();
        patches.extend(moved.iter().map(|(id, before, after)| {
            drawing_patch(*id, Some(before.clone()), Some(after.clone()))
        }));
        patches.extend(
            inserted
                .iter()
                .map(|entity| drawing_patch(entity.id, None, Some(entity.clone()))),
        );
        let mut objects: Vec<ObjectId> = inserted
            .iter()
            .map(|entity| ObjectId(entity.id.0))
            .collect();
        objects.extend(moved.iter().map(|(id, _, _)| ObjectId(id.0)));
        self.publish_candidate(
            document_id,
            candidate,
            DrawingUndoRecord {
                transaction,
                label: "sheetformat".into(),
                patches,
                block_patches: Vec::new(),
                layer_patches: Vec::new(),
                style_patches: Vec::new(),
                dim_style_patches: Vec::new(),
                mleader_style_patches: Vec::new(),
                layout_patches: Vec::new(),
                merge_key: None,
            },
        )?;
        Ok(CommandOutcome {
            objects,
            changes: Some(Arc::new(change_set)),
            diagnostics: vec![Diagnostic {
                object: None,
                code: "drawing.sheet_format".into(),
                message: format!(
                    "SHEETFORMAT: sheet format {} -> {} on layout {} ({} border, view-frame and \
                     title-block lines replaced, {} title text rows moved); existing views and \
                     viewports keep their coordinates",
                    current.token(),
                    target.token(),
                    layout.0,
                    inserted.len(),
                    moved.len()
                ),
            }],
            measurement: None,
            point_report: None,
        })
    }

    /// `SHEETFORMAT <A4|A3|A2|A1|A0|ANSI_A|ANSI_B|ANSI_C|ANSI_D|ANSI_E> ALL`:
    /// migrate every paper layout in the document to the target format in one
    /// transaction. A layout without a recognisable standard frame refuses the
    /// whole command before any write; a layout already clean at the target is
    /// skipped. The active space is never read or changed.
    fn sheet_format_all(
        &mut self,
        command: &Command,
        target: SheetFormat,
    ) -> CadResult<CommandOutcome> {
        let document_id = command.document;
        let drawing = self.drawing(document_id)?.clone();
        let mut layout_ids: Vec<LayoutId> = drawing.layouts().map(|layout| layout.id).collect();
        layout_ids.sort_by_key(|layout| layout.0);
        if layout_ids.is_empty() {
            return Err(invalid(
                "drawing.no_sheet",
                "SHEETFORMAT ALL needs at least one drawing layout; this document has none",
            ));
        }
        let mut currents: Vec<(LayoutId, SheetFormat)> = Vec::with_capacity(layout_ids.len());
        for layout in &layout_ids {
            let Some(current) = current_sheet_format(&drawing, *layout) else {
                return Err(invalid(
                    "drawing.sheet_frame_missing",
                    format!(
                        "SHEETFORMAT ALL: layout {} has no standard frame; no layout was changed",
                        layout.0
                    ),
                ));
            };
            currents.push((*layout, current));
        }
        let total = layout_ids.len();
        let pending: Vec<(LayoutId, SheetFormat)> = currents
            .iter()
            .copied()
            .filter(|(layout, current)| {
                *current != target || !sheet_format_is_clean(&drawing, *layout, target)
            })
            .collect();
        if pending.is_empty() {
            return Ok(CommandOutcome {
                objects: Vec::new(),
                changes: None,
                diagnostics: vec![Diagnostic {
                    object: None,
                    code: "drawing.sheet_format_unchanged".into(),
                    message: format!(
                        "SHEETFORMAT ALL: all {} layout(s) are already {}",
                        total,
                        target.token()
                    ),
                }],
                measurement: None,
                point_report: None,
            });
        }

        let mut candidate = drawing.clone();
        let mut deleted: Vec<(EntityId, DbEntity)> = Vec::new();
        let mut moved: Vec<(EntityId, DbEntity, DbEntity)> = Vec::new();
        let mut inserted: Vec<DbEntity> = Vec::new();
        let mut detail: Vec<String> = Vec::new();
        for (layout, current) in &pending {
            let (layout_deleted, layout_moved, layout_inserted) =
                plan_layout_sheet_format(&drawing, &mut candidate, *layout, *current, target);
            detail.push(format!(
                "layout {} {} -> {}",
                layout.0,
                current.token(),
                target.token()
            ));
            deleted.extend(layout_deleted);
            moved.extend(layout_moved);
            inserted.extend(layout_inserted);
        }

        let transaction = next_transaction_id();
        let mut change_set = {
            let mut staged = candidate.begin_drawing_transaction("sheetformat", transaction)?;
            for (id, _) in &deleted {
                staged.delete_entity(*id)?;
            }
            for (_, _, after) in &moved {
                staged.update_entity(after.clone())?;
            }
            for entity in &inserted {
                staged.insert_entity(entity.clone())?;
            }
            staged.commit()?
        };
        change_set.scope.header();

        let mut patches: Vec<DrawingPatch> = deleted
            .iter()
            .map(|(id, before)| drawing_patch(*id, Some(before.clone()), None))
            .collect();
        patches.extend(moved.iter().map(|(id, before, after)| {
            drawing_patch(*id, Some(before.clone()), Some(after.clone()))
        }));
        patches.extend(
            inserted
                .iter()
                .map(|entity| drawing_patch(entity.id, None, Some(entity.clone()))),
        );
        let mut objects: Vec<ObjectId> = inserted
            .iter()
            .map(|entity| ObjectId(entity.id.0))
            .collect();
        objects.extend(moved.iter().map(|(id, _, _)| ObjectId(id.0)));
        self.publish_candidate(
            document_id,
            candidate,
            DrawingUndoRecord {
                transaction,
                label: "sheetformat".into(),
                patches,
                block_patches: Vec::new(),
                layer_patches: Vec::new(),
                style_patches: Vec::new(),
                dim_style_patches: Vec::new(),
                mleader_style_patches: Vec::new(),
                layout_patches: Vec::new(),
                merge_key: None,
            },
        )?;
        Ok(CommandOutcome {
            objects,
            changes: Some(Arc::new(change_set)),
            diagnostics: vec![Diagnostic {
                object: None,
                code: "drawing.sheet_format".into(),
                message: format!(
                    "SHEETFORMAT {} ALL: migrated {} of {} layout(s) to {} ({} border, view-frame \
                     and title-block lines replaced, {} title text rows moved; {}); existing views \
                     and viewports keep their coordinates",
                    target.token(),
                    pending.len(),
                    total,
                    target.token(),
                    inserted.len(),
                    moved.len(),
                    detail.join("; ")
                ),
            }],
            measurement: None,
            point_report: None,
        })
    }
}
