#![allow(unused_imports, unused_macros)]
//! Typed `BALLOON`, `DATUMFEATURE`, `GEOMTOL`, `SURFACEFINISH` and
//! `HOLECALLOUT` command lines.
//!
//! All five are paper-space annotation placements; the session only parses the
//! documented shape and dispatches the typed payload. All five also accept an
//! optional `LEADER <tx> <ty>` tail for a static paper leader; `BALLOON` also
//! accepts an optional `SHAPE CIRCLE|SQUARE|TRIANGLE|HEXAGON|DIAMOND|FLAG|PENTAGON|FLAG_TRIANGLE|CIRCULAR_SPLIT_LINE|BOX|SQUARE_SPLIT_LINE|NONE|UNDERLINE|SQUARE_CIRCLE_INSPECTION`
//! outline tail and an optional `SIZE TIGHT|<mm>` tail.
//! Every semantic refusal (no sheet, missing layer 0, non-finite
//! paper coordinates, a non-positive BOM item, a bad datum letter, an
//! empty/bounded/control-free text) belongs to `cad-app` and keeps its stable
//! `drawing.*` marker.
use super::*;
include!("balloon_argument.rs");
include!("token.rs");
