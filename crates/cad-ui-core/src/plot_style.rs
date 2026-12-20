//! The Plot Style Table inspector's wire row: `cad_plot_style_table` /
//! `kind: "plotStyleTable"`.
//!
//! The inspector reads **one user-named `.ctb`/`.stb` file** and reports what
//! the file says: metadata (name, type, description, scale factor, lineweight
//! table, load warnings) and the real entries acadrust parsed (colour,
//! lineweight, screening, greyscale policy, pens, styles). The session stays
//! filesystem-free and asks the host's user-named-file bridge for the bytes;
//! acadrust parses them through `cad_app::plot_style`.
//!
//! This is an **inspection only**: the response carries `readOnly: true` and
//! `applied: false`, nothing is written to the drawing, no revision/undo entry
//! is touched and no plot style is applied when plotting. A carrier with no
//! filesystem answers [`PLOT_STYLE_TABLE_UNSUPPORTED`] instead of an empty
//! table that would read as "the file has no entries".

use serde::{Deserialize, Serialize};

/// The wire spelling of the plot-style-table read request kind.
pub const PLOT_STYLE_TABLE_KIND: &str = "plotStyleTable";

/// Stable refusal for a carrier with no plot-style-table lane.
pub const PLOT_STYLE_TABLE_UNSUPPORTED: &str = "unsupported-runtime: plotStyleTable";

/// One entry of an inspected CTB/STB table, as the file stores it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlotStyleEntryRow {
    /// ACI colour index (`1..=255`) for a CTB entry; `null` for an STB style.
    pub aci: Option<u8>,
    /// Entry / named-style name.
    pub name: String,
    pub localized_name: String,
    pub description: String,
    /// Explicit colour override (RGB 0..=255), or `null` = object colour.
    pub color: Option<[u8; 3]>,
    /// Effective print colour after the colour policy's greyscale bit.
    pub resolved_color: Option<[u8; 3]>,
    /// Raw lineweight code (0/255 = object lineweight).
    pub lineweight: u8,
    /// Effective lineweight in millimetres, or `null` for object lineweight.
    pub lineweight_mm: Option<f32>,
    /// Stored screen percentage 0..=100.
    pub screening: u8,
    /// Effective screening factor 0..=1.
    pub screening_factor: f32,
    pub color_policy: u8,
    /// `color_policy & 2`: print as greyscale.
    pub grayscale: bool,
    pub physical_pen_number: u16,
    pub virtual_pen_number: u16,
    pub linepattern_size: f32,
    pub linetype: u8,
    pub adaptive_linetype: bool,
    pub fill_style: u8,
    pub end_style: u8,
    pub join_style: u8,
}

/// The read-only inspection of one `.ctb`/`.stb` plot style table file.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlotStyleTableResponse {
    /// Always `true`: this read never writes or edits the table.
    pub read_only: bool,
    /// Always `false`: the table is never applied to a plot or the drawing.
    pub applied: bool,
    /// The path exactly as requested.
    pub path: String,
    /// File name without directory.
    pub name: String,
    /// True for a named-style table (STB); false for colour-based (CTB).
    pub is_stb: bool,
    pub description: String,
    pub scale_factor: f32,
    pub apply_factor: bool,
    pub custom_lineweight_display_units: u8,
    pub lineweights: Vec<f32>,
    /// CTB: entries in ACI order (1..=255); STB: named entries (Normal first).
    pub entries: Vec<PlotStyleEntryRow>,
    /// What acadrust had to tolerate while reading (bad checksum, short
    /// length, code page); empty when the file read cleanly.
    pub load_warnings: Vec<String>,
}

