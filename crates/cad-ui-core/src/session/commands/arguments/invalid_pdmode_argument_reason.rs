#![allow(unused_imports, unused_macros)]
use super::*;

/// The stable rejection reason for a `PDMODE` argument outside the grammar.
///
/// The typed line is echoed and the accepted grammar is named, so a fractional
/// (`PDMODE 3.5`) or out-of-`i16` (`PDMODE 40000`) value is refused **by name**
/// instead of being rounded, truncated or clamped into a different marker.
pub fn invalid_pdmode_argument_reason(text: &str) -> String {
    format!(
        "unsupported CAD command: {} (PDMODE needs one whole number in the i16 range, e.g. \
         `PDMODE 3`)",
        text.trim()
    )
}
/// The stable rejection reason for a `PDSIZE` argument outside the grammar.
///
/// The typed line is echoed and the accepted grammar (one finite decimal size,
/// sign and zero allowed) is named.
pub fn invalid_pdsize_argument_reason(text: &str) -> String {
    format!(
        "unsupported CAD command: {} (PDSIZE needs one finite decimal size, e.g. `PDSIZE 2.5`)",
        text.trim()
    )
}
/// The stable rejection reason for a `LAYERSTATE` argument outside the grammar.
pub fn invalid_layerstate_argument_reason(text: &str) -> String {
    format!(
        "unsupported CAD command: {} (LAYERSTATE needs SAVE <name>, RESTORE <name>, \
         RESTORE \"<name>\" MASK <mask>, LIST, DELETE <name>, EXPORT <name> <path.las>, \
         IMPORT <path.las> [REPLACE], UPDATE <name> [DESCRIPTION \"<text>\"] [MASK <mask>] or \
         RENAME <old> <new>; quote a name, path or description that contains spaces)",
        text.trim()
    )
}
/// The stable rejection reason for a `LAYERSTATESAVE` argument outside the
/// grammar.
pub fn invalid_layerstatesave_argument_reason(text: &str) -> String {
    format!(
        "unsupported CAD command: {} (LAYERSTATESAVE needs `<name>` to save the current layer \
         state, or `?` to list the saved names)",
        text.trim()
    )
}
/// The stable rejection reason for a `LAYWALK` argument outside the grammar.
pub fn invalid_laywalk_argument_reason(text: &str) -> String {
    format!(
        "unsupported CAD command: {} (LAYWALK needs one or more layer names separated by commas, \
         e.g. `LAYWALK WALLS,DIMS`)",
        text.trim()
    )
}
/// The stable rejection reason for a `LTSCALE` argument outside the grammar.
pub fn invalid_ltscale_argument_reason(text: &str) -> String {
    format!(
        "unsupported CAD command: {} (LTSCALE needs one positive finite decimal, e.g. `LTSCALE \
         2.5`)",
        text.trim()
    )
}
/// The stable rejection reason for a `LAYERPMODE` argument outside the grammar.
pub fn invalid_layerpmode_argument_reason(text: &str) -> String {
    format!(
        "unsupported CAD command: {} (LAYERPMODE needs ON or OFF; a bare LAYERPMODE reports the \
         current setting)",
        text.trim()
    )
}
/// The stable rejection reason for a `VIEW` argument outside the grammar.
pub fn invalid_view_argument_reason(text: &str) -> String {
    format!(
        "unsupported CAD command: {} (VIEW needs SAVE <name>, RESTORE <name>, LIST or DELETE \
         <name>)",
        text.trim()
    )
}
/// The stable rejection reason for a `VIEWGO` argument outside the grammar.
pub fn invalid_viewgo_argument_reason(text: &str) -> String {
    format!(
        "unsupported CAD command: {} (VIEWGO needs one saved view name)",
        text.trim()
    )
}
/// The stable rejection reason for a `VIEWSOURCE` argument outside the grammar.
pub fn invalid_viewsource_argument_reason(text: &str) -> String {
    format!(
        "unsupported CAD command: {} (VIEWSOURCE needs one imported source view id)",
        text.trim()
    )
}
/// The stable rejection reason for a `VIEWRANGE` argument outside the grammar.
pub fn invalid_viewrange_argument_reason(text: &str) -> String {
    format!(
        "unsupported CAD command: {} (VIEWRANGE needs CUT <height> or OFF)",
        text.trim()
    )
}
/// The stable rejection reason for a `VPOINT` argument outside the grammar.
pub fn invalid_vpoint_argument_reason(text: &str) -> String {
    format!(
        "unsupported CAD command: {} (VPOINT needs <x> <y> <z> or TOP, BOTTOM, FRONT, BACK, LEFT, \
         RIGHT)",
        text.trim()
    )
}
/// Whether `text` is a plain positive decimal number (`digits[.digits]`).
///
/// A leading sign is refused here even though
/// [`parse_signed_decimal`] accepts one: `ZOOM`/`SNAPUNIT`/`LTSCALE` have always
/// refused `+5`/`-5` (a spacing/scale is written unsigned), and widening their
/// grammar would change an existing refusal contract.
pub(crate) fn parse_positive_decimal(text: &str) -> Option<f64> {
    if text.starts_with(['+', '-']) {
        return None;
    }
    parse_signed_decimal(text).filter(|value| *value > 0.0)
}
/// Whether `text` is a plain decimal number with an optional sign
/// (`[+-]digits[.digits]`).
///
/// No exponent, no bare `.`/`5.`, no embedded spaces: the same narrow shape
/// `ZOOM`/`SNAPUNIT` accept, widened only by the sign (which `PDSIZE` needs:
/// a negative size is a percentage of the viewport height). A magnitude that
/// overflows to a non-finite `f64` is refused rather than stored.
pub(crate) fn parse_signed_decimal(text: &str) -> Option<f64> {
    let digits = text.strip_prefix(['+', '-']).unwrap_or(text);
    let (whole, fraction) = match digits.split_once('.') {
        Some((whole, fraction)) => (whole, Some(fraction)),
        None => (digits, None),
    };
    let digits_only = |part: &str| !part.is_empty() && part.bytes().all(|b| b.is_ascii_digit());
    if !digits_only(whole) {
        return None;
    }
    if let Some(fraction) = fraction {
        if !digits_only(fraction) {
            return None;
        }
    }
    let value: f64 = text.parse().ok()?;
    value.is_finite().then_some(value)
}

