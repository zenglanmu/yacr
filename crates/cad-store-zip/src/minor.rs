//! The `manifest.format.minor` one document needs (ADR-0037 D13, ADR-0040 D12,
//! ADR-0042 D6/D3-tail).
//!
//! The version gate fires **before** any entry is decoded, so a minor is a
//! promise about the whole archive: writing a higher one than necessary makes an
//! older build refuse a file it could have opened. Features therefore pick the
//! level **per document**, never from [`cad_domain::ymodel::FORMAT_MINOR`]
//! directly:
//!
//! | the document has | minor | what a minor-4 reader misses |
//! |---|---|---|
//! | applied feature history (`tables/feature-history.json`) | `38` | the part history |
//! | editable drawing BOM (`tables/drawing-bom.json`) | `39` | the BOM rows |
//! | BOM column template (`tables/drawing-bom-template.json`) | `40` | the headers/widths/height |
//! | extra BOM columns (`tables/drawing-bom-columns.json`) | `41` | the key/header rows |
//! | rollback marker (`tables/feature-rollback.json`) | `42` | the applied-history cap |
//! | BOM roll-up (`tables/bom-rollup.json`) | `43` | the cross-sheet aggregate |
//! | weldment members (`tables/weldment.json`) | `44` | the member rows |
//! | weldment end caps (`tables/weldment-features.json`) | `45` | the cap rows |
//! | weldment gussets (`tables/weldment-gussets.json`) | `46` | the plate rows |
//! | weld beads (`tables/weldment-welds.json`) | `47` | the bead rows |
//! | weldment profiles (`tables/weldment-profiles.json`) | `48` | the section catalog |
//! | weldment cut list (`tables/weldment-cutlist.json`) | `49` | the derived rows |
//! | derived BOM columns (`tables/drawing-bom-derived.json`) | `50` | the formula rows |
//! | weldment end trims (`tables/weldment.json` rows with `end_trim`) | `51` | the angled ends |
//! | weld symbols (`tables/weldment-symbols.json`) | `53` | the symbol rows |
//! | named BOM templates (`tables/bom-templates.json`) | `54` | the preset rows |
//! | assembly mates (`tables/mates.json`) | `37` | the mate graph |
//! | POINT coordinate rows (`tables/constraints.json`) | `36` | the point drives |
//! | end-point coordinate rows (`tables/constraints.json`) | `35` | the end-point drives |
//! | axis/coordinate dimension rows (`tables/constraints.json`) | `34` | the drives |
//! | persisted 2D sketch constraints (`tables/constraints.json`) | `33` | the relation graph |
//! | section planes (`tables/sections.json`, scene `section`) | `32` | the cut plane |
//! | scene hidden-entity snapshots (`hidden` in `tables/scenes.json`) | `31` | the session-hidden ids |
//! | guide styling (`style` row in `tables/guides.json`) | `30` | the colour/dash style |
//! | scene soften-clear lists (`soften_cleared` in `tables/scenes.json`) | `29` | the clear-on-restore ids |
//! | scene soften snapshots (`soften` in `tables/scenes.json`) | `28` | the per-entity soften rows |
//! | guide point markers (`point`-only rows in `tables/guides.json`) | `27` | the point rows |
//! | construction guides (`tables/guides.json`) | `26` | the guide table |
//! | per-face material paints (`faces` in `tables/materials.json`) | `25` | the face-paint rows |
//! | scene display snapshots (`display` in `tables/scenes.json`) | `24` | the Shadows/Fog snapshot |
//! | scene tag snapshots (`tags` in `tables/scenes.json`) | `23` | the visible-tags snapshot |
//! | display settings (`tables/display.json`) | `22` | the Shadows/Fog record |
//! | a per-entity soften angle (minor 21) | `21` | `render_attributes.soften` |
//! | scenes (`tables/scenes.json`) | `20` | the scene table |
//! | document materials (`tables/materials.json`) | `19` | the paint table |
//! | persisted named views (`tables/views.json`) | `18` | the `VIEW` table |
//! | persisted entity groups (`tables/groups.json`) | `17` | the whole group table |
//! | block attributes (ADR-0055) | `14` | `cad:AttributeDefinition`, `cad:Insert.attributes` |
//! | host-owned vendor semantics (ADR-0030 D7) | `12` | `tables/vendor.json` |
//! | in-context relations (ADR-0043 P3) | `11` | `tables/relations.json` |
//! | feature definitions (ADR-0043 P2) | `10` | `tables/features.json` |
//! | a P1 expression node or configuration (ADR-0043 P1) | `9` | `neg`/`pow`/`fn`/`if` tags, `tables/configurations.json` |
//! | parameter rows or element bindings (ADR-0043) | `8` | `tables/parameters.json`, the element `params` block |
//! | BIM data (elements, definitions or **relations**) | `7` | the element `bim` block, `tables/bim-definitions.json`, `tables/bim-relations.json` |
//! | only bundled resources | `5` | `resources/<kind>/<key>`, `tables/resources.json`, the flag |
//! | neither | `4` | — |
//!
//! `15` (`cad:Text.mirrored`) and `17` (GROUP persistence) are owned by other
//! lanes; `16` stayed unused when 2D constraints finally landed at `33`, and
//! named views take `18`.
//!
//! `6` is the **read-only legacy** BIM tier: this build opens a minor-6 archive
//! (the writer that produced it had no relation table), but a resave stamps `7`.
//! Relations and the element/definition blocks are one release, so a BIM document
//! **without** relations is also written at `7` — a `≤6` reader would refuse it
//! for the element block anyway, so there is no lower tier to gain by splitting
//! them.
//!
//! The tiers are spelled out rather than nested as `if/else` on a single
//! `FORMAT_MINOR`, because the failure this module exists to prevent is exactly
//! "resources-only documents were stamped with the newest minor" (ADR-0042 D6
//! and risk 2). A unit test pins the top tier to `FORMAT_MINOR` so raising the
//! format constant without this table fails.

