//! The DesignCenter read rows: `cad_designcenter_folder` /
//! `kind: "designCenterFolder"` and `cad_designcenter_content` /
//! `kind: "designCenterContent"`.
//!
//! The **folder read** lists one user-named local folder (bounded,
//! non-recursive, no file content): entry names, whether each entry is a
//! folder, and the size when the host can report it. The **content read**
//! parses one user-named `.dxf`/`.dwg` file into a temporary `ImportedDrawing`
//! and projects the real definition tables (blocks, layers, linetypes, text
//! styles, dimension styles) read-only. Neither row inserts or redefines
//! anything, writes to the drawing, opens a second document or touches the
//! revision/undo/selection.
//!
//! The session stays filesystem-free and asks the host's bridges
//! (`cad_host::HostResources::list_directory` / `read_named_drawing_file`). A
//! carrier with no filesystem answers [`DESIGN_CENTER_FOLDER_UNSUPPORTED`] /
//! [`DESIGN_CENTER_CONTENT_UNSUPPORTED`] instead of an empty answer that would
//! read as "this folder/file has nothing".

use serde::{Deserialize, Serialize};

/// The wire spelling of the DesignCenter folder read request kind.
pub const DESIGN_CENTER_FOLDER_KIND: &str = "designCenterFolder";

/// Stable refusal for a carrier with no DesignCenter folder lane.
pub const DESIGN_CENTER_FOLDER_UNSUPPORTED: &str = "unsupported-runtime: designCenterFolder";

/// One entry of a listed folder, as the host reported it.
///
/// `size` is the byte length when the host could report it (regular files); it
/// is `null` for folders, symbolic links and any entry whose metadata could not
/// be read. Nothing here is guessed or fabricated.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DesignCenterEntryRow {
    /// The entry's name within the folder (never a full path).
    pub name: String,
    /// Whether the entry itself is a folder.
    pub is_directory: bool,
    /// Byte length when the host could report it, otherwise `null`.
    pub size: Option<u64>,
}

/// The read-only listing of one local folder.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DesignCenterFolderResponse {
    /// Always `true`: this read never writes or edits anything.
    pub read_only: bool,
    /// The resolved folder path the entries belong to.
    pub path: String,
    /// The parent folder path, or `null` at a filesystem root.
    pub parent: Option<String>,
    /// The entries in display order: folders first, then by name.
    pub entries: Vec<DesignCenterEntryRow>,
    /// `true` when the folder had more entries than the host's bound.
    pub truncated: bool,
}

impl DesignCenterFolderResponse {
    /// Project one platform listing onto the wire shape.
    pub fn from_listing(listing: cad_platform::DirectoryListing) -> Self {
        let parent = listing
            .path
            .parent()
            .filter(|parent| !parent.as_os_str().is_empty())
            .map(|parent| parent.to_string_lossy().into_owned());
        DesignCenterFolderResponse {
            read_only: true,
            path: listing.path.to_string_lossy().into_owned(),
            parent,
            entries: listing
                .entries
                .into_iter()
                .map(|entry| DesignCenterEntryRow {
                    name: entry.name,
                    is_directory: entry.is_directory,
                    size: entry.size,
                })
                .collect(),
            truncated: listing.truncated,
        }
    }
}

/// The wire spelling of the DesignCenter content-index request kind.
pub const DESIGN_CENTER_CONTENT_KIND: &str = "designCenterContent";

/// Stable refusal for a carrier with no DesignCenter content-index lane.
pub const DESIGN_CENTER_CONTENT_UNSUPPORTED: &str = "unsupported-runtime: designCenterContent";

/// Largest drawing file the content-index read will load into memory (16 MiB).
///
/// One read parses the file into a temporary `ImportedDrawing`; the bound keeps
/// a mistyped multi-GB path or a hostile file from exhausting memory before it
/// can be refused by name. Over the bound answers `designcenter.too_large`.
pub const DESIGN_CENTER_CONTENT_MAX_BYTES: u64 = 16 * 1024 * 1024;