impl PlotStyleTableResponse {
    /// Project the acadrust inspection onto the wire shape.
    pub fn from_inspection(
        path: &str,
        inspection: cad_app::plot_style::PlotStyleTableInspection,
    ) -> Self {
        PlotStyleTableResponse {
            read_only: true,
            applied: false,
            path: path.to_string(),
            name: inspection.name,
            is_stb: inspection.is_stb,
            description: inspection.description,
            scale_factor: inspection.scale_factor,
            apply_factor: inspection.apply_factor,
            custom_lineweight_display_units: inspection.custom_lineweight_display_units,
            lineweights: inspection.lineweights,
            entries: inspection
                .entries
                .into_iter()
                .map(|entry| PlotStyleEntryRow {
                    aci: entry.aci,
                    name: entry.name,
                    localized_name: entry.localized_name,
                    description: entry.description,
                    color: entry.color,
                    resolved_color: entry.resolved_color,
                    lineweight: entry.lineweight,
                    lineweight_mm: entry.lineweight_mm,
                    screening: entry.screening,
                    screening_factor: entry.screening_factor,
                    color_policy: entry.color_policy,
                    grayscale: entry.grayscale,
                    physical_pen_number: entry.physical_pen_number,
                    virtual_pen_number: entry.virtual_pen_number,
                    linepattern_size: entry.linepattern_size,
                    linetype: entry.linetype,
                    adaptive_linetype: entry.adaptive_linetype,
                    fill_style: entry.fill_style,
                    end_style: entry.end_style,
                    join_style: entry.join_style,
                })
                .collect(),
            load_warnings: inspection.load_warnings,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry() -> PlotStyleEntryRow {
        PlotStyleEntryRow {
            aci: Some(1),
            name: "Color_1".into(),
            localized_name: "Color_1".into(),
            description: "Red pen".into(),
            color: Some([255, 0, 0]),
            resolved_color: Some([255, 0, 0]),
            lineweight: 2,
            lineweight_mm: Some(0.25),
            screening: 50,
            screening_factor: 0.5,
            color_policy: 1,
            grayscale: false,
            physical_pen_number: 1,
            virtual_pen_number: 2,
            linepattern_size: 0.5,
            linetype: 31,
            adaptive_linetype: true,
            fill_style: 73,
            end_style: 4,
            join_style: 5,
        }
    }

    #[test]
    fn the_response_projects_the_inspection_as_read_only_and_not_applied() {
        let inspection = cad_app::plot_style::PlotStyleTableInspection {
            name: "fixture.ctb".into(),
            is_stb: false,
            description: "Colour fixture".into(),
            scale_factor: 1.0,
            apply_factor: false,
            custom_lineweight_display_units: 0,
            lineweights: vec![0.0, 0.25],
            entries: vec![cad_app::plot_style::PlotStyleEntryInspection {
                aci: Some(1),
                name: "Color_1".into(),
                localized_name: "Color_1".into(),
                description: "Red pen".into(),
                color: Some([255, 0, 0]),
                resolved_color: Some([255, 0, 0]),
                lineweight: 2,
                lineweight_mm: Some(0.25),
                screening: 50,
                screening_factor: 0.5,
                color_policy: 1,
                grayscale: false,
                physical_pen_number: 1,
                virtual_pen_number: 2,
                linepattern_size: 0.5,
                linetype: 31,
                adaptive_linetype: true,
                fill_style: 73,
                end_style: 4,
                join_style: 5,
            }],
            load_warnings: Vec::new(),
        };
        let response = PlotStyleTableResponse::from_inspection("/tmp/fixture.ctb", inspection);
        assert!(response.read_only);
        assert!(!response.applied);
        assert_eq!(response.path, "/tmp/fixture.ctb");
        assert_eq!(response.entries, vec![entry()]);

        let value = serde_json::to_value(&response).expect("serialize");
        assert_eq!(value["readOnly"], true);
        assert_eq!(value["applied"], false);
        assert_eq!(value["path"], "/tmp/fixture.ctb");
        assert_eq!(value["name"], "fixture.ctb");
        assert_eq!(value["isStb"], false);
        assert_eq!(value["scaleFactor"], 1.0);
        assert_eq!(value["applyFactor"], false);
        assert_eq!(value["customLineweightDisplayUnits"], 0);
        assert_eq!(value["lineweights"], serde_json::json!([0.0, 0.25]));
        assert_eq!(value["entries"][0]["aci"], 1);
        assert_eq!(value["entries"][0]["name"], "Color_1");
        assert_eq!(value["entries"][0]["color"], serde_json::json!([255, 0, 0]));
        assert_eq!(
            value["entries"][0]["resolvedColor"],
            serde_json::json!([255, 0, 0])
        );
        assert_eq!(value["entries"][0]["lineweight"], 2);
        assert_eq!(value["entries"][0]["lineweightMm"], 0.25);
        assert_eq!(value["entries"][0]["screening"], 50);
        assert_eq!(value["entries"][0]["screeningFactor"], 0.5);
        assert_eq!(value["entries"][0]["colorPolicy"], 1);
        assert_eq!(value["entries"][0]["grayscale"], false);
        assert_eq!(value["entries"][0]["physicalPenNumber"], 1);
        assert_eq!(value["entries"][0]["virtualPenNumber"], 2);
        assert_eq!(value["entries"][0]["adaptiveLinetype"], true);
        assert_eq!(value["loadWarnings"], serde_json::json!([]));
    }
}
