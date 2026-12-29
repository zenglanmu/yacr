//! The typed `REPLACECOMPONENT <name>` line: the whole trimmed tail is the
//! block name (spaces included).
//!
//! These tests pin the session-side admission only: the tail is passed to the
//! host verbatim, while an empty/over-long/control-bearing name is refused by
//! name before any dispatch. Block resolution, the selection rules and the
//! transaction belong to `cad-app`.

use std::cell::RefCell;
use std::rc::Rc;

use super::super::super::*;
use super::super::test_support::*;
use crate::session::assembly_arguments::{
    parse_componentpattern_argument, parse_explodeassembly_argument,
    parse_insertcomponent_argument, parse_mirrorcomponent_argument,
};
use cad_app::{
    AssemblyInsertComponent, ComponentPatternInput, ComponentPatternMode, ExplodeInput,
    ExtendedCommandId, MirrorComponentInput,
};
use cad_domain::{Point3, WorldAxis};
include!("selector_admitted.rs");
include!("insert_component.rs");
