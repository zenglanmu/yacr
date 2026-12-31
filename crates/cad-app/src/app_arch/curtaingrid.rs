//! `CURTAINGRID <x> <y> <z> <width> <height> <spacing> <mullion> <depth>`
//! `[PANEL <thickness>] [XPOS <p1> <p2> ...] [ZPOS <p1> <p2> ...]`
//! `[MATERIAL <material tokens...>] [NAME <name tokens...>]`: create a full
//! curtain-wall grid of exact mullion solids on the vertical XZ plane `y`, and
//! optionally one exact glazing panel solid in every bay.
//!
//! The grid origin is `(x, y, z)`. Vertical mullions are placed along X at
//! local positions `0, spacing, 2*spacing, ...` plus the exact end `width`
//! (the last bay may be shorter; `0` and `width` are always included, and
//! `spacing > width` therefore yields only the two ends). Horizontal mullions
//! are placed along Z with the same rule over `height`. A grid position is the
//! centerline of its mullion: the `mullion` width is the cross-section width
//! along X for a vertical mullion and along Z for a horizontal mullion; `depth`
//! is the cross-section depth along Y for both.
//!
//! # Explicit grid line positions
//!
//! `XPOS <p1> <p2> ...` replaces the uniform rule on the X axis with the
//! explicit local offsets (relative to the `x` origin) and `ZPOS` does the
//! same on the Z axis over `height`. An axis without `XPOS` / `ZPOS` keeps the
//! uniform `spacing` rule above. Explicit positions are used verbatim: there
//! is **no** automatic `0` or `width` / `height` end position. The list must
//! contain at least two positions, each finite and within `0..=width` (or
//! `0..=height`), and strictly increasing (`p[i] > p[i-1]`, no tolerance;
//! duplicate or decreasing positions are refused). Any violation refuses the
//! whole command as `curtaingrid.positions` before any modeler call or write.
//! Absolute grid lines are `x + p` / `z + p`, and the same frames, clear bays,
//! names, psets and diagnostics as the uniform path are derived from them.
//!
//! # Optional group name
//!
//! `NAME <name tokens...>` is the **last** clause: every remaining token is
//! the group name, joined with single spaces and trimmed. The parser owns the
//! joining/trimming (and rejects a bare `NAME` with no tokens as
//! `curtaingrid.payload`); the host also validates `name` when `Some`:
//! trimmed length `1..=64` code points and no control characters
//! (`curtaingrid.name`, before any modeler call or write). Without `NAME`
//! (`name: None`) nothing is validated and the legacy behavior is unchanged.
//!
//! The group name marks the whole grid; it does **not** replace the entity
//! names, which stay the auto-generated `Mullion n` / `Panel n`. When present,
//! every frame and panel `Identity Data` pset appends
//! `Group = <name>` after `Title`; without `NAME` the pset property lists are
//! exactly the legacy ones (no `Group`). The `curtaingrid.created` diagnostic
//! appends `; group <name>` at the end when a name is present; without `NAME`
//! the legacy text is byte-for-byte unchanged. The name does not take part in
//! position/panel validation, geometry, counts or error order.
//!
//! # Optional panel material
//!
//! `MATERIAL <material tokens...>` sits before the last `NAME` clause: the
//! parser joins every token up to `NAME` or the end with single spaces and
//! passes the joined string in `material`. The host validates it only when
//! `Some`: a material requires `PANEL` (a material without a panel thickness
//! refuses as `curtaingrid.material` before any modeler call or write), and
//! the trimmed text must be `1..=64` code points without control characters
//! (`curtaingrid.material`). Without `MATERIAL` (`material: None`) nothing is
//! validated and the legacy behavior is unchanged.
//!
//! The material only labels the panels; frames never receive it. When present,
//! every panel `Identity Data` pset appends `Material = <material>` after
//! `Title` (and after `Group` when `NAME` is also present); frame psets stay
//! exactly the legacy `Category`/`Name`/`Title` (plus `Group`). The
//! `curtaingrid.created` diagnostic appends `; material <material>` after the
//! panel tail and before the `; group <name>` suffix; without `MATERIAL` the
//! legacy text is byte-for-byte unchanged. The material does not take part in
//! geometry, counts, names, positions or the legacy field validation order.
//!
//! Every grid line creates exactly one model-space `AcDb3dSolid` body (exact
//! B-Rep via `exact_solid`):
//!
//! * vertical mullion at `center_x = x + position` (the `MULLION` shape):
//!   footprint corners `(center_x ± mullion/2, y ± depth/2, z)` wound
//!   counter-clockwise about `+Z`, extruded along `+Z` by `height`;
//! * horizontal mullion at `center_z = z + position` (the `MULLIONH` shape):
//!   footprint corners `(x, y ± depth/2, center_z ± mullion/2)` wound
//!   counter-clockwise about `+X`, extruded along `+X` by `width`.
//!
//! No Boolean union is performed: frames may overlap at bays and corners.
//!
//! # Optional panels
//!
//! `PANEL <thickness>` adds one `curtain_panel` exact solid per bay after all
//! frames. The thickness must be finite, `> 0` and `≤ 1000000`
//! (`curtaingrid.panel`). With grid lines `xs` (vertical mullions) and `zs`
//! (horizontal mullions) there are `(xs.len()-1)*(zs.len()-1)` bays; bay
//! `(i, j)` has clear width `xs[i+1]-xs[i]-mullion` and clear height
//! `zs[j+1]-zs[j]-mullion` (the panel fits between the inner faces of the
//! adjacent mullions). Any non-finite or non-positive clear bay (`≤ 1e-9`)
//! refuses the whole command as `curtaingrid.panel`; a mesh of frames plus
//! panels over `MAX_CURTAIN_FRAMES` refuses as `curtaingrid.count`. Both are
//! checked before any modeler call or write. Panels are created in bay order
//! with the X bay (`i`) outer and the Z bay (`j`) inner, after all vertical
//! then horizontal frames.
//!
//! A panel is the box `x ∈ [xs[i]+mullion/2, xs[i+1]-mullion/2]`,
//! `z ∈ [zs[j]+mullion/2, zs[j+1]-mullion/2]`, `y ∈ [y-thickness/2,
//! y+thickness/2]`: its XY footprint corners at `z_low` are
//! `(x_low, y-thickness/2) -> (x_high, y-thickness/2) -> (x_high,
//! y+thickness/2) -> (x_low, y+thickness/2)` (counter-clockwise about `+Z`),
//! extruded along `+Z` by `z_high-z_low` through the same `curtaingrid`
//! marker. Panels use category `curtain_panel`, names `Panel n+1, Panel n+2,
//! ...` from `auto_name(drawing, "curtain_panel", "Panel")` (independent of
//! the mullion count), `Dimensions` with `X`/`Y`/`Z` at the panel center
//! `(cx, y, cz)`, `Width`, `Height`, `Thickness`, `Volume =
//! width*height*thickness`, `Identity Data`, and a `Level` pset looked up at
//! the panel center height `cz`. All frames and panels commit together in one
//! `insert_with_bim` transaction (one revision, one undo step). With `PANEL`
//! the `curtaingrid.created` diagnostic appends the panel count, thickness,
//! panel volume and panel entity range; without `PANEL` the frame-only
//! message is unchanged.
//! Every frame carries its own BIM identity with category `mullion`, sharing
//! the vertical/horizontal mullion count. Names are consecutive from
//! `auto_name(drawing, "mullion", "Mullion")`: if `n` `mullion` rows already
//! exist, the frames are `Mullion n+1`, `Mullion n+2`, ... in creation order
//! (all vertical frames in ascending X, then all horizontal frames in ascending
//! Z). Each vertical frame carries `Dimensions` (X/Y/Z/Height/Width/Depth/
//! Volume = mullion*depth*height); each horizontal frame carries `Dimensions`
//! (X/Y/Z/Length/Height/Depth/Volume = width*mullion*depth); both carry
//! `Identity Data` (Category/Name/Title) and a `Level` pset when a native
//! `LEVEL` sits at the frame's elevation (`z` for vertical frames, `center_z`
//! for horizontal frames; the shared `level_pset_for_z` association).
//!
//! The combined number of vertical + horizontal frames must not exceed
//! `MAX_CURTAIN_FRAMES` (256, the same limit/value as `CURTAINBYFACE`); a
//! denser grid is refused as `curtaingrid.count` without truncation and
//! before any modeler call. A carrier without a solid modeler refuses through
//! `exact_solid` with the stable `unsupported-runtime: solid-modeler` marker;
//! a running solid boolean refuses as `curtaingrid.kernel_busy`; a modeler
//! answer that is not one closed exact solid refuses as `curtaingrid.solid`.
//! Every refusal happens before staging: zero revision change, zero entities/
//! BIM rows and zero undo step.
//!
//! All frames commit in **one** `insert_with_bim` transaction (one revision,
//! one undo step; undo removes every frame and its BIM identity, redo restores
//! all of them). `draw_order` is allocated consecutively from the current
//! model-space maximum `+ 1` in creation order, on the session active layer in
//! Model space. The outcome reports every new entity id in creation order and
//! one `curtaingrid.created` diagnostic naming origin, width, height, spacing,
//! mullion, depth, vertical/horizontal counts, total volume and the entity
//! list.
//!
//! Wiring note (the registration change owns the shared files): declare
//! `mod curtaingrid;` in `app_arch.rs`; add `CommandId::CurtainGrid`,
//! `ArchCommand::CurtainGrid(CurtainGridInput { x, y, z, width, height,
//! spacing, mullion, depth, panel, x_positions, z_positions, material, name })`, the
//! crate-root `CurtainGridInput` re-export, the command table/dispatch entry
//! calling `self.curtain_grid(session, command)` (mapped to
//! `CommandId::CurtainGrid`),
//! the `CURTAINGRID <x> <y> <z> <width> <height> <spacing> <mullion> <depth>
//! [PANEL <thickness>] [XPOS <p1> <p2> ...] [ZPOS <p1> <p2> ...]
//! [MATERIAL <material tokens...>] [NAME <name tokens...>]` text parser
//! (missing or unparseable tokens report `curtaingrid.payload`; `MATERIAL` is
//! before `NAME` and swallows tokens up to `NAME` or the end; `NAME` is last
//! and swallows the remaining tokens),
//! and
//! `mod bim_r45_curtain_grid;` / `mod bim_r47_curtain_panel;` /
//! `mod bim_r48_curtain_grid_positions;` /
//! `mod bim_r50_curtain_grid_material;` in `tests/drawing/mod.rs`.

