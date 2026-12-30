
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
/// For each title field (title, sheet, scale, project, author, project number,
/// client, issue date), the TEXT rows on that field's standard anchors (all ten
/// format widths, regardless of layer) must be zero (the field is absent, which
/// is allowed) or exactly one at the target anchor. Duplicates and rows left on
/// another format's anchor fail; text dragged off every standard anchor is not a
/// field row and does not affect cleanliness.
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
