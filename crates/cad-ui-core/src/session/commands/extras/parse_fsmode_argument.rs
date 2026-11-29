#![allow(unused_imports, unused_macros)]
use super::*;

/// `FSMODE ON|OFF`: the session `FS` chain mode.
///
/// `ON`/`1` follows the transitive tangent chain, `OFF`/`0` (AutoCAD's initial
/// value) adds only the directly touching objects. The two symbolic words and the
/// two numeric spellings are the whole grammar: anything else is
/// `fsmode.invalid_value`, never a toggle, and the bare selector is the report.
pub fn parse_fsmode_argument(argument: &str) -> Result<CommandPayload, String> {
    let tokens = tokens(argument);
    let [value] = tokens.as_slice() else {
        return Err(
            "fsmode.invalid_value: FSMODE needs ON or OFF (1 or 0 also parse); nothing was changed"
                .into(),
        );
    };
    match crate::session::commands::parse_sysvar_toggle(value) {
        Some(enabled) => Ok(CommandPayload::FsMode(enabled)),
        None => Err(format!(
            "fsmode.invalid_value: FSMODE needs ON or OFF (1 or 0 also parse), got '{value}'; \
             nothing was changed"
        )),
    }
}
/// `MSTRETCH <base_x> <base_y> <delta_x> <delta_y> <x1> <y1> <x2> <y2> […]`:
/// the STRETCH planner over one or more logical crossing windows.
///
/// The typed line mirrors [`CommandPayload::MStretch`] field for field: the four
/// leading decimals are the world `base` point and the world `delta` point (the
/// handler moves by `delta - base`), and every following group of four decimals is
/// one crossing window in **canvas logical pixels**, the same convention as
/// `STRETCH`'s `rect_logical` and `ZOOM WINDOW`. The windows are a flat list, so:
///
/// * fewer than two window groups (eight decimals) is `mstretch.argument`;
/// * a token count that cannot be split into whole four-decimal windows is
///   `mstretch.argument_odd` (never a truncated window);
/// * a token that is not a finite decimal is `mstretch.invalid_number`.
///
/// The **semantic** checks stay in the handler, before its transaction:
/// `mstretch.degenerate_window` (zero width/height after the viewport mapping),
/// `mstretch.zero_displacement` (`base == delta`) and the plan-view/model-space
/// requirements. Nothing here defaults a missing window or a missing delta.
pub fn parse_mstretch_argument(argument: &str) -> Result<CommandPayload, String> {
    let tokens = tokens(argument);
    let (displacement, windows) = tokens.split_at(tokens.len().min(4));
    if displacement.len() < 4 {
        return Err(
            "mstretch.argument: MSTRETCH needs <base_x> <base_y> <delta_x> <delta_y> and at least \
             one <x1> <y1> <x2> <y2> window; nothing was changed"
                .into(),
        );
    }
    if windows.len() % 4 != 0 {
        return Err(format!(
            "mstretch.argument_odd: MSTRETCH needs every crossing window as exactly four decimals \
             (x1 y1 x2 y2); {} window token(s) cannot be split into whole windows and nothing was \
             changed",
            windows.len()
        ));
    }
    if windows.is_empty() {
        return Err(
            "mstretch.argument: MSTRETCH needs at least one crossing window (x1 y1 x2 y2) after \
             the base and delta points; nothing was changed"
                .into(),
        );
    }
    let number = |text: &str| {
        parse_signed_decimal(text).ok_or_else(|| {
            format!(
                "mstretch.invalid_number: MSTRETCH needs finite decimals, got '{text}'; nothing \
                 was changed"
            )
        })
    };
    let base = Point3 {
        x: number(displacement[0])?,
        y: number(displacement[1])?,
        z: 0.0,
    };
    let delta = Point3 {
        x: number(displacement[2])?,
        y: number(displacement[3])?,
        z: 0.0,
    };
    let mut rects_logical = Vec::with_capacity(windows.len() / 4);
    for window in windows.as_chunks::<4>().0 {
        rects_logical.push([
            [number(window[0])?, number(window[1])?],
            [number(window[2])?, number(window[3])?],
        ]);
    }
    Ok(CommandPayload::MStretch {
        rects_logical,
        base,
        delta,
    })
}
/// Split one argument into non-empty whitespace-delimited tokens.
pub(crate) fn tokens(argument: &str) -> Vec<&str> {
    argument.split_whitespace().collect()
}
/// Parse one finite decimal or produce a stable selector refusal.
pub(crate) fn decimal(text: &str, selector: &str) -> Result<f64, String> {
    parse_signed_decimal(text).ok_or_else(|| {
        invalid(
            selector,
            "every numeric component must be one finite decimal number",
        )
    })
}
/// Parse one finite `x y` point or produce a stable selector refusal.
pub(crate) fn point(x: &str, y: &str, selector: &str) -> Result<Point3, String> {
    Ok(Point3 {
        x: decimal(x, selector)?,
        y: decimal(y, selector)?,
        z: 0.0,
    })
}
/// The stable refusal sentence for an argument outside a selector's grammar.
pub(crate) fn invalid(selector: &str, expected: &str) -> String {
    format!("unsupported CAD command: {selector} argument (expected {expected})")
}
