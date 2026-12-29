//! View-letter scope (round 290): only the `DETAIL_`/`SECTION_` copy layers
//! that a real `DETAILVIEW`/`SECTIONVIEW` viewport owns consume the next
//! label letter. User-created layers that merely share the generated prefix
//! (empty or with geometry, visible or hidden, frozen or unfrozen, or named
//! after an existing layer id) never do. The normal per-sheet detail sequence
//! (A, B, ...), the document-wide section sequence (A-A, B-B, ...), the 26
//! letter limits, marker labels/layer names, unrelated geometry/diagnostics,
//! and the sequence after a document snapshot/reinstall stay unchanged.

use super::*;
use crate::host::HostController;
use crate::tests::inquiry::app_from_builder;
use crate::PersistenceState;
use std::collections::BTreeMap;
include!("visible_user.rs");
include!("hidden_frozen.rs");
include!("detail_letter.rs");
