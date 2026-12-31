//! `WBLOCK` / `-WBLOCK`: write a standalone DXF/DWG file in one of three typed
//! modes:
//!
//! * `<block-name>` — write one block definition (R55): the definition plus
//!   every block its members reach (nested `INSERT`s) and its member entities,
//!   carried into a temporary database, plus one model-space placement `INSERT`
//!   at the stored base point so the exporter writes the definition as a real
//!   `BLOCK_RECORD`.
//! * `*` — write the **whole current drawing** through the connector registry,
//!   exactly like the host Save-As/`EXPORT` lane (`ExportSpace::Model`, host
//!   `ExportOptions`).
//! * `SELECT` — write the **current model-space selection set** (whole top-level
//!   entities only): selected entities, their render attributes/hidden flags,
//!   the layers they use, the drawing's reference style tables and the block
//!   definitions reachable from selected `INSERT`s (including nested
//!   definitions and their members).
//!
//! All three modes are **read-only on the open drawing**: no transaction,
//! revision bump, history entry or entity/database write. Each builds its
//! export database (or uses the live drawing Arc for `*`), exports through the
//! **same** connector registry and `ExportSettings` the Save-As `EXPORT` uses
//! and returns bytes through [`Application::take_wblock_output`]. The
//! `.dxf`/`.dwg` extension of the typed path is the final format authority; DWG
//! is the existing experimental lossy writer in every mode.
//!
//! The application half returns the bytes through the host-session handoff
//! ([`Application::take_wblock_output`]); the **session** owns the typed path
//! grammar and writes the file through `HostResources::write_named_file`
//! (`unsupported-runtime: wblock` on a carrier without a filesystem).
//!
//! Stable refusals (all before any write):
//! `wblock.argument`, `wblock.block_name`, `wblock.path`, `wblock.extension`,
//! `wblock.no_document`, `wblock.unknown_block`, `wblock.unknown_nested_block`,
//! `wblock.invalid_block`, `wblock.selection_empty`, `wblock.foreign_document`,
//! `wblock.not_addressable`, `wblock.missing`, `wblock.selection_space`,
//! `wblock.export_failed`, and the session's `wblock.write_failed` /
//! `unsupported-runtime: wblock`. The bare (payload-free) selectors keep the
//! published `wblock.unsupported` / `-wblock.unsupported` refusals.

use std::collections::BTreeSet;
use std::path::Path;

use cad_connector_core::ExportSpace;
use cad_db::{
    BlockDefinition, BlockMetadata, DbEntity, DbObject, DrawingDatabase, DrawingDatabaseBuilder,
    Layer,
};
use cad_domain::{
    BlockId, CadError, CadResult, Completeness, DatabaseId, DocumentId, EntityId, LayerId,
    ObjectId, Revision, SemanticGeometry, SpaceId, Transform3, UnitContext,
};

use super::*;

/// Characters this build refuses in a block name (the same list `BLOCK` uses).
const ILLEGAL_BLOCK_NAME_CHARS: &[char] = &[
    '<', '>', '/', '\\', '"', ':', ';', '?', '*', '|', '=', '`', '\'',
];

/// The writer selected by a typed WBLOCK destination extension.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WBlockFormat {
    Dxf,
    Dwg,
}

impl WBlockFormat {
    /// The connector-registry export key (`"dxf"` / `"dwg"`).
    pub fn format_id(self) -> &'static str {
        match self {
            WBlockFormat::Dxf => "dxf",
            WBlockFormat::Dwg => "dwg",
        }
    }

    /// The extension without a dot (`"dxf"` / `"dwg"`).
    pub fn extension(self) -> &'static str {
        self.format_id()
    }

    /// The user-facing format label.
    pub fn label(self) -> &'static str {
        match self {
            WBlockFormat::Dxf => "DXF",
            WBlockFormat::Dwg => "DWG",
        }
    }

    /// DWG is the existing experimental lossy writer (upstream `DwgWriter`).
    pub fn experimental(self) -> bool {
        matches!(self, WBlockFormat::Dwg)
    }
}

