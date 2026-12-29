
/// `LAYOUT`: list/modify the layout table and switch the active space.
pub const LAYOUT_SELECTOR: &str = "LAYOUT";
/// `LAYOUTMERGE`: merge one layout's entities into another.
pub const LAYOUTMERGE_SELECTOR: &str = "LAYOUTMERGE";
/// `LAYOUTWIZARD`: create a layout with an optional page setup.
pub const LAYOUTWIZARD_SELECTOR: &str = "LAYOUTWIZARD";
/// `PAGESETUP`: write one authored page setup (canonical spelling).
pub const PAGESETUP_SELECTOR: &str = "PAGESETUP";
/// `-PAGESETUP`: the distinct extended selector with the same grammar.
pub const DASH_PAGESETUP_SELECTOR: &str = "-PAGESETUP";
/// `PSETUPIN`: copy a stored page setup between layouts of this drawing.
pub const PSETUPIN_SELECTOR: &str = "PSETUPIN";
/// `-PSETUPIN`: the distinct extended selector with the same grammar.
pub const DASH_PSETUPIN_SELECTOR: &str = "-PSETUPIN";
/// `MVIEW`: create a paper-space viewport or write one viewport row's state.
pub const MVIEW_SELECTOR: &str = "MVIEW";
/// `VPORTS`: create a rectangular viewport grid.
pub const VPORTS_SELECTOR: &str = "VPORTS";
/// `VPCLIP`: set a viewport clip boundary (RECT/POLY/OBJECT; DELETE refuses).
pub const VPCLIP_SELECTOR: &str = "VPCLIP";
/// `VPSCALE`: set the selected viewport's scale.
pub const VPSCALE_SELECTOR: &str = "VPSCALE";
/// `ALIGNSPACE`: the typed two-pair pan+zoom alignment of the first viewport.
pub const ALIGNSPACE_SELECTOR: &str = "ALIGNSPACE";
/// `VPSYNC`: copy one master viewport's alignment to every other viewport.
pub const VPSYNC_SELECTOR: &str = "VPSYNC";
/// `LAYVPI`: freeze layers in every viewport of the active paper layout (per-viewport override).
pub const LAYVPI_SELECTOR: &str = "LAYVPI";
/// Parse one `LAYOUT <option>` argument.
///
/// Grammar: `LIST`, `NEW <name>`, `RENAME <old> <new>`, `DELETE <name>`,
/// `SET <name>` and `COPY <source> <new-name>`. `TEMPLATE` is a **named refusal**
/// (`layout.template_not_implemented`): importing a layout from a DWT/DXF
/// template file needs a cross-drawing template model this build does not have,
/// so the request is refused before anything is created instead of being mapped
/// onto `COPY`.
pub fn parse_layout_argument(argument: &str) -> Result<LayoutPayload, String> {
    let Some((word, rest)) = split_word(argument) else {
        return Err(invalid(
            "layout",
            "LAYOUT needs LIST, NEW, RENAME, DELETE, SET, COPY or TEMPLATE",
        ));
    };
    match word.to_ascii_uppercase().as_str() {
        "LIST" if rest.is_empty() => Ok(LayoutPayload::List),
        "NEW" if !rest.is_empty() => Ok(LayoutPayload::New {
            name: rest.to_string(),
        }),
        "DELETE" if !rest.is_empty() => Ok(LayoutPayload::Delete {
            name: rest.to_string(),
        }),
        "SET" if !rest.is_empty() => Ok(LayoutPayload::Set {
            name: rest.to_string(),
        }),
        "COPY" => {
            let Some((source, name)) = split_word(rest) else {
                return Err(invalid("layout", "LAYOUT COPY needs <source> <new-name>"));
            };
            if source.is_empty() || name.is_empty() {
                return Err(invalid("layout", "LAYOUT COPY needs <source> <new-name>"));
            }
            Ok(LayoutPayload::Copy {
                source: source.to_string(),
                name: name.to_string(),
            })
        }
        "TEMPLATE" => Err(
            "layout.template_not_implemented: LAYOUT TEMPLATE needs a DWT/DXF template file, and \
             this build has no cross-drawing template import; the current drawing was not \
             modified (use LAYOUT COPY <source> <new-name> to duplicate a layout of this drawing)"
                .into(),
        ),
        "RENAME" => {
            let Some((old, new)) = split_word(rest) else {
                return Err(invalid("layout", "LAYOUT RENAME needs <old> <new>"));
            };
            if old.is_empty() || new.is_empty() {
                return Err(invalid("layout", "LAYOUT RENAME needs <old> <new>"));
            }
            Ok(LayoutPayload::Rename {
                old: old.to_string(),
                new: new.to_string(),
            })
        }
        _ => Err(invalid(
            "layout",
            "LAYOUT needs LIST, NEW <name>, RENAME <old> <new>, DELETE <name>, SET <name> or COPY \
             <source> <new-name>; TEMPLATE is NOT IMPLEMENTED",
        )),
    }
}
/// Parse one `LAYOUTMERGE <source> <target>` argument.
pub fn parse_layoutmerge_argument(argument: &str) -> Result<LayoutPayload, String> {
    let Some((source, target)) = split_word(argument) else {
        return Err(invalid(
            "layoutmerge",
            "LAYOUTMERGE needs <source> <target>",
        ));
    };
    if source.is_empty() || target.is_empty() {
        return Err(invalid(
            "layoutmerge",
            "LAYOUTMERGE needs <source> <target>",
        ));
    }
    Ok(LayoutPayload::Merge {
        source: source.to_string(),
        target: target.to_string(),
    })
}
/// Parse one `LAYOUTWIZARD` argument.
///
/// Grammar:
///
/// ```text
/// LAYOUTWIZARD <name> [<paper> <width> <height>] [ARRANGE <arrangement>]
///              [PLOTDEVICE <name>] [PLOTSTYLE <name>] [TITLEBLOCK <name>]
/// ```
///
/// * `<name>` is the first token.
/// * The page setup is **positional** (no key) and comes before any keyed
///   option; it is recognised as three tokens whose first token is not a
///   reserved wizard key. Width and height are millimetres and must be finite
///   and `> 0`.
/// * `ARRANGE` takes one member of the bounded [`WizardArrangement`] set, so an
///   arrangement outside that set is refused **by name**
///   (`layoutwizard.unknown_arrangement`) — there is no default to fall back to.
/// * `PLOTDEVICE`/`PLOTSTYLE`/`TITLEBLOCK` are accepted so the request is
///   recorded instead of silently dropped: no plot device, plot-style table or
///   title block is modelled, and the application reports each one with its own
///   stable code. Their values are single tokens (a device name with a space is
///   not addressable through this grammar — a documented boundary).
/// * Every other key, a repeated key and a key without a value are refused by
///   name (`layoutwizard.unknown_option`, `layoutwizard.duplicate_option`,
///   `layoutwizard.missing_option_value`); nothing is ignored.
pub fn parse_layoutwizard_argument(argument: &str) -> Result<LayoutPayload, String> {
    let tokens: Vec<&str> = argument.split_whitespace().collect();
    let Some(name) = tokens.first() else {
        return Err(invalid("layoutwizard", LAYOUTWIZARD_GRAMMAR));
    };
    let name = (*name).to_string();
    let mut index = 1;
    let mut paper = None;
    // The paper triple carries no key, so it is only consumed when the token
    // that would be its paper name is not a reserved wizard key.
    if tokens.len() >= index + 3 && !is_layoutwizard_key(tokens[index]) {
        let width = tokens[index + 1].parse::<f64>().map_err(|_| {
            invalid(
                "layoutwizard",
                "LAYOUTWIZARD paper width and height must be finite numbers > 0",
            )
        })?;
        let height = tokens[index + 2].parse::<f64>().map_err(|_| {
            invalid(
                "layoutwizard",
                "LAYOUTWIZARD paper width and height must be finite numbers > 0",
            )
        })?;
        if !width.is_finite() || !height.is_finite() || width <= 0.0 || height <= 0.0 {
            return Err(invalid(
                "layoutwizard",
                "LAYOUTWIZARD paper width and height must be finite numbers > 0",
            ));
        }
        paper = Some(PaperSetup {
            name: tokens[index].to_string(),
            width,
            height,
        });
        index += 3;
    }
    let mut arrangement = None;
    let mut unavailable: Vec<UnavailableWizardStep> = Vec::new();
    while index < tokens.len() {
        let key = tokens[index].to_ascii_uppercase();
        let Some(value) = tokens.get(index + 1).copied() else {
            return Err(format!(
                "layoutwizard.missing_option_value: LAYOUTWIZARD {key} needs a value"
            ));
        };
        match key.as_str() {
            "ARRANGE" => {
                if arrangement.is_some() {
                    return Err(
                        "layoutwizard.duplicate_option: LAYOUTWIZARD takes one ARRANGE".into(),
                    );
                }
                // Fail fast on a spelling outside the bounded set; the
                // application resolves the same spelling against the same set
                // again before it writes anything.
                if WizardArrangement::from_name(value).is_none() {
                    return Err(WizardArrangement::unknown_name_refusal(value));
                }
                arrangement = Some(value.to_string());
            }
            "PLOTDEVICE" | "PLOTSTYLE" | "TITLEBLOCK" => {
                if unavailable.iter().any(|step| step.step() == key) {
                    return Err(format!(
                        "layoutwizard.duplicate_option: LAYOUTWIZARD takes one {key}"
                    ));
                }
                unavailable.push(match key.as_str() {
                    "PLOTDEVICE" => UnavailableWizardStep::PlotDevice(value.to_string()),
                    "PLOTSTYLE" => UnavailableWizardStep::PlotStyle(value.to_string()),
                    _ => UnavailableWizardStep::TitleBlock(value.to_string()),
                });
            }
            _ => {
                return Err(format!(
                    "layoutwizard.unknown_option: {:?} is not a LAYOUTWIZARD option; expected \
                     {LAYOUTWIZARD_OPTIONS}, and a page setup is the positional \
                     <paper> <width> <height> triple",
                    tokens[index]
                ))
            }
        }
        index += 2;
    }
    Ok(LayoutPayload::Wizard {
        name,
        paper,
        arrangement,
        unavailable,
    })
}
/// The full `LAYOUTWIZARD` argument grammar, as the refusal sentence spells it.
pub(crate) const LAYOUTWIZARD_GRAMMAR: &str = "<name> [<paper> <width> <height>] \
                                     [ARRANGE <arrangement>] [PLOTDEVICE <name>] \
                                     [PLOTSTYLE <name>] [TITLEBLOCK <name>]";
