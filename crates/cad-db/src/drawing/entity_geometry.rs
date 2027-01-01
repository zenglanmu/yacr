pub(crate) use bounds::BoundsCache;

/// Which geometry rule an entity batch of a drawing write is checked under.
///
/// The two write kinds are not the same question:
///
/// * [`EntityGeometryCheck::NewWrite`] — a command, a transaction commit or any
///   direct `apply_drawing_changes*` call. The stored geometry must be drawable
///   and measurable, so `validate_geometry` runs and a degenerate row
///   (zero-length line, empty polyline, zero radius, …) is refused.
/// * [`EntityGeometryCheck::RestoreStored`] — history replay (undo/redo of a
///   recorded patch). The batch reinstalls rows **this database already held**,
///   so their geometry is written back byte-for-byte. The importer is
///   deliberately permissive (it records whatever the file holds and reports
///   completeness), so a real drawing can contain geometry the write validator
///   rejects — an imported zero-length line inside a block definition or a paper
///   layout is the real-machine case. Re-validating it would make the database
///   refuse to restore its own previous state, breaking the whole undo step for
///   that drawing. That is why this mode exists.
///
/// Referential integrity is **not** relaxed by the replay mode: layer, block and
/// layout existence (widened by the ids the same batch stages), the `SpaceId`
/// shape, an `INSERT`'s block target, the entity identity relationship, the
/// display-state rules, the block member-list invariant, the layer/layout/style/
/// linetype batch rules and the layer-lock rule all still run.
///
/// The type is crate-private and is selected only by the history-replay entry
/// points (`DrawingDatabase::replay_drawing_changes_with_blocks_display_layers_layouts_styles_and_linetypes`
/// and the xref-aware `replay_drawing_changes_with_blocks_display_layers_and_xrefs`),
/// so no command can reach the relaxed rule and `validate_geometry` itself stays
/// unchanged. See `drawing::block_edit` for the phase-level contract.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum EntityGeometryCheck {
    /// A new or edited row: geometry must survive `crate::validate_geometry`.
    NewWrite,
    /// A row read back out of this database: geometry is restored verbatim.
    RestoreStored,
}