use cad_db::{DocumentSnapshot, TableKind};

/// A document with no minor-5, minor-6 or minor-7 feature.
pub(crate) const FORMAT_MINOR_PLAIN: u32 = 4;

/// A document that packs or maps external resources (ADR-0040 D12).
pub(crate) const FORMAT_MINOR_RESOURCES: u32 = 5;

/// The former BIM tier (minor 6): elements/definitions only, no relation table.
///
/// Still **read**; never written by this build (a resave stamps
/// [`FORMAT_MINOR_BIM`]). Kept as a named tier so the version chain is explicit.
pub(crate) const FORMAT_MINOR_BIM_ELEMENTS: u32 = 6;

/// A document that carries BIM data, with or without relation edges (ADR-0042
/// D6 and D3 tail: one release, so one minor).
pub(crate) const FORMAT_MINOR_BIM: u32 = 7;

/// A document that carries parameter rows or element bindings (ADR-0043 D11).
pub(crate) const FORMAT_MINOR_PARAMS: u32 = 8;

/// A document that uses a P1 expression node or a P1 configuration
/// (ADR-0043 P1).
pub(crate) const FORMAT_MINOR_EXPRESSIONS: u32 = 9;

/// A document that carries feature definitions (ADR-0043 P2).
pub(crate) const FORMAT_MINOR_FEATURES: u32 = 10;

/// A document that carries self-authored in-context relations (ADR-0043 P3).
pub(crate) const FORMAT_MINOR_RELATIONS: u32 = 11;

/// A document that carries host-owned vendor semantics rows (ADR-0030 D7).
pub(crate) const FORMAT_MINOR_VENDOR: u32 = 12;

/// A document that names an interface domain in `document.json` (ADR-0053 D2).
pub(crate) const FORMAT_MINOR_APPLICATION_DOMAIN: u32 = 13;

/// A document that carries block attributes (ADR-0055): an `ATTDEF` member or an
/// `INSERT` with values.
///
/// The definitions and values are both element-payload data, so the tier is
/// decided by [`DocumentSnapshot::has_block_attributes`] before the header-based
/// application-domain tier: a domain document with attributes must be written at
/// `14`, not `13`.
pub(crate) const FORMAT_MINOR_BLOCK_ATTRIBUTES: u32 = 14;

/// A document that carries the `cad:Text.mirrored` glyph flag (minor 15).
pub(crate) const FORMAT_MINOR_TEXT_MIRROR: u32 = 15;

/// Persisted entity groups (`tables/groups.json`); `16` is reserved for
/// ADR-0054 constraints.
pub(crate) const FORMAT_MINOR_GROUPS: u32 = 17;

/// A document that persists named views (`tables/views.json`).
pub(crate) const FORMAT_MINOR_NAMED_VIEWS: u32 = 18;

/// A document that carries document materials (`tables/materials.json`).
pub(crate) const FORMAT_MINOR_MATERIALS: u32 = 19;

/// A document that carries scenes (`tables/scenes.json`).
pub(crate) const FORMAT_MINOR_SCENES: u32 = 20;