/// What the application half produced for one successful WBLOCK export.
///
/// The session takes it through [`Application::take_wblock_output`], writes
/// `bytes` to `path` through the host named-file channel and reports the
/// status line. `partial` is the connector report's own completeness verdict
/// (not a guess); `experimental` mirrors [`WBlockFormat::experimental`].
#[derive(Debug, Clone)]
pub struct WBlockOutput {
    /// Which typed mode produced this export.
    pub mode: WBlockMode,
    /// The resolved block definition name (as registered in the drawing).
    /// Empty for the whole-drawing and selection modes.
    pub block: String,
    /// The destination path exactly as the typed line carried it.
    pub path: String,
    pub format: WBlockFormat,
    pub bytes: Vec<u8>,
    pub partial: bool,
    pub experimental: bool,
    /// Number of block definitions carried into the export database (block and
    /// selection modes: the reachable closure; whole-drawing mode: every
    /// definition the drawing carries).
    pub block_count: usize,
    /// Number of top-level entities the export covers (block mode: the block
    /// members copied; whole-drawing mode: model-space entities in the drawing;
    /// selection mode: selected entities).
    pub entity_count: usize,
}

/// The stable refusal for a malformed `WBLOCK` type line.
pub fn wblock_argument_reason(text: &str) -> String {
    format!(
        "wblock.argument: `{}` is not a typed WBLOCK line; the form is \
         `WBLOCK <block-name> <path.dxf|path.dwg>`, `WBLOCK * <path.dxf|path.dwg>` or \
         `WBLOCK SELECT <path.dxf|path.dwg>` (or `-WBLOCK …`). The interactive \
         Select objects / Insertion base prompts are not available, and a block name \
         containing spaces is not supported; nothing was written",
        text.trim()
    )
}

/// Why `name` is not a usable WBLOCK block name, or `None` when it is.
///
/// The name is trimmed first. Empty names, multi-line / control characters,
/// longer than [`crate::draw_tool::MAX_TOOL_TEXT_CHARS`] characters and the
/// AutoCAD-illegal punctuation are refused before any lookup.
pub fn wblock_block_name_reason(name: &str) -> Option<String> {
    let name = name.trim();
    if name.is_empty() {
        return Some(
            "wblock.block_name: WBLOCK needs a non-empty block name; nothing was written"
                .to_string(),
        );
    }
    if name.chars().any(char::is_control) {
        return Some(format!(
            "wblock.block_name: block name `{}` contains a control character; nothing was written",
            name.escape_default()
        ));
    }
    let characters = name.chars().count();
    if characters > crate::draw_tool::MAX_TOOL_TEXT_CHARS {
        return Some(format!(
            "wblock.block_name: block name has {characters} characters; at most {} are allowed; \
             nothing was written",
            crate::draw_tool::MAX_TOOL_TEXT_CHARS
        ));
    }
    if let Some(illegal) = name
        .chars()
        .find(|character| ILLEGAL_BLOCK_NAME_CHARS.contains(character))
    {
        return Some(format!(
            "wblock.block_name: block name `{name}` must not contain '{illegal}'; nothing was \
             written"
        ));
    }
    None
}

/// Resolve the writer from a typed WBLOCK destination path.
///
/// The path must be non-empty, free of control characters, name a file (not a
/// directory) and end in `.dxf` or `.dwg` (ASCII case-insensitive). A missing
/// extension is `wblock.path`; any other extension is `wblock.extension`.
pub fn wblock_path_format(path: &str) -> Result<WBlockFormat, String> {
    let path = path.trim();
    if path.is_empty() {
        return Err(
            "wblock.path: WBLOCK needs a destination path ending in .dxf or .dwg; nothing was \
             written"
                .to_string(),
        );
    }
    if path.chars().any(char::is_control) {
        return Err(format!(
            "wblock.path: destination `{}` contains a control character; nothing was written",
            path.escape_default()
        ));
    }
    if path.ends_with('/') || path.ends_with('\\') {
        return Err(format!(
            "wblock.path: `{path}` names a directory; WBLOCK needs a file path ending in .dxf or \
             .dwg; nothing was written"
        ));
    }
    let Some(extension) = Path::new(path).extension().and_then(|value| value.to_str()) else {
        return Err(format!(
            "wblock.path: `{path}` has no file extension; the extension selects the writer \
             (.dxf or .dwg); nothing was written"
        ));
    };
    match extension.to_ascii_lowercase().as_str() {
        "dxf" => Ok(WBlockFormat::Dxf),
        "dwg" => Ok(WBlockFormat::Dwg),
        other => Err(format!(
            "wblock.extension: `.{other}` is not a WBLOCK writer in this build; WBLOCK writes \
             .dxf or .dwg (DWG is experimental and lossy); nothing was written"
        )),
    }
}

