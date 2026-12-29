//! `REPLACECOMPONENT <name>` contracts: retarget whole component INSERTs to one
//! block definition in one transaction and one undo step, preserving each
//! reference's transform and attribute values.

use super::*;
use cad_db::{BlockDefinition, DbEntity, DbObject, DrawingDatabaseBuilder, Layer};
include!("assembly_chunks/replacing_selected.rs");
include!("assembly_chunks/component_pattern.rs");