/// The keyed options of `LAYOUTWIZARD`, for the unknown-option refusal.
pub(crate) const LAYOUTWIZARD_OPTIONS: &str = "ARRANGE, PLOTDEVICE, PLOTSTYLE or TITLEBLOCK";
/// Whether `token` is a reserved `LAYOUTWIZARD` key rather than a paper name.
pub(crate) fn is_layoutwizard_key(token: &str) -> bool {
    matches!(
        token.to_ascii_uppercase().as_str(),
        "ARRANGE" | "PLOTDEVICE" | "PLOTSTYLE" | "TITLEBLOCK"
    )
}
/// The reserved first words of a `PAGESETUP` **named-library** operation.
///
/// They are matched case-insensitively and only when unquoted, so a layout
/// named `SAVE` is still addressable as `"SAVE"`.
pub const PAGE_SETUP_LIBRARY_VERBS: [&str; 5] = ["APPLY", "MODIFY", "SAVE", "RENAME", "DELETE"];

/// Parse one `PAGESETUP APPLY|MODIFY|SAVE|RENAME|DELETE` argument (the named library).
///
/// `SAVE <name> <layout>` captures that layout's effective page setup under
/// `name`; `RENAME <old> <new>` renames one entry in place; `DELETE <name>`
/// removes one entry; `APPLY <name> <layout>` copies the named entry (including
/// its captured device/style) onto the layout and records the binding;
/// `MODIFY <name> <paper> <width> <height> [<num>:<den>] [0|90|180|270]`
/// updates the named entry and propagates it to every bound layout. Every name
/// may be quoted when it contains spaces. A missing, extra or unclosed name is
/// refused with the verb's own grammar line, never coerced into the layout
/// form.
fn parse_page_setup_library_argument(verb: &str, argument: &str) -> Result<LayoutPayload, String> {
    let two = |text: &str, grammar: &'static str| -> Result<(String, String), String> {
        let (first_text, rest) = split_name(text);
        let first = parse_name(first_text).ok_or_else(|| invalid("pagesetup", grammar))?;
        let (second_text, tail) = split_name(rest);
        if !tail.is_empty() {
            return Err(invalid("pagesetup", grammar));
        }
        let second = parse_name(second_text).ok_or_else(|| invalid("pagesetup", grammar))?;
        Ok((first, second))
    };
    match verb {
        "APPLY" => {
            let (name, layout) = two(
                argument,
                "PAGESETUP APPLY needs <name> <layout> (quote a name that contains spaces)",
            )?;
            Ok(LayoutPayload::PageSetupApply { name, layout })
        }
        "MODIFY" => {
            let grammar = "PAGESETUP MODIFY needs <name> <paper> <width> <height> \
                           [<num>:<den>] [0|90|180|270] (quote a name that contains spaces)";
            let (name_text, rest) = split_name(argument);
            let name = parse_name(name_text).ok_or_else(|| invalid("pagesetup", grammar))?;
            let (paper_text, rest) = split_name(rest);
            let paper = parse_name(paper_text).ok_or_else(|| invalid("pagesetup", grammar))?;
            let tokens: Vec<&str> = rest.split_whitespace().collect();
            if !(2..=4).contains(&tokens.len()) {
                return Err(invalid("pagesetup", grammar));
            }
            let number = |text: &str| {
                text.parse::<f64>().map_err(|_| {
                    invalid(
                        "pagesetup",
                        "PAGESETUP MODIFY paper width and height must be finite numbers > 0",
                    )
                })
            };
            let width = number(tokens[0])?;
            let height = number(tokens[1])?;
            if !width.is_finite() || !height.is_finite() || width <= 0.0 || height <= 0.0 {
                return Err(invalid(
                    "pagesetup",
                    "PAGESETUP MODIFY paper width and height must be finite numbers > 0",
                ));
            }
            let mut scale = None;
            let mut rotation: Option<PlotRotation> = None;
            for token in &tokens[2..] {
                if token.contains(':') {
                    if scale.is_some() {
                        return Err(invalid(
                            "pagesetup",
                            "PAGESETUP MODIFY takes at most one <num>:<den> scale",
                        ));
                    }
                    scale = Some(parse_pagesetup_scale(token)?);
                } else {
                    if rotation.is_some() {
                        return Err(invalid(
                            "pagesetup",
                            "PAGESETUP MODIFY takes at most one rotation (0, 90, 180 or 270)",
                        ));
                    }
                    rotation = Some(parse_pagesetup_rotation(token)?);
                }
            }
            Ok(LayoutPayload::PageSetupModify {
                name,
                paper: PaperSetup {
                    name: paper,
                    width,
                    height,
                },
                scale,
                rotation: rotation.unwrap_or(PlotRotation::None),
            })
        }
        "SAVE" => {
            let (name, layout) = two(
                argument,
                "PAGESETUP SAVE needs <name> <layout> (quote a name that contains spaces)",
            )?;
            Ok(LayoutPayload::PageSetupSave { name, layout })
        }
        "RENAME" => {
            let (old, new) = two(
                argument,
                "PAGESETUP RENAME needs <old-name> <new-name> (quote a name that contains \
                 spaces)",
            )?;
            Ok(LayoutPayload::PageSetupRename { old, new })
        }
        _ => {
            let name = parse_name(argument).ok_or_else(|| {
                invalid(
                    "pagesetup",
                    "PAGESETUP DELETE needs one <name> (quote a name that contains spaces)",
                )
            })?;
            Ok(LayoutPayload::PageSetupDelete { name })
        }
    }
}

