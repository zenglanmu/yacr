//! `ROOMTAG <x> <y> <name...>`: a static room-tag annotation on the
//! model-space `z = 0` plane.
//!
//! A room tag is one selectable model-space `TEXT` entity (`AcDbText`) whose
//! content is the supplied, trimmed room name. Its left/bottom anchor is
//! `(x, y, 0)` with text height `2.5` drawing units and zero rotation. The
//! command writes **no** leader LINE and **no** bubble/circle: the TEXT row
//! itself is the room-tag marker, and `(x, y)` is always the anchor of that
//! row (no hidden label offset). Every accepted command creates a **new**
//! annotation row; there is no update-in-place and no duplicate suppression.
//! The annotation is static: it stores the supplied room name as text and does
//! not reference, move with, or update from any `ROOM` element.
//!
//! # Syntax and name
//!
//! `ROOMTAG <x> <y> <name...>` takes the signed decimal coordinates `x` and
//! `y`, then the name as the remaining tokens joined by single spaces and
//! trimmed. The trimmed name must be `1..=64` characters long with no control
//! characters (`U+0000..=U+001F` and `U+007F..=U+009F`). Unlike the single-token
//! `KEYNOTE` key, a room name may contain internal spaces (`Room 101`,
//! `Conference Room A`); letters, digits and punctuation are kept verbatim
//! (case is preserved). A blank name, a 65-character name, or one containing a
//! control character is refused with `roomtag.name` rather than silently
//! rewritten.
//!
//! # BIM identity, transaction and history
//!
//! The TEXT carries one native BIM element of category `room_tag`, named by
//! `auto_name(drawing, "room_tag", "Room Tag")` (`Room Tag 1`, `Room Tag 2`,
//! ...; the name counts existing stored elements, never the room text). Its
//! single `Identity Data` pset records `Category = "room_tag"`, `Name` (the
//! auto name, text), `Room` (the trimmed room name, text), `X` and `Y` (real,
//! the command coordinates). Geometry and BIM identity commit together in one
//! revision and one undo step; one undo removes the TEXT and its BIM block,
//! and redo restores both. The TEXT row is placed on the session active layer
//! in Model space with `draw_order` equal to the current maximum model-space
//! `draw_order + 1`, so a second room tag follows the first.
//!
//! The outcome reports the new entity id in `objects` and one
//! `roomtag.applied` diagnostic naming the element, the room name, the anchor
//! `(x, y)`, the entity id and the number of created entities.
//!
//! Refusals happen before any write (zero revision, zero undo step, zero new
//! entities and zero BIM rows):
//! `roomtag.payload` (the command did not carry a `RoomTagInput`),
//! `roomtag.x` / `roomtag.y` (non-finite or outside the architecture extent
//! `±1000000`), and `roomtag.name` (blank after trimming, longer than 64
//! characters, or containing a control character). A session active layer that
//! does not exist is refused by the shared insert path with
//! `arch.layer_missing`.
//!
//! Wiring note: the registration change declares `mod room_tag;` in
//! `app_arch.rs`, adds `CommandId::RoomTag`,
//! `ArchCommand::RoomTag(RoomTagInput { x, y, name })`, the crate-root
//! re-export of `RoomTagInput`, the command table/dispatch entry calling
//! `self.room_tag(session, command)`, the `ROOMTAG <x> <y> <name...>` text
//! parser (which joins the remaining tokens with single spaces, trims, and
//! reports a missing name before a payload exists), and this command's test
//! module from `tests/drawing/mod.rs`.

use super::tag::ANNOTATION_TEXT_HEIGHT;
use super::*;

/// Longest accepted room name, in characters (after trimming).
const ROOM_TAG_NAME_MAX_CHARS: usize = 64;

/// Whether `value` contains a control character in the declared range
/// `U+0000..=U+001F` or `U+007F..=U+009F`.
fn has_control_character(value: &str) -> bool {
    value
        .chars()
        .any(|character| matches!(character as u32, 0x00..=0x1f | 0x7f..=0x9f))
}

/// Validate the trimmed room-tag name: non-empty, at most 64 characters, no
/// control characters. Internal spaces are allowed.
fn room_tag_name(raw: &str) -> CadResult<String> {
    let name = raw.trim();
    if name.is_empty()
        || name.chars().count() > ROOM_TAG_NAME_MAX_CHARS
        || has_control_character(name)
    {
        return Err(invalid(
            "roomtag.name",
            format!(
                "{raw:?} must be 1..={ROOM_TAG_NAME_MAX_CHARS} characters without control \
                 characters after trimming"
            ),
        ));
    }
    Ok(name.to_string())
}

/// Validate one room-tag coordinate: finite and within the architecture extent.
fn room_tag_coordinate(axis: &str, value: f64) -> CadResult<f64> {
    let bound = super::MAX_ELEMENT_EXTENT;
    if !value.is_finite() || value.abs() > bound {
        return Err(invalid(
            &format!("roomtag.{axis}"),
            format!(
                "the ROOMTAG {axis} coordinate must be finite and within ±{bound}, got {value}"
            ),
        ));
    }
    Ok(value)
}

impl Application {
    /// `ROOMTAG <x> <y> <name...>`: one static model-space room-tag annotation.
    pub(crate) fn room_tag(
        &mut self,
        session: &mut SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let input = match &command.payload {
            CommandPayload::Architecture(ArchCommand::RoomTag(input)) => input,
            _ => {
                return Err(invalid(
                    "roomtag.payload",
                    "ROOMTAG takes <x> <y> <name...>: the name is 1..=64 characters",
                ))
            }
        };
        let x = room_tag_coordinate("x", input.x)?;
        let y = room_tag_coordinate("y", input.y)?;
        let room = room_tag_name(&input.name)?;
        let position = Point3 { x, y, z: 0.0 };
        let name = {
            let drawing = self.drawing(command.document)?;
            auto_name(drawing, "room_tag", "Room Tag")
        };
        let element = native_element(
            "room_tag",
            &name,
            vec![pset(
                "Identity Data",
                vec![
                    text_property("Category", "room_tag"),
                    text_property("Name", &name),
                    text_property("Room", &room),
                    real_property("X", x),
                    real_property("Y", y),
                ],
            )],
        );
        let entry =
            text_entry(position, room.clone(), ANNOTATION_TEXT_HEIGHT).with_element(element);
        let mut outcome = self.insert_with_bim(session, command, vec![entry], "roomtag")?;
        let entity_id = outcome.objects.first().copied();
        let count = outcome.objects.len();
        let noun = if count == 1 { "entity" } else { "entities" };
        outcome.diagnostics = vec![Diagnostic {
            object: entity_id,
            code: "roomtag.applied".into(),
            message: format!(
                "ROOMTAG: created `{name}` with room `{room}` at ({x}, {y}) as entity {} \
                 ({count} {noun})",
                entity_id
                    .map(|id| id.0.to_string())
                    .unwrap_or_else(|| "?".to_string())
            ),
        }];
        Ok(outcome)
    }
}