fn invalid(code: &str, detail: impl std::fmt::Display) -> CadError {
    CadError::InvalidInput(format!("{code}: {detail}"))
}

/// The human text of a `CadError` (the `InvalidInput`/`Unsupported` string is
/// the stable code; debug variants are never surfaced as the main text).
fn cad_message(error: &CadError) -> String {
    match error {
        CadError::InvalidInput(message)
        | CadError::Unsupported(message)
        | CadError::ResourceMissing(message)
        | CadError::CorruptData(message)
        | CadError::GpuFailure(message)
        | CadError::Invariant(message) => message.clone(),
        CadError::NotImplemented(feature) => (*feature).to_string(),
        other => format!("{other:?}"),
    }
}

/// Wrap a temporary-database build failure as the named export refusal.
fn build_error(error: CadError) -> CadError {
    invalid("wblock.export_failed", cad_message(&error))
}

/// The target block plus every block definition its members reach through
/// nested `INSERT`s (cycle-safe). Every included definition must exist and
/// carry its registered name/base point, because the exporter writes a
/// `BLOCK_RECORD` only for named definitions.
fn collect_block_closure(drawing: &DrawingDatabase, root: BlockId) -> CadResult<BTreeSet<BlockId>> {
    let mut closure = BTreeSet::new();
    let mut stack = vec![root];
    while let Some(id) = stack.pop() {
        if !closure.insert(id) {
            continue;
        }
        let definition = drawing.block(id).ok_or_else(|| {
            invalid(
                "wblock.unknown_block",
                format!("block id {} has no definition in this drawing", id.0),
            )
        })?;
        if drawing.block_metadata(id).is_none() {
            return Err(invalid(
                "wblock.invalid_block",
                format!(
                    "block `{}` has no registered name/base point, so no standalone BLOCK_RECORD \
                     can name it",
                    drawing
                        .block_metadata(id)
                        .map(|metadata| metadata.name.clone())
                        .unwrap_or_else(|| format!("<block {}>", id.0))
                ),
            ));
        }
        for member in &definition.entities {
            let entity = drawing.entity(*member).ok_or_else(|| {
                invalid(
                    "wblock.invalid_block",
                    format!(
                        "block `{}` lists member entity {} that does not exist",
                        drawing
                            .block_metadata(id)
                            .map(|metadata| metadata.name.as_str())
                            .unwrap_or("<unnamed>"),
                        member.0
                    ),
                )
            })?;
            if let SemanticGeometry::Insert { block: nested, .. } = &entity.geometry {
                if drawing.block(*nested).is_none() {
                    return Err(invalid(
                        "wblock.unknown_nested_block",
                        format!(
                            "block `{}` contains an INSERT naming block id {}, which has no \
                             definition in this drawing",
                            drawing
                                .block_metadata(id)
                                .map(|metadata| metadata.name.as_str())
                                .unwrap_or("<unnamed>"),
                            nested.0
                        ),
                    ));
                }
                if !closure.contains(nested) {
                    stack.push(*nested);
                }
            }
        }
    }
    Ok(closure)
}

/// Every member entity id of the closure block definitions, in definition-id
/// order.
fn block_member_entities(
    source: &DrawingDatabase,
    closure: &BTreeSet<BlockId>,
) -> CadResult<Vec<EntityId>> {
    let mut entities = Vec::new();
    for id in closure {
        let definition = source.block(*id).ok_or_else(|| {
            invalid(
                "wblock.unknown_block",
                format!("block id {} has no definition", id.0),
            )
        })?;
        entities.extend(definition.entities.iter().copied());
    }
    Ok(entities)
}

