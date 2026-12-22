#![allow(unused_imports, unused_macros)]
use super::*;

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

/// Parse one `PAGESETUP <layout> <paper> <width> <height> [<num>:<den>]
/// [0|90|180|270] [AREA <kind>]` argument.
///
/// `<layout>` and `<paper>` are names: one token, or a double-quoted name when
/// it contains spaces (a printed paper name such as
/// `"ISO A4 (210.00 x 297.00 MM)"` round-trips through this form). Width and
/// height are millimetres and must be finite and `> 0`. The optional scale is
/// `<num>:<den>` with two finite positive components; omitted means the `1:1`
/// default (`None`). The optional rotation is one of the four typed quarter
/// turns; omitted means [`PlotRotation::None`]. The optional trailing
/// `AREA <kind>` names the plot area (`display`, `extents`, `limits`, `view`,
/// `window` or `layout`, case-insensitive) and must be the last option; a
/// missing/invalid/duplicated `AREA` is the stable `pagesetup.invalid_area`
/// grammar refusal.
pub fn parse_pagesetup_argument(argument: &str) -> Result<LayoutPayload, String> {
    // A **library** operation is spelled as the first word of the same selector,
    // so the named page-setup library needs no second command id:
    //
    //   PAGESETUP APPLY <name> <layout>
    //   PAGESETUP MODIFY <name> <paper> <width> <height> [<num>:<den>] [0|90|180|270]
    //   PAGESETUP SAVE <name> <layout>
    //   PAGESETUP RENAME <old> <new>
    //   PAGESETUP DELETE <name>
    //
    // `APPLY`/`MODIFY`/`SAVE`/`RENAME`/`DELETE` are therefore reserved as an
    // unquoted first word; a layout literally named one of them is addressed as
    // `"SAVE"` (quoted), the same "quote it" boundary the paper-name and
    // layout-name grammar already documents.
    let (verb_text, verb_rest) = split_name(argument);
    if !verb_text.starts_with('"') {
        if let Some(verb) = PAGE_SETUP_LIBRARY_VERBS
            .iter()
            .find(|verb| verb.eq_ignore_ascii_case(verb_text))
        {
            return parse_page_setup_library_argument(verb, verb_rest);
        }
    }
    let (layout_text, rest) = split_name(argument);
    let layout = parse_name(layout_text).ok_or_else(|| {
        invalid(
            "pagesetup",
            "PAGESETUP needs a layout name first (quote a name that contains spaces)",
        )
    })?;
    let (paper_text, rest) = split_name(rest);
    let paper = parse_name(paper_text).ok_or_else(|| {
        invalid(
            "pagesetup",
            "PAGESETUP needs a paper name after the layout (quote a name that contains spaces)",
        )
    })?;
    let tokens: Vec<&str> = rest.split_whitespace().collect();
    if tokens.len() < 2 {
        return Err(invalid(
            "pagesetup",
            "PAGESETUP needs <layout> <paper> <width> <height> [<num>:<den>] [0|90|180|270] \
             [AREA <layout|extents|limits|view|window|display>]",
        ));
    }
    let number = |text: &str| {
        text.parse::<f64>().map_err(|_| {
            invalid(
                "pagesetup",
                "PAGESETUP paper width and height must be finite numbers > 0",
            )
        })
    };
    let width = number(tokens[0])?;
    let height = number(tokens[1])?;
    if !width.is_finite() || !height.is_finite() || width <= 0.0 || height <= 0.0 {
        return Err(invalid(
            "pagesetup",
            "PAGESETUP paper width and height must be finite numbers > 0",
        ));
    }
    let mut scale = None;
    let mut rotation: Option<PlotRotation> = None;
    let mut plot_type: Option<PlotType> = None;
    let mut index = 2;
    while index < tokens.len() {
        let token = tokens[index];
        if token.eq_ignore_ascii_case("AREA") {
            if plot_type.is_some() {
                return Err(
                    "pagesetup.invalid_area: PAGESETUP takes at most one AREA <kind> option".into(),
                );
            }
            let Some(kind) = tokens.get(index + 1) else {
                return Err(
                    "pagesetup.invalid_area: PAGESETUP AREA needs one of layout, extents, \
                     limits, view, window or display"
                        .into(),
                );
            };
            if index + 2 != tokens.len() {
                return Err(
                    "pagesetup.invalid_area: PAGESETUP AREA takes one kind and must be the \
                     last option"
                        .into(),
                );
            }
            plot_type = Some(parse_pagesetup_area(*kind)?);
            index += 2;
            continue;
        }
        if token.contains(':') {
            if scale.is_some() {
                return Err(invalid(
                    "pagesetup",
                    "PAGESETUP takes at most one <num>:<den> scale",
                ));
            }
            scale = Some(parse_pagesetup_scale(token)?);
        } else {
            if rotation.is_some() {
                return Err(invalid(
                    "pagesetup",
                    "PAGESETUP takes at most one rotation (0, 90, 180 or 270)",
                ));
            }
            rotation = Some(parse_pagesetup_rotation(token)?);
        }
        index += 1;
    }
    Ok(LayoutPayload::PageSetup {
        layout,
        paper: PaperSetup {
            name: paper,
            width,
            height,
        },
        scale,
        rotation: rotation.unwrap_or(PlotRotation::None),
        plot_type,
    })
}
/// Parse one `PAGESETUP AREA <kind>` value, case-insensitively.
pub(crate) fn parse_pagesetup_area(text: &str) -> Result<PlotType, String> {
    match text.to_ascii_lowercase().as_str() {
        "display" => Ok(PlotType::LastScreenDisplay),
        "extents" => Ok(PlotType::Extents),
        "limits" => Ok(PlotType::Limits),
        "view" => Ok(PlotType::View),
        "window" => Ok(PlotType::Window),
        "layout" => Ok(PlotType::Layout),
        _ => Err(format!(
            "pagesetup.invalid_area: {:?} is not a PAGESETUP plot area; expected layout, \
             extents, limits, view, window or display",
            text
        )),
    }
}
/// Parse the optional `PAGESETUP <num>:<den>` scale: two finite positive parts.
pub(crate) fn parse_pagesetup_scale(text: &str) -> Result<(f64, f64), String> {
    let Some((numerator, denominator)) = text.split_once(':') else {
        return Err("pagesetup.invalid_scale: PAGESETUP scale needs <num>:<den>".into());
    };
    let number = |value: &str| {
        value.parse::<f64>().map_err(|_| {
            "pagesetup.invalid_scale: PAGESETUP scale needs two finite numbers > 0".to_string()
        })
    };
    let numerator = number(numerator)?;
    let denominator = number(denominator)?;
    if !numerator.is_finite() || !denominator.is_finite() || numerator <= 0.0 || denominator <= 0.0
    {
        return Err("pagesetup.invalid_scale: PAGESETUP scale needs two finite numbers > 0".into());
    }
    Ok((numerator, denominator))
}
/// Parse the optional `PAGESETUP` rotation: exactly `0`, `90`, `180` or `270`.
pub(crate) fn parse_pagesetup_rotation(text: &str) -> Result<PlotRotation, String> {
    match text {
        "0" => Ok(PlotRotation::None),
        "90" => Ok(PlotRotation::Degrees90),
        "180" => Ok(PlotRotation::Degrees180),
        "270" => Ok(PlotRotation::Degrees270),
        _ => Err("pagesetup.invalid_rotation: PAGESETUP rotation must be 0, 90, 180 or 270".into()),
    }
}
/// `PSETUPIN`'s cross-drawing grammar summary (also mirrored by the frontend).
pub(crate) const PSETUPIN_GRAMMAR: &str = "PSETUPIN <source-layout> <target-layout> | \
     PSETUPIN LIST <path> | PSETUPIN FROM <path> <name>... [REDEFINE]";