/// A document with a per-entity soften angle (minor 21).
pub(crate) const FORMAT_MINOR_SOFTEN: u32 = 21;

/// A document with persisted display settings (minor 22).
pub(crate) const FORMAT_MINOR_DISPLAY: u32 = 22;

/// A document whose scenes capture visible tags/layers (minor 23).
pub(crate) const FORMAT_MINOR_SCENE_TAGS: u32 = 23;

/// A document whose scenes capture the Shadows/Fog record (minor 24).
pub(crate) const FORMAT_MINOR_SCENE_DISPLAY: u32 = 24;

/// A document with per-face material paints (minor 25).
pub(crate) const FORMAT_MINOR_MATERIAL_FACES: u32 = 25;

/// A document with persisted construction guides (minor 26).
pub(crate) const FORMAT_MINOR_GUIDES: u32 = 26;

/// A document with point guide markers (minor 27).
pub(crate) const FORMAT_MINOR_GUIDE_POINTS: u32 = 27;

/// A document whose scenes capture explicit soften angles (minor 28).
pub(crate) const FORMAT_MINOR_SCENE_SOFTEN: u32 = 28;

/// A document whose scenes clear non-explicit soften on restore (minor 29).
pub(crate) const FORMAT_MINOR_SCENE_SOFTEN_CLEARED: u32 = 29;

/// A document with a non-default guide style (minor 30).
pub(crate) const FORMAT_MINOR_GUIDE_STYLE: u32 = 30;

/// A document whose scenes capture session-hidden top-level entities (minor 31).
pub(crate) const FORMAT_MINOR_SCENE_HIDDEN: u32 = 31;

/// A document with a section plane or a scene section capture (minor 32).
pub(crate) const FORMAT_MINOR_SECTION: u32 = 32;

/// A document with persisted 2D sketch constraints (minor 33); axis/coordinate
/// dimensions take minor 34.
pub(crate) const FORMAT_MINOR_CONSTRAINTS: u32 = 33;

/// Axis/coordinate driving dimensions in the constraint table (minor 34).
pub(crate) const FORMAT_MINOR_COORDINATE_DIMENSIONS: u32 = 34;

/// End-point coordinate dimensions in the constraint table (minor 35).
pub(crate) const FORMAT_MINOR_ENDPOINT_COORDINATES: u32 = 35;

/// POINT-entity coordinate dimensions (minor 36).
pub(crate) const FORMAT_MINOR_POINT_COORDINATES: u32 = 36;

/// Persisted assembly mates (minor 37).
pub(crate) const FORMAT_MINOR_MATES: u32 = 37;

/// Applied part-feature history (minor 38).
pub(crate) const FORMAT_MINOR_FEATURE_HISTORY: u32 = 38;

/// Editable drawing BOM rows (minor 39).
pub(crate) const FORMAT_MINOR_DRAWING_BOM: u32 = 39;

/// A non-default BOM column template (minor 40).
pub(crate) const FORMAT_MINOR_DRAWING_BOM_TEMPLATE: u32 = 40;

/// Document-defined extra BOM columns (minor 41).
pub(crate) const FORMAT_MINOR_DRAWING_BOM_COLUMNS: u32 = 41;

/// The applied-history rollback marker (minor 42).
pub(crate) const FORMAT_MINOR_FEATURE_ROLLBACK: u32 = 42;

/// Cross-sheet BOM roll-up tables (minor 43).
pub(crate) const FORMAT_MINOR_BOM_ROLLUP: u32 = 43;

/// Weldment structural members (minor 44).
pub(crate) const FORMAT_MINOR_WELDMENT: u32 = 44;

/// Weldment end caps (minor 45).
pub(crate) const FORMAT_MINOR_WELDMENT_FEATURES: u32 = 45;

/// Weldment gussets (minor 46).
pub(crate) const FORMAT_MINOR_WELDMENT_GUSSETS: u32 = 46;

/// Weldment weld beads (minor 47).
pub(crate) const FORMAT_MINOR_WELDMENT_WELDS: u32 = 47;

/// Weldment section catalog (minor 48).
pub(crate) const FORMAT_MINOR_WELDMENT_PROFILES: u32 = 48;

/// Derived weldment cut list (minor 49).
pub(crate) const FORMAT_MINOR_WELDMENT_CUTLIST: u32 = 49;

/// Derived BOM columns (minor 50).
pub(crate) const FORMAT_MINOR_DRAWING_BOM_DERIVED: u32 = 50;

