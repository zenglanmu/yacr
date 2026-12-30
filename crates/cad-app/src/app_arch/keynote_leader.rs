//! `KEYNOTELEADER <x> <y> <dx> <dy> <key>`: a static keynote annotation with
//! a leader line on the model-space `z = 0` plane.
//!
//! This is the leadered variant of [`super::keynote`] (`KEYNOTE`); the plain
//! command and its syntax are unchanged. Every accepted `KEYNOTELEADER`
//! command creates exactly **two** model-space entities in the same revision
//! and the same undo step:
//!
//! 1. one selectable `TEXT` entity (`AcDbText`) whose content is the supplied
//!    key, left/bottom aligned at the label position `(x + dx, y + dy, 0)`,
//!    right of the anchor, with text height `2.5` and zero rotation;
//! 2. one leader `LINE` (`AcDbLine`) from the anchor `(x, y, 0)` to the label
//!    position `(x + dx, y + dy, 0)`.
//!
//! Both rows are placed on the session active layer in Model space. The TEXT
//! row is created first and the LINE second, so the two `draw_order` values are
//! `base_order` (TEXT) and `base_order + 1` (LINE), where `base_order` is the
//! current maximum model-space `draw_order + 1`. The order is fixed and
//! reported in `outcome.objects` as `[TEXT, LINE]`; there is no update in
//! place and no duplicate suppression, so each accepted command creates a new
//! annotation pair.
//!
//! When the document's keynote library (`tables/keynote-library.json`) holds an
//! entry whose `key` equals the supplied key exactly, the rendered TEXT content
//! and the pset `Text` field use the library `text`; the pset `Key` still
//! stores the key and the applied diagnostic appends `, text=<text>`. Without a
//! library or on a key miss the key itself is shown and the diagnostic is
//! unchanged.
//!
//! A zero offset (`dx == 0` and `dy == 0`) is **refused** with
//! `keynoteleader.offset` before any write: the label would coincide with the
//! anchor and the leader would be a zero-length line, which the database
//! rejects as invalid geometry (`line is zero length`). The refusal writes no
//! revision, no undo step, no entity and no BIM row.
//!
//! # Syntax, key and label bounds
//!
//! `KEYNOTELEADER <x> <y> <dx> <dy> <key>` takes exactly five tokens: four
//! signed decimal numbers (`x`, `y` anchor; `dx`, `dy` offset to the label)
//! and the key. The key follows the `KEYNOTE` rule: a single non-whitespace
//! token, trimmed of surrounding whitespace, then `1..=64` characters with no
//! control characters (`U+0000..=U+001F` and `U+007F..=U+009F`) and no internal
//! whitespace. Case is preserved and punctuation such as `EW-1.2/A_9:#` is
//! accepted unchanged.
//!
//! Each of `x`, `y`, `dx`, `dy` must be finite and within the architecture
//! extent `±1_000_000`. The label position `(x + dx, y + dy)` must also be
//! finite; because each summand is bounded by `±1_000_000` the sum always lies
//! in `±2_000_000`, so the label may legitimately sit at up to `±2_000_000`
//! when both the anchor and the offset approach the same bound (for example
//! `x = 1_000_000`, `dx = 1_000_000` -> label `2_000_000`). No tighter label
//! bound is imposed; the only requirement is that the resulting point is
//! finite, which is checked explicitly before any write.
//!
//! # BIM identity, transaction and history
//!
//! The BIM identity is attached only to the **TEXT** entity; the leader LINE
//! carries no BIM row. The TEXT carries one native BIM element of category
//! `keynote` (the same category as `KEYNOTE`), named by
//! `auto_name(drawing, "keynote", "Keynote")` (`Keynote 1`, `Keynote 2`, ...;
//! the name counts existing stored elements, never the key text). Its single
//! `Identity Data` pset records `Category = "keynote"`, `Name`, `Key` (text),
//! `Text` (the same trimmed key, text), `X` and `Y` (real, the anchor `x, y`),
//! and `LeaderX` / `LeaderY` (real, the offset `dx, dy`). Geometry and BIM
//! identity commit together in one revision and one undo step; one undo
//! removes the TEXT, the LINE and the BIM block, and redo restores all three.
//!
//! The outcome reports `[TEXT, LINE]` in `objects` and one
//! `keynoteleader.applied` diagnostic naming the element, the key, the anchor
//! `(x, y)`, the label `(x + dx, y + dy)`, both entity ids and the number of
//! created entities (`2`).
//!
//! Refusals happen before any write (zero revision, zero undo step, zero new
//! entities and zero BIM rows): `keynoteleader.payload` (the command did not
//! carry a `KeynoteLeaderInput`), `keynoteleader.x` / `keynoteleader.y` /
//! `keynoteleader.dx` / `keynoteleader.dy` (non-finite or outside `±1000000`),
//! `keynoteleader.key` (blank after trimming, longer than 64 characters,
//! containing a control character, or containing internal whitespace), and
//! `keynoteleader.offset` (`dx == 0` and `dy == 0`, a zero-length leader). A
//! session active layer that does not exist is refused by the shared insert
//! path with `arch.layer_missing`.
//!
//! Wiring note: the registration change declares `mod keynote_leader;` in
//! `app_arch.rs`, adds `CommandId::KeynoteLeader`,
//! `ArchCommand::KeynoteLeader(KeynoteLeaderInput { x, y, dx, dy, key })`, the
//! crate-root re-export of `KeynoteLeaderInput`, the command table/dispatch
//! entry calling `self.keynote_leader(session, command)`, the
//! `KEYNOTELEADER <x> <y> <dx> <dy> <key>` text parser (enforcing exactly five
//! tokens), and this command's test module from `tests/drawing/mod.rs`.

