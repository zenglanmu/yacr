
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
