#![allow(unused_imports, unused_macros)]
use super::*;

/// Parse one `VPSYNC [<master>]` argument.
///
/// `master` is the **zero-based** index of the viewport whose stored alignment
/// is copied to every other viewport, matching the drawing's stored viewport
/// order and the command's documented default of `0` (the first viewport). The
/// grammar admits exactly one non-negative plain decimal; the handler validates
/// it against the active layout's viewport count (`vpsync.master_out_of_range`)
/// and never clamps it. Anything else is `vpsync.argument` and changes nothing.
pub fn parse_vpsync_argument(argument: &str) -> Result<u32, String> {
    let tokens: Vec<&str> = argument.split_whitespace().collect();
    let [master] = tokens.as_slice() else {
        return Err(
            "vpsync.argument: VPSYNC takes one optional zero-based master viewport \
                    index (`VPSYNC [<master>]`); nothing was changed"
                .to_string(),
        );
    };
    if !master.bytes().all(|byte| byte.is_ascii_digit()) || master.is_empty() {
        return Err(format!(
            "vpsync.argument: the master viewport index must be a non-negative integer, got \
             '{master}'; nothing was changed"
        ));
    }
    master.parse().map_err(|_| {
        format!(
            "vpsync.argument: the master viewport index '{master}' does not fit the viewport \
             index type; nothing was changed"
        )
    })
}
/// Parse one `MVIEW <minx> <miny> <maxx> <maxy>` argument.
///
/// Four signed finite decimals with `minx < maxx` and `miny < maxy`; the
/// rectangle is paper-space and not canonicalised.
pub fn parse_mview_argument(argument: &str) -> Result<(Point3, Point3), String> {
    let tokens: Vec<&str> = argument.split_whitespace().collect();
    let [minx, miny, maxx, maxy] = tokens.as_slice() else {
        return Err("mview.invalid_rect: MVIEW needs <minx> <miny> <maxx> <maxy>".to_string());
    };
    let value = |text: &str| {
        text.parse::<f64>().map_err(|_| {
            "mview.invalid_rect: MVIEW needs four finite numbers <minx> <miny> <maxx> <maxy>"
                .to_string()
        })
    };
    let min = Point3 {
        x: value(minx)?,
        y: value(miny)?,
        z: 0.0,
    };
    let max = Point3 {
        x: value(maxx)?,
        y: value(maxy)?,
        z: 0.0,
    };
    if !min.x.is_finite()
        || !min.y.is_finite()
        || !max.x.is_finite()
        || !max.y.is_finite()
        || min.x >= max.x
        || min.y >= max.y
    {
        return Err("mview.invalid_rect: MVIEW needs finite minx < maxx and miny < maxy".into());
    }
    Ok((min, max))
}
/// Parse one `VPORTS` argument.
///
/// Two accepted families, both writing the same equal-cell grid:
///
/// * the historical explicit grid `VPORTS <rows> <cols>` (both positive whole
///   numbers);
/// * a documented **standard configuration** — `SINGLE`, `2 VERTICAL`,
///   `2 HORIZONTAL`, `3 VERTICAL`, `3 HORIZONTAL`, `4` / `4 EQUAL` and the
///   `TWO:VERTICAL`-style spellings (case-insensitive; spaces/`-`/`_`/`:`
///   around the words are ignored).
///
/// The asymmetric Standard configurations (`Three:Left`, `Four:Below`, …) are
/// refused with `vports.asymmetric_configuration_not_implemented`: this build's
/// viewport helper writes equal cells only, so they are neither approximated nor
/// written. The named forms (`SAVE`/`RESTORE`/`DELETE`/`JOIN`, and a bare name)
/// need a persisted named-viewport table that `.ymodel` does not have; they are
/// refused with `vports.named_configuration_not_implemented`. A bare `2`/`3`
/// requires an orientation (`vports.orientation_required`) instead of guessing
/// one.
pub fn parse_vports_argument(argument: &str) -> Result<LayoutPayload, String> {
    let tokens: Vec<&str> = argument.split_whitespace().collect();
    if tokens.is_empty() {
        return Err(invalid("vports", VPORTS_USAGE));
    }
    // The explicit grid form is preserved byte for byte: two positive whole
    // numbers. A pair of integers that is not positive is still the grid form's
    // error, never a configuration name.
    if tokens.len() == 2 {
        if let (Ok(rows), Ok(cols)) = (tokens[0].parse::<i64>(), tokens[1].parse::<i64>()) {
            if rows < 1 || cols < 1 || rows > i64::from(u32::MAX) || cols > i64::from(u32::MAX) {
                return Err(invalid("vports", VPORTS_USAGE));
            }
            return Ok(LayoutPayload::Viewports {
                rows: rows as u32,
                cols: cols as u32,
            });
        }
    }
    let normalized = normalize_vports_words(argument);
    if let Some(configuration) = standard_viewport_configuration(&normalized) {
        return Ok(LayoutPayload::ViewportsConfiguration { configuration });
    }
    match normalized.as_str() {
        "TWO" | "2" => {
            return Err(
                "vports.orientation_required: VPORTS 2 needs VERTICAL or HORIZONTAL; nothing was \
                 written"
                    .into(),
            );
        }
        "THREE" | "3" => {
            return Err(
                "vports.orientation_required: VPORTS 3 needs VERTICAL or HORIZONTAL; nothing was \
                 written"
                    .into(),
            );
        }
        _ => {}
    }
    if is_asymmetric_viewport_configuration(&normalized) {
        return Err(format!(
            "vports.asymmetric_configuration_not_implemented: {:?} needs non-uniform viewport \
             cells; this build writes every viewport through the equal-cell grid helper, so \
             Three:Left/Right/Above/Below and Four:Left/Right/Above/Below are NOT IMPLEMENTED and \
             nothing was written",
            argument.trim()
        ));
    }
    if is_named_viewport_configuration(tokens[0]) {
        return Err(named_configuration_refusal(argument));
    }
    if tokens.len() == 1 {
        return Err(named_configuration_refusal(argument));
    }
    Err(invalid("vports", VPORTS_USAGE))
}
/// The accepted `VPORTS` grammar, used by every parse refusal.
pub(crate) const VPORTS_USAGE: &str =
    "VPORTS needs <rows> <cols> >= 1, SINGLE, 2 VERTICAL|HORIZONTAL, 3 \
     VERTICAL|HORIZONTAL, or 4 [EQUAL]";
