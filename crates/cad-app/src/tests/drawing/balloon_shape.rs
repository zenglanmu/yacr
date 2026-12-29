//! `BALLOON ... SHAPE CIRCLE|SQUARE|TRIANGLE|HEXAGON|DIAMOND|FLAG|PENTAGON|FLAG_TRIANGLE|CIRCULAR_SPLIT_LINE|BOX`:
//! the static paper outlines and the exact outline/leader-rim intersection.
//! The default circle stays covered by `balloon_leader` and `symbols`.

use super::*;
use crate::tests::inquiry::app_from_builder;
include!("square_balloon.rs");
include!("polygon_leaders.rs");
include!("circle_shape.rs");
