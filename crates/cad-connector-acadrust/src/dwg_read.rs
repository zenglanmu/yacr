// The format-neutral import contract lives in `cad-connector-core`. These are
// re-exported so every existing `cad_connector_acadrust::<Type>` path — and every
// `use crate::<Type>` inside this crate — keeps working untouched.
pub use cad_connector_core::{
    ImportLimits, ImportPhase, ImportProgress, ImportProgressSink, ImportReport, ImportRequest,
    ImportStage, ImportedDrawing, Importer, NoopProgress, ObjectXdataApplication, XrefOptions,
};

/// Translate import limits into acadrust's DWG read options.
///
/// The three resource fields are copied verbatim: a `None` limit stays `None`,
/// which is acadrust's own behaviour rather than an invented budget.
pub(crate) fn dwg_read_options(limits: &ImportLimits) -> DwgReadOptions {
    DwgReadOptions {
        failsafe: true,
        max_mesh_faces: limits.max_mesh_faces,
        max_mesh_face_indices: limits.max_mesh_face_indices,
        max_decompressed_bytes: limits.max_decompressed_bytes,
        // Every other option keeps acadrust's default: `max_section_bytes`,
        // `password`, `defer_solid_reference_point` and `skip_roundtrip_data`
        // must not silently change what a read accepts or how it round-trips.
        ..DwgReadOptions::default()
    }
}

/// Translate the reader's recovered diagnostics into import diagnostics.
///
/// acadrust's failsafe readers keep going after a damaged section and expose
/// the damage through `ReadStats::diagnostics` / `recovered_errors` (for
/// example `handles-damaged` on a DWG whose object map was zeroed). A read
/// that returned a document and completed its stream is still not a clean
/// success, so each recovered reader error becomes a named `import.read_*`
/// diagnostic. The import report is the only place the host sees it.
fn recovered_read_diagnostics(stats: &ReadStats) -> Vec<Diagnostic> {
    let mut diagnostics: Vec<Diagnostic> = stats
        .diagnostics
        .iter()
        .map(|diagnostic| {
            let section = diagnostic
                .section
                .as_deref()
                .map(|section| format!(" [{section}]"))
                .unwrap_or_default();
            Diagnostic {
                object: None,
                code: read_diagnostic_import_code(&diagnostic.code),
                message: format!(
                    "source read reported {} at {}{}: {}",
                    diagnostic.code, diagnostic.stage, section, diagnostic.message
                ),
            }
        })
        .collect();
    if diagnostics.is_empty() && stats.recovered_errors > 0 {
        diagnostics.push(Diagnostic {
            object: None,
            code: "import.read_recovered".into(),
            message: format!(
                "source reader recovered from {} error(s); the decoded drawing may be incomplete",
                stats.recovered_errors
            ),
        });
    }
    diagnostics
}

fn read_diagnostic_import_code(code: &str) -> String {
    let normalized: String = code
        .chars()
        .map(|character| {
            if character.is_ascii_alphanumeric() || character == '_' {
                character.to_ascii_lowercase()
            } else {
                '_'
            }
        })
        .collect();
    if normalized.is_empty() || normalized.chars().all(|character| character == '_') {
        "import.read_recovered".into()
    } else {
        format!("import.read_{normalized}")
    }
}

/// The cancellation predicate for callers that never cancel.
///
/// Lets [`ImporterBuilder`] be constructed directly in tests without an
/// `Option` at each poll site.
pub(crate) static NEVER_CANCELLED: fn() -> bool = || false;

/// The acadrust-backed importer.
#[derive(Default)]
pub struct AcadrustImporter {
    pub proxy_limits: DecodeLimits,
}

impl AcadrustImporter {
    pub fn new() -> Self {
        Self::default()
    }
}

impl Importer for AcadrustImporter {
    fn import(
        &self,
        request: &ImportRequest,
        cancelled: &dyn Fn() -> bool,
    ) -> CadResult<ImportedDrawing> {
        self.import_with_progress(request, cancelled, &NoopProgress)
    }

