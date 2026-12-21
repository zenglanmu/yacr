//! Read-only DesignCenter content index for one DXF/DWG drawing file.
//!
//! The bytes are parsed by the existing acadrust importer into a **temporary**
//! `ImportedDrawing` (a private database that is dropped when this call
//! returns) and the real definition tables are then projected into a bounded
//! inspection report: block definitions (name + member count), layers (name,
//! visibility flags, colour, linetype), linetypes (name + dash pattern), text
//! styles (name + stored font tokens) and dimension styles (the stored
//! display-driving values).
//!
//! This never touches the open document: no database is published, no block is
//! inserted or redefined, no undo entry or revision is recorded, and xrefs are
//! never read (`ImportRequest::xref` stays `None`). The caller supplies bytes
//! from the host's user-named-file bridge and receives data only.
//!
//! Missing fields are reported as `None`, never as an invented default: a text
//! style whose temporary import database carried no attribute row answers
//! `null` for the attribute fields instead of a fabricated height/width factor.
//! Limits: `max_rows` caps each list after a stable name sort; the real totals
//! travel in `counts` and `truncated` is set when any list was cut.

use std::sync::Arc;

use cad_domain::{DatabaseId, DocumentId};
use serde::{Deserialize, Serialize};

use crate::{AcadrustImporter, ImportLimits, ImportRequest, Importer};

/// Stable refusal: the path/name is not a `.dxf`/`.dwg` drawing name.
pub const DESIGN_CENTER_UNSUPPORTED_FORMAT: &str = "designcenter.unsupported_format";
/// Stable refusal prefix: the bytes are not a readable drawing.
pub const DESIGN_CENTER_INVALID_DRAWING: &str = "designcenter.invalid_drawing";
/// Stable refusal prefix: the file is larger than the caller's bound.
pub const DESIGN_CENTER_TOO_LARGE: &str = "designcenter.too_large";

/// One user block definition from the temporary import database.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DesignCenterBlockInspection {
    /// The stored block name (model/paper space are spaces, not blocks).
    pub name: String,
    /// Member entities the definition really holds.
    pub member_count: usize,
}

/// One layer table row from the temporary import database.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DesignCenterLayerInspection {
    pub name: String,
    /// The resolved visibility (`!off && !frozen`).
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

/// One linetype table row from the temporary import database.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DesignCenterLinetypeInspection {
    pub name: String,
    /// Dash elements in drawing units; empty means continuous.
    pub pattern: Vec<f64>,
    /// Total repetition length of `pattern`; `0.0` when empty.
    pub cycle: f64,
    /// `true` when the source linetype carried shape/text elements this build
    /// cannot draw (the dash pattern is still stored).
    pub complex: bool,
}

/// One text style row from the temporary import database.
///
/// The importer stores the style's font/resource tokens on the `Style` row.
/// The extra text-style attribute fields exist only when the temporary import
/// database stored an attribute row; otherwise they are `null` (never a
/// fabricated default).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DesignCenterTextStyleInspection {
    pub name: String,
    /// Real font/resource tokens stored on the style row, in source order.
    pub fonts: Vec<String>,
    pub height: Option<f64>,
    pub width_factor: Option<f64>,
    pub oblique_angle: Option<f64>,
    pub vertical: Option<bool>,
    pub annotative: Option<bool>,
}

/// One dimension style row from the temporary import database.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DesignCenterDimStyleInspection {
    pub name: String,
    pub text_height: f64,
    pub arrow_size: f64,
    pub scale: f64,
    pub text_style: String,
    pub decimals: i16,
}

/// Real row totals of every category, before the `max_rows` cap.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DesignCenterContentCounts {
    pub blocks: usize,
    pub layers: usize,
    pub linetypes: usize,
    pub text_styles: usize,
    pub dim_styles: usize,
}

