//! Extract one source block definition and its dependencies for `ADCINSERT`
//! (shared by the insert and `REDEFINE` forms).
//!
//! The source bytes are parsed into a **temporary** `ImportedDrawing` (the same
//! read-only import the DesignCenter content index uses) and the selected
//! ordinary block definition is projected into a neutral, copyable bundle:
//! the block members (with their display attributes), every nested ordinary
//! block it references, and the layer / linetype / text-style / dimension-style
//! rows those members resolve through. Nothing here touches the open document.
//!
//! Refusals are explicit and happen before any row is returned:
//!
//! * unknown block → `adcinsert.block_missing`;
//! * anonymous (`*...`/layout) block, dynamic block, external-reference block,
//!   hidden/invisible member, or a member geometry whose embedded identities
//!   cannot be remapped (leader/table/image/point-cloud/opaque) →
//!   `adcinsert.block_unsupported`;
//! * a dependency row the source cannot resolve →
//!   `adcinsert.dependency_missing`;
//! * non-drawing name/bytes → `adcinsert.unsupported_format` /
//!   `adcinsert.invalid_drawing` (the same checks as the content index).
//!
//! The returned rows keep their source ids; the merge path in `cad-app` allocates
//! target ids and remaps every reference before the single atomic write.

use std::collections::{BTreeSet, VecDeque};
use std::sync::Arc;

use cad_db::{
    BlockMetadata, DbEntity, DimStyle, DrawingDatabase, EntityDisplayState, LayerRow, LineType,
    Style, StyleAttributes,
};
use cad_domain::{
    BlockId, DatabaseId, DocumentId, EntityId, LayerId, Point3, SemanticGeometry, SpaceId, StyleId,
};

use crate::{AcadrustImporter, ImportLimits, ImportRequest, Importer};

/// Stable refusal: the requested block does not exist in the source drawing.
pub const ADCINSERT_BLOCK_MISSING: &str = "adcinsert.block_missing";
/// Stable refusal: the block contains content this build cannot copy faithfully.
pub const ADCINSERT_BLOCK_UNSUPPORTED: &str = "adcinsert.block_unsupported";
/// Stable refusal: a dependency row the source block references is missing.
pub const ADCINSERT_DEPENDENCY_MISSING: &str = "adcinsert.dependency_missing";
/// Stable refusal: the source path is not a `.dxf`/`.dwg` drawing name.
pub const ADCINSERT_UNSUPPORTED_FORMAT: &str = "adcinsert.unsupported_format";
/// Stable refusal: the bytes are not a readable drawing.
pub const ADCINSERT_INVALID_DRAWING: &str = "adcinsert.invalid_drawing";

/// One text-style row plus its optional attribute row (kept as `None` when the
/// source stored no attribute entry, never fabricated as defaults).
#[derive(Debug, Clone, PartialEq)]
pub struct DesignCenterTextStyleCopy {
    pub style: Style,
    pub attributes: Option<StyleAttributes>,
}

/// One ordinary block definition copied from the source database.
#[derive(Debug, Clone, PartialEq)]
pub struct DesignCenterBlockCopy {
    /// Source block id (the merge path remaps it to a fresh target id).
    pub source_id: BlockId,
    /// Stored block name.
    pub name: String,
    /// Stored base point.
    pub base_point: Point3,
    /// Member entities in their source draw order (source ids are kept).
    pub members: Vec<DbEntity>,
    /// Display attributes for each copied member, keyed by source entity id
    /// (dynamic-visibility membership is cleared: linear blocks carry none).
    pub display_states: Vec<(EntityId, EntityDisplayState)>,
}

/// Dependency table rows the copied blocks resolve through.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct DesignCenterBlockDependencies {
    pub layers: Vec<LayerRow>,
    pub linetypes: Vec<LineType>,
    pub text_styles: Vec<DesignCenterTextStyleCopy>,
    pub dim_styles: Vec<DimStyle>,
}