// ---------------------------------------------------------------------------
// The 2026-11-07 utility/named-object batch
// ---------------------------------------------------------------------------
/// `PURGE [LAYER|BLOCK|STYLE|LINETYPE|DIMSTYLE|MLEADERSTYLE|MATERIAL|GROUP]`:
/// remove unused named objects.
pub const PURGE_SELECTOR: &str = "PURGE";
/// `RENAME <kind> <old> <new>`: rename one named object.
pub const RENAME_SELECTOR: &str = "RENAME";
/// `SETVAR <name> [<value>]`: report or write one modelled variable.
pub const SETVAR_SELECTOR: &str = "SETVAR";
/// `SYSVARMONITOR ADD|REMOVE|LIST <name>`: the session watch set.
pub const SYSVARMONITOR_SELECTOR: &str = "SYSVARMONITOR";
/// `JULIAN [<date>]`: the current UTC Julian day, or one typed calendar date.
///
/// The bare selector is the read-only "now" report; the argument form
/// (`YYYY-MM-DD` / `YYYY/MM/DD` with an optional `[T ]HH:MM[:SS]`) is parsed and
/// validated by `cad-app` (the one authority for the date grammar), so the same
/// typed line works on every carrier instead of adding a second parser here.
pub const JULIAN_SELECTOR: &str = "JULIAN";
/// `SCALELISTEDIT [ADD|RENAME|DELETE|?]`: the drawing's annotation-scale table.
pub const SCALELIST_SELECTOR: &str = "SCALELISTEDIT";
/// `-SCALELISTEDIT [ADD|RENAME|DELETE|?]`: the command-line spelling of the
/// same table (`scale_arguments` owns both grammars).
pub const DASH_SCALELIST_SELECTOR: &str = "-SCALELISTEDIT";
/// `MREDO [n]`: apply up to `n` existing redo records.
pub const MREDO_SELECTOR: &str = "MREDO";
/// `MULTIPLE [command]`: arm the session repeat flag.
pub const MULTIPLE_SELECTOR: &str = "MULTIPLE";
/// One parsed `PURGE` argument line: a full kind word and optional object names.
///
/// `PURGE LAYER` (no names) keeps the whole-category form; `PURGE LAYER "My
/// Layer" OTHER` names the exact rows to target. The names are handed to the
/// command layer verbatim (quote-aware tokenisation, empty tokens preserved so
/// the host can refuse them by name); the application resolves them against the
/// drawing's own tables.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PurgeArgument {
    pub target: PurgeTarget,
    pub names: Vec<String>,
}
/// Parse the argument of a `PURGE` selector: `<kind>` or `<kind> <name>...`.
///
/// The kind word is matched case-insensitively; the remaining tokens are
/// quote-aware names. A partial/unknown kind or an unbalanced quote is refused.
pub fn parse_purge_argument(argument: &str) -> Option<PurgeArgument> {
    let tokens = split_quoted_tokens(argument)?;
    let first = tokens.first()?;
    let target = match first.trim().to_ascii_uppercase().as_str() {
        "LAYER" => PurgeTarget::Layer,
        "BLOCK" => PurgeTarget::Block,
        "STYLE" => PurgeTarget::Style,
        "LINETYPE" => PurgeTarget::Linetype,
        "DIMSTYLE" => PurgeTarget::DimStyle,
        "MLEADERSTYLE" => PurgeTarget::MLeaderStyle,
        "MATERIAL" => PurgeTarget::Material,
        "GROUP" => PurgeTarget::Group,
        _ => return None,
    };
    Some(PurgeArgument {
        target,
        names: tokens[1..].to_vec(),
    })
}
/// The stable refusal for a `PURGE` argument outside the kind grammar.
pub fn invalid_purge_argument_reason(text: &str) -> String {
    format!(
        "invalid PURGE argument: '{text}' (expected LAYER, BLOCK, STYLE, LINETYPE, DIMSTYLE, \
         MLEADERSTYLE, MATERIAL or GROUP, optionally followed by quoted object names)"
    )
}
/// Parse the argument of a `RENAME` selector: `<kind> <old> <new>`.
///
/// Exactly three tokens after quote-aware splitting. A name containing
/// whitespace must be double-quoted (`RENAME LAYER "Old Walls" "New Walls"`);
/// an unquoted extra token is refused rather than guessed, because the old/new
/// boundary would be ambiguous.
pub fn parse_rename_argument(argument: &str) -> Option<RenameCommand> {
    let tokens = split_quoted_tokens(argument)?;
    if tokens.len() != 3 {
        return None;
    }
    let kind = match tokens[0].to_ascii_uppercase().as_str() {
        "LAYER" => NamedObjectKind::Layer,
        "BLOCK" => NamedObjectKind::Block,
        "STYLE" => NamedObjectKind::Style,
        "LINETYPE" => NamedObjectKind::Linetype,
        "DIMSTYLE" => NamedObjectKind::DimStyle,
        "MLEADERSTYLE" => NamedObjectKind::MLeaderStyle,
        _ => return None,
    };
    if tokens[1].is_empty() || tokens[2].is_empty() {
        return None;
    }
    Some(RenameCommand {
        kind,
        old: tokens[1].clone(),
        new: tokens[2].clone(),
    })
}
/// The stable refusal for a `RENAME` argument outside its grammar.
pub fn invalid_rename_argument_reason(text: &str) -> String {
    format!(
        "invalid RENAME argument: '{text}' (expected <kind> <old> <new> with LAYER, BLOCK, STYLE, \
         LINETYPE, DIMSTYLE or MLEADERSTYLE; quote names that contain spaces)"
    )
}
/// Parse the argument of a `SETVAR` selector: `<name>` or `<name> <value>`.
///
/// The name is one token; the value is the trimmed remainder (a boolean word or
/// a number, so embedded spaces are refused later by the value grammar). An
/// empty name is refused. The variable-name set and value grammar belong to the
/// caller: this parser only splits the two halves.
pub fn parse_setvar_argument(argument: &str) -> Option<(String, Option<String>)> {
    let text = argument.trim();
    let split = text.find([' ', '\t']);
    let (name, value) = match split {
        Some(index) => (&text[..index], text[index..].trim()),
        None => (text, ""),
    };
    if name.is_empty() {
        return None;
    }
    Some((
        name.to_string(),
        (!value.is_empty()).then(|| value.to_string()),
    ))
}
/// Parse the argument of a `MREDO` selector: one positive integer.
///
/// ASCII digits only; zero, a sign, a fraction, an exponent and anything outside
/// `u32` are refused rather than clamped.
pub fn parse_mredo_argument(argument: &str) -> Option<u32> {
    let text = argument.trim();
    if text.is_empty() || !text.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    text.parse::<u32>().ok().filter(|count| *count > 0)
}
/// The stable refusal for a `MREDO` argument outside its grammar.
pub fn invalid_mredo_argument_reason(text: &str) -> String {
    format!("invalid MREDO argument: '{text}' (expected one positive integer)")
}
/// Parse the argument of a `MULTIPLE` selector: one non-empty command name.
///
/// The name is returned verbatim; the caller resolves it against the command
/// vocabulary so an unknown name is a named refusal, not a stored phantom.
pub fn parse_multiple_argument(argument: &str) -> Option<String> {
    let text = argument.trim();
    (!text.is_empty()).then(|| text.to_string())
}
/// Parse the argument of a `SYSVARMONITOR` selector.
///
/// The grammar is `ADD <name>`, `REMOVE <name>` or `LIST [<name>]`; the bare
/// selector is the `LIST` form and carries no payload, so it never reaches this
/// parser. The name is one non-empty token. The **modelled** name set and every
/// semantic refusal belong to the application, which owns the closed set.
pub fn parse_sysvarmonitor_argument(argument: &str) -> Option<SysVarMonitorAction> {
    let mut parts = argument.split_whitespace();
    let verb = parts.next()?.to_ascii_uppercase();
    let name = parts.next().map(str::to_string);
    if parts.next().is_some() {
        return None;
    }
    match verb.as_str() {
        "ADD" => name.map(SysVarMonitorAction::Add),
        "REMOVE" => name.map(SysVarMonitorAction::Remove),
        "LIST" => Some(SysVarMonitorAction::List(name)),
        _ => None,
    }
}
/// The stable refusal for a `SYSVARMONITOR` argument outside its grammar.
pub fn invalid_sysvarmonitor_argument_reason(text: &str) -> String {
    format!(
        "invalid SYSVARMONITOR argument: '{text}' (expected `ADD <name>`, `REMOVE <name>` or \
         `LIST [<name>]`)"
    )
}
/// The stable refusal for a `MULTIPLE` argument outside its grammar.
pub fn invalid_multiple_argument_reason(text: &str) -> String {
    format!("invalid MULTIPLE argument: '{text}' (expected one command name)")
}
/// AutoCAD's `-LAYER <option> …`: the command-line layer editor's write forms.
///
/// The bare selector and `-LAYER ?` keep the **read-only report** (admitted as
/// the extended `DashLayer` command and Viewer-legal), so `?` never reaches this
/// parser; every write option does.
pub const DASH_LAYER_SELECTOR: &str = "-LAYER";
/// Parse the argument of a `-LAYER` selector: `? [pattern]` (the read-only
/// report, optional AutoCAD name wildcard) or one write option.
///
/// One option per typed line. Keywords are case-insensitive and the documented
/// short aliases are `N` (NEW), `M` (MAKE), `S` (SET), `R` (RENAME), `D`
/// (DELETE), `C` (COLOR), `L` (LTYPE), `LW` (LWEIGHT), `P` (PLOT) plus AutoCAD's
/// `F` (FREEZE), `T` (THAW), `LO` (LOCK) and `U` (UNLOCK). `ON` and `OFF` are
/// the full spellings (AutoCAD's own `-LAYER` prompt words).
///
/// Shape:
///
/// * name lists (`NEW`, `DELETE`, `ON`, `OFF`, `FREEZE`, `THAW`, `LOCK`,
///   `UNLOCK`) are **comma-separated**; each entry is trimmed and must be
///   non-empty. A space is **not** a list separator: a layer name may contain
///   spaces, so `NEW A B` is one layer named `A B`. A layer name may not contain
///   a comma (the database refuses one), which is what makes the list
///   unambiguous;
/// * `MAKE` / `SET` take the trimmed remainder as the name (a single fully
///   quoted token is unquoted);
/// * `RENAME` takes the first token as the old name and the remainder as the
///   new one; either side may be quoted (`RENAME "OLD NAME" "NEW NAME"`);
/// * `COLOR` / `LTYPE` / `LWEIGHT` / `PLOT` take one value token followed by the
///   name list; the value may be quoted (`LTYPE "My Style" WALLS`).
///
/// `COLOR`'s value token is passed through **verbatim**: the command layer
/// rewrites a bare AutoCAD ACI number (`3`) to the layer grammar's `aci:3` form
/// (`cad_app::layer_property::normalize_color_input`) and then parses every colour
/// with that one grammar, which owns the ranges, the `BYLAYER` refusal and the
/// linetype-free `#RRGGBB` / `r,g,b` forms.
///
/// `PLOT` accepts `Y`/`N` (the command-line spelling) and the layer grammar's
/// flag words (`TRUE`/`FALSE`/`1`/`0`, case-insensitive).
///
/// A missing operand, an empty list entry, an unknown keyword, a second
/// whitespace token where one value is expected and everything else return
/// `None`; the caller turns that into
/// [`invalid_dash_layer_argument_reason`]. Nothing is defaulted.
pub fn parse_dash_layer_argument(argument: &str) -> Option<DashLayerOps> {
    let text = argument.trim();
    // `?` is the read-only table report, optionally followed by one layer-name
    // wildcard filter (`*` any run, `?` one character, case-insensitive).
    if let Some(rest) = text.strip_prefix('?') {
        let pattern = rest.trim();
        return Some(DashLayerOps::List {
            pattern: (!pattern.is_empty()).then(|| pattern.to_string()),
        });
    }
    let (keyword, rest) = split_keyword(text);
    match keyword.to_ascii_uppercase().as_str() {
        "NEW" | "N" => Some(DashLayerOps::New(parse_layer_name_list(rest)?)),
        "MAKE" | "M" => Some(DashLayerOps::Make(single_name(rest)?)),
        "SET" | "S" => Some(DashLayerOps::Set(single_name(rest)?)),
        "RENAME" | "R" => {
            let tokens = split_quoted_tokens(rest)?;
            if tokens.len() < 2 || tokens[0].is_empty() {
                return None;
            }
            let old = tokens[0].clone();
            let new = tokens[1..].join(" ");
            (!new.is_empty()).then_some(DashLayerOps::Rename { old, new })
        }
        "DELETE" | "D" => Some(DashLayerOps::Delete(parse_layer_name_list(rest)?)),
        "ON" => Some(DashLayerOps::On(parse_layer_name_list(rest)?)),
        "OFF" => Some(DashLayerOps::Off(parse_layer_name_list(rest)?)),
        "FREEZE" | "F" => Some(DashLayerOps::Freeze(parse_layer_name_list(rest)?)),
        "THAW" | "T" => Some(DashLayerOps::Thaw(parse_layer_name_list(rest)?)),
        "LOCK" | "LO" => Some(DashLayerOps::Lock(parse_layer_name_list(rest)?)),
        "UNLOCK" | "U" => Some(DashLayerOps::Unlock(parse_layer_name_list(rest)?)),
        "COLOR" | "C" => {
            let (value, names) = split_quoted_value_and_rest(rest)?;
            Some(DashLayerOps::Color {
                value,
                layers: parse_layer_name_list(&names)?,
            })
        }
        "LTYPE" | "L" => {
            let (name, names) = split_quoted_value_and_rest(rest)?;
            Some(DashLayerOps::Linetype {
                name,
                layers: parse_layer_name_list(&names)?,
            })
        }
        "LWEIGHT" | "LW" => {
            let (value, names) = split_quoted_value_and_rest(rest)?;
            Some(DashLayerOps::Lineweight {
                value,
                layers: parse_layer_name_list(&names)?,
            })
        }
        "PLOT" | "P" => {
            let (value, names) = split_quoted_value_and_rest(rest)?;
            Some(DashLayerOps::Plot {
                plottable: parse_plottable_value(&value)?,
                layers: parse_layer_name_list(&names)?,
            })
        }
        _ => None,
    }
}
/// The stable refusal for a `-LAYER` write argument outside the grammar.
///
/// The typed line is echoed and the accepted options plus the comma-separated
/// list rule are spelled out, so a refusal is never a silent ignore or a
/// defaulted option.
pub fn invalid_dash_layer_argument_reason(text: &str) -> String {
    format!(
        "unsupported CAD command: {} (-LAYER takes ? [wildcard] or one option: NEW|N, MAKE|M, \
         SET|S, RENAME|R <old> <new>, DELETE|D, ON, OFF, FREEZE|F, THAW|T, LOCK|LO, UNLOCK|U, \
         COLOR|C <value>, LTYPE|L <name>, LWEIGHT|LW <value> or PLOT|P Y|N, followed by \
         comma-separated layer names; a bare -LAYER or -LAYER ? reports the table)",
        text.trim()
    )
}
/// Split the keyword from the trimmed remainder of a line.
pub(crate) fn split_keyword(text: &str) -> (&str, &str) {
    match text.find([' ', '\t']) {
        Some(index) => (&text[..index], text[index..].trim()),
        None => (text, ""),
    }
}