/// The authoritative, read-only-after-import drawing database.
#[derive(Debug, Clone)]
pub struct DrawingDatabase {
    pub(crate) id: DatabaseId,
    pub(crate) revision: Revision,
    /// Process-global construction nonce, assigned once in
    /// [`crate::DrawingDatabaseBuilder::new`] from a monotonic `AtomicU64`.
    ///
    /// It is the "is this the same drawing instance?" half of
    /// [`Self::scene_identity`]: a host may reuse a [`DatabaseId`] for a
    /// different drawing, and this nonce — unlike model-space bounds — changes
    /// on construction, never on a geometry edit, so the identity stays O(1).
    ///
    /// Deliberately not named `generation`: that word already means the
    /// xref/import generation (`cad-connector-acadrust`), the session tool
    /// generation and the render device generation.
    ///
    /// Preserved by `Clone`: a clone is the same drawing.
    pub(crate) construction_nonce: u64,
    pub(crate) entities: BTreeMap<EntityId, DbEntity>,
    pub(crate) layers: BTreeMap<LayerId, Layer>,
    pub(crate) blocks: BTreeMap<BlockId, BlockDefinition>,
    /// Import-time name/base-point pair per named block, kept beside
    /// [`Self::blocks`] so [`BlockDefinition`] itself stays the two-field row.
    /// Absent entries mean "unnamed / metadata unknown", never a zero base.
    pub(crate) block_metadata: BTreeMap<BlockId, BlockMetadata>,
    /// Name registrations in registration order, used by
    /// [`Self::block_by_name`] to resolve exact-first then
    /// case-insensitively while still returning the **last** registered
    /// duplicate. Empty names are never registered.
    pub(crate) block_name_order: Vec<(String, BlockId)>,
    /// DWG object handle of each imported block definition, when the source
    /// exposed one. Vendor derived representations reference block definitions
    /// by their **source handle** (the plugin has no table name), so this map
    /// is the only bridge from a vendor primitive back to a `BlockId`.
    /// Hand-built databases leave it empty; no zero handle is ever invented.
    pub(crate) block_source_handles: BTreeMap<u64, BlockId>,
    /// Read-only dynamic-block parameter descriptors per block, kept beside
    /// [`Self::blocks`] for the same reason as `block_metadata`: adding the
    /// optional list never ripples through the many `BlockDefinition` literals.
    ///
    /// Absent entries mean "no projected parameters" (ordinary blocks and
    /// visibility-only dynamic blocks). Values never drive geometry, selection
    /// or actions; the database exposes no setter for these properties.
    pub(crate) block_dynamic_parameters: BTreeMap<BlockId, Vec<DynamicBlockParameter>>,
    /// Read-only dynamic-block parameter values of one **INSERT instance**,
    /// kept beside [`Self::entities`] so the element row stays unchanged.
    ///
    /// Projected at import time from the source's saved evaluation cache for
    /// that reference (`acadrust` `dynamic_block_properties(definition,
    /// Some(insert))`): a reference without an override carries the definition
    /// value, one with an override carries its own saved value. Absent entries
    /// mean "ordinary block, or no scalar dynamic property was available".
    /// Values never drive geometry, selection or actions; the database exposes
    /// no setter for these properties beyond the import/load builder.
    pub(crate) entity_dynamic_parameters: BTreeMap<EntityId, Vec<DynamicBlockParameter>>,
    /// Retained true semantics of an `XLINE` / `RAY` entity, keyed by entity id.
    ///
    /// The entity row's geometry is still the finite clipped
    /// [`cad_domain::SemanticGeometry::Line`] that display/pick/measure read;
    /// this side record keeps the source `base` point, unit `direction` and the
    /// `ray` flag so `.ymodel` (minor 132) and DXF/DWG round-trips no longer
    /// lose the infinite-line definition. Absent entries mean "no construct
    /// record" (ordinary entities, old archives, and constructs created before
    /// this format tier); such a row exports as a finite `LINE` with a named
    /// diagnostic. Kept beside [`Self::entities`] so [`DbEntity`] stays the
    /// geometry row and adding the record never ripples through entity
    /// literals.
    pub(crate) entity_construct_lines: BTreeMap<EntityId, ConstructLine>,
    /// Entities the **source file itself** baked as hidden
    /// (`EntityCommon::invisible`), across top-level model/paper space entities
    /// **and** block members.
    ///
    /// This is the authoritative imported display state, not a guess. It is the
    /// only honest answer for a top-level entity flagged invisible, and for an
    /// evaluated/anonymous dynamic block whose visibility parameter could not be
    /// resolved (the unused states' geometry is really present and really flagged
    /// invisible, so drawing it stacks hidden geometry on the visible members).
    ///
    /// [`DrawingDatabase::block_member_visible`] applies the one priority rule:
    /// a block member governed by a **resolved** dynamic-visibility active state
    /// follows that state set (so state switching keeps working); every other
    /// case is hidden here. [`DrawingDatabase::entity_hidden`] exposes the
    /// top-level answer to display/plot callers.
    ///
    /// Kept beside [`Self::entities`] rather than inside `DbEntity` so the row
    /// stays the imported entity and switching never rewrites geometry. Empty for
    /// hand-built databases.
    pub(crate) hidden_entities: BTreeSet<EntityId>,
    /// Transient per-command `HPGAPTOL` hatch gap tolerance mirrored from the
    /// session by the app layer (default `0.0`).
    ///
    /// It is command input, not document state: never serialized, not part of
    /// identity/revision, and cloned with the database so an app candidate batch
    /// carries it into the shared write path. The dependent HATCH rebuild hook
    /// (`drawing::hatch_rebind`) uses it to bridge free endpoints of associated
    /// `LINE`/`ARC` chains within this tolerance; `0.0` keeps the pre-`HPGAPTOL`
    /// no-bridge behaviour byte for byte.
    pub(crate) hatch_gap_tolerance: f64,
    pub(crate) layouts: BTreeMap<LayoutId, Layout>,
    pub(crate) styles: BTreeMap<StyleId, Style>,
    /// The text-style fields stored beside a `DB.STYLE` row (font tokens, fixed
    /// height, width factor, oblique angle, generation flags, annotative and
    /// orientation).
    ///
    /// Kept beside [`Self::styles`] rather than inside [`Style`], like
    /// [`Self::layer_attributes`] beside [`Self::layers`], so the row stays the
    /// three fields every existing consumer reads and adding these fields never
    /// ripples into the many `Style { .. }` literals across the workspace. Absent entries resolve to [`StyleAttributes::default`] (no font
    /// token, unfixed height, unit width, upright, all flags off), which is also
    /// what an archive written before the fields existed decodes to.
    pub(crate) style_attributes: BTreeMap<StyleId, StyleAttributes>,
    /// Named linetype table entries (spec §3.2). Empty for hand-built
    /// databases; the importer fills it from the source drawing.
    pub(crate) linetypes: BTreeMap<LinetypeId, LineType>,
    /// Drawing-global linetype scale (`$LTSCALE`). `1.0` is the DWG default and
    /// the value used when a database was not built by the importer.
    pub(crate) linetype_scale: f64,
    /// Drawing-global maximum active layout viewports (`$MAXACTVP`), stored in
    /// the drawing header. `64` is the documented initial value and the value a
    /// database not built by the importer gets.
    pub(crate) max_act_viewports: u16,
    /// Drawing-global POINT display mode (`$PDMODE`), exactly as the source
    /// declared it. `0` (a dot) is the DWG default and the value a database that
    /// was not built by the importer gets.
    ///
    /// Stored **raw**: the display layer interprets the value — including the
    /// marker shapes this project cannot express — and reports them, so the db
    /// never invents a marker shape and never silently rewrites the header.
    pub(crate) point_display_mode: i16,
    /// Drawing-global POINT display size (`$PDSIZE`), exactly as the source
    /// declared it. `0.0` — the DWG default — means "relative to the viewport"
    /// (see `cad_app::render_scene::point_marker_overlay`); `> 0` is an absolute
    /// world size and `< 0` a percentage of the viewport height.
    ///
    /// Stored **raw** (a non-finite or absurd value is kept as read): the
    /// display layer owns the single sanitisation rule, so the db does not keep a
    /// second copy of it and a corrupt header stays observable.
    pub(crate) point_display_size: f64,
    /// Plot configuration per paper-space layout. Absent entries are resolved
    /// to an explicit default page by [`DrawingDatabase::plot_settings_for`].
    pub(crate) plot_settings: BTreeMap<LayoutId, PlotSettingsRecord>,
    /// Document-level current plot style (`$CEPSNTYPE` / `$CEPSNID`) and
    /// `$PSTYLEMODE`, saved in the header (`document.json` →
    /// `variables.plot_style`).
    ///
    /// A plain import/export seed: the importer stores the resolved style name
    /// (or ByLayer/ByBlock) and the exporter writes the header selection back.
    /// Default (color-dependent, ByLayer) writes no key, so an ordinary
    /// document keeps its lower minor and byte-identical header.
    pub(crate) plot_style: DocumentPlotStyle,
    /// Per-entity display attributes the importer resolved from the source
    /// (transparency, geometry source). Absent entries resolve to
    /// [`EntityRenderAttributes::default`] (ByLayer opacity/colour/lineweight,
    /// continuous linetype, analytic geometry), so older/hand-built databases
    /// stay valid.
    pub(crate) render_attributes: BTreeMap<EntityId, EntityRenderAttributes>,
    /// Per-layer attributes the importer resolved from the source (flags,
    /// colour, linetype, lineweight, plottable, opacity, plot style).
    ///
    /// Kept beside [`Self::layers`] rather than inside `Layer` so the row stays
    /// the three fields every existing consumer reads. Absent entries resolve to
    /// [`LayerAttributes::default`] (on, thawed, unlocked, plottable, ACI 7
    /// white, `Continuous`, ByLayer weight, opaque), so older and hand-built
    /// databases stay valid without a migration.
    pub(crate) layer_attributes: BTreeMap<LayerId, LayerAttributes>,
    /// Named annotation scales from the drawing's `ACAD_SCALELIST`. Empty for
    /// hand-built databases; the importer fills it from the source drawing. After
    /// import the `SCALELISTEDIT` writes are the only writer (see
    /// [`scale_edit`]).
    pub(crate) scales: BTreeMap<ScaleId, Scale>,
    /// Model-space insertion base point (`$INSBASE`), or `None` when this
    /// database carries no value.
    ///
    /// `None` is the honest state for a blank document (or one whose value was
    /// never stored): a fabricated `(0,0,0)` would be indistinguishable from a
    /// real origin base. The DXF/DWG importer seeds the source header's value
    /// ([`crate::DrawingDatabaseBuilder::set_insertion_base`]); post-import writes go
    /// through [`DrawingDatabase::set_insertion_base`], and the exporter writes
    /// the stored value from here.
    pub(crate) insertion_base: Option<Point3>,
    /// Model-space limits minimum corner (`$LIMMIN`), or `None` when unset.
    ///
    /// Independent from [`Self::limits_max`] because DXF models the two corners
    /// as separate header variables; [`DrawingDatabase::model_limits`] only
    /// returns a rectangle when both are stored.
    pub(crate) limits_min: Option<[f64; 2]>,
    /// Model-space limits maximum corner (`$LIMMAX`), or `None` when unset.
    pub(crate) limits_max: Option<[f64; 2]>,
    /// DIMSTYLE table entries (ADR 0017 B.1). Always contains a `Standard`
    /// (the pinned metric default for a hand-built database, or the source
    /// `Standard` when one was imported). Read-only after import: P5b provides
    /// no style-edit command (ADR 0017 B.3).
    pub(crate) dim_styles: BTreeMap<DimStyleId, DimStyle>,
    /// Name index over [`Self::dim_styles`] so a style resolves by name without
    /// scanning the table.
    pub(crate) dim_style_ids_by_name: BTreeMap<String, DimStyleId>,
    /// MLEADERSTYLE table entries (ADR 0019 decision D, P7c). Always contains a
    /// `Standard` (the pinned constant row for a hand-built database, or the
    /// source `Standard` when one was imported). Read-only after import: there is
    /// no style-edit command.
    pub(crate) mleader_styles: BTreeMap<MLeaderStyleId, MLeaderStyle>,
    /// Name index over [`Self::mleader_styles`] so a style resolves by name
    /// without scanning the table.
    pub(crate) mleader_style_ids_by_name: BTreeMap<String, MLeaderStyleId>,
    /// Drawing-global active annotation scale (`CANNOSCALE`), when set.
    pub(crate) active_annotation_scale: Option<ActiveAnnotationScale>,
    /// Document-level summary metadata (`DWGPROPS`): title/author/subject/
    /// keywords/comments plus custom properties. Empty for every document that
    /// stores none; written by [`DrawingDatabase::set_document_metadata`].
    pub(crate) document_metadata: DocumentMetadata,
    /// Document-level `UNITS` display settings that are not part of
    /// [`cad_domain::UnitContext`]: length format, angular format/precision and
    /// the base-angle/clockwise direction. Defaults for every document that never
    /// edited them; written by [`DrawingDatabase::set_units_display`].
    pub(crate) units_display: UnitsDisplay,
    /// Document-level `LAYERPMODE` gate: whether layer-setting changes record
    /// `LAYERP` snapshots. `true` is AutoCAD's default and the value every
    /// pre-`LAYERPMODE` document decodes to; written by
    /// [`DrawingDatabase::set_layer_pmode`] and serialized only when `false`
    /// (`document.json` → `variables.layer_pmode`).
    pub(crate) layer_pmode: bool,
    /// Persisted create/update instants (`TIME`/`EDITTIME` sources). Default
    /// (`None`/`None`) for a document that never stored one; the save path
    /// stamps it without raising a revision.
    pub(crate) document_times: DocumentTimes,
    /// File-level drawing settings saved in the header
    /// (`document.json` → `variables.file_settings`): `SNAPUNIT`, `GRID`,
    /// `SNAP`, `ORTHO`, `TEXTSIZE`, `WIPEOUTFRAME`, `CVPORT`, `ELEV`,
    /// `CECOLOR`, `CELTYPE`, `CELWEIGHT`, `CETRANSPARENCY` and `TEXTSTYLE`.
    ///
    /// Archive/import seed only, like [`Self::embed_resources`]: the session
    /// owns the values during a live session and `SnapshotInput::build`
    /// overrides the header from it; an open restores the session from here.
    /// Defaults for an old archive, which writes no key at all.
    pub(crate) file_settings: DocumentFileSettings,
    /// Named UCS rows saved in the header (`document.json` →
    /// `variables.named_ucs`), in definition order. Empty for a document that
    /// never saved one.
    pub(crate) named_ucs: Vec<NamedUcsEntry>,
    /// `MLSTYLE` table saved in the header (`document.json` →
    /// `variables.multiline_styles`): the named styles plus the current one.
    ///
    /// Archive/import seed only, like [`Self::file_settings`]: the session
    /// store owns the table during a live session and `SnapshotInput::build`
    /// overrides the header from it; an open restores the session from here.
    /// The default (`STANDARD` at spacing 1) is what an old archive decodes to
    /// and is never written.
    pub(crate) multiline_styles: DocumentMultilineStyles,
    /// Named layer states saved in the header (`document.json` →
    /// `variables.layer_states`), in save order.
    ///
    /// Archive/import seed only, like [`Self::file_settings`]: the session store
    /// owns the states during a live session and `SnapshotInput::build`
    /// overrides the header from it; an open restores the session from here.
    /// An empty store is what an old archive decodes to and is never written.
    pub(crate) layer_states: DocumentLayerStates,
    /// Named page setups saved in the header (`document.json` →
    /// `variables.page_setups`), in save order.
    ///
    /// Archive/import seed only, like [`Self::file_settings`]: the session
    /// store owns the library during a live session and `SnapshotInput::build`
    /// overrides the header from it; an open restores the session from here.
    /// An empty library is what an old archive decodes to and is never written.
    pub(crate) page_setups: DocumentPageSetups,
    /// The source drawing's declared text code page (`$DWGCODEPAGE` /
    /// `DOCUMENT.header.code_page`), exactly as the reader reported it.
    ///
    /// `None` means the source declared nothing (or an empty string): the text
    /// locale is then unknown and callers must not guess one. The db deliberately
    /// stores the raw code page, not a locale, so the platform layer owns the
    /// single mapping table.
    pub(crate) code_page: Option<String>,
    /// Next entity id to hand out. Monotonic and never reset when entities are
    /// deleted, so a deleted id is never reused (its `ObjectId` would otherwise
    /// alias a new object). Initialised by the builder from the largest existing
    /// entity/block-member id.
    pub(crate) next_entity_id: u128,
    /// Next block id to hand out. Monotonic like [`Self::next_entity_id`]: the
    /// builder initialises it from `max(existing block id) + 1`, and neither a
    /// delete nor a replay of a recorded id rewinds it, so a deleted block id is
    /// never reused.
    pub(crate) next_block_id: u128,
    /// Next layer id to hand out. Monotonic like [`Self::next_entity_id`]: it is
    /// initialised by the builder from `max(existing layer id) + 1` and never
    /// rewound by a delete, so a deleted layer id is never reused (a stale layer
    /// reference could otherwise alias a newly created layer).
    pub(crate) next_layer_id: u128,
    /// Next layout id to hand out. Monotonic like [`Self::next_entity_id`]: the
    /// builder initialises it from `max(existing layout id) + 1` (at least 1) and
    /// it is never rewound by a delete, so a deleted layout id is never reused
    /// and `LayoutId(0)` (the reserved synthetic model row) is never allocated.
    pub(crate) next_layout_id: u128,
    /// Next text-style id to hand out. Monotonic like the layer allocator:
    /// initialised by the builder from `max(existing) + 1`, bumped by every
    /// installed row (including an undo restore), never rewound by a delete.
    pub(crate) next_style_id: u128,
    /// Next dimension-style id to hand out (same monotonic rule).
    pub(crate) next_dim_style_id: u128,
    /// Next multileader-style id to hand out (same monotonic rule).
    pub(crate) next_mleader_style_id: u128,
    /// Next linetype id to hand out. Monotonic like the layer allocator: the
    /// builder initialises it from `max(stored) + 1` on the import path (which
    /// has no persisted counters) and from the document's own high-water mark on
    /// a load, it is bumped by every installed row (including an undo restore),
    /// and a delete never rewinds it. That is what makes create → delete →
    /// create hand out a fresh id instead of the deleted one (ADR-0037 D5).
    pub(crate) next_linetype_id: u128,
    /// Next annotation-scale id to hand out (same monotonic rule: initialised by
    /// the builder from `max(stored) + 1`, bumped by every create, never rewound).
    pub(crate) next_scale_id: u128,
    /// External-reference metadata/provenance, keyed by the xref block name.
    ///
    /// Import-only, like every other table: it is populated by
    /// [`crate::DrawingDatabaseBuilder::insert_external_reference`] and never
    /// mutated by a transaction after [`crate::DrawingDatabaseBuilder::finish`].
    /// Empty for hand-built databases and drawings without xrefs.
    pub(crate) external_references: BTreeMap<String, ExternalReference>,
    /// Document-owned base-colour texture bytes, keyed by the logical key a
    /// [`cad_domain::Mesh::texture`] names (ADR-0038 D2/D3).
    ///
    /// The bytes are **document state**, not a file reference: they are written
    /// into the `.ymodel` as `textures/<key>` entries, so saving, reopening or
    /// switching carriers never depends on a source image still existing. The key
    /// is a plain `String` because `cad-db` must not depend on `cad-resources`
    /// (the layering forbids that edge); its form is
    /// [`cad_domain::is_valid_texture_key`]'s contract, enforced by
    /// [`crate::DrawingDatabaseBuilder::insert_texture`].
    ///
    /// Populated by the builder only (import and document load); there is no
    /// post-import mutation path.
    pub(crate) textures: BTreeMap<String, Arc<[u8]>>,
    /// Document-bundled external resource bytes (fonts, xref sources and
    /// `IMAGE` rasters), keyed by `(kind, key)` (ADR-0040 D1/D5).
    ///
    /// Same contract as [`Self::textures`], one level up: the bytes are document
    /// state, written into the `.ymodel` as `resources/<kind>/<key>` entries, and
    /// the key form is [`cad_domain::is_valid_bundled_key`]'s, enforced by
    /// [`crate::DrawingDatabaseBuilder::insert_resource`]. The value type is
    /// `Arc<[u8]>` so one save shares buffers instead of copying megabytes.
    pub(crate) resources: BTreeMap<(BundledKind, String), Arc<[u8]>>,
    /// The logical name each bundled resource is referenced by (ADR-0040 D4):
    /// the spelling that appears in `Style.resource_keys`/`Text.font`, in
    /// `cad:Image.file`, or as an `ExternalReference.name`.
    ///
    /// Kept beside [`Self::resources`] rather than in the key so a rename of the
    /// logical reference cannot silently re-point the bytes: `(kind, name)` is
    /// unique, and the name is what `tables/resources.json` maps back to a key.
    pub(crate) resource_names: BTreeMap<(BundledKind, String), String>,
    /// The collection-time source path of each bundled resource, for diagnostics
    /// only (ADR-0040 D4: never used for runtime resolution).
    ///
    /// `Some(path)` records where the bytes came from, `None` means the writer
    /// knew no path. Absent keys are equivalent to `None`.
    pub(crate) resource_sources: BTreeMap<(BundledKind, String), Option<String>>,
    /// Whether this document embeds external resources in its own archive
    /// (ADR-0040 D3, one toggle).
    ///
    /// This is the **archive/import seed**, not the live user setting: the
    /// host's `Document` slot (`PersistenceState::header`) is the authority for
    /// a switch and overrides this value when it builds a snapshot. Defaults to
    /// `false` (opt-in) and is not written while `false`.
    pub(crate) embed_resources: bool,
    /// The interface domain this document names (ADR-0053 D2), or `None` for a
    /// document that has never named one.
    ///
    /// Archive/import seed only, exactly like [`Self::embed_resources`]; the
    /// host's `Document` slot is the live authority and overrides the header
    /// when it builds a snapshot. An absent value keeps older bytes and is
    /// resolved conservatively by [`Self::effective_application_domain`].
    pub(crate) application_domain: Option<ApplicationDomain>,
    /// Per-element BIM data (ADR-0042 D2), kept **beside** [`Self::entities`]
    /// exactly like [`Self::render_attributes`], so [`crate::DbEntity`] keeps
    /// its six fields and a non-BIM document pays nothing.
    ///
    /// An absent entry means "this element carries no BIM data", which is what
    /// the stored row says (the `bim` key is omitted). Written as the optional
    /// `bim` block of the element's shard row.
    pub(crate) bim_elements: BTreeMap<EntityId, BimElement>,
    /// Shared BIM definition rows (`tables/bim-definitions.json`, ADR-0042 D3).
    ///
    /// Empty for every document without BIM data; the writer then emits no
    /// table at all, which keeps such a document at its resources-derived minor.
    pub(crate) bim_definitions: BimDefinitions,
    /// BIM relation edges (`tables/bim-relations.json`, ADR-0042 D3 tail/D12).
    ///
    /// Empty for every document without edges; the writer then emits no table,
    /// so a BIM document without relations stays on the same minor tier as one
    /// with them only because `has_bim` already names that release (minor 7),
    /// not because this table is written unconditionally.
    pub(crate) bim_relations: BimRelations,
    /// Persisted entity groups (`tables/groups.json`), keyed by the table-local
    /// [`GroupSeq`].
    ///
    /// Empty for every document without groups; the writer then emits no table,
    /// so an ordinary drawing keeps the minor tier its other content earns.
    /// Unlike the former session-only store this is document data: it is saved,
    /// loaded, imported and exported, and every write goes through
    /// [`DrawingDatabase::apply_group_changes`] as one revision.
    pub(crate) groups: BTreeMap<GroupSeq, GroupRow>,
    /// Document parameter rows (`tables/parameters.json`, ADR-0043 D4).
    ///
    /// Empty for every document without parameters; the writer then emits no
    /// table, so a document without parametric data keeps the minor tier its
    /// resources/BIM content earns. Identity is the table-local
    /// [`cad_domain::param::ParamSeq`], never a `PersistentId` (D4/D12), so this
    /// table never moves a header counter.
    pub(crate) parameters: cad_domain::param::ParamTable,
    /// Named parameter configurations (`tables/configurations.json`,
    /// ADR-0043 P1). Empty for every document without configurations; the
    /// writer then emits no table and the document keeps its lower minor tier.
    ///
    /// The base [`Self::parameters`] table stays the authority: a configuration
    /// is a sparse overlay resolved at read time, never written back.
    pub(crate) param_configs: cad_domain::param::ParamConfigTable,
    /// The configuration currently applied to derivations, or `None`.
    ///
    /// **Runtime only**: like [`Self::param_diagnostics`], this is not a
    /// `DocumentSnapshot` field, so it is never saved. Selecting a configuration
    /// re-derives the bound geometry but does not change persisted data.
    pub(crate) active_configuration: Option<String>,
    /// Per-element slot bindings (ADR-0043 D3/D7), kept **beside**
    /// [`Self::entities`] exactly like [`Self::bim_elements`]: the entity row
    /// keeps its six fields and a document without bindings pays nothing.
    ///
    /// An absent entry means "this element has no `params` block". The bound
    /// geometry itself is the element's last successful evaluation (D7); no
    /// derived value is stored here.
    pub(crate) param_bindings: BTreeMap<EntityId, cad_domain::param::ParamBindings>,
    /// Load-time reconciliation diagnostics (ADR-0043 D7/D6).
    ///
    /// **Never persisted**: the snapshot builder names its fields explicitly, so
    /// this list cannot reach `DocumentSnapshot`. It describes what the last
    /// `from_snapshot` derivation found — `param.recomputed` when the stored
    /// geometry disagreed with the table and was replaced, `param.blocked` when a
    /// slot failed and the stored geometry was kept (D6 second tier).
    pub(crate) param_diagnostics: Vec<ParamDiagnostic>,
    /// Parametric feature definitions (`tables/features.json`, ADR-0043 P2).
    ///
    /// Empty for every document without features; the writer then emits no
    /// table. Each row is attached to an existing element (see
    /// [`crate::feature`] for the documented identity deviation).
    pub(crate) features: crate::feature::FeatureDefinitions,
    /// Self-authored in-context relations (`tables/relations.json`, ADR-0043
    /// P3). Empty for every document without them.
    pub(crate) relations: crate::relation::InContextRelations,
    /// Persisted named views (`tables/views.json`, minor 18). Empty for a
    /// document without saved views.
    pub(crate) named_views: cad_domain::NamedViewTable,
    /// Imported source views/sheets/viewports (`tables/source-views.json`,
    /// minor 58; derived 2D camera/work plane minor 59). Identity rows plus an
    /// optional derived camera for plan/section/drafting views.
    pub(crate) source_surfaces: cad_domain::SourceSurfaceTable,
    /// Document materials (`tables/materials.json`, minor 19). Empty for a
    /// document nobody painted.
    pub(crate) materials: cad_domain::material::MaterialDocument,
    /// Persisted scenes (`tables/scenes.json`, minor 20). Empty for a document
    /// without scenes.
    pub(crate) scenes: cad_domain::scene::SceneTable,
    /// Per-document display settings (`tables/display.json`, minor 22).
    pub(crate) display: cad_domain::display::DisplaySettings,
    /// The optional section plane (`tables/sections.json`, minor 32).
    pub(crate) section: Option<cad_domain::section::SectionPlane>,
    /// Document-level rebar cover settings (`tables/rebar-cover.json`, minor
    /// 102). `None` when the document has no cover row.
    pub(crate) rebar_cover: Option<RebarCover>,
    /// Document-level project phase settings (`tables/phases.json`, minor
    /// 103). `None` when the document has no phase record.
    pub(crate) phasing: Option<Phasing>,
    /// Document-level area color scheme (`tables/color-schemes.json`, minor
    /// 104). `None` when the document has no color scheme.
    pub(crate) color_scheme: Option<ColorScheme>,
    /// Document-level project worksets (`tables/worksets.json`, minor 105).
    /// `None` when the document has no workset record.
    pub(crate) worksets: Option<Worksets>,
    /// Document-level view templates (`tables/view-templates.json`, minor 106).
    /// `None` when the document has no view template table.
    pub(crate) view_templates: Option<ViewTemplates>,
    /// Document-level view filters (`tables/view-filters.json`, minor 108).
    /// `None` when the document has no view filter table.
    pub(crate) view_filters: Option<ViewFilters>,
    /// Document-level global parameters (`tables/global-parameters.json`,
    /// minor 109). `None` when the document has no global parameter table.
    pub(crate) global_parameters: Option<GlobalParameters>,
    /// Document-level keynote library (`tables/keynote-library.json`, minor
    /// 111). `None` when the document has no keynote library table.
    pub(crate) keynote_library: Option<KeynoteLibrary>,
    /// Document-level project information (`tables/project-info.json`, minor
    /// 114). `None` when the document has no project information record.
    pub(crate) project_info: Option<ProjectInfo>,
    /// Document-level georeference (`tables/georeference.json`, minor 117).
    /// `None` when the document holds no georeference.
    pub(crate) georeference: Option<GeoReference>,
    /// Document-level design options (`tables/design-options.json`, minor 107).
    /// `None` when the document has no design options record.
    pub(crate) design_options: Option<DesignOptions>,
    /// Persisted construction guides (`tables/guides.json`, minor 26). Empty for
    /// a document without guides.
    pub(crate) guides: cad_domain::guide::GuideTable,
    /// Dynamic text field hosts (`tables/fields.json`, minor 72), keyed by the
    /// hosting entity and the host location on it (the entity's own
    /// `TEXT`/`MTEXT`/`ATTDEF` text, a `TABLE` cell or an `INSERT` attribute
    /// value; the last two are minor 120; nested child fields of a field
    /// object are minor 125). Empty for a document without fields;
    /// the writer then emits no table and the document keeps its lower minor.
    pub(crate) fields: BTreeMap<(EntityId, cad_domain::FieldHostKind), cad_domain::FieldRow>,
    /// Cache of [`Self::bounds`] tagged with the [`Revision`] it was computed
    /// at. Interior mutability is required because `bounds` takes `&self` (the
    /// scene-preparation worker shares one `Arc<DrawingDatabase>` across
    /// threads), and the cache is shared by clones. Correctness is guaranteed by
    /// the revision tag, never by freshness of the shared cell: a cache entry is
    /// only served when its tag equals the current revision.
    pub(crate) bounds_cache: Arc<RwLock<BoundsCache>>,
}