#![allow(unused_imports, unused_macros)]
use super::*;

use super::curtain_by_face::MAX_CURTAIN_FRAMES;
use cad_db::BimPropertySet;
use cad_domain::{Body3d, BodyKind, BrepCurve, Point3};

const MARKER: &str = "curtaingrid";
const COMMAND: &str = "CURTAINGRID";
const CATEGORY: &str = "mullion";
const NAME_PREFIX: &str = "Mullion";
const PANEL_CATEGORY: &str = "curtain_panel";
const PANEL_PREFIX: &str = "Panel";
/// Smallest clear bay width/height a panel accepts. A bay at or below this
/// tolerance is degenerate (usually because adjacent mullions touch/overlap)
/// and refuses the command as `curtaingrid.panel`.
const MIN_PANEL_BAY: f64 = 1e-9;

/// One glazing bay between two vertical and two horizontal mullion centerlines.
struct PanelBay {
    x_low: f64,
    x_high: f64,
    z_low: f64,
    z_high: f64,
    width: f64,
    height: f64,
}

fn invalid_grid(suffix: &str, detail: impl std::fmt::Display) -> CadError {
    invalid(&format!("{MARKER}.{suffix}"), detail)
}

/// A finite coordinate within the architecture extent bound.
fn grid_coordinate(axis: &str, value: f64) -> CadResult<f64> {
    if !value.is_finite() || value.abs() > MAX_ELEMENT_EXTENT {
        return Err(invalid_grid(
            axis,
            format!(
                "the curtain grid {axis} coordinate must be finite and within ±{MAX_ELEMENT_EXTENT}, got {value}"
            ),
        ));
    }
    Ok(value)
}

