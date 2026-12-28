//! `DRAWNOTE` typed-argument grammar: `[BORDER [BOX|CIRCLE|TRIANGLE|HEXAGON|
//! DIAMOND|PENTAGON]] <x> <y> [LEADER <tx> <ty>] [HEIGHT <mm>] [ANGLE <deg>]
//! [JUSTIFY LEFT|CENTER|RIGHT] [PADDING <mm>] [TEXT] <text>`.
//!
//! A leading `BORDER` without a following known shape keeps the legacy
//! rectangular border; a known shape token (case-insensitive) right after
//! `BORDER` selects that outline and is consumed before the coordinates. A
//! token that is neither a shape nor a valid coordinate keeps the legacy
//! coordinate parsing and its `drawing.note_position` refusal.
//!
//! The note position, optional border and leader are followed by the optional
//! `HEIGHT`, `ANGLE`, `JUSTIFY` and `PADDING` keywords in any order, each at
//! most once.
//! `JUSTIFY` takes one of `LEFT`, `CENTER` or `RIGHT` (case-insensitive); any
//! other value is refused with `drawing.note_justify`, while a missing or
//! repeated keyword is refused with `drawing.note_argument`. Omitting
//! `JUSTIFY` (or giving `JUSTIFY LEFT`) keeps the legacy left-aligned note.
//! `PADDING` takes one finite millimetre value `0 <= padding <= 1000`
//! (`drawing.note_padding`); omitting it keeps the legacy 1.0 mm border
//! padding, and `PADDING 0` puts the border tight on the estimated text box.

#![allow(unused_imports, unused_macros)]
use super::*;

impl super::super::CadSession {
    /// `DRAWNOTE [BORDER [SHAPE]] x y [LEADER <tx> <ty>] [HEIGHT <mm>]
    /// [ANGLE <deg>] [JUSTIFY LEFT|CENTER|RIGHT] [PADDING <mm>] [TEXT] <text>`:
    /// paper coordinates plus the free-text remainder, an optional border
    /// with an optional `BOX|CIRCLE|TRIANGLE|HEXAGON|DIAMOND|PENTAGON` outline
    /// style, an optional leader target, an optional text height and an
    /// optional text rotation in degrees, an optional horizontal text
    /// alignment, an optional border padding in millimetres, plus an optional
    /// literal `TEXT` marker. `HEIGHT`, `ANGLE`, `JUSTIFY` and `PADDING` may
    /// appear in any order, each at most once.
    ///
    /// The grammar lives in [`parse_drawnote_argument`].
    pub(crate) fn drawnote_argument(&self, argument: &str, text: &str) -> Result<(), String> {
        let input = match parse_drawnote_argument(argument, text) {
            Ok(input) => input,
            Err(reason) => return self.refuse_argument(reason),
        };
        self.dispatch_typed_argument(
            "DRAWNOTE",
            cad_app::CommandId::DrawNote,
            cad_app::CommandPayload::DrawNote(input),
        )
    }
}

