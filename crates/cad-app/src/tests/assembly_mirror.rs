//! `MIRRORCOMPONENT <X|Y|Z> [<offset>]` contracts: copy-type mirror of the
//! selected top-level model-space INSERT components across the world plane
//! `axis = offset`, keeping every source.

use super::*;
use cad_db::{BlockDefinition, DbEntity, DbObject, DrawingDatabaseBuilder, Layer};
include!("assembly_mirror_chunks/mirror_component.rs");
include!("assembly_mirror_chunks/mirror_component_refuses.rs");
