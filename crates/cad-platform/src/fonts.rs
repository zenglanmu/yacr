//! Catalog-driven host font loading: plan → fetch → register → fallback.
//!
//! Spec v2.0 §7.3, §10: the core only builds logical keys and catalog URLs
//! (`cad-resources`); the host fetches the bytes through [`FontLoader`] and
//! registers them with the shaping engine (`cad-representation`). This module
//! holds the parts both browser and Android hosts share so the two platforms
//! cannot drift apart:
//!
//! 1. [`requested_fonts`] reads, read-only, the font keys a drawing references.
//! 2. [`load_font_engine`] fetches `fonts.json`, resolves those keys with
//!    `plan_fonts`, fetches each file and registers it with its encoding, then
//!    installs every registered key as a fallback.
//!
//! Fetching is the only host-specific step; it is expressed as [`FontLoader`],
//! whose future may resolve on a browser network stack or an Android asset
//! read. Unknown names are reported and may use explicit catalog fallbacks (never aliases).

#![allow(unused_imports, unused_macros)]
use std::sync::Arc;

use std::collections::HashSet;

use cad_domain::{CadError, CadResult, Diagnostic};
use cad_representation::FontEngine;
use cad_resources::{face_url, plan_fonts, plan_fonts_report, FontCatalog};

use super::{FontLoader, HostFuture};

mod locale;
mod memory;
mod record;

pub use locale::{locale_gap, LocaleFallbackGap, TextLocale};
pub use memory::MemoryFontLoader;
pub use record::{FontFaceRecord, FontFaceSource, FontFaceStatus};

use record::kind_label;

pub use crate::font_keys::{needs_text_shaping, requested_fonts};

/// Local (native) font-package loader shared by desktop hosts.
///
/// This is the "sibling `fonts/` package" half of the font design: a directory
/// next to the executable holds `fonts.json` plus the committed faces, and the
/// host loads exactly the faces a drawing requests (plus a default) from it, so
/// a packaged client needs no network. Kept out of wasm builds, which use the
/// browser network stack instead.
#[cfg(not(target_arch = "wasm32"))]
pub mod local;

mod default_fallback_key;
mod load_font_engine_for_locale;
#[cfg(test)]
mod tests;
pub use default_fallback_key::{
    catalog_url, load_font_engine, FontLoadReport, DEFAULT_FALLBACK_KEY, DEFAULT_FALLBACK_NAMES,
};
pub use load_font_engine_for_locale::{load_font_engine_for_locale, register_default_face};
