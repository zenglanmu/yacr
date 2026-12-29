
/// The typed `PUBLISH` arguments: the PDF subset or the current-drawing DSD
/// subset.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PublishArguments {
    /// `PUBLISH PDF <path.pdf> [layout...]`.
    Pdf {
        /// The destination path as typed (quotes removed by the tokenizer).
        path: String,
        /// The selected layout names in publishing order; empty = every
        /// non-empty paper layout in database order.
        layouts: Vec<String>,
    },
    /// `PUBLISH DSD <path.dsd> PDF <path.pdf>` (current drawing only).
    Dsd {
        /// The DSD sheet-list path as typed.
        sheet_list: String,
        /// The PDF destination path as typed.
        pdf_path: String,
    },
}

/// Parse the typed `PUBLISH PDF <path.pdf> [layout...]` form.
///
/// The argument is tokenized quote-aware: a double-quoted token may contain
/// spaces (paths and layout names), and every other token ends at whitespace.
/// Any batch-publish form outside the PDF subset is refused with its own
/// stable code rather than being coerced into a PDF publish.
pub fn parse_publish_argument(argument: &str) -> Result<PublishArguments, String> {
    let trimmed = argument.trim();
    if trimmed.is_empty() {
        return Err(
            "publish.format: PUBLISH needs `PDF <path.pdf> [layout...]`; nothing was written"
                .into(),
        );
    }
    let tokens = crate::session::commands::split_quoted_tokens(trimmed).ok_or_else(|| {
        "publish.grammar: unterminated quote in the PUBLISH argument; nothing was written"
            .to_string()
    })?;
    let Some(format_token) = tokens.first() else {
        return Err(
            "publish.format: PUBLISH needs `PDF <path.pdf> [layout...]`; nothing was written"
                .into(),
        );
    };
    let format_key = format_token.trim().to_ascii_uppercase();
    if format_key == "DSD" {
        return parse_dsd_publish_argument(&tokens);
    }
    if let Some(reason) = unsupported_publish_form(&format_key) {
        return Err(reason);
    }
    if format_key != "PDF" {
        return Err(format!(
            "publish.format: `{}` is not supported; PUBLISH publishes PDF only \
             (`PUBLISH PDF <path.pdf> [layout...]`); nothing was written",
            format_token.trim()
        ));
    }
    // A leading `-...` option before the path that names another batch form
    // (`-BACKGROUND`, `-LOG`, `-PLOTTER`, ...) keeps that form's own refusal;
    // a plain keyword there that is not a `.pdf` path (`PUBLISH PDF DWF`) also
    // names that form instead of being reported as a broken path.
    let option_reason = tokens.get(1).and_then(|token| {
        if token.starts_with('-') || super::exportpdf::parse_exportpdf_argument(token).is_none() {
            unsupported_publish_form(token)
        } else {
            None
        }
    });
    if let Some(reason) = option_reason {
        return Err(reason);
    }
    let Some(path_token) = tokens.get(1) else {
        return Err(
            "publish.path: PUBLISH PDF needs one destination path ending in `.pdf` \
             (`PUBLISH PDF <path.pdf> [layout...]`); nothing was written"
                .into(),
        );
    };
    let Some(path) = super::exportpdf::parse_exportpdf_argument(path_token) else {
        return Err(format!(
            "publish.path: `{}` is not a destination path ending in `.pdf`; nothing was written",
            path_token.trim()
        ));
    };
    let mut layouts = Vec::new();
    for token in &tokens[2..] {
        if token.is_empty() {
            return Err(
                "publish.empty_layout_name: an empty layout name cannot be published; nothing \
                 was written"
                    .into(),
            );
        }
        if token.starts_with('-') && token.len() > 1 {
            let reason = unsupported_publish_form(token).unwrap_or_else(|| {
                format!(
                    "publish.option.unsupported: `{token}` is not a supported publish option; \
                     only `PUBLISH PDF <path.pdf> [layout...]` is modeled; nothing was written"
                )
            });
            return Err(reason);
        }
        layouts.push(token.clone());
    }
    Ok(PublishArguments::Pdf { path, layouts })
}

