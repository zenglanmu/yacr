//! `DRAWMODELITEMS` on visible model CIRCLE/ARC/ELLIPSE geometry plus mixed
//! models: curve dimensions reuse the `DRAWSMARTDIM` projection and entity
//! helpers, deduplicate identical projected geometry and share `MODEL_ITEM_CAP`.

use super::*;
use crate::tests::inquiry::app_from_builder;
use cad_db::{Layout, PaperViewport};
use cad_domain::{Completeness, LayoutId, Transform3};
include!("model_items_writes.rs");
include!("model_items_deduplicates.rs");