    fn import_with_progress(
        &self,
        request: &ImportRequest,
        cancelled: &dyn Fn() -> bool,
        progress: &dyn ImportProgressSink,
    ) -> CadResult<ImportedDrawing> {
        if cancelled() {
            return Err(CadError::Cancelled);
        }
        if request.bytes.len() > request.limits.max_file_bytes {
            return Err(CadError::InvalidInput(format!(
                "file is {} bytes, over the {} byte import limit",
                request.bytes.len(),
                request.limits.max_file_bytes
            )));
        }
        let dwg = looks_like_dwg(&request.bytes);
        let dxf = request.bytes.starts_with(b"AutoCAD Binary DXF\r\n\x1a\0") || {
            let prefix = String::from_utf8_lossy(&request.bytes[..request.bytes.len().min(4096)]);
            let mut lines = prefix.lines().map(str::trim);
            matches!((lines.next(), lines.next()), (Some("0"), Some("SECTION")))
        };
        if !dwg && !dxf {
            return Err(CadError::CorruptData(
                "input is neither a DWG signature nor an ASCII/binary DXF section stream; \
                 this adapter reads DWG/DXF only (Wavefront OBJ, STL, PLY, OFF, STEP and IFC \
                 are routed by the shared import dispatcher)"
                    .into(),
            ));
        }
        let started = Instant::now();
        let identity = compute_identity(&request.bytes);

        // Read start: the byte count is real (it is the request itself).
        progress.report(ImportProgress {
            phase: ImportPhase::Reading,
            entities_done: 0,
            entities_total: None,
            bytes: Some(request.bytes.len() as u64),
            message: None,
        });

        let outcome = if dwg {
            let mut reader = DwgReader::from_stream(Cursor::new(request.bytes.to_vec()));
            // acadrust 0.6.8 exposes read resource limits on `DwgReadOptions`
            // (`max_mesh_faces`, `max_mesh_face_indices`, `max_decompressed_bytes`).
            // They are threaded through `ImportLimits` here; a `None` limit keeps
            // acadrust's own behaviour, so the defaults stay unchanged.
            reader.options = dwg_read_options(&request.limits);
            reader.read_with_stats()
        } else {
            // DXF defaults to strict reading: malformed records must not become empty success.
            DxfReader::from_reader(Cursor::new(request.bytes.to_vec()))
                .and_then(|reader| reader.read_with_stats())
        }
        .map_err(|e| CadError::CorruptData(format!("drawing read failed: {e}")))?;
        if cancelled() {
            return Err(CadError::Cancelled);
        }
        // A failsafe read that never reached the end of the stream is a
        // truncated/corrupt file. Return it as `CorruptData` rather than
        // publishing an empty drawing that merely *looks* successful (the
        // completeness report still carries the detail for direct builder use).
        if !outcome.stats.stream_completed {
            return Err(CadError::CorruptData(
                "drawing stream did not complete; file is truncated or corrupt".into(),
            ));
        }
        // A recovered read error such as `handles-damaged` is not a clean
        // success. When the reader decoded nothing usable, fail the import by
        // name instead of publishing an empty drawing that merely looks whole.
        if outcome.stats.recovered() && !outcome.stats.has_usable_drawing_data() {
            let codes: Vec<&str> = outcome
                .stats
                .diagnostics
                .iter()
                .map(|diagnostic| diagnostic.code.as_str())
                .collect();
            let detail = if codes.is_empty() {
                format!(
                    "{} recovered reader error(s)",
                    outcome.stats.recovered_errors
                )
            } else {
                codes.join(", ")
            };
            return Err(CadError::CorruptData(format!(
                "drawing read recovered from reader errors ({detail}) but decoded no usable \
                 drawing data"
            )));
        }
        // A recovered read that still produced usable data keeps going, but
        // the report carries the source reader's diagnostics verbatim.
        let recovered_diagnostics = recovered_read_diagnostics(&outcome.stats);

        // Read end: the document is parsed, so the total entity count is known.
        let entities_total = outcome.document.model_space_entities().count()
            + outcome
                .document
                .block_records
                .iter()
                .filter(|b| !is_space_block_name(&b.name))
                .map(|b| outcome.document.entities_in_block(&b.name).count())
                .sum::<usize>()
            + outcome
                .document
                .block_records
                .iter()
                .filter(|b| is_paper_space_name(&b.name))
                .map(|b| outcome.document.entities_in_block(&b.name).count())
                .sum::<usize>();
        progress.report(ImportProgress {
            phase: ImportPhase::Parsing,
            entities_done: 0,
            entities_total: Some(entities_total),
            bytes: Some(request.bytes.len() as u64),
            message: None,
        });

        let vendor::VendorExtraction {
            records: vendor_records,
            skipped: vendor_skipped,
            truncated: vendor_truncated,
        } = vendor::extract_vendor_records(&outcome.document);
        let builder = ImporterBuilder::new(request, &outcome.document, outcome.stats, identity)
            .with_progress(cancelled, progress);
        builder.run().map(move |mut drawing| {
            drawing.report.parse_ms = Some(started.elapsed().as_secs_f64() * 1000.0);
            drawing.vendor_records = vendor_records;
            if vendor_skipped > 0 || vendor_truncated {
                drawing.report.diagnostics.push(Diagnostic {
                    object: None,
                    code: "vendor.record_skipped".to_string(),
                    message: format!(
                        "{vendor_skipped} vendor record(s) skipped (truncated={vendor_truncated})"
                    ),
                });
            }
            for diagnostic in recovered_diagnostics {
                drawing.report.completeness = drawing
                    .report
                    .completeness
                    .clone()
                    .combine(Completeness::Partial(vec![diagnostic.message.clone()]));
                drawing.report.diagnostics.push(diagnostic);
            }
            drawing
        })
    }
}

