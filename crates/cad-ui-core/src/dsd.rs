//! The DSD sheet-list inspector's wire row: `cad_dsd` / `kind: "dsd"`.
//!
//! The inspector reads **one user-named `.dsd` file** through the host's
//! user-named-file bridge, parses it read-only with `cad_app::dsd` and reports
//! what the file really says: the sheet sections in publish order (name, DWG,
//! layout, named page setup, flags), the `[Target]` section, the
//! `[SheetSet Properties]` and `[AutoCAD Block Data]` pairs, and every unknown
//! section/key preserved verbatim. A `PWD=` value is reduced to the boolean
//! `hasPwd` and never appears on the wire.
//!
//! This is an **inspection only**: the response carries `readOnly: true` and
//! `applied: false`; nothing is written to the drawing, no revision/undo entry
//! is touched and no DSD target/option is applied. A carrier with no filesystem
//! answers [`DSD_UNSUPPORTED`] instead of an empty sheet list that would read
//! as "the file has no sheets".

use serde::{Deserialize, Serialize};

/// The wire spelling of the DSD read request kind.
pub const DSD_KIND: &str = "dsd";

/// Stable refusal for a carrier with no named-file lane for DSD reads.
pub const DSD_UNSUPPORTED: &str = "unsupported-runtime: dsd";

/// One preserved `key=value` pair from the file.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DsdKeyValueRow {
    pub key: String,
    pub value: String,
}

/// One `[DWF6Sheet:<name>]` row, in file (publish) order.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DsdSheetRow {
    /// 1-based position in the file; this is the publish page order.
    pub index: usize,
    /// The full section name as written in the file.
    pub section: String,
    /// The sheet name after the `DWF6Sheet:` prefix.
    pub sheet_name: String,
    /// `DWG=`.
    pub dwg: String,
    /// `Layout=`.
    pub layout: String,
    /// `Setup=` — empty when the file names no page setup.
    pub setup: String,
    /// `OriginalSheetPath=` when present.
    pub original_sheet_path: Option<String>,
    /// `Has Plot Port=` when present.
    pub has_plot_port: Option<bool>,
    /// `Has3DDWF=` when present.
    pub has_3ddwf: Option<bool>,
    /// Keys this build does not model, preserved in file order.
    pub unknown_keys: Vec<DsdKeyValueRow>,
}

/// The `[Target]` section. The password value is never part of this shape.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DsdTargetRow {
    /// `Type=`.
    pub target_type: String,
    /// `DWF=` when present.
    pub dwf: Option<String>,
    /// `OUT=` when present.
    pub out: Option<String>,
    /// Whether a non-empty `PWD=` appeared in the file.
    pub has_pwd: bool,
    /// Keys this build does not model (never `PWD`), preserved in file order.
    pub unknown_keys: Vec<DsdKeyValueRow>,
}

/// A section this build does not model, preserved whole.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DsdUnknownSectionRow {
    pub name: String,
    pub keys: Vec<DsdKeyValueRow>,
}

/// The read-only inspection of one `.dsd` sheet-list file.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DsdResponse {
    /// Always `true`: this read never writes or edits anything.
    pub read_only: bool,
    /// Always `false`: no target or publish option from the file was applied.
    pub applied: bool,
    /// The path exactly as requested.
    pub path: String,
    /// File name without directory.
    pub name: String,
    /// `[DWF6Version] Ver=`.
    pub version: String,
    /// `[DWF6MinorVersion] MinorVer=`.
    pub minor_version: String,
    /// Sheet rows in publish order.
    pub sheets: Vec<DsdSheetRow>,
    /// The `[Target]` section.
    pub target: DsdTargetRow,
    /// `[AutoCAD Block Data]` pairs.
    pub block_data: Vec<DsdKeyValueRow>,
    /// `[SheetSet Properties]` pairs (publish options, shown only).
    pub sheet_set_properties: Vec<DsdKeyValueRow>,
    /// Unmodeled sections, preserved in file order.
    pub unknown_sections: Vec<DsdUnknownSectionRow>,
    /// Unmodeled keys of `[DWF6Version]`.
    pub version_unknown_keys: Vec<DsdKeyValueRow>,
    /// Unmodeled keys of `[DWF6MinorVersion]`.
    pub minor_version_unknown_keys: Vec<DsdKeyValueRow>,
    /// Whether a non-empty `PWD=` appeared anywhere in the file.
    pub has_pwd: bool,
}

fn file_name_of(path: &str) -> String {
    let name = path.rsplit(['/', '\\']).next().unwrap_or(path);
    if name.is_empty() {
        path.to_string()
    } else {
        name.to_string()
    }
}