/// Most rows returned per definition category (blocks, layers, ...).
///
/// The real totals still travel in `counts` and `truncated` is set when any
/// list was cut, so the panel never presents a cut list as the whole drawing.
pub const DESIGN_CENTER_CONTENT_MAX_ROWS: usize = 200;

/// One real block definition of the inspected drawing.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DesignCenterBlockRow {
    /// The stored block name.
    pub name: String,
    /// Member entities the definition really holds.
    pub member_count: usize,
}

/// One real layer table row of the inspected drawing.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DesignCenterLayerRow {
    pub name: String,
    /// Resolved visibility (`!off && !frozen`).
    pub visible: bool,
    pub off: bool,
    pub frozen: bool,
    pub locked: bool,
    pub plottable: bool,
    /// Source ACI index, or `null` for a true-colour layer.
    pub color_aci: Option<u8>,
    /// Resolved sRGB value.
    pub color_rgb: [u8; 3],
    /// Linetype name the layer resolves `ByLayer` entities through.
    pub linetype: String,
}

/// One real linetype table row of the inspected drawing.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DesignCenterLinetypeRow {
    pub name: String,
    pub pattern: Vec<f64>,
    pub cycle: f64,
    pub complex: bool,
}

/// One real text style row of the inspected drawing.
///
/// Attribute fields are `null` when the temporary import database carried no
/// attribute row; no default is fabricated in their place.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DesignCenterTextStyleRow {
    pub name: String,
    /// Real font/resource tokens stored on the style row, in source order.
    pub fonts: Vec<String>,
    pub height: Option<f64>,
    pub width_factor: Option<f64>,
    pub oblique_angle: Option<f64>,
    pub vertical: Option<bool>,
    pub annotative: Option<bool>,
}

/// One real dimension style row of the inspected drawing.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DesignCenterDimStyleRow {
    pub name: String,
    pub text_height: f64,
    pub arrow_size: f64,
    pub scale: f64,
    pub text_style: String,
    pub decimals: i16,
}

/// Real row totals of every category, before the per-category row cap.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DesignCenterContentCounts {
    pub blocks: usize,
    pub layers: usize,
    pub linetypes: usize,
    pub text_styles: usize,
    pub dim_styles: usize,
}

/// The read-only definition index of one drawing file.
///
/// This is the DesignCenter content view: blocks, layers, linetypes, text
/// styles and dimension styles parsed from a temporary `ImportedDrawing`. It
/// never inserts anything, redefines a block, opens a second document or
/// touches the current drawing/selection/undo; `read_only` is always `true`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DesignCenterContentResponse {
    /// Always `true`: this read never writes or edits anything.
    pub read_only: bool,
    /// The drawing path the rows were read from (as requested).
    pub path: String,
    /// The detected drawing format: `"dwg"` or `"dxf"`.
    pub format: String,
    pub blocks: Vec<DesignCenterBlockRow>,
    pub layers: Vec<DesignCenterLayerRow>,
    pub linetypes: Vec<DesignCenterLinetypeRow>,
    pub text_styles: Vec<DesignCenterTextStyleRow>,
    pub dim_styles: Vec<DesignCenterDimStyleRow>,
    pub counts: DesignCenterContentCounts,
    /// `true` when any category held more rows than the read limit.
    pub truncated: bool,
}

