//! Row projections for the read-only domain tables.

use std::collections::BTreeMap;

use cad_db::{
    BimDefinition, BimElement, BimEvidence, BimKey, BimRelation, BimValue, BoundsAccumulator,
    BoundsSource, DrawingDatabase, FeatureOperation,
};
use cad_domain::param::ParamKind;
use cad_domain::scene::SceneVisualStyle;
use cad_domain::{CadResult, EntityId, SpaceId};
use serde_json::{json, Value};

use super::catalog;
use super::tables::{space_name, Row, Table};
use super::SqlValue;
use crate::SessionState;
include!("values_row.rs");
include!("constraints_mates.rs");
