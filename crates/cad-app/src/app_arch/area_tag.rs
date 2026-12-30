//! `AREATAG <x> <y> <name...>` and `SPACETAG <x> <y> <name...>`: static
//! area-tag and space-tag annotations on the model-space `z = 0` plane.
//!
//! Both commands match the `ROOMTAG` convention: one selectable model-space
//! `TEXT` entity (`AcDbText`) whose content is the supplied, trimmed name, with
//! left/bottom anchor `(x, y, 0)`, text height `2.5` drawing units and zero
//! rotation. Neither command writes a leader LINE or a bubble/circle: the TEXT
//! row itself is the marker, and `(x, y)` is always its anchor. Every accepted
//! command creates a **new** annotation row (no update-in-place, no duplicate
//! suppression). The annotation is static: it stores the supplied name as text
//! and does not reference, move with, or update from any room, space or
//! schedule.
//!
//! # Syntax and name
//!
//! `AREATAG <x> <y> <name...>` and `SPACETAG <x> <y> <name...>` take the signed
//! decimal coordinates `x` and `y`, then the name as the remaining tokens
//! joined by single spaces and trimmed. The trimmed name must be `1..=64`
//! characters long with no control characters (`U+0000..=U+001F` and
//! `U+007F..=U+009F`). Internal spaces are allowed (`Kitchen & Dining`,
//! `Open Office`); letters, digits and punctuation are kept verbatim (case is
//! preserved). A blank name, a 65-character name, or one containing a control
//! character is refused rather than silently rewritten.
//!
//! # BIM identity, transaction and history
//!
//! `AREATAG` writes one native BIM element of category `area_tag`, named by
//! `auto_name(drawing, "area_tag", "Area Tag")` (`Area Tag 1`, `Area Tag 2`,
//! ...; the name counts existing stored elements of that category). Its single
//! `Identity Data` pset records `Category = "area_tag"`, `Name` (the auto
//! name, text), `Area` (the trimmed name, text), `X` and `Y` (real, the
//! command coordinates).
//!
//! `SPACETAG` writes one native BIM element of category `space_tag`, named by
//! `auto_name(drawing, "space_tag", "Space Tag")` (`Space Tag 1`, `Space Tag
//! 2`, ...), with the single `Identity Data` pset `Category = "space_tag"`,
//! `Name` (the auto name, text), `Space` (the trimmed name, text), `X` and `Y`
//! (real). The two categories count independently, so an `AREATAG` never
//! advances the `SPACETAG` name and vice versa.
//!
//! Geometry and BIM identity commit together in one revision and one undo
//! step through `insert_with_bim`; one undo removes the TEXT and its BIM
//! block, and redo restores both. The TEXT row is placed on the session active
//! layer in Model space with `draw_order` equal to the current maximum
//! model-space `draw_order + 1`.
//!
//! The outcome reports the new entity id in `objects` and one
//! `areatag.applied` / `spacetag.applied` diagnostic naming the element, the
//! supplied name, the anchor `(x, y)`, the entity id and the number of created
//! entities.
//!
//! Refusals happen before any write (zero revision, zero undo step, zero new
//! entities and zero BIM rows):
//! `areatag.payload` / `spacetag.payload` (the command did not carry the
//! matching `AreaTagInput` / `SpaceTagInput`), `areatag.x` / `areatag.y` /
//! `spacetag.x` / `spacetag.y` (non-finite or outside the architecture extent
//! `±1000000`), and `areatag.name` / `spacetag.name` (blank after trimming,
//! longer than 64 characters, or containing a control character). A session
//! active layer that does not exist is refused by the shared insert path with
//! `arch.layer_missing`.
//!
//! Wiring note: the registration change declares `mod area_tag;` in
//! `app_arch.rs`, adds `CommandId::AreaTag` / `CommandId::SpaceTag`,
//! `ArchCommand::AreaTag(AreaTagInput { x, y, name })` /
//! `ArchCommand::SpaceTag(SpaceTagInput { x, y, name })`, the crate-root
//! re-export of `AreaTagInput` / `SpaceTagInput`, the command table/dispatch
//! entries calling `self.area_tag(session, command)` /
//! `self.space_tag(session, command)`, the `AREATAG <x> <y> <name...>` /
//! `SPACETAG <x> <y> <name...>` text parsers (which join the remaining tokens
//! with single spaces, trim, and report a missing name before a payload
//! exists), and this command's test module from `tests/drawing/mod.rs`.

use super::tag::ANNOTATION_TEXT_HEIGHT;
use super::*;

/// Longest accepted annotation name, in characters (after trimming).
const TAG_NAME_MAX_CHARS: usize = 64;

/// The fixed per-command facts that separate `AREATAG` from `SPACETAG`.
///
/// Only the marker codes, the BIM category/auto-name prefix and the stored
/// name property differ; geometry, transaction handling and diagnostics are
/// shared.
struct TagKind {
    /// Lower-case command marker used in error codes and the undo label
    /// (`areatag` / `spacetag`).
    marker: &'static str,
    /// Upper-case command name used in messages (`AREATAG` / `SPACETAG`).
    command: &'static str,
    /// Stored BIM element category (`area_tag` / `space_tag`).
    category: &'static str,
    /// Auto-name prefix (`Area Tag` / `Space Tag`).
    prefix: &'static str,
    /// `Identity Data` property that stores the supplied name text
    /// (`Area` / `Space`).
    value_property: &'static str,
    /// Noun used in the applied diagnostic (`area` / `space`).
    value_noun: &'static str,
}

