//! `DRAWNOTE ... ANGLE <deg>`: the paper TEXT and its optional border rotate
//! together about the note origin; the leader line/arrowhead stay axis-aligned
//! on paper.

use super::*;
use crate::tests::inquiry::app_from_builder;
include!("drawnote_angle_rotates.rs");
include!("border_leader.rs");
