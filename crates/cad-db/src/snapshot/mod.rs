//! The pure-data view of a document that the persistence layer reads and writes
//! (ADR-0037 D1/D11).
//!
//! A [`DocumentSnapshot`] is the only thing `cad-store-zip` ever sees: a header,
//! a revision, a list of element shards, a set of table rows and the document's
//! base-colour texture bytes (ADR-0038 D3). The store turns it into archive bytes
//! and back; it never touches [`DrawingDatabase`].
//!
//! The direction of the dependency matters:
//!
//! * the **store** owns bytes ⇄ `Value` (container layout, hashing, compression);
//! * **`cad-db`** owns `Value` ⇄ rows ([`DrawingDatabase::snapshot`] and
//!   [`DrawingDatabase::from_snapshot`]).
//!
//! So the row codecs in [`elements`] and [`tables`] stay crate-private while the
//! snapshot types are public. A store cannot invent a payload shape the database
//! does not understand, and the database cannot depend on the archive library.
//!
//! Row payloads are `serde_json::Value` on purpose: the archive is JSON (D11),
//! and keeping the boundary at JSON means neither side needs a second
//! serialization format. Field-level rules (the `$f64` escape, canonical key
//! order) live in `cad_domain::ymodel::json` / `payload` and are shared.

pub(crate) mod bim;
pub(crate) mod build;
pub(crate) mod configurations;
pub(crate) mod display;
pub(crate) mod elements;
pub(crate) mod features;
pub(crate) mod groups;
mod guide;
pub(crate) mod material;
pub(crate) mod parameters;
pub(crate) mod relations;
pub(crate) mod relations_in_context;
pub(crate) mod resources;
pub(crate) mod scene;
mod section;
pub(crate) mod tables;
pub(crate) mod variables;
pub(crate) mod views;

use std::collections::BTreeMap;
use std::fmt;
use std::sync::Arc;

use cad_domain::ymodel::{DocumentHeader, ModelKey, PersistentId, Shard};
use cad_domain::{BundledKind, EntityId, Revision};

use crate::scope::TableKind;

/// One element entry: `elements/<model>-<shard>.json`.
#[derive(Debug, Clone, PartialEq)]
pub struct ShardSnapshot {
    /// The Model this shard belongs to.
    pub model: ModelKey,
    /// Shard index inside the Model (`seq / 2048`).
    pub shard: Shard,
    /// Element payloads, ordered by [`ElementSnapshot::id`].
    pub elements: Vec<ElementSnapshot>,
}

/// One element row as stored.
#[derive(Debug, Clone, PartialEq)]
pub struct ElementSnapshot {
    /// The element's identity, also present inside `payload`.
    ///
    /// Kept outside the payload so the store can sort and shard entries without
    /// interpreting them.
    pub id: EntityId,
    /// The `cad:Element` envelope plus its geometry, already encoded.
    pub payload: serde_json::Value,
}

/// Model metadata (`tables/models.json`).
///
/// Models are derived from the in-memory spaces rather than allocated (ADR-0037
/// D7): model space, one per paper layout, one per block, plus the document-level
/// definition model. The record exists so a reader can rebuild an empty model and
/// recover its name without scanning every element shard.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModelRecord {
    pub key: ModelKey,
    pub kind: ModelKind,
    /// The layout/block name, when there is one.
    pub name: Option<String>,
    /// The element that owns this model (`ModelModelsElement`), when there is one.
    pub owner: Option<PersistentId>,
}

/// What a [`ModelKey`] denotes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum ModelKind {
    /// `cad:ModelSpace`; may hold 2D and 3D elements at once (D4 relaxation).
    ModelSpace,
    /// `cad:PaperSpace`; 2D only.
    PaperSpace,
    /// `cad:BlockModel`; the members of one block definition.
    Block,
    /// The document-level `cad:DefinitionModel`.
    Definitions,
}

impl ModelKind {
    /// The persisted spelling. Part of the format.
    pub const fn as_str(self) -> &'static str {
        match self {
            ModelKind::ModelSpace => "model",
            ModelKind::PaperSpace => "paper",
            ModelKind::Block => "block",
            ModelKind::Definitions => "definitions",
        }
    }

    /// Parse the persisted spelling.
    ///
    /// Not `FromStr`: the format's spellings are a closed set and callers must
    /// treat an unknown one as a malformed document, not as an invalid input.
    pub fn parse_name(value: &str) -> Option<ModelKind> {
        match value {
            "model" => Some(ModelKind::ModelSpace),
            "paper" => Some(ModelKind::PaperSpace),
            "block" => Some(ModelKind::Block),
            "definitions" => Some(ModelKind::Definitions),
            _ => None,
        }
    }
}