/// The inspected definition index of one drawing file.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DesignCenterContentInspection {
    /// The detected drawing format: `"dwg"` or `"dxf"`.
    pub format: String,
    pub blocks: Vec<DesignCenterBlockInspection>,
    pub layers: Vec<DesignCenterLayerInspection>,
    pub linetypes: Vec<DesignCenterLinetypeInspection>,
    pub text_styles: Vec<DesignCenterTextStyleInspection>,
    pub dim_styles: Vec<DesignCenterDimStyleInspection>,
    pub counts: DesignCenterContentCounts,
    /// `true` when any category held more rows than `max_rows`.
    pub truncated: bool,
}

enum DrawingFormat {
    Dwg,
    Dxf,
}

fn looks_like_dwg(bytes: &[u8]) -> bool {
    bytes.len() >= 6 && &bytes[0..2] == b"AC" && bytes[2..6].iter().all(u8::is_ascii_digit)
}

fn looks_like_dxf(bytes: &[u8]) -> bool {
    if bytes.starts_with(b"AutoCAD Binary DXF\r\n\x1a\0") {
        return true;
    }
    let prefix = String::from_utf8_lossy(&bytes[..bytes.len().min(4096)]);
    let mut lines = prefix.lines().map(str::trim);
    matches!((lines.next(), lines.next()), (Some("0"), Some("SECTION")))
}

fn detect_format(name: &str, bytes: &[u8]) -> Result<DrawingFormat, String> {
    if looks_like_dwg(bytes) {
        return Ok(DrawingFormat::Dwg);
    }
    if looks_like_dxf(bytes) {
        return Ok(DrawingFormat::Dxf);
    }
    Err(format!(
        "{DESIGN_CENTER_UNSUPPORTED_FORMAT}: `{name}` is neither a DWG signature nor a DXF \
         section stream"
    ))
}

fn finish_rows<T>(
    mut rows: Vec<T>,
    max_rows: usize,
    name: impl Fn(&T) -> &str,
) -> (Vec<T>, usize, bool) {
    rows.sort_by(|left, right| {
        name(left)
            .to_ascii_lowercase()
            .cmp(&name(right).to_ascii_lowercase())
            .then_with(|| name(left).cmp(name(right)))
    });
    let total = rows.len();
    let truncated = total > max_rows;
    if truncated {
        rows.truncate(max_rows);
    }
    (rows, total, truncated)
}

