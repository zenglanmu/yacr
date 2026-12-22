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
//! `PAGESETUP APPLY|MODIFY|SAVE|RENAME|DELETE` command path. The read also
//! carries each layout's optional `page_setup_name` binding (`bindings`) and the
//! captured read-only device/style names of a named row; an older host answer
//! that omits them decodes to no bindings and `None` names.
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
    /// Captured read-only plot device name, when the named row carries one.
    /// Omitted from the wire when absent so an older answer shape is unchanged.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub device_name: Option<String>,
    /// Captured read-only plot style sheet name, when the named row carries one.
    /// Omitted from the wire when absent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub plot_style_sheet: Option<String>,
}

/// One layout→named-page-setup binding carried by `cad_page_setups`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PageSetupBindingRow {
    /// Layout display name.
    pub layout: String,
    /// Named page setup the layout is bound to.
    pub page_setup: String,
}

/// The stored named page setups plus the store's fixed cap.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PageSetupsResponse {
    /// Entries in save order (oldest first).
    pub setups: Vec<PageSetupRow>,
    /// The maximum number of entries the store retains.
    pub cap: u32,
    /// Cross-drawing import state (`PSETUPIN LIST|FROM`) when the host has run
    /// one. Omitted from the wire on a fresh session so the existing read shape
    /// is unchanged.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub import: Option<PageSetupImportStatus>,
    /// Layout→named-setup bindings of the open drawing, in `LayoutId` order.
    /// Omitted when empty so the existing no-binding answer shape is unchanged;
    /// an older host that omits the key decodes to an empty list (the UI then
    /// shows `<None>` for `Current page setup:`).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub bindings: Vec<PageSetupBindingRow>,
}

/// The cross-drawing page-setup import state carried by `cad_page_setups`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PageSetupImportStatus {
    /// A source read/decode is in flight.
    pub active: bool,
    /// Monotonic counter moved when a request is admitted and when it settles.
    pub revision: u64,
    /// The last decoded source path, when one was listed/imported.
    pub source_path: Option<String>,
    /// The last decoded source drawing's named page setups (save order).
    pub setups: Vec<PageSetupRow>,
    /// Stable refusal text of the last attempt, if it failed.
    pub error: Option<String>,
    /// Names appended by the last successful import.
    pub imported: Vec<String>,
    /// Names replaced by the last successful redefine import.
    pub redefined: Vec<String>,
    /// Whether the last settled operation was a successful import.
    pub applied: bool,
}

impl PageSetupsResponse {
    /// Project the host's read onto the wire rows.
    pub fn from_host(list: cad_host::PageSetupList) -> Self {
        PageSetupsResponse {
            setups: list.setups.into_iter().map(page_setup_row).collect(),
            cap: list.cap,
            import: list.import.map(|status| PageSetupImportStatus {
                active: status.active,
                revision: status.revision,
                source_path: status.source_path,
                setups: status.setups.into_iter().map(page_setup_row).collect(),
                error: status.error,
                imported: status.imported,
                redefined: status.redefined,
                applied: status.applied,
            }),
            bindings: list
                .bindings
                .into_iter()
                .map(|binding| PageSetupBindingRow {
                    layout: binding.layout,
                    page_setup: binding.page_setup,
                })
                .collect(),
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

fn page_setup_row(row: cad_host::PageSetupSummary) -> PageSetupRow {
    PageSetupRow {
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
        device_name: row.device_name,
        plot_style_sheet: row.plot_style_sheet,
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
            device_name: None,
            plot_style_sheet: None,
        }
    }

    #[test]
    fn from_host_maps_the_wire_shape_with_camel_case_keys() {
        let wire = PageSetupsResponse::from_host(PageSetupList {
            setups: vec![a3()],
            cap: 32,
            import: None,
            bindings: Vec::new(),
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
            import: None,
            bindings: Vec::new(),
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
            import: None,
            bindings: Vec::new(),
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

    #[test]
    fn import_state_maps_to_the_camel_case_wire_shape() {
        let wire = PageSetupsResponse::from_host(PageSetupList {
            setups: Vec::new(),
            cap: 32,
            import: Some(cad_host::PageSetupImportStatus {
                active: false,
                revision: 3,
                source_path: Some("/tmp/source.ymodel".into()),
                setups: vec![a3()],
                error: None,
                imported: vec!["Plot A3".into()],
                redefined: vec!["Plot A4".into()],
                applied: true,
            }),
            bindings: Vec::new(),
        });
        let value = serde_json::to_value(&wire).expect("serialize");
        let import = &value["import"];
        assert_eq!(import["active"], false);
        assert_eq!(import["revision"], 3);
        assert_eq!(import["sourcePath"], "/tmp/source.ymodel");
        assert_eq!(import["setups"][0]["name"], "Plot A3");
        assert_eq!(import["imported"][0], "Plot A3");
        assert_eq!(import["redefined"][0], "Plot A4");
        assert_eq!(import["applied"], true);
        let decoded: PageSetupsResponse = serde_json::from_value(value).expect("decode");
        assert_eq!(decoded, wire);
    }

    #[test]
    fn bindings_and_named_plot_names_map_to_the_wire_and_old_answers_stay_compatible() {
        let mut named = a3();
        named.device_name = Some("DWG To PDF.pc3".into());
        named.plot_style_sheet = Some("monochrome.ctb".into());
        let wire = PageSetupsResponse::from_host(PageSetupList {
            setups: vec![named],
            cap: 32,
            import: None,
            bindings: vec![cad_host::PageSetupBinding {
                layout: "Layout1".into(),
                page_setup: "Plot A3".into(),
            }],
        });
        let value = serde_json::to_value(&wire).expect("serialize");
        assert_eq!(value["setups"][0]["deviceName"], "DWG To PDF.pc3");
        assert_eq!(value["setups"][0]["plotStyleSheet"], "monochrome.ctb");
        assert_eq!(
            value["bindings"],
            serde_json::json!([{ "layout": "Layout1", "pageSetup": "Plot A3" }])
        );
        let decoded: PageSetupsResponse = serde_json::from_value(value).expect("decode");
        assert_eq!(decoded, wire);

        // An older host answer omits `bindings` and the named plot names: it
        // decodes to an empty binding list and `None` names, never a guess.
        let legacy: PageSetupsResponse = serde_json::from_value(serde_json::json!({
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
        }))
        .expect("legacy answer decodes");
        assert!(legacy.bindings.is_empty());
        assert_eq!(legacy.setups[0].device_name, None);
        assert_eq!(legacy.setups[0].plot_style_sheet, None);
        // An empty binding list is omitted on the wire, keeping the shape.
        let empty = serde_json::to_value(&legacy).expect("serialize");
        assert!(empty.get("bindings").is_none());
    }
}
