//! View-letter scope: which `DETAIL_`/`SECTION_` copy layers consume the next
//! detail/section label letter.
//!
//! A user can create ordinary layers whose names share the generated
//! `DETAIL_`/`SECTION_` prefixes. Those layers are not view copies and must
//! never consume a letter. Only a layer that is the target copy layer of a
//! real `DETAILVIEW`/`SECTIONVIEW` viewport counts:
//!
//! * its name is the generated `PREFIX_<id>` form (the layer's own id);
//! * it is visible in the layer table;
//! * it is unfrozen in exactly one viewport (never the sheet's base viewport at
//!   index 0, where the sheet view lives) on the sheet; and
//! * that viewport also freezes the paired marker layer the command created
//!   beside it (`DETAILMARK_<id + 1>` / `CUTMARK_<id + 1>`).
//!
//! The normal command flow creates one copy layer, one marker layer and one
//! appended viewport per view, so every previously created detail/section
//! layer keeps counting exactly as before. A same-prefix user layer (empty or
//! with geometry), hidden or frozen, or merely named after an existing id is
//! ignored.

use crate::*;
use cad_db::{DrawingDatabase, Layer, Layout, PaperViewport};
use cad_domain::{CadError, LayerId};

const DETAIL_PREFIX: &str = "DETAIL_";
const SECTION_PREFIX: &str = "SECTION_";
const DETAIL_MARK_PREFIX: &str = "DETAILMARK_";
const SECTION_MARK_PREFIX: &str = "CUTMARK_";

fn invalid(code: &str, detail: impl std::fmt::Display) -> CadError {
    CadError::InvalidInput(format!("{code}: {detail}"))
}

/// A layer is unfrozen (visible) in this viewport unless its override says
/// frozen. An absent key follows the global layer state (which the caller
/// already checked as visible).
fn unfrozen(viewport: &PaperViewport, layer: LayerId) -> bool {
    !viewport
        .layer_overrides
        .get(&layer)
        .copied()
        .unwrap_or(false)
}

/// Whether `layer` is the copy layer a real detail/section viewport on `layout`
/// owns. `prefix`/`mark_prefix` select the generated layer family.
fn owned_by_viewport(
    drawing: &DrawingDatabase,
    layout: &Layout,
    layer: &Layer,
    prefix: &str,
    mark_prefix: &str,
) -> bool {
    if !layer.visible || layer.name != format!("{prefix}{}", layer.id.0) {
        return false;
    }
    let mut visible_in = layout
        .viewports
        .iter()
        .enumerate()
        .filter(|(_, viewport)| unfrozen(viewport, layer.id));
    let Some((index, viewport)) = visible_in.next() else {
        return false;
    };
    // The sheet's base viewport is index 0; detail/section viewports are
    // always appended. A layer visible in more than one viewport is a user
    // layer that no single viewport owns.
    if index == 0 || visible_in.next().is_some() {
        return false;
    }
    let mark_id = LayerId(layer.id.0 + 1);
    let mark_exists = drawing
        .layer(mark_id)
        .is_some_and(|mark| mark.name == format!("{mark_prefix}{}", mark_id.0));
    mark_exists
        && viewport
            .layer_overrides
            .get(&mark_id)
            .copied()
            .unwrap_or(false)
}

/// True when `layer` is the copy layer of a detail viewport on `layout`.
pub(crate) fn is_detail_view_copy(
    drawing: &DrawingDatabase,
    layout: &Layout,
    layer: &Layer,
) -> bool {
    owned_by_viewport(drawing, layout, layer, DETAIL_PREFIX, DETAIL_MARK_PREFIX)
}

/// True when `layer` is the copy layer of a section viewport on `layout`.
pub(crate) fn is_section_view_copy(
    drawing: &DrawingDatabase,
    layout: &Layout,
    layer: &Layer,
) -> bool {
    owned_by_viewport(drawing, layout, layer, SECTION_PREFIX, SECTION_MARK_PREFIX)
}

/// The next free detail label letter on this sheet: count the real
/// `DETAIL_<id>` copy layers a detail viewport owns on the sheet. No detail
/// viewport = `A` (the historical first detail), one = `B`, and so on up to
/// `Z`; 26 existing detail views is a named error.
pub(crate) fn next_detail_letter(drawing: &DrawingDatabase, layout: &Layout) -> CadResult<char> {
    let count = drawing
        .layers()
        .filter(|layer| is_detail_view_copy(drawing, layout, layer))
        .count();
    if count > 25 {
        return Err(invalid(
            "drawing.detail_letter",
            "this sheet already has 26 detail labels; the detail letter limit is A-Z",
        ));
    }
    Ok((b'A' + count as u8) as char)
}

/// The next free section label letter for this document: count the real
/// `SECTION_<id>` copy layers a section viewport owns on any sheet (new sheets
/// do not restart the sequence). None = `A` (the historical first section),
/// one = `B`, and so on up to `Z`; 26 existing sections is a named error.
pub(crate) fn next_section_letter(drawing: &DrawingDatabase) -> CadResult<char> {
    let count = drawing
        .layers()
        .filter(|layer| {
            drawing
                .layouts()
                .any(|layout| is_section_view_copy(drawing, layout, layer))
        })
        .count();
    if count > 25 {
        return Err(invalid(
            "drawing.section_letter",
            "this document already has 26 section labels; the section letter limit is A-Z",
        ));
    }
    Ok((b'A' + count as u8) as char)
}