/// Copy the layers the copied entities use (plus layer `0`) and every reference
/// style table row the source carries.
///
/// Layers are selected because an unrelated source layer cannot leak its
/// attributes or a dropped plot-style name into this export's report. Style
/// rows (text styles, linetypes, dimension styles, multileader styles,
/// annotation scales) are carried whole so any copied entity resolves every
/// reference it keeps.
fn copy_wblock_tables(
    source: &DrawingDatabase,
    builder: &mut DrawingDatabaseBuilder,
    wanted_entities: &[EntityId],
) -> CadResult<()> {
    let mut wanted_layers: BTreeSet<LayerId> = wanted_entities
        .iter()
        .filter_map(|id| source.entity(*id).map(|entity| entity.layer))
        .collect();
    wanted_layers.insert(LayerId(0));
    for layer in source.layers() {
        if !wanted_layers.contains(&layer.id) {
            continue;
        }
        builder.insert_layer(layer.clone()).map_err(build_error)?;
        if let Some(attributes) = source.layer_attributes_ref(layer.id) {
            builder
                .set_layer_attributes(layer.id, attributes.clone())
                .map_err(build_error)?;
        }
    }
    if source.layer(LayerId(0)).is_none() {
        builder
            .insert_layer(Layer {
                id: LayerId(0),
                name: "0".into(),
                visible: true,
            })
            .map_err(build_error)?;
    }
    for style in source.styles() {
        builder.insert_style(style.clone()).map_err(build_error)?;
        let attributes = source.style_attributes(style.id);
        if !attributes.is_default() {
            builder
                .set_style_attributes(style.id, attributes)
                .map_err(build_error)?;
        }
    }
    for linetype in source.linetypes() {
        builder
            .insert_linetype(linetype.clone())
            .map_err(build_error)?;
    }
    for dim_style in source.dim_styles() {
        builder
            .insert_dim_style(dim_style.clone())
            .map_err(build_error)?;
    }
    for mleader_style in source.mleader_styles() {
        builder
            .insert_mleader_style(mleader_style.clone())
            .map_err(build_error)?;
    }
    for scale in source.scales() {
        builder.insert_scale(scale.clone()).map_err(build_error)?;
    }
    if let Some(active) = source.active_annotation_scale() {
        builder
            .set_active_annotation_scale(&active.name, active.value)
            .map_err(build_error)?;
    }
    builder
        .set_linetype_scale(source.linetype_scale())
        .map_err(build_error)?;
    builder.set_point_display_mode(source.point_display_mode());
    builder.set_point_display_size(source.point_display_size());
    Ok(())
}

/// Copy the closure block definitions with their registered metadata
/// (name/base point), dynamic-visibility descriptor and complete member list.
fn copy_wblock_blocks(
    source: &DrawingDatabase,
    builder: &mut DrawingDatabaseBuilder,
    closure: &BTreeSet<BlockId>,
) -> CadResult<()> {
    for id in closure {
        let definition = source.block(*id).ok_or_else(|| {
            invalid(
                "wblock.unknown_block",
                format!("block id {} has no definition", id.0),
            )
        })?;
        builder
            .insert_block(BlockDefinition {
                id: definition.id,
                entities: definition.entities.clone(),
                dynamic_visibility: definition.dynamic_visibility.clone(),
            })
            .map_err(build_error)?;
        let metadata: &BlockMetadata = source.block_metadata(*id).ok_or_else(|| {
            invalid(
                "wblock.invalid_block",
                format!("block id {} has no registered metadata", id.0),
            )
        })?;
        builder
            .set_block_metadata(*id, &metadata.name, metadata.base_point)
            .map_err(build_error)?;
    }
    Ok(())
}

/// Copy the named entities with their stored render attributes and baked-hidden
/// flag.
fn copy_wblock_entities(
    source: &DrawingDatabase,
    builder: &mut DrawingDatabaseBuilder,
    wanted_entities: &[EntityId],
) -> CadResult<()> {
    for id in wanted_entities {
        let entity = source.entity(*id).ok_or_else(|| {
            invalid(
                "wblock.invalid_block",
                format!("block member entity {} does not exist", id.0),
            )
        })?;
        builder.insert_entity(entity.clone()).map_err(build_error)?;
        builder
            .set_entity_render_attributes(*id, source.entity_render_attributes(*id))
            .map_err(build_error)?;
    }
    let hidden: Vec<EntityId> = wanted_entities
        .iter()
        .copied()
        .filter(|id| source.entity_hidden(*id))
        .collect();
    if !hidden.is_empty() {
        builder.set_hidden_entities(hidden).map_err(build_error)?;
    }
    Ok(())
}

