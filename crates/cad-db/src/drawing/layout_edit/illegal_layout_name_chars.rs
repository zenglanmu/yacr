#![allow(unused_imports, unused_macros)]
use super::*;

/// Characters AutoCAD forbids in a symbol-table name (layer, layout, style, …).
///
/// The same set `cad_app::app_layout::validate_layout_name` refuses, so a name
/// accepted by one entry point is accepted by the other.
pub const ILLEGAL_LAYOUT_NAME_CHARS: &[char] =
    &['<', '>', '/', '\\', '"', ':', ';', '?', '*', '|', '=', '`'];
/// A layout name longer than this is refused (AutoCAD's symbol-table limit).
pub const MAX_LAYOUT_NAME_CHARS: usize = 255;
/// One layout table row as a writable unit.
///
/// [`Layout`] stays the row every consumer reads; the plot configuration lives
/// beside it exactly as it does in the database (see
/// [`DrawingDatabase::plot_settings`]), so a restore never invents a page setup.
#[derive(Debug, Clone, PartialEq)]
pub struct LayoutRow {
    pub layout: Layout,
    /// The stored plot settings for this layout, `None` when the drawing carried
    /// no PLOTSETTINGS record (resolved later by
    /// [`DrawingDatabase::plot_settings_for`], never fabricated here).
    pub plot: Option<PlotSettingsRecord>,
}
/// A before/after record of one layout row.
///
/// `None` means the row did not exist (`before`) / no longer exists (`after`).
/// The type is public so the record/replay layer does not have to invent a
/// second, divergent row shape. A plot row is part of the row, so the cascade
/// (delete the layout ⇒ delete its plot settings) round-trips exactly.
#[derive(Debug, Clone, PartialEq)]
pub struct LayoutPatch {
    pub id: LayoutId,
    pub before: Option<LayoutRow>,
    pub after: Option<LayoutRow>,
}
