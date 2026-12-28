#![allow(unused_imports, unused_macros)]
//! Typed `BALLOON`, `DATUMFEATURE`, `GEOMTOL`, `SURFACEFINISH` and
//! `HOLECALLOUT` command lines.
//!
//! All five are paper-space annotation placements; the session only parses the
//! documented shape and dispatches the typed payload. All five also accept an
//! optional `LEADER <tx> <ty>` tail for a static paper leader; `BALLOON` also
//! accepts an optional `SHAPE CIRCLE|SQUARE|TRIANGLE|HEXAGON|DIAMOND|FLAG|PENTAGON|FLAG_TRIANGLE|CIRCULAR_SPLIT_LINE|BOX|SQUARE_SPLIT_LINE|NONE|UNDERLINE|SQUARE_CIRCLE_INSPECTION`
//! outline tail and an optional `SIZE TIGHT|<mm>` tail.
//! Every semantic refusal (no sheet, missing layer 0, non-finite
//! paper coordinates, a non-positive BOM item, a bad datum letter, an
//! empty/bounded/control-free text) belongs to `cad-app` and keeps its stable
//! `drawing.*` marker.
use super::*;

impl super::super::CadSession {
    /// `BALLOON <item> <x> <y> [LEADER <tx> <ty>] [SHAPE ...] [SIZE TIGHT|<mm>]`:
    /// a positive
    /// integer item, two finite paper coordinates, an optional case-insensitive
    /// `LEADER` keyword with two finite target coordinates, and an optional
    /// case-insensitive `SHAPE` keyword with
    /// `CIRCLE|SQUARE|TRIANGLE|HEXAGON|DIAMOND|FLAG|PENTAGON|FLAG_TRIANGLE|CIRCULAR_SPLIT_LINE|BOX|SQUARE_SPLIT_LINE|NONE|UNDERLINE|SQUARE_CIRCLE_INSPECTION` (the
    /// tails may come in any order, each at most once). `SIZE` takes either
    /// the case-insensitive word `TIGHT` (fit the outline to the item digits)
    /// or a finite millimetre diameter `0 < size <= 1000`; any other value is
    /// refused with `drawing.balloon_size`, while a missing value or a
    /// repeated `SIZE` keeps the legacy `drawing.balloon_argument` refusal.
    /// A missing `SHAPE` keeps the default circle and a missing `SIZE` keeps
    /// the legacy 5 mm radius and its exact error strings.
    pub(crate) fn balloon_argument(&self, argument: &str, text: &str) -> Result<(), String> {
        let parts: Vec<&str> = argument.split_whitespace().collect();
        let refuse = |text: &str| {
            format!(
            "drawing.balloon_argument: BALLOON takes <item> <x> <y> [LEADER <tx> <ty>] [SHAPE CIRCLE|SQUARE|TRIANGLE|HEXAGON|DIAMOND|FLAG|PENTAGON|FLAG_TRIANGLE|CIRCULAR_SPLIT_LINE|BOX|SQUARE_SPLIT_LINE|NONE|UNDERLINE|SQUARE_CIRCLE_INSPECTION]; got {text}"
        )
        };
        if parts.len() < 3 {
            return self.refuse_argument(refuse(text));
        }
        let Some(item) = parts[0].parse::<u32>().ok().filter(|item| *item > 0) else {
            return self.refuse_argument(
                "drawing.balloon_item: the item must be a positive integer".to_string(),
            );
        };
        let (Some(x), Some(y)) = (finite(parts[1]), finite(parts[2])) else {
            return self.refuse_argument(
                "drawing.symbol_position: BALLOON needs two finite paper coordinates".to_string(),
            );
        };
        let mut leader: Option<[f64; 2]> = None;
        let mut shape: Option<cad_app::BalloonShape> = None;
        let mut size: Option<cad_app::BalloonSize> = None;
        let mut index = 3;
        while index < parts.len() {
            if parts[index].eq_ignore_ascii_case("LEADER") {
                if leader.is_some() || index + 2 >= parts.len() {
                    return self.refuse_argument(refuse(text));
                }
                let (Some(tx), Some(ty)) = (finite(parts[index + 1]), finite(parts[index + 2]))
                else {
                    return self.refuse_argument(refuse(text));
                };
                leader = Some([tx, ty]);
                index += 3;
            } else if parts[index].eq_ignore_ascii_case("SHAPE") {
                if shape.is_some() || index + 1 >= parts.len() {
                    return self.refuse_argument(refuse(text));
                }
                let Some(parsed) = cad_app::BalloonShape::from_token(parts[index + 1]) else {
                    return self.refuse_argument(refuse(text));
                };
                shape = Some(parsed);
                index += 2;
            } else if parts[index].eq_ignore_ascii_case("SIZE") {
                if size.is_some() || index + 1 >= parts.len() {
                    return self.refuse_argument(refuse(text));
                }
                let token = parts[index + 1];
                if token.eq_ignore_ascii_case("SIZE") {
                    return self.refuse_argument(refuse(text));
                }
                let parsed = if token.eq_ignore_ascii_case("TIGHT") {
                    cad_app::BalloonSize::Tight
                } else {
                    match finite(token) {
                        Some(mm) if mm > 0.0 && mm <= 1000.0 => cad_app::BalloonSize::Fixed(mm),
                        _ => {
                            return self.refuse_argument(format!(
                                "drawing.balloon_size: BALLOON SIZE must be TIGHT or a finite number greater than 0 and at most 1000; got {token}"
                            ));
                        }
                    }
                };
                size = Some(parsed);
                index += 2;
            } else {
                return self.refuse_argument(refuse(text));
            }
        }
        self.dispatch_typed_argument(
            "BALLOON",
            CommandId::Balloon,
            CommandPayload::Balloon(cad_app::BalloonInput {
                item,
                x,
                y,
                leader,
                shape: shape.unwrap_or_default(),
                size,
            }),
        )
    }

