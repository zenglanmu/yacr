//! Model-space bounds computation and its revision-tagged cache.

#![allow(unused_imports, unused_macros)]
use std::collections::{BTreeMap, BTreeSet};

use cad_domain::*;

use super::DrawingDatabase;
use crate::bounds::{BoundsAccumulator, BoundsSource, MAX_INSTANCE_DEPTH};
use crate::entity::DbEntity;

mod bounds_cache;
mod bounds_source;
mod union_bounds;
pub(crate) use bounds_cache::{
    is_pure_translation, BlockFrame, BlockGraphMeta, BoundsCache, BoundsComputation, LocalExpansion,
};
pub(crate) use union_bounds::union_bounds;
