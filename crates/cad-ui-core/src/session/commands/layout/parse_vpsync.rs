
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
/// The parsed payload of one `MVIEW` command line.
///
/// The creation forms carry point coordinates (`Points`, the same channel the
/// interactive two-corner rectangle uses); the state options carry a
/// [`LayoutPayload::ViewportState`] that the application writes onto the
/// linked viewport row.
#[derive(Debug, Clone, PartialEq)]
pub enum MViewCommandArgument {
    /// `MVIEW <minx> <miny> <maxx> <maxy>` (two corners) or
    /// `MVIEW POLY <x> <y> ...` (three or more points).
    Points(Vec<Point3>),
    /// `MVIEW LOCK|UNLOCK [<index>]` / `MVIEW HIDEPLOT ON|OFF [<index>]`.
    Layout(LayoutPayload),
}

/// Parse one `MVIEW <minx> <miny> <maxx> <maxy>` rectangle argument.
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

/// Parse one full `MVIEW` argument: corners, polygon or a viewport-state option.
///
/// * `<minx> <miny> <maxx> <maxy>` — a rectangular paper-space viewport
///   (the historical form; [`parse_mview_argument`] holds the rectangle rules);
/// * `POLY <x> <y> <x> <y> <x> <y> [...]` — a polygonal boundary (three or more
///   points; whitespace-separated pairs or `x,y` tokens). The application
///   validates coplanarity/simplicity/area and stores the points verbatim;
/// * `LOCK [<index>]` / `UNLOCK [<index>]` — write the viewport row's
///   display-locked flag (`<index>` is the optional zero-based viewport index;
///   omitted targets the session `CVPORT` current viewport);
/// * `HIDEPLOT ON|OFF [<index>]` — write the viewport row's hide-plot flag;
/// * `ON [<index>]` / `OFF [<index>]` — write the viewport row's display
///   on/off flag (`off = false` / `off = true`; model content is hidden while
///   the frame stays visible);
/// * `SHADEPLOT`, `FIT`, `RESTORE`, `LAyer`, `OBJECT` — named refusals
///   (`mview.*_not_implemented`): this build has no per-viewport shade-plot,
///   fit, named-configuration, MVIEW-layer or MVIEW-object model to store.
pub fn parse_mview_command(argument: &str) -> Result<MViewCommandArgument, String> {
    let trimmed = argument.trim();
    let Some((word, rest)) = split_word(trimmed) else {
        return Err("mview.invalid_rect: MVIEW needs <minx> <miny> <maxx> <maxy>".to_string());
    };
    match word.to_ascii_uppercase().as_str() {
        "POLY" | "POLYGONAL" => {
            let points = parse_clip_points(rest, "mview")?;
            Ok(MViewCommandArgument::Points(points))
        }
        "LOCK" | "UNLOCK" => {
            let viewport = parse_optional_viewport_index(rest, "mview", "MVIEW LOCK|UNLOCK")?;
            Ok(MViewCommandArgument::Layout(LayoutPayload::ViewportState {
                locked: Some(word.eq_ignore_ascii_case("LOCK")),
                hide_plot: None,
                off: None,
                viewport,
            }))
        }
        "HIDEPLOT" => {
            let Some((flag, tail)) = split_word(rest) else {
                return Err(
                    "mview.invalid_argument: MVIEW HIDEPLOT needs ON or OFF, e.g. \
                     `MVIEW HIDEPLOT ON`; nothing was changed"
                        .into(),
                );
            };
            let hide_plot = match flag.to_ascii_uppercase().as_str() {
                "ON" => true,
                "OFF" => false,
                _ => {
                    return Err(format!(
                        "mview.invalid_argument: MVIEW HIDEPLOT needs ON or OFF, got {:?}; \
                         nothing was changed",
                        flag
                    ))
                }
            };
            let viewport = parse_optional_viewport_index(tail, "mview", "MVIEW HIDEPLOT ON|OFF")?;
            Ok(MViewCommandArgument::Layout(LayoutPayload::ViewportState {
                locked: None,
                hide_plot: Some(hide_plot),
                off: None,
                viewport,
            }))
        }
        "ON" | "OFF" => {
            let viewport = parse_optional_viewport_index(rest, "mview", "MVIEW ON|OFF")?;
            Ok(MViewCommandArgument::Layout(LayoutPayload::ViewportState {
                locked: None,
                hide_plot: None,
                off: Some(word.eq_ignore_ascii_case("OFF")),
                viewport,
            }))
        }
        "SHADEPLOT" | "SHADE" => Err(
            "mview.shadeplot_not_implemented: MVIEW SHADEPLOT needs a per-viewport visual style \
             field this build does not store; nothing was changed"
                .into(),
        ),
        "FIT" => Err(
            "mview.fit_not_implemented: MVIEW FIT needs model extents and a view-fitting scale \
             policy this command does not implement; specify the corners explicitly or use \
             MVIEW POLY"
                .into(),
        ),
        "RESTORE" => Err(
            "mview.restore_not_implemented: MVIEW RESTORE needs a persisted named-viewport \
             configuration table and `.ymodel` has none; nothing was changed"
                .into(),
        ),
        "LAYER" | "LA" => Err(
            "mview.layer_not_implemented: the MVIEW LAyer option is not implemented; after \
             creating the viewport use VPLAYER FREEZE <layer,...> [<index>] (or LAYVPI) to \
             freeze layers in it; nothing was changed"
                .into(),
        ),
        "OBJECT" => Err(
            "mview.object_not_implemented: using a selected object as the boundary of a new \
             viewport is not implemented; create the viewport with MVIEW POLY <x> <y> ... or \
             clip an existing viewport with VPCLIP OBJECT; nothing was changed"
                .into(),
        ),
        _ => {
            let (min, max) = parse_mview_argument(trimmed)?;
            Ok(MViewCommandArgument::Points(vec![min, max]))
        }
    }
}