/// Build the temporary, self-contained `DrawingDatabase` for a block-mode
/// WBLOCK export.
///
/// It contains every reference table row the source carries, the closure block
/// definitions, every member entity of those definitions (render attributes and
/// hidden flag included) and one model-space `INSERT` of the block at its
/// stored base point (`transform = identity`, which is `T(base) · T(−base)`).
/// That placement is what makes the exporter write the definition as a real
/// `BLOCK_RECORD`; the exporter deliberately does not write unreferenced block
/// definitions. No model/paper entity of the source drawing is copied.
///
/// Returns the database and the number of copied member entities.
fn build_wblock_database(
    source: &DrawingDatabase,
    root: BlockId,
    closure: &BTreeSet<BlockId>,
) -> CadResult<(DrawingDatabase, usize)> {
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    let wanted_entities = block_member_entities(source, closure)?;
    let entity_count = wanted_entities.len();
    copy_wblock_tables(source, &mut builder, &wanted_entities)?;
    copy_wblock_blocks(source, &mut builder, closure)?;
    copy_wblock_entities(source, &mut builder, &wanted_entities)?;

    // The one model-space placement that makes the exporter write the block
    // definition as a real BLOCK_RECORD. Identity transform = insert at base.
    let placement_id = source.next_entity_id();
    let placement = DbEntity {
        object: DbObject {
            id: ObjectId(placement_id.0),
            type_key: "AcDbBlockReference".into(),
            revision: Revision(0),
            source_handle: None,
        },
        id: placement_id,
        layer: LayerId(0),
        space: SpaceId::Model,
        geometry: SemanticGeometry::Insert {
            block: root,
            transform: Transform3::identity(),
            attributes: Vec::new(),
        },
        draw_order: 0,
    };
    builder.insert_entity(placement).map_err(build_error)?;

    let database = builder.finish().map_err(build_error)?;
    Ok((database, entity_count))
}

/// The union of the block closures reachable from the selected entities'
/// `INSERT` references (each root definition plus its nested definitions).
fn collect_selection_block_closure(
    source: &DrawingDatabase,
    selected: &[EntityId],
) -> CadResult<BTreeSet<BlockId>> {
    let mut closure = BTreeSet::new();
    for id in selected {
        let entity = source.entity(*id).ok_or_else(|| {
            invalid(
                "wblock.missing",
                format!(
                    "selected entity {} does not exist; nothing was written",
                    id.0
                ),
            )
        })?;
        if let SemanticGeometry::Insert { block, .. } = &entity.geometry {
            closure.extend(collect_block_closure(source, *block)?);
        }
    }
    Ok(closure)
}

/// Build the temporary `DrawingDatabase` for a selection-mode WBLOCK export.
///
/// The database carries the selected top-level model-space entities (same ids,
/// layers, spaces, geometry and draw order, with their stored render
/// attributes and hidden flags), every member entity of the block definitions
/// reachable from selected `INSERT`s (including nested definitions), the layers
/// those entities use (plus layer `0`) and the source's reference style tables.
/// No unselected model/paper entity and no unrelated block definition is
/// copied.
///
/// `pub(crate)` so the contract tests can inspect the temporary database
/// directly (render attributes, hidden flags, dependency closure).
pub(crate) fn build_wblock_selection_database(
    source: &DrawingDatabase,
    selected: &[EntityId],
) -> CadResult<(DrawingDatabase, BTreeSet<BlockId>)> {
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    let closure = collect_selection_block_closure(source, selected)?;
    let mut wanted_entities = selected.to_vec();
    wanted_entities.extend(block_member_entities(source, &closure)?);
    copy_wblock_tables(source, &mut builder, &wanted_entities)?;
    copy_wblock_blocks(source, &mut builder, &closure)?;
    copy_wblock_entities(source, &mut builder, &wanted_entities)?;
    let database = builder.finish().map_err(build_error)?;
    Ok((database, closure))
}

