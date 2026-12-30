//! `SPOTELEVATION <x> <y>`: a static spot-elevation annotation on the
//! model-space `z = 0` plane.
//!
//! A spot elevation is one selectable model-space `TEXT` entity (`AcDbText`)
//! whose content is the elevation of the active viewport's work plane. Its
//! left/bottom anchor is `(x, y, 0)` with text height `2.5` drawing units and
//! zero rotation. The command writes no leader LINE: the TEXT row itself is the
//! annotation marker, and `(x, y)` is always the insertion point of that row
//! (no hidden label offset). Every accepted command creates a **new** annotation
//! row; there is no update-in-place and no duplicate suppression.
//!
//! # Syntax and elevation text
//!
//! `SPOTELEVATION <x> <y>` takes exactly two signed decimal tokens, the
//! insertion coordinates `x` and `y`. They are **not** the elevation value.
//! The elevation value is the active viewport's work-plane origin `z`
//! (`self.workspace.viewports.get(&command.viewport)?.work_plane.origin.z`),
//! i.e. the plane `UCS`/`WORKPLANESET` moved the active viewport to.
//!
//! The annotation text is `format!("{:.2}", z)`: two fraction digits, no
//! leading `+` for positive values (`0.00`, `3.50`, `-1.25`). Negative zero
//! (the IEEE 754 `-0.0` value as well as `+0.0`) is normalised to `0.00` before
//! formatting. The same formatted string is stored in the TEXT row and the
//! `Text` property, while the `Elevation` property keeps the exact finite
//! work-plane `z` (with `-0.0` normalised to `0.0`).
//!
//! # BIM identity, transaction and history
//!
//! The TEXT carries one native BIM element of category `spot_elevation`, named
//! by `auto_name(drawing, "spot_elevation", "Spot Elevation")` (`Spot
//! Elevation 1`, `Spot Elevation 2`, ...; the name counts existing stored
//! elements, never the formatted text). Its single `Identity Data` pset records
//! `Category = "spot_elevation"`, `Name`, `Text` (the formatted elevation),
//! `X` and `Y` (real, the command insertion point) and `Elevation` (real, the
//! active viewport work-plane `z`). Geometry and BIM identity commit together
//! in one revision and one undo step; one undo removes the TEXT and its BIM
//! block, and redo restores both. The TEXT row is placed on the session active
//! layer in Model space with `draw_order` equal to the current maximum
//! model-space `draw_order + 1`, so a second spot elevation follows the first.
//!
//! The outcome reports the new entity id in `objects` and one
//! `spotelevation.applied` diagnostic naming the element, the elevation, the
//! formatted text, the insertion point `(x, y)`, the entity id and the number
//! of created entities.
//!
//! Refusals happen before any write (zero revision, zero undo step, zero new
//! entities and zero BIM rows):
//! `spotelevation.payload` (the command did not carry a `SpotElevationInput`),
//! `spotelevation.x` / `spotelevation.y` (non-finite or outside the
//! architecture extent `±1000000`), `spotelevation.viewport` (the command's
//! viewport is not in the workspace), and `spotelevation.elevation` (the
//! viewport's work-plane `z` is not finite). A session active layer that does
//! not exist is refused by the shared insert path with `arch.layer_missing`.
//!
//! Wiring note: the registration change declares `mod spot_elevation;` in
//! `app_arch.rs`, adds `CommandId::SpotElevation`,
//! `ArchCommand::SpotElevation(SpotElevationInput { x, y })`, the crate-root
//! re-export of `SpotElevationInput`, the command table/dispatch entry calling
//! `self.spot_elevation(session, command)`, the `SPOTELEVATION <x> <y>` text
//! parser (which enforces exactly two signed decimal tokens), and this
//! command's test module from `tests/drawing/mod.rs`.

use super::tag::ANNOTATION_TEXT_HEIGHT;
use super::*;

/// Validate one spot-elevation insertion coordinate: finite and within the
/// architecture extent.
fn spot_elevation_coordinate(axis: &str, value: f64) -> CadResult<f64> {
    let bound = super::MAX_ELEMENT_EXTENT;
    if !value.is_finite() || value.abs() > bound {
        return Err(invalid(
            &format!("spotelevation.{axis}"),
            format!(
                "the SPOTELEVATION {axis} coordinate must be finite and within ±{bound}, got {value}"
            ),
        ));
    }
    Ok(value)
}

/// Format an elevation as the annotation text: two fraction digits, with
/// negative zero normalised to `0.00`.
fn spot_elevation_text(elevation: f64) -> String {
    let value = if elevation == 0.0 { 0.0 } else { elevation };
    format!("{value:.2}")
}

impl Application {
    /// `SPOTELEVATION <x> <y>`: one static model-space spot-elevation
    /// annotation whose text is the active viewport work-plane elevation.
    pub(crate) fn spot_elevation(
        &mut self,
        session: &mut SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let input =
            match &command.payload {
                CommandPayload::Architecture(ArchCommand::SpotElevation(input)) => input,
                _ => return Err(invalid(
                    "spotelevation.payload",
                    "SPOTELEVATION takes exactly two tokens: <x> <y> (the elevation comes from \
                     the active viewport work plane)",
                )),
            };
        let x = spot_elevation_coordinate("x", input.x)?;
        let y = spot_elevation_coordinate("y", input.y)?;
        let elevation = self
            .workspace
            .viewports
            .get(&command.viewport)
            .map(|viewport| viewport.work_plane.origin.z)
            .ok_or_else(|| {
                invalid(
                    "spotelevation.viewport",
                    format!("unknown viewport {}", command.viewport.0),
                )
            })?;
        if !elevation.is_finite() {
            return Err(invalid(
                "spotelevation.elevation",
                format!("the active viewport work-plane elevation must be finite, got {elevation}"),
            ));
        }
        let elevation = if elevation == 0.0 { 0.0 } else { elevation };
        let text = spot_elevation_text(elevation);
        let position = Point3 { x, y, z: 0.0 };
        let name = {
            let drawing = self.drawing(command.document)?;
            auto_name(drawing, "spot_elevation", "Spot Elevation")
        };
        let element = native_element(
            "spot_elevation",
            &name,
            vec![pset(
                "Identity Data",
                vec![
                    text_property("Category", "spot_elevation"),
                    text_property("Name", &name),
                    text_property("Text", &text),
                    real_property("X", x),
                    real_property("Y", y),
                    real_property("Elevation", elevation),
                ],
            )],
        );
        let entry =
            text_entry(position, text.clone(), ANNOTATION_TEXT_HEIGHT).with_element(element);
        let mut outcome = self.insert_with_bim(session, command, vec![entry], "spotelevation")?;
        let entity_id = outcome.objects.first().copied();
        let count = outcome.objects.len();
        let noun = if count == 1 { "entity" } else { "entities" };
        outcome.diagnostics = vec![Diagnostic {
            object: entity_id,
            code: "spotelevation.applied".into(),
            message: format!(
                "SPOTELEVATION: created `{name}` with elevation {elevation:.2} and text \
                 `{text}` at ({x}, {y}) as entity {} ({count} {noun})",
                entity_id
                    .map(|id| id.0.to_string())
                    .unwrap_or_else(|| "?".to_string())
            ),
        }];
        Ok(outcome)
    }
}
