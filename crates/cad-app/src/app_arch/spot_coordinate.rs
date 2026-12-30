//! `SPOTCOORDINATE <x> <y>`: a static spot-coordinate annotation at the given
//! model-space point.
//!
//! A spot coordinate is one selectable model-space `TEXT` entity (`AcDbText`)
//! whose content reports the coordinates of the point the user chose. Its
//! left/bottom anchor is `(x, y, 0)` with text height `2.5` drawing units and
//! zero rotation. The command writes no leader LINE: the TEXT row itself is the
//! annotation marker, and `(x, y)` is always the insertion point of that row
//! (no hidden label offset). Every accepted command creates a **new** annotation
//! row; there is no update-in-place and no duplicate suppression.
//!
//! # Syntax and coordinate text
//!
//! `SPOTCOORDINATE <x> <y>` takes exactly two signed decimal tokens, the point
//! coordinates `x` and `y`. The annotation text is fixed-format
//! `X: {x:.2}, Y: {y:.2}`: two fraction digits per axis, a leading `-` for
//! negative values, and no `+` for positive values (`X: 0.00, Y: 0.00`,
//! `X: 3.50, Y: -1.25`, `X: -1000000.00, Y: 1000000.00`). Negative zero (the
//! IEEE 754 `-0.0` value as well as `+0.0`) is normalised to `0.00` on each
//! axis before formatting. The same formatted string is stored in the TEXT row
//! and the `Text` property, while the `X` and `Y` properties keep the command
//! coordinates as real values (with `-0.0` normalised to `0.0`).
//!
//! # BIM identity, transaction and history
//!
//! The TEXT carries one native BIM element of category `spot_coordinate`, named
//! by `auto_name(drawing, "spot_coordinate", "Spot Coordinate")` (`Spot
//! Coordinate 1`, `Spot Coordinate 2`, ...; the name counts existing stored
//! elements, never the formatted text). Its single `Identity Data` pset records
//! `Category = "spot_coordinate"`, `Name`, `Text` (the formatted coordinate
//! string), `X` and `Y` (real, the command insertion point). Geometry and BIM
//! identity commit together in one revision and one undo step; one undo removes
//! the TEXT and its BIM block, and redo restores both. The TEXT row is placed on
//! the session active layer in Model space with `draw_order` equal to the
//! current maximum model-space `draw_order + 1`, so a second spot coordinate
//! follows the first.
//!
//! The outcome reports the new entity id in `objects` and one
//! `spotcoordinate.applied` diagnostic naming the element, the formatted text,
//! the insertion point `(x, y)`, the entity id and the number of created
//! entities.
//!
//! Refusals happen before any write (zero revision, zero undo step, zero new
//! entities and zero BIM rows):
//! `spotcoordinate.payload` (the command did not carry a `SpotCoordinateInput`),
//! and `spotcoordinate.x` / `spotcoordinate.y` (non-finite or outside the
//! architecture extent `±1000000`). A session active layer that does not exist
//! is refused by the shared insert path with `arch.layer_missing`.
//!
//! Wiring note: the registration change declares `mod spot_coordinate;` in
//! `app_arch.rs`, adds `CommandId::SpotCoordinate`,
//! `ArchCommand::SpotCoordinate(SpotCoordinateInput { x, y })`, the crate-root
//! re-export of `SpotCoordinateInput`, the command table/dispatch entry calling
//! `self.spot_coordinate(session, command)`, the `SPOTCOORDINATE <x> <y>` text
//! parser (which enforces exactly two signed decimal tokens), and this
//! command's test module from `tests/drawing/mod.rs`.

use super::tag::ANNOTATION_TEXT_HEIGHT;
use super::*;

/// Validate one spot-coordinate insertion coordinate: finite and within the
/// architecture extent.
fn spot_coordinate_coordinate(axis: &str, value: f64) -> CadResult<f64> {
    let bound = super::MAX_ELEMENT_EXTENT;
    if !value.is_finite() || value.abs() > bound {
        return Err(invalid(
            &format!("spotcoordinate.{axis}"),
            format!(
                "the SPOTCOORDINATE {axis} coordinate must be finite and within ±{bound}, got \
                 {value}"
            ),
        ));
    }
    Ok(value)
}

/// Format one coordinate axis with two fraction digits and negative zero
/// normalised to `0.00`.
fn spot_coordinate_axis(value: f64) -> String {
    let value = if value == 0.0 { 0.0 } else { value };
    format!("{value:.2}")
}

/// Format the annotation text: `X: {x:.2}, Y: {y:.2}`.
fn spot_coordinate_text(x: f64, y: f64) -> String {
    format!(
        "X: {}, Y: {}",
        spot_coordinate_axis(x),
        spot_coordinate_axis(y)
    )
}

impl Application {
    /// `SPOTCOORDINATE <x> <y>`: one static model-space spot-coordinate
    /// annotation whose text is the formatted point coordinates.
    pub(crate) fn spot_coordinate(
        &mut self,
        session: &mut SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let input = match &command.payload {
            CommandPayload::Architecture(ArchCommand::SpotCoordinate(input)) => input,
            _ => {
                return Err(invalid(
                    "spotcoordinate.payload",
                    "SPOTCOORDINATE takes exactly two tokens: <x> <y>",
                ))
            }
        };
        let x = spot_coordinate_coordinate("x", input.x)?;
        let y = spot_coordinate_coordinate("y", input.y)?;
        let x = if x == 0.0 { 0.0 } else { x };
        let y = if y == 0.0 { 0.0 } else { y };
        let text = spot_coordinate_text(x, y);
        let position = Point3 { x, y, z: 0.0 };
        let name = {
            let drawing = self.drawing(command.document)?;
            auto_name(drawing, "spot_coordinate", "Spot Coordinate")
        };
        let element = native_element(
            "spot_coordinate",
            &name,
            vec![pset(
                "Identity Data",
                vec![
                    text_property("Category", "spot_coordinate"),
                    text_property("Name", &name),
                    text_property("Text", &text),
                    real_property("X", x),
                    real_property("Y", y),
                ],
            )],
        );
        let entry =
            text_entry(position, text.clone(), ANNOTATION_TEXT_HEIGHT).with_element(element);
        let mut outcome =
            self.insert_with_bim(session, command, vec![entry], "spotcoordinate")?;
        let entity_id = outcome.objects.first().copied();
        let count = outcome.objects.len();
        let noun = if count == 1 { "entity" } else { "entities" };
        outcome.diagnostics = vec![Diagnostic {
            object: entity_id,
            code: "spotcoordinate.applied".into(),
            message: format!(
                "SPOTCOORDINATE: created `{name}` with text `{text}` at ({x}, {y}) as entity {} \
                 ({count} {noun})",
                entity_id
                    .map(|id| id.0.to_string())
                    .unwrap_or_else(|| "?".to_string())
            ),
        }];
        Ok(outcome)
    }
}