/// The complete neutral bundle one `ADCINSERT` copies.
#[derive(Debug, Clone, PartialEq)]
pub struct DesignCenterBlockBundle {
    /// The requested top-level block's stored name.
    pub top_block: String,
    /// The top block first, then every nested ordinary block it references.
    pub blocks: Vec<DesignCenterBlockCopy>,
    pub dependencies: DesignCenterBlockDependencies,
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

fn detect_format(bytes: &[u8]) -> Result<(), String> {
    if looks_like_dwg(bytes) {
        return Ok(());
    }
    if looks_like_dxf(bytes) {
        return Ok(());
    }
    Err(
        "adcinsert.invalid_drawing: the bytes are neither a DWG signature nor a DXF section \
         stream"
            .to_string(),
    )
}

pub(crate) fn import_source(
    file_name: &str,
    bytes: &[u8],
) -> Result<crate::ImportedDrawing, String> {
    let trimmed = file_name.trim();
    let name = trimmed
        .rsplit(['/', '\\'])
        .next()
        .filter(|part| !part.is_empty())
        .ok_or_else(|| format!("{ADCINSERT_UNSUPPORTED_FORMAT}: the drawing path is empty"))?;
    let lower = name.to_ascii_lowercase();
    if !lower.ends_with(".dxf") && !lower.ends_with(".dwg") {
        return Err(format!(
            "{ADCINSERT_UNSUPPORTED_FORMAT}: `{name}` is not a .dxf or .dwg drawing name"
        ));
    }
    if bytes.is_empty() {
        return Err(format!("{ADCINSERT_INVALID_DRAWING}: `{name}` is empty"));
    }
    detect_format(bytes)?;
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
        // Never follow external references: an xref block stays unloaded/missing
        // in the temporary drawing and is refused below by name.
        xref: None,
    };
    AcadrustImporter::new()
        .import(&request, &|| false)
        .map_err(|error| format!("{ADCINSERT_INVALID_DRAWING}: `{name}`: {error}"))
}

/// Extract one block definition and its dependency rows from raw source bytes.
///
/// `file_name` gates the extension (`.dxf`/`.dwg`); the bytes decide the reader.
/// `block_name` is matched with the database's exact-first/case-insensitive
/// rule. See the module docs for the stable refusal codes.
pub fn extract_design_center_block(
    file_name: &str,
    bytes: &[u8],
    block_name: &str,
) -> Result<DesignCenterBlockBundle, String> {
    let drawing = import_source(file_name, bytes)?;
    extract_block_from_database(&drawing.database, block_name)
}

fn block_metadata_checked(
    db: &DrawingDatabase,
    block_id: BlockId,
) -> Result<BlockMetadata, String> {
    let block = db.block(block_id).ok_or_else(|| {
        format!(
            "{ADCINSERT_BLOCK_UNSUPPORTED}: block id {} is missing",
            block_id.0
        )
    })?;
    let metadata = db.block_metadata(block_id).ok_or_else(|| {
        format!(
            "{ADCINSERT_BLOCK_UNSUPPORTED}: block id {} has no name/base-point metadata",
            block_id.0
        )
    })?;
    let name = metadata.name.trim();
    if name.is_empty() {
        return Err(format!(
            "{ADCINSERT_BLOCK_UNSUPPORTED}: block {} has an empty name",
            block_id.0
        ));
    }
    if name.starts_with('*') {
        return Err(format!(
            "{ADCINSERT_BLOCK_UNSUPPORTED}: block '{name}' is an anonymous/layout block; only \
             ordinary named blocks can be copied"
        ));
    }
    if name.contains('|') {
        return Err(format!(
            "{ADCINSERT_BLOCK_UNSUPPORTED}: block '{name}' is an xref-dependent definition"
        ));
    }
    if block.dynamic_visibility.is_some() {
        return Err(format!(
            "{ADCINSERT_BLOCK_UNSUPPORTED}: block '{name}' is a dynamic block; dynamic \
             definitions cannot be copied faithfully"
        ));
    }
    if db.external_references().any(|reference| {
        reference.block == Some(block_id) || reference.name.eq_ignore_ascii_case(name)
    }) {
        return Err(format!(
            "{ADCINSERT_BLOCK_UNSUPPORTED}: block '{name}' is an external reference"
        ));
    }
    Ok(metadata.clone())
}

