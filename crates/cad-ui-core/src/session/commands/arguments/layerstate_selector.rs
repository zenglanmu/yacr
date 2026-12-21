#![allow(unused_imports, unused_macros)]
use super::*;

/// AutoCAD's `LAYERSTATE <option>`: the bounded named layer-state store.
pub const LAYERSTATE_SELECTOR: &str = "LAYERSTATE";
/// AutoCAD's `LAYERSTATESAVE [<name>|?]`: the command-line spelling of the
/// New Layer State dialog, routed to the same session store as
/// [`LAYERSTATE_SELECTOR`]'s `SAVE`/`LIST`.
///
/// The dialog itself is a declared global-scope gap; this selector is the typed
/// form that actually saves (or lists) the snapshot, so no second store exists.
pub const LAYERSTATESAVE_SELECTOR: &str = "LAYERSTATESAVE";
/// AutoCAD's `LAYWALK <names>`: show only the named layers plus the current one.
pub const LAYWALK_SELECTOR: &str = "LAYWALK";
/// AutoCAD's `LTSCALE <value>`: the drawing-global linetype scale sysvar.
pub const LTSCALE_SELECTOR: &str = "LTSCALE";
/// AutoCAD's `LAYERPMODE [ON|OFF]`: the `LAYERP` snapshot-recording gate.
pub const LAYERPMODE_SELECTOR: &str = "LAYERPMODE";
/// AutoCAD's `VIEW <option>`: the session-only named-view store.
pub const VIEW_SELECTOR: &str = "VIEW";
/// AutoCAD's `VIEWGO <name>`: restore one saved named view.
pub const VIEWGO_SELECTOR: &str = "VIEWGO";
/// `VIEWSOURCE <id>`: open one imported source view through its derived camera.
pub const VIEWSOURCE_SELECTOR: &str = "VIEWSOURCE";
/// `VIEWRANGE CUT <height>|OFF`: the active 2D viewport's plan cut plane.
pub const VIEWRANGE_SELECTOR: &str = "VIEWRANGE";
/// AutoCAD's `VPOINT <x> <y> <z>` or `TOP|BOTTOM|FRONT|BACK|LEFT|RIGHT`.
pub const VPOINT_SELECTOR: &str = "VPOINT";
/// SketchUp's `PAINT <material>`: apply one material to the current selection.
pub const PAINT_SELECTOR: &str = "PAINT";
/// One parsed argument of the `VIEW` selector.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ViewOption {
    /// Capture the current view under a name.
    Save(String),
    /// Apply a saved view.
    Restore(String),
    /// Report every saved name.
    List,
    /// Drop one saved view.
    Delete(String),
}
/// Parse `VIEW SAVE <name>` / `RESTORE <name>` / `LIST` / `DELETE <name>`.
///
/// The keyword is case-insensitive and the name is the trimmed remainder (it
/// may contain spaces), or a single fully double-quoted token
/// (`VIEW RESTORE "Plan A"`) unquoted to its exact name; it must be non-empty.
/// `LIST` takes no name. Nothing else is admitted (`view.needs_option` for a
/// bare selector, the invalid-argument refusal for anything outside this
/// grammar).
pub fn parse_view_argument(argument: &str) -> Option<ViewOption> {
    let text = argument.trim();
    let (keyword, rest) = match text.find([' ', '\t']) {
        Some(index) => (&text[..index], text[index..].trim()),
        None => (text, ""),
    };
    match keyword.to_ascii_uppercase().as_str() {
        "LIST" if rest.is_empty() => Some(ViewOption::List),
        "SAVE" => view_argument_name(rest).map(ViewOption::Save),
        "RESTORE" => view_argument_name(rest).map(ViewOption::Restore),
        "DELETE" => view_argument_name(rest).map(ViewOption::Delete),
        _ => None,
    }
}
/// One view name: a fully quoted token (unquoted) or the trimmed remainder.
///
/// The quote-aware spelling exists so names with spaces can travel as one
/// unambiguous token; there is no escape sequence, so a quote inside the name
/// is refused rather than guessed.
fn view_argument_name(rest: &str) -> Option<String> {
    let name = rest.trim();
    if name.is_empty() {
        return None;
    }
    let Some(quoted) = name.strip_prefix('"') else {
        return Some(name.to_string());
    };
    let inner = quoted.strip_suffix('"')?;
    (!inner.is_empty() && !inner.contains('"')).then(|| inner.to_string())
}
/// Parse `VIEWGO <name>`: one trimmed non-empty name.
pub fn parse_viewgo_argument(argument: &str) -> Option<String> {
    let name = argument.trim();
    (!name.is_empty()).then(|| name.to_string())
}
/// Parse `VIEWSOURCE <id>`: one unsigned source element id.
pub fn parse_viewsource_argument(argument: &str) -> Option<u64> {
    argument.trim().parse::<u64>().ok()
}
/// One parsed `VIEWRANGE` argument.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ViewRangeOption {
    Top(f64),
    Cut(f64),
    Bottom(f64),
    Depth(f64),
    /// `SET <top> <cut> <bottom> <depth>` (the crop is preserved).
    Set {
        top: f64,
        cut: f64,
        bottom: f64,
        depth: f64,
    },
    /// `CROP x1 y1 x2 y2` or `CROP OFF`.
    Crop(Option<cad_domain::ViewCrop>),
    /// `OFF`: clear the whole plan range.
    Off,
}
/// Parse one `VIEWRANGE` field line.
///
/// The keyword is case-insensitive; `TOP`/`CUT`/`BOTTOM`/`DEPTH` take exactly one
/// finite decimal, `CROP` takes four finite decimals or `OFF`, and `OFF` clears
/// the whole range. A bare selector does not reach here (it is the
/// report-current form through `CommandPayload::None`).
pub fn parse_viewrange_argument(argument: &str) -> Option<ViewRangeOption> {
    let text = argument.trim();
    let mut parts = text.split_whitespace();
    let keyword = parts.next()?.to_ascii_uppercase();
    let one = |parts: &mut std::str::SplitWhitespace<'_>| -> Option<f64> {
        let value = parts.next()?.parse::<f64>().ok()?;
        if parts.next().is_some() || !value.is_finite() {
            return None;
        }
        Some(value)
    };
    match keyword.as_str() {
        "OFF" => parts.next().is_none().then_some(ViewRangeOption::Off),
        "TOP" => one(&mut parts).map(ViewRangeOption::Top),
        "CUT" => one(&mut parts).map(ViewRangeOption::Cut),
        "BOTTOM" => one(&mut parts).map(ViewRangeOption::Bottom),
        "DEPTH" => one(&mut parts).map(ViewRangeOption::Depth),
        "SET" => {
            let mut values = [0.0; 4];
            for value in &mut values {
                *value = parts.next()?.parse::<f64>().ok()?;
                if !value.is_finite() {
                    return None;
                }
            }
            if parts.next().is_some() {
                return None;
            }
            Some(ViewRangeOption::Set {
                top: values[0],
                cut: values[1],
                bottom: values[2],
                depth: values[3],
            })
        }
        "CROP" => {
            if parts.clone().next()?.eq_ignore_ascii_case("OFF")
                && parts.next().is_some()
                && parts.next().is_none()
            {
                return Some(ViewRangeOption::Crop(None));
            }
            let mut values = [0.0; 4];
            for value in &mut values {
                *value = parts.next()?.parse::<f64>().ok()?;
                if !value.is_finite() {
                    return None;
                }
            }
            if parts.next().is_some() {
                return None;
            }
            Some(ViewRangeOption::Crop(Some(cad_domain::ViewCrop {
                min_x: values[0],
                min_y: values[1],
                max_x: values[2],
                max_y: values[3],
            })))
        }
        _ => None,
    }
}
/// Parse `LEVELEDIT <name> ELEVATION <value>` / `NAME <new-name>` / `DELETE`.
///
/// The level name may contain spaces, so the keyword is matched as the **last**
/// whitespace-delimited `ELEVATION` / `NAME` token; `DELETE` is a suffix. The
/// name itself must be non-empty. This mirrors the host parser; the host is the
/// authority for whether a level with that name exists.
pub fn parse_leveledit_argument(argument: &str) -> Option<LevelEditInput> {
    let text = argument.trim();
    if text.is_empty() {
        return None;
    }
    let upper = text.to_ascii_uppercase();
    let split_last = |keyword: &str| -> Option<(String, String)> {
        let needle = format!(" {keyword} ");
        let index = upper.rfind(&needle)?;
        let name = text[..index].trim();
        let rest = text[index + needle.len()..].trim();
        (!name.is_empty()).then(|| (name.to_string(), rest.to_string()))
    };
    if let Some((name, rest)) = split_last("ELEVATION") {
        let elevation = rest.parse::<f64>().ok()?;
        return Some(LevelEditInput::Elevation { name, elevation });
    }
    if let Some((name, rest)) = split_last("NAME") {
        if rest.is_empty() {
            return None;
        }
        return Some(LevelEditInput::Rename {
            name,
            new_name: rest,
        });
    }
    let needle = " DELETE";
    if upper.ends_with(needle) {
        let name = text[..text.len() - needle.len()].trim();
        if !name.is_empty() {
            return Some(LevelEditInput::Delete {
                name: name.to_string(),
            });
        }
    }
    None
}
/// Parse `VPOINT <x> <y> <z>` or one of the six full standard-view words.
///
/// The words are case-insensitive and map onto the existing
/// [`cad_app::StandardView`] path (`TOP` is the 2D plan). A vector is three
/// finite plain decimals (sign allowed, no exponent) separated by whitespace;
/// zero length is **not** rejected here because it is a valid numeric triple —
/// the command refuses it by name (`vpoint.invalid_vector`) so direct payload
/// callers get the same refusal as the typed line.
pub fn parse_vpoint_argument(argument: &str) -> Option<Point3Input> {
    let text = argument.trim();
    let parts: Vec<&str> = text.split_whitespace().collect();
    if parts.len() == 1 {
        let view = match parts[0].to_ascii_uppercase().as_str() {
            "TOP" => StandardView::Top,
            "BOTTOM" => StandardView::Bottom,
            "FRONT" => StandardView::Front,
            "BACK" => StandardView::Back,
            "LEFT" => StandardView::Left,
            "RIGHT" => StandardView::Right,
            _ => return None,
        };
        return Some(Point3Input::Standard(view));
    }
    if parts.len() != 3 {
        return None;
    }
    let x = parse_signed_decimal(parts[0])?;
    let y = parse_signed_decimal(parts[1])?;
    let z = parse_signed_decimal(parts[2])?;
    Some(Point3Input::Vector([x, y, z]))
}
/// The machine form of a parsed `VPOINT` argument.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Point3Input {
    /// One of the six standard views.
    Standard(StandardView),
    /// An eye direction in world coordinates.
    Vector([f64; 3]),
}
/// One parsed argument of the `ZOOM` selector.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ZoomArgument {
    /// A positive finite **scale factor**: `> 1` zooms in, `< 1` zooms out —
    /// the same convention as `ZOOMIN`/`ZOOMOUT` and
    /// [`cad_app::CommandPayload::ZoomAt`]. The zoom is anchored at the
    /// **viewport centre**, exactly like those cursor-less button steps.
    Factor(f64),
    /// `nX`: a positive finite **relative factor** (`2X`, `0.5X`). It is the
    /// same scale operation as [`ZoomArgument::Factor`] and rides the same
    /// [`cad_app::CommandPayload::ZoomAt`] payload; the suffix is only the
    /// AutoCAD spelling. `> 1` zooms in, `< 1` zooms out.
    Relative(f64),
    /// `nXP` / `a/bXP`: the **paper-space viewport scale**, written as a
    /// paper-to-drawing ratio. `2XP` becomes `VPSCALE 1:2` and `1/50XP` (or
    /// `1:50XP`) becomes `VPSCALE 1:50`; the ratio is routed through the
    /// existing Work-only `VPSCALE` write path, never through the Viewer-legal
    /// `ZOOM` command.
    PaperScale { paper: f64, drawing: f64 },
    /// `OBJECT`: frame the current **selection**. The selection is the whole
    /// input — there is no payload point and no interactive object pick.
    Object,
    /// `ALL` (the written-out spelling) or `EXTENTS`: frame the whole drawing,
    /// i.e. the [`cad_app::CommandId::FitDrawing`] path.
    Fit,
    /// `WINDOW`: start the **two-corner** capture. The next 2D primary drag
    /// supplies the rectangle (canvas logical pixels, through the host's
    /// box-gesture path) and its release dispatches one
    /// [`cad_app::CommandPayload::ZoomWindow`]. The camera does not move when the
    /// argument is admitted — only when the rectangle is completed — and a 3D
    /// view refuses by name (`zoom.window.requires_2d`).
    Window,
    /// `PREVIOUS`: restore this viewport's last **discrete** view immediately
    /// (no capture), i.e. [`cad_app::CommandPayload::ZoomPrevious`]. An empty
    /// history is a `zoom.previous.empty` diagnostic, not an error.
    Previous,
}
/// Parse the argument of a `ZOOM` selector: a positive decimal factor, `nX`,
/// `nXP`, or `ALL` / `EXTENTS` / `WINDOW` / `PREVIOUS` / `OBJECT`
/// (case-insensitive, surrounding whitespace ignored).
///
/// The numeric grammar is deliberately narrow — ASCII digits with at most one
/// `.` that has digits on **both** sides (`2`, `0.5`, `1.25`, `2.0`). Signs
/// (`-1`, `+2`), exponents (`1e3`), a bare `.`/`1.`, `NaN`/`inf` and zero are
/// all refused with `None`; the caller turns that into the stable refusal from
/// [`invalid_zoom_argument_reason`]. Nothing is clamped and no default factor is
/// invented.
///
/// The word arguments are the **full** spellings only: no `W`/`P`/`O`
/// abbreviation is admitted (this router never guesses at a partial word), and
/// `ZOOM EXTENTS` is still resolved earlier by the pre-existing alias onto `FIT`.
///
/// `ZOOM DYNAMIC` is deliberately **outside** this grammar. It is a named,
/// unimplemented gap (`zoom.dynamic_not_implemented`) and must never be parsed
/// into a different form.
pub fn parse_zoom_argument(argument: &str) -> Option<ZoomArgument> {
    let key = argument.trim();
    if key.eq_ignore_ascii_case("ALL") || key.eq_ignore_ascii_case("EXTENTS") {
        return Some(ZoomArgument::Fit);
    }
    if key.eq_ignore_ascii_case("WINDOW") {
        return Some(ZoomArgument::Window);
    }
    if key.eq_ignore_ascii_case("PREVIOUS") {
        return Some(ZoomArgument::Previous);
    }
    if key.eq_ignore_ascii_case("OBJECT") {
        return Some(ZoomArgument::Object);
    }
    let upper = key.to_ascii_uppercase();
    // `nXP` / `a/bXP` / `a:bXP`: the paper-to-drawing ratio.
    if upper.ends_with("XP") {
        return parse_paper_scale(&key[..key.len() - 2]);
    }
    // `nX`: the relative factor.
    if upper.ends_with('X') {
        return parse_positive_decimal(&key[..key.len() - 1]).map(ZoomArgument::Relative);
    }
    parse_positive_decimal(key).map(ZoomArgument::Factor)
}
/// Parse the body of an `nXP` argument into its paper-to-drawing ratio.
///
/// A bare factor (`2XP`) is `1:2` (one paper unit is two drawing units); a
/// ratio may use `/` or `:` (`1/50XP`, `1:50XP`). Every component is the same
/// positive plain decimal [`parse_positive_decimal`] accepts, so signs, zero,
/// exponents and embedded spaces are refused here.
pub(crate) fn parse_paper_scale(body: &str) -> Option<ZoomArgument> {
    let body = body.trim();
    if body.is_empty() {
        return None;
    }
    if let Some((paper, drawing)) = body.split_once(['/', ':']) {
        let paper = parse_positive_decimal(paper)?;
        let drawing = parse_positive_decimal(drawing)?;
        return Some(ZoomArgument::PaperScale { paper, drawing });
    }
    parse_positive_decimal(body).map(|drawing| ZoomArgument::PaperScale {
        paper: 1.0,
        drawing,
    })
}
/// Parse the argument of a `PEDIT` selector: one declared v1 polyline option.
///
/// Accepted (case-insensitive): `CLOSE`/`C`, `OPEN`/`O` and `REVERSE`/`R`. No
/// other word, partial spelling, empty argument, option stack (`PEDIT C O`) or
/// AutoCAD option beyond this subset (`JOIN`, `WIDTH`, `FIT`, `SPLINE`, …) is
/// admitted; the caller turns `None` into the stable refusal from
/// [`invalid_pedit_argument_reason`]. The bare selector never reaches this
/// parser: it keeps the name-only funnel and the application refuses it with
/// `pedit.needs_option`.
pub fn parse_pedit_argument(argument: &str) -> Option<PeditOption> {
    let key = argument.trim();
    if key.eq_ignore_ascii_case("CLOSE") || key.eq_ignore_ascii_case("C") {
        return Some(PeditOption::Close);
    }
    if key.eq_ignore_ascii_case("OPEN") || key.eq_ignore_ascii_case("O") {
        return Some(PeditOption::Open);
    }
    if key.eq_ignore_ascii_case("REVERSE") || key.eq_ignore_ascii_case("R") {
        return Some(PeditOption::Reverse);
    }
    None
}
/// Parse the argument of a `SNAPUNIT` selector: a positive decimal spacing.
///
/// The grammar is exactly the numeric shape `ZOOM` accepts
/// ([`parse_zoom_argument`]): ASCII digits with at most one `.` that has digits
/// on **both** sides (`25`, `0.5`, `2.5`). Signs (`-5`, `+5`), exponents
/// (`1e3`), a bare `.`/`5.`, `NaN`/`inf`, zero and `-0` are all refused with
/// `None`; the caller turns that into the stable refusal from
/// [`invalid_snap_unit_argument_reason`]. Nothing is clamped, no default spacing
/// is invented and `ALL`/`EXTENTS` mean nothing here.
pub fn parse_snap_unit_argument(argument: &str) -> Option<f64> {
    parse_positive_decimal(argument.trim())
}
/// Parse the argument of a `PDMODE` selector: one integer that fits `i16`.
///
/// The grammar is deliberately narrow — an optional `+`/`-` sign followed by
/// ASCII digits only (`0`, `3`, `35`, `-1`). A **fraction** (`3.5`) is refused:
/// `$PDMODE` is an integer bit field, so a decimal point can only mean the typist
/// has the wrong variable, and rounding it would silently draw a different marker
/// than the one asked for. Exponents (`1e1`), a bare sign, embedded spaces
/// (`3 5`) and every non-digit are refused too, as is any value outside
/// `i16::MIN..=i16::MAX` (`40000`) — the header field cannot hold it, and clamping
/// would store a value the user never typed. The caller turns `None` into the
/// stable refusal from [`invalid_pdmode_argument_reason`]; nothing is clamped and
/// no default mode is invented.
pub fn parse_pdmode_argument(argument: &str) -> Option<i16> {
    let text = argument.trim();
    let digits = text.strip_prefix(['+', '-']).unwrap_or(text);
    if digits.is_empty() || !digits.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    text.parse().ok()
}
/// Parse the argument of a `PDSIZE` selector: one finite decimal size.
///
/// Unlike [`parse_snap_unit_argument`] the **sign and zero are meaningful** and
/// therefore accepted: `> 0` is an absolute drawing-unit size, `0` the
/// viewport-relative DWG default and `< 0` a percentage of the viewport height
/// (AutoCAD's own `PDSIZE` range). The numeric shape is the same narrow decimal
/// (`2`, `2.5`, `0`, `-20`, `+4`): ASCII digits with at most one `.` that has
/// digits on **both** sides. A bare `.`/`5.`, exponents (`1e3`), `NaN`/`inf`,
/// embedded spaces (`2 3`) and anything else are refused with `None`, as is a
/// magnitude that overflows to a non-finite `f64`. Nothing is clamped; the caller
/// turns `None` into the stable refusal from
/// [`invalid_pdsize_argument_reason`].
pub fn parse_pdsize_argument(argument: &str) -> Option<f64> {
    parse_signed_decimal(argument.trim())
}
/// One parsed argument of the `LAYERSTATE` selector.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LayerStateOption {
    /// Snapshot the current layers under a name.
    Save(String),
    /// Snapshot the current layers under a quoted name with an optional
    /// description and restore mask.
    SaveWithMetadata {
        name: String,
        description: Option<String>,
        restore_mask: Option<i32>,
    },
    /// Replace an existing state with the current layer table, keeping its
    /// existing description/mask unless one is supplied.
    Update {
        name: String,
        description: Option<String>,
        restore_mask: Option<i32>,
    },
    /// Rename one stored state in place (order, layers and metadata kept).
    Rename { old: String, new: String },
    /// Apply a saved snapshot using its stored restore mask.
    Restore(String),
    /// Apply a saved snapshot with an explicit restore mask
    /// (`RESTORE "<name>" MASK <mask>`); the mask is also written back to the
    /// state so later plain restores keep the choice.
    RestoreWithMask { name: String, restore_mask: i32 },
    /// Report every saved name.
    List,
    /// Drop one saved snapshot.
    Delete(String),
    /// Export one saved state to a single-state `.las` file.
    Export { name: String, path: String },
    /// Import a single-state `.las` file; `replace` overwrites a same-name state.
    Import { path: String, replace: bool },
}

/// Parse one quoted state name followed by zero or more `DESCRIPTION <text>`
/// and `MASK <mask>` pairs (the tokens after the quoted name).
fn parse_quoted_state_metadata(rest: &str) -> Option<(String, Option<String>, Option<i32>)> {
    let mut tokens = split_quoted_tokens(rest)?.into_iter();
    let name = tokens.next()?;
    if name.is_empty() {
        return None;
    }
    let flags: Vec<String> = tokens.collect();
    let mut description: Option<String> = None;
    let mut restore_mask: Option<i32> = None;
    let mut index = 0;
    while index < flags.len() {
        match flags[index].to_ascii_uppercase().as_str() {
            "DESCRIPTION" => {
                if description.is_some() {
                    return None;
                }
                description = Some(flags.get(index + 1)?.clone());
                index += 2;
            }
            "MASK" => {
                if restore_mask.is_some() {
                    return None;
                }
                restore_mask = Some(flags.get(index + 1)?.parse::<i32>().ok()?);
                index += 2;
            }
            _ => return None,
        }
    }
    Some((name, description, restore_mask))
}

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