/// Weldment member end trims (minor 51).
pub(crate) const FORMAT_MINOR_WELDMENT_END_TRIM: u32 = 51;

/// Weld symbols (minor 53).
pub(crate) const FORMAT_MINOR_WELDMENT_SYMBOLS: u32 = 53;

/// Named BOM templates (minor 54).
pub(crate) const FORMAT_MINOR_BOM_TEMPLATES: u32 = 54;

/// Per-target feature rollback markers (minor 52).
pub(crate) const FORMAT_MINOR_FEATURE_ROLLBACK_MULTI: u32 = 52;
const _: () = assert!(FORMAT_MINOR_DRAWING_BOM + 1 == FORMAT_MINOR_DRAWING_BOM_TEMPLATE);
const _: () = assert!(FORMAT_MINOR_FEATURE_HISTORY + 1 == FORMAT_MINOR_DRAWING_BOM);
const _: () = assert!(FORMAT_MINOR_MATES + 1 == FORMAT_MINOR_FEATURE_HISTORY);
const _: () = assert!(FORMAT_MINOR_CONSTRAINTS + 1 == FORMAT_MINOR_COORDINATE_DIMENSIONS);
const _: () = assert!(FORMAT_MINOR_COORDINATE_DIMENSIONS + 1 == FORMAT_MINOR_ENDPOINT_COORDINATES);

// The chain is a compile-time fact, not a convention: a future tier inserted in
// the middle cannot silently leave the constants out of order. `16` is an unused
// gap, so the top tiers are checked by explicit offsets.
const _: () = assert!(FORMAT_MINOR_BLOCK_ATTRIBUTES + 1 == FORMAT_MINOR_TEXT_MIRROR);
const _: () = assert!(FORMAT_MINOR_GROUPS == FORMAT_MINOR_BLOCK_ATTRIBUTES + 3);
const _: () = assert!(FORMAT_MINOR_NAMED_VIEWS == FORMAT_MINOR_BLOCK_ATTRIBUTES + 4);
const _: () = assert!(FORMAT_MINOR_MATERIALS == FORMAT_MINOR_NAMED_VIEWS + 1);
const _: () = assert!(FORMAT_MINOR_SCENES == FORMAT_MINOR_MATERIALS + 1);
const _: () = assert!(FORMAT_MINOR_SOFTEN == FORMAT_MINOR_SCENES + 1);
const _: () = assert!(FORMAT_MINOR_DISPLAY == FORMAT_MINOR_SOFTEN + 1);
const _: () = assert!(FORMAT_MINOR_SCENE_TAGS == FORMAT_MINOR_DISPLAY + 1);
const _: () = assert!(FORMAT_MINOR_SCENE_DISPLAY == FORMAT_MINOR_SCENE_TAGS + 1);
const _: () = assert!(FORMAT_MINOR_MATERIAL_FACES == FORMAT_MINOR_SCENE_DISPLAY + 1);
const _: () = assert!(FORMAT_MINOR_GUIDES == FORMAT_MINOR_MATERIAL_FACES + 1);
const _: () = assert!(FORMAT_MINOR_GUIDE_POINTS == FORMAT_MINOR_GUIDES + 1);
const _: () = assert!(FORMAT_MINOR_SCENE_SOFTEN == FORMAT_MINOR_GUIDE_POINTS + 1);
const _: () = assert!(FORMAT_MINOR_SCENE_SOFTEN_CLEARED == FORMAT_MINOR_SCENE_SOFTEN + 1);
const _: () = assert!(FORMAT_MINOR_GUIDE_STYLE == FORMAT_MINOR_SCENE_SOFTEN_CLEARED + 1);
const _: () = assert!(FORMAT_MINOR_SCENE_HIDDEN == FORMAT_MINOR_GUIDE_STYLE + 1);
const _: () = assert!(FORMAT_MINOR_SECTION == FORMAT_MINOR_SCENE_HIDDEN + 1);
const _: () = assert!(FORMAT_MINOR_CONSTRAINTS == FORMAT_MINOR_SECTION + 1);
const _: () = assert!(FORMAT_MINOR_APPLICATION_DOMAIN + 1 == FORMAT_MINOR_BLOCK_ATTRIBUTES);
const _: () = assert!(FORMAT_MINOR_VENDOR + 1 == FORMAT_MINOR_APPLICATION_DOMAIN);
const _: () = assert!(FORMAT_MINOR_RELATIONS + 1 == FORMAT_MINOR_VENDOR);
const _: () = assert!(FORMAT_MINOR_FEATURES + 1 == FORMAT_MINOR_RELATIONS);
const _: () = assert!(FORMAT_MINOR_EXPRESSIONS + 1 == FORMAT_MINOR_FEATURES);
const _: () = assert!(FORMAT_MINOR_PARAMS + 1 == FORMAT_MINOR_EXPRESSIONS);
const _: () = assert!(FORMAT_MINOR_BIM + 1 == FORMAT_MINOR_PARAMS);
const _: () = assert!(FORMAT_MINOR_BIM_ELEMENTS + 1 == FORMAT_MINOR_BIM);
const _: () = assert!(FORMAT_MINOR_RESOURCES + 1 == FORMAT_MINOR_BIM_ELEMENTS);
const _: () = assert!(FORMAT_MINOR_PLAIN + 1 == FORMAT_MINOR_RESOURCES);