    /// `DATUMFEATURE <letter> <x> <y> [LEADER <tx> <ty>]`: a 1..=2 ASCII
    /// uppercase/digit letter, two finite paper coordinates and, optionally,
    /// two finite leader-target coordinates after a case-insensitive `LEADER`
    /// keyword.
    pub(crate) fn datumfeature_argument(&self, argument: &str, text: &str) -> Result<(), String> {
        let parts: Vec<&str> = argument.split_whitespace().collect();
        let has_leader = parts.len() == 6;
        if parts.len() != 3 && !has_leader {
            return self.refuse_argument(format!(
                "drawing.datumfeature_argument: DATUMFEATURE takes <letter> <x> <y> [LEADER <tx> <ty>]; got {text}"
            ));
        }
        if has_leader && !parts[3].eq_ignore_ascii_case("LEADER") {
            return self.refuse_argument(format!(
                "drawing.datumfeature_argument: DATUMFEATURE takes <letter> <x> <y> [LEADER <tx> <ty>]; got {text}"
            ));
        }
        let letter = parts[0];
        if !(1..=2).contains(&letter.len())
            || !letter
                .chars()
                .all(|ch| ch.is_ascii_uppercase() || ch.is_ascii_digit())
        {
            return self.refuse_argument(
                "drawing.datum_letter: a datum letter is 1..=2 ASCII uppercase letters/digits"
                    .to_string(),
            );
        }
        let (Some(x), Some(y)) = (finite(parts[1]), finite(parts[2])) else {
            return self.refuse_argument(
                "drawing.symbol_position: DATUMFEATURE needs two finite paper coordinates"
                    .to_string(),
            );
        };
        let leader = if has_leader {
            let (Some(tx), Some(ty)) = (finite(parts[4]), finite(parts[5])) else {
                return self.refuse_argument(format!(
                    "drawing.datumfeature_argument: DATUMFEATURE takes <letter> <x> <y> [LEADER <tx> <ty>]; got {text}"
                ));
            };
            Some([tx, ty])
        } else {
            None
        };
        self.dispatch_typed_argument(
            "DATUMFEATURE",
            CommandId::DatumFeature,
            CommandPayload::DatumFeature(cad_app::DatumFeatureInput {
                letter: letter.to_string(),
                x,
                y,
                leader,
            }),
        )
    }

    /// `GEOMTOL <x> <y> [LEADER <tx> <ty>] <text>`: two finite paper
    /// coordinates plus a non-empty text tail; the tail keeps its internal
    /// spaces. The optional leader is recognised only when the first text
    /// token is a case-insensitive `LEADER`, the next two tokens are finite
    /// numbers and at least one text token follows; anything else stays the
    /// old free text (so a text that itself starts with `LEADER` still works).
    pub(crate) fn geomtol_argument(&self, argument: &str, text: &str) -> Result<(), String> {
        let Some((x_token, rest)) = first_token(argument) else {
            return self.refuse_argument(format!(
                "drawing.geomtol_argument: GEOMTOL takes <x> <y> [LEADER <tx> <ty>] <text>; got {text}"
            ));
        };
        let Some((y_token, tail)) = first_token(rest) else {
            return self.refuse_argument(format!(
                "drawing.geomtol_argument: GEOMTOL takes <x> <y> [LEADER <tx> <ty>] <text>; got {text}"
            ));
        };
        let (Some(x), Some(y)) = (finite(x_token), finite(y_token)) else {
            return self.refuse_argument(
                "drawing.symbol_position: GEOMTOL needs two finite paper coordinates".to_string(),
            );
        };
        let body = tail.trim();
        if body.is_empty() {
            return self.refuse_argument(
                "drawing.geomtol_text: GEOMTOL needs non-empty feature-control text".to_string(),
            );
        }
        let tokens: Vec<&str> = body.split_whitespace().collect();
        let (leader, text_body) = if tokens.len() >= 4 && tokens[0].eq_ignore_ascii_case("LEADER") {
            match (finite(tokens[1]), finite(tokens[2])) {
                (Some(tx), Some(ty)) => (Some([tx, ty]), tokens[3..].join(" ")),
                _ => (None, body.to_string()),
            }
        } else {
            (None, body.to_string())
        };
        self.dispatch_typed_argument(
            "GEOMTOL",
            CommandId::GeomTol,
            CommandPayload::GeomTol(cad_app::GeomTolInput {
                x,
                y,
                text: text_body,
                leader,
            }),
        )
    }