/// Validate the current session selection for selection-mode WBLOCK.
///
/// Every reference must address a whole top-level model-space entity of this
/// document. An empty selection, a foreign document, a block member
/// (`InstancePath` non-empty), a sub-element, a missing entity and a
/// paper-space/block-space row are each refused by name before any database is
/// built or any byte is exported.
fn resolve_selection_entities(
    session: &SessionState,
    document: DocumentId,
    drawing: &DrawingDatabase,
) -> CadResult<Vec<EntityId>> {
    let references = session.selection.refs();
    if references.is_empty() {
        return Err(invalid(
            "wblock.selection_empty",
            "WBLOCK SELECT needs a non-empty current selection; nothing was written",
        ));
    }
    let mut selected = Vec::with_capacity(references.len());
    for reference in references {
        if reference.document != document {
            return Err(invalid(
                "wblock.foreign_document",
                format!(
                    "selected entity {} belongs to another document; nothing was written",
                    reference.entity.0
                ),
            ));
        }
        if !reference.instance.0.is_empty() || reference.sub_element.is_some() {
            return Err(invalid(
                "wblock.not_addressable",
                format!(
                    "selected entity {} is a block member or a sub-element; WBLOCK SELECT writes \
                     whole top-level model-space entities only; nothing was written",
                    reference.entity.0
                ),
            ));
        }
        let entity = drawing.entity(reference.entity).ok_or_else(|| {
            invalid(
                "wblock.missing",
                format!(
                    "selected entity {} no longer exists; nothing was written",
                    reference.entity.0
                ),
            )
        })?;
        if entity.space != SpaceId::Model {
            return Err(invalid(
                "wblock.selection_space",
                format!(
                    "selected entity {} is not a top-level model-space entity; WBLOCK SELECT \
                     writes model-space entities only; nothing was written",
                    entity.id.0
                ),
            ));
        }
        selected.push(entity.id);
    }
    Ok(selected)
}

/// Export `database` through the connector registry with the host's Save-As
/// export options. Returns the bytes and the report's Partial verdict.
fn export_wblock_bytes(
    format: WBlockFormat,
    database: &DrawingDatabase,
    document: DocumentId,
    units: &UnitContext,
    options: &crate::host::ExportOptions,
) -> CadResult<(Vec<u8>, bool)> {
    let job = cad_connector_core::ExportJob {
        database,
        document_id: document,
        units: Some(units),
        space: ExportSpace::Model,
        limits: cad_connector_core::ExportLimits::default(),
    };
    let settings = crate::ExportSettings {
        acis_version: options.acis_version,
        dxf_target: options.dxf_target,
    };
    let output = crate::ConnectorRegistry::builtin()
        .export(format.format_id(), &job, &settings)
        .map_err(|error| {
            invalid(
                "wblock.export_failed",
                format!(
                    "{} export failed: {}; nothing was written",
                    format.label(),
                    cad_message(&error)
                ),
            )
        })?;
    let partial = !matches!(output.report.completeness, Completeness::Complete);
    Ok((output.bytes, partial))
}

impl Application {
    /// The open document's drawing Arc and unit context, or the named
    /// `wblock.no_document` refusal.
    fn wblock_document(
        &self,
        document: DocumentId,
    ) -> CadResult<(std::sync::Arc<DrawingDatabase>, UnitContext)> {
        let document = self.workspace.documents.get(&document).ok_or_else(|| {
            invalid(
                "wblock.no_document",
                "no drawing is open; nothing was written",
            )
        })?;
        Ok((document.drawing.clone(), document.units.clone()))
    }