/// Fold the separators and case a standard configuration may be typed with.
pub(crate) fn normalize_vports_words(argument: &str) -> String {
    argument
        .chars()
        .filter(|character| {
            !character.is_whitespace() && !matches!(character, ':' | '-' | '_' | '/')
        })
        .collect::<String>()
        .to_ascii_uppercase()
}
/// Resolve the normalized spelling of one **symmetric** Standard configuration.
pub(crate) fn standard_viewport_configuration(
    normalized: &str,
) -> Option<StandardViewportConfiguration> {
    match normalized {
        "SINGLE" => Some(StandardViewportConfiguration::Single),
        "TWOVERTICAL" | "2VERTICAL" => Some(StandardViewportConfiguration::TwoVertical),
        "TWOHORIZONTAL" | "2HORIZONTAL" => Some(StandardViewportConfiguration::TwoHorizontal),
        "THREEVERTICAL" | "3VERTICAL" => Some(StandardViewportConfiguration::ThreeVertical),
        "THREEHORIZONTAL" | "3HORIZONTAL" => Some(StandardViewportConfiguration::ThreeHorizontal),
        "FOUR" | "FOUREQUAL" | "4" | "4EQUAL" => Some(StandardViewportConfiguration::FourEqual),
        _ => None,
    }
}
/// The documented asymmetric Standard configurations this build cannot write.
pub(crate) fn is_asymmetric_viewport_configuration(normalized: &str) -> bool {
    matches!(
        normalized,
        "THREELEFT"
            | "3LEFT"
            | "THREERIGHT"
            | "3RIGHT"
            | "THREEABOVE"
            | "3ABOVE"
            | "THREEBELOW"
            | "3BELOW"
            | "FOURLEFT"
            | "4LEFT"
            | "FOURRIGHT"
            | "4RIGHT"
            | "FOURABOVE"
            | "4ABOVE"
            | "FOURBELOW"
            | "4BELOW"
    )
}
/// `SAVE`/`RESTORE`/`DELETE`/`JOIN`: the named-configuration options.
pub(crate) fn is_named_viewport_configuration(first: &str) -> bool {
    matches!(
        first.to_ascii_uppercase().as_str(),
        "SAVE" | "RESTORE" | "DELETE" | "JOIN"
    )
}
/// The stable refusal for every named-configuration form.
pub(crate) fn named_configuration_refusal(text: &str) -> String {
    format!(
        "vports.named_configuration_not_implemented: {:?} requests a named viewport \
         configuration; named configurations need a persisted named-viewport table and `.ymodel` \
         has none (that is a new table/minor, outside this build), so SAVE/RESTORE/DELETE/JOIN \
         and bare names are NOT IMPLEMENTED and nothing was written",
        text.trim()
    )
}
/// Parse one `VPCLIP RECT <minx> <miny> <maxx> <maxy>` argument.
pub fn parse_vpclip_argument(argument: &str) -> Result<LayoutPayload, String> {
    let Some((kind, rest)) = split_word(argument) else {
        return Err(invalid(
            "vpclip",
            "VPCLIP needs RECT <minx> <miny> <maxx> <maxy>",
        ));
    };
    if !kind.eq_ignore_ascii_case("RECT") {
        return Err(format!(
            "vpclip.polygonal_not_implemented: VPCLIP only supports RECT <minx> <miny> <maxx> \
             <maxy>; polygonal and object clip boundaries are NOT IMPLEMENTED (got {:?})",
            kind
        ));
    }
    let tokens: Vec<&str> = rest.split_whitespace().collect();
    let [minx, miny, maxx, maxy] = tokens.as_slice() else {
        return Err(invalid(
            "vpclip",
            "VPCLIP RECT needs <minx> <miny> <maxx> <maxy>",
        ));
    };
    let value = |text: &str| {
        text.parse::<f64>().map_err(|_| {
            invalid(
                "vpclip",
                "VPCLIP RECT needs four finite numbers <minx> <miny> <maxx> <maxy>",
            )
        })
    };
    let min = Point3 {
        x: value(minx)?,
        y: value(miny)?,
        z: 0.0,
    };
    let max = Point3 {
        x: value(maxx)?,
        y: value(maxy)?,
        z: 0.0,
    };
    if !min.x.is_finite()
        || !min.y.is_finite()
        || !max.x.is_finite()
        || !max.y.is_finite()
        || min.x >= max.x
        || min.y >= max.y
    {
        return Err(
            "vpclip.degenerate_rect: VPCLIP RECT needs finite minx < maxx and miny < maxy".into(),
        );
    }
    Ok(LayoutPayload::ClipRect {
        min,
        max,
        // The command line has no viewport argument: the session `CVPORT`
        // current viewport is the target. The explicit-index form is the
        // payload's `viewport: Some(index)` channel.
        viewport: None,
    })
}
/// Parse one `VPSCALE <scale>` argument.
///
/// A ratio (`a:b`) is parsed and its components validated here; a bare word is
/// passed through for the drawing's scale table (the application resolves it).
/// Zero, negative and non-finite numbers are refused before dispatch.
pub fn parse_vpscale_argument(argument: &str) -> Result<LayoutPayload, String> {
    let name = argument.trim();
    if name.is_empty() || name.split_whitespace().count() != 1 {
        return Err(invalid(
            "vpscale",
            "VPSCALE needs one scale name or ratio, e.g. `VPSCALE 1:100`",
        ));
    }
    let number = |text: &str| {
        text.parse::<f64>().map_err(|_| {
            invalid(
                "vpscale",
                "VPSCALE ratio components must be finite numbers, e.g. `1:100`",
            )
        })
    };
    if let Some((paper, drawing)) = name.split_once(':') {
        let paper = number(paper)?;
        let drawing = number(drawing)?;
        if !paper.is_finite() || !drawing.is_finite() {
            return Err("vpscale.non_finite_scale: VPSCALE needs finite ratio components".into());
        }
        if paper == 0.0 || drawing == 0.0 {
            return Err("vpscale.zero_scale: VPSCALE ratio components must be non-zero".into());
        }
        if paper < 0.0 || drawing < 0.0 {
            return Err("vpscale.invalid_scale: VPSCALE ratio components must be positive".into());
        }
    } else if let Ok(value) = name.parse::<f64>() {
        if !value.is_finite() {
            return Err("vpscale.non_finite_scale: VPSCALE needs a finite scale".into());
        }
        if value == 0.0 {
            return Err("vpscale.zero_scale: VPSCALE needs a non-zero scale".into());
        }
        if value < 0.0 {
            return Err("vpscale.invalid_scale: VPSCALE needs a positive scale".into());
        }
    }
    Ok(LayoutPayload::Scale {
        name: name.to_string(),
        // No viewport argument on this line: the session `CVPORT` current
        // viewport of the active paper layout is the target.
        viewport: None,
    })
}
/// Parse one `LAYVPI <layer>[,<layer>...]` argument.
pub fn parse_layvpi_argument(argument: &str) -> Result<LayoutPayload, String> {
    let mut layers = Vec::new();
    for token in argument.split(',') {
        let name = token.trim();
        if name.is_empty() {
            return Err(invalid(
                "layvpi",
                "LAYVPI needs one or more comma-separated layer names",
            ));
        }
        layers.push(name.to_string());
    }
    if layers.is_empty() {
        return Err(invalid(
            "layvpi",
            "LAYVPI needs one or more comma-separated layer names",
        ));
    }
    Ok(LayoutPayload::FreezeViewportLayers { layers })
}
/// Split the first whitespace-delimited word from the trimmed remainder.
pub(crate) fn split_word(argument: &str) -> Option<(&str, &str)> {
    let trimmed = argument.trim();
    if trimmed.is_empty() {
        return None;
    }
    match trimmed.find(char::is_whitespace) {
        Some(index) => Some((
            &trimmed[..index],
            trimmed[index..].trim_start_matches(char::is_whitespace),
        )),
        None => Some((trimmed, "")),
    }
}
/// The stable refusal sentence for an argument outside a selector's grammar.
pub(crate) fn invalid(selector: &str, expected: &str) -> String {
    format!("unsupported CAD command: {selector} argument (expected {expected})")
}
