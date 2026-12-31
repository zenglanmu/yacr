#![allow(unused_imports, unused_macros)]
use super::*;

/// A named table whose rows are persisted as a table rather than as elements.
///
/// The set is deliberately closed: a new table must be added here (and to the
/// store's table dispatch) instead of being silently unpersisted.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum TableKind {
    /// Layer rows (including the attributes stored beside each row).
    Layers,
    /// Layout rows (paper-space definitions).
    Layouts,
    /// Text styles.
    Styles,
    /// Dimension styles.
    DimStyles,
    /// Multileader styles.
    MLeaderStyles,
    /// Linetype rows (the name cascade that touches layer/entity attributes is
    /// recorded as [`TableKind::Layers`] plus element shards on the same write).
    Linetypes,
    /// Named annotation scales.
    Scales,
    /// Page-setup records keyed by layout.
    PlotSettings,
    /// External-reference metadata.
    ExternalReferences,
    /// Block definition rows (name, member ids, base point, dynamic visibility,
    /// source handle and registration order).
    ///
    /// A table rather than definition-model elements in v1 (ADR-0037 D7 storage
    /// deviation); a block's member *entities* are still elements of its
    /// [`crate::ModelKey::Block`] model.
    Blocks,
    /// Import provenance rows (`tables/sources.json`, ADR-0037 D11).
    ///
    /// Host-owned document metadata, not database rows: the host writes one row
    /// per import and `DrawingDatabase::from_snapshot` ignores the table. It is
    /// listed here so a save can mark it dirty instead of rewriting it silently.
    Sources,
    /// Object-level compatibility report records (`tables/compat.json`, D11).
    ///
    /// Host-owned document metadata like [`TableKind::Sources`]: the report
    /// describes how the content was imported, not the content itself.
    Compat,
    /// The logical resource mapping (`tables/resources.json`, ADR-0040 D4):
    /// which `(kind, key)` archive entry is referenced by which logical name.
    ///
    /// Informational only: `cad-store-zip` does **not** read
    /// [`ChangeScope::tables`] — it rewrites `tables/resources.json` from
    /// `DocumentSnapshot::tables` on every save, because the table is small and
    /// the snapshot is the authority. Marking it dirty is bookkeeping for callers
    /// that need to know a mapping changed, not a raw-copy switch. The bytes
    /// themselves are `resources/<kind>/<key>` entries driven by the document's
    /// own resource table, not by this scope.
    Resources,
    /// Shared BIM definition rows (`tables/bim-definitions.json`, ADR-0042 D3):
    /// the `level`/`type`/`material` rows elements reference by composite id.
    ///
    /// Informational in the same sense as [`TableKind::Resources`]: the store
    /// re-encodes every table the snapshot holds, so marking this dirty is
    /// bookkeeping, not a raw-copy switch. Per-element BIM data is **not** here
    /// — it is the optional `bim` block of the element shard row, which keeps
    /// its raw-copy incrementality (ADR-0042 D2).
    BimDefinitions,
    /// BIM relation edges (`tables/bim-relations.json`, ADR-0042 D3 tail/D12):
    /// the many-to-many `aggregates`/`nests`/`contains`/`group`/`connects`/other
    /// edges, keyed by their own `(kind, parent, child)` triple.
    ///
    /// Informational like the definition table: the snapshot is the authority
    /// and the store re-encodes every present table. No `IdKind`, no header
    /// counter and no high-water mark backs these rows, so this variant never
    /// makes `document.json` stale.
    BimRelations,
    /// Document parameter rows (`tables/parameters.json`, ADR-0043 D4):
    /// the named typed expressions a document owns, keyed by their table-local
    /// `seq`.
    ///
    /// Informational like the other side tables: the snapshot is the authority
    /// and the store re-encodes every present table. No `IdKind` and no header
    /// counter backs these rows (D4/D12). Per-element slot bindings are **not**
    /// here — they are the optional `params` block of the element shard row,
    /// which keeps its raw-copy incrementality.
    Parameters,
    /// Named parameter configurations (`tables/configurations.json`, ADR-0043
    /// P1): sparse overrides and suppression sets over the base parameter table.
    ///
    /// Informational like the other side tables: the snapshot is the authority
    /// and the store re-encodes every present table. No `IdKind` and no header
    /// counter backs these rows; the active configuration is runtime state, not
    /// persisted.
    Configurations,
    /// Parametric feature definitions (`tables/features.json`, ADR-0043 P2):
    /// an ordered operation over input elements and parameter-bound slots.
    ///
    /// The table is the schema half of P2; the evaluator (solidcore) is not
    /// wired, so every operation is an explicit `rel.not_implemented` refusal
    /// rather than a fabricated body.
    Features,
    /// Self-authored in-context relation edges (`tables/relations.json`,
    /// ADR-0043 P3): typed face/edge/vertex references and their state machine.
    Relations,
    /// Host-owned import/vendor semantics (`tables/vendor.json`, ADR-0030 D7):
    /// one row per entity, keyed by entity id.
    ///
    /// Not `cad-db` geometry: the rows carry the version-independent vendor
    /// object model (class/status/attributes/params/refs/diagnostics) that the
    /// importer and plugin decoded, so a reopen does not need the vendor binary
    /// encoding. `DrawingDatabase::from_snapshot` ignores the table, exactly like
    /// [`TableKind::Sources`]/[`TableKind::Compat`]; the document slot is the
    /// runtime authority. It contributes the minor-12 tier and is only present
    /// when the document really has vendor rows.
    Vendor,
    /// Persisted entity groups (`tables/groups.json`): named, ordered member
    /// sets with a table-local sequence identity.
    ///
    /// Informational for the store (the snapshot is the authority and every
    /// present table is re-encoded), but the marking is real bookkeeping: a save
    /// that missed it would still write the table through the snapshot, so the
    /// variant is primarily the command layer's dirty-scope answer. No `IdKind`
    /// and no header counter backs these rows, so a group write never makes
    /// `document.json` stale. It contributes the minor-16 tier.
    Groups,
    /// Persisted named views (`tables/views.json`, AutoCAD's `VIEW` table):
    /// the camera, 2D/3D mode, work plane and active space of every saved view.
    ///
    /// Unlike [`TableKind::Vendor`] these rows are document content: they are
    /// held by [`crate::DrawingDatabase`], written only when the table holds a
    /// row, and contribute the minor-18 tier. A `VIEW SAVE`/`DELETE` is one
    /// database revision and one undo step.
    Views,
    /// Imported source views/sheets/viewports (`tables/source-views.json`):
    /// metadata read from the source file's own view tree (RVT for now).
    ///
    /// Document content like [`TableKind::Views`]. A plan/section/drafting row
    /// may carry a **derived** 2D camera/work plane (minor 59, `VIEWSOURCE`); a
    /// 3D camera row links to a named view. Contributes the minor-58 (or 59)
    /// tier and is written only when the import produced at least one row.
    SourceSurfaces,
    /// Document materials (`tables/materials.json`, SketchUp Paint Bucket):
    /// named flat materials plus one assignment per painted entity.
    ///
    /// Document content like [`TableKind::Views`]: held by
    /// [`crate::DrawingDatabase`], written only when the table holds a row, and
    /// contributing the minor-19 tier. A `PAINT` is one revision and one undo
    /// step.
    Materials,
    /// Persisted scenes (`tables/scenes.json`, SketchUp pages): a named camera/
    /// space/style snapshot.
    ///
    /// Document content like [`TableKind::Views`]; contributes the minor-20
    /// tier. A `SCENE SAVE`/`DELETE` is one revision and one undo step.
    Scenes,
    /// Per-document display settings (`tables/display.json`): the Shadows sun
    /// and the Fog band.
    ///
    /// Contributes the minor-22 tier; a write is one revision and one undo step.
    Display,
    /// Persisted construction guides (`tables/guides.json`): non-entity
    /// infinite lines created by `DIST GUIDE` / `PROTRACTOR GUIDE`.
    ///
    /// Contributes the minor-26 tier; a write is one revision and one undo step.
    Guides,
    /// The optional section plane (`tables/sections.json`): origin, unit normal
    /// and enabled flag.
    ///
    /// Document content like [`TableKind::Display`]; contributes the minor-32
    /// tier and a write is one revision and one undo step.
    Sections,
    /// Persisted 2D sketch constraint relations (`tables/constraints.json`):
    /// entity-id relations solved by the shared `cad-constraint` crate.
    ///
    /// Session metadata written at the snapshot boundary; contributes the
    /// minor-33/34/35/36 tier. The solved geometry remains ordinary element rows.
    Constraints,
    /// Persisted assembly mates (`tables/mates.json`): component INSERT ids and
    /// the mate kind. The solved placements remain ordinary INSERT transforms.
    Mates,
    /// Editable drawing bill-of-materials rows (`tables/drawing-bom.json`).
    DrawingBom,
    /// The BOM column template (`tables/drawing-bom-template.json`).
    DrawingBomTemplate,
    /// Document-defined extra BOM columns (`tables/drawing-bom-columns.json`).
    DrawingBomColumns,
    /// The applied-history rollback marker (`tables/feature-rollback.json`).
    FeatureRollback,
    /// Cross-sheet BOM roll-up tables (`tables/bom-rollup.json`).
    BomRollup,
    /// Weldment members (`tables/weldment.json`).
    Weldment,
    /// Weldment end caps (`tables/weldment-features.json`).
    WeldmentFeatures,
    /// Weldment gussets (`tables/weldment-gussets.json`).
    WeldmentGussets,
    /// Weldment weld beads (`tables/weldment-welds.json`).
    WeldmentWelds,
    /// Weldment section catalog (`tables/weldment-profiles.json`).
    WeldmentProfiles,
    /// Derived weldment cut list (`tables/weldment-cutlist.json`).
    WeldmentCutList,
    /// Derived BOM columns (`tables/drawing-bom-derived.json`).
    DrawingBomDerived,
    /// Weld symbols (`tables/weldment-symbols.json`).
    WeldmentSymbols,
    /// Named BOM templates (`tables/bom-templates.json`).
    BomTemplates,
    /// Applied part-feature history (`tables/feature-history.json`): the ordered
    /// EXTRUDE / EXTRUDECUT / SHELL operations a part actually ran, with their
    /// target body and input elements. This is history, not a parametric
    /// definition table: the geometry is already committed and the rows are only
    /// projected (never re-evaluated).
    FeatureHistory,
    /// Dynamic text field hosts (`tables/fields.json`, minor 72): one row per
    /// field-bearing `TEXT`/`MTEXT` entity, keyed by the entity id.
    ///
    /// Document content like [`TableKind::Views`] and written only when the
    /// database holds at least one currently consistent field row. A host's
    /// text remains the cached display; the row carries the template and field
    /// definitions that `UPDATEFIELD` re-evaluates. Only one `_text` container
    /// with direct, non-nested children is modeled; field rows never carry a
    /// made-up evaluator.
    Fields,
    /// Document-level drawing revision rows (`tables/drawing-revisions.json`):
    /// the assigned label and description of each drawing revision. Host/
    /// session metadata written only when the document has at least one row;
    /// contributes the minor-80 tier.
    DrawingRevisions,
    /// Persisted `DRAWVIEW ... ROTATE <deg>` records
    /// (`tables/drawing-view-rotations.json`): one row per rotated projected
    /// copy layer with the angle and pre-rotation projected bounds centre.
    /// Host/session metadata written only when the document has at least one
    /// record; contributes the minor-99 tier.
    DrawingViewRotations,
    /// Persisted model-document source-view records
    /// (`tables/drawing-view-records.json`): one row per `VIEWBASE`/`VIEWPROJ`
    /// view with its layout, visible/hidden copy layers, projection direction,
    /// scale, hidden flag, source entity ids and parent view layer. Host/session
    /// metadata written only when the document has at least one active record;
    /// contributes the minor-127 tier.
    DrawingViewRecords,
    /// Document-level rebar cover settings (`tables/rebar-cover.json`): one
    /// singleton row `{ distance, name }` holding the default concrete cover
    /// thickness and name. Document content like [`TableKind::Sections`];
    /// contributes the minor-102 tier and is written only when a row exists.
    RebarCover,
    /// Document-level project phase settings (`tables/phases.json`): one
    /// singleton row `{ active, phases }` holding the active phase and the
    /// ordered phase list. Document content like [`TableKind::Sections`];
    /// contributes the minor-103 tier and is written only when a row exists.
    Phasing,
    /// Document-level area color scheme (`tables/color-schemes.json`): one
    /// singleton row `{ name, rules }` holding the `"Area"` scheme's ordered
    /// rules. Document content like [`TableKind::Sections`]; contributes the
    /// minor-104 tier and is written only when a scheme exists.
    ColorScheme,
    /// Document-level project worksets (`tables/worksets.json`): one singleton
    /// row `{ active, worksets, assignments, synced_revision }` holding the
    /// active workset, the ordered workset list, the entity assignments and the
    /// revision captured by the last `SYNC`. Document content like
    /// [`TableKind::Sections`]; contributes the minor-105 tier and is written
    /// only when a record exists.
    Worksets,
    /// Document-level view templates (`tables/view-templates.json`): a row
    /// array of named view states (visual style, shadow switches, annotation
    /// scale and plan view range) sorted by name. Document content like
    /// [`TableKind::Sections`]; contributes the minor-106 tier and is written
    /// only when the table holds at least one template.
    ViewTemplates,
    /// Document-level design options (`tables/design-options.json`): one
    /// singleton row `{ active, options, assignments }` holding the active
    /// design option, the ordered option list and the entity assignments.
    /// Document content like [`TableKind::Sections`]; contributes the minor-107
    /// tier and is written only when a record exists.
    DesignOptions,
    /// Document-level view filters (`tables/view-filters.json`): a row array
    /// of named BIM category filters `{ name, category }` sorted by name.
    /// Document content like [`TableKind::Sections`]; contributes the
    /// minor-108 tier and is written only when the table holds at least one
    /// filter.
    ViewFilters,
    /// Document-level global parameters (`tables/global-parameters.json`): a
    /// row array of named formula parameters `{ name, formula, value }` sorted
    /// by name. Document content like [`TableKind::Sections`]; contributes the
    /// minor-109 tier and is written only when the table holds at least one
    /// parameter.
    GlobalParameters,
    /// Document-level keynote library (`tables/keynote-library.json`): a row
    /// array of annotation key/text pairs `{ key, text }` sorted by key.
    /// Document content like [`TableKind::Sections`]; contributes the
    /// minor-111 tier and is written only when the table holds at least one
    /// entry.
    KeynoteLibrary,
    /// Document-level project information (`tables/project-info.json`): one
    /// object record holding the seven optional project-information fields
    /// (`name`, `number`, `client`, `address`, `status`, `issue_date`,
    /// `author`). Document content like [`TableKind::Sections`]; contributes
    /// the minor-114 tier and is written only when a non-empty record exists.
    ProjectInfo,
    /// Document-level georeference (`tables/georeference.json`): one object
    /// record carrying the model-space `GeoData` georeference (CRS, points,
    /// directions, unit codes/scales and the raw definition). Document content
    /// like [`TableKind::Sections`]; contributes the minor-117 tier and is
    /// written only when the document holds a georeference.
    Georeference,
}
/// The set of persisted rows one commit made stale.
///
/// This is commit metadata only — it is never written into a document (see the
/// module docs). Fields are public because callers fill them and the store reads
/// the ones it acts on (`shards`/`prev_shards`); `tables` is informational, since
/// the store re-encodes every table present in the snapshot on every save.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ChangeScope {
    /// Element shards whose **new** content must be written.
    pub shards: BTreeSet<(ModelKey, Shard)>,
    /// Element shards the **old** row occupied (moves and deletes).
    pub prev_shards: BTreeSet<(ModelKey, Shard)>,
    /// Tables whose rows changed. Informational: not consumed by `cad-store-zip`.
    pub tables: BTreeSet<TableKind>,
    /// `document.json` must be rewritten.
    pub header: bool,
}
impl ChangeScope {
    /// True when this commit changed nothing persistable.
    ///
    /// A no-op write path returns an empty scope together with the empty
    /// `changes` list it already returns: the two facts have to agree, or a
    /// saver would rewrite a file for an edit that stored nothing.
    pub fn is_empty(&self) -> bool {
        self.shards.is_empty()
            && self.prev_shards.is_empty()
            && self.tables.is_empty()
            && !self.header
    }

