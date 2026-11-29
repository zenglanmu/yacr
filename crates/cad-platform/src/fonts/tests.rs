#![allow(unused_imports, unused_macros)]
use super::*;
use cad_db::{DbEntity, DbObject, DrawingDatabase, DrawingDatabaseBuilder, Layer, Style};
use cad_domain::{
    CadResult, DatabaseId, EntityId, LayerId, ObjectId, Point3, Revision, SemanticGeometry,
    SpaceId, StyleId, TextAlignH, TextAlignV,
};
use std::collections::HashMap;
use std::future::Future;
use std::sync::Mutex;
use std::task::{Context, Poll, Waker};

use std::path::{Path, PathBuf};

mod chinese_document_prefers_a_cjk_face_before_the_l;
mod p;
pub(crate) use chinese_document_prefers_a_cjk_face_before_the_l::{
    chinese_document_prefers_a_cjk_face_before_the_latin_defaults,
    chinese_without_a_cjk_face_reports_one_named_gap_and_shapes_latin_anyway,
    default_noto_is_reused_for_the_locale_without_fetching_earlier_candidates,
    explicit_and_system_default_faces_report_their_sources,
    latin_document_keeps_the_historical_fallback_order,
    locale_gap_reports_a_reused_engine_without_a_locale_face,
    unresolved_cjk_request_registers_noto_as_the_locale_face_and_records_it_once, NOTO_CATALOG,
    SYNTHETIC_MESH,
};
pub(crate) use p::{
    a_resolved_named_font_does_not_fetch_the_unused_default, block_on,
    catalog_fetch_error_is_propagated, catalog_url_normalises_trailing_slash,
    collects_font_and_style_resource_keys, database_with_text,
    default_fallback_names_start_with_the_noto_cjk_face,
    host_default_face_is_prepended_to_the_fallback_chain, load,
    loads_catalog_and_reports_registration_failure,
    missing_font_registers_the_default_catalog_face,
    missing_names_load_explicit_catalog_fallback_without_claiming_resolution, p,
    synthetic_ascii_shx, synthetic_gbk_bigfont, synthetic_shx, temp_font_dir, text_entity,
    unknown_names_are_skipped_not_faked, write_package, FakeLoader, CJK_PACKAGE,
    LATIN_ONLY_PACKAGE, NOTO_FIRST_PACKAGE,
};
