//! Shared viewport ownership for selected drawing-copy layers.
//!
//! A projected viewport normally displays exactly one copy-geometry layer
//! (`VIEW_*`, `SECTION_*`, `DETAIL_*`). `DRAWVIEW <projected> ... HIDDEN`
//! writes a paired visible + hidden-line view: its viewport keeps exactly two
//! copy layers unfrozen, `VIEW_<dir>` and `VIEW_HIDDEN_<dir>`. Both layers
//! belong to that one view, so selecting a copy row on either (or a set that
//! spans the pair) maps through the same viewport and the visible layer's
//! projection rotation. Any other double-layer state — a mismatched pair, two
//! plain views, a `SECTION_*`/`DETAIL_*` mix, more than two unfrozen copy
//! layers, or a selected layer the viewport freezes/does not own — declines so
//! the callers keep their historical refusal and zero-write behavior.

use crate::app_drawing_items::{copy_layer_viewport, is_dimension_copy_layer, SupportedView};
use cad_db::DrawingDatabase;
use cad_domain::LayerId;

/// The copy-geometry layers one viewport owns: its visible layer and, for a
/// `DRAWVIEW ... HIDDEN` pair, the hidden-line sibling.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct CopyLayers {
    /// The `VIEW_<dir>` layer (the selected layer itself for a single-layer
    /// viewport).
    pub(crate) visible: LayerId,
    /// The paired `VIEW_HIDDEN_<dir>` layer, when the viewport is a HIDDEN
    /// view.
    pub(crate) hidden: Option<LayerId>,
}

impl CopyLayers {
    /// True when `layer` is one of the layers this viewport owns.
    pub(crate) fn owns(self, layer: LayerId) -> bool {
        layer == self.visible || self.hidden == Some(layer)
    }
}

/// The supported viewport that displays `selected`: either its sole unfrozen
/// copy-geometry layer (the historical rule, kept verbatim) or the paired
/// `VIEW_<dir>` + `VIEW_HIDDEN_<dir>` layers of one `DRAWVIEW ... HIDDEN` view
/// (orthographic or axonometric).
///
/// `selected` must be unfrozen in the matching viewport and be one of the
/// owned copy layers. A viewport with any other unfrozen-copy set declines.
pub(crate) fn copy_layer_view<'a>(
    drawing: &DrawingDatabase,
    layout_row: &'a cad_db::Layout,
    selected: LayerId,
) -> Option<(SupportedView<'a>, CopyLayers)> {
    if let Some(view) = copy_layer_viewport(drawing, layout_row, selected) {
        return Some((
            view,
            CopyLayers {
                visible: selected,
                hidden: None,
            },
        ));
    }
    layout_row.viewports.iter().find_map(|viewport| {
        let cad_representation::layout::ViewportState::Supported(transform) =
            cad_representation::layout::viewport_transform(viewport)
        else {
            return None;
        };
        let unfrozen = |layer: LayerId| {
            !viewport
                .layer_overrides
                .get(&layer)
                .copied()
                .unwrap_or(false)
        };
        if !unfrozen(selected) {
            return None;
        }
        let copies: Vec<&cad_db::Layer> = drawing
            .layers()
            .filter(|layer| is_dimension_copy_layer(&layer.name) && unfrozen(layer.id))
            .collect();
        if copies.len() != 2 {
            return None;
        }
        let layers = hidden_pair(copies[0], copies[1])?;
        if !layers.owns(selected) {
            return None;
        }
        Some(((transform, &viewport.layer_overrides), layers))
    })
}

/// The paired `VIEW_<dir>` + `VIEW_HIDDEN_<dir>` layers of one HIDDEN view, or
/// `None` for any other two-layer combination. Names are compared ASCII
/// case-insensitively, the same as the copy-layer rule and `DRAWVIEW` itself.
fn hidden_pair(first: &cad_db::Layer, second: &cad_db::Layer) -> Option<CopyLayers> {
    let is_hidden = |name: &str| name.to_ascii_uppercase().starts_with("VIEW_HIDDEN_");
    let (visible, hidden) = if !is_hidden(&first.name) && is_hidden(&second.name) {
        (first, second)
    } else if !is_hidden(&second.name) && is_hidden(&first.name) {
        (second, first)
    } else {
        return None;
    };
    let visible_upper = visible.name.to_ascii_uppercase();
    let direction = visible_upper.strip_prefix("VIEW_")?;
    if direction.is_empty() || direction.starts_with("HIDDEN_") {
        return None;
    }
    if hidden.name.to_ascii_uppercase() != format!("VIEW_HIDDEN_{direction}") {
        return None;
    }
    Some(CopyLayers {
        visible: visible.id,
        hidden: Some(hidden.id),
    })
}