struct ImporterBuilder<'a> {
    request: &'a ImportRequest,
    acad: &'a acadrust::CadDocument,
    stats: ReadStats,
    identity: DocumentIdentity,
    /// Polled at every phase/batch boundary; a true result aborts with
    /// [`CadError::Cancelled`] without finishing the database.
    cancelled: &'a dyn Fn() -> bool,
    progress: &'a dyn ImportProgressSink,
    builder: DrawingDatabaseBuilder,
    diagnostics: Vec<Diagnostic>,
    capabilities: HashMap<String, EntityCapability>,
    layer_ids: HashMap<String, LayerId>,
    /// Root linetype name of each layer (`Layer.line_type`), used only to report
    /// the import-time "layer names a linetype this table does not define"
    /// diagnostic. The value itself is **not** flattened onto entities: a
    /// `ByLayer` entity keeps the symbol and the representation resolves the
    /// owning layer's name against the linetype table at draw time.
    layer_linetypes: HashMap<LayerId, String>,
    /// Linetype name (lower-cased) -> resolved dash pattern, from the drawing's
    /// `LineType` table. Nothing is fabricated; unknown names are reported.
    linetype_patterns: HashMap<String, LinetypePattern>,
    /// Linetype name -> table identity, so named entries are recorded in the
    /// database even when no entity references them.
    linetype_ids: HashMap<String, LinetypeId>,
    /// Source linetype handle value -> name, so an entity that carries only a
    /// handle (R13/R14 with no resolvable table name) can still be resolved.
    linetype_names_by_handle: HashMap<u64, String>,
    /// `true` when a source linetype carried shape/text glyphs that this build
    /// cannot draw; surfaces as a `Partial` reason.
    complex_linetypes: BTreeSet<String>,
    style_ids: HashMap<String, StyleId>,
    /// Lower-cased style name -> primary font file name.
    style_fonts: HashMap<String, String>,
    /// DXF STYLE-table XDATA font hints (`1000`), used only as the last fallback
    /// after acadrust's typed `true_type_font` and `font_file`. Empty for
    /// DWG/non-DXF inputs.
    dxf_style_fonts: HashMap<String, String>,
    /// Source scale handle value -> name, for resolving an annotative entity's
    /// per-scale context leaves (`ACDB_ANNOTATIONSCALES` list).
    scale_names: ScaleNames,
    /// Reasons already pushed as import diagnostics, so a per-entity loss is
    /// reported once per import rather than once per entity (ADR 0019 decision H
    /// uses it for the four MTEXT reasons).
    reported_reasons: BTreeSet<String>,
    block_ids: HashMap<String, BlockId>,
    /// Block name -> the block's insertion base point. An INSERT maps the
    /// block's base point onto its insertion point, so expansion subtracts it
    /// (`world = insert * (local - base)`, audit B31).
    block_base_points: HashMap<String, Point3>,
    /// Per block: source handle value -> imported entity id, and -> actual
    /// visible flag. Used to map a visibility parameter's handles, including
    /// the evaluated-anonymous-block path resolved per INSERT.
    block_member_ids: HashMap<BlockId, BTreeMap<u64, EntityId>>,
    block_member_visible: HashMap<BlockId, BTreeMap<u64, bool>>,
    /// Blocks whose read-only dynamic-block parameters were already projected
    /// and attached (either directly from the block record or through an
    /// evaluated INSERT representation), so repeated INSERTs do not re-record
    /// the same descriptor or duplicate its diagnostics.
    dynamic_parameter_blocks: BTreeSet<BlockId>,
    layout_ids: HashMap<String, LayoutId>,
    next_entity: u128,
    next_object: u128,
    /// Monotonic ordering key for imported `ATTDEF` definitions (ADR-0055
    /// `AttributeDefinition::order`). It preserves the source order within each
    /// block; it is never an identity (the tag is).
    next_attribute_order: u32,
    entity_total: usize,
    dropped: usize,
    proxy: ProxyPlayer,
    model_layout: LayoutId,
    /// Per block: the display status of each child, with the referenced block
    /// when the child is an INSERT (so nesting can be resolved).
    block_members: HashMap<BlockId, Vec<BlockMember>>,
    /// Resolved render status of each block definition (weakest child).
    block_status: HashMap<BlockId, SupportStatus>,
    /// Weakest render status and offending types over model-space entities.
    model_render: SupportStatus,
    model_drawable: bool,
    model_render_types: BTreeSet<String>,
    /// Running model-space bounding box, used to clip RAY/XLINE construct lines
    /// (a fixed viewport has no per-view clip).
    model_bounds: Option<(Point3, Point3)>,
    /// Block names on the current dimension picture-block (`*D...`) expansion
    /// stack. A member DIMENSION that references a block already being expanded
    /// is refused by the guard in `dimension_semantics` rather than recursing
    /// without bound (review B3).
    dimension_picture_stack: Vec<String>,
    /// XREF block records detected in [`ImporterBuilder::read_blocks`], keyed
    /// by their host block id. Kept beside the table rows so expansion and
    /// status resolution never have to guess from a name.
    xref_blocks: HashMap<BlockId, XrefBlock>,
    /// Terminal or in-flight status of every xref block. A non-`Loaded` entry
    /// seeds [`ImporterBuilder::resolve_block_status`] so a missing reference
    /// can never settle as `Verified`.
    xref_block_status: HashMap<BlockId, ExternalReferenceStatus>,
    /// Every inserted entity that references a block definition, recorded at
    /// push/splice time so the post-resolution pass can re-evaluate the final
    /// block-status fixpoint (including display-tree INSERTs).
    insert_chains: Vec<InsertChain>,
    /// Non-loaded xref cause keyed by the block that owns it: host xref blocks
    /// and the spliced blocks of a nested reference. Used to name the real
    /// reference in `import.xref_insert_missing` instead of guessing.
    xref_causes: HashMap<BlockId, XrefCause>,
    /// Xref blocks whose status is only a `Missing` placeholder until
    /// [`ImporterBuilder::resolve_xrefs`] runs. Expansion treats them as known
    /// blocks (not as a missing reference) so a successfully loaded reference is
    /// not reported as missing before it is attached.
    xref_pending: BTreeSet<BlockId>,
    /// Xref blocks whose provenance row was already inserted, keyed by
    /// [`BlockId`] (not by name: a nested namespaced name may legitimately
    /// collide with a host name). The builder accepts an external reference
    /// exactly once; an unresolved xref inserts its terminal row when
    /// resolution finishes.
    xref_recorded: BTreeSet<BlockId>,
    /// Next unused host block id. Initialised after [`ImporterBuilder::read_blocks`]
    /// and shared by every spliced xref so a referenced id is never reused.
    next_block: u128,
    /// Next unused host layer id for spliced xref layers. Initialised after
    /// [`ImporterBuilder::read_layers`].
    next_layer: u128,
    /// Host layer target name -> layer id for xref-dependent rows, including
    /// rows the host drawing already declared. A later splice reuses the row
    /// instead of duplicating it: with `VISRETAIN` true it keeps the host
    /// override, with `VISRETAIN` false it replaces the row's attributes from
    /// the referenced layer while keeping the id.
    xref_layer_names: HashMap<String, LayerId>,
    /// Source entity handle -> imported entity id.
    ///
    /// Used by the `OBJECTS`-section group reader: `AcDbGroup` names entities by
    /// their source handles, so the group table is resolved only after every
    /// entity has an id. Block-member handles are included (a source group may
    /// name one), and a handle that was not imported is reported rather than
    /// silently dropped from the group.
    entity_by_handle: HashMap<u64, EntityId>,
    /// Content viewports read from a paper block, awaiting the entity walk:
    /// `(layout, viewport index, source AcDbViewport handle)`. The layout row
    /// exists before entities, so the 1:1 frame link is filled afterwards from
    /// `entity_by_handle` (which is empty while `read_layouts` runs).
    viewport_source_handles: Vec<(LayoutId, usize, u64)>,
    /// HATCH boundary associations read from the source record (`71`/`97`/`330`),
    /// awaiting the post-pass that resolves each boundary handle to an imported
    /// `EntityId`: `(source hatch handle, [(loop index, boundary handles)])`.
    #[allow(clippy::type_complexity)]
    hatch_assoc_pending: Vec<(u64, Vec<(usize, Vec<u64>)>)>,
    /// Materialised member ids of each host block, used when an xref block's
    /// definition is replaced with the merged member list.
    block_entities: HashMap<BlockId, Vec<EntityId>>,
    /// Field objects attached to text/table hosts. The cached display text is
    /// kept as static text; no field model or evaluation is created.
    field_index: fields_static::FieldIndex,
    /// Aggregated field accounting, emitted once per import in `run`.
    field_tally: fields_static::FieldStaticTally,
    /// Field rows awaiting the imported entity id of their source handle.
    ///
    /// Filled while `convert` inspects a TEXT/MTEXT/ATTDEF/ATTRIB host and
    /// drained in `push_entity` once the local `EntityId` is allocated.
    pending_field_rows: HashMap<u64, PendingInstalledFieldRow>,
    /// Field rows awaiting the imported TABLE entity id, keyed by the source
    /// table handle. Each row already carries its cell host location
    /// (0-based row/column); `push_entity` fills in the entity id.
    pending_cell_field_rows: HashMap<u64, Vec<PendingInstalledFieldRow>>,
    /// Field rows carrying pending `%<\_ObjIdx N>%` references whose target
    /// entity ids are resolved once every source handle has an imported id
    /// (`flush_field_rows` after `read_entities`).
    deferred_field_rows: Vec<PendingInstalledFieldRow>,
    /// Named `import.field_object_ref_unsupported` reasons gathered while
    /// modeling and resolving field object references; emitted once in `run`.
    field_object_ref_issues: Vec<String>,
}