use super::tag::ANNOTATION_TEXT_HEIGHT;
use super::*;

/// Longest accepted keynote-leader key, in characters (after trimming).
const KEYNOTELEADER_KEY_MAX_CHARS: usize = 64;

/// Whether `value` contains a control character in the declared range
/// `U+0000..=U+001F` or `U+007F..=U+009F`.
fn has_control_character(value: &str) -> bool {
    value
        .chars()
        .any(|character| matches!(character as u32, 0x00..=0x1f | 0x7f..=0x9f))
}

/// Validate the trimmed keynote-leader key: non-empty, at most 64 characters,
/// no control characters and no internal whitespace (it must be one token).
fn keynote_leader_key(raw: &str) -> CadResult<String> {
    let key = raw.trim();
    if key.is_empty()
        || key.chars().count() > KEYNOTELEADER_KEY_MAX_CHARS
        || has_control_character(key)
        || key.chars().any(char::is_whitespace)
    {
        return Err(invalid(
            "keynoteleader.key",
            format!(
                "{raw:?} must be one token of 1..={KEYNOTELEADER_KEY_MAX_CHARS} characters \
                 without control characters after trimming"
            ),
        ));
    }
    Ok(key.to_string())
}

/// Validate one keynote-leader coordinate or offset: finite and within the
/// architecture extent `±MAX_ELEMENT_EXTENT`. `axis` is `x`, `y`, `dx` or `dy`.
fn keynote_leader_coordinate(axis: &str, value: f64) -> CadResult<f64> {
    let bound = super::MAX_ELEMENT_EXTENT;
    if !value.is_finite() || value.abs() > bound {
        return Err(invalid(
            &format!("keynoteleader.{axis}"),
            format!(
                "the KEYNOTELEADER {axis} value must be finite and within ±{bound}, got {value}"
            ),
        ));
    }
    Ok(value)
}

impl Application {
    /// `KEYNOTELEADER <x> <y> <dx> <dy> <key>`: one static model-space
    /// keynote TEXT at the label position plus its leader LINE from the
    /// anchor. The TEXT is created first and carries the BIM identity; the
    /// LINE is created second and has no BIM row.
    pub(crate) fn keynote_leader(
        &mut self,
        session: &mut SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let input = match &command.payload {
            CommandPayload::Architecture(ArchCommand::KeynoteLeader(input)) => input,
            _ => {
                return Err(invalid(
                    "keynoteleader.payload",
                    "KEYNOTELEADER takes exactly five tokens: <x> <y> <dx> <dy> <key>",
                ))
            }
        };
        let x = keynote_leader_coordinate("x", input.x)?;
        let y = keynote_leader_coordinate("y", input.y)?;
        let dx = keynote_leader_coordinate("dx", input.dx)?;
        let dy = keynote_leader_coordinate("dy", input.dy)?;
        let key = keynote_leader_key(&input.key)?;
        if dx == 0.0 && dy == 0.0 {
            return Err(invalid(
                "keynoteleader.offset",
                "the KEYNOTELEADER leader offset (dx, dy) must not be zero: a zero-length \
                 leader line is refused",
            ));
        }
        // Label position: x + dx, y + dy. Each summand is within ±1e6, so the
        // sum lies in ±2e6; the explicit finiteness guard keeps the insert path
        // from ever seeing a non-finite point.
        let label_x = x + dx;
        let label_y = y + dy;
        if !label_x.is_finite() {
            return Err(invalid(
                "keynoteleader.x",
                format!("the KEYNOTELEADER label x (x + dx = {x} + {dx}) must be finite"),
            ));
        }
        if !label_y.is_finite() {
            return Err(invalid(
                "keynoteleader.y",
                format!("the KEYNOTELEADER label y (y + dy = {y} + {dy}) must be finite"),
            ));
        }
        let anchor = Point3 { x, y, z: 0.0 };
        let label = Point3 {
            x: label_x,
            y: label_y,
            z: 0.0,
        };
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
                    real_property("LeaderX", dx),
                    real_property("LeaderY", dy),
                ],
            )],
        );
        // Fixed order: TEXT first (carries the BIM identity), LINE second.
        let text =
            text_entry(label, display_text.clone(), ANNOTATION_TEXT_HEIGHT).with_element(element);
        let leader = ArchitectureEntry::new(SemanticGeometry::Line {
            start: anchor,
            end: label,
        });
        let mut outcome =
            self.insert_with_bim(session, command, vec![text, leader], "keynoteleader")?;
        let text_id = outcome.objects.first().copied();
        let leader_id = outcome.objects.get(1).copied();
        let count = outcome.objects.len();
        let id_text = |id: Option<ObjectId>| {
            id.map(|id| id.0.to_string())
                .unwrap_or_else(|| "?".to_string())
        };
        let text_note = library_text
            .as_ref()
            .map(|_| format!(", text={display_text}"))
            .unwrap_or_default();
        outcome.diagnostics = vec![Diagnostic {
            object: text_id,
            code: "keynoteleader.applied".into(),
            message: format!(
                "KEYNOTELEADER: created `{name}` with key `{key}` from anchor ({x}, {y}) to \
                 label ({label_x}, {label_y}) as entity {} (TEXT) and entity {} (LINE) \
                 ({count} entities){text_note}",
                id_text(text_id),
                id_text(leader_id),
            ),
        }];
        Ok(outcome)
    }
}
