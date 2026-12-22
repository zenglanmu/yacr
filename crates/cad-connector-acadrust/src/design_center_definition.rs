//! Extract one non-block definition (layer, linetype or text style) from a
//! source drawing for `ADCINSERT`.
//!
//! The source bytes are parsed into the same bounded, xref-free temporary
//! `ImportedDrawing` the block extractor and the DesignCenter content index use;
//! nothing here touches the open document. Only the selected row (plus the
//! linetype dependency of a selected layer, when the source carries that row)
//! is returned.
//!
//! Refusals are explicit:
//!
//! * missing definition → `adcinsert.definition_missing`;
//! * an xref-dependent layer row → `adcinsert.definition_unsupported` (its
//!   namespaced name belongs to an external reference and is not copied);
//! * an empty or multi-line name → `adcinsert.invalid_name`;
//! * non-drawing name/bytes, format and size errors → the same `adcinsert.*`
//!   codes the block extractor uses.
//!
//! A layer whose source linetype row is missing still extracts the layer row
//! with an empty `linetypes` list: the merge path in `cad-app` owns the local
//! reuse rule and refuses a dependency missing from both sides.

use cad_db::{DrawingDatabase, Layer, LayerRow, LineType};

use crate::design_center_insert::{import_source, DesignCenterTextStyleCopy};

/// Stable refusal: the requested definition does not exist in the source drawing.
pub const ADCINSERT_DEFINITION_MISSING: &str = "adcinsert.definition_missing";
/// Stable refusal: the definition is one this build cannot copy faithfully.
pub const ADCINSERT_DEFINITION_UNSUPPORTED: &str = "adcinsert.definition_unsupported";

/// The non-block definition categories `ADCINSERT` can copy.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DesignCenterDefinitionKind {
    Layer,
    Linetype,
    TextStyle,
}

impl DesignCenterDefinitionKind {
    /// Map one kind token onto a supported definition category.
    ///
    /// Matching is trimmed and case-insensitive. `STYLE`, `TEXTSTYLE` and
    /// `TEXT_STYLE` all name the text-style table; `BLOCK` is handled by the
    /// block path and `DIMSTYLE` stays unsupported.
    pub fn parse(token: &str) -> Option<Self> {
        let normalized: String = token
            .trim()
            .chars()
            .map(|ch| match ch {
                ' ' | '-' => '_',
                other => other.to_ascii_uppercase(),
            })
            .collect();
        match normalized.as_str() {
            "LAYER" => Some(Self::Layer),
            "LINETYPE" => Some(Self::Linetype),
            "STYLE" | "TEXTSTYLE" | "TEXT_STYLE" => Some(Self::TextStyle),
            _ => None,
        }
    }
}

/// One non-block definition and the dependency rows the source could resolve.
#[derive(Debug, Clone, PartialEq)]
pub struct DesignCenterDefinitionBundle {
    pub kind: DesignCenterDefinitionKind,
    /// Stored source name of the selected definition.
    pub name: String,
    pub layers: Vec<LayerRow>,
    pub linetypes: Vec<LineType>,
    pub text_styles: Vec<DesignCenterTextStyleCopy>,
}

fn find_layer<'a>(db: &'a DrawingDatabase, requested: &str) -> Option<&'a Layer> {
    db.layers()
        .find(|layer| layer.name.trim() == requested)
        .or_else(|| {
            db.layers()
                .find(|layer| layer.name.trim().eq_ignore_ascii_case(requested))
        })
}

fn find_linetype<'a>(db: &'a DrawingDatabase, requested: &str) -> Option<&'a LineType> {
    db.linetypes()
        .find(|linetype| linetype.name.trim() == requested)
        .or_else(|| {
            db.linetypes()
                .find(|linetype| linetype.name.trim().eq_ignore_ascii_case(requested))
        })
}

/// Extract one non-block definition from raw source bytes.
///
/// `file_name` gates the extension (`.dxf`/`.dwg`) and the bytes decide the
/// reader, exactly like the block extractor. `name` is matched trimmed,
/// exact-first then case-insensitively.
pub fn extract_design_center_definition(
    file_name: &str,
    bytes: &[u8],
    kind: DesignCenterDefinitionKind,
    name: &str,
) -> Result<DesignCenterDefinitionBundle, String> {
    let drawing = import_source(file_name, bytes)?;
    extract_definition_from_database(&drawing.database, kind, name)
}

/// Extract one non-block definition from an already-built source database
/// (tests and the byte entry share this core).
pub(crate) fn extract_definition_from_database(
    db: &DrawingDatabase,
    kind: DesignCenterDefinitionKind,
    name: &str,
) -> Result<DesignCenterDefinitionBundle, String> {
    let requested = name.trim();
    if requested.is_empty() {
        return Err("adcinsert.invalid_name: a definition name is required".into());
    }
    if requested.contains(['\r', '\n']) {
        return Err("adcinsert.invalid_name: the definition name must be a single line".into());
    }
    match kind {
        DesignCenterDefinitionKind::Layer => {
            let layer = find_layer(db, requested).ok_or_else(|| {
                format!(
                    "{ADCINSERT_DEFINITION_MISSING}: `{requested}` is not a layer in the source \
                     drawing"
                )
            })?;
            let attributes = db.layer_attributes(layer.id);
            if attributes.xref_dependent {
                return Err(format!(
                    "{ADCINSERT_DEFINITION_UNSUPPORTED}: layer '{}' is xref-dependent and cannot \
                     be copied into the current drawing",
                    layer.name
                ));
            }
            let mut linetypes = Vec::new();
            let linetype_name = attributes.linetype.trim();
            if !linetype_name.is_empty() {
                if let Some(linetype) = find_linetype(db, linetype_name) {
                    linetypes.push(linetype.clone());
                }
            }
            Ok(DesignCenterDefinitionBundle {
                kind,
                name: layer.name.clone(),
                layers: vec![LayerRow {
                    layer: layer.clone(),
                    attributes,
                }],
                linetypes,
                text_styles: Vec::new(),
            })
        }
        DesignCenterDefinitionKind::Linetype => {
            let linetype = find_linetype(db, requested).ok_or_else(|| {
                format!(
                    "{ADCINSERT_DEFINITION_MISSING}: `{requested}` is not a linetype in the \
                     source drawing"
                )
            })?;
            Ok(DesignCenterDefinitionBundle {
                kind,
                name: linetype.name.clone(),
                layers: Vec::new(),
                linetypes: vec![linetype.clone()],
                text_styles: Vec::new(),
            })
        }
        DesignCenterDefinitionKind::TextStyle => {
            let style = db.style_by_name(requested).ok_or_else(|| {
                format!(
                    "{ADCINSERT_DEFINITION_MISSING}: `{requested}` is not a text style in the \
                     source drawing"
                )
            })?;
            Ok(DesignCenterDefinitionBundle {
                kind,
                name: style.name.clone(),
                layers: Vec::new(),
                linetypes: Vec::new(),
                text_styles: vec![DesignCenterTextStyleCopy {
                    style: style.clone(),
                    attributes: db.style_attributes_ref(style.id).cloned(),
                }],
            })
        }
    }
}