/// One modeled field row plus its pending `%<\_ObjIdx N>%` references, waiting
/// for its host entity id and (for an object reference) its target entity id.
pub(crate) type PendingInstalledFieldRow = (
    cad_domain::FieldRow,
    crate::field_eval::PendingFieldObjectRefs,
);

/// Source facts of one external-reference block.
///
/// Kept beside the imported table row so status resolution and INSERT expansion
/// can answer without re-reading the acadrust document.
#[derive(Debug, Clone)]
struct XrefBlock {
    /// Block table name (the external-reference map key).
    name: String,
    /// Path exactly as the source declared it, before any trimming/folding.
    raw_path: String,
    /// Source marked this attachment as an overlay (as opposed to attach).
    overlay: bool,
    /// Source marked the attachment as currently unloaded.
    unloaded: bool,
}

/// A block child classified for display, before nesting is resolved.
#[derive(Debug, Clone)]
struct BlockMember {
    render: SupportStatus,
    /// Block definitions referenced by this child (one per array cell), so
    /// nesting resolves through MINSERT arrays too.
    insert_blocks: Vec<BlockId>,
}

/// One inserted entity that reaches block definitions (directly, through an
/// array, or through a display tree such as a dimension picture block).
///
/// Recorded so [`ImporterBuilder::reclassify_xref_inserts`] can apply the
/// **final** block-status fixpoint to the report/capabilities; entity
/// classification runs before xref resolution and therefore cannot see it.
#[derive(Debug, Clone)]
struct InsertChain {
    object: ObjectId,
    class_name: String,
    space: SpaceId,
    insert_blocks: Vec<BlockId>,
}

/// A non-loaded external reference reachable through a block.
#[derive(Debug, Clone)]
struct XrefCause {
    name: String,
    path: String,
    status: ExternalReferenceStatus,
}