/// Whether a derived geometry tree carries a block/style identity that cannot be
/// rewritten through its public constructors.
fn has_unrewritable_refs(geometry: &SemanticGeometry) -> bool {
    match geometry {
        SemanticGeometry::Insert { .. } | SemanticGeometry::Text { .. } => true,
        SemanticGeometry::AttributeDefinition(_) => true,
        SemanticGeometry::Dimension(_)
        | SemanticGeometry::MultiLeader(_)
        | SemanticGeometry::Table(_) => true,
        SemanticGeometry::Compound(children) => children.iter().any(has_unrewritable_refs),
        SemanticGeometry::Hatch(hatch) => hatch.display().iter().any(has_unrewritable_refs),
        _ => false,
    }
}

#[derive(Default)]
struct PendingRefs {
    blocks: Vec<BlockId>,
    styles: Vec<StyleId>,
    dim_styles: Vec<String>,
    layers: Vec<LayerId>,
    linetypes: Vec<String>,
}

fn collect_geometry_refs(
    geometry: &SemanticGeometry,
    refs: &mut PendingRefs,
    block_name: &str,
) -> Result<(), String> {
    match geometry {
        SemanticGeometry::Insert {
            block, attributes, ..
        } => {
            refs.blocks.push(*block);
            for attribute in attributes {
                refs.layers.push(attribute.layer);
                if let cad_domain::EntityLineType::Explicit { name, .. } =
                    &attribute.appearance.linetype
                {
                    refs.linetypes.push(name.clone());
                }
            }
        }
        SemanticGeometry::Text { style, .. } => refs.styles.push(*style),
        SemanticGeometry::AttributeDefinition(definition) => {
            refs.styles.push(definition.text.style);
        }
        SemanticGeometry::Dimension(dimension) => {
            refs.styles.push(dimension.style().text_style);
            refs.dim_styles.push(dimension.style_name().to_string());
            for child in dimension.display() {
                collect_geometry_refs(child, refs, block_name)?;
            }
        }
        SemanticGeometry::Compound(children) => {
            for child in children {
                collect_geometry_refs(child, refs, block_name)?;
            }
        }
        SemanticGeometry::Hatch(hatch) => {
            if has_unrewritable_refs(geometry) {
                return Err(format!(
                    "{ADCINSERT_BLOCK_UNSUPPORTED}: block '{block_name}' contains a hatch whose \
                     derived display cannot be copied"
                ));
            }
            for child in hatch.display() {
                collect_geometry_refs(child, refs, block_name)?;
            }
        }
        SemanticGeometry::MultiLeader(_) => {
            return Err(format!(
                "{ADCINSERT_BLOCK_UNSUPPORTED}: block '{block_name}' contains a MULTILEADER \
                 (its embedded style ids cannot be remapped)"
            ))
        }
        SemanticGeometry::Table(_) => {
            return Err(format!(
                "{ADCINSERT_BLOCK_UNSUPPORTED}: block '{block_name}' contains a TABLE (its cell \
                 style ids cannot be remapped)"
            ))
        }
        SemanticGeometry::Image { .. } => {
            return Err(format!(
                "{ADCINSERT_BLOCK_UNSUPPORTED}: block '{block_name}' contains a raster IMAGE \
                 whose external file is not copied"
            ))
        }
        SemanticGeometry::PointCloud { .. } => {
            return Err(format!(
                "{ADCINSERT_BLOCK_UNSUPPORTED}: block '{block_name}' contains a POINTCLOUD whose \
                 bundled resource is not copied"
            ))
        }
        SemanticGeometry::Opaque { type_key, .. } => {
            return Err(format!(
            "{ADCINSERT_BLOCK_UNSUPPORTED}: block '{block_name}' contains an opaque '{type_key}' \
                 entity that cannot be copied faithfully"
        ))
        }
        // Geometry with no block/style identity inside it.
        _ => {}
    }
    Ok(())
}

