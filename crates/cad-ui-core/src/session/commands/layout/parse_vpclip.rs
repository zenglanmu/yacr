/// Parse one `VPCLIP` argument.
///
/// * `RECT <minx> <miny> <maxx> <maxy>` — a rectangular clip boundary;
/// * `POLY <x> <y> <x> <y> <x> <y> [...]` — a polygonal clip boundary (three or
///   more points; whitespace pairs or `x,y` tokens), validated by the
///   application with the same simple-polygon rules as `RECT`;
/// * `OBJECT` — use one selected closed straight-segment paper-space polyline
///   as the clip boundary (`vpclip.object_*` refusals for any other selection);
/// * `DELETE` — always a named refusal (`vpclip.delete_not_implemented`): the
///   stored row has one current clip ring and no pre-clip rectangle to restore.
pub fn parse_vpclip_argument(argument: &str) -> Result<LayoutPayload, String> {
    let Some((kind, rest)) = split_word(argument) else {
        return Err(invalid(
            "vpclip",
            "VPCLIP needs RECT <minx> <miny> <maxx> <maxy>, POLY <x> <y> ..., OBJECT or DELETE",
        ));
    };
    match kind.to_ascii_uppercase().as_str() {
        "RECT" => {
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
                    "vpclip.degenerate_rect: VPCLIP RECT needs finite minx < maxx and miny < maxy"
                        .into(),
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
        "POLY" | "POLYGONAL" => {
            let points = parse_clip_points(rest, "vpclip")?;
            Ok(LayoutPayload::ClipPolygon {
                points,
                viewport: None,
            })
        }
        "OBJECT" => {
            if !rest.is_empty() {
                return Err(invalid("vpclip", "VPCLIP OBJECT takes no argument"));
            }
            Ok(LayoutPayload::ClipObject { viewport: None })
        }
        "DELETE" => {
            if !rest.is_empty() {
                return Err(invalid("vpclip", "VPCLIP DELETE takes no argument"));
            }
            Ok(LayoutPayload::ClipDelete { viewport: None })
        }
        _ => Err(format!(
            "vpclip.unknown_option: VPCLIP supports RECT, POLY, OBJECT or DELETE; got {:?}, \
             and nothing was changed",
            kind
        )),
    }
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
