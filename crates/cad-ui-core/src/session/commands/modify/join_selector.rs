#![allow(unused_imports, unused_macros)]
use super::*;

/// `JOIN [MULTIPLE] [CLOSE]`: the AutoCAD 2026 join sub-options.
pub const JOIN_SELECTOR: &str = "JOIN";
/// `OFFSET <distance|THROUGH|ERASE|LAYER …>`: the OFFSET option line.
pub const OFFSET_SELECTOR: &str = "OFFSET";
/// `MIRROR TEXT 0|1` / `MIRROR ERASE YES|NO`: the MIRROR option line.
pub const MIRROR_SELECTOR: &str = "MIRROR";
/// `EXPLODE MODE 0|1` (also `EXPLODE EXPLMODE 0|1` / `EXPLODE EXPMODE 0|1`):
/// the typed spelling of AutoCAD's `EXPLMODE` session switch.
pub const EXPLODE_SELECTOR: &str = "EXPLODE";
/// `CHAMFER` option line (`DISTANCE`, `ANGLE`, `TRIM`, `METHOD`, `POLYLINE`).
pub const CHAMFER_SELECTOR: &str = "CHAMFER";
/// `FILLET` option line (`RADIUS`, `TRIM`, `NOTRIM`, `POLYLINE`).
pub const FILLET_SELECTOR: &str = "FILLET";
/// One parsed `OFFSET` option line.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum OffsetArgument {
    /// `OFFSET <distance>` (or the explicit `DISTANCE <d>`): a fixed distance.
    Distance(f64),
    /// `OFFSET T` / `OFFSET THROUGH`: the pick point fixes the distance.
    Through,
    /// `OFFSET E` / `OFFSET ERASE`: toggle the erase-source option.
    ToggleErase,
    /// `OFFSET L` / `OFFSET LAYER CURRENT|SOURCE`: store the target layer choice.
    Layer { current: bool },
    /// `OFFSET M` / `OFFSET MULTIPLE`: the multiple-offset loop request.
    Multiple,
    /// `OFFSET U` / `OFFSET UNDO`: undo the last document step.
    Undo,
}
/// One parsed `MIRROR` option line.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MirrorArgument {
    /// `MIRROR TEXT 0|1` (`MIRRTEXT`): readable (`0`) or mirrored glyphs (`1`).
    MirrorText(bool),
    /// `MIRROR ERASE YES|NO`: erase the source objects after mirroring.
    Erase(bool),
}
/// One parsed `CHAMFER` option line.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ChamferArgument {
    /// `CHAMFER D|DISTANCE <d1> [d2]`.
    Distances { first: f64, second: Option<f64> },
    /// `CHAMFER A|ANGLE <distance> <angle>`.
    Angle { distance: f64, degrees: f64 },
    /// `CHAMFER T|TRIM` (`true`) or `N|NOTRIM` (`false`).
    Trim(bool),
    /// `CHAMFER M|METHOD DISTANCE|ANGLE`.
    Method(ChamferMethod),
    /// `CHAMFER P|POLYLINE`: apply to the one selected polyline.
    Polyline,
}
/// One parsed `FILLET` option line.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum FilletArgument {
    /// `FILLET R|RADIUS <r>`.
    Radius(f64),
    /// `FILLET T|TRIM` (`true`) or `N|NOTRIM` (`false`).
    Trim(bool),
    /// `FILLET P|POLYLINE`: apply to the one selected polyline.
    Polyline,
}
/// Parse the `JOIN` argument: `MULTIPLE` and/or `CLOSE` in any order.
///
/// A bare `JOIN` never reaches this parser (it keeps `CommandPayload::None`,
/// i.e. source-object mode with no close). Duplicated keywords are refused
/// rather than collapsed, so a typo cannot silently change one option.
pub fn parse_join_argument(argument: &str) -> Option<JoinOptions> {
    let tokens: Vec<&str> = argument.split_whitespace().collect();
    if tokens.is_empty() {
        return None;
    }
    let mut options = JoinOptions::default();
    let mut seen_close = false;
    let mut seen_multiple = false;
    for token in tokens {
        match token.to_ascii_uppercase().as_str() {
            "CLOSE" | "C" if !seen_close => {
                seen_close = true;
                options.close = true;
            }
            "MULTIPLE" | "M" if !seen_multiple => {
                seen_multiple = true;
                options.mode = JoinMode::Multiple;
            }
            _ => return None,
        }
    }
    Some(options)
}
/// Parse the full `PEDIT` option line into a [`PeditEditCommand`].
///
/// Accepted: `CLOSE|C`, `OPEN|O`, `JOIN|J`, `WIDTH|W <w>`, `EDIT|E`, `FIT|F`,
/// `SPLINE|S [0-99]` (no precision = AutoCAD's 8), `DECURVE|D`,
/// `LTYPE [GEN|ON|OFF]`, `REVERSE|R`, `UNDO|U`.
///
/// The `PEDITACCEPT` conversion answer is a prefix: `CONVERT Y|N <option>` (and
/// the compact `Y <option>` / `N <option>`). A lone `PEDIT Y` / `PEDIT CONVERT Y`
/// has no option to run and is refused, because an answer alone edits nothing.
pub fn parse_pedit_edit_argument(argument: &str) -> Option<PeditEditCommand> {
    let tokens: Vec<&str> = argument.split_whitespace().collect();
    if tokens.is_empty() {
        return None;
    }
    let mut index = 0;
    let mut convert = false;
    match tokens[0].to_ascii_uppercase().as_str() {
        "CONVERT" => {
            let answer = parse_yes_no(tokens.get(1)?)?;
            convert = answer;
            index = 2;
        }
        "Y" | "YES" => {
            convert = true;
            index = 1;
        }
        "N" | "NO" => {
            convert = false;
            index = 1;
        }
        _ => {}
    }
    let rest = &tokens[index..];
    if rest.is_empty() {
        return None;
    }
    let option = parse_pedit_option(rest)?;
    Some(PeditEditCommand { option, convert })
}
pub(crate) fn parse_pedit_option(tokens: &[&str]) -> Option<PeditEditOption> {
    let keyword = tokens[0].to_ascii_uppercase();
    let arity = tokens.len() - 1;
    match keyword.as_str() {
        "CLOSE" | "C" if arity == 0 => Some(PeditEditOption::Close),
        "OPEN" | "O" if arity == 0 => Some(PeditEditOption::Open),
        "JOIN" | "J" if arity == 0 => Some(PeditEditOption::Join),
        "EDIT" | "E" if arity == 0 => Some(PeditEditOption::EditVertex),
        "EDIT" | "E" => Some(PeditEditOption::Vertex(PeditVertexCommand {
            action: parse_pedit_vertex(tokens.get(1..)?)?,
        })),
        "FIT" | "F" if arity == 0 => Some(PeditEditOption::Fit),
        "DECURVE" | "D" if arity == 0 => Some(PeditEditOption::Decurve),
        "REVERSE" | "R" if arity == 0 => Some(PeditEditOption::Reverse),
        "UNDO" | "U" if arity == 0 => Some(PeditEditOption::Undo),
        "WIDTH" | "W" if arity == 1 => {
            let width = super::super::parse_signed_decimal(tokens[1])?;
            Some(PeditEditOption::Width(width))
        }
        "SPLINE" | "S" => match arity {
            0 => Some(PeditEditOption::Spline { precision: 8 }),
            1 => {
                let precision = tokens[1];
                if precision.is_empty() || !precision.bytes().all(|byte| byte.is_ascii_digit()) {
                    return None;
                }
                let precision: u8 = precision.parse().ok()?;
                (precision <= 99).then_some(PeditEditOption::Spline { precision })
            }
            _ => None,
        },
        "LTYPE" | "L" => match arity {
            0 => Some(PeditEditOption::LtypeGen { enabled: true }),
            1 => match tokens[1].to_ascii_uppercase().as_str() {
                "GEN" | "ON" => Some(PeditEditOption::LtypeGen { enabled: true }),
                "OFF" => Some(PeditEditOption::LtypeGen { enabled: false }),
                _ => None,
            },
            _ => None,
        },
        _ => None,
    }
}
/// Parse the sub-menu of `PEDIT EDIT`: `NEXT|PREVIOUS <i>`,
/// `INSERT|MOVE <i> <x> <y> [z]`, `STRAIGHTEN <first> <last>`,
/// `TANGENT <i> <degrees>` and `WIDTH <segment> <start> <end>` (a bare
/// `WIDTH` is admitted and refused by name: the typed form needs the pair).
///
/// Every index is a 0-based vertex/segment index; coordinates are drawing units.
/// A malformed sub-menu returns `None` (the caller's stable refusal), never a
/// defaulted action.
pub(crate) fn parse_pedit_vertex(tokens: &[&str]) -> Option<PeditVertexAction> {
    use cad_domain::Point3;
    let keyword = tokens.first()?.to_ascii_uppercase();
    let args = &tokens[1..];
    let index = |token: &str| -> Option<usize> {
        if token.is_empty() || !token.bytes().all(|byte| byte.is_ascii_digit()) {
            return None;
        }
        token.parse().ok()
    };
    let point = |args: &[&str]| -> Option<Point3> {
        let x = super::super::parse_signed_decimal(args.first()?)?;
        let y = super::super::parse_signed_decimal(args.get(1)?)?;
        let z = match args.get(2) {
            Some(token) => super::super::parse_signed_decimal(token)?,
            None => 0.0,
        };
        (args.len() <= 3).then_some(Point3 { x, y, z })
    };
    match keyword.as_str() {
        "NEXT" | "N" if args.len() == 1 => Some(PeditVertexAction::Next {
            from: index(args[0])?,
        }),
        "PREVIOUS" | "PREV" | "P" if args.len() == 1 => Some(PeditVertexAction::Previous {
            from: index(args[0])?,
        }),
        "INSERT" | "I" if (3..=4).contains(&args.len()) => Some(PeditVertexAction::Insert {
            after: index(args[0])?,
            point: point(&args[1..])?,
        }),
        "MOVE" | "M" if (3..=4).contains(&args.len()) => Some(PeditVertexAction::Move {
            vertex: index(args[0])?,
            point: point(&args[1..])?,
        }),
        "STRAIGHTEN" | "S" if args.len() == 2 => Some(PeditVertexAction::Straighten {
            first: index(args[0])?,
            last: index(args[1])?,
        }),
        "TANGENT" | "T" if args.len() == 2 => Some(PeditVertexAction::Tangent {
            vertex: index(args[0])?,
            angle_degrees: super::super::parse_signed_decimal(args[1])?,
        }),
        "WIDTH" | "W" if args.is_empty() => Some(PeditVertexAction::WidthNeedsArguments),
        "WIDTH" | "W" if args.len() == 3 => Some(PeditVertexAction::Width {
            segment: index(args[0])?,
            start_width: super::super::parse_signed_decimal(args[1])?,
            end_width: super::super::parse_signed_decimal(args[2])?,
        }),
        _ => None,
    }
}
/// Parse the `OFFSET` argument.
///
/// A bare numeric argument is the AutoCAD distance prompt (`OFFSET 2.5`); the
/// explicit `DISTANCE <d>` spelling is admitted too. `THROUGH`, `ERASE`,
/// `LAYER CURRENT|SOURCE`, `MULTIPLE` and `UNDO` are the documented options.
pub fn parse_offset_argument(argument: &str) -> Option<OffsetArgument> {
    let tokens: Vec<&str> = argument.split_whitespace().collect();
    match tokens.len() {
        1 => match tokens[0].to_ascii_uppercase().as_str() {
            "T" | "THROUGH" => Some(OffsetArgument::Through),
            "E" | "ERASE" => Some(OffsetArgument::ToggleErase),
            "M" | "MULTIPLE" => Some(OffsetArgument::Multiple),
            "U" | "UNDO" => Some(OffsetArgument::Undo),
            _ => super::super::parse_positive_decimal(tokens[0]).map(OffsetArgument::Distance),
        },
        2 => match tokens[0].to_ascii_uppercase().as_str() {
            "L" | "LAYER" => match tokens[1].to_ascii_uppercase().as_str() {
                "CURRENT" | "C" => Some(OffsetArgument::Layer { current: true }),
                "SOURCE" | "S" => Some(OffsetArgument::Layer { current: false }),
                _ => None,
            },
            "D" | "DISTANCE" => {
                super::super::parse_positive_decimal(tokens[1]).map(OffsetArgument::Distance)
            }
            _ => None,
        },
        _ => None,
    }
}
/// Parse the `EXPLODE` argument: `MODE 0|1` (also `EXPLMODE`/`EXPMODE`).
///
/// `None` for anything else, including a bare `EXPLODE` (which keeps the direct
/// payload-free command) and any value outside `0`/`1`/`ON`/`OFF`.
pub fn parse_explode_argument(argument: &str) -> Option<bool> {
    let tokens: Vec<&str> = argument.split_whitespace().collect();
    if tokens.len() != 2 {
        return None;
    }
    match tokens[0].to_ascii_uppercase().as_str() {
        "MODE" | "EXPLMODE" | "EXPMODE" => match tokens[1].to_ascii_uppercase().as_str() {
            "0" | "OFF" => Some(false),
            "1" | "ON" => Some(true),
            _ => None,
        },
        _ => None,
    }
}
/// Parse the `MIRROR` argument: `TEXT 0|1` or `ERASE YES|NO`.
pub fn parse_mirror_argument(argument: &str) -> Option<MirrorArgument> {
    let tokens: Vec<&str> = argument.split_whitespace().collect();
    if tokens.len() != 2 {
        return None;
    }
    match tokens[0].to_ascii_uppercase().as_str() {
        // `MIRRTEXT` is the AutoCAD sysvar; `MIRRORTEXT` is the spelled-out word.
        "TEXT" | "MIRRTEXT" | "MIRRORTEXT" => match tokens[1] {
            "0" => Some(MirrorArgument::MirrorText(false)),
            "1" => Some(MirrorArgument::MirrorText(true)),
            _ => None,
        },
        "ERASE" => parse_yes_no(tokens[1]).map(MirrorArgument::Erase),
        _ => None,
    }
}
/// Parse the `CHAMFER` argument.
pub fn parse_chamfer_argument(argument: &str) -> Option<ChamferArgument> {
    let tokens: Vec<&str> = argument.split_whitespace().collect();
    if tokens.is_empty() {
        return None;
    }
    let keyword = tokens[0].to_ascii_uppercase();
    match (keyword.as_str(), tokens.len() - 1) {
        ("D" | "DISTANCE", 1) => {
            super::super::parse_signed_decimal(tokens[1]).map(|first| ChamferArgument::Distances {
                first,
                second: None,
            })
        }
        ("D" | "DISTANCE", 2) => Some(ChamferArgument::Distances {
            first: super::super::parse_signed_decimal(tokens[1])?,
            second: Some(super::super::parse_signed_decimal(tokens[2])?),
        }),
        ("A" | "ANGLE", 2) => Some(ChamferArgument::Angle {
            distance: super::super::parse_signed_decimal(tokens[1])?,
            degrees: super::super::parse_signed_decimal(tokens[2])?,
        }),
        ("T" | "TRIM", 0) => Some(ChamferArgument::Trim(true)),
        ("N" | "NOTRIM", 0) => Some(ChamferArgument::Trim(false)),
        ("M" | "METHOD", 1) => match tokens[1].to_ascii_uppercase().as_str() {
            "DISTANCE" | "D" => Some(ChamferArgument::Method(ChamferMethod::Distance)),
            "ANGLE" | "A" => Some(ChamferArgument::Method(ChamferMethod::Angle)),
            _ => None,
        },
        ("P" | "POLYLINE", 0) => Some(ChamferArgument::Polyline),
        _ => None,
    }
}
/// Parse the `FILLET` argument.
pub fn parse_fillet_argument(argument: &str) -> Option<FilletArgument> {
    let tokens: Vec<&str> = argument.split_whitespace().collect();
    if tokens.is_empty() {
        return None;
    }
    let keyword = tokens[0].to_ascii_uppercase();
    match (keyword.as_str(), tokens.len() - 1) {
        ("R" | "RADIUS", 1) => {
            super::super::parse_signed_decimal(tokens[1]).map(FilletArgument::Radius)
        }
        ("T" | "TRIM", 0) => Some(FilletArgument::Trim(true)),
        ("N" | "NOTRIM", 0) => Some(FilletArgument::Trim(false)),
        ("P" | "POLYLINE", 0) => Some(FilletArgument::Polyline),
        _ => None,
    }
}
/// `YES`/`Y`/`1` and `NO`/`N`/`0`, ASCII case-insensitive.
pub(crate) fn parse_yes_no(token: &str) -> Option<bool> {
    match token.to_ascii_uppercase().as_str() {
        "YES" | "Y" | "1" | "ON" => Some(true),
        "NO" | "N" | "0" | "OFF" => Some(false),
        _ => None,
    }
}
/// The stable refusal for a `JOIN` argument outside the grammar.
pub fn invalid_join_argument_reason(text: &str) -> String {
    format!(
        "unsupported CAD command: {} (JOIN needs MULTIPLE and/or CLOSE; a bare JOIN keeps the \
         source-object, no-close form)",
        text.trim()
    )
}
/// The stable refusal for a `PEDIT` argument outside the full option grammar.
pub fn invalid_pedit_edit_argument_reason(text: &str) -> String {
    format!(
        "unsupported CAD command: {} (PEDIT needs CLOSE, OPEN, JOIN, WIDTH <w>, EDIT, FIT, \
         SPLINE [0-99], DECURVE, LTYPE [GEN|ON|OFF], REVERSE, UNDO, optionally prefixed by \
         CONVERT Y|N; an answer alone has no option to run)",
        text.trim()
    )
}
/// The stable refusal for an `OFFSET` argument outside the grammar.
pub fn invalid_offset_argument_reason(text: &str) -> String {
    format!(
        "unsupported CAD command: {} (OFFSET needs a positive distance, THROUGH, ERASE, \
         LAYER CURRENT|SOURCE, MULTIPLE or UNDO)",
        text.trim()
    )
}
/// The stable refusal for an `MIRROR` argument outside the grammar.
pub fn invalid_mirror_argument_reason(text: &str) -> String {
    format!(
        "unsupported CAD command: {} (MIRROR needs TEXT 0|1 or ERASE YES|NO; a bare MIRROR keeps \
         readable text and no erase)",
        text.trim()
    )
}
/// The stable refusal for a `CHAMFER` argument outside the grammar.
pub fn invalid_chamfer_argument_reason(text: &str) -> String {
    format!(
        "unsupported CAD command: {} (CHAMFER needs DISTANCE <d1> [d2], ANGLE <distance> \
         <angle>, TRIM, NOTRIM, METHOD DISTANCE|ANGLE or POLYLINE)",
        text.trim()
    )
}
/// The stable refusal for a `FILLET` argument outside the grammar.
pub fn invalid_fillet_argument_reason(text: &str) -> String {
    format!(
        "unsupported CAD command: {} (FILLET needs RADIUS <r>, TRIM, NOTRIM or POLYLINE)",
        text.trim()
    )
}