/// Parse an optional zero-based viewport index (empty = the session current
/// viewport; anything else must be one non-negative plain decimal).
pub(crate) fn parse_optional_viewport_index(
    rest: &str,
    prefix: &str,
    usage: &str,
) -> Result<Option<usize>, String> {
    let tokens: Vec<&str> = rest.split_whitespace().collect();
    match tokens.as_slice() {
        [] => Ok(None),
        [index] => {
            if index.is_empty() || !index.bytes().all(|byte| byte.is_ascii_digit()) {
                return Err(format!(
                    "{prefix}.invalid_index: {usage} takes an optional zero-based viewport index \
                     (a non-negative integer), got {:?}; nothing was changed",
                    index
                ));
            }
            index.parse::<usize>().map(Some).map_err(|_| {
                format!(
                    "{prefix}.invalid_index: the viewport index {:?} does not fit this build's \
                     index type; nothing was changed",
                    index
                )
            })
        }
        _ => Err(format!(
            "{prefix}.invalid_argument: {usage} takes at most one optional zero-based viewport \
             index, got {:?}; nothing was changed",
            rest.trim()
        )),
    }
}

/// Parse polygon coordinates for `MVIEW POLY` / `VPCLIP POLY`.
///
/// Each token may be an `x`/`y` decimal or an `x,y` pair; whitespace and commas
/// are separators. The result has at least three finite `z = 0` points and an
/// even coordinate count. Geometry (coplanarity, simplicity, area, the legacy
/// three-point ambiguity) is validated by the application, not here.
pub(crate) fn parse_clip_points(rest: &str, prefix: &str) -> Result<Vec<Point3>, String> {
    let mut numbers = Vec::new();
    for token in rest.split_whitespace() {
        for part in token.split(',') {
            let text = part.trim();
            if text.is_empty() {
                return Err(format!(
                    "{prefix}.invalid_polygon: empty coordinate near {:?}; expected finite \
                     numbers separated by spaces or commas",
                    token
                ));
            }
            let value = text.parse::<f64>().map_err(|_| {
                format!(
                    "{prefix}.invalid_polygon: {:?} is not a number; expected finite x/y \
                     decimals",
                    text
                )
            })?;
            if !value.is_finite() {
                return Err(format!(
                    "{prefix}.invalid_polygon: {:?} is not finite; expected finite x/y decimals",
                    text
                ));
            }
            numbers.push(value);
        }
    }
    if numbers.len() < 6 || numbers.len() % 2 != 0 {
        return Err(format!(
            "{prefix}.invalid_polygon: a polygon needs at least three <x> <y> pairs and an even \
             coordinate count; got {} number(s)",
            numbers.len()
        ));
    }
    Ok(numbers
        .as_chunks::<2>()
        .0
        .iter()
        .map(|pair| Point3 {
            x: pair[0],
            y: pair[1],
            z: 0.0,
        })
        .collect())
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