/// Grid line positions along one span: `0, spacing, ...` plus the exact end
/// `length` (an exact multiple is not duplicated).
///
/// Mirrors `curtain_by_face::axis_grid_positions`, including the per-axis
/// `MAX_CURTAIN_FRAMES` cap so a tiny spacing can never loop unbounded; the
/// combined vertical + horizontal limit is checked by the caller. Positions
/// are local to the grid origin (the caller adds `x` / `z`).
fn axis_grid_positions(length: f64, spacing: f64) -> CadResult<Vec<f64>> {
    let tolerance = 1e-9 * length.max(1.0);
    let mut positions = vec![0.0];
    let mut index = 1u64;
    loop {
        if positions.len() >= MAX_CURTAIN_FRAMES {
            return Err(invalid_grid(
                "count",
                format!(
                    "the curtain grid exceeds the {MAX_CURTAIN_FRAMES}-frame limit along one axis"
                ),
            ));
        }
        let position = index as f64 * spacing;
        if !(position.is_finite() && position < length - tolerance) {
            break;
        }
        positions.push(position);
        index += 1;
    }
    positions.push(length);
    if positions.len() > MAX_CURTAIN_FRAMES {
        return Err(invalid_grid(
            "count",
            format!("the curtain grid exceeds the {MAX_CURTAIN_FRAMES}-frame limit along one axis"),
        ));
    }
    Ok(positions)
}

