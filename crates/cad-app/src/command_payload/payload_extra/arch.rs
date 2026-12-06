//! Typed payloads of the architecture commands (`WALL`, `LEVEL`, `GRID`, `ROOM`,
//! plus the hosted `DOOR`/`WINDOW` and the profile-based `FLOOR`/`ROOF`).

use cad_domain::Point3;

/// The architecture/datum/view command payloads.
///
/// One nested enum keeps `CommandPayload` (a file at the 1000-line gate) to a
/// single new variant while every architecture input stays together here.
#[derive(Debug, Clone, PartialEq)]
pub enum ArchCommand {
    Wall(WallInput),
    Level(LevelInput),
    Grid(GridInput),
    Room(RoomInput),
    ElevationView(ElevationInput),
    /// Hosted opening inputs for the next slice; no command dispatches them yet.
    Door(HostedOpeningInput),
    Window(HostedOpeningInput),
    Floor(SlabInput),
    Roof(SlabInput),
}

/// `WALL <x1> <y1> <x2> <y2> <thickness> <height> [name]`.
///
/// The baseline is the wall's centre line in the XY plane; the footprint is
/// `thickness` wide around it and `height` tall from `z = 0`.
#[derive(Debug, Clone, PartialEq)]
pub struct WallInput {
    pub start: Point3,
    pub end: Point3,
    pub thickness: f64,
    pub height: f64,
    pub name: Option<String>,
}

/// `LEVEL <elevation> [name]`: one named horizontal datum at `z = elevation`.
#[derive(Debug, Clone, PartialEq)]
pub struct LevelInput {
    pub elevation: f64,
    pub name: Option<String>,
}

/// `GRID <x1> <y1> <x2> <y2> [name]`: one named vertical grid line in the XY
/// plane, drawn with a bubble label at its midpoint.
#[derive(Debug, Clone, PartialEq)]
pub struct GridInput {
    pub start: Point3,
    pub end: Point3,
    pub name: Option<String>,
}

/// `ROOM <name>`: bind the selected closed model-space boundary as one room,
/// writing its area label and BIM identity.
#[derive(Debug, Clone, PartialEq)]
pub struct RoomInput {
    pub name: String,
}

/// `DOOR <offset> <width> <height>` / `WINDOW <offset> <width> <height> <sill>`:
/// one hosted opening in the **selected** wall body.
///
/// `offset` is measured along the wall's stored baseline from its start point to
/// the opening's centre; `sill` is the opening's bottom elevation (a door has
/// none and starts at the wall base).
#[derive(Debug, Clone, PartialEq)]
pub struct HostedOpeningInput {
    pub offset: f64,
    pub width: f64,
    pub height: f64,
    pub sill: f64,
}

/// `FLOOR <thickness>` / `ROOF <thickness>`: extrude the selected closed
/// profile along the world Z axis and tag the resulting body.
#[derive(Debug, Clone, PartialEq)]
pub struct SlabInput {
    pub thickness: f64,
}

/// `ELEVATION <name> <FRONT|BACK|LEFT|RIGHT|TOP>`: define one named elevation
/// of the model's bounds.
#[derive(Debug, Clone, PartialEq)]
pub struct ElevationInput {
    pub name: String,
    pub direction: String,
}

/// `WELDSYMBOL <kind> <length> <angle>`: one weld symbol row's inputs.
///
/// Lives here (with the other typed payload structs) so `CommandPayload` stays
/// one line shorter than an inline struct variant would need.
#[derive(Debug, Clone, PartialEq)]
pub struct WeldSymbolInput {
    pub kind: String,
    pub length: f64,
    pub angle: f64,
}