/// Table rows, keyed by the closed [`TableKind`] set.
///
/// A table that is absent was not written; an empty vector is a table that exists
/// with no rows. The distinction matters on rewrite: absent means "not this
/// document has no such table yet" only for tables that never existed, so the
/// store writes every present key and never invents one.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct TableSnapshot {
    pub rows: BTreeMap<TableKind, Vec<serde_json::Value>>,
}

impl TableSnapshot {
    /// Append one row payload.
    pub fn push(&mut self, kind: TableKind, row: serde_json::Value) {
        self.rows.entry(kind).or_default().push(row);
    }

    /// Replace every row of one table.
    pub fn set(&mut self, kind: TableKind, rows: Vec<serde_json::Value>) {
        self.rows.insert(kind, rows);
    }

    /// The rows of one table, if the table is present.
    pub fn get(&self, kind: TableKind) -> Option<&[serde_json::Value]> {
        self.rows.get(&kind).map(Vec::as_slice)
    }
}

/// The archive entry that carries one table.
///
/// The mapping lives here rather than on [`TableKind`] so the dirty-scope type
/// stays free of file-layout knowledge; adding a table still requires touching
/// both, and the store's dispatch is exhaustive over [`TableKind`].
pub const fn table_entry(kind: TableKind) -> &'static str {
    match kind {
        TableKind::Layers => "tables/layers.json",
        TableKind::Layouts => "tables/layouts.json",
        TableKind::Styles => "tables/styles.json",
        TableKind::DimStyles => "tables/dimstyles.json",
        TableKind::MLeaderStyles => "tables/mleaderstyles.json",
        TableKind::Linetypes => "tables/linetypes.json",
        TableKind::Scales => "tables/scales.json",
        TableKind::PlotSettings => "tables/plot-settings.json",
        TableKind::ExternalReferences => "tables/xrefs.json",
        TableKind::Blocks => "tables/blocks.json",
        // The logical name ⇄ archive-key mapping (ADR-0040 D4). A plain row
        // array like every other table; the bytes are separate
        // `resources/<kind>/<key>` entries.
        TableKind::Resources => "tables/resources.json",
        // Host-owned document metadata (ADR-0037 D11): written from the
        // `Document` slot, never encoded from the database itself.
        TableKind::Sources => "tables/sources.json",
        TableKind::Compat => "tables/compat.json",
        // Shared BIM definitions (ADR-0042 D3). Written only when the table
        // holds rows, so a document without BIM data stays at minor 4/5.
        TableKind::BimDefinitions => "tables/bim-definitions.json",
        // BIM relation edges (ADR-0042 D3 tail / D12). Written only when the
        // table holds rows; it contributes the minor-7 tier, not a new identity
        // kind (no `IdKind` 12/13, no header counters).
        TableKind::BimRelations => "tables/bim-relations.json",
        // Document parameters (ADR-0043 D4). Written only when the table holds
        // rows; it contributes the minor-8 tier. Identity is the table-local
        // `seq`, never a `PersistentId`.
        TableKind::Parameters => "tables/parameters.json",
        // Named parameter configurations (ADR-0043 P1). Written only when the
        // table holds rows; it shares the minor-9 tier with P1 expressions.
        TableKind::Configurations => "tables/configurations.json",
        // Parametric feature definitions (ADR-0043 P2). Written only when the
        // table holds rows; minor-10 tier.
        TableKind::Features => "tables/features.json",
        // Self-authored in-context relations (ADR-0043 P3). Written only when
        // the table holds rows; minor-11 tier.
        TableKind::Relations => "tables/relations.json",
        // Host-owned vendor semantics (ADR-0030 D7). Written only when the
        // document really has vendor rows; minor-12 tier.
        TableKind::Vendor => "tables/vendor.json",
        // Persisted entity groups. Written only when the table holds rows, so a
        // document without groups keeps the minor its other content earns.
        TableKind::Groups => "tables/groups.json",
        // Persisted named views (AutoCAD `VIEW` table). Written only when the
        // document holds a row; minor-18 tier.
        TableKind::Views => "tables/views.json",
        // Document materials (SketchUp Paint Bucket). Written only when the
        // document holds a row; minor-19 tier.
        TableKind::Materials => "tables/materials.json",
        TableKind::Scenes => "tables/scenes.json",
        TableKind::Display => "tables/display.json",
        TableKind::Guides => "tables/guides.json",
        TableKind::Sections => "tables/sections.json",
        TableKind::Constraints => "tables/constraints.json",
        TableKind::Mates => "tables/mates.json",
        // Applied part-feature history (minor 38). Written only when the session
        // recorded at least one operation whose target still exists.
        TableKind::FeatureHistory => "tables/feature-history.json",
        TableKind::DrawingBom => "tables/drawing-bom.json",
        TableKind::DrawingBomTemplate => "tables/drawing-bom-template.json",
        TableKind::DrawingBomColumns => "tables/drawing-bom-columns.json",
        TableKind::FeatureRollback => "tables/feature-rollback.json",
        TableKind::BomRollup => "tables/bom-rollup.json",
        TableKind::Weldment => "tables/weldment.json",
        TableKind::WeldmentFeatures => "tables/weldment-features.json",
        TableKind::WeldmentGussets => "tables/weldment-gussets.json",
        TableKind::WeldmentWelds => "tables/weldment-welds.json",
        TableKind::WeldmentProfiles => "tables/weldment-profiles.json",
        TableKind::WeldmentCutList => "tables/weldment-cutlist.json",
        TableKind::DrawingBomDerived => "tables/drawing-bom-derived.json",
        TableKind::WeldmentSymbols => "tables/weldment-symbols.json",
        TableKind::BomTemplates => "tables/bom-templates.json",
    }
}

