//! The typed `CURTAINGRID` payload, split out of `arch.rs` so that file stays
//! inside the 1000-line code gate.

/// `CURTAINGRID <x> <y> <z> <width> <height> <spacing> <mullion> <depth>`
/// `[PANEL <thickness>] [XPOS <p1> <p2> ...] [ZPOS <p1> <p2> ...]`
/// `[MATERIAL <material tokens...>] [NAME <name tokens...>]`: one curtain-wall
/// grid of exact mullion solids on the vertical XZ plane at `y`, optionally
/// marked as one group by `name` (the host still auto-names every frame/panel),
/// optionally one exact glazing panel per bay, and optionally one panel
/// material text. `x_positions` / `z_positions` are the explicit local grid
/// line offsets (`XPOS` / `ZPOS`); an empty list keeps the legacy uniform
/// `spacing` rule with both ends included. `material` is the already
/// joined/trimmed panel material (`MATERIAL` sits before `NAME` and swallows
/// every token up to `NAME` or the end); it requires `panel` to be `Some`, is
/// validated by the host (`curtaingrid.material`, trimmed `1..=64` code points
/// without control characters) and is written as the `Material` text property
/// of every panel `Identity Data` pset; `None` keeps the legacy panel/frame
/// psets. `name` is the already joined/trimmed group name (`NAME` is the last
/// clause and swallows every remaining token); `None` keeps the legacy unnamed
/// grid. The parser owns the eight signed decimals, the optional `PANEL
/// <thickness>` suffix, the `XPOS` / `ZPOS` lists, the `MATERIAL` clause and
/// the trailing `NAME` clause; the host validates the origin
/// (`curtaingrid.x/y/z`), the positive sizes (`curtaingrid.size`), the optional
/// group name (`curtaingrid.name`), the optional panel material
/// (`curtaingrid.material`), the panel thickness and clear bays
/// (`curtaingrid.panel`), the explicit positions (`curtaingrid.positions`),
/// the payload shape (`curtaingrid.payload`) and the combined frame + panel
/// cap (`curtaingrid.count`).
#[derive(Debug, Clone, PartialEq)]
pub struct CurtainGridInput {
    pub x: f64,
    pub y: f64,
    pub z: f64,
    pub width: f64,
    pub height: f64,
    pub spacing: f64,
    pub mullion: f64,
    pub depth: f64,
    pub panel: Option<f64>,
    pub x_positions: Vec<f64>,
    pub z_positions: Vec<f64>,
    pub material: Option<String>,
    pub name: Option<String>,
}