/// Split one `PSETUPIN` argument into `(text, quoted)` tokens.
///
/// A double-quoted token may contain spaces and keeps its quoted flag so a
/// quoted `"LIST"`/`"FROM"`/`"REDEFINE"` is a name, never a keyword. Unclosed
/// quotes, empty quoted tokens, quotes inside an unquoted token and control
/// characters are refused.
fn split_psetupin_tokens(text: &str) -> Option<Vec<(String, bool)>> {
    let mut tokens = Vec::new();
    let mut chars = text.trim().chars().peekable();
    while let Some(&first) = chars.peek() {
        if first.is_whitespace() {
            chars.next();
            continue;
        }
        if first == '"' {
            chars.next();
            let mut value = String::new();
            let mut closed = false;
            for ch in chars.by_ref() {
                if ch == '"' {
                    closed = true;
                    break;
                }
                value.push(ch);
            }
            if !closed || value.trim().is_empty() {
                return None;
            }
            if chars.peek().is_some_and(|ch| !ch.is_whitespace()) {
                return None;
            }
            let value = value.trim();
            if value.chars().any(char::is_control) {
                return None;
            }
            tokens.push((value.to_string(), true));
        } else {
            let mut value = String::new();
            while let Some(&ch) = chars.peek() {
                if ch.is_whitespace() {
                    break;
                }
                if ch == '"' {
                    return None;
                }
                value.push(ch);
                chars.next();
            }
            if value.is_empty() || value.chars().any(char::is_control) {
                return None;
            }
            tokens.push((value, false));
        }
    }
    Some(tokens)
}

