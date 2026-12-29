
/// Parse the argument of a `LAYERSTATE` selector:
/// `SAVE <name>`, `RESTORE <name>`, `RESTORE "<name>" MASK <mask>`, `LIST`,
/// `DELETE <name>`, `EXPORT <name> <path.las>`, `IMPORT <path.las> [REPLACE]`,
/// `UPDATE <name> [DESCRIPTION <text>] [MASK <mask>]` or
/// `RENAME <old> <new>`.
///
/// The keyword is case-insensitive; the name is the trimmed remainder (it may
/// contain spaces) and must be non-empty. `LIST` takes no name; a name supplied
/// after `LIST`, a missing name after the other three keywords, and any other
/// keyword are refused with `None`, which the caller turns into
/// [`invalid_layerstate_argument_reason`]. A quoted `SAVE`/`UPDATE` remainder
/// may carry optional `DESCRIPTION "<text>"` and `MASK <i32>` pairs; a
/// quoted `RESTORE` remainder may carry only `MASK <i32>` (a description is
/// refused because restore does not write metadata). A description is carried
/// verbatim (including an explicit empty `""`). `EXPORT`,
/// `IMPORT` and `RENAME` split their remainder with [`split_quoted_tokens`]
/// because they carry two arguments (quote a name or path that contains
/// spaces); `IMPORT` accepts one optional case-insensitive `REPLACE`. Nothing
/// is defaulted.
pub fn parse_layerstate_argument(argument: &str) -> Option<LayerStateOption> {
    let text = argument.trim();
    let (keyword, rest) = match text.find([' ', '\t']) {
        Some(index) => (&text[..index], text[index..].trim()),
        None => (text, ""),
    };
    match keyword.to_ascii_uppercase().as_str() {
        "LIST" if rest.is_empty() => Some(LayerStateOption::List),
        "SAVE" if !rest.is_empty() => {
            if rest.starts_with('"') {
                let (name, description, restore_mask) = parse_quoted_state_metadata(rest)?;
                if description.is_none() && restore_mask.is_none() {
                    Some(LayerStateOption::Save(name))
                } else {
                    Some(LayerStateOption::SaveWithMetadata {
                        name,
                        description,
                        restore_mask,
                    })
                }
            } else {
                Some(LayerStateOption::Save(rest.to_string()))
            }
        }
        "UPDATE" if !rest.is_empty() => {
            if rest.starts_with('"') {
                let (name, description, restore_mask) = parse_quoted_state_metadata(rest)?;
                Some(LayerStateOption::Update {
                    name,
                    description,
                    restore_mask,
                })
            } else {
                Some(LayerStateOption::Update {
                    name: rest.to_string(),
                    description: None,
                    restore_mask: None,
                })
            }
        }
        "RENAME" => {
            let tokens = split_quoted_tokens(rest)?;
            match tokens.as_slice() {
                [old, new] if !old.is_empty() && !new.is_empty() => {
                    Some(LayerStateOption::Rename {
                        old: old.clone(),
                        new: new.clone(),
                    })
                }
                _ => None,
            }
        }
        "RESTORE" if !rest.is_empty() => {
            if rest.starts_with('"') {
                let (name, description, restore_mask) = parse_quoted_state_metadata(rest)?;
                if description.is_some() {
                    return None;
                }
                match restore_mask {
                    Some(restore_mask) => {
                        Some(LayerStateOption::RestoreWithMask { name, restore_mask })
                    }
                    None => Some(LayerStateOption::Restore(name)),
                }
            } else {
                Some(LayerStateOption::Restore(rest.to_string()))
            }
        }
        "DELETE" if !rest.is_empty() => Some(LayerStateOption::Delete(rest.to_string())),
        "EXPORT" => {
            let tokens = split_quoted_tokens(rest)?;
            match tokens.as_slice() {
                [name, path] if !name.is_empty() && !path.is_empty() => {
                    Some(LayerStateOption::Export {
                        name: name.clone(),
                        path: path.clone(),
                    })
                }
                _ => None,
            }
        }
        "IMPORT" => {
            let tokens = split_quoted_tokens(rest)?;
            match tokens.as_slice() {
                [path] if !path.is_empty() => Some(LayerStateOption::Import {
                    path: path.clone(),
                    replace: false,
                }),
                [path, flag] if !path.is_empty() && flag.eq_ignore_ascii_case("REPLACE") => {
                    Some(LayerStateOption::Import {
                        path: path.clone(),
                        replace: true,
                    })
                }
                _ => None,
            }
        }
        _ => None,
    }
}
/// Parse the argument of a `LAYERSTATESAVE` selector:
/// `?` (list every saved name) or `<name>` (save the current layers under it).
///
/// The name is the whole trimmed remainder, exactly like
/// [`parse_layerstate_argument`]'s `SAVE <name>` (so it may contain spaces); an
/// empty name cannot reach this parser — the session's argument splitter refuses
/// a blank argument and keeps the bare selector, whose report is
/// `layerstatesave.needs_name`. `?` with trailing text is outside the grammar and
/// is refused, never treated as a name.
pub fn parse_layerstatesave_argument(argument: &str) -> Option<LayerStateOption> {
    let text = argument.trim();
    if text == "?" {
        return Some(LayerStateOption::List);
    }
    if text.starts_with('?') {
        return None;
    }
    (!text.is_empty()).then(|| LayerStateOption::Save(text.to_string()))
}
/// Parse the argument of a `LAYWALK` selector: comma-separated layer names.
///
/// Surrounding whitespace is trimmed from every name; an empty list, an empty
/// entry (`WALLS,,DIMS`), a bare comma and a blank argument are refused with
/// `None` ([`invalid_laywalk_argument_reason`]). Duplicates are allowed — the
/// command dedupes by resolved layer id. Nothing is resolved here: the names are
/// matched against the authoritative drawing by the application.
pub fn parse_laywalk_argument(argument: &str) -> Option<Vec<String>> {
    let mut names = Vec::new();
    for part in argument.split(',') {
        let name = part.trim();
        if name.is_empty() {
            return None;
        }
        names.push(name.to_string());
    }
    (!names.is_empty()).then_some(names)
}
/// Parse the argument of a `LTSCALE` selector: one positive finite decimal.
///
/// The numeric shape is [`parse_snap_unit_argument`]'s (unsigned plain decimal):
/// signs, exponents, zero, `NaN`/`inf` and embedded spaces are refused with
/// `None` ([`invalid_ltscale_argument_reason`]). The database repeats the
/// positivity/finiteness check, so a value cannot slip past a second caller.
pub fn parse_ltscale_argument(argument: &str) -> Option<f64> {
    parse_positive_decimal(argument.trim())
}
/// Parse the argument of a `LAYERPMODE` selector: `ON` or `OFF`.
///
/// Case-insensitive, surrounding whitespace ignored. Nothing else is admitted;
/// the caller turns `None` into [`invalid_layerpmode_argument_reason`]. The bare
/// selector is admitted separately and reports the current setting.
pub fn parse_layerpmode_argument(argument: &str) -> Option<bool> {
    let key = argument.trim();
    if key.eq_ignore_ascii_case("ON") {
        return Some(true);
    }
    if key.eq_ignore_ascii_case("OFF") {
        return Some(false);
    }
    None
}
/// The stable rejection reason for a `ZOOM` argument outside the grammar.
///
/// One wording for one fact: the typed line is echoed verbatim and the accepted
/// grammar is spelled out, so a refusal is never a silent ignore or a clamp.
pub fn invalid_zoom_argument_reason(text: &str) -> String {
    format!(
        "unsupported CAD command: {} (ZOOM needs a positive factor, ALL, EXTENTS, WINDOW, \
         PREVIOUS, OBJECT, nX or nXP; ZOOM DYNAMIC is not implemented)",
        text.trim()
    )
}
/// The stable rejection reason for a `PEDIT` argument outside the legacy subset.
///
/// The typed line is echoed and the two grammars are named: the legacy
/// `CLOSE`/`OPEN`/`REVERSE` subset (which keeps `PeditOption`) and the full
/// option line (`PeditEdit`), so a typo is refused by name and nobody reads the
/// legacy subset as the whole surface.
pub fn invalid_pedit_argument_reason(text: &str) -> String {
    format!(
        "unsupported CAD command: {} (the legacy PEDIT subset is CLOSE, OPEN or REVERSE, or C, \
         O, R; the full option line is JOIN, WIDTH <w>, EDIT, FIT, SPLINE [0-99], DECURVE, \
         LTYPE [GEN|ON|OFF] and UNDO, optionally prefixed by CONVERT Y|N)",
        text.trim()
    )
}
/// The stable rejection reason for a `SNAPUNIT` argument outside the grammar.
///
/// Same shape as [`invalid_zoom_argument_reason`]: the typed line is echoed and
/// the accepted grammar (one positive decimal spacing) is named.
pub fn invalid_snap_unit_argument_reason(text: &str) -> String {
    format!(
        "unsupported CAD command: {} (SNAPUNIT needs a positive decimal spacing)",
        text.trim()
    )
}