/// Grid line positions along one span, including explicit `XPOS` / `ZPOS`
/// local offsets.
///
/// An empty explicit list keeps the legacy uniform [`axis_grid_positions`]
/// rule (both ends included). A non-empty list is used verbatim: at least two
/// finite positions, each within `0..=length` (inclusive) and strictly
/// increasing with no tolerance; `0` and `length` are not added automatically.
/// Any violation refuses as `curtaingrid.positions`.
fn axis_positions(axis: &str, length: f64, spacing: f64, positions: &[f64]) -> CadResult<Vec<f64>> {
    if positions.is_empty() {
        return axis_grid_positions(length, spacing);
    }
    if positions.len() < 2 {
        return Err(invalid_grid(
            "positions",
            format!(
                "the curtain grid {axis} needs at least two positions, got {}",
                positions.len()
            ),
        ));
    }
    for (index, &position) in positions.iter().enumerate() {
        if !position.is_finite() {
            return Err(invalid_grid(
                "positions",
                format!("the curtain grid {axis} position {index} must be finite, got {position}"),
            ));
        }
        if !(0.0..=length).contains(&position) {
            return Err(invalid_grid(
                "positions",
                format!(
                    "the curtain grid {axis} position {index} must be within 0..={length}, got {position}"
                ),
            ));
        }
        if index > 0 && position <= positions[index - 1] {
            return Err(invalid_grid(
                "positions",
                format!(
                    "the curtain grid {axis} positions must be strictly increasing; position {index} ({position}) is not greater than {}",
                    positions[index - 1]
                ),
            ));
        }
    }
    Ok(positions.to_vec())
}

/// The vertical mullion footprint at `z`: width along X, depth along Y,
/// corners counter-clockwise about `+Z` (`(-,-) -> (+,-) -> (+,+) -> (-,+)`).
fn vertical_footprint_curves(
    center_x: f64,
    y: f64,
    z: f64,
    mullion: f64,
    depth: f64,
) -> Vec<BrepCurve> {
    let half_width = mullion * 0.5;
    let half_depth = depth * 0.5;
    let corners = [
        Point3 {
            x: center_x - half_width,
            y: y - half_depth,
            z,
        },
        Point3 {
            x: center_x + half_width,
            y: y - half_depth,
            z,
        },
        Point3 {
            x: center_x + half_width,
            y: y + half_depth,
            z,
        },
        Point3 {
            x: center_x - half_width,
            y: y + half_depth,
            z,
        },
    ];
    (0..corners.len())
        .map(|index| BrepCurve::Line {
            start: corners[index],
            end: corners[(index + 1) % corners.len()],
        })
        .collect()
}

