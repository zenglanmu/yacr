/// Split the optional `VPLAYER` viewport index off the layer tokens.
///
/// Two unambiguous spellings are accepted, and nothing else:
///
/// * a trailing `[n]` token — **always** the viewport index, so a layer whose
///   name is a number stays addressable (`FREEZE WALLS [2]`);
/// * a trailing bare whole number that resolves to **no** layer — the
///   convenience form (`FREEZE WALLS 2`). Because layer names are resolved
///   first, `FREEZE 2` freezes the layer named "2" and never viewport 2.
pub(crate) fn split_viewport_index<'a>(
    drawing: &DrawingDatabase,
    rest: &'a [String],
) -> CadResult<(&'a [String], Option<usize>)> {
    let Some((last, head)) = rest.split_last() else {
        return Ok((rest, None));
    };
    let trimmed = last.trim();
    if let Some(inner) = trimmed
        .strip_prefix('[')
        .and_then(|value| value.strip_suffix(']'))
    {
        if head.is_empty() {
            return Err(CadError::InvalidInput(
                "vplayer.invalid_argument: the viewport index needs at least one layer name \
                 before it"
                    .into(),
            ));
        }
        let index = inner.trim().parse::<usize>().map_err(|_| {
            CadError::InvalidInput(format!(
                "vplayer.invalid_viewport: {:?} is not a viewport index",
                inner.trim()
            ))
        })?;
        return Ok((head, Some(index)));
    }
    if head.is_empty() || name_is_a_layer(drawing, trimmed) {
        return Ok((rest, None));
    }
    match trimmed.parse::<usize>() {
        Ok(index) => Ok((head, Some(index))),
        Err(_) => Ok((rest, None)),
    }
}

/// Which viewports `VPLAYER REMOVEOVERRIDES` clears.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum RemoveOverridesTarget {
    /// The active viewport (explicit index, maximized viewport, else 0).
    Current,
    /// Every viewport of the active layout.
    All,
    /// One explicit zero-based viewport index.
    Index(usize),
}

/// Parse the `REMOVEOVERRIDES` target tokens.
///
/// No token targets the active viewport, `ALL` targets every viewport of the
/// active layout, and one whole number (bare or bracketed) targets that
/// zero-based viewport index. Unlike `FREEZE`/`THAW`/`RESET`, a numeric token
/// is always an index here because no layer name is accepted.
fn parse_remove_overrides_target(tokens: &[String]) -> CadResult<RemoveOverridesTarget> {
    match tokens {
        [] => Ok(RemoveOverridesTarget::Current),
        [token] => {
            let trimmed = token.trim();
            if trimmed.eq_ignore_ascii_case("ALL") {
                return Ok(RemoveOverridesTarget::All);
            }
            let inner = trimmed
                .strip_prefix('[')
                .and_then(|value| value.strip_suffix(']'))
                .map(str::trim)
                .unwrap_or(trimmed);
            let index = inner.parse::<usize>().map_err(|_| {
                CadError::InvalidInput(format!(
                    "vplayer.invalid_argument: VPLAYER REMOVEOVERRIDES accepts no argument (the \
                     active viewport), `ALL` (every viewport of the active layout) or one \
                     zero-based viewport index; nothing was changed: {:?}",
                    trimmed
                ))
            })?;
            Ok(RemoveOverridesTarget::Index(index))
        }
        _ => Err(CadError::InvalidInput(
            "vplayer.invalid_argument: VPLAYER REMOVEOVERRIDES accepts no argument (the active \
             viewport), `ALL` (every viewport of the active layout) or one zero-based viewport \
             index; nothing was changed"
                .into(),
        )),
    }
}