/// The `manifest.format.minor` this document needs.
///
/// `has_bim` is [`DocumentSnapshot::has_bim`] — `cad-db` owns that predicate
/// (definitions table, relation table or any element `bim` block), so this crate
/// never names the element `bim` field or the relation table path. The resource
/// tier here is about archive entries and the header flag, both of which the
/// store already models.
pub(crate) fn document_minor(snapshot: &DocumentSnapshot) -> u32 {
    if snapshot.has_bom_templates() {
        return FORMAT_MINOR_BOM_TEMPLATES;
    }
    if snapshot.has_weldment_symbols() {
        return FORMAT_MINOR_WELDMENT_SYMBOLS;
    }
    if snapshot.has_feature_rollback() && snapshot.feature_rollback_has_targets() {
        return FORMAT_MINOR_FEATURE_ROLLBACK_MULTI;
    }
    if snapshot.has_weldment_end_trim() {
        return FORMAT_MINOR_WELDMENT_END_TRIM;
    }
    if snapshot.has_drawing_bom_derived() {
        return FORMAT_MINOR_DRAWING_BOM_DERIVED;
    }
    if snapshot.has_weldment_cutlist() {
        return FORMAT_MINOR_WELDMENT_CUTLIST;
    }
    if snapshot.has_weldment_profiles() {
        return FORMAT_MINOR_WELDMENT_PROFILES;
    }
    if snapshot.has_weldment_welds() {
        return FORMAT_MINOR_WELDMENT_WELDS;
    }
    if snapshot.has_weldment_gussets() {
        return FORMAT_MINOR_WELDMENT_GUSSETS;
    }
    if snapshot.has_weldment_features() {
        return FORMAT_MINOR_WELDMENT_FEATURES;
    }
    if snapshot.has_weldment() {
        return FORMAT_MINOR_WELDMENT;
    }
    if snapshot.has_bom_rollup() {
        return FORMAT_MINOR_BOM_ROLLUP;
    }
    if snapshot.has_feature_rollback() {
        return FORMAT_MINOR_FEATURE_ROLLBACK;
    }
    if snapshot.has_drawing_bom_columns() {
        return FORMAT_MINOR_DRAWING_BOM_COLUMNS;
    }
    if snapshot.has_drawing_bom_template() {
        return FORMAT_MINOR_DRAWING_BOM_TEMPLATE;
    }
    if snapshot.has_drawing_bom() {
        return FORMAT_MINOR_DRAWING_BOM;
    }
    if snapshot.has_feature_history() {
        return FORMAT_MINOR_FEATURE_HISTORY;
    }
    if snapshot.has_mates() {
        return FORMAT_MINOR_MATES;
    }
    if snapshot.has_point_coordinate_dimensions() {
        return FORMAT_MINOR_POINT_COORDINATES;
    }
    // End-point coordinates are the next tier.
    if snapshot.has_endpoint_coordinate_dimensions() {
        return FORMAT_MINOR_ENDPOINT_COORDINATES;
    }
    // Axis/coordinate dimensions are the next tier: a minor-33 reader would
    // refuse the unknown row kinds rather than silently dropping the drive.
    if snapshot.has_coordinate_dimensions() {
        return FORMAT_MINOR_COORDINATE_DIMENSIONS;
    }
    // Persisted constraints are the next tier: a minor-32 reader refuses the
    // unknown `tables/constraints.json` path rather than dropping the graph.
    if snapshot.has_constraints() {
        return FORMAT_MINOR_CONSTRAINTS;
    }
    // A section plane (or a scene's section capture) is the next tier.
    if snapshot.has_sections() || snapshot.has_scene_section() {
        return FORMAT_MINOR_SECTION;
    }
    // Scene hidden snapshots are the next tier: a minor-30 reader would refuse
    // the unknown `hidden` key rather than restore the wrong hidden state.
    if snapshot.has_scene_hidden() {
        return FORMAT_MINOR_SCENE_HIDDEN;
    }
    // A guide style row is the next tier: a minor-29 reader would refuse the
    // unknown `style` row rather than draw guides with the wrong colour/dash.
    if snapshot.has_guide_style() {
        return FORMAT_MINOR_GUIDE_STYLE;
    }
    // Scene soften-clear lists are the next tier: a minor-28 reader would
    // refuse the unknown `soften_cleared` key rather than leave a stale soften.
    if snapshot.has_scene_soften_cleared() {
        return FORMAT_MINOR_SCENE_SOFTEN_CLEARED;
    }
    // Explicit soften snapshots are the next tier: a minor-27 reader would refuse
    // the unknown `soften` row key rather than drop the snapshot.
    if snapshot.has_scene_soften() {
        return FORMAT_MINOR_SCENE_SOFTEN;
    }
    // Guide point markers are the next tier: a minor-26 reader would refuse the
    // point row shape rather than drop the marker.
    if snapshot.has_guide_points() {
        return FORMAT_MINOR_GUIDE_POINTS;
    }
    // Construction guides are the next tier: a minor-25 reader would refuse
    // the `tables/guides.json` path rather than drop the guides.
    if snapshot.has_guides() {
        return FORMAT_MINOR_GUIDES;
    }
    // Per-face paints are the next tier: a minor-24 reader would refuse the
    // unknown `faces` key rather than drop the face paint.
    if snapshot.has_face_materials() {
        return FORMAT_MINOR_MATERIAL_FACES;
    }
    // Scene display snapshots are the next tier: a minor-23 reader would
    // refuse the unknown `display` row key rather than restore the wrong sun/fog.
    if snapshot.has_scene_display() {
        return FORMAT_MINOR_SCENE_DISPLAY;
    }
    // Tag snapshots are the next tier: a minor-22 reader would refuse the
    // unknown `tags` row key rather than restore the wrong visibility.
    if snapshot.has_scene_tags() {
        return FORMAT_MINOR_SCENE_TAGS;
    }
    // Display settings are the next tier.
    if snapshot.has_display_settings() {
        return FORMAT_MINOR_DISPLAY;
    }
    // Soften is the next tier: a minor-20 reader refuses the unknown
    // `render_attributes.soften` key rather than drawing hard edges.
    if snapshot.has_soften() {
        return FORMAT_MINOR_SOFTEN;
    }
    // Scenes come next: a minor-19 reader refuses the `tables/scenes.json`
    // path rather than dropping the scenes.
    if snapshot.has_scenes() {
        return FORMAT_MINOR_SCENES;
    }
    // Materials come next: a minor-18 reader refuses `tables/materials.json`
    // rather than dropping the paint.
    if snapshot.has_materials() {
        return FORMAT_MINOR_MATERIALS;
    }
    // Named views are the next tier and can coexist with any other feature, so
    // they decide next: a minor-17 reader refuses the `tables/views.json` path
    // (`unsupported_minor`) rather than dropping the user's saved views.
    if snapshot.has_named_views() {
        return FORMAT_MINOR_NAMED_VIEWS;
    }
    // Groups are the newest tier and can coexist with every other feature
    // (including block attributes and a named interface domain), so they decide
    // first: a pre-17 reader refuses an unknown table path rather than dropping
    // the group rows.
    if snapshot.has_groups() {
        return FORMAT_MINOR_GROUPS;
    }
    // The glyph-mirror flag is element-payload data and can coexist with every
    // other feature, so it decides next: a minor-14 reader refuses the unknown
    // `cad:Text.mirrored` key, and a document that also has block attributes
    // must still be stamped 15.
    if snapshot.has_mirrored_text() {
        return FORMAT_MINOR_TEXT_MIRROR;
    }
    // Block attributes are the next newest tier and can coexist with any other
    // feature (including a named interface domain), so they decide next: a
    // minor-13 reader would refuse the `cad:AttributeDefinition` class or the
    // insert `attributes` array, and a domain-bearing document would otherwise
    // be stamped 13 and lose them on the reader side.
    if snapshot.has_block_attributes() {
        return FORMAT_MINOR_BLOCK_ATTRIBUTES;
    }
    // A named interface domain is a `document.json` scalar: a minor-12 reader
    // would refuse the unknown header key, so it decides before every
    // table-based tier.
    if snapshot.header.application_domain.is_some() {
        return FORMAT_MINOR_APPLICATION_DOMAIN;
    }
    // The vendor tier is about a host-owned table only: no geometry, no element
    // block. An empty (or absent) table is not a vendor document, so an ordinary
    // `.ymodel` never pays the minor-12 gate.
    if snapshot
        .tables
        .get(TableKind::Vendor)
        .is_some_and(|rows| !rows.is_empty())
    {
        return FORMAT_MINOR_VENDOR;
    }
    if snapshot.has_relations() {
        return FORMAT_MINOR_RELATIONS;
    }
    if snapshot.has_features() {
        return FORMAT_MINOR_FEATURES;
    }
    // P1 expression tags need their own tier: a minor-8 reader would refuse the
    // unknown tag as a malformed document instead of `unsupported_minor`. The
    // configuration table shares the tier (both landed in P1).
    if snapshot.has_p1_params() || snapshot.has_configurations() {
        return FORMAT_MINOR_EXPRESSIONS;
    }
    // Parameters are the newest P0 tier and imply nothing about BIM: a document
    // may carry both, and minor 8 is the only level that models the table and
    // the element `params` block.
    if snapshot.has_params() {
        return FORMAT_MINOR_PARAMS;
    }
    if snapshot.has_bim() {
        return FORMAT_MINOR_BIM;
    }
    // The resource tier: a payload, the mapping table (**even an empty one**), or
    // the self-containment flag in `document.json`. The table, not the payload
    // count, decides — the writer emits `tables/resources.json` whenever the
    // snapshot holds it, and a minor-4 reader refuses a table path it does not
    // model.
    let has_resource_table = snapshot.tables.get(TableKind::Resources).is_some();
    if snapshot.header.embed_resources || !snapshot.resources.is_empty() || has_resource_table {
        return FORMAT_MINOR_RESOURCES;
    }
    FORMAT_MINOR_PLAIN
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The top tier is the format constant, not an independent number.
    #[test]
    fn the_top_tier_is_the_format_minor() {
        assert_eq!(FORMAT_MINOR_BOM_TEMPLATES, cad_domain::ymodel::FORMAT_MINOR);
        assert_eq!(
            FORMAT_MINOR_WELDMENT_SYMBOLS,
            FORMAT_MINOR_BOM_TEMPLATES - 1
        );
        assert_eq!(
            FORMAT_MINOR_FEATURE_ROLLBACK_MULTI,
            FORMAT_MINOR_WELDMENT_SYMBOLS - 1
        );
        assert_eq!(
            FORMAT_MINOR_WELDMENT_END_TRIM,
            FORMAT_MINOR_FEATURE_ROLLBACK_MULTI - 1
        );
        assert_eq!(
            FORMAT_MINOR_DRAWING_BOM_DERIVED,
            FORMAT_MINOR_WELDMENT_END_TRIM - 1
        );
        assert_eq!(
            FORMAT_MINOR_WELDMENT_CUTLIST,
            FORMAT_MINOR_DRAWING_BOM_DERIVED - 1
        );
        assert_eq!(
            FORMAT_MINOR_WELDMENT_PROFILES,
            FORMAT_MINOR_WELDMENT_CUTLIST - 1
        );
        assert_eq!(
            FORMAT_MINOR_WELDMENT_WELDS,
            FORMAT_MINOR_WELDMENT_PROFILES - 1
        );
        assert_eq!(
            FORMAT_MINOR_WELDMENT_GUSSETS,
            FORMAT_MINOR_WELDMENT_WELDS - 1
        );
        assert_eq!(
            FORMAT_MINOR_WELDMENT_FEATURES,
            FORMAT_MINOR_WELDMENT_GUSSETS - 1
        );
        assert_eq!(FORMAT_MINOR_WELDMENT, FORMAT_MINOR_WELDMENT_FEATURES - 1);
        assert_eq!(FORMAT_MINOR_BOM_ROLLUP, FORMAT_MINOR_WELDMENT - 1);
        assert_eq!(FORMAT_MINOR_FEATURE_ROLLBACK, FORMAT_MINOR_BOM_ROLLUP - 1);
        assert_eq!(
            FORMAT_MINOR_DRAWING_BOM_COLUMNS,
            FORMAT_MINOR_FEATURE_ROLLBACK - 1
        );
        assert_eq!(
            FORMAT_MINOR_DRAWING_BOM_TEMPLATE,
            FORMAT_MINOR_DRAWING_BOM_COLUMNS - 1
        );
        assert_eq!(
            FORMAT_MINOR_DRAWING_BOM,
            FORMAT_MINOR_DRAWING_BOM_TEMPLATE - 1
        );
        assert_eq!(FORMAT_MINOR_FEATURE_HISTORY, FORMAT_MINOR_DRAWING_BOM - 1);
        assert_eq!(FORMAT_MINOR_MATES, FORMAT_MINOR_FEATURE_HISTORY - 1);
        assert_eq!(FORMAT_MINOR_POINT_COORDINATES, FORMAT_MINOR_MATES - 1);
        assert_eq!(
            FORMAT_MINOR_ENDPOINT_COORDINATES,
            FORMAT_MINOR_POINT_COORDINATES - 1
        );
        assert_eq!(
            FORMAT_MINOR_COORDINATE_DIMENSIONS,
            FORMAT_MINOR_ENDPOINT_COORDINATES - 1
        );
        assert_eq!(
            FORMAT_MINOR_CONSTRAINTS,
            FORMAT_MINOR_COORDINATE_DIMENSIONS - 1
        );
        assert_eq!(FORMAT_MINOR_SECTION, FORMAT_MINOR_CONSTRAINTS - 1);
        assert_eq!(FORMAT_MINOR_SCENE_HIDDEN, FORMAT_MINOR_SECTION - 1);
        assert_eq!(
            FORMAT_MINOR_SCENE_SOFTEN,
            FORMAT_MINOR_SCENE_SOFTEN_CLEARED - 1
        );
        assert_eq!(FORMAT_MINOR_GUIDE_POINTS, FORMAT_MINOR_SCENE_SOFTEN - 1);
        assert_eq!(FORMAT_MINOR_GUIDES, FORMAT_MINOR_GUIDE_POINTS - 1);
        assert_eq!(FORMAT_MINOR_MATERIAL_FACES, FORMAT_MINOR_GUIDES - 1);
        assert_eq!(FORMAT_MINOR_SCENE_DISPLAY, FORMAT_MINOR_MATERIAL_FACES - 1);
        assert_eq!(FORMAT_MINOR_SCENE_TAGS, FORMAT_MINOR_SCENE_DISPLAY - 1);
        assert_eq!(FORMAT_MINOR_DISPLAY, FORMAT_MINOR_SCENE_TAGS - 1);
        assert_eq!(FORMAT_MINOR_DISPLAY, FORMAT_MINOR_SOFTEN + 1);
        assert_eq!(FORMAT_MINOR_SOFTEN, FORMAT_MINOR_SCENES + 1);
        assert_eq!(FORMAT_MINOR_SCENES, FORMAT_MINOR_MATERIALS + 1);
        assert_eq!(FORMAT_MINOR_MATERIALS, FORMAT_MINOR_NAMED_VIEWS + 1);
        assert_eq!(FORMAT_MINOR_NAMED_VIEWS, FORMAT_MINOR_BLOCK_ATTRIBUTES + 4);
        assert_eq!(FORMAT_MINOR_GROUPS, FORMAT_MINOR_BLOCK_ATTRIBUTES + 3);
        assert_eq!(FORMAT_MINOR_TEXT_MIRROR, FORMAT_MINOR_BLOCK_ATTRIBUTES + 1);
        assert_eq!(
            FORMAT_MINOR_BLOCK_ATTRIBUTES,
            FORMAT_MINOR_APPLICATION_DOMAIN + 1
        );
        assert_eq!(FORMAT_MINOR_APPLICATION_DOMAIN, FORMAT_MINOR_VENDOR + 1);
        assert_eq!(FORMAT_MINOR_VENDOR, FORMAT_MINOR_RELATIONS + 1);
        assert_eq!(FORMAT_MINOR_RELATIONS, FORMAT_MINOR_FEATURES + 1);
        assert_eq!(FORMAT_MINOR_FEATURES, FORMAT_MINOR_EXPRESSIONS + 1);
        assert_eq!(FORMAT_MINOR_EXPRESSIONS, FORMAT_MINOR_PARAMS + 1);
        assert_eq!(FORMAT_MINOR_PARAMS, FORMAT_MINOR_BIM + 1);
        assert_eq!(FORMAT_MINOR_BIM, FORMAT_MINOR_BIM_ELEMENTS + 1);
        assert_eq!(FORMAT_MINOR_BIM_ELEMENTS, FORMAT_MINOR_RESOURCES + 1);
        assert_eq!(FORMAT_MINOR_RESOURCES, FORMAT_MINOR_PLAIN + 1);
    }
}