/// The horizontal mullion cross-section in the YZ plane at `x`: depth along Y,
/// mullion height along Z, corners counter-clockwise about `+X`
/// (`(-,-) -> (+,-) -> (+,+) -> (-,+)` in `(y, z)`).
fn horizontal_footprint_curves(
    x: f64,
    y: f64,
    center_z: f64,
    mullion: f64,
    depth: f64,
) -> Vec<BrepCurve> {
    let half_height = mullion * 0.5;
    let half_depth = depth * 0.5;
    let corners = [
        Point3 {
            x,
            y: y - half_depth,
            z: center_z - half_height,
        },
        Point3 {
            x,
            y: y + half_depth,
            z: center_z - half_height,
        },
        Point3 {
            x,
            y: y + half_depth,
            z: center_z + half_height,
        },
        Point3 {
            x,
            y: y - half_depth,
            z: center_z + half_height,
        },
    ];
    (0..corners.len())
        .map(|index| BrepCurve::Line {
            start: corners[index],
            end: corners[(index + 1) % corners.len()],
        })
        .collect()
}

/// The panel footprint on the horizontal plane `z_low`: clear width along X,
/// thickness along Y, corners counter-clockwise about `+Z`
/// (`(-,-) -> (+,-) -> (+,+) -> (-,+)`), extruded along `+Z` by the clear bay
/// height.
fn panel_footprint_curves(
    x_low: f64,
    x_high: f64,
    y: f64,
    z_low: f64,
    thickness: f64,
) -> Vec<BrepCurve> {
    let half_thickness = thickness * 0.5;
    let corners = [
        Point3 {
            x: x_low,
            y: y - half_thickness,
            z: z_low,
        },
        Point3 {
            x: x_high,
            y: y - half_thickness,
            z: z_low,
        },
        Point3 {
            x: x_high,
            y: y + half_thickness,
            z: z_low,
        },
        Point3 {
            x: x_low,
            y: y + half_thickness,
            z: z_low,
        },
    ];
    (0..corners.len())
        .map(|index| BrepCurve::Line {
            start: corners[index],
            end: corners[(index + 1) % corners.len()],
        })
        .collect()
}

/// Confirm the modeler answered one exact closed solid shell with faces.
fn grid_single_closed_solid(body: &Body3d, noun: &str) -> CadResult<()> {
    let Some(brep) = body.exact_brep() else {
        return Err(invalid_grid(
            "solid",
            format!("the solid modeler returned no exact B-Rep for {noun}"),
        ));
    };
    let shells = brep.shells.len();
    let faces = brep.face_count();
    if body.kind == BodyKind::Solid && shells == 1 && faces > 0 {
        return Ok(());
    }
    Err(invalid_grid(
        "solid",
        format!(
            "the solid modeler must return exactly one closed solid body; got {shells} shell(s) with {faces} face(s)"
        ),
    ))
}

/// One native element's `Identity Data` pset: the legacy `Category` / `Name` /
/// `Title` rows, plus `Group` only when the optional grid name is present and
/// `Material` only for panels when the optional panel material is present
/// (frames always pass `None`, so a frame never carries `Material`).
fn identity_data_pset(
    category: &str,
    name: &str,
    group: Option<&str>,
    material: Option<&str>,
) -> BimPropertySet {
    let mut properties = vec![
        text_property("Category", category),
        text_property("Name", name),
        text_property("Title", name),
    ];
    if let Some(group) = group {
        properties.push(text_property("Group", group));
    }
    if let Some(material) = material {
        properties.push(text_property("Material", material));
    }
    pset("Identity Data", properties)
}

