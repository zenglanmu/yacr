//! Typed user-coordinate-system (UCS) command payloads.
//!
//! These payloads are the parsed command-line forms of `UCS`, `UCSMAN`,
//! `PLAN` and `UCSICON`. `cad-app` owns the semantics (active viewport work
//! plane, named table, history, camera); `cad-ui-core` owns the grammar.

use cad_domain::{Point3, WorldAxis};

/// One typed `UCS` option. A bare `UCS` keeps `CommandPayload::None` and
/// reports the current UCS plus the saved-name list.
#[derive(Debug, Clone, PartialEq)]
pub enum UcsCommand {
    /// `UCS WORLD` / `UCS W`: restore the world XY plane at z = 0.
    World,
    /// `UCS ORIGIN x y z` / `UCS O x y z`: translate the current UCS origin.
    ///
    /// The coordinates are in the **current** UCS (AutoCAD's origin option is
    /// relative to the current UCS), including the local Z component along the
    /// current normal.
    Origin(Point3),
    /// `UCS X|Y|Z <degrees>`: rotate the current UCS about its own local axis.
    Rotate { axis: WorldAxis, degrees: f64 },
    /// `UCS 3POINT ox oy oz xx xy xz yx yy yz`: origin plus points on the
    /// positive local X and Y directions, all in **world** coordinates.
    ThreePoint {
        origin: Point3,
        x_point: Point3,
        y_point: Point3,
    },
    /// `UCS SAVE <name>`: save the active plane under a case-insensitive name.
    Save(String),
    /// `UCS RESTORE <name>` / `UCS R <name>`: make a saved plane active.
    Restore(String),
    /// `UCS DELETE <name>` / `UCS DEL <name>`: drop a saved definition.
    Delete(String),
    /// `UCS LIST`: report the current plane and saved names (read-only).
    List,
    /// `UCS PREVIOUS` / `UCS P`: restore the previous active plane.
    Previous,
}

/// One typed `PLAN` option. Bare `PLAN` (or `CommandPayload::None`) is the
/// current UCS; `PLAN WORLD` displays world XY.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlanCommand {
    /// Display the orthographic XY plan of the **current UCS**.
    Current,
    /// Display the orthographic XY plan of the **world** coordinate system.
    World,
}

/// The explicit `UCSICON` forms. A bare `UCSICON` keeps the existing toggle.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UcsIconCommand {
    On,
    Off,
    Toggle,
}