/// The archive entry carrying model metadata.
pub const MODELS_ENTRY: &str = "tables/models.json";

/// The archive entry carrying the document header.
pub const DOCUMENT_ENTRY: &str = "document.json";

/// The archive entry carrying the class registry.
pub const CLASSES_ENTRY: &str = "schema/classes.json";

/// A document's complete persisted state.
///
/// One snapshot is one save: it is built from a `&DrawingDatabase` (plus the
/// dirty scope, which decides what may be copied rather than rewritten) and it is
/// consumed to hydrate a new database on open.
#[derive(Debug, Clone)]
pub struct DocumentSnapshot {
    pub header: DocumentHeader,
    /// The revision this snapshot represents. On save this is
    /// `manifest.saved_revision`; on load it seeds `DrawingDatabase::revision`
    /// (ADR-0037 D2 — without this an edited-then-reopened document would satisfy
    /// the L0 passthrough predicate and export divergent content as "original").
    pub revision: Revision,
    pub models: Vec<ModelRecord>,
    pub shards: Vec<ShardSnapshot>,
    pub tables: TableSnapshot,
    /// Document-owned base-colour texture bytes, keyed by
    /// [`cad_domain::is_valid_texture_key`]'s canonical form (ADR-0038 D3/D4).
    ///
    /// The store writes one `textures/<key>` binary entry per item and reads them
    /// back here; the snapshot is the authority for what exists, so a key this map
    /// does not hold is never written (no orphan assets in the archive). Empty for
    /// every document without textures, which is every document this build wrote
    /// before minor 3.
    pub textures: BTreeMap<String, Arc<[u8]>>,
    /// Document-bundled external resource bytes (fonts, xref sources and
    /// `IMAGE` rasters), keyed by `(kind, key)` (ADR-0040 D5).
    ///
    /// The store writes one `resources/<kind>/<key>` binary entry per item and
    /// reads them back here; `tables/resources.json` carries the logical names
    /// that point at these keys. Empty for every document that packs nothing,
    /// which is every document written before minor 5.
    pub resources: BTreeMap<(BundledKind, String), Arc<[u8]>>,
    /// The logical name each bundled resource is referenced by (ADR-0040 D4).
    ///
    /// Keyed like [`Self::resources`] so the mapping and the payloads cannot be
    /// reordered independently; the name is what the entity/style/xref row
    /// actually spells.
    pub resource_names: BTreeMap<(BundledKind, String), String>,
    /// The collection-time source path of each bundled resource, when one was
    /// recorded (ADR-0040 D4: written as `source`, diagnostics only).
    ///
    /// Preserved rather than dropped so a save-after-open does not silently
    /// rewrite a file with the provenance removed. `None` is "the writer knew no
    /// path", which the table codec writes as `source: null`.
    pub resource_sources: BTreeMap<(BundledKind, String), Option<String>>,
}

