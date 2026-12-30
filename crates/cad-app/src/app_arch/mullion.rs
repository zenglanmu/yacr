//! `MULLION <x> <y> <z> <height> <width> <depth> [name...]`: one exact
//! vertical mullion solid.
//!
//! The command creates **one** model-space `AcDb3dSolid` body whose exact
//! B-Rep is a rectangular prism:
//!
//! * footprint on the horizontal plane `z`: the rectangle
//!   `[x - width/2, x + width/2] x [y - depth/2, y + depth/2]`, with the width
//!   along X and the depth along Y (corners wound counter-clockwise about
//!   `+Z`),
//! * extrusion direction `+Z` by `height`.
//!
//! The footprint is extruded through the carrier's injected exact-solid
//! modeler (`exact_solid` → `ExtrudeProfile`). A carrier without a modeler
//! refuses with the stable `unsupported-runtime: solid-modeler` marker; a
//! running solid boolean refuses with `mullion.kernel_busy` instead of queueing
//! behind the kernel. A modeler answer that is not one exact closed solid
//! (not `BodyKind::Solid`, one shell, at least one face) is refused as
//! `mullion.solid` before any write.
//!
//! # Syntax and validation
//!
//! `MULLION <x> <y> <z> <height> <width> <depth> [name...]`.
//!
//! * `x`, `y`, `z`: finite and within `±1000000` (`mullion.x`, `mullion.y`,
//!   `mullion.z`).
//! * `height`, `width`, `depth`: finite, `> 0` and `≤ 1000000`
//!   (`mullion.size`).
//! * optional name: the remaining tokens joined with single spaces and trimmed,
//!   `1..=64` characters, no control characters, internal spaces allowed
//!   (`mullion.name`). The parser owns joining/trimming and reports missing or
//!   unparseable tokens as `mullion.payload`; the typed payload entering this
//!   module is also checked for the matching `ArchCommand::Mullion` and a bad
//!   payload reports `mullion.payload`.
//!
//! Every refusal happens before staging: zero revision change, zero new
//! entities/BIM rows and zero undo step.
//!
//! # BIM identity, naming and transaction
//!
//! The body is stored under `SOLID_TYPE_KEY` (`AcDb3dSolid`) on the session
//! active layer in Model space, with `draw_order` = the current maximum
//! model-space `draw_order + 1`. Its native BIM element has category
//! `mullion`, source `native` and evidence `declared`:
//!
//! * `Identity Data`: `Category = "mullion"`, `Name = name`,
//!   `Title = name`.
//! * `Dimensions`: `X`, `Y`, `Z`, `Height`, `Width`, `Depth`, `Volume` (all
//!   Real; `Volume = width * depth * height`).
//! * `Level` when a native `LEVEL` sits at the base elevation `z` (the shared
//!   `level_pset_for_z` association).
//!
//! An explicit name is validated as given. Explicit duplicate names are
//! **allowed** (like `WALL`/`ROOM`/`AREATAG`; they are not treated as an
//! error). Without a name the element uses `auto_name(drawing, "mullion",
//! "Mullion")`, which counts stored `mullion` rows (`Mullion 1`,
//! `Mullion 2`, ...; an explicit named row also advances the count, matching
//! the other native architecture commands).
//!
//! Geometry and BIM identity commit through one `insert_with_bim` call in one
//! revision and one undo step (undo removes the body and its BIM block, redo
//! restores both). The outcome reports the new entity id in `objects` and one
//! `mullion.created` diagnostic naming the element, its position, width/depth/
//! height, volume and entity id.
//!
//! Wiring note (the registration change owns the shared files): declare
//! `mod mullion;` in `app_arch.rs`; add `CommandId::Mullion`,
//! `ArchCommand::Mullion(MullionInput { x, y, z, height, width, depth, name })`,
//! the crate-root `MullionInput` re-export, the command table/dispatch entry
//! calling `self.mullion(session, command)`, the `MULLION <x> <y> <z>
//! <height> <width> <depth> [name...]` text parser (reporting missing fields
//! or unparseable extra tokens as `mullion.payload`, and joining the remaining
//! name tokens with single spaces), and `mod bim_r31_mullion;` in
//! `tests/drawing/mod.rs`.
//!
//! # Horizontal mullion (`MULLIONH`)
//!
//! `MULLIONH <x> <y> <z> <length> <height> <depth> [name...]` creates the same
//! kind of exact solid, but along `+X`: the cross-section sits in the YZ plane
//! at `x`, centered on `(y, z)` with `depth` along Y and `height` along Z
//! (corners wound counter-clockwise about `+X`, i.e. `(-,-) -> (+,-) -> (+,+)
//! -> (-,+)` in `(y, z)`), extruded through `exact_solid` by `length` along
//! `(1, 0, 0)`. Validation mirrors the vertical command with the `mullionh.*`
//! error markers (`mullionh.x/y/z`, `mullionh.size`, `mullionh.name`,
//! `mullionh.payload`, `mullionh.kernel_busy`, `mullionh.solid`).
//!
//! It shares the vertical mullion's BIM category `mullion`, and therefore its
//! `Dimensions` pset uses `Length`/`Height`/`Depth` (`Volume = length * height
//! * depth`) instead of `Width`. Auto-naming still calls `auto_name(drawing,
//! "mullion", "Mullion")`, so vertical and horizontal mullions advance one
//! shared count; explicit duplicate names remain allowed. The success
//! diagnostic stays on `mullion.created` and names `MULLIONH`, the element,
//! position, dimensions, volume and entity id.
//!
//! Wiring for the horizontal form: add `CommandId::MullionH`,
//! `ArchCommand::MullionH(MullionHInput { x, y, z, length, height, depth, name })`,
//! the crate-root `MullionHInput` re-export, the command table/dispatch entry
//! calling `self.mullion_horizontal(session, command)`, the parser for
//! `MULLIONH <x> <y> <z> <length> <height> <depth> [name...]` (same
//! joining/trimming and `mullionh.payload` reporting as `MULLION`), and
//! `mod bim_r36_mullion_horizontal;` in `tests/drawing/mod.rs`.

