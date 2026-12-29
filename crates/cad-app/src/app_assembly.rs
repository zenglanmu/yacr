//! Bounded assembly commands: component insert and component-origin/sub-element mates.
//! Components are ordinary block references (INSERTCOMPONENT reuses the block-table read and
//! INSERT path); MATE solves the selected pair in one transaction and records the session mate.

use crate::assembly::{has_mate, sub_element_delta, AssemblyMate, AssemblyMateSpec};
use crate::*;
use cad_domain::assembly::MateKind;
use cad_domain::{Point3, SelectionRef, SemanticGeometry, SpaceId, Transform3, WorldAxis};
use cad_history::{drawing_patch, DrawingUndoRecord};
include!("insert_component.rs");
include!("replace_component.rs");
include!("flip_mate.rs");