impl PartialEq for DocumentSnapshot {
    /// Equality that does **not** compare the binary payloads byte for byte.
    ///
    /// `textures` and `resources` carry up to tens of MiB each, and the fixed
    /// point test (`snapshot → database → snapshot`) compares whole snapshots:
    /// a full memcmp there answers a question nobody asked. The key set plus each
    /// payload's length are compared instead, so an added, dropped or resized
    /// asset still makes two snapshots unequal. A caller that really means
    /// "identical bytes" calls [`DocumentSnapshot::bytes_equal`].
    fn eq(&self, other: &Self) -> bool {
        self.header == other.header
            && self.revision == other.revision
            && self.models == other.models
            && self.shards == other.shards
            && self.tables == other.tables
            && binary_keys_and_lengths_match(&self.textures, &other.textures)
            && binary_keys_and_lengths_match(&self.resources, &other.resources)
            && self.resource_names == other.resource_names
            && self.resource_sources == other.resource_sources
    }
}

/// Same keys, same payload **lengths**; contents are not compared (see
/// [`DocumentSnapshot`]'s `PartialEq`).
fn binary_keys_and_lengths_match<K: Ord>(
    left: &BTreeMap<K, Arc<[u8]>>,
    right: &BTreeMap<K, Arc<[u8]>>,
) -> bool {
    left.len() == right.len()
        && left.iter().all(|(key, bytes)| {
            right
                .get(key)
                .is_some_and(|other| other.len() == bytes.len())
        })
}

/// Same keys and identical payload bytes.
fn binary_contents_match<K: Ord>(
    left: &BTreeMap<K, Arc<[u8]>>,
    right: &BTreeMap<K, Arc<[u8]>>,
) -> bool {
    left.len() == right.len()
        && left.iter().all(|(key, bytes)| {
            right
                .get(key)
                .is_some_and(|other| other.as_ref() == bytes.as_ref())
        })
}

impl DocumentSnapshot {
    /// Whether both snapshots carry byte-identical textures and resources.
    ///
    /// `PartialEq` deliberately compares only keys and lengths (see above); a
    /// round-trip test that wants to prove the bytes survived calls this.
    pub fn bytes_equal(&self, other: &DocumentSnapshot) -> bool {
        binary_contents_match(&self.textures, &other.textures)
            && binary_contents_match(&self.resources, &other.resources)
    }

    /// Whether this document carries BIM data (ADR-0042 D6).
    ///
    /// The store needs this to pick `manifest.format.minor` but must not know
    /// the `bim` element field or the definition/relation tables by name (D6:
    /// `has_bim` lives here, not in `cad-store-zip`). It is true when either BIM
    /// table is present **or** any element payload carries a `bim` block — an
    /// element can hold source/category/psets without referencing a definition,
    /// and writing that document at minor 5 would let an older build refuse it
    /// for a reason that no longer describes its content.
    ///
    /// The element scan reads the payload key the element codec writes; it is
    /// the one place outside the codec that names it, and it is still inside
    /// `cad-db` where the shape is defined. The relation table (ADR-0042 D3
    /// tail) counts as BIM data too: it only exists when edges were stored.
    pub fn has_bim(&self) -> bool {
        self.tables.get(TableKind::BimDefinitions).is_some()
            || self.tables.get(TableKind::BimRelations).is_some()
            || self
                .shards
                .iter()
                .flat_map(|shard| shard.elements.iter())
                .any(|element| element.payload.get("bim").is_some())
    }

    /// Whether this document carries any parameter data (ADR-0043 D11).
    ///
    /// True when the parameter table is present — even an empty one, because the
    /// writer emits the entry whenever the snapshot holds it and a minor-7
    /// reader refuses a table path it does not model — **or** any element row
    /// carries a `params` block. The store asks this instead of naming the
    /// table path (the same split as [`Self::has_bim`]).
    pub fn has_params(&self) -> bool {
        self.tables.get(TableKind::Parameters).is_some()
            || self
                .shards
                .iter()
                .flat_map(|shard| shard.elements.iter())
                .any(|element| element.payload.get("params").is_some())
    }

    /// Whether this document uses a P1-only expression node (ADR-0043 P1).
    ///
    /// P1 adds `neg`/`pow`/`fn`/`if` tags to the parameter grammar. A minor-8
    /// reader refuses an unknown tag as `ymodel.invalid_document`, which is a
    /// hard failure rather than the version refusal `unsupported_minor`; the
    /// writer therefore stamps the P1 tier per document. The check walks the
    /// encoded rows/blocks because a [`DocumentSnapshot`] is bytes, not a
    /// [`cad_domain::param::ParamTable`].
    pub fn has_p1_params(&self) -> bool {
        let table_uses_p1 = self.tables.get(TableKind::Parameters).is_some_and(|rows| {
            rows.iter()
                .any(|row| row.get("expr").is_some_and(uses_p1_tag))
        });
        table_uses_p1
            || self
                .shards
                .iter()
                .flat_map(|shard| shard.elements.iter())
                .any(|element| element.payload.get("params").is_some_and(uses_p1_tag))
    }