#![allow(unused_imports, unused_macros)]
use super::*;

use cad_domain::{Body3d, BodyKind, BrepCurve, Point3};

const MARKER: &str = "mullion";
const COMMAND: &str = "MULLION";
const CATEGORY: &str = "mullion";
const NAME_PREFIX: &str = "Mullion";
const HORIZONTAL_MARKER: &str = "mullionh";
const HORIZONTAL_COMMAND: &str = "MULLIONH";

fn invalid_mullion(suffix: &str, detail: impl std::fmt::Display) -> CadError {
    invalid(&format!("{MARKER}.{suffix}"), detail)
}

/// A finite coordinate within the architecture extent bound.
fn mullion_coordinate(axis: &str, value: f64) -> CadResult<f64> {
    if !value.is_finite() || value.abs() > MAX_ELEMENT_EXTENT {
        return Err(invalid_mullion(
            axis,
            format!(
                "the mullion {axis} coordinate must be finite and within ±{MAX_ELEMENT_EXTENT}, got {value}"
            ),
        ));
    }
    Ok(value)
}

/// The footprint rectangle at `z`, wound counter-clockwise about `+Z`.
///
/// Width runs along X and depth along Y, so the edge order is
/// `(-,-) -> (+,-) -> (+,+) -> (-,+)` in `(x, y)`.
fn footprint_curves(x: f64, y: f64, z: f64, width: f64, depth: f64) -> Vec<BrepCurve> {
    let half_width = width * 0.5;
    let half_depth = depth * 0.5;
    let corners = [
        Point3 {
            x: x - half_width,
            y: y - half_depth,
            z,
        },
        Point3 {
            x: x + half_width,
            y: y - half_depth,
            z,
        },
        Point3 {
            x: x + half_width,
            y: y + half_depth,
            z,
        },
        Point3 {
            x: x - half_width,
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

/// Confirm the modeler answered one exact solid shell with faces.
fn single_closed_solid(body: &Body3d, marker: &str, noun: &str) -> CadResult<()> {
    let Some(brep) = body.exact_brep() else {
        return Err(invalid(
            &format!("{marker}.solid"),
            format!("the solid modeler returned no exact B-Rep for {noun}"),
        ));
    };
    let shells = brep.shells.len();
    let faces = brep.face_count();
    if body.kind == BodyKind::Solid && shells == 1 && faces > 0 {
        return Ok(());
    }
    Err(invalid(
        &format!("{marker}.solid"),
        format!(
            "the solid modeler must return exactly one closed solid body; got {shells} shell(s) with {faces} face(s)"
        ),
    ))
}

/// A `mullionh.*` named refusal.
fn invalid_horizontal(suffix: &str, detail: impl std::fmt::Display) -> CadError {
    invalid(&format!("{HORIZONTAL_MARKER}.{suffix}"), detail)
}

/// A finite coordinate within the architecture extent bound, reported as
/// `mullionh.<axis>`.
fn horizontal_coordinate(axis: &str, value: f64) -> CadResult<f64> {
    if !value.is_finite() || value.abs() > MAX_ELEMENT_EXTENT {
        return Err(invalid_horizontal(
            axis,
            format!(
                "the horizontal mullion {axis} coordinate must be finite and within ±{MAX_ELEMENT_EXTENT}, got {value}"
            ),
        ));
    }
    Ok(value)
}

/// The cross-section rectangle in the YZ plane at `x`, wound counter-clockwise
/// about `+X`.
///
/// Depth runs along Y and height along Z, so the edge order in `(y, z)` is
/// `(-,-) -> (+,-) -> (+,+) -> (-,+)` at `x`.
fn horizontal_footprint_curves(
    x: f64,
    y: f64,
    z: f64,
    height: f64,
    depth: f64,
) -> Vec<BrepCurve> {
    let half_height = height * 0.5;
    let half_depth = depth * 0.5;
    let corners = [
        Point3 {
            x,
            y: y - half_depth,
            z: z - half_height,
        },
        Point3 {
            x,
            y: y + half_depth,
            z: z - half_height,
        },
        Point3 {
            x,
            y: y + half_depth,
            z: z + half_height,
        },
        Point3 {
            x,
            y: y - half_depth,
            z: z + half_height,
        },
    ];
    (0..corners.len())
        .map(|index| BrepCurve::Line {
            start: corners[index],
            end: corners[(index + 1) % corners.len()],
        })
        .collect()
}

impl Application {
    /// `MULLION <x> <y> <z> <height> <width> <depth> [name...]`: create one
    /// exact vertical mullion with its BIM identity in one transaction.
    pub(crate) fn mullion(
        &mut self,
        session: &mut SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let input = match &command.payload {
            CommandPayload::Architecture(ArchCommand::Mullion(input)) => input,
            _ => {
                return Err(invalid_mullion(
                    "payload",
                    format!("{COMMAND} takes <x> <y> <z> <height> <width> <depth> [name...]"),
                ))
            }
        };
        let x = mullion_coordinate("x", input.x)?;
        let y = mullion_coordinate("y", input.y)?;
        let z = mullion_coordinate("z", input.z)?;
        let height = validate_length("mullion.size", "the mullion height", input.height)?;
        let width = validate_length("mullion.size", "the mullion width", input.width)?;
        let depth = validate_length("mullion.size", "the mullion depth", input.depth)?;
        let name = match input.name.as_deref() {
            Some(raw) => validate_name("mullion.name", raw)?,
            None => auto_name(self.drawing(command.document)?, CATEGORY, NAME_PREFIX),
        };
        let curves = footprint_curves(x, y, z, width, depth);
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
        single_closed_solid(&body, MARKER, "the mullion")?;
        let volume = width * depth * height;
        let psets = {
            let drawing = self.drawing(command.document)?;
            let mut psets = vec![
                pset(
                    "Dimensions",
                    vec![
                        real_property("X", x),
                        real_property("Y", y),
                        real_property("Z", z),
                        real_property("Height", height),
                        real_property("Width", width),
                        real_property("Depth", depth),
                        real_property("Volume", volume),
                    ],
                ),
                pset(
                    "Identity Data",
                    vec![
                        text_property("Category", CATEGORY),
                        text_property("Name", &name),
                        text_property("Title", &name),
                    ],
                ),
            ];
            if let Some(level) = level_pset_for_z(drawing, z) {
                psets.push(level);
            }
            psets
        };
        let element = native_element(CATEGORY, &name, psets);
        let mut outcome = self.insert_with_bim(
            session,
            command,
            vec![ArchitectureEntry::typed(
                SemanticGeometry::Body3d(Box::new(body)),
                crate::app_drawing::solids::SOLID_TYPE_KEY,
            )
            .with_element(element)],
            MARKER,
        )?;
        let entity = outcome.objects.first().map_or(0, |object| object.0);
        outcome.diagnostics = vec![Diagnostic {
            object: outcome.objects.first().copied(),
            code: format!("{MARKER}.created"),
            message: format!(
                "{COMMAND}: created `{name}` at ({x}, {y}, {z}) with width {width}, depth {depth}, height {height} and volume {volume} (entity {entity})"
            ),
        }];
        Ok(outcome)
    }

    /// `MULLIONH <x> <y> <z> <length> <height> <depth> [name...]`: create one
    /// exact horizontal mullion (along `+X`) with its BIM identity in one
    /// transaction.
    pub(crate) fn mullion_horizontal(
        &mut self,
        session: &mut SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let input = match &command.payload {
            CommandPayload::Architecture(ArchCommand::MullionH(input)) => input,
            _ => {
                return Err(invalid_horizontal(
                    "payload",
                    format!(
                        "{HORIZONTAL_COMMAND} takes <x> <y> <z> <length> <height> <depth> [name...]"
                    ),
                ))
            }
        };
        let x = horizontal_coordinate("x", input.x)?;
        let y = horizontal_coordinate("y", input.y)?;
        let z = horizontal_coordinate("z", input.z)?;
        let length = validate_length(
            "mullionh.size",
            "the horizontal mullion length",
            input.length,
        )?;
        let height = validate_length(
            "mullionh.size",
            "the horizontal mullion height",
            input.height,
        )?;
        let depth = validate_length(
            "mullionh.size",
            "the horizontal mullion depth",
            input.depth,
        )?;
        let name = match input.name.as_deref() {
            Some(raw) => validate_name("mullionh.name", raw)?,
            None => auto_name(self.drawing(command.document)?, CATEGORY, NAME_PREFIX),
        };
        let curves = horizontal_footprint_curves(x, y, z, height, depth);
        let body = self.exact_solid(
            session,
            command,
            &curves,
            Point3 {
                x: 1.0,
                y: 0.0,
                z: 0.0,
            },
            length,
            HORIZONTAL_MARKER,
        )?;
        single_closed_solid(&body, HORIZONTAL_MARKER, "the horizontal mullion")?;
        let volume = length * height * depth;
        let psets = {
            let drawing = self.drawing(command.document)?;
            let mut psets = vec![
                pset(
                    "Dimensions",
                    vec![
                        real_property("X", x),
                        real_property("Y", y),
                        real_property("Z", z),
                        real_property("Length", length),
                        real_property("Height", height),
                        real_property("Depth", depth),
                        real_property("Volume", volume),
                    ],
                ),
                pset(
                    "Identity Data",
                    vec![
                        text_property("Category", CATEGORY),
                        text_property("Name", &name),
                        text_property("Title", &name),
                    ],
                ),
            ];
            if let Some(level) = level_pset_for_z(drawing, z) {
                psets.push(level);
            }
            psets
        };
        let element = native_element(CATEGORY, &name, psets);
        let mut outcome = self.insert_with_bim(
            session,
            command,
            vec![ArchitectureEntry::typed(
                SemanticGeometry::Body3d(Box::new(body)),
                crate::app_drawing::solids::SOLID_TYPE_KEY,
            )
            .with_element(element)],
            HORIZONTAL_MARKER,
        )?;
        let entity = outcome.objects.first().map_or(0, |object| object.0);
        outcome.diagnostics = vec![Diagnostic {
            object: outcome.objects.first().copied(),
            code: format!("{MARKER}.created"),
            message: format!(
                "{HORIZONTAL_COMMAND}: created `{name}` at ({x}, {y}, {z}) with length {length}, height {height}, depth {depth} and volume {volume} (entity {entity})"
            ),
        }];
        Ok(outcome)
    }
}
