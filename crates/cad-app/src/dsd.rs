//! Read-only parser for PUBLISH sheet-list files (`.dsd`).
//!
//! A DSD file is a plain-text, INI-like description of a drawing set: one
//! `[DWF6Sheet:<sheet name>]` section per sheet in publish order (`DWG=`,
//! `Layout=`, `Setup=`, `OriginalSheetPath=`, `Has Plot Port=`, `Has3DDWF=`),
//! a `[Target]` section (`Type=`, `DWF=`, `OUT=`, `PWD=`), the version sections
//! `[DWF6Version]` / `[DWF6MinorVersion]`, `[AutoCAD Block Data]` and
//! `[SheetSet Properties]` with the publish options.
//!
//! The format is not published by the reference application: the layout above
//! follows the documented behaviour of Publish's *Load Sheet List* and a real
//! 2010-era sample. This parser is therefore deliberately honest:
//!
//! * **Unknown sections and keys are preserved**, never silently dropped, so a
//!   newer file's extra data is reported by the read-only preview instead of
//!   disappearing;
//! * **`PWD` is never retained**: the section key is recognised everywhere and
//!   reduced to a single [`DsdDocument::has_pwd`] / [`DsdTarget::has_pwd`] flag,
//!   so a password value cannot travel through the parse tree or the wire;
//! * **Duplicate sections, duplicate keys, missing required sections/keys and
//!   malformed lines are stable refusals** (`publish.dsd.*`), never a
//!   first-match guess;
//! * the parser reads bytes only: it writes nothing, applies nothing and has no
//!   filesystem access. `PUBLISH DSD` separately confirms everything it uses.
//!
//! Required structure: both version sections with their `Ver` / `MinorVer`
//! keys, `[Target]` with `Type`, and at least one `[DWF6Sheet:...]` section in
//! which `DWG` and `Layout` are non-empty. `Setup` may be absent or empty (that
//! is the "no named page setup" state); `[SheetSet Properties]` and
//! `[AutoCAD Block Data]` are optional.

use std::collections::BTreeSet;
include!("dsd_max.rs");
include!("parses_real.rs");