    /// `WBLOCK` / `-WBLOCK`: export a block definition, the whole drawing or
    /// the current selection to a standalone file.
    ///
    /// A payload-free (bare) call keeps the published prose refusal; a typed
    /// [`CommandPayload::WBlock`] payload builds the export database (the live
    /// drawing Arc for the whole-drawing mode), exports through the connector
    /// registry and stashes the bytes in `wblock_output` for the session's
    /// named-file write. The drawing is never modified (no transaction,
    /// revision, history or session change).
    pub(crate) fn wblock_command(
        &mut self,
        session: &SessionState,
        command: &Command,
        ext: ExtendedCommandId,
    ) -> CadResult<CommandOutcome> {
        let CommandPayload::WBlock(payload) = &command.payload else {
            // The bare selector keeps its published Wave 4 named refusal; any
            // payload of another shape gets the same payload rule as before.
            crate::app_utility::require_none_payload(command, ext.selector())?;
            return Err(CadError::Unsupported(
                crate::app_extended_refusals4::reason(ext),
            ));
        };
        self.wblock_output = None;

        // Block mode keeps the R55 validation order (block name before path);
        // the whole-drawing and selection modes have no block name.
        let format = match payload.mode {
            WBlockMode::Block => {
                let block_name = payload.block.trim();
                if let Some(reason) = wblock_block_name_reason(block_name) {
                    return Err(CadError::InvalidInput(reason));
                }
                wblock_path_format(&payload.path).map_err(CadError::InvalidInput)?
            }
            WBlockMode::WholeDrawing | WBlockMode::Selection => {
                wblock_path_format(&payload.path).map_err(CadError::InvalidInput)?
            }
        };

        let (drawing, units) = self.wblock_document(command.document)?;
        let path = payload.path.trim().to_string();
        let (mode, block, bytes, partial, block_count, entity_count) = match payload.mode {
            WBlockMode::Block => {
                let block_name = payload.block.trim();
                let drawing = drawing.as_ref();
                let root = drawing.block_by_name(block_name).ok_or_else(|| {
                    invalid(
                        "wblock.unknown_block",
                        format!(
                            "no block named '{block_name}' exists in this drawing; nothing was \
                             written"
                        ),
                    )
                })?;
                let root_id = root.id;
                let root_name = drawing
                    .block_metadata(root_id)
                    .map(|metadata| metadata.name.clone())
                    .ok_or_else(|| {
                        invalid(
                            "wblock.invalid_block",
                            format!(
                                "block `{block_name}` has no registered name/base point; nothing \
                                 was written"
                            ),
                        )
                    })?;
                let closure = collect_block_closure(drawing, root_id)?;
                let block_count = closure.len();
                let (temporary, entity_count) = build_wblock_database(drawing, root_id, &closure)?;
                let (bytes, partial) = export_wblock_bytes(
                    format,
                    &temporary,
                    command.document,
                    &units,
                    &payload.options,
                )?;
                (
                    WBlockMode::Block,
                    root_name,
                    bytes,
                    partial,
                    block_count,
                    entity_count,
                )
            }
            WBlockMode::WholeDrawing => {
                let drawing = drawing.as_ref();
                let entity_count = drawing
                    .entities()
                    .filter(|entity| entity.space == SpaceId::Model)
                    .count();
                let block_count = drawing.blocks().count();
                let (bytes, partial) = export_wblock_bytes(
                    format,
                    drawing,
                    command.document,
                    &units,
                    &payload.options,
                )?;
                (
                    WBlockMode::WholeDrawing,
                    String::new(),
                    bytes,
                    partial,
                    block_count,
                    entity_count,
                )
            }
            WBlockMode::Selection => {
                let selected =
                    resolve_selection_entities(session, command.document, drawing.as_ref())?;
                let entity_count = selected.len();
                let (temporary, closure) =
                    build_wblock_selection_database(drawing.as_ref(), &selected)?;
                let block_count = closure.len();
                let (bytes, partial) = export_wblock_bytes(
                    format,
                    &temporary,
                    command.document,
                    &units,
                    &payload.options,
                )?;
                (
                    WBlockMode::Selection,
                    String::new(),
                    bytes,
                    partial,
                    block_count,
                    entity_count,
                )
            }
        };

        self.wblock_output = Some(WBlockOutput {
            mode,
            block,
            path,
            format,
            bytes,
            partial,
            experimental: format.experimental(),
            block_count,
            entity_count,
        });
        Ok(CommandOutcome::none())
    }

    /// Take the bytes produced by the last successful typed `WBLOCK`.
    ///
    /// The session consumes this immediately after the command returns and
    /// writes the bytes through the host named-file channel; the slot is
    /// cleared at the start of every WBLOCK command and by this call, so a
    /// stale export can never be written by a later command.
    pub fn take_wblock_output(&mut self) -> Option<WBlockOutput> {
        self.wblock_output.take()
    }
}