impl Application {
    /// `CURTAINGRID <x> <y> <z> <width> <height> <spacing> <mullion> <depth>`:
    /// create every vertical and horizontal mullion of the grid in one
    /// transaction (one revision, one undo step).
    pub(crate) fn curtain_grid(
        &mut self,
        session: &mut SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let input = match &command.payload {
            CommandPayload::Architecture(ArchCommand::CurtainGrid(input)) => input,
            _ => {
                return Err(invalid_grid(
                    "payload",
                    format!(
                        "{COMMAND} takes <x> <y> <z> <width> <height> <spacing> <mullion> <depth>"
                    ),
                ))
            }
        };
        let x = grid_coordinate("x", input.x)?;
        let y = grid_coordinate("y", input.y)?;
        let z = grid_coordinate("z", input.z)?;
        let width = validate_length("curtaingrid.size", "the curtain grid width", input.width)?;
        let height = validate_length("curtaingrid.size", "the curtain grid height", input.height)?;
        let spacing = validate_length(
            "curtaingrid.size",
            "the curtain grid spacing",
            input.spacing,
        )?;
        let mullion = validate_length(
            "curtaingrid.size",
            "the curtain grid mullion width",
            input.mullion,
        )?;
        let depth = validate_length(
            "curtaingrid.size",
            "the curtain grid mullion depth",
            input.depth,
        )?;
        let panel = match input.panel {
            Some(thickness) => Some(validate_length(
                "curtaingrid.panel",
                "the curtain grid panel thickness",
                thickness,
            )?),
            None => None,
        };
        let x_positions = axis_positions("XPOS", width, spacing, &input.x_positions)?;
        let z_positions = axis_positions("ZPOS", height, spacing, &input.z_positions)?;
        let vertical_count = x_positions.len();
        let horizontal_count = z_positions.len();
        let count = vertical_count + horizontal_count;
        if count > MAX_CURTAIN_FRAMES {
            return Err(invalid_grid(
                "count",
                format!(
                    "the curtain grid would create {vertical_count} vertical + {horizontal_count} horizontal = {count} frames; the limit is {MAX_CURTAIN_FRAMES}"
                ),
            ));
        }
        // Panels are only planned when requested, so the frame-only path keeps
        // its exact legacy behavior. Bays run i (X) outer, j (Z) inner; the
        // clear width/height is the gap between the adjacent mullions' inner
        // faces (their centerlines sit on the grid lines).
        let mut bays: Vec<PanelBay> = Vec::new();
        if panel.is_some() {
            let xs: Vec<f64> = x_positions.iter().map(|&position| x + position).collect();
            let zs: Vec<f64> = z_positions.iter().map(|&position| z + position).collect();
            bays.reserve((xs.len() - 1) * (zs.len() - 1));
            for i in 0..xs.len() - 1 {
                for j in 0..zs.len() - 1 {
                    let x_low = xs[i] + mullion * 0.5;
                    let x_high = xs[i + 1] - mullion * 0.5;
                    let z_low = zs[j] + mullion * 0.5;
                    let z_high = zs[j + 1] - mullion * 0.5;
                    let bay_width = x_high - x_low;
                    let bay_height = z_high - z_low;
                    if !(bay_width.is_finite() && bay_height.is_finite())
                        || bay_width <= MIN_PANEL_BAY
                        || bay_height <= MIN_PANEL_BAY
                    {
                        return Err(invalid_grid(
                            "panel",
                            format!(
                                "curtain grid bay ({i}, {j}) has clear width {bay_width} and height {bay_height}; panels require a positive clear bay above {MIN_PANEL_BAY} between the mullion inner faces"
                            ),
                        ));
                    }
                    bays.push(PanelBay {
                        x_low,
                        x_high,
                        z_low,
                        z_high,
                        width: bay_width,
                        height: bay_height,
                    });
                }
            }
            let total = count + bays.len();
            if total > MAX_CURTAIN_FRAMES {
                return Err(invalid_grid(
                    "count",
                    format!(
                        "the curtain grid would create {vertical_count} vertical + {horizontal_count} horizontal = {count} frames + {} panels = {total} elements; the limit is {MAX_CURTAIN_FRAMES}",
                        bays.len()
                    ),
                ));
            }
        }
        // The optional panel material is validated only when present, after
        // every legacy check, so a `None` material keeps the exact legacy
        // error order. A material without `PANEL`, or an invalid material
        // text, still refuses before any modeler call/write. `MATERIAL` sits
        // before `NAME` in the grammar, so it is checked before the group name.
        let panel_material = match input.material.as_deref() {
            Some(raw) => {
                if panel.is_none() {
                    return Err(invalid_grid(
                        "material",
                        "the curtain grid MATERIAL requires a PANEL thickness",
                    ));
                }
                Some(validate_name("curtaingrid.material", raw)?)
            }
            None => None,
        };
        // The optional group name is validated after every legacy check so a
        // `None` name (or a payload without `NAME`) keeps the exact legacy
        // error order; a bad name still refuses before any modeler call/write.
        let group_name = match input.name.as_deref() {
            Some(raw) => Some(validate_name("curtaingrid.name", raw)?),
            None => None,
        };
        let group = group_name.as_deref();
        // Names are consecutive from the shared mullion count; levels are read
        // once from the pre-insert drawing (one frame never sees another).
        let (first_number, vertical_level, horizontal_levels, panel_first_number, panel_levels) = {
            let drawing = self.drawing(command.document)?;
            let first_name = auto_name(drawing, CATEGORY, NAME_PREFIX);
            let first_number = first_name
                .rsplit_once(' ')
                .and_then(|(_, number)| number.parse::<usize>().ok())
                .unwrap_or(1);
            let vertical_level = level_pset_for_z(drawing, z);
            let horizontal_levels: Vec<Option<BimPropertySet>> = z_positions
                .iter()
                .map(|&local_z| level_pset_for_z(drawing, z + local_z))
                .collect();
            let (panel_first_number, panel_levels) = if panel.is_some() {
                let panel_first_name = auto_name(drawing, PANEL_CATEGORY, PANEL_PREFIX);
                let panel_first_number = panel_first_name
                    .rsplit_once(' ')
                    .and_then(|(_, number)| number.parse::<usize>().ok())
                    .unwrap_or(1);
                let panel_levels: Vec<Option<BimPropertySet>> = bays
                    .iter()
                    .map(|bay| level_pset_for_z(drawing, (bay.z_low + bay.z_high) * 0.5))
                    .collect();
                (panel_first_number, panel_levels)
            } else {
                (1usize, Vec::<Option<BimPropertySet>>::new())
            };
            (
                first_number,
                vertical_level,
                horizontal_levels,
                panel_first_number,
                panel_levels,
            )
        };
        let name_for = |index: usize| format!("{NAME_PREFIX} {}", first_number + index);
        let mut entries: Vec<ArchitectureEntry> = Vec::with_capacity(count + bays.len());
        let mut volume = 0.0;
        for (index, &local_x) in x_positions.iter().enumerate() {
            let center_x = x + local_x;
            let name = name_for(index);
            let curves = vertical_footprint_curves(center_x, y, z, mullion, depth);
            let body = self.exact_solid(
                session,
                command,
                &curves,
                Point3 {
                    x: 0.0,
                    y: 0.0,
                    z: 1.0,
                },
                height,
                MARKER,
            )?;
            grid_single_closed_solid(&body, "the vertical curtain grid mullion")?;
            let frame_volume = mullion * depth * height;
            let mut psets = vec![
                pset(
                    "Dimensions",
                    vec![
                        real_property("X", center_x),
                        real_property("Y", y),
                        real_property("Z", z),
                        real_property("Height", height),
                        real_property("Width", mullion),
                        real_property("Depth", depth),
                        real_property("Volume", frame_volume),
                    ],
                ),
                identity_data_pset(CATEGORY, &name, group, None),
            ];
            if let Some(level) = vertical_level.clone() {
                psets.push(level);
            }
            let element = native_element(CATEGORY, &name, psets);
            entries.push(
                ArchitectureEntry::typed(
                    SemanticGeometry::Body3d(Box::new(body)),
                    crate::app_drawing::solids::SOLID_TYPE_KEY,
                )
                .with_element(element),
            );
            volume += frame_volume;
        }
        for (index, &local_z) in z_positions.iter().enumerate() {
            let center_z = z + local_z;
            let name = name_for(vertical_count + index);
            let curves = horizontal_footprint_curves(x, y, center_z, mullion, depth);
            let body = self.exact_solid(
                session,
                command,
                &curves,
                Point3 {
                    x: 1.0,
                    y: 0.0,
                    z: 0.0,
                },
                width,
                MARKER,
            )?;
            grid_single_closed_solid(&body, "the horizontal curtain grid mullion")?;
            let frame_volume = width * mullion * depth;
            let mut psets = vec![
                pset(
                    "Dimensions",
                    vec![
                        real_property("X", x),
                        real_property("Y", y),
                        real_property("Z", center_z),
                        real_property("Length", width),
                        real_property("Height", mullion),
                        real_property("Depth", depth),
                        real_property("Volume", frame_volume),
                    ],
                ),
                identity_data_pset(CATEGORY, &name, group, None),
            ];
            if let Some(level) = horizontal_levels[index].clone() {
                psets.push(level);
            }
            let element = native_element(CATEGORY, &name, psets);
            entries.push(
                ArchitectureEntry::typed(
                    SemanticGeometry::Body3d(Box::new(body)),
                    crate::app_drawing::solids::SOLID_TYPE_KEY,
                )
                .with_element(element),
            );
            volume += frame_volume;
        }
        let mut panel_volume = 0.0;
        if let Some(thickness) = panel {
            for (index, bay) in bays.iter().enumerate() {
                let name = format!("{PANEL_PREFIX} {}", panel_first_number + index);
                let curves = panel_footprint_curves(bay.x_low, bay.x_high, y, bay.z_low, thickness);
                let body = self.exact_solid(
                    session,
                    command,
                    &curves,
                    Point3 {
                        x: 0.0,
                        y: 0.0,
                        z: 1.0,
                    },
                    bay.height,
                    MARKER,
                )?;
                grid_single_closed_solid(&body, "the curtain grid panel")?;
                let panel_volume_one = bay.width * bay.height * thickness;
                let center_x = (bay.x_low + bay.x_high) * 0.5;
                let center_z = (bay.z_low + bay.z_high) * 0.5;
                let mut psets = vec![
                    pset(
                        "Dimensions",
                        vec![
                            real_property("X", center_x),
                            real_property("Y", y),
                            real_property("Z", center_z),
                            real_property("Width", bay.width),
                            real_property("Height", bay.height),
                            real_property("Thickness", thickness),
                            real_property("Volume", panel_volume_one),
                        ],
                    ),
                    identity_data_pset(PANEL_CATEGORY, &name, group, panel_material.as_deref()),
                ];
                if let Some(level) = panel_levels[index].clone() {
                    psets.push(level);
                }
                let element = native_element(PANEL_CATEGORY, &name, psets);
                entries.push(
                    ArchitectureEntry::typed(
                        SemanticGeometry::Body3d(Box::new(body)),
                        crate::app_drawing::solids::SOLID_TYPE_KEY,
                    )
                    .with_element(element),
                );
                panel_volume += panel_volume_one;
            }
        }
        let mut outcome = self.insert_with_bim(session, command, entries, MARKER)?;
        let entity_list = outcome
            .objects
            .iter()
            .map(|object| object.0.to_string())
            .collect::<Vec<_>>()
            .join(", ");
        let mut message = format!(
            "{COMMAND}: created {vertical_count} vertical + {horizontal_count} horizontal = {count} mullions at ({x}, {y}, {z}) with width {width}, height {height}, spacing {spacing}, mullion {mullion}, depth {depth}, volume {volume}; entities [{entity_list}]"
        );
        if let Some(thickness) = panel {
            let panel_count = bays.len();
            let first_panel = outcome.objects.get(count).map_or(0, |object| object.0);
            let last_panel = outcome
                .objects
                .get(count + panel_count.saturating_sub(1))
                .map_or(0, |object| object.0);
            message.push_str(&format!(
                "; panels {panel_count} with thickness {thickness}, volume {panel_volume}; panel entities [{first_panel}..{last_panel}]"
            ));
        }
        if let Some(material) = panel_material.as_deref() {
            message.push_str(&format!("; material {material}"));
        }
        if let Some(group) = group {
            message.push_str(&format!("; group {group}"));
        }
        outcome.diagnostics = vec![Diagnostic {
            object: outcome.objects.first().copied(),
            code: format!("{MARKER}.created"),
            message,
        }];
        Ok(outcome)
    }
}
