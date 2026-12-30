//! `KEYNOTE <x> <y> <key>`: a static keynote annotation on the model-space
//! `z = 0` plane.
//!
//! A keynote marker is one selectable model-space `TEXT` entity (`AcDbText`)
//! whose content is the supplied key. Its left/bottom anchor is `(x, y, 0)`
//! with text height `2.5` drawing units and zero rotation. The command writes
//! no leader LINE: the TEXT row itself is the annotation marker, and `(x, y)`
//! is always the anchor of that row (no hidden label offset). Every accepted
//! command creates a **new** annotation row; there is no update-in-place and
//! no duplicate suppression.
//!
//! When the document's keynote library (`tables/keynote-library.json`) holds an
//! entry whose `key` equals the supplied key exactly, the rendered TEXT content
//! and the pset `Text` field use the library `text`; the pset `Key` still
//! stores the key and the applied diagnostic appends `, text=<text>`. Without a
//! library or on a key miss the key itself is shown and the diagnostic is
//! unchanged.
//!
//! # Syntax and key
//!
//! `KEYNOTE <x> <y> <key>` takes exactly three tokens: the signed decimal
//! coordinates `x` and `y`, and the key. The key is a single
//! non-whitespace token; it is trimmed of surrounding whitespace and must then
//! be `1..=64` characters long with no control characters
//! (`U+0000..=U+001F` and `U+007F..=U+009F`). Letters, digits and punctuation
//! such as `A1`, `1.2` or `EW-1` are accepted unchanged (case is preserved).
//! Keys containing spaces are **not supported**: the parser splits on
//! whitespace, and a programmatic key with internal whitespace is refused with
//! `keynote.key` rather than silently rewritten.
//!
//! # BIM identity, transaction and history
//!
//! The TEXT carries one native BIM element of category `keynote`, named by
//! `auto_name(drawing, "keynote", "Keynote")` (`Keynote 1`, `Keynote 2`, ...;
//! the name counts existing stored elements, never the key text). Its single
//! `Identity Data` pset records `Category = "keynote"`, `Name`, `Key` (text),
//! `Text` (the same trimmed key, text), `X` and `Y` (real, the command
//! coordinates). Geometry and BIM identity commit together in one revision
//! and one undo step; one undo removes the TEXT and its BIM block, and redo
//! restores both. The TEXT row is placed on the session active layer in Model
//! space with `draw_order` equal to the current maximum model-space
//! `draw_order + 1`, so a second keynote follows the first.
//!
//! The outcome reports the new entity id in `objects` and one
//! `keynote.applied` diagnostic naming the element, the key, the anchor
//! `(x, y)`, the entity id and the number of created entities.
//!
//! Refusals happen before any write (zero revision, zero undo step, zero new
//! entities and zero BIM rows):
//! `keynote.payload` (the command did not carry a `KeynoteInput`),
//! `keynote.x` / `keynote.y` (non-finite or outside the architecture extent
//! `±1000000`), and `keynote.key` (blank after trimming, longer than 64
//! characters, containing a control character, or containing internal
//! whitespace). A session active layer that does not exist is refused by the
//! shared insert path with `arch.layer_missing`.
//!
//! Wiring note: the registration change declares `mod keynote;` in
//! `app_arch.rs`, adds `CommandId::Keynote`,
//! `ArchCommand::Keynote(KeynoteInput { x, y, key })`, the crate-root
//! re-export of `KeynoteInput`, the command table/dispatch entry calling
//! `self.keynote(session, command)`, the `KEYNOTE <x> <y> <key>` text parser
//! (which enforces exactly three tokens and reports a missing key before a
//! payload exists), and this command's test module from
//! `tests/drawing/mod.rs`.

use super::tag::ANNOTATION_TEXT_HEIGHT;
use super::*;

/// Longest accepted keynote key, in characters (after trimming).
const KEYNOTE_KEY_MAX_CHARS: usize = 64;

/// Whether `value` contains a control character in the declared range
/// `U+0000..=U+001F` or `U+007F..=U+009F`.
fn has_control_character(value: &str) -> bool {
    value
        .chars()
        .any(|character| matches!(character as u32, 0x00..=0x1f | 0x7f..=0x9f))
}

/// Validate the trimmed keynote key: non-empty, at most 64 characters, no
/// control characters and no internal whitespace (it must be one token).
fn keynote_key(raw: &str) -> CadResult<String> {
    let key = raw.trim();
    if key.is_empty()
        || key.chars().count() > KEYNOTE_KEY_MAX_CHARS
        || has_control_character(key)
        || key.chars().any(char::is_whitespace)
    {
        return Err(invalid(
            "keynote.key",
            format!(
                "{raw:?} must be one token of 1..={KEYNOTE_KEY_MAX_CHARS} characters without \
                 control characters after trimming"
            ),
        ));
    }
    Ok(key.to_string())
}

/// Validate one keynote coordinate: finite and within the architecture extent.
fn keynote_coordinate(axis: &str, value: f64) -> CadResult<f64> {
    let bound = super::MAX_ELEMENT_EXTENT;
    if !value.is_finite() || value.abs() > bound {
        return Err(invalid(
            &format!("keynote.{axis}"),
            format!(
                "the KEYNOTE {axis} coordinate must be finite and within ±{bound}, got {value}"
            ),
        ));
    }
    Ok(value)
}

impl Application {
    /// `KEYNOTE <x> <y> <key>`: one static model-space keynote annotation.
    pub(crate) fn keynote(
        &mut self,
        session: &mut SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let input = match &command.payload {
            CommandPayload::Architecture(ArchCommand::Keynote(input)) => input,
            _ => {
                return Err(invalid(
                    "keynote.payload",
                    "KEYNOTE takes exactly three tokens: <x> <y> <key>",
                ))
            }
        };
        let x = keynote_coordinate("x", input.x)?;
        let y = keynote_coordinate("y", input.y)?;
        let key = keynote_key(&input.key)?;
        let position = Point3 { x, y, z: 0.0 };
        let (name, library_text) = {
            let drawing = self.drawing(command.document)?;
            let name = auto_name(drawing, "keynote", "Keynote");
            let library_text = drawing
                .keynote_library()
                .and_then(|library| library.get(&key).map(|entry| entry.text.clone()));
            (name, library_text)
        };
        let display_text = library_text.clone().unwrap_or_else(|| key.clone());
        let element = native_element(
            "keynote",
            &name,
            vec![pset(
                "Identity Data",
                vec![
                    text_property("Category", "keynote"),
                    text_property("Name", &name),
                    text_property("Key", &key),
                    text_property("Text", &display_text),
                    real_property("X", x),
                    real_property("Y", y),
                ],
            )],
        );
        let entry = text_entry(position, display_text.clone(), ANNOTATION_TEXT_HEIGHT)
            .with_element(element);
        let mut outcome = self.insert_with_bim(session, command, vec![entry], "keynote")?;
        let entity_id = outcome.objects.first().copied();
        let count = outcome.objects.len();
        let noun = if count == 1 { "entity" } else { "entities" };
        let text_note = library_text
            .as_ref()
            .map(|_| format!(", text={display_text}"))
            .unwrap_or_default();
        outcome.diagnostics = vec![Diagnostic {
            object: entity_id,
            code: "keynote.applied".into(),
            message: format!(
                "KEYNOTE: created `{name}` with key `{key}` at ({x}, {y}) as entity {} \
                 ({count} {noun}){text_note}",
                entity_id
                    .map(|id| id.0.to_string())
                    .unwrap_or_else(|| "?".to_string())
            ),
        }];
        Ok(outcome)
    }
}