/// Inspect one `.dxf`/`.dwg` file's bytes read-only.
///
/// `file_name` gates the extension (`.dxf` / `.dwg`); the bytes themselves
/// decide which reader runs, and the detected format is reported honestly.
/// `max_rows` caps each definition list. A corrupt or non-drawing byte stream
/// is refused with [`DESIGN_CENTER_INVALID_DRAWING`] /
/// [`DESIGN_CENTER_UNSUPPORTED_FORMAT`] — never an empty success.
pub fn inspect_design_center_content(
    file_name: &str,
    bytes: &[u8],
    max_rows: usize,
) -> Result<DesignCenterContentInspection, String> {
    let trimmed = file_name.trim();
    let name = trimmed
        .rsplit(['/', '\\'])
        .next()
        .filter(|part| !part.is_empty());
    let Some(name) = name else {
        return Err(format!(
            "{DESIGN_CENTER_UNSUPPORTED_FORMAT}: the drawing path is empty"
        ));
    };
    let lower = name.to_ascii_lowercase();
    if !lower.ends_with(".dxf") && !lower.ends_with(".dwg") {
        return Err(format!(
            "{DESIGN_CENTER_UNSUPPORTED_FORMAT}: `{name}` is not a .dxf or .dwg drawing name"
        ));
    }
    if bytes.is_empty() {
        return Err(format!(
            "{DESIGN_CENTER_INVALID_DRAWING}: `{name}` is empty"
        ));
    }
    let format = detect_format(name, bytes)?;
    let format_name = match format {
        DrawingFormat::Dwg => "dwg",
        DrawingFormat::Dxf => "dxf",
    };

    // The caller already bounded the bytes; never re-impose a tighter or looser
    // file bound inside the temporary import.
    let limits = ImportLimits {
        max_file_bytes: bytes.len(),
        ..Default::default()
    };
    let request = ImportRequest {
        document: DocumentId(1),
        database: DatabaseId(1),
        bytes: Arc::from(bytes),
        limits,
        generation: 0,
        // A content index never follows external references or reads another
        // file: xref blocks stay explicitly unloaded/missing in the temporary
        // drawing.
        xref: None,
    };
    let drawing = AcadrustImporter::new()
        .import(&request, &|| false)
        .map_err(|error| format!("{DESIGN_CENTER_INVALID_DRAWING}: `{name}`: {error}"))?;
    let database = &drawing.database;

    let mut blocks = Vec::new();
    for (id, metadata) in database.block_metadata_entries() {
        let Some(block) = database.block(id) else {
            continue;
        };
        blocks.push(DesignCenterBlockInspection {
            name: metadata.name.clone(),
            member_count: block.entities.len(),
        });
    }

    let layers = database
        .layers()
        .map(|layer| {
            let attributes = database.layer_attributes(layer.id);
            DesignCenterLayerInspection {
                name: layer.name.clone(),
                visible: layer.visible,
                off: attributes.off,
                frozen: attributes.frozen,
                locked: attributes.locked,
                plottable: attributes.plottable,
                color_aci: attributes.color.aci,
                color_rgb: attributes.color.rgb,
                linetype: attributes.linetype.clone(),
            }
        })
        .collect();

    let linetypes = database
        .linetypes()
        .map(|linetype| DesignCenterLinetypeInspection {
            name: linetype.name.clone(),
            pattern: linetype.pattern.elements.clone(),
            cycle: linetype.pattern.cycle,
            complex: linetype.complex,
        })
        .collect();

    let text_styles = database
        .styles()
        .map(|style| {
            let attributes = database.style_attributes_ref(style.id);
            DesignCenterTextStyleInspection {
                name: style.name.clone(),
                fonts: style.resource_keys.clone(),
                height: attributes.map(|attributes| attributes.height),
                width_factor: attributes.map(|attributes| attributes.width_factor),
                oblique_angle: attributes.map(|attributes| attributes.oblique_angle),
                vertical: attributes.map(|attributes| attributes.vertical),
                annotative: attributes.map(|attributes| attributes.annotative),
            }
        })
        .collect();

    let dim_styles = database
        .dim_styles()
        .map(|style| DesignCenterDimStyleInspection {
            name: style.name.clone(),
            text_height: style.text_height,
            arrow_size: style.arrow_size,
            scale: style.scale,
            text_style: style.text_style_name.clone(),
            decimals: style.decimals,
        })
        .collect();

    let (blocks, block_total, blocks_truncated) =
        finish_rows(blocks, max_rows, |row| row.name.as_str());
    let (layers, layer_total, layers_truncated) =
        finish_rows(layers, max_rows, |row| row.name.as_str());
    let (linetypes, linetype_total, linetypes_truncated) =
        finish_rows(linetypes, max_rows, |row| row.name.as_str());
    let (text_styles, text_style_total, text_styles_truncated) =
        finish_rows(text_styles, max_rows, |row| row.name.as_str());
    let (dim_styles, dim_style_total, dim_styles_truncated) =
        finish_rows(dim_styles, max_rows, |row| row.name.as_str());

    Ok(DesignCenterContentInspection {
        format: format_name.to_string(),
        blocks,
        layers,
        linetypes,
        text_styles,
        dim_styles,
        counts: DesignCenterContentCounts {
            blocks: block_total,
            layers: layer_total,
            linetypes: linetype_total,
            text_styles: text_style_total,
            dim_styles: dim_style_total,
        },
        truncated: blocks_truncated
            || layers_truncated
            || linetypes_truncated
            || text_styles_truncated
            || dim_styles_truncated,
    })
}
