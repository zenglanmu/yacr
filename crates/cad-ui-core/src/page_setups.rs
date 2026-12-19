//! The named page-setup library read's wire rows: `cad_page_setups` /
//! `kind: "pageSetups"`.
//!
//! The Page Setup Manager and the Plot dialog need the drawing's **named page
//! setups**: each entry's name and the plot fields it stores (paper name and
//! dimensions, margins, custom scale, rotation, plot area, paper unit), plus the
//! store's fixed cap. The library is persisted with the drawing
//! (`document.json` → `variables.page_setups`), so an opened archive lists what
//! it saved; no document answers an empty list with the real cap.
//!
//! Saving/renaming/deleting is not this read: those dispatch the typed
//! `PAGESETUP SAVE|RENAME|DELETE` command path, and applying an entry is the
//! ordinary `PAGESETUP <layout> <paper> …` write.
//!
//! A carrier with no seam answers [`PAGE_SETUPS_UNSUPPORTED`] instead of an empty
//! list that would read as "this drawing has no named page setups".

use serde::{Deserialize, Serialize};

/// The wire spelling of the named page-setup library request kind.
pub const PAGE_SETUPS_KIND: &str = "pageSetups";

/// Stable refusal for a carrier with no named page-setup lane.
pub const PAGE_SETUPS_UNSUPPORTED: &str = "unsupported-runtime: pageSetups";

/// One stored named page setup.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PageSetupRow {
    /// Stored name, trimmed.
    pub name: String,
    /// Paper-size name exactly as stored (a printed name may contain spaces).
    pub paper_size_name: String,
    /// Physical paper width in `paper_units`.
    pub paper_width: f64,
    /// Physical paper height in `paper_units`.
    pub paper_height: f64,
    /// Unprintable margins, in the paper's own units.
    pub margin_left: f64,
    pub margin_bottom: f64,
    pub margin_right: f64,
    pub margin_top: f64,
    /// Rotation as one of the four quarter turns in degrees (`0`/`90`/`180`/`270`).
    pub rotation: i16,
    /// Custom scale numerator.
    pub scale_numerator: f64,
    /// Custom scale denominator.
    pub scale_denominator: f64,
    /// Plot-area token: `layout`, `extents`, `limits`, `view`, `window` or
    /// `display`.
    pub plot_type: String,
    /// Paper-unit token: `mm`, `in` or `px`.
    pub paper_units: String,
}

/// The stored named page setups plus the store's fixed cap.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PageSetupsResponse {
    /// Entries in save order (oldest first).
    pub setups: Vec<PageSetupRow>,
    /// The maximum number of entries the store retains.
    pub cap: u32,
}

impl PageSetupsResponse {
    /// Project the host's read onto the wire rows.
    pub fn from_host(list: cad_host::PageSetupList) -> Self {
        PageSetupsResponse {
            setups: list
                .setups
                .into_iter()
                .map(|row| PageSetupRow {
                    name: row.name,
                    paper_size_name: row.paper_size_name,
                    paper_width: row.paper_width,
                    paper_height: row.paper_height,
                    margin_left: row.margin_left,
                    margin_bottom: row.margin_bottom,
                    margin_right: row.margin_right,
                    margin_top: row.margin_top,
                    rotation: row.rotation,
                    scale_numerator: row.scale_numerator,
                    scale_denominator: row.scale_denominator,
                    plot_type: row.plot_type,
                    paper_units: row.paper_units,
                })
                .collect(),
            cap: list.cap,
        }
    }

    /// Resolve one entry by name: exact first, then a unique case-insensitive
    /// match (the store's own rule, repeated here for the read's consumers).
    pub fn resolve(&self, name: &str) -> Option<&PageSetupRow> {
        let name = name.trim();
        if let Some(found) = self.setups.iter().find(|row| row.name == name) {
            return Some(found);
        }
        let mut matches = self
            .setups
            .iter()
            .filter(|row| row.name.eq_ignore_ascii_case(name));
        let first = matches.next()?;
        matches.next().is_none().then_some(first)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use cad_host::{PageSetupList, PageSetupSummary};

    fn a3() -> PageSetupSummary {
        PageSetupSummary {
            name: "Plot A3".into(),
            paper_size_name: "ISO A3 (420.00 x 297.00 MM)".into(),
            paper_width: 420.0,
            paper_height: 297.0,
            margin_left: 5.0,
            margin_bottom: 5.0,
            margin_right: 5.0,
            margin_top: 5.0,
            rotation: 90,
            scale_numerator: 1.0,
            scale_denominator: 2.0,
            plot_type: "extents".into(),
            paper_units: "mm".into(),
        }
    }

    #[test]
    fn from_host_maps_the_wire_shape_with_camel_case_keys() {
        let wire = PageSetupsResponse::from_host(PageSetupList {
            setups: vec![a3()],
            cap: 32,
        });
        assert_eq!(wire.cap, 32);
        assert_eq!(wire.setups.len(), 1);
        assert_eq!(wire.setups[0].rotation, 90);

        let value = serde_json::to_value(&wire).expect("serialize");
        assert_eq!(
            value,
            serde_json::json!({
                "setups": [{
                    "name": "Plot A3",
                    "paperSizeName": "ISO A3 (420.00 x 297.00 MM)",
                    "paperWidth": 420.0,
                    "paperHeight": 297.0,
                    "marginLeft": 5.0,
                    "marginBottom": 5.0,
                    "marginRight": 5.0,
                    "marginTop": 5.0,
                    "rotation": 90,
                    "scaleNumerator": 1.0,
                    "scaleDenominator": 2.0,
                    "plotType": "extents",
                    "paperUnits": "mm"
                }],
                "cap": 32
            })
        );
        let decoded: PageSetupsResponse = serde_json::from_value(value).expect("decode");
        assert_eq!(decoded, wire);
    }

    #[test]
    fn an_empty_library_keeps_the_real_cap() {
        let wire = PageSetupsResponse::from_host(PageSetupList {
            setups: Vec::new(),
            cap: 32,
        });
        assert_eq!(
            serde_json::to_value(&wire).expect("serialize"),
            serde_json::json!({ "setups": [], "cap": 32 })
        );
        assert!(wire.resolve("Plot A3").is_none());
    }

    #[test]
    fn resolve_is_exact_before_case_insensitive() {
        let wire = PageSetupsResponse::from_host(PageSetupList {
            setups: vec![a3()],
            cap: 32,
        });
        assert_eq!(
            wire.resolve("Plot A3").map(|row| row.name.as_str()),
            Some("Plot A3")
        );
        assert_eq!(
            wire.resolve(" plot a3 ").map(|row| row.name.as_str()),
            Some("Plot A3")
        );
        assert!(wire.resolve("Plot A4").is_none());
    }
}