/// Parse the typed `DRAWNOTE` argument.
///
/// A leading `BORDER` token (any case) requests a border around the annotation
/// text; the remaining tokens are read exactly like the plain form. When the
/// token right after `BORDER` is one of the shape names (`BOX`, `CIRCLE`,
/// `TRIANGLE`, `HEXAGON`, `DIAMOND`, `PENTAGON`, case-insensitive) it is
/// consumed as the outline style, and the tokens after it are the coordinates.
/// Otherwise the token stays the first coordinate, so `BORDER 35 200 NOTE`
/// keeps the legacy rectangular border. A `BORDER` anywhere else stays part of
/// the text.
///
/// The token `LEADER` (any case) after the two note coordinates starts the
/// leader form and must be followed by two finite paper target numbers. A note
/// whose text begins with that keyword therefore enters the leader form: with
/// two numbers it becomes a leader note, and without them the line is refused
/// rather than written as plain text.
///
/// After the coordinates and optional leader, `HEIGHT`, `ANGLE`, `JUSTIFY` and
/// `PADDING` (any case) may appear in any order, each at most once; the first
/// word that is neither keyword starts the free text. A repeated keyword is
/// refused with `drawing.note_argument` (a missing or invalid value is
/// reported first when the keyword has not been seen yet). `HEIGHT` must be
/// followed by one finite paper height in millimetres, greater than 0 and at
/// most 1000 (`drawing.note_height`); `ANGLE` must be followed by one finite
/// number of degrees, any finite value, where `0` matches the default
/// (`drawing.note_angle`). `JUSTIFY` must be followed by `LEFT`, `CENTER` or
/// `RIGHT` (case-insensitive); any other value is refused with
/// `drawing.note_justify`, and a missing value or a repeated `JUSTIFY` is
/// refused with `drawing.note_argument`. `PADDING` must be followed by one
/// finite millimetre value, `0 <= padding <= 1000` (`drawing.note_padding`);
/// a missing value or a repeated `PADDING` is refused with
/// `drawing.note_argument`. A note whose text begins with any of these
/// keywords therefore enters that keyword form and is refused unless the next
/// token is valid; a keyword anywhere else, including after the text has
/// started, stays part of the text.
///
/// After the keyword loop, an uppercase `TEXT` token is an optional literal
/// marker: it is consumed and every remaining token is the note text exactly as
/// written, so the text may safely start with `HEIGHT`, `ANGLE`, `JUSTIFY`,
/// `PADDING` or `TEXT` (`TEXT TEXT foo` is the text `TEXT foo`). `TEXT` after
/// the marker and `HEIGHT`/`ANGLE`/`JUSTIFY`/`PADDING` inside the text are not
/// special. `TEXT` without any text after it is refused with
/// `drawing.note_empty`; without the marker the old parsing, ambiguities and
/// error strings are unchanged.
pub(crate) fn parse_drawnote_argument(
    argument: &str,
    text: &str,
) -> Result<cad_app::DrawNoteInput, String> {
    let mut words = argument.split_whitespace().peekable();
    let border = words
        .peek()
        .is_some_and(|word| word.eq_ignore_ascii_case("BORDER"));
    let mut border_shape = None;
    if border {
        words.next();
        if let Some(shape) = words.peek().copied().and_then(border_shape_of) {
            border_shape = Some(shape);
            words.next();
        }
    }
    let (Some(x), Some(y)) = (words.next(), words.next()) else {
        return Err(format!(
            "drawing.note_argument: DRAWNOTE takes [BORDER] <x> <y> [LEADER <tx> <ty>] \
             [HEIGHT <mm>] [ANGLE <deg>] <text>; got {text}"
        ));
    };
    let (Ok(x), Ok(y)) = (x.parse::<f64>(), y.parse::<f64>()) else {
        return Err("drawing.note_position: x and y must be finite paper coordinates".to_string());
    };
    if !(x.is_finite() && y.is_finite()) {
        return Err("drawing.note_position: x and y must be finite paper coordinates".to_string());
    }
    let rest = words.collect::<Vec<_>>();
    let mut leader = None;
    let tail = if rest
        .first()
        .is_some_and(|word| word.eq_ignore_ascii_case("LEADER"))
    {
        let (Some(tx), Some(ty)) = (rest.get(1).copied(), rest.get(2).copied()) else {
            return Err(format!(
                "drawing.note_argument: DRAWNOTE takes [BORDER] <x> <y> [LEADER <tx> <ty>] \
                 [HEIGHT <mm>] [ANGLE <deg>] <text>; got {text}"
            ));
        };
        let (Ok(tx), Ok(ty)) = (tx.parse::<f64>(), ty.parse::<f64>()) else {
            return Err(format!(
                "drawing.note_argument: DRAWNOTE LEADER takes finite <tx> <ty>; got {text}"
            ));
        };
        if !(tx.is_finite() && ty.is_finite()) {
            return Err(format!(
                "drawing.note_argument: DRAWNOTE LEADER takes finite <tx> <ty>; got {text}"
            ));
        }
        leader = Some([tx, ty]);
        &rest[3..]
    } else {
        &rest[..]
    };
    let mut height = None;
    let mut angle = None;
    let mut justify = None;
    let mut padding = None;
    let mut note_words = tail;
    while let Some(first) = note_words.first() {
        if first.eq_ignore_ascii_case("HEIGHT") {
            if height.is_some() {
                return Err(format!(
                    "drawing.note_argument: DRAWNOTE accepts HEIGHT and ANGLE at most once each; \
                     got {text}"
                ));
            }
            let height_error = || {
                format!(
                    "drawing.note_height: DRAWNOTE HEIGHT must be finite, greater than 0 and at \
                     most 1000; got {text}"
                )
            };
            let Some(value_word) = note_words.get(1).copied() else {
                return Err(height_error());
            };
            let Ok(value) = value_word.parse::<f64>() else {
                return Err(height_error());
            };
            if !(value.is_finite() && value > 0.0 && value <= 1000.0) {
                return Err(height_error());
            }
            height = Some(value);
            note_words = &note_words[2..];
            continue;
        }
        if first.eq_ignore_ascii_case("ANGLE") {
            if angle.is_some() {
                return Err(format!(
                    "drawing.note_argument: DRAWNOTE accepts HEIGHT and ANGLE at most once each; \
                     got {text}"
                ));
            }
            let angle_error = || {
                format!(
                    "drawing.note_angle: DRAWNOTE ANGLE must be a finite number of degrees; got \
                     {text}"
                )
            };
            let Some(value_word) = note_words.get(1).copied() else {
                return Err(angle_error());
            };
            let Ok(value) = value_word.parse::<f64>() else {
                return Err(angle_error());
            };
            if !value.is_finite() {
                return Err(angle_error());
            }
            angle = Some(value);
            note_words = &note_words[2..];
            continue;
        }
        if first.eq_ignore_ascii_case("JUSTIFY") {
            if justify.is_some() {
                return Err(format!(
                    "drawing.note_argument: DRAWNOTE accepts JUSTIFY at most once; got {text}"
                ));
            }
            let Some(value_word) = note_words.get(1).copied() else {
                return Err(format!(
                    "drawing.note_argument: DRAWNOTE JUSTIFY takes LEFT, CENTER or RIGHT; got \
                     {text}"
                ));
            };
            justify = Some(match value_word.to_ascii_uppercase().as_str() {
                "LEFT" => cad_domain::TextAlignH::Left,
                "CENTER" => cad_domain::TextAlignH::Center,
                "RIGHT" => cad_domain::TextAlignH::Right,
                _ => {
                    return Err(format!(
                        "drawing.note_justify: DRAWNOTE JUSTIFY must be LEFT, CENTER or RIGHT; \
                         got {text}"
                    ));
                }
            });
            note_words = &note_words[2..];
            continue;
        }
        if first.eq_ignore_ascii_case("PADDING") {
            if padding.is_some() {
                return Err(format!(
                    "drawing.note_argument: DRAWNOTE accepts PADDING at most once; got {text}"
                ));
            }
            let Some(value_word) = note_words.get(1).copied() else {
                return Err(format!(
                    "drawing.note_argument: DRAWNOTE PADDING takes a number of millimetres; got \
                     {text}"
                ));
            };
            let padding_error = || {
                format!(
                    "drawing.note_padding: DRAWNOTE PADDING must be finite, at least 0 and at \
                     most 1000; got {text}"
                )
            };
            let Ok(value) = value_word.parse::<f64>() else {
                return Err(padding_error());
            };
            if !(value.is_finite() && (0.0..=1000.0).contains(&value)) {
                return Err(padding_error());
            }
            padding = Some(value);
            note_words = &note_words[2..];
            continue;
        }
        break;
    }
    let note_words = if note_words.first().is_some_and(|word| *word == "TEXT") {
        &note_words[1..]
    } else {
        note_words
    };
    let note = note_words.join(" ");
    if note.trim().is_empty() {
        return Err("drawing.note_empty: DRAWNOTE needs annotation text".to_string());
    }
    Ok(cad_app::DrawNoteInput {
        x,
        y,
        leader,
        text: note,
        border,
        border_shape,
        height,
        angle,
        justify,
        padding,
    })
}

/// Map one case-insensitive `BORDER` style token to its outline style.
fn border_shape_of(word: &str) -> Option<cad_app::BorderShape> {
    match word.to_ascii_uppercase().as_str() {
        "BOX" => Some(cad_app::BorderShape::Box),
        "CIRCLE" => Some(cad_app::BorderShape::Circle),
        "TRIANGLE" => Some(cad_app::BorderShape::Triangle),
        "HEXAGON" => Some(cad_app::BorderShape::Hexagon),
        "DIAMOND" => Some(cad_app::BorderShape::Diamond),
        "PENTAGON" => Some(cad_app::BorderShape::Pentagon),
        _ => None,
    }
}
