//! Parsing `.ymodel` bytes into a [`cad_db::DocumentSnapshot`] (ADR-0037 D11/D13).
//!
//! An archive is untrusted input, so the order is fixed and deliberate:
//!
//! 1. `manifest.json` is read first — nothing else can be interpreted without it
//!    — and the **version gate** runs immediately: a newer `format.read` is
//!    [`markers::UNSUPPORTED_VERSION`] and a newer `format.minor` is
//!    [`markers::UNSUPPORTED_MINOR`], both before any other entry is touched.
//!    Opening a newer minor and re-saving it would silently drop the fields this
//!    build does not model (D11).
//! 2. Every entry the manifest lists is checked against the archive: it must
//!    exist, its zip CRC and stored length must equal the recorded ones, and a
//!    modelled entry must be a `Stored` zip entry (O(1), from the central
//!    directory).
//! 3. Every entry this build models is then decoded: the stored payload's
//!    `sha256_c` and `len_c` are verified first, the frame's declared size is
//!    compared with `len`, and the logical bytes are checked against `sha256`.
//! 4. Entries that are **not** listed, or listed with `foreign: true`, are never
//!    opened. They are reported as `foreign_entries` and preserved by the next
//!    save.
//!
//! # Document textures
//!
//! A listed `textures/<key>` entry is a modelled binary resource (ADR-0038 D4): the
//! key must be the canonical `<32 lowercase hex>.png|.jpg` form, and the bytes go
//! through the same `len`/SHA-256/CRC verification as every other entry before
//! they enter [`cad_db::DocumentSnapshot::textures`]. An **unlisted** `textures/...`
//! entry is not special-cased: it is a foreign entry and is preserved verbatim, so
//! a document written by another tool keeps its blobs.
//!
//! # `sha256_c` and what this build verifies
//!
//! Every entry this build **encodes** is a zip `Stored` entry, so its stored
//! payload **is** a buffer the writer holds and hashes: `sha256_c` is recorded for
//! every modelled entry and verified here **before** the payload is decoded. For a
//! `codec: "zstd"` entry the check is: stored bytes hash to `sha256_c` and their
//! length is `len_c`, the frame declares exactly `len` (`manifest.json`'s logical
//! length), decoding into a `len`-sized slice writes exactly `len`, and those
//! logical bytes hash to `sha256`. A `codec: "raw"` entry skips the frame (its
//! stored bytes are its logical bytes) but runs the same `sha256`/`len` checks.
//! `codec: "opaque"` entries are foreign and never decoded; the central directory
//! checks in step 2 (`crc`, `len_c`, and for foreign entries `len`) still refuse a
//! corrupted blob.
//!
//! The frame's declared content size is compared with `len` **before any block is
//! decoded**, and the output buffer is allocated at exactly `len`, so a header
//! that lies about its size cannot drive the allocation. The reader never uses a
//! streaming `read_to_end` here: that is what would let a lying frame grow the
//! buffer.
#![allow(unused_imports, unused_macros)]
use crate::codec;
use crate::json::{malformed, sha256_hex, Reader};
use crate::manifest::{probe_format, Codec, EntryRecord, Manifest};
use crate::models::models_from_value;
use crate::resources::{self, resource_entry};
use crate::MANIFEST_ENTRY;
use cad_db::{
    table_entry, DocumentSnapshot, ElementSnapshot, FormatVersion, LoadedDocument, ModelRecord,
    ShardSnapshot, StoreError, TableKind, TableSnapshot, CLASSES_ENTRY, DOCUMENT_ENTRY,
    MODELS_ENTRY,
};
use cad_domain::ymodel::{
    markers, DocumentHeader, IdKind, ModelKey, PersistentId, PersistentIdOf, Shard, FORMAT_MINOR,
    FORMAT_READ,
};
use cad_domain::{BundledKind, EntityId, Revision};
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};
use std::io::{Cursor, Read};
use std::sync::Arc;
use zip::{CompressionMethod, ZipArchive};
#[cfg(test)]
mod tests {
    use super::*;
    use cad_domain::LayoutId;
    #[test]
    fn the_table_reverse_map_covers_every_kind_it_names() {
        for (kind, path) in TABLE_ENTRIES {
            assert_eq!(table_entry(kind), path);
            assert_eq!(table_kind_for_entry(path), Some(kind));
        }
        assert_eq!(table_kind_for_entry("tables/unknown.json"), None);
    }
    /// The mirror is checked against an **explicit** list of every `TableKind`.
    ///
    /// `the_table_reverse_map_covers_every_kind_it_names` derives its cases from
    /// `TABLE_ENTRIES` itself, so a new `TableKind` with no mirror row would be
    /// invisible to it. This test names the closed set by hand: adding a variant
    /// without a `TABLE_ENTRIES` row (and therefore without a reader entry) fails
    /// here instead of being silently refused at load time.
    #[test]
    fn every_table_kind_variant_has_a_reader_mirror_entry() {
        let kinds = [
            TableKind::Layers,
            TableKind::Layouts,
            TableKind::Styles,
            TableKind::DimStyles,
            TableKind::MLeaderStyles,
            TableKind::Linetypes,
            TableKind::Scales,
            TableKind::PlotSettings,
            TableKind::ExternalReferences,
            TableKind::Blocks,
            TableKind::Resources,
            TableKind::Sources,
            TableKind::Compat,
            TableKind::BimDefinitions,
            TableKind::BimRelations,
            TableKind::Parameters,
            TableKind::Configurations,
            TableKind::Features,
            TableKind::Relations,
            TableKind::Vendor,
            TableKind::Groups,
            TableKind::Views,
            TableKind::SourceSurfaces,
            TableKind::Materials,
            TableKind::Scenes,
            TableKind::Display,
            TableKind::Guides,
            TableKind::Sections,
            TableKind::Constraints,
            TableKind::Mates,
            TableKind::FeatureHistory,
            TableKind::DrawingBom,
            TableKind::DrawingBomTemplate,
            TableKind::DrawingBomColumns,
            TableKind::FeatureRollback,
            TableKind::BomRollup,
            TableKind::Weldment,
            TableKind::WeldmentFeatures,
            TableKind::WeldmentGussets,
            TableKind::WeldmentWelds,
            TableKind::WeldmentProfiles,
            TableKind::WeldmentCutList,
            TableKind::DrawingBomDerived,
            TableKind::WeldmentSymbols,
            TableKind::BomTemplates,
            TableKind::Fields,
            TableKind::DrawingRevisions,
            TableKind::DrawingViewRotations,
            TableKind::DrawingViewRecords,
            TableKind::RebarCover,
            TableKind::Phasing,
            TableKind::ColorScheme,
            TableKind::Worksets,
            TableKind::ViewTemplates,
            TableKind::DesignOptions,
            TableKind::ViewFilters,
            TableKind::GlobalParameters,
            TableKind::KeynoteLibrary,
            TableKind::ProjectInfo,
            TableKind::Georeference,
        ];
        let mut paths = std::collections::BTreeSet::new();
        for kind in kinds {
            // Exhaustive match: a new `TableKind` variant is a *compile* error
            // here, so the author must add it to this list (and then the length
            // assertion below demands the matching `TABLE_ENTRIES` row).
            let name = match kind {
                TableKind::Layers => "Layers",
                TableKind::Layouts => "Layouts",
                TableKind::Styles => "Styles",
                TableKind::DimStyles => "DimStyles",
                TableKind::MLeaderStyles => "MLeaderStyles",
                TableKind::Linetypes => "Linetypes",
                TableKind::Scales => "Scales",
                TableKind::PlotSettings => "PlotSettings",
                TableKind::ExternalReferences => "ExternalReferences",
                TableKind::Blocks => "Blocks",
                TableKind::Resources => "Resources",
                TableKind::Sources => "Sources",
                TableKind::Compat => "Compat",
                TableKind::BimDefinitions => "BimDefinitions",
                TableKind::BimRelations => "BimRelations",
                TableKind::Parameters => "Parameters",
                TableKind::Configurations => "Configurations",
                TableKind::Features => "Features",
                TableKind::Relations => "Relations",
                TableKind::Vendor => "Vendor",
                TableKind::Groups => "Groups",
                TableKind::Views => "Views",
                TableKind::SourceSurfaces => "SourceSurfaces",
                TableKind::Materials => "Materials",
                TableKind::Scenes => "Scenes",
                TableKind::Display => "Display",
                TableKind::Guides => "Guides",
                TableKind::Sections => "Sections",
                TableKind::Constraints => "Constraints",
                TableKind::Mates => "Mates",
                TableKind::FeatureHistory => "FeatureHistory",
                TableKind::DrawingBom => "DrawingBom",
                TableKind::DrawingBomTemplate => "DrawingBomTemplate",
                TableKind::DrawingBomColumns => "DrawingBomColumns",
                TableKind::FeatureRollback => "FeatureRollback",
                TableKind::BomRollup => "BomRollup",
                TableKind::Weldment => "Weldment",
                TableKind::WeldmentFeatures => "WeldmentFeatures",
                TableKind::WeldmentGussets => "WeldmentGussets",
                TableKind::WeldmentWelds => "WeldmentWelds",
                TableKind::WeldmentProfiles => "WeldmentProfiles",
                TableKind::WeldmentCutList => "WeldmentCutList",
                TableKind::DrawingBomDerived => "DrawingBomDerived",
                TableKind::WeldmentSymbols => "WeldmentSymbols",
                TableKind::BomTemplates => "BomTemplates",
                TableKind::Fields => "Fields",
                TableKind::DrawingRevisions => "DrawingRevisions",
                TableKind::DrawingViewRotations => "DrawingViewRotations",
                TableKind::DrawingViewRecords => "DrawingViewRecords",
                TableKind::RebarCover => "RebarCover",
                TableKind::Phasing => "Phasing",
                TableKind::ColorScheme => "ColorScheme",
                TableKind::Worksets => "Worksets",
                TableKind::ViewTemplates => "ViewTemplates",
                TableKind::DesignOptions => "DesignOptions",
                TableKind::ViewFilters => "ViewFilters",
                TableKind::GlobalParameters => "GlobalParameters",
                TableKind::KeynoteLibrary => "KeynoteLibrary",
                TableKind::ProjectInfo => "ProjectInfo",
                TableKind::Georeference => "Georeference",
            };
            assert_eq!(name, format!("{kind:?}"));
            let path = table_entry(kind);
            assert_eq!(
                table_kind_for_entry(path),
                Some(kind),
                "{kind:?} has no reader mirror entry for {path}"
            );
            assert!(paths.insert(path), "duplicate mirror path {path}");
        }
        assert_eq!(
            kinds.len(),
            TABLE_ENTRIES.len(),
            "every TableKind variant must have exactly one TABLE_ENTRIES row"
        );
        assert_eq!(paths.len(), kinds.len());
    }
    #[test]
    fn shard_paths_must_name_a_model() {
        let model = ModelKey::Paper(LayoutId(3)).persistent().raw();
        let valid = format!("elements/{model}-7.json");
        assert_eq!(parse_shard_path(&valid).expect("valid"), (model, Shard(7)));
        for path in [
            "elements/1024-7".to_string(),
            "elements/1024-7.json".to_string(),
            "elements/model-7.json".to_string(),
            "elements/1024-seven.json".to_string(),
            "elements/1024.json".to_string(),
            "tables/1024-7.json".to_string(),
            "elements/-1-7.json".to_string(),
            // An Entity id is not a Model id.
            format!("elements/{}-0.json", EntityId(1).persistent().raw()),
        ] {
            assert!(parse_shard_path(&path).is_err(), "accepted {path}");
        }
    }
    #[test]
    fn element_ids_are_entity_ids() {
        let value = serde_json::json!({
            "id": EntityId(1).persistent().raw(),
            "class": "cad:Line"
        });
        let element = element_snapshot("elements/1024-0.json", value.clone()).expect("entity id");
        assert_eq!(element.id, EntityId(1));
        assert_eq!(element.payload, value);
        for bad in [
            serde_json::json!({"class": "cad:Line"}),
            serde_json::json!({"id": "1"}),
            // A Layer id: `(2 << 45) | 0`.
            serde_json::json!({"id": 70368744177664i64}),
            serde_json::json!({"id": -5}),
            serde_json::json!([1]),
        ] {
            assert!(
                element_snapshot("elements/1024-0.json", bad.clone()).is_err(),
                "accepted {bad}"
            );
        }
    }
}
mod color_scheme_gate;
mod construct_line_gate;
mod current_plot_style_gate;
mod design_options_gate;
mod dimension_arc_jog_gate;
mod dimension_assoc_gate;
mod dimension_break_sources_gate;
mod dimension_jog_break_gate;
mod dimension_text_format_gate;
mod drawing_view_detail_section_gate;
mod drawing_view_records_gate;
mod drawing_view_rotations_gate;
mod dynamic_block_instance_parameters_gate;
mod dynamic_block_parameters_gate;
mod feature_history_loft_closed_gate;
mod feature_history_opening_gate;
mod feature_history_sweep_settings_gate;
mod field_nested_children_gate;
mod field_object_refs_gate;
mod georeference_gate;
mod global_parameters_gate;
mod keynote_library_gate;
mod max_entry_bytes;
mod max_entry_bytes_gate;
mod max_entry_bytes_table;
mod midpoint_arc_gate;
mod phasing_gate;
mod pierce_arc_gate;
mod pierce_ellipse_segment_gate;
mod project_info_gate;
mod rebar_cover_gate;
mod table_attribute_fidelity_gate;
mod table_kind_for_entry;
mod view_filters_gate;
mod view_templates_gate;
mod worksets_gate;
pub(crate) use max_entry_bytes::{
    check_listed_entries, entry_names, foreign_entries, gate, open, parse, parse_classes,
    parse_header, parse_models, parse_tables, Parsed, ResourceEntries, ShardEntries, ARCHIVE,
    MAX_ENTRY_BYTES, TABLE_ENTRIES,
};
pub(crate) use table_kind_for_entry::{
    check_known_entries, check_shard_map, element_snapshot, is_modelled, listed_live,
    parse_resources, parse_shard_path, parse_shards, parse_textures, read_all, read_entry,
    read_json, read_payload, required_entry, table_kind_for_entry, texture_key, unknown_live_entry,
    TEXTURES_PREFIX,
};