/// Parse one `PSETUPIN` argument.
///
/// Three exact forms share the selector:
///
/// * `PSETUPIN <source-layout> <target-layout>` — same-drawing copy of a stored
///   layout page setup (the existing compatibility path; two names);
/// * `PSETUPIN LIST <path>` — host-owned read of a source `.ymodel` archive's
///   named page-setup library (no change to the drawing);
/// * `PSETUPIN FROM <path> <name>... [REDEFINE]` — host-owned cross-drawing
///   import of the named page setups (`*` selects every source entry, and
///   `REDEFINE` allows replacing an existing name).
///
/// `LIST`/`FROM`/`REDEFINE` are keywords only when unquoted; a name that
/// literally equals one of them is addressed as `"LIST"` etc. The path and
/// names are double-quoted when they contain spaces.
pub fn parse_psetupin_argument(argument: &str) -> Result<LayoutPayload, String> {
    let Some(tokens) = split_psetupin_tokens(argument) else {
        return Err(invalid("psetupin", PSETUPIN_GRAMMAR));
    };
    let first = tokens
        .first()
        .map(|(text, quoted)| (text.as_str(), *quoted));
    if let Some((word, false)) = first {
        if word.eq_ignore_ascii_case("LIST") {
            let [(_, _), (path, _)] = tokens.as_slice() else {
                return Err(invalid(
                    "psetupin",
                    "PSETUPIN LIST needs one <path> to a .ymodel file",
                ));
            };
            return Ok(LayoutPayload::PageSetupImportList {
                source: path.to_string(),
            });
        }
        if word.eq_ignore_ascii_case("FROM") {
            if tokens.len() < 3 {
                return Err(invalid(
                    "psetupin",
                    "PSETUPIN FROM needs <path> <name>... [REDEFINE]",
                ));
            }
            let source = tokens[1].0.to_string();
            let mut rest = &tokens[2..];
            let mut redefine = false;
            if let Some((last, false)) = rest.last() {
                if last.eq_ignore_ascii_case("REDEFINE") {
                    redefine = true;
                    rest = &rest[..rest.len() - 1];
                }
            }
            if rest.is_empty() {
                return Err(invalid(
                    "psetupin",
                    "PSETUPIN FROM needs <path> <name>... [REDEFINE]",
                ));
            }
            let names = rest.iter().map(|(name, _)| name.to_string()).collect();
            return Ok(LayoutPayload::PageSetupImport {
                source,
                names,
                redefine,
            });
        }
    }
    let [(source, _), (target, _)] = tokens.as_slice() else {
        return Err(invalid("psetupin", PSETUPIN_GRAMMAR));
    };
    Ok(LayoutPayload::PageSetupIn {
        source: source.to_string(),
        target: target.to_string(),
    })
}
/// Parse one `ALIGNSPACE <model_a> <paper_a> <model_b> <paper_b>` argument.
///
/// Eight decimals: the four 2D points [`cad_app::CommandPayload::Points`] carries,
/// in the handler's documented order —
///
/// * `model_a` (x, y) — the model-space point that must land on `paper_a`;
/// * `paper_a` (x, y) — its paper-space position;
/// * `model_b` (x, y) — the second model-space point (fixes the scale);
/// * `paper_b` (x, y) — its paper-space position.
///
/// The first pair places the viewport and the ratio of the two pair distances is
/// the uniform paper-per-model scale. A plan viewport cannot rotate, so a
/// non-parallel pair is not a grammar error: the handler applies the pan+zoom and
/// reports the named `alignspace.rotation_ignored` diagnostic (the rotation has no
/// field to live in). `z` is not part of the grammar — paper alignment is planar.
///
/// Wrong arity, a non-decimal token or a non-finite value is `alignspace.argument`
/// and changes nothing. The semantic refusals (paper space required, degenerate
/// pair, no viewport, Work mode) stay in the handler.
pub fn parse_alignspace_argument(argument: &str) -> Result<Vec<Point3>, String> {
    let tokens: Vec<&str> = argument.split_whitespace().collect();
    let expected = "alignspace.argument: ALIGNSPACE needs eight decimals — \
                    <model_ax> <model_ay> <paper_ax> <paper_ay> <model_bx> <model_by> \
                    <paper_bx> <paper_by> — and nothing was changed";
    let [model_ax, model_ay, paper_ax, paper_ay, model_bx, model_by, paper_bx, paper_by] =
        tokens.as_slice()
    else {
        return Err(expected.to_string());
    };
    let value = |text: &str| {
        text.parse::<f64>()
            .ok()
            .filter(|value| value.is_finite())
            .ok_or_else(|| {
                format!(
                    "alignspace.argument: ALIGNSPACE needs finite decimals, got '{text}'; nothing \
                     was changed"
                )
            })
    };
    let point = |x: &str, y: &str| -> Result<Point3, String> {
        Ok(Point3 {
            x: value(x)?,
            y: value(y)?,
            z: 0.0,
        })
    };
    Ok(vec![
        point(model_ax, model_ay)?,
        point(paper_ax, paper_ay)?,
        point(model_bx, model_by)?,
        point(paper_bx, paper_by)?,
    ])
}