    /// Whether this document carries a configuration overlay (ADR-0043 P1).
    pub fn has_configurations(&self) -> bool {
        self.tables.get(TableKind::Configurations).is_some()
    }

    /// Whether this document carries feature definitions (ADR-0043 P2).
    pub fn has_features(&self) -> bool {
        self.tables.get(TableKind::Features).is_some()
    }

    /// Whether this document carries in-context relations (ADR-0043 P3).
    pub fn has_relations(&self) -> bool {
        self.tables.get(TableKind::Relations).is_some()
    }

    /// Whether any `cad:Text` element carries the `mirrored` bit (minor 15).
    ///
    /// This is the version-tier probe for the `MIRRTEXT=1` glyph flag: the
    /// writer omits the key when false, so an ordinary document never pays the
    /// minor-15 gate. It is element-payload data (not a table), so it coexists
    /// with every other tier and simply selects the newest one.
    pub fn has_mirrored_text(&self) -> bool {
        self.shards
            .iter()
            .flat_map(|shard| shard.elements.iter())
            .any(|element| {
                let Some(geometry) = element.payload.get("geometry") else {
                    return false;
                };
                geometry.get("class").and_then(|class| class.as_str()) == Some("cad:Text")
                    && geometry
                        .get("mirrored")
                        .and_then(|value| value.as_bool())
                        .unwrap_or(false)
            })
    }

    /// Whether this document carries persisted entity groups.
    ///
    /// True when the group table is present, even an empty one: the writer emits
    /// the entry whenever the snapshot holds it and a pre-minor-16 reader refuses
    /// a table path it does not model. The store asks this instead of naming the
    /// table path (the same split as [`Self::has_bim`]).
    pub fn has_groups(&self) -> bool {
        self.tables.get(TableKind::Groups).is_some()
    }

    /// Whether this document carries block attributes (ADR-0055).
    ///
    /// True when any element payload is an `ATTDEF`
    /// (`cad:AttributeDefinition`) **or** any `cad:Insert` carries a non-empty
    /// `attributes` array. Both are element-payload data, so there is no table
    /// path to test and no header flag: the store asks this predicate instead of
    /// naming the geometry class or the insert field (the same split as
    /// [`Self::has_bim`]).
    ///
    /// An empty `attributes` array is never written (the writer omits the key),
    /// so a present array is always evidence of at least one value.
    pub fn has_block_attributes(&self) -> bool {
        self.shards
            .iter()
            .flat_map(|shard| shard.elements.iter())
            .any(|element| {
                let Some(geometry) = element.payload.get("geometry") else {
                    return false;
                };
                match geometry.get("class").and_then(|class| class.as_str()) {
                    Some("cad:AttributeDefinition") => true,
                    Some("cad:Insert") => geometry
                        .get("attributes")
                        .and_then(|values| values.as_array())
                        .is_some_and(|values| !values.is_empty()),
                    _ => false,
                }
            })
    }

    /// Whether this document carries persisted named views (`tables/views.json`,
    /// minor 18).
    ///
    /// The writer emits the table only when it holds a row, so a present table is
    /// evidence of at least one view; an ordinary document stays at the minor its
    /// other features imply.
    pub fn has_named_views(&self) -> bool {
        self.tables
            .get(TableKind::Views)
            .is_some_and(|rows| !rows.is_empty())
    }

    /// Whether this document carries document materials (`tables/materials.json`,
    /// minor 19).
    ///
    /// The writer emits the table only when the document holds a material, so a
    /// present table is evidence of at least one row.
    pub fn has_materials(&self) -> bool {
        self.tables
            .get(TableKind::Materials)
            .is_some_and(|rows| !rows.is_empty())
    }

    /// Whether this document carries display settings (`tables/display.json`,
    /// minor 22).
    pub fn has_display_settings(&self) -> bool {
        self.tables
            .get(TableKind::Display)
            .is_some_and(|rows| !rows.is_empty())
    }