impl DesignCenterContentResponse {
    /// Project the connector's real inspection onto the wire shape.
    pub fn from_inspection(
        path: &str,
        inspection: cad_app::design_center::DesignCenterContentInspection,
    ) -> Self {
        DesignCenterContentResponse {
            read_only: true,
            path: path.to_string(),
            format: inspection.format,
            blocks: inspection
                .blocks
                .into_iter()
                .map(|row| DesignCenterBlockRow {
                    name: row.name,
                    member_count: row.member_count,
                })
                .collect(),
            layers: inspection
                .layers
                .into_iter()
                .map(|row| DesignCenterLayerRow {
                    name: row.name,
                    visible: row.visible,
                    off: row.off,
                    frozen: row.frozen,
                    locked: row.locked,
                    plottable: row.plottable,
                    color_aci: row.color_aci,
                    color_rgb: row.color_rgb,
                    linetype: row.linetype,
                })
                .collect(),
            linetypes: inspection
                .linetypes
                .into_iter()
                .map(|row| DesignCenterLinetypeRow {
                    name: row.name,
                    pattern: row.pattern,
                    cycle: row.cycle,
                    complex: row.complex,
                })
                .collect(),
            text_styles: inspection
                .text_styles
                .into_iter()
                .map(|row| DesignCenterTextStyleRow {
                    name: row.name,
                    fonts: row.fonts,
                    height: row.height,
                    width_factor: row.width_factor,
                    oblique_angle: row.oblique_angle,
                    vertical: row.vertical,
                    annotative: row.annotative,
                })
                .collect(),
            dim_styles: inspection
                .dim_styles
                .into_iter()
                .map(|row| DesignCenterDimStyleRow {
                    name: row.name,
                    text_height: row.text_height,
                    arrow_size: row.arrow_size,
                    scale: row.scale,
                    text_style: row.text_style,
                    decimals: row.decimals,
                })
                .collect(),
            counts: DesignCenterContentCounts {
                blocks: inspection.counts.blocks,
                layers: inspection.counts.layers,
                linetypes: inspection.counts.linetypes,
                text_styles: inspection.counts.text_styles,
                dim_styles: inspection.counts.dim_styles,
            },
            truncated: inspection.truncated,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    fn listing(path: &str, truncated: bool) -> cad_platform::DirectoryListing {
        cad_platform::DirectoryListing {
            path: PathBuf::from(path),
            entries: vec![
                cad_platform::DirectoryEntry {
                    name: "blocks".into(),
                    is_directory: true,
                    size: None,
                },
                cad_platform::DirectoryEntry {
                    name: "plan.dwg".into(),
                    is_directory: false,
                    size: Some(2048),
                },
                cad_platform::DirectoryEntry {
                    name: "link".into(),
                    is_directory: false,
                    size: None,
                },
            ],
            truncated,
        }
    }

    #[test]
    fn the_response_projects_a_listing_as_read_only_and_keeps_real_rows() {
        let response = DesignCenterFolderResponse::from_listing(listing("/work/drawings", true));
        assert!(response.read_only);
        assert_eq!(response.path, "/work/drawings");
        assert_eq!(response.parent.as_deref(), Some("/work"));
        assert!(response.truncated);
        assert_eq!(
            response.entries,
            vec![
                DesignCenterEntryRow {
                    name: "blocks".into(),
                    is_directory: true,
                    size: None,
                },
                DesignCenterEntryRow {
                    name: "plan.dwg".into(),
                    is_directory: false,
                    size: Some(2048),
                },
                DesignCenterEntryRow {
                    name: "link".into(),
                    is_directory: false,
                    size: None,
                },
            ]
        );

        let value = serde_json::to_value(&response).expect("serialize");
        assert_eq!(value["readOnly"], true);
        assert_eq!(value["path"], "/work/drawings");
        assert_eq!(value["parent"], "/work");
        assert_eq!(value["truncated"], true);
        assert_eq!(value["entries"][0]["name"], "blocks");
        assert_eq!(value["entries"][0]["isDirectory"], true);
        assert_eq!(value["entries"][0]["size"], serde_json::Value::Null);
        assert_eq!(value["entries"][1]["isDirectory"], false);
        assert_eq!(value["entries"][1]["size"], 2048);

        let decoded: DesignCenterFolderResponse = serde_json::from_value(value).expect("decode");
        assert_eq!(decoded, response);
    }

    #[test]
    fn a_root_folder_has_no_parent() {
        let response = DesignCenterFolderResponse::from_listing(listing("/", false));
        assert_eq!(response.path, "/");
        assert_eq!(response.parent, None);
        assert!(!response.truncated);
    }

    fn content_inspection() -> cad_app::design_center::DesignCenterContentInspection {
        use cad_app::design_center::{
            DesignCenterBlockInspection, DesignCenterContentCounts, DesignCenterDimStyleInspection,
            DesignCenterLayerInspection, DesignCenterLinetypeInspection,
            DesignCenterTextStyleInspection,
        };
        cad_app::design_center::DesignCenterContentInspection {
            format: "dxf".into(),
            blocks: vec![DesignCenterBlockInspection {
                name: "TITLE".into(),
                member_count: 3,
            }],
            layers: vec![DesignCenterLayerInspection {
                name: "WALLS".into(),
                visible: true,
                off: false,
                frozen: false,
                locked: false,
                plottable: true,
                color_aci: Some(1),
                color_rgb: [255, 0, 0],
                linetype: "Continuous".into(),
            }],
            linetypes: vec![DesignCenterLinetypeInspection {
                name: "DASHED".into(),
                pattern: vec![0.5, -0.25],
                cycle: 0.75,
                complex: false,
            }],
            text_styles: vec![DesignCenterTextStyleInspection {
                name: "NOTES".into(),
                fonts: vec!["txt.shx".into()],
                height: None,
                width_factor: None,
                oblique_angle: None,
                vertical: None,
                annotative: None,
            }],
            dim_styles: vec![DesignCenterDimStyleInspection {
                name: "Standard".into(),
                text_height: 2.5,
                arrow_size: 2.5,
                scale: 1.0,
                text_style: "NOTES".into(),
                decimals: 2,
            }],
            counts: DesignCenterContentCounts {
                blocks: 1,
                layers: 1,
                linetypes: 1,
                text_styles: 1,
                dim_styles: 1,
            },
            truncated: false,
        }
    }

    #[test]
    fn the_content_response_projects_real_rows_read_only_and_keeps_nulls_null() {
        let response = DesignCenterContentResponse::from_inspection(
            "/work/drawings/plan.dxf",
            content_inspection(),
        );
        assert!(response.read_only);
        assert_eq!(response.path, "/work/drawings/plan.dxf");
        assert_eq!(response.format, "dxf");
        assert_eq!(response.blocks[0].name, "TITLE");
        assert_eq!(response.blocks[0].member_count, 3);
        assert_eq!(response.layers[0].color_aci, Some(1));
        assert_eq!(response.layers[0].color_rgb, [255, 0, 0]);
        assert_eq!(response.text_styles[0].fonts, vec!["txt.shx".to_string()]);
        assert_eq!(response.text_styles[0].height, None, "missing stays null");
        assert_eq!(response.dim_styles[0].text_height, 2.5);
        assert_eq!(response.counts.blocks, 1);
        assert_eq!(response.counts.layers, 1);
        assert_eq!(response.counts.text_styles, 1);
        assert!(!response.truncated);

        let value = serde_json::to_value(&response).expect("serialize");
        assert_eq!(value["readOnly"], true);
        assert_eq!(value["path"], "/work/drawings/plan.dxf");
        assert_eq!(value["format"], "dxf");
        assert_eq!(value["blocks"][0]["memberCount"], 3);
        assert_eq!(value["layers"][0]["colorAci"], 1);
        assert_eq!(
            value["layers"][0]["colorRgb"],
            serde_json::json!([255, 0, 0])
        );
        assert_eq!(value["textStyles"][0]["fonts"][0], "txt.shx");
        assert_eq!(value["textStyles"][0]["height"], serde_json::Value::Null);
        assert_eq!(value["dimStyles"][0]["textStyle"], "NOTES");
        assert_eq!(value["counts"]["textStyles"], 1);
        assert_eq!(value["truncated"], false);

        let decoded: DesignCenterContentResponse = serde_json::from_value(value).expect("decode");
        assert_eq!(decoded, response);
    }
}
