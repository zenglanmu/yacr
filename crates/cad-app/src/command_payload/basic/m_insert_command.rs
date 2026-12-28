#![allow(unused_imports, unused_macros)]
use super::*;

/// The input of an `MINSERT` command: a rectangular block array.
///
/// The typed form is `MINSERT <block> <rows> <columns> <row_spacing>
/// <column_spacing> <x> <y>`. The grid rule is exactly ARRAYRECT's declared rule
/// (the cell offset *is* `column · column_spacing` / `row · row_spacing`, so a
/// negative spacing grows down/left and the source cell `(0, 0)` is the block's
/// insertion point), and every cell is one real `SemanticGeometry::Insert` with
/// the importer's `T(insertion) · T(−base_point)` transform.
#[derive(Debug, Clone, PartialEq)]
pub struct MInsertCommand {
    /// The existing block definition's name.
    pub block: String,
    /// Row count (at least one row).
    pub rows: u32,
    /// Column count (at least one column).
    pub columns: u32,
    /// Signed distance between adjacent rows' base points.
    pub row_spacing: f64,
    /// Signed distance between adjacent columns' base points.
    pub column_spacing: f64,
    /// The `(0, 0)` cell's insertion point.
    pub insertion: Point3,
}
/// The input of an `ADDSELECTED <x> <y>` command.
///
/// `position` is the new entity's placement point: the LINE start point, the
/// CIRCLE/ARC centre, the POINT position, the TEXT insertion point, the
/// POLYLINE first vertex or the INSERT insertion point. The command reads the
/// one selected entity for the type and general properties, so the selection is
/// not part of the payload.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AddSelectedCommand {
    pub position: Point3,
}
/// The center-mark arm size typed on `CENTERMARK`.
///
/// AutoCAD's `CENTERCROSSSIZE` accepts an absolute length or a factor of the
/// circle/arc radius (`0.1x`); the typed line admits the same two spellings.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum CenterArm {
    /// An absolute arm length in drawing units.
    Absolute(f64),
    /// A factor of the source circle/arc radius (`0.1x` = 10% of the radius).
    Factor(f64),
}
/// Which slot centre mark `CENTERMARK SLOT` writes.
///
/// `Center` (`CENTER`) writes one crossing at the midpoint of the straight
/// slot's two end-arc centres; `Ends` (`ENDS`) writes one crossing at each end
/// arc centre (the historical per-ARC geometry).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SlotCenterMode {
    /// `CENTERMARK SLOT CENTER`: one mark at the slot midpoint.
    Center,
    /// `CENTERMARK SLOT ENDS`: one mark at each end arc centre.
    Ends,
}
/// `CENTERMARK [ARM <distance>|<factor>x]` and
/// `CENTERMARK SLOT CENTER|ENDS [ARM <distance>|<factor>x]`: the optional arm
/// size (`None` keeps the declared 10% of the source radius) and the optional
/// straight-slot mode (`None` keeps the historical CIRCLE/ARC centre mark).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CenterMarkCommand {
    pub arm: Option<CenterArm>,
    pub slot: Option<SlotCenterMode>,
}
/// `CENTERLINE [EXTENSION <distance>] [GAP <distance>]`: how far the midway
/// line runs past the projected overlap (`extension`) and how far it is inset
/// from that overlap at both ends (`gap`). Both default to `0.0`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CenterLineCommand {
    pub extension: f64,
    pub gap: f64,
}
/// The typed option of `CENTERMARK` / `CENTERLINE`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum CenterEditPayload {
    Mark(CenterMarkCommand),
    Line(CenterLineCommand),
}
/// The axis a SketchUp-style `FLIP` mirrors across.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FlipAxis {
    /// Red / X: reflect through the plane `x = bounds center`.
    Red,
    /// Green / Y: reflect through the plane `y = bounds center`.
    Green,
    /// Blue / Z: reflect through the plane `z = bounds center`.
    Blue,
}
impl FlipAxis {
    /// The world component this axis flips (`0` = X, `1` = Y, `2` = Z).
    pub fn component(self) -> usize {
        match self {
            Self::Red => 0,
            Self::Green => 1,
            Self::Blue => 2,
        }
    }

    /// The stable token for diagnostics (`X`/`Y`/`Z`).
    pub fn token(self) -> &'static str {
        match self {
            Self::Red => "X",
            Self::Green => "Y",
            Self::Blue => "Z",
        }
    }
}
/// The typed `GUIDE` management forms.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum GuideCommand {
    /// Bare `GUIDE` / `GUIDE LIST`: report the table (read-only).
    List,
    /// `GUIDE CLEAR`: remove every guide in one table write.
    Clear,
    /// `GUIDE DELETE <n>`: remove the 1-based row.
    Delete(usize),
    /// `GUIDE POINT <x> <y> <z>`: append one point marker.
    Point(cad_domain::Point3),
    /// `GUIDE STYLE COLOR <r> <g> <b>`: shared guide colour.
    StyleColor([u8; 3]),
    /// `GUIDE STYLE DASH ON|OFF`: shared line dash switch.
    StyleDash(bool),
}
/// One typed `MATERIAL` edit over the document material table.
#[derive(Debug, Clone, PartialEq)]
pub enum MaterialCommand {
    /// Rename one material; assignments keep the sequence.
    Rename { name: String, new_name: String },
    /// Replace one material's sRGB colour.
    Color { name: String, color: [u8; 3] },
    /// Replace one material's transparency (0..=1).
    Transparency { name: String, transparency: f64 },
    /// Replace one material's base-colour texture key (`None` clears it).
    Texture {
        name: String,
        texture: Option<String>,
    },
    /// Remove one material and every assignment to it.
    Delete { name: String },
    /// Create a new document material row. A duplicate name is refused
    /// (`material.duplicate_name`), never reused like `PAINT`'s `ensure`.
    New {
        name: String,
        color: [u8; 3],
        transparency: f64,
    },
    /// Copy one document row (or built-in palette entry) into a fresh row
    /// named `new_name`; the source keeps its assignments and the copy starts
    /// with none.
    Copy { name: String, new_name: String },
}