    /// Whether this document carries scenes (`tables/scenes.json`, minor 20).
    pub fn has_scenes(&self) -> bool {
        self.tables
            .get(TableKind::Scenes)
            .is_some_and(|rows| !rows.is_empty())
    }

    /// Whether any scene row records bodies to clear soften on (minor 29).
    pub fn has_scene_soften_cleared(&self) -> bool {
        self.tables.get(TableKind::Scenes).is_some_and(|rows| {
            rows.iter().any(|row| {
                row.get("soften_cleared")
                    .and_then(|cleared| cleared.as_array())
                    .is_some_and(|cleared| !cleared.is_empty())
            })
        })
    }

    /// Whether the document holds a section plane (`tables/sections.json`,
    /// minor 32).
    pub fn has_sections(&self) -> bool {
        self.tables
            .get(TableKind::Sections)
            .is_some_and(|rows| !rows.is_empty())
    }

    /// Whether any scene row captures the section plane (minor 32).
    ///
    /// A `null` row is a real "no plane" capture and still needs the tier.
    pub fn has_scene_section(&self) -> bool {
        self.tables
            .get(TableKind::Scenes)
            .is_some_and(|rows| rows.iter().any(|row| row.get("section").is_some()))
    }

    /// Whether any scene row captures hidden top-level entities (minor 31).
    ///
    /// Unlike the soften list, an **empty** array is a real capture ("nothing
    /// was hidden") and still needs the tier: a minor-30 reader would refuse
    /// the unknown `hidden` key rather than restore the wrong hidden state.
    pub fn has_scene_hidden(&self) -> bool {
        self.tables
            .get(TableKind::Scenes)
            .is_some_and(|rows| rows.iter().any(|row| row.get("hidden").is_some()))
    }

    /// Whether any scene row captures explicit soften angles (minor 28).
    ///
    /// The writer omits an empty capture, so a scene without explicit soften
    /// keeps the lower tier.
    pub fn has_scene_soften(&self) -> bool {
        self.tables.get(TableKind::Scenes).is_some_and(|rows| {
            rows.iter().any(|row| {
                row.get("soften")
                    .and_then(|soften| soften.as_array())
                    .is_some_and(|soften| !soften.is_empty())
            })
        })
    }

    /// Whether the guide table carries a non-default style row (minor 30).
    pub fn has_guide_style(&self) -> bool {
        self.tables
            .get(TableKind::Guides)
            .is_some_and(|rows| rows.iter().any(|row| row.get("style").is_some()))
    }

    /// Whether any guide row is a **point** marker (minor 27).
    ///
    /// A line row carries `direction`; a point row is just `{point}`. A line-only
    /// table keeps the minor-26 tier.
    pub fn has_guide_points(&self) -> bool {
        self.tables.get(TableKind::Guides).is_some_and(|rows| {
            rows.iter().any(|row| {
                row.as_object()
                    .is_some_and(|row| !row.contains_key("direction"))
            })
        })
    }

    /// Whether this document carries persisted 2D constraints
    /// (`tables/constraints.json`, minor 33).
    pub fn has_constraints(&self) -> bool {
        self.tables
            .get(TableKind::Constraints)
            .is_some_and(|rows| !rows.is_empty())
    }

    /// Whether the constraint table uses the axis/coordinate dimension kinds
    /// (`.ymodel` minor 34).
    pub fn has_coordinate_dimensions(&self) -> bool {
        self.tables.get(TableKind::Constraints).is_some_and(|rows| {
            rows.iter().any(|row| {
                matches!(
                    row.get("kind").and_then(serde_json::Value::as_str),
                    Some(
                        "horizontal_distance"
                            | "vertical_distance"
                            | "coordinate_x"
                            | "coordinate_y"
                    )
                )
            })
        })
    }

    /// Whether the constraint table drives a LINE end-point coordinate
    /// (`.ymodel` minor 35).
    pub fn has_endpoint_coordinate_dimensions(&self) -> bool {
        self.tables.get(TableKind::Constraints).is_some_and(|rows| {
            rows.iter().any(|row| {
                matches!(
                    row.get("kind").and_then(serde_json::Value::as_str),
                    Some("coordinate_x_end" | "coordinate_y_end")
                )
            })
        })
    }

    /// Whether the constraint table drives a POINT entity's coordinate
    /// (`.ymodel` minor 36).
    pub fn has_point_coordinate_dimensions(&self) -> bool {
        self.tables.get(TableKind::Constraints).is_some_and(|rows| {
            rows.iter().any(|row| {
                matches!(
                    row.get("kind").and_then(serde_json::Value::as_str),
                    Some("coordinate_x_point" | "coordinate_y_point")
                )
            })
        })
    }