    /// Union another commit's scope into this one.
    ///
    /// Used where one published `ChangeSet` spans several validated database
    /// writes (the command layer folds them into one revision span), so the
    /// dirty set must grow with every half.
    pub fn merge(&mut self, other: &ChangeScope) {
        self.shards.extend(other.shards.iter().copied());
        self.prev_shards.extend(other.prev_shards.iter().copied());
        self.tables.extend(other.tables.iter().copied());
        self.header |= other.header;
    }

    /// Whether this scope reaches `(model, shard)` on either side of a move.
    ///
    /// A saver asks this to decide whether a live shard must be re-encoded: both
    /// the **new** row ([`Self::shards`]) and the **old** row
    /// ([`Self::prev_shards`]) belong to the dirty half of D11's entry set, so a
    /// pure delete (prev side only) and a pure insert (new side only) both answer
    /// `true`.
    pub fn touches_shard(&self, model: ModelKey, shard: Shard) -> bool {
        self.shards.contains(&(model, shard)) || self.prev_shards.contains(&(model, shard))
    }

    /// Record the new row of an element in `space`.
    pub fn element(&mut self, space: &SpaceId, seq: u128) {
        self.element_in(ModelKey::from_space(space.clone()), seq);
    }

    /// Record the shard the **old** row of an element occupied.
    pub fn prev_element(&mut self, space: &SpaceId, seq: u128) {
        self.prev_element_in(ModelKey::from_space(space.clone()), seq);
    }

    /// Record the new row of an element in an explicit [`ModelKey`].
    pub fn element_in(&mut self, model: ModelKey, seq: u128) {
        self.shards.insert((model, shard_of(seq)));
    }

    /// Record the shard the old row occupied in an explicit [`ModelKey`].
    ///
    /// A delete has only this side: the row disappears from that shard, so the
    /// entry must still be rewritten even though no new row names it.
    pub fn prev_element_in(&mut self, model: ModelKey, seq: u128) {
        self.prev_shards.insert((model, shard_of(seq)));
    }

    /// Record that one table's rows changed.
    pub fn table(&mut self, kind: TableKind) {
        self.tables.insert(kind);
    }

    /// Record that `document.json` must be rewritten.
    pub fn header(&mut self) {
        self.header = true;
    }
}