/// Split one `<name>` from the rest of the line.
///
/// A double-quoted name may contain spaces (`"ISO A3 (420.00 x 297.00 MM)"`);
/// an unquoted name is one whitespace-delimited token. This is the same
/// convention the drawing's other name arguments already use
/// (`annot_arguments::split_name`, `material_grammar::split_name`).
fn split_name(text: &str) -> (&str, &str) {
    if let Some(rest) = text.strip_prefix('"') {
        if let Some(end) = rest.find('"') {
            let quoted_len = end + 2;
            return (&text[..quoted_len], text[quoted_len..].trim_start());
        }
    }
    match text.find(char::is_whitespace) {
        Some(index) => (&text[..index], text[index..].trim_start()),
        None => (text, ""),
    }
}

/// The name inside one `<name>` token, or `None` when it is empty or malformed.
///
/// A quoted name must be closed, non-empty and the whole token; an unquoted
/// name must be a single token. A double quote inside a name is therefore not
/// representable — the caller reports that instead of writing an ambiguous line.
fn parse_name(text: &str) -> Option<String> {
    let text = text.trim();
    if let Some(rest) = text.strip_prefix('"') {
        let end = rest.find('"')?;
        let name = rest[..end].trim();
        return (!name.is_empty() && rest[end + 1..].trim().is_empty()).then(|| name.to_string());
    }
    (!text.is_empty() && !text.chars().any(char::is_whitespace)).then(|| text.to_string())
}