    /// Whether this document carries assembly mates (`tables/mates.json`,
    /// minor 37).
    pub fn has_mates(&self) -> bool {
        self.tables
            .get(TableKind::Mates)
            .is_some_and(|rows| !rows.is_empty())
    }

    /// Whether this document carries applied part-feature history
    /// (`tables/feature-history.json`, minor 38).
    /// Whether this document carries an editable drawing BOM
    /// (`tables/drawing-bom.json`, minor 39).
    /// Whether this document carries a non-default BOM column template
    /// (`tables/drawing-bom-template.json`, minor 40).
    /// Whether this document defines extra BOM columns
    /// (`tables/drawing-bom-columns.json`, minor 41).
    /// Whether this document carries an applied-history rollback marker
    /// (`tables/feature-rollback.json`, minor 42).
    /// Whether this document carries a cross-sheet BOM roll-up
    /// (`tables/bom-rollup.json`, minor 43).
    /// Whether this document carries weldment members
    /// (`tables/weldment.json`, minor 44).
    /// Whether this document carries weldment end caps
    /// (`tables/weldment-features.json`, minor 45).
    /// Whether this document carries weldment gussets
    /// (`tables/weldment-gussets.json`, minor 46).
    /// Whether this document carries weld beads
    /// (`tables/weldment-welds.json`, minor 47).
    /// Whether this document carries a weldment profile catalog
    /// (`tables/weldment-profiles.json`, minor 48).
    /// Whether this document carries a derived weldment cut list
    /// (`tables/weldment-cutlist.json`, minor 49).
    /// Whether this document defines derived BOM columns
    /// (`tables/drawing-bom-derived.json`, minor 50).
    /// Whether this document carries weld symbols
    /// (`tables/weldment-symbols.json`, minor 53).
    /// Whether this document carries named BOM templates
    /// (`tables/bom-templates.json`, minor 54).
    pub fn has_bom_templates(&self) -> bool {
        self.tables
            .get(TableKind::BomTemplates)
            .is_some_and(|rows| !rows.is_empty())
    }

    pub fn has_weldment_symbols(&self) -> bool {
        self.tables
            .get(TableKind::WeldmentSymbols)
            .is_some_and(|rows| !rows.is_empty())
    }

    pub fn has_drawing_bom_derived(&self) -> bool {
        self.tables
            .get(TableKind::DrawingBomDerived)
            .is_some_and(|rows| !rows.is_empty())
    }

    /// Whether any persisted weldment member carries an end trim
    /// (`tables/weldment.json` rows with `end_trim`, minor 51).
    pub fn has_weldment_end_trim(&self) -> bool {
        self.tables
            .get(TableKind::Weldment)
            .is_some_and(|rows| rows.iter().any(|row| row.get("end_trim").is_some()))
    }

    pub fn has_weldment_cutlist(&self) -> bool {
        self.tables
            .get(TableKind::WeldmentCutList)
            .is_some_and(|rows| !rows.is_empty())
    }

    pub fn has_weldment_profiles(&self) -> bool {
        self.tables
            .get(TableKind::WeldmentProfiles)
            .is_some_and(|rows| !rows.is_empty())
    }

    pub fn has_weldment_welds(&self) -> bool {
        self.tables
            .get(TableKind::WeldmentWelds)
            .is_some_and(|rows| !rows.is_empty())
    }

    pub fn has_weldment_gussets(&self) -> bool {
        self.tables
            .get(TableKind::WeldmentGussets)
            .is_some_and(|rows| !rows.is_empty())
    }

    pub fn has_weldment_features(&self) -> bool {
        self.tables
            .get(TableKind::WeldmentFeatures)
            .is_some_and(|rows| !rows.is_empty())
    }

    pub fn has_weldment(&self) -> bool {
        self.tables
            .get(TableKind::Weldment)
            .is_some_and(|rows| !rows.is_empty())
    }

    pub fn has_bom_rollup(&self) -> bool {
        self.tables
            .get(TableKind::BomRollup)
            .is_some_and(|rows| !rows.is_empty())
    }

    /// Whether the rollback rows carry per-target `target` keys (minor 52).
    pub fn feature_rollback_has_targets(&self) -> bool {
        self.tables
            .get(TableKind::FeatureRollback)
            .is_some_and(|rows| rows.iter().any(|row| row.get("target").is_some()))
    }