/// Extract one block bundle from an already-built source database (tests and the
/// byte entry share this core).
pub(crate) fn extract_block_from_database(
    db: &DrawingDatabase,
    block_name: &str,
) -> Result<DesignCenterBlockBundle, String> {
    let requested = block_name.trim();
    if requested.is_empty() {
        return Err("adcinsert.invalid_name: a block name is required".into());
    }
    if requested.contains(['\r', '\n']) {
        return Err("adcinsert.invalid_name: the block name must be a single line".into());
    }
    let top = db.block_by_name(requested).ok_or_else(|| {
        format!("{ADCINSERT_BLOCK_MISSING}: `{requested}` is not a block definition in the source drawing")
    })?;
    let top_id = top.id;

    let mut block_queue: VecDeque<BlockId> = VecDeque::new();
    let mut layer_queue: VecDeque<LayerId> = VecDeque::new();
    let mut style_queue: VecDeque<StyleId> = VecDeque::new();
    let mut dim_style_queue: VecDeque<String> = VecDeque::new();
    let mut linetype_queue: VecDeque<String> = VecDeque::new();
    block_queue.push_back(top_id);

    let mut seen_blocks: BTreeSet<BlockId> = BTreeSet::new();
    let mut seen_layers: BTreeSet<LayerId> = BTreeSet::new();
    let mut seen_styles: BTreeSet<StyleId> = BTreeSet::new();
    let mut seen_dim_styles: BTreeSet<String> = BTreeSet::new();
    let mut seen_linetypes: BTreeSet<String> = BTreeSet::new();
    let mut blocks: Vec<DesignCenterBlockCopy> = Vec::new();
    let mut dependencies = DesignCenterBlockDependencies::default();
    let mut top_name: Option<String> = None;

    loop {
        let mut progressed = false;

        while let Some(block_id) = block_queue.pop_front() {
            progressed = true;
            if !seen_blocks.insert(block_id) {
                continue;
            }
            let metadata = block_metadata_checked(db, block_id)?;
            let block = db.block(block_id).ok_or_else(|| {
                format!("{ADCINSERT_BLOCK_UNSUPPORTED}: block {block_id:?} is missing")
            })?;
            if block_id == top_id {
                top_name = Some(metadata.name.clone());
            }
            let display_name = metadata.name.clone();
            let mut members = Vec::new();
            let mut display_states = Vec::new();
            let mut refs = PendingRefs::default();
            for member_id in &block.entities {
                let entity = db.entity(*member_id).ok_or_else(|| {
                    format!(
                        "{ADCINSERT_BLOCK_UNSUPPORTED}: block '{display_name}' lists missing \
                         member entity {}",
                        member_id.0
                    )
                })?;
                if entity.space != SpaceId::Block(block_id) {
                    return Err(format!(
                        "{ADCINSERT_BLOCK_UNSUPPORTED}: block '{display_name}' lists entity {} \
                         which lives in another space",
                        member_id.0
                    ));
                }
                if db.entity_hidden(*member_id) {
                    return Err(format!(
                        "{ADCINSERT_BLOCK_UNSUPPORTED}: block '{display_name}' has hidden member \
                         entity {} that cannot be copied faithfully",
                        member_id.0
                    ));
                }
                collect_geometry_refs(&entity.geometry, &mut refs, &display_name)?;
                refs.layers.push(entity.layer);
                let attributes = db.entity_render_attributes(*member_id);
                if let cad_domain::EntityLineType::Explicit { name, .. } = &attributes.linetype {
                    refs.linetypes.push(name.clone());
                }
                members.push(entity.clone());
                display_states.push((
                    *member_id,
                    EntityDisplayState {
                        attributes,
                        visibility: Default::default(),
                    },
                ));
            }
            blocks.push(DesignCenterBlockCopy {
                source_id: block_id,
                name: metadata.name.clone(),
                base_point: metadata.base_point,
                members,
                display_states,
            });
            for nested in refs.blocks {
                block_queue.push_back(nested);
            }
            for layer in refs.layers {
                layer_queue.push_back(layer);
            }
            for style in refs.styles {
                style_queue.push_back(style);
            }
            for dim_style in refs.dim_styles {
                dim_style_queue.push_back(dim_style);
            }
            for linetype in refs.linetypes {
                linetype_queue.push_back(linetype);
            }
        }

        while let Some(layer_id) = layer_queue.pop_front() {
            progressed = true;
            if !seen_layers.insert(layer_id) {
                continue;
            }
            let layer = db.layer(layer_id).ok_or_else(|| {
                format!(
                    "{ADCINSERT_DEPENDENCY_MISSING}: block references missing layer {}",
                    layer_id.0
                )
            })?;
            let attributes = db.layer_attributes(layer_id);
            if attributes.xref_dependent {
                return Err(format!(
                    "{ADCINSERT_BLOCK_UNSUPPORTED}: layer '{}' is xref-dependent and cannot be \
                     copied into the current drawing",
                    layer.name
                ));
            }
            if !attributes.linetype.trim().is_empty() {
                linetype_queue.push_back(attributes.linetype.clone());
            }
            dependencies.layers.push(LayerRow {
                layer: layer.clone(),
                attributes,
            });
        }

        while let Some(style_id) = style_queue.pop_front() {
            progressed = true;
            if !seen_styles.insert(style_id) {
                continue;
            }
            let style = db.style(style_id).ok_or_else(|| {
                format!(
                    "{ADCINSERT_DEPENDENCY_MISSING}: block references missing text style {}",
                    style_id.0
                )
            })?;
            dependencies.text_styles.push(DesignCenterTextStyleCopy {
                style: style.clone(),
                attributes: db.style_attributes_ref(style_id).cloned(),
            });
        }

        while let Some(name) = dim_style_queue.pop_front() {
            progressed = true;
            let key = name.trim().to_ascii_lowercase();
            if key.is_empty() || !seen_dim_styles.insert(key) {
                continue;
            }
            let dim_style = db.dim_style_by_name(&name).ok_or_else(|| {
                format!(
                    "{ADCINSERT_DEPENDENCY_MISSING}: block references missing dimension style '{name}'"
                )
            })?;
            let dim_style = dim_style.clone();
            if !dim_style.text_style_name.trim().is_empty() {
                let text_style = db
                    .style_by_name(&dim_style.text_style_name)
                    .ok_or_else(|| {
                        format!(
                        "{ADCINSERT_DEPENDENCY_MISSING}: dimension style '{}' references missing \
                         text style '{}'",
                        dim_style.name, dim_style.text_style_name
                    )
                    })?;
                style_queue.push_back(text_style.id);
            }
            if !dim_style.dim_line_linetype.trim().is_empty() {
                linetype_queue.push_back(dim_style.dim_line_linetype.clone());
            }
            for arrow in [
                &dim_style.arrow_block_1,
                &dim_style.arrow_block_2,
                &dim_style.leader_arrow_block,
            ] {
                let arrow = arrow.trim();
                if arrow.is_empty() {
                    continue;
                }
                // Built-in arrow tokens have no block row; only a real source
                // block row becomes a copied dependency.
                if let Some(block) = db.block_by_name(arrow) {
                    block_queue.push_back(block.id);
                }
            }
            dependencies.dim_styles.push(dim_style);
        }

        while let Some(name) = linetype_queue.pop_front() {
            progressed = true;
            let trimmed = name.trim();
            if trimmed.is_empty() {
                continue;
            }
            let key = trimmed.to_ascii_lowercase();
            if !seen_linetypes.insert(key) {
                continue;
            }
            let builtin = trimmed.eq_ignore_ascii_case("continuous")
                || trimmed.eq_ignore_ascii_case("bylayer")
                || trimmed.eq_ignore_ascii_case("byblock");
            let found = db
                .linetypes()
                .find(|linetype| linetype.name.trim().eq_ignore_ascii_case(trimmed));
            match found {
                Some(linetype) => dependencies.linetypes.push(linetype.clone()),
                None if builtin => {}
                None => {
                    return Err(format!(
                        "{ADCINSERT_DEPENDENCY_MISSING}: block references missing linetype \
                         '{trimmed}'"
                    ))
                }
            }
        }

        if !progressed {
            break;
        }
    }

    let top_block = top_name.unwrap_or_else(|| requested.to_string());
    Ok(DesignCenterBlockBundle {
        top_block,
        blocks,
        dependencies,
    })
}
