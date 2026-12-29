//! `EXPLODEASSEMBLY` command contracts.

use super::*;
use crate::tests::inquiry::app_from_builder;
use cad_db::{BlockDefinition, DrawingDatabaseBuilder, Layer, LayerAttributes};
use cad_domain::{BlockId, Point3, Transform3, WorldAxis};
include!("explode_moves.rs");
include!("direction_payload.rs");