fn rows(pairs: Vec<cad_app::dsd::DsdKeyValue>) -> Vec<DsdKeyValueRow> {
    pairs
        .into_iter()
        .map(|pair| DsdKeyValueRow {
            key: pair.key,
            value: pair.value,
        })
        .collect()
}

impl DsdResponse {
    /// Project the read-only parse tree onto the wire shape.
    pub fn from_document(path: &str, document: cad_app::dsd::DsdDocument) -> Self {
        DsdResponse {
            read_only: true,
            applied: false,
            path: path.to_string(),
            name: file_name_of(path),
            version: document.version,
            minor_version: document.minor_version,
            sheets: document
                .sheets
                .into_iter()
                .enumerate()
                .map(|(position, sheet)| DsdSheetRow {
                    index: position + 1,
                    section: sheet.section,
                    sheet_name: sheet.sheet_name,
                    dwg: sheet.dwg,
                    layout: sheet.layout,
                    setup: sheet.setup,
                    original_sheet_path: sheet.original_sheet_path,
                    has_plot_port: sheet.has_plot_port,
                    has_3ddwf: sheet.has_3ddwf,
                    unknown_keys: rows(sheet.unknown_keys),
                })
                .collect(),
            target: DsdTargetRow {
                target_type: document.target.target_type,
                dwf: document.target.dwf,
                out: document.target.out,
                has_pwd: document.target.has_pwd,
                unknown_keys: rows(document.target.unknown_keys),
            },
            block_data: rows(document.block_data),
            sheet_set_properties: rows(document.sheet_set_properties),
            unknown_sections: document
                .unknown_sections
                .into_iter()
                .map(|section| DsdUnknownSectionRow {
                    name: section.name,
                    keys: rows(section.keys),
                })
                .collect(),
            version_unknown_keys: rows(document.version_unknown_keys),
            minor_version_unknown_keys: rows(document.minor_version_unknown_keys),
            has_pwd: document.has_pwd,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = "[DWF6Version]\nVer=1\n[DWF6MinorVersion]\nMinorVer=1\n\
[DWF6Sheet:Plan-A]\nDWG=/work/plan.dwg\nLayout=A\nSetup=\nHas Plot Port=0\nHas3DDWF=0\n\
[Target]\nType=2\nPWD=top-secret\n[SheetSet Properties]\n3DDWFOptions=0 0\n\
[Vendor Extra]\nKept=1\n";

    #[test]
    fn the_response_projects_the_parse_as_read_only_and_hides_pwd() {
        let document = cad_app::dsd::parse_dsd(SAMPLE.as_bytes()).expect("parses");
        let response = DsdResponse::from_document("/tmp/list.dsd", document);
        assert!(response.read_only);
        assert!(!response.applied);
        assert_eq!(response.path, "/tmp/list.dsd");
        assert_eq!(response.name, "list.dsd");
        assert_eq!(response.version, "1");
        assert_eq!(response.minor_version, "1");
        assert_eq!(response.sheets.len(), 1);
        assert_eq!(response.sheets[0].index, 1);
        assert_eq!(response.sheets[0].sheet_name, "Plan-A");
        assert_eq!(response.sheets[0].dwg, "/work/plan.dwg");
        assert_eq!(response.sheets[0].layout, "A");
        assert_eq!(response.sheets[0].setup, "");
        assert!(response.target.has_pwd);
        assert!(response.has_pwd);
        assert_eq!(response.unknown_sections.len(), 1);
        assert_eq!(response.unknown_sections[0].name, "Vendor Extra");

        let value = serde_json::to_value(&response).expect("serialize");
        assert_eq!(value["readOnly"], true);
        assert_eq!(value["applied"], false);
        assert_eq!(value["sheets"][0]["index"], 1);
        assert_eq!(value["sheets"][0]["sheetName"], "Plan-A");
        assert_eq!(value["sheets"][0]["hasPlotPort"], false);
        assert_eq!(value["sheets"][0]["has3ddwf"], false);
        assert_eq!(value["target"]["targetType"], "2");
        assert_eq!(value["target"]["hasPwd"], true);
        assert_eq!(value["hasPwd"], true);
        assert_eq!(value["unknownSections"][0]["keys"][0]["key"], "Kept");
        let text = value.to_string();
        assert!(!text.contains("top-secret"), "{text}");
        assert!(!text.contains("\"pwd\""), "{text}");
        assert!(!text.contains("\"PWD\""), "{text}");

        let decoded: DsdResponse = serde_json::from_value(value).expect("decode");
        assert_eq!(decoded, response);
    }
}
