//! The mirror table of modelled `.ymodel` table entry paths, kept in its own
//! module so `max_entry_bytes.rs` stays inside the code-size gate.

#![allow(unused_imports, unused_macros)]
use super::*;

/// Every table path this build models, and the kind it holds.
///
/// The list is a mirror of [`cad_db::table_entry`] and must be updated with it:
/// `TableKind` has no `ALL` constant here on purpose (the enumeration belongs to
/// `cad-db`, and `check-architecture.py` forbids this crate from editing it), so
/// the reverse map is written out and a table missing from it is refused by
/// [`unknown_live_entry`] rather than silently dropped.
pub(crate) const TABLE_ENTRIES: [(TableKind, &str); 60] = [
    (TableKind::Layers, "tables/layers.json"),
    (TableKind::Layouts, "tables/layouts.json"),
    (TableKind::Styles, "tables/styles.json"),
    (TableKind::DimStyles, "tables/dimstyles.json"),
    (TableKind::MLeaderStyles, "tables/mleaderstyles.json"),
    (TableKind::Linetypes, "tables/linetypes.json"),
    (TableKind::Scales, "tables/scales.json"),
    (TableKind::PlotSettings, "tables/plot-settings.json"),
    (TableKind::ExternalReferences, "tables/xrefs.json"),
    (TableKind::Blocks, "tables/blocks.json"),
    // The resource name ⇄ key mapping (ADR-0040 D4). A row array like every
    // other table; the payloads are the `resources/<kind>/<key>` entries.
    (TableKind::Resources, "tables/resources.json"),
    // Host-owned document metadata (ADR-0037 D11). Decoded as opaque rows: the
    // store never interprets a report, it only carries it across a save.
    (TableKind::Sources, "tables/sources.json"),
    (TableKind::Compat, "tables/compat.json"),
    // Shared BIM definitions (ADR-0042 D3). Opaque rows here too: `cad-db`'s
    // snapshot codec owns their shape and their budget.
    (TableKind::BimDefinitions, "tables/bim-definitions.json"),
    // BIM relation edges (ADR-0042 D3 tail/D12). Opaque rows: the endpoints use
    // the element `bim.source` key shape and the snapshot codec owns budgets.
    (TableKind::BimRelations, "tables/bim-relations.json"),
    // Document parameters (ADR-0043 D4). Opaque rows here: `cad-db`'s snapshot
    // codec owns the expression shape and its budgets.
    (TableKind::Parameters, "tables/parameters.json"),
    // Named parameter configurations (ADR-0043 P1). Opaque rows here: the
    // snapshot codec owns the overlay shape and its budgets.
    (TableKind::Configurations, "tables/configurations.json"),
    // P2 feature definitions and P3 in-context relations (opaque rows; the
    // snapshot codec owns their shapes and budgets).
    (TableKind::Features, "tables/features.json"),
    (TableKind::Relations, "tables/relations.json"),
    // Host-owned vendor semantics (ADR-0030 D7). Opaque rows here too: the host
    // owns the row shape, the store only carries it across a save.
    (TableKind::Vendor, "tables/vendor.json"),
    // Persisted entity groups. Opaque rows: the snapshot codec owns the row
    // shape and its member-identity rules.
    (TableKind::Groups, "tables/groups.json"),
    // Persisted named views (minor 18). Opaque rows like the other side tables:
    // `cad-db`'s snapshot codec owns the row shape and its strictness.
    (TableKind::Views, "tables/views.json"),
    // Imported source views/sheets/viewports (minor 58). Opaque rows: the
    // snapshot codec owns the metadata shape and the no-camera rule.
    (TableKind::SourceSurfaces, "tables/source-views.json"),
    // Document materials (minor 19). Opaque rows: the snapshot codec owns the
    // name/colour/assignment rules.
    (TableKind::Materials, "tables/materials.json"),
    (TableKind::Scenes, "tables/scenes.json"),
    (TableKind::Display, "tables/display.json"),
    // Persisted construction guides (minor 26). Opaque rows: the snapshot codec
    // owns the point/direction shape and the cap.
    (TableKind::Guides, "tables/guides.json"),
    // The optional section plane (minor 32). Opaque row: `cad-db`'s snapshot
    // codec owns the origin/normal/active shape.
    (TableKind::Sections, "tables/sections.json"),
    // Persisted 2D sketch constraints (minor 33; axis/coordinate rows minor 34). Opaque rows: `cad-app` owns
    // the relation shape.
    (TableKind::Constraints, "tables/constraints.json"),
    (TableKind::Mates, "tables/mates.json"),
    // Applied part-feature history (minor 38). Opaque rows: the session/`cad-app`
    // owns the order/target/input shape.
    (TableKind::FeatureHistory, "tables/feature-history.json"),
    (TableKind::DrawingBom, "tables/drawing-bom.json"),
    (
        TableKind::DrawingBomTemplate,
        "tables/drawing-bom-template.json",
    ),
    (
        TableKind::DrawingBomColumns,
        "tables/drawing-bom-columns.json",
    ),
    (TableKind::FeatureRollback, "tables/feature-rollback.json"),
    (TableKind::BomRollup, "tables/bom-rollup.json"),
    (TableKind::Weldment, "tables/weldment.json"),
    (TableKind::WeldmentFeatures, "tables/weldment-features.json"),
    (TableKind::WeldmentGussets, "tables/weldment-gussets.json"),
    (TableKind::WeldmentWelds, "tables/weldment-welds.json"),
    (TableKind::WeldmentProfiles, "tables/weldment-profiles.json"),
    (TableKind::WeldmentCutList, "tables/weldment-cutlist.json"),
    (
        TableKind::DrawingBomDerived,
        "tables/drawing-bom-derived.json",
    ),
    (TableKind::WeldmentSymbols, "tables/weldment-symbols.json"),
    (TableKind::BomTemplates, "tables/bom-templates.json"),
    // Dynamic text field hosts (minor 72). Opaque rows here: the snapshot codec
    // owns the row shape, template/span strictness and the host-text check.
    (TableKind::Fields, "tables/fields.json"),
    (TableKind::DrawingRevisions, "tables/drawing-revisions.json"),
    (
        TableKind::DrawingViewRotations,
        "tables/drawing-view-rotations.json",
    ),
    // Persisted model-document source-view records (minor 127). Opaque rows:
    // `cad-app` owns the row shape and the strict decoder.
    (
        TableKind::DrawingViewRecords,
        "tables/drawing-view-records.json",
    ),
    // Document-level rebar cover settings (minor 102). Opaque rows here:
    // `cad-db` owns the `{ distance, name }` row shape and validation.
    (TableKind::RebarCover, "tables/rebar-cover.json"),
    // Document-level project phase settings (minor 103). Opaque rows here:
    // `cad-db` owns the `{ active, phases }` row shape and validation.
    (TableKind::Phasing, "tables/phases.json"),
    // Document-level area color scheme (minor 104). Opaque rows here:
    // `cad-db` owns the `{ name, rules }` row shape and validation.
    (TableKind::ColorScheme, "tables/color-schemes.json"),
    // Document-level project worksets (minor 105). Opaque rows here:
    // `cad-db` owns the `{ active, worksets, assignments, synced_revision }`
    // row shape and validation.
    (TableKind::Worksets, "tables/worksets.json"),
    // Document-level view templates (minor 106). Opaque rows here: `cad-db`
    // owns the row-array shape and validation.
    (TableKind::ViewTemplates, "tables/view-templates.json"),
    // Document-level design options (minor 107). Opaque rows here: `cad-db`
    // owns the `{ active, options, assignments }` row shape and validation.
    (TableKind::DesignOptions, "tables/design-options.json"),
    // Document-level view filters (minor 108). Opaque rows here: `cad-db`
    // owns the row-array shape and validation.
    (TableKind::ViewFilters, "tables/view-filters.json"),
    // Document-level global parameters (minor 109). Opaque rows here: `cad-db`
    // owns the row-array shape, formula evaluation and stored-value validation.
    (TableKind::GlobalParameters, "tables/global-parameters.json"),
    // Document-level keynote library (minor 111). Opaque rows here: `cad-db`
    // owns the row-array shape and key/text validation.
    (TableKind::KeynoteLibrary, "tables/keynote-library.json"),
    // Document-level project information (minor 114). Opaque rows here:
    // `cad-db` owns the one-object-row shape and field validation.
    (TableKind::ProjectInfo, "tables/project-info.json"),
    // Document-level georeference (minor 117). Opaque rows here: `cad-db` owns
    // the one-object-row shape, the coordinate-system fields and validation.
    (TableKind::Georeference, "tables/georeference.json"),
];
