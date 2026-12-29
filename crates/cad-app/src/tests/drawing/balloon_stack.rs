//! `BALLOONSTACK <x> <y> <item> ...`: stacked paper balloons in one
//! transaction, reusing `BALLOON`'s shapes, `SIZE` radii and leader bands.

use super::*;
use crate::tests::inquiry::app_from_builder;
use crate::{BalloonShape, BalloonSize, BalloonStackDirection, BalloonStackInput};
include!("stack_places.rs");
include!("single_item.rs");