/// The stable refusal for a DSD sheet-list path that cannot be used.
fn parse_dsd_path_argument(token: &str) -> Result<String, String> {
    let trimmed = token.trim();
    if trimmed.is_empty() {
        return Err(
            "publish.dsd.path: an empty sheet-list path cannot be used; nothing was written".into(),
        );
    }
    if trimmed.chars().any(char::is_control) {
        return Err(format!(
            "publish.dsd.path: `{trimmed}` contains a control character; nothing was written"
        ));
    }
    let name = trimmed.rsplit(['/', '\\']).next().unwrap_or(trimmed);
    let lower = name.to_ascii_lowercase();
    if lower.ends_with(".bp3") {
        return Err(
            "publish.bp3.unsupported: BP3 batch plot files are not modeled; use `PUBLISH DSD \
             <path.dsd> PDF <path.pdf>`; nothing was written"
                .into(),
        );
    }
    if !lower.ends_with(".dsd") {
        return Err(format!(
            "publish.dsd.path: `{trimmed}` is not a destination ending in `.dsd`; nothing was \
             written"
        ));
    }
    Ok(trimmed.to_string())
}

/// Parse `PUBLISH DSD <path.dsd> PDF <path.pdf>`: exactly two paths and the
/// `PDF` keyword, quote-aware (the tokens already come from the shared
/// tokenizer). No other output form or option is accepted.
fn parse_dsd_publish_argument(tokens: &[String]) -> Result<PublishArguments, String> {
    const FORM: &str = "PUBLISH DSD <path.dsd> PDF <path.pdf>";
    let grammar =
        |detail: &str| format!("publish.dsd.grammar: `{FORM}` {detail}; nothing was written");
    let Some(dsd_token) = tokens.get(1) else {
        return Err(grammar("needs a .dsd sheet-list path"));
    };
    let sheet_list = parse_dsd_path_argument(dsd_token)?;
    let Some(keyword) = tokens.get(2) else {
        return Err(grammar("needs `PDF <path.pdf>` after the sheet-list path"));
    };
    if !keyword.trim().eq_ignore_ascii_case("PDF") {
        if let Some(reason) = unsupported_publish_form(keyword) {
            return Err(reason);
        }
        return Err(grammar(
            "the only supported output form is `PDF <path.pdf>`",
        ));
    }
    let Some(pdf_token) = tokens.get(3) else {
        return Err(grammar("needs a destination path ending in `.pdf`"));
    };
    let Some(pdf_path) = super::exportpdf::parse_exportpdf_argument(pdf_token) else {
        return Err(format!(
            "publish.path: `{}` is not a destination path ending in `.pdf`; nothing was written",
            pdf_token.trim()
        ));
    };
    if let Some(extra) = tokens.get(4) {
        if extra.is_empty() {
            return Err(grammar("an empty token is not supported"));
        }
        if extra.starts_with('-') && extra.len() > 1 {
            let reason = unsupported_publish_form(extra).unwrap_or_else(|| {
                format!(
                    "publish.option.unsupported: `{extra}` is not a supported publish option; \
                     only `{FORM}` is modeled; nothing was written"
                )
            });
            return Err(reason);
        }
        return Err(grammar(&format!("unexpected extra token `{extra}`")));
    }
    Ok(PublishArguments::Dsd {
        sheet_list,
        pdf_path,
    })
}

