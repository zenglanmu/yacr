
/// `HOLE <x> <y> <diameter> <depth|THROUGH> [CBORE <diameter> <depth> |
/// CSINK <diameter> <angle>] [THREAD <nominal>]`: four tokens, optionally
/// followed by one `CBORE` or `CSINK` keyword (case-insensitive) and its two
/// values, optionally followed by `THREAD` (case-insensitive) and its nominal.
/// `x`/`y` are finite signed decimals, the main diameter is a finite positive
/// length, and the depth is either `THROUGH` (case-insensitive) or a finite
/// positive blind depth. A trailing counterbore takes a finite positive
/// diameter and a finite positive depth at most `HOLE_MAX_DEPTH`; a trailing
/// countersink takes a finite positive diameter and a finite positive angle
/// (the `(0, 180)` range is enforced by the host). `THREAD` takes either a
/// finite positive numeric length at most `HOLE_MAX_DEPTH` or a standard
/// thread name: an ISO metric coarse or fine name (`M3`..`M36x3`), a unified
/// inch UNC/UNF name (`#4-40`..`1-1/4-12`), a BSPP parallel pipe name
/// (`G1/8`..`G2`), a BSPT taper pipe name (`R1/8`..`R2`) or an NPT taper pipe
/// name (`NPT1/8`..`NPT2`), case-insensitive (the `G`/`R`/`NPT` pipe names
/// match only their canonical spelling: uppercase/lowercase `G`, `R` or `NPT`,
/// slash and hyphen kept; the three tables stay separate);
/// stored in its canonical form in `thread_standard` with its nominal in
/// `thread_nominal`. A custom metric `M<major>x<pitch>` or custom trapezoidal
/// `Tr<major>x<pitch>` (positive finite numbers, pitch smaller than the major
/// diameter, both at most `HOLE_MAX_DEPTH`) is also accepted and canonicalised
/// the same way. Whether the nominal exceeds the main diameter and whether the
/// main diameter is the standard or custom (`major - pitch`) tap drill are
/// enforced by the host.
///
/// `HOLE POINT <diameter> <depth|THROUGH> [CBORE ... | CSINK ...]
/// [THREAD <nominal|standard>]`: three tokens, optionally followed by one
/// option pair and optionally by `THREAD <nominal|standard>`. The centre comes from the
/// selected sketch point at command time, so `x`/`y` are `0.0` placeholders
/// and `center_from_point` is `true`. A missing, extra or non-numeric token is
/// `hole.invalid_payload`; the option pair keeps the same per-value codes.
///
/// `HOLE FACE <diameter> <depth|THROUGH> [CBORE ... | CSINK ...]
/// [THREAD <nominal|standard>]`: three tokens, optionally followed by one
/// option pair and optionally by `THREAD <nominal|standard>` (same shape as `POINT`). The
/// centre (the planar face centroid) and the cut direction (its inward normal)
/// come from the selected face at command time, so `x`/`y` are `0.0`
/// placeholders and `center_from_face` is `true`. A missing, extra or
/// non-numeric token is `hole.invalid_payload`; the option pair keeps the same
/// per-value codes as `POINT`/explicit.
///
/// The returned `Err` string is already a stable `hole.*` refusal.
pub fn parse_hole_argument(argument: &str) -> Result<HoleInput, String> {
    let parts = tokens(argument);
    let point_form = parts
        .first()
        .is_some_and(|first| first.eq_ignore_ascii_case("POINT"));
    let face_form = parts
        .first()
        .is_some_and(|first| first.eq_ignore_ascii_case("FACE"));
    if point_form {
        let (base, extra, thread) = match &parts[1..] {
            [diameter, depth] => ([*diameter, *depth], None, None),
            [diameter, depth, keyword, first, second]
                if keyword.eq_ignore_ascii_case("CBORE")
                    || keyword.eq_ignore_ascii_case("CSINK") =>
            {
                ([*diameter, *depth], Some((*keyword, *first, *second)), None)
            }
            [diameter, depth, keyword, nominal] if keyword.eq_ignore_ascii_case("THREAD") => {
                ([*diameter, *depth], None, Some(*nominal))
            }
            [diameter, depth, keyword, first, second, thread_keyword, nominal]
                if (keyword.eq_ignore_ascii_case("CBORE")
                    || keyword.eq_ignore_ascii_case("CSINK"))
                    && thread_keyword.eq_ignore_ascii_case("THREAD") =>
            {
                (
                    [*diameter, *depth],
                    Some((*keyword, *first, *second)),
                    Some(*nominal),
                )
            }
            _ => return Err(invalid_payload(argument, POINT_FORM)),
        };
        let [diameter, depth] = base;
        let (diameter, depth, counterbore, countersink, thread_nominal, thread_standard) =
            parse_values(argument, diameter, depth, extra, thread, HoleForm::Point)?;
        return Ok(HoleInput {
            x: 0.0,
            y: 0.0,
            diameter,
            depth,
            counterbore,
            countersink,
            center_from_point: true,
            center_from_face: false,
            thread_nominal,
            thread_standard,
        });
    }
    if face_form {
        let (base, extra, thread) = match &parts[1..] {
            [diameter, depth] => ([*diameter, *depth], None, None),
            [diameter, depth, keyword, first, second]
                if keyword.eq_ignore_ascii_case("CBORE")
                    || keyword.eq_ignore_ascii_case("CSINK") =>
            {
                ([*diameter, *depth], Some((*keyword, *first, *second)), None)
            }
            [diameter, depth, keyword, nominal] if keyword.eq_ignore_ascii_case("THREAD") => {
                ([*diameter, *depth], None, Some(*nominal))
            }
            [diameter, depth, keyword, first, second, thread_keyword, nominal]
                if (keyword.eq_ignore_ascii_case("CBORE")
                    || keyword.eq_ignore_ascii_case("CSINK"))
                    && thread_keyword.eq_ignore_ascii_case("THREAD") =>
            {
                (
                    [*diameter, *depth],
                    Some((*keyword, *first, *second)),
                    Some(*nominal),
                )
            }
            _ => return Err(invalid_payload(argument, FACE_FORM)),
        };
        let [diameter, depth] = base;
        let (diameter, depth, counterbore, countersink, thread_nominal, thread_standard) =
            parse_values(argument, diameter, depth, extra, thread, HoleForm::Face)?;
        return Ok(HoleInput {
            x: 0.0,
            y: 0.0,
            diameter,
            depth,
            counterbore,
            countersink,
            center_from_point: false,
            center_from_face: true,
            thread_nominal,
            thread_standard,
        });
    }
    let (base, extra, thread) = match parts.as_slice() {
        [x, y, diameter, depth] => ([*x, *y, *diameter, *depth], None, None),
        [x, y, diameter, depth, keyword, first, second]
            if keyword.eq_ignore_ascii_case("CBORE") || keyword.eq_ignore_ascii_case("CSINK") =>
        {
            (
                [*x, *y, *diameter, *depth],
                Some((*keyword, *first, *second)),
                None,
            )
        }
        [x, y, diameter, depth, keyword, nominal] if keyword.eq_ignore_ascii_case("THREAD") => {
            ([*x, *y, *diameter, *depth], None, Some(*nominal))
        }
        [x, y, diameter, depth, keyword, first, second, thread_keyword, nominal]
            if (keyword.eq_ignore_ascii_case("CBORE") || keyword.eq_ignore_ascii_case("CSINK"))
                && thread_keyword.eq_ignore_ascii_case("THREAD") =>
        {
            (
                [*x, *y, *diameter, *depth],
                Some((*keyword, *first, *second)),
                Some(*nominal),
            )
        }
        _ => return Err(invalid_payload(argument, EXPLICIT_FORM)),
    };
    let [x, y, diameter, depth] = base;
    let x = parse_signed_decimal(x)
        .ok_or_else(|| format!("hole.coordinate: x is not a finite number: {x}"))?;
    let y = parse_signed_decimal(y)
        .ok_or_else(|| format!("hole.coordinate: y is not a finite number: {y}"))?;
    let (diameter, depth, counterbore, countersink, thread_nominal, thread_standard) =
        parse_values(argument, diameter, depth, extra, thread, HoleForm::Explicit)?;
    Ok(HoleInput {
        x,
        y,
        diameter,
        depth,
        counterbore,
        countersink,
        center_from_point: false,
        center_from_face: false,
        thread_nominal,
        thread_standard,
    })
}
