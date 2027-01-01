#![allow(unused_imports, unused_macros)]
use super::*;

impl DrawingDatabase {
    /// Encode this database as a [`DocumentSnapshot`].
    ///
    /// `units`, `identity`, `resource_keys` and `revision` are host/session state
    /// the database does not hold; the database id, the identifier counters and
    /// the resource policy are **not** parameters, because they must describe the
    /// document (the policy is document state, ADR-0040 D3).
    pub fn snapshot(
        &self,
        units: UnitContext,
        identity: DocumentIdentity,
        resource_keys: Vec<String>,
        revision: Revision,
    ) -> Result<DocumentSnapshot, SnapshotError> {
        self.snapshot_at(units, identity, resource_keys, revision, None)
    }
    /// Encode the document, stamping the save instants the caller supplies.
    ///
    /// `saved_at` is the one clock read of a durable write: when it is `Some`,
    /// the encoded `document_times` carries `created_at` (preserved or, on the
    /// first save, this instant) and `updated_at = saved_at`. The database is not
    /// mutated; `cad-host` records the same instant only after the write is
    /// durable. A `None` (pre-epoch clock) leaves the stored values untouched.
    pub fn snapshot_at(
        &self,
        units: UnitContext,
        identity: DocumentIdentity,
        resource_keys: Vec<String>,
        revision: Revision,
        saved_at: Option<u64>,
    ) -> Result<DocumentSnapshot, SnapshotError> {
        let times = self.document_times.with_saved_at(saved_at);
        let header = DocumentHeader {
            database: self.id,
            units,
            identity,
            resource_keys,
            embed_resources: self.embed_resources,
            application_domain: self.application_domain,
            next: self.id_counters(),
            variables: variables::encode_with_times(self, times)?,
        };
        // `tables::encode` writes the row tables; the resource mapping lives in
        // its own codec (`snapshot/resources.rs`) for the file-size gate and is
        // still one `tables/resources.json` row array here.
        //
        // ADR-0040 D12: that table exists **only** when the document really
        // carries resource bytes. A document that packs nothing writes no table
        // at all, so a pre-0040 reader sees the minor-4 archive it expects
        // instead of refusing a table it cannot model (an empty table is still a
        // `tables/resources.json` entry). `embed_resources` alone is a
        // `document.json` scalar and does not earn a table: the flag is written
        // there, so the archive is minor 5 without a mapping nothing maps.
        let mut tables = tables::encode(self)?;
        if !self.resources.is_empty() {
            tables.set(TableKind::Resources, resources::encode(self)?);
        }
        // ADR-0042 D3: the definition table exists **only** when it holds rows.
        // An unconditional table would make every document a minor-6 archive
        // that an older build refuses, for no data. Per-element BIM blocks are
        // written by the element codec, in the shard rows themselves (D2).
        if !self.bim_definitions.is_empty() {
            tables.set(TableKind::BimDefinitions, bim::encode_definitions(self)?);
        }
        // ADR-0042 D3 tail/D12: the relation table exists **only** when it holds
        // rows. Same rule as the definition table: no data, no table, no minor
        // bump. When it is written the document is minor 7 (`has_bim`).
        if !self.bim_relations.is_empty() {
            tables.set(TableKind::BimRelations, relations::encode_relations(self)?);
        }
        // ADR-0043 D11: the parameter table exists **only** when it holds rows,
        // the same rule as the BIM tables. An unconditional table would make
        // every document a minor-8 archive an older build refuses, for no data.
        // Per-element bindings are written by the element codec, in the shard
        // rows themselves (D7).
        if !self.parameters.is_empty() {
            tables.set(TableKind::Parameters, parameters::encode_parameters(self)?);
        }
        // ADR-0043 P1: configuration overlays share the expression tier and are
        // written only when they hold rows. The base parameter table above stays
        // the authority; a configuration is derived and never written back.
        if !self.param_configs.is_empty() {
            tables.set(
                TableKind::Configurations,
                configurations::encode_configurations(self)?,
            );
        }
        // ADR-0043 P2/P3: feature definitions and self-authored relations are
        // written only when they hold rows; each table owns its own minor tier.
        if !self.features.is_empty() {
            tables.set(TableKind::Features, features::encode_features(self)?);
        }
        if !self.relations.is_empty() {
            tables.set(
                TableKind::Relations,
                relations_in_context::encode_relations_in_context(self)?,
            );
        }
        // Persisted entity groups are written only when they hold rows, the same
        // rule as the other side tables. A document without groups keeps its
        // lower minor; a document with them is minor 17.
        if !self.groups.is_empty() {
            tables.set(TableKind::Groups, groups::encode_groups(self)?);
        }
        // Named views are document content and get the same "no rows, no table"
        // rule as the other side tables: a document without views stays at the
        // minor its other features imply.
        if !self.named_views.is_empty() {
            tables.set(TableKind::Views, views::encode_views(self));
        }
        // Imported source views/sheets/viewports follow the same "no rows, no
        // table" rule; their rows are metadata only (no camera), minor 58.
        if !self.source_surfaces.is_empty() {
            tables.set(
                TableKind::SourceSurfaces,
                crate::snapshot::source_surfaces::encode_source_surfaces(self),
            );
        }
        // Materials are document content and get the same "no rows, no table"
        // rule: a document nobody painted stays at the minor its other features
        // imply.
        if !self.materials.is_empty() {
            tables.set(
                TableKind::Materials,
                super::super::material::encode_materials(self)?,
            );
        }
        // Scenes follow the same "no rows, no table" rule.
        if !self.scenes.is_empty() {
            tables.set(TableKind::Scenes, super::super::scene::encode_scenes(self));
        }
        // Construction guides follow the same "no rows, no table" rule.
        if !self.guides.is_empty() {
            tables.set(TableKind::Guides, super::super::guide::encode_guides(self));
        }
        let display = super::super::display::encode_display(self);
        if !display.is_empty() {
            tables.set(TableKind::Display, display);
        }
        let section = super::super::section::encode_section(self);
        if !section.is_empty() {
            tables.set(TableKind::Sections, section);
        }
        // Document-level rebar cover settings (minor 102). Written only when
        // a row exists, so a document without cover settings keeps its lower
        // minor.
        let rebar_cover = super::super::rebar_cover::encode_rebar_cover(self);
        if !rebar_cover.is_empty() {
            tables.set(TableKind::RebarCover, rebar_cover);
        }
        // Document-level project phase settings (minor 103). Written only
        // when a record exists, so a document without phases keeps its lower
        // minor.
        let phasing = super::super::phasing::encode_phasing(self);
        if !phasing.is_empty() {
            tables.set(TableKind::Phasing, phasing);
        }
        // Document-level area color scheme (minor 104). Written only when a
        // scheme exists, so a document without one keeps its lower minor.
        let color_scheme = super::super::color_scheme::encode_color_scheme(self);
        if !color_scheme.is_empty() {
            tables.set(TableKind::ColorScheme, color_scheme);
        }
        // Document-level project worksets (minor 105). Written only when a
        // record exists, so a document without worksets keeps its lower minor.
        let worksets = super::super::worksets::encode_worksets(self);
        if !worksets.is_empty() {
            tables.set(TableKind::Worksets, worksets);
        }
        // Document-level view templates (minor 106). Written only when a table
        // exists, so a document without view templates keeps its lower minor.
        let view_templates = super::super::view_templates::encode_view_templates(self);
        if !view_templates.is_empty() {
            tables.set(TableKind::ViewTemplates, view_templates);
        }
        // Document-level design options (minor 107). Written only when a
        // record exists, so a document without design options keeps its lower
        // minor.
        let design_options = super::super::design_options::encode_design_options(self);
        if !design_options.is_empty() {
            tables.set(TableKind::DesignOptions, design_options);
        }
        // Document-level view filters (minor 108). Written only when a table
        // exists, so a document without view filters keeps its lower minor.
        let view_filters = super::super::view_filters::encode_view_filters(self);
        if !view_filters.is_empty() {
            tables.set(TableKind::ViewFilters, view_filters);
        }
        // Document-level global parameters (minor 109). Written only when a
        // table exists, so a document without global parameters keeps its lower
        // minor.
        let global_parameters = super::super::global_parameters::encode_global_parameters(self);
        if !global_parameters.is_empty() {
            tables.set(TableKind::GlobalParameters, global_parameters);
        }
        // Document-level keynote library (minor 111). Written only when a
        // table exists, so a document without a keynote library keeps its lower
        // minor.
        let keynote_library = super::super::keynote_library::encode_keynote_library(self);
        if !keynote_library.is_empty() {
            tables.set(TableKind::KeynoteLibrary, keynote_library);
        }
        // Document-level project information (minor 114). Written only when a
        // non-empty record exists, so an ordinary document keeps its lower
        // minor.
        let project_info = super::super::project_info::encode_project_info(self);
        if !project_info.is_empty() {
            tables.set(TableKind::ProjectInfo, project_info);
        }
        // Document-level georeference (minor 117). Written only when the
        // database holds one, so an ordinary document keeps its lower minor.
        let georeference = super::super::georeference::encode_georeference(self);
        if !georeference.is_empty() {
            tables.set(TableKind::Georeference, georeference);
        }
        // Dynamic text field hosts (minor 72). Written only when a consistent
        // row remains, so a document without fields never pays the gate.
        if let Some(fields) = crate::snapshot::field::encode_fields(self) {
            tables.set(TableKind::Fields, fields);
        }
        Ok(DocumentSnapshot {
            header,
            revision,
            models: self.model_records(),
            shards: self.shard_snapshots()?,
            tables,
            // Cloned `Arc`s, not copied bytes: one save shares the document's
            // texture buffers with the snapshot it hands to the store.
            textures: self.textures.clone(),
            resources: self.resources.clone(),
            resource_names: self.resource_names.clone(),
            resource_sources: self.resource_sources.clone(),
        })
    }
}
