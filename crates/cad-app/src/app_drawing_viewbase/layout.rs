//! Band layout, layer bookkeeping and viewport helpers for the recorded
//! model-document views (`VIEWBASE`/`VIEWPROJ`).
//!
//! A source-view sheet keeps its initial sheet viewport (index 0) in the left
//! band of the sheet's view region and stacks every recorded source view in
//! the right column, top to bottom, separated by the same scaled `8 mm` gutter
//! the `DRAWVIEW` projected-view bands use. Every existing recorded view is
//! re-fitted into its band on each append (keeping its recorded `SCALE`), the
//! initial viewport is re-fitted to the top-model bounds, and the new viewport
//! freezes every other layer so each view shows only its own copy layer(s).

use std::collections::BTreeMap;

use cad_db::{DbEntity, DrawingDatabase, PaperViewport};

use cad_domain::{DocumentId, LayerId, LayoutId, Point3};

use super::geometry::invalid;
use super::SourceViewRecord;

/// Maximum total paper viewports on one sheet (the initial view plus four
/// recorded source views), matching `DRAWVIEW`'s five-viewport limit.
pub(crate) const MAX_VIEWPORTS: usize = 5;
/// Maximum recorded source views on one sheet.
pub(crate) const MAX_SOURCE_VIEWS: usize = MAX_VIEWPORTS - 1;

/// Whether the view layer(s) of `record` still exist in `drawing`.
pub(crate) fn record_active(record: &SourceViewRecord, drawing: &DrawingDatabase) -> bool {
    layer_exists(drawing, record.visible_layer)
        && record
            .hidden_layer
            .is_none_or(|layer| layer_exists(drawing, layer))
}

pub(crate) fn layer_exists(drawing: &DrawingDatabase, layer: LayerId) -> bool {
    drawing.layers().any(|row| row.id == layer)
}

pub(crate) fn layer_name_exists(drawing: &DrawingDatabase, name: &str) -> bool {
    drawing
        .layers()
        .any(|row| row.name.eq_ignore_ascii_case(name))
}

/// The active records of one sheet, in creation order (their copy layer ids
/// increase monotonically and the BTreeMap key orders by `(document, layout,
/// layer)`). A record whose view layer no longer exists is stale session state
/// (for example after undoing the creating command) and is ignored.
pub(crate) fn active_layout_records(
    records: &BTreeMap<(DocumentId, LayoutId, LayerId), SourceViewRecord>,
    drawing: &DrawingDatabase,
    document: DocumentId,
    layout: LayoutId,
) -> Vec<SourceViewRecord> {
    records
        .iter()
        .filter(|((row_document, row_layout, _), _)| {
            *row_document == document && *row_layout == layout
        })
        .map(|(_, record)| record)
        .filter(|record| record_active(record, drawing))
        .cloned()
        .collect()
}

/// The clips of one source-view sheet: index 0 is the initial viewport's left
/// band; indices `1..=views` are the right-column bands (top to bottom) for
/// the recorded views. The A4 view region `(30,60)-(277,190)` yields the
/// historical two-band split for one view and equal right-column bands
/// separated by the scaled `8 mm` gutter for two to four views.
pub(crate) fn source_view_clips(
    region: ((f64, f64), (f64, f64)),
    views: usize,
) -> Vec<((f64, f64), (f64, f64))> {
    let ((min_x, min_y), (max_x, max_y)) = region;
    let (left_max, right_min) = crate::app_drawing_sheet::two_band_split(region);
    let mut clips = vec![((min_x, min_y), (left_max, max_y))];
    if views == 0 {
        return clips;
    }
    let height = max_y - min_y;
    // A4 view height 130 mm and the projected-band gutter 8 mm, scaled to the
    // actual sheet height.
    let gutter = if views <= 1 {
        0.0
    } else {
        height * 8.0 / 130.0
    };
    let band = (height - (views as f64 - 1.0) * gutter) / views as f64;
    for index in 0..views {
        let top = max_y - index as f64 * (band + gutter);
        let bottom = top - band;
        clips.push(((right_min, bottom), (max_x, top)));
    }
    clips
}

/// The next free view number: one past the highest `VIEW_BASE_<n>` /
/// `VIEW_BASE_HIDDEN_<n>` / `VIEW_PROJ_<n>` / `VIEW_PROJ_HIDDEN_<n>` suffix
/// already present, skipping a number whose two candidate layer names
/// collide with an existing (user) layer.
pub(crate) fn next_free_view_number(drawing: &DrawingDatabase, prefix: &str) -> u32 {
    let mut number = highest_view_number(drawing) + 1;
    loop {
        let visible = format!("{prefix}_{number}");
        let hidden = format!("{prefix}_HIDDEN_{number}");
        if !layer_name_exists(drawing, &visible) && !layer_name_exists(drawing, &hidden) {
            return number;
        }
        number += 1;
    }
}

fn highest_view_number(drawing: &DrawingDatabase) -> u32 {
    let mut highest = 0u32;
    for layer in drawing.layers() {
        let upper = layer.name.to_ascii_uppercase();
        for prefix in ["VIEW_BASE_", "VIEW_PROJ_", "VIEW_DETAIL_"] {
            let Some(rest) = upper.strip_prefix(prefix) else {
                continue;
            };
            let digits = rest.strip_prefix("HIDDEN_").unwrap_or(rest);
            if let Ok(number) = digits.parse::<u32>() {
                highest = highest.max(number);
            }
        }
    }
    highest
}

