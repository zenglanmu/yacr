//! `COMPONENTPATTERN CIRCULAR` contracts: world-space rotations about the
//! world Z axis through a center point, SolidWorks equal spacing (a full turn
//! divides by `count`, a partial sweep by `count - 1`), fresh copy ids with the
//! source attributes/layer/space inherited, one transaction / one undo step,
//! and the named argument/selection/viewer refusals.

use super::*;
use cad_db::{BlockDefinition, DbEntity, DbObject, DrawingDatabaseBuilder, Layer};
include!("assembly_circular_chunks/component_pattern.rs");
include!("assembly_circular_chunks/component_pattern_circular.rs");
