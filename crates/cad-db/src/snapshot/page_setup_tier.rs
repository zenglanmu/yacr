//! Tier predicate for the page-setup name binding and named plot names
//! (shared minor 75).
//!
//! Kept in its own module so the large `bytes_equal.rs` does not grow past the
//! code-size gate. The predicate answers the one question the store needs: does
//! the document carry a layout→named-setup binding (`page_setup_name` on a plot
//! row) or a captured device/style name on a named page-setup row?

#![allow(unused_imports, unused_macros)]
use super::*;

impl DocumentSnapshot {
    /// Whether any layout's plot row binds a named page setup
    /// (`page_setup_name`), or any named page-setup row carries a captured
    /// `device_name`/`plot_style_sheet` (shared minor 75).
    ///
    /// The writer omits each key at its default (`None`), so a present non-null
    /// key is the evidence of the tier. A pre-75 reader refuses any unknown row
    /// key (and the import gate refuses a lower-minor archive carrying one), so
    /// a lower-minor archive cannot silently lose the binding or plot names.
    pub fn has_page_setup_binding(&self) -> bool {
        const PLOT_ROW_KEYS: [&str; 1] = ["page_setup_name"];
        let bound_layout = self
            .tables
            .get(TableKind::PlotSettings)
            .is_some_and(|rows| {
                rows.iter().any(|row| {
                    PLOT_ROW_KEYS
                        .iter()
                        .any(|key| row.get(*key).is_some_and(|value| !value.is_null()))
                })
            });
        const NAMED_ROW_KEYS: [&str; 2] = ["device_name", "plot_style_sheet"];
        let named_plot_names = self
            .header
            .variables
            .get("page_setups")
            .and_then(serde_json::Value::as_array)
            .is_some_and(|rows| {
                rows.iter().any(|row| {
                    NAMED_ROW_KEYS
                        .iter()
                        .any(|key| row.get(*key).is_some_and(|value| !value.is_null()))
                })
            });
        bound_layout || named_plot_names
    }
}