/// The paper bounds of the rows on `layers` (the derived copies of one view).
pub(crate) fn own_layer_bounds(
    drawing: &DrawingDatabase,
    layers: &[LayerId],
) -> Option<(Point3, Point3)> {
    let rows: Vec<DbEntity> = drawing
        .entities()
        .filter(|entity| layers.contains(&entity.layer))
        .cloned()
        .collect();
    crate::app_drawing_view::bounds_of(&rows)
}

/// Re-fit an existing source-view viewport into `band`, keeping the view's
/// recorded `SCALE`. A view whose copy layer currently holds no drawable rows
/// keeps its previous transform (only the clip band moves).
pub(crate) fn refit_viewport(
    viewport: &mut PaperViewport,
    band: ((f64, f64), (f64, f64)),
    bounds: Option<(Point3, Point3)>,
    scale: f64,
) {
    viewport.clip = crate::app_drawing_view::clip(band.0, band.1);
    if let Some((min, max)) = bounds {
        viewport.model_to_paper =
            crate::app_drawing_view::fit_transform_scaled(min, max, band.0, band.1, scale);
    }
}

/// Build one source-view viewport over `clip_bounds` with the derived rows'
/// bounds fitted at `scale` and the supplied layer overrides.
pub(crate) fn new_viewport(
    clip_bounds: ((f64, f64), (f64, f64)),
    min: Point3,
    max: Point3,
    scale: f64,
    layer_overrides: BTreeMap<LayerId, bool>,
) -> PaperViewport {
    PaperViewport {
        clip: crate::app_drawing_view::clip(clip_bounds.0, clip_bounds.1),
        model_to_paper: crate::app_drawing_view::fit_transform_scaled(
            min,
            max,
            clip_bounds.0,
            clip_bounds.1,
            scale,
        ),
        completeness: cad_domain::Completeness::Complete,
        layer_overrides,
        frame: None,
        source_handle: None,
        locked: false,
        hide_plot: false,
        off: false,
    }
}

/// Freeze every layer currently in `drawing`. Used for the new viewport: the
/// new view's own copy layer(s) are not installed yet, so they stay unfrozen
/// while every pre-existing layer (including the initial view's model rows and
/// the other views' copies) is frozen.
pub(crate) fn freeze_all_existing(drawing: &DrawingDatabase) -> BTreeMap<LayerId, bool> {
    drawing.layers().map(|layer| (layer.id, true)).collect()
}

/// The placement precheck shared by `VIEWBASE` and `VIEWPROJ`.
///
/// Requires the active space to be a paper sheet whose layout exists, is not
/// empty and carries only the initial viewport plus recorded source-view
/// viewports (`layout.viewports.len() == 1 + active records`). Other layouts
/// (`DRAWVIEW`, `SECTIONVIEW`, `DETAILVIEW`, manual viewports) are refused by
/// name instead of being rearranged.
pub(crate) struct Placement {
    pub(crate) layout_id: LayoutId,
    pub(crate) layout: cad_db::Layout,
    pub(crate) records: Vec<SourceViewRecord>,
}

pub(crate) fn placement(
    session: &crate::SessionState,
    command: &crate::Command,
    drawing: &DrawingDatabase,
    records: &BTreeMap<(DocumentId, LayoutId, LayerId), SourceViewRecord>,
    command_name: &str,
) -> cad_domain::CadResult<Placement> {
    let code_prefix = if command_name == "VIEWDETAIL" {
        "viewdetail"
    } else if command_name == "VIEWSECTION" {
        "viewsection"
    } else {
        "viewbase"
    };
    let cad_domain::SpaceId::Paper(layout_id) = session.active_space else {
        return Err(invalid(
            "drawing.no_sheet",
            format!(
                "{command_name} adds a view to the active paper sheet; switch to a sheet first"
            ),
        ));
    };
    let layout = drawing.layout(layout_id).cloned().ok_or_else(|| {
        invalid(
            "drawing.no_sheet",
            format!("layout {} does not exist", layout_id.0),
        )
    })?;
    if layout.viewports.is_empty() {
        return Err(invalid(
            "drawing.no_view",
            format!("{command_name} needs an existing sheet view; run MAKEDRAWING first"),
        ));
    }
    let active = active_layout_records(records, drawing, command.document, layout_id);
    if layout.viewports.len() != active.len() + 1 {
        return Err(invalid(
            &format!("{code_prefix}.layout"),
            format!(
                "{command_name} needs a sheet whose only views are the initial sheet view and \
                 recorded source views; other DRAWVIEW/SECTIONVIEW/DETAILVIEW layouts are not \
                 supported"
            ),
        ));
    }
    if active.len() >= MAX_SOURCE_VIEWS {
        return Err(invalid(
            &format!("{code_prefix}.view_limit"),
            format!(
                "this build supports at most {MAX_SOURCE_VIEWS} recorded source views per sheet"
            ),
        ));
    }
    Ok(Placement {
        layout_id,
        layout,
        records: active,
    })
}