    pub fn has_feature_rollback(&self) -> bool {
        self.tables
            .get(TableKind::FeatureRollback)
            .is_some_and(|rows| !rows.is_empty())
    }

    pub fn has_drawing_bom_columns(&self) -> bool {
        self.tables
            .get(TableKind::DrawingBomColumns)
            .is_some_and(|rows| !rows.is_empty())
    }

    pub fn has_drawing_bom_template(&self) -> bool {
        self.tables
            .get(TableKind::DrawingBomTemplate)
            .is_some_and(|rows| !rows.is_empty())
    }

    pub fn has_drawing_bom(&self) -> bool {
        self.tables
            .get(TableKind::DrawingBom)
            .is_some_and(|rows| !rows.is_empty())
    }

    pub fn has_feature_history(&self) -> bool {
        self.tables
            .get(TableKind::FeatureHistory)
            .is_some_and(|rows| !rows.is_empty())
    }

    /// Whether this document carries construction guides (`tables/guides.json`,
    /// minor 26).
    pub fn has_guides(&self) -> bool {
        self.tables
            .get(TableKind::Guides)
            .is_some_and(|rows| !rows.is_empty())
    }

    /// Whether any material row lists per-face paints (minor 25).
    ///
    /// The writer omits an empty `faces` array, so a material document with only
    /// whole-entity paints keeps the minor-19 tier.
    pub fn has_face_materials(&self) -> bool {
        self.tables.get(TableKind::Materials).is_some_and(|rows| {
            rows.iter().any(|row| {
                row.get("faces")
                    .and_then(|faces| faces.as_array())
                    .is_some_and(|faces| !faces.is_empty())
            })
        })
    }

    /// Whether any scene row captures the Shadows/Fog record (minor 24).
    ///
    /// A missing key is a scene written before display capture and never costs
    /// the newer tier.
    pub fn has_scene_display(&self) -> bool {
        self.tables
            .get(TableKind::Scenes)
            .is_some_and(|rows| rows.iter().any(|row| row.get("display").is_some()))
    }

    /// Whether any scene row captures visible tags/layers (minor 23).
    ///
    /// The writer emits `tags` only for scenes saved by a build that captures
    /// tag visibility, so a missing key is a minor-20 row and never costs the
    /// newer tier.
    pub fn has_scene_tags(&self) -> bool {
        self.tables
            .get(TableKind::Scenes)
            .is_some_and(|rows| rows.iter().any(|row| row.get("tags").is_some()))
    }

    /// Whether any element carries a **Soften Edges** angle (minor 21).
    ///
    /// The writer omits `render_attributes.soften` unless it is set, so a
    /// present key is the only evidence of the tier; an ordinary document never
    /// pays the minor-21 gate.
    pub fn has_soften(&self) -> bool {
        self.shards
            .iter()
            .flat_map(|shard| shard.elements.iter())
            .any(|element| {
                element
                    .payload
                    .get("render_attributes")
                    .and_then(|attributes| attributes.get("soften"))
                    .is_some_and(|value| !value.is_null())
            })
    }
}

/// Whether an encoded expression tree carries a P1-only tag.
///
/// This mirrors the tag names the `cad-db` parameter codec writes; the codec's
/// own strict decoder is the authority on legality, this is only a cheap
/// version-tier probe over bytes that were already validated.
fn uses_p1_tag(value: &serde_json::Value) -> bool {
    match value {
        serde_json::Value::Object(map) => {
            map.contains_key("neg")
                || map.contains_key("pow")
                || map.contains_key("fn")
                || map.contains_key("if")
                || map.values().any(uses_p1_tag)
        }
        serde_json::Value::Array(items) => items.iter().any(uses_p1_tag),
        _ => false,
    }
}

/// Why a snapshot could not be built or hydrated.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SnapshotError {
    /// Stable marker (see `cad_domain::ymodel::markers`).
    pub marker: &'static str,
    /// What specifically failed.
    pub detail: String,
}

impl SnapshotError {
    pub fn new(marker: &'static str, detail: impl Into<String>) -> SnapshotError {
        SnapshotError {
            marker,
            detail: detail.into(),
        }
    }

    /// A row that could not be encoded or decoded.
    pub fn invalid(detail: impl Into<String>) -> SnapshotError {
        SnapshotError::new(cad_domain::ymodel::markers::INVALID_DOCUMENT, detail)
    }
}

impl fmt::Display for SnapshotError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {}", self.marker, self.detail)
    }
}

impl std::error::Error for SnapshotError {}