    /// `SURFACEFINISH <x> <y> [LEADER <tx> <ty>] <text>`: two finite paper
    /// coordinates plus a non-empty text tail; the tail keeps its internal
    /// spaces. The optional leader is recognised only when the first text
    /// token is a case-insensitive `LEADER`, the next two tokens are finite
    /// numbers and at least one text token follows; anything else stays the
    /// old free text (so a text that itself starts with `LEADER` still works).
    pub(crate) fn surfacefinish_argument(&self, argument: &str, text: &str) -> Result<(), String> {
        let Some((x_token, rest)) = first_token(argument) else {
            return self.refuse_argument(format!(
                "drawing.surfacefinish_argument: SURFACEFINISH takes <x> <y> [LEADER <tx> <ty>] <text>; got {text}"
            ));
        };
        let Some((y_token, tail)) = first_token(rest) else {
            return self.refuse_argument(format!(
                "drawing.surfacefinish_argument: SURFACEFINISH takes <x> <y> [LEADER <tx> <ty>] <text>; got {text}"
            ));
        };
        let (Some(x), Some(y)) = (finite(x_token), finite(y_token)) else {
            return self.refuse_argument(
                "drawing.symbol_position: SURFACEFINISH needs two finite paper coordinates"
                    .to_string(),
            );
        };
        let body = tail.trim();
        if body.is_empty() {
            return self.refuse_argument(
                "drawing.surfacefinish_text: SURFACEFINISH needs non-empty surface-finish text"
                    .to_string(),
            );
        }
        let tokens: Vec<&str> = body.split_whitespace().collect();
        let (leader, text_body) = if tokens.len() >= 4 && tokens[0].eq_ignore_ascii_case("LEADER") {
            match (finite(tokens[1]), finite(tokens[2])) {
                (Some(tx), Some(ty)) => (Some([tx, ty]), tokens[3..].join(" ")),
                _ => (None, body.to_string()),
            }
        } else {
            (None, body.to_string())
        };
        self.dispatch_typed_argument(
            "SURFACEFINISH",
            CommandId::SurfaceFinish,
            CommandPayload::SurfaceFinish(cad_app::SurfaceFinishInput {
                x,
                y,
                text: text_body,
                leader,
            }),
        )
    }

    /// `HOLECALLOUT <x> <y> [LEADER <tx> <ty>] <text>`: two finite paper
    /// coordinates plus a non-empty text tail; the tail keeps its internal
    /// spaces. The optional leader is recognised only when the first text
    /// token is a case-insensitive `LEADER`, the next two tokens are finite
    /// numbers and at least one text token follows; anything else stays the
    /// old free text (so a text that itself starts with `LEADER` still works).
    pub(crate) fn holecallout_argument(&self, argument: &str, text: &str) -> Result<(), String> {
        let Some((x_token, rest)) = first_token(argument) else {
            return self.refuse_argument(format!(
                "drawing.holecallout_argument: HOLECALLOUT takes <x> <y> [LEADER <tx> <ty>] <text>; got {text}"
            ));
        };
        let Some((y_token, tail)) = first_token(rest) else {
            return self.refuse_argument(format!(
                "drawing.holecallout_argument: HOLECALLOUT takes <x> <y> [LEADER <tx> <ty>] <text>; got {text}"
            ));
        };
        let (Some(x), Some(y)) = (finite(x_token), finite(y_token)) else {
            return self.refuse_argument(
                "drawing.symbol_position: HOLECALLOUT needs two finite paper coordinates"
                    .to_string(),
            );
        };
        let body = tail.trim();
        if body.is_empty() {
            return self.refuse_argument(
                "drawing.holecallout_text: HOLECALLOUT needs non-empty hole-callout text"
                    .to_string(),
            );
        }
        let tokens: Vec<&str> = body.split_whitespace().collect();
        let (leader, text_body) = if tokens.len() >= 4 && tokens[0].eq_ignore_ascii_case("LEADER") {
            match (finite(tokens[1]), finite(tokens[2])) {
                (Some(tx), Some(ty)) => (Some([tx, ty]), tokens[3..].join(" ")),
                _ => (None, body.to_string()),
            }
        } else {
            (None, body.to_string())
        };
        self.dispatch_typed_argument(
            "HOLECALLOUT",
            CommandId::HoleCallout,
            CommandPayload::HoleCallout(cad_app::HoleCalloutInput {
                x,
                y,
                text: text_body,
                leader,
            }),
        )
    }
}

fn finite(token: &str) -> Option<f64> {
    token.parse::<f64>().ok().filter(|value| value.is_finite())
}

/// The leading whitespace-delimited token and the untouched remainder (only its
/// leading whitespace is consumed later by the text tail's `trim`).
fn first_token(text: &str) -> Option<(&str, &str)> {
    let text = text.trim_start();
    if text.is_empty() {
        return None;
    }
    let end = text.find(char::is_whitespace).unwrap_or(text.len());
    Some((&text[..end], &text[end..]))
}