/// The stable refusal for a batch-publish form outside the PDF subset, if the
/// token names one. Accepts the leading `-` of a command-line option.
fn unsupported_publish_form(token: &str) -> Option<String> {
    let key = token.trim_start_matches('-').trim().to_ascii_uppercase();
    let reason = match key.as_str() {
        "DSD" => {
            "publish.dsd.unsupported: a DSD sheet list needs the typed form \
             `PUBLISH DSD <path.dsd> PDF <path.pdf>` (current drawing only); nothing was written"
        }
        "BP3" => {
            "publish.bp3.unsupported: BP3 batch plot files are not modeled; use \
             `PUBLISH PDF <path.pdf> [layout...]`; nothing was written"
        }
        "DWF" | "DWFX" => {
            "publish.dwf.unsupported: DWF/DWFx publishing is not modeled; this build publishes \
             PDF only (`PUBLISH PDF <path.pdf> [layout...]`); nothing was written"
        }
        "MULTIDOC" | "MULTI" | "MULTIDOCUMENT" | "MULTI-DOC" => {
            "publish.multidoc.unsupported: multi-document publishing is not modeled; one \
             drawing can be published to PDF; nothing was written"
        }
        "BACKGROUND" | "BG" => {
            "publish.background.unsupported: background publishing is not modeled; PUBLISH PDF \
             renders on the session thread; nothing was written"
        }
        "LOG" | "LOGFILE" => {
            "publish.log.unsupported: publish log files are not modeled; nothing was written"
        }
        "PLOTTER" | "PLOTTERMANAGER" => {
            "publish.plotter.unsupported: plotter/device publish is not modeled; PUBLISH PDF \
             uses the stored layout page setups; nothing was written"
        }
        _ => return None,
    };
    Some(reason.to_string())
}

/// The stable refusal for an empty/unknown/ambiguous layout argument.
fn model_reason(name: &str) -> String {
    format!(
        "publish.model_space: `{name}` is the reserved model row (layout id 0); model space is \
         not a PDF page; nothing was written"
    )
}

/// Resolve the typed layout names to authoritative layout ids, in argument
/// order, refusing unknown, ambiguous, duplicate, model-row and empty layouts.
fn resolve_selected_layouts(
    drawing: &cad_db::DrawingDatabase,
    names: &[String],
) -> Result<Vec<LayoutId>, String> {
    let layouts: Vec<&cad_db::Layout> = drawing.layouts().collect();
    let mut selected: Vec<LayoutId> = Vec::with_capacity(names.len());
    for name in names {
        if name.is_empty() {
            return Err(
                "publish.empty_layout_name: an empty layout name cannot be published; nothing \
                 was written"
                    .into(),
            );
        }
        if name.eq_ignore_ascii_case("MODEL") {
            return Err(model_reason(name));
        }
        // Exact spelling wins; otherwise a single case-insensitive match is
        // accepted. Two case-insensitive matches are an explicit refusal rather
        // than a first-match guess.
        let id = match layouts.iter().find(|layout| layout.name == *name) {
            Some(layout) if layout.id == LayoutId(0) => return Err(model_reason(name)),
            Some(layout) => layout.id,
            None => {
                let matches: Vec<&&cad_db::Layout> = layouts
                    .iter()
                    .filter(|layout| layout.name.eq_ignore_ascii_case(name))
                    .collect();
                match matches.as_slice() {
                    [] => {
                        return Err(format!(
                            "publish.unknown_layout: this drawing has no layout named `{name}`; \
                             nothing was written"
                        ))
                    }
                    [layout] => {
                        if layout.id == LayoutId(0) {
                            return Err(model_reason(name));
                        }
                        layout.id
                    }
                    _ => {
                        return Err(format!(
                            "publish.ambiguous_layout: `{name}` matches more than one layout; \
                             use the exact spelling; nothing was written"
                        ))
                    }
                }
            }
        };
        if selected.contains(&id) {
            return Err(format!(
                "publish.duplicate_layout: `{name}` names a layout that is already selected; \
                 each layout can appear once; nothing was written"
            ));
        }
        let layout = layouts
            .iter()
            .find(|layout| layout.id == id)
            .expect("the resolved layout id came from this drawing's layout table");
        let empty = drawing.layout_entities(id).is_empty() && layout.viewports.is_empty();
        if empty {
            return Err(format!(
                "publish.empty_layout: layout `{}` has no paper entity and no viewport, so it \
                 has no page to publish; nothing was written",
                layout.name
            ));
        }
        selected.push(id);
    }
    Ok(selected)
}
