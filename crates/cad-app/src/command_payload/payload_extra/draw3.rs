//! Payloads for the model-space obround, the sketch chamfer distances and the two
//! world-axis 3D transforms.
//!
//! The typed command lines and API callers share these plain data shapes; the
//! commands in `app_drawing::drawing_create` / `app_drawing::drawing_transform`
//! own every semantic refusal and the single transaction.

use cad_domain::{Point3, WorldAxis};

/// `SLOT <x1> <y1> <x2> <y2> <width>`: one model-space obround.
///
/// `start`/`end` are the centreline endpoints and `width` is the full offset
/// between the two parallel sides (the cap radius is `width / 2`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SlotInput {
    pub start: Point3,
    pub end: Point3,
    pub width: f64,
}

/// `SKETCHCHAMFER <distance> [<distance2>]`: the two cut-back distances along
/// the first and second selected line. A single typed distance reaches the host
/// as `second == first` (symmetric).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SketchChamferInput {
    pub first: f64,
    pub second: f64,
}

/// `MIRROR3D X|Y|Z`: the world plane the selection is reflected across.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Mirror3DInput {
    /// `X` = the plane `x = 0`, `Y` = `y = 0`, `Z` = `z = 0`.
    pub plane: WorldAxis,
}

/// `ROTATE3D X|Y|Z <deg>`: rotate the selection about a world axis.
///
/// The typed line uses the origin as the base point (`base = None`); an API
/// caller may pass an explicit world base.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Rotate3DInput {
    pub axis: WorldAxis,
    pub degrees: f64,
    pub base: Option<Point3>,
}