const AREA_TAG: TagKind = TagKind {
    marker: "areatag",
    command: "AREATAG",
    category: "area_tag",
    prefix: "Area Tag",
    value_property: "Area",
    value_noun: "area",
};

const SPACE_TAG: TagKind = TagKind {
    marker: "spacetag",
    command: "SPACETAG",
    category: "space_tag",
    prefix: "Space Tag",
    value_property: "Space",
    value_noun: "space",
};

/// Whether `value` contains a control character in the declared range
/// `U+0000..=U+001F` or `U+007F..=U+009F`.
fn has_control_character(value: &str) -> bool {
    value
        .chars()
        .any(|character| matches!(character as u32, 0x00..=0x1f | 0x7f..=0x9f))
}

/// Validate the trimmed tag name: non-empty, at most 64 characters, no
/// control characters. Internal spaces are allowed.
fn tag_name(kind: &TagKind, raw: &str) -> CadResult<String> {
    let name = raw.trim();
    if name.is_empty() || name.chars().count() > TAG_NAME_MAX_CHARS || has_control_character(name) {
        return Err(invalid(
            &format!("{}.name", kind.marker),
            format!(
                "{raw:?} must be 1..={TAG_NAME_MAX_CHARS} characters without control \
                 characters after trimming"
            ),
        ));
    }
    Ok(name.to_string())
}

/// Validate one tag coordinate: finite and within the architecture extent.
fn tag_coordinate(kind: &TagKind, axis: &str, value: f64) -> CadResult<f64> {
    let bound = super::MAX_ELEMENT_EXTENT;
    if !value.is_finite() || value.abs() > bound {
        return Err(invalid(
            &format!("{}.{axis}", kind.marker),
            format!(
                "the {} {axis} coordinate must be finite and within ±{bound}, got {value}",
                kind.command
            ),
        ));
    }
    Ok(value)
}

/// The named refusal for a payload that is not this command's input.
fn tag_payload_error(kind: &TagKind) -> CadError {
    invalid(
        &format!("{}.payload", kind.marker),
        format!(
            "{} takes <x> <y> <name...>: the name is 1..={TAG_NAME_MAX_CHARS} characters",
            kind.command
        ),
    )
}

impl Application {
    /// `AREATAG <x> <y> <name...>`: one static model-space area-tag annotation.
    pub(crate) fn area_tag(
        &mut self,
        session: &mut SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let input = match &command.payload {
            CommandPayload::Architecture(ArchCommand::AreaTag(input)) => input,
            _ => return Err(tag_payload_error(&AREA_TAG)),
        };
        self.annotation_tag(session, command, &AREA_TAG, input.x, input.y, &input.name)
    }

    /// `SPACETAG <x> <y> <name...>`: one static model-space space-tag
    /// annotation.
    pub(crate) fn space_tag(
        &mut self,
        session: &mut SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let input = match &command.payload {
            CommandPayload::Architecture(ArchCommand::SpaceTag(input)) => input,
            _ => return Err(tag_payload_error(&SPACE_TAG)),
        };
        self.annotation_tag(session, command, &SPACE_TAG, input.x, input.y, &input.name)
    }

    /// Shared area/space tag creation: validate, then insert one TEXT row
    /// carrying its native BIM identity in one revision and one undo step.
    fn annotation_tag(
        &mut self,
        session: &mut SessionState,
        command: &Command,
        kind: &TagKind,
        x: f64,
        y: f64,
        raw_name: &str,
    ) -> CadResult<CommandOutcome> {
        let x = tag_coordinate(kind, "x", x)?;
        let y = tag_coordinate(kind, "y", y)?;
        let value = tag_name(kind, raw_name)?;
        let position = Point3 { x, y, z: 0.0 };
        let name = {
            let drawing = self.drawing(command.document)?;
            auto_name(drawing, kind.category, kind.prefix)
        };
        let element = native_element(
            kind.category,
            &name,
            vec![pset(
                "Identity Data",
                vec![
                    text_property("Category", kind.category),
                    text_property("Name", &name),
                    text_property(kind.value_property, &value),
                    real_property("X", x),
                    real_property("Y", y),
                ],
            )],
        );
        let entry =
            text_entry(position, value.clone(), ANNOTATION_TEXT_HEIGHT).with_element(element);
        let mut outcome = self.insert_with_bim(session, command, vec![entry], kind.marker)?;
        let entity_id = outcome.objects.first().copied();
        let count = outcome.objects.len();
        let noun = if count == 1 { "entity" } else { "entities" };
        outcome.diagnostics = vec![Diagnostic {
            object: entity_id,
            code: format!("{}.applied", kind.marker),
            message: format!(
                "{}: created `{name}` with {} `{value}` at ({x}, {y}) as entity {} \
                 ({count} {noun})",
                kind.command,
                kind.value_noun,
                entity_id
                    .map(|id| id.0.to_string())
                    .unwrap_or_else(|| "?".to_string())
            ),
        }];
        Ok(outcome)
    }
}
