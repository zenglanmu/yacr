//! Strict, bounded single-state `.las` codec (the 2022+ community-documented
//! `LAYERSTATEDICTIONARY` / `LAYERSTATE` text structure).
//!
//! # Supported shape
//!
//! One state per file, one group-code/value pair per two lines:
//!
//! ```text
//! 0   LAYERSTATEDICTIONARY
//! 0   LAYERSTATE
//! 1   <state name>
//! 91  <restore-property mask (raw 32-bit integer)>
//! 301 <description, may be empty>
//! 290 <raw space value, 0 or 1>
//! 302 <current layer name>
//! 8   <layer name>       \
//! 90  <state flags>       |
//! 62  <ACI colour>        |
//! 370 <lineweight>        | one block per captured layer
//! 6   <linetype name>     |
//! 2   <plot style name>   |
//! 440 <raw transparency>  /
//! ```
//!
//! # Deliberate limits
//!
//! * **Single state only.** A second `0 LAYERSTATE` block, unknown group codes,
//!   missing or reordered fields and trailing junk are refused with a stable
//!   code and the 1-based line number of the offending pair.
//! * **Encoding is UTF-8 text only.** A non-UTF-8 (ANSI/codepage) file is
//!   refused by name instead of being decoded lossily.
//! * **`LASF` content sniff.** A point-cloud LAS file that was renamed to
//!   `.las` starts with the `LASF` signature and is refused before any text
//!   parsing.
//! * **Unconfirmed fields stay raw.** The `290` space value is stored verbatim
//!   (`0`/`1`, never interpreted as a layout). The `440` transparency field is
//!   only accepted as `0` (the observed opaque default); any other value is
//!   refused instead of being guessed as an opacity. Exporting a layer whose
//!   opacity is not `1.0`, whose colour has no ACI index, or which is
//!   xref-dependent is refused for the same reason.
//! * **`90` flags** follow the documented bits: `1` off, `2` frozen, `4`
//!   locked, `8` plottable, `16` frozen in new viewports. Unknown bits are
//!   refused.

use std::fmt;

use cad_db::{LayerAttributes, LayerLineWeight};

/// How many layer rows one `.las` state may carry.
pub const LAS_MAX_LAYERS: usize = 4096;

const DICTIONARY: &str = "LAYERSTATEDICTIONARY";
const STATE: &str = "LAYERSTATE";

/// One per-layer row of a `.las` state.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LasLayerRow {
    pub name: String,
    pub off: bool,
    pub frozen: bool,
    pub frozen_in_new_viewport: bool,
    pub locked: bool,
    pub plottable: bool,
    /// ACI colour index (`62`, `1..=255`).
    pub color_aci: u8,
    pub lineweight: LayerLineWeight,
    pub linetype: String,
    /// Empty when the file has no plot style name.
    pub plot_style: String,
    /// The raw `440` value; always `0` because other values are refused.
    pub transparency_raw: i32,
}

/// One decoded single-state `.las` file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LasLayerState {
    pub name: String,
    pub description: String,
    pub restore_mask: i32,
    pub space_raw: u8,
    pub current_layer: String,
    pub layers: Vec<LasLayerRow>,
}

/// The command payload of `LAYERSTATE IMPORT`: the fully decoded state plus
/// whether an existing same-name state may be replaced.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LayerStateImportCommand {
    pub state: LasLayerState,
    pub replace: bool,
}

/// One layer's exported data: its name and the stored attribute row.
#[derive(Debug, Clone, PartialEq)]
pub struct LasLayerData {
    pub name: String,
    pub attributes: LayerAttributes,
}

/// A strict decode refusal: stable code, 1-based line number and detail.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LasError {
    pub code: &'static str,
    pub line: usize,
    pub message: String,
}

impl LasError {
    fn new(code: &'static str, line: usize, message: impl Into<String>) -> Self {
        Self {
            code,
            line,
            message: message.into(),
        }
    }
}

impl fmt::Display for LasError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: line {}: {}", self.code, self.line, self.message)
    }
}

impl std::error::Error for LasError {}

/// An export refusal (no line number: the problem is in the stored state, not
/// in a file that was read).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LasEncodeError {
    pub code: &'static str,
    pub message: String,
}

impl LasEncodeError {
    fn new(code: &'static str, message: impl Into<String>) -> Self {
        Self {
            code,
            message: message.into(),
        }
    }
}

impl fmt::Display for LasEncodeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {}", self.code, self.message)
    }
}

impl std::error::Error for LasEncodeError {}

fn validate_name(text: &str, line: usize, what: &str) -> Result<String, LasError> {
    if text.is_empty() {
        return Err(LasError::new(
            "las.name_empty",
            line,
            format!("{what} is empty"),
        ));
    }
    if text.trim() != text {
        return Err(LasError::new(
            "las.name_untrimmed",
            line,
            format!("{what} has surrounding whitespace"),
        ));
    }
    if text.chars().any(char::is_control) {
        return Err(LasError::new(
            "las.name_control",
            line,
            format!("{what} contains a control character"),
        ));
    }
    Ok(text.to_string())
}

fn parse_i32(text: &str, line: usize, code: i32) -> Result<i32, LasError> {
    text.parse::<i32>().map_err(|_| {
        LasError::new(
            "las.value_invalid",
            line,
            format!("group {code} expects a 32-bit integer, found `{text}`"),
        )
    })
}

type Pair<'a> = (usize, i32, &'a str, usize);

fn take<'a>(lines: &[(usize, &'a str)], index: &mut usize) -> Result<Pair<'a>, LasError> {
    let (code_line, code_text) = lines[*index];
    if code_text.is_empty() {
        return Err(LasError::new(
            "las.code_empty",
            code_line,
            "expected a group code, found an empty line",
        ));
    }
    let code = code_text.parse::<i32>().map_err(|_| {
        LasError::new(
            "las.code_invalid",
            code_line,
            format!("`{code_text}` is not an integer group code"),
        )
    })?;
    let (value_line, value) = lines[*index + 1];
    *index += 2;
    Ok((code_line, code, value, value_line))
}

fn expect_code<'a>(
    pair: Pair<'a>,
    expected: i32,
    what: &str,
) -> Result<(i32, &'a str, usize), LasError> {
    let (code_line, code, value, value_line) = pair;
    if code != expected {
        return Err(LasError::new(
            "las.unexpected_code",
            code_line,
            format!("expected group {expected} ({what}), found group {code}"),
        ));
    }
    Ok((code, value, value_line))
}

/// Decode one single-state `.las` byte slice.
pub fn decode_layer_state_las(bytes: &[u8]) -> Result<LasLayerState, LasError> {
    if bytes.starts_with(b"LASF") {
        return Err(LasError::new(
            "las.point_cloud",
            1,
            "the file begins with the LASF point-cloud signature, so it is a point-cloud LAS \
             file, not a layer-state .las",
        ));
    }
    let bytes = bytes.strip_prefix(&[0xEF, 0xBB, 0xBF]).unwrap_or(bytes);
    let text = match std::str::from_utf8(bytes) {
        Ok(text) => text,
        Err(error) => {
            let line = 1 + bytes[..error.valid_up_to()]
                .iter()
                .filter(|byte| **byte == b'\n')
                .count();
            return Err(LasError::new(
                "las.encoding",
                line,
                "the file is not UTF-8 text; ANSI/codepage layer-state files are not decoded",
            ));
        }
    };
    if text.is_empty() {
        return Err(LasError::new("las.empty", 1, "the file is empty"));
    }
    let mut lines: Vec<(usize, &str)> = text
        .split('\n')
        .enumerate()
        .map(|(index, line)| (index + 1, line.strip_suffix('\r').unwrap_or(line)))
        .collect();
    // Tolerate exactly one trailing newline; any other trailing blank line is
    // structure the parser checks like any other pair.
    if lines.last().is_some_and(|(_, line)| line.is_empty()) {
        lines.pop();
    }
    if !lines.len().is_multiple_of(2) {
        return Err(LasError::new(
            "las.odd_lines",
            lines.last().map(|(line, _)| *line).unwrap_or(1),
            format!(
                "group codes and values alternate, but the file has {} lines",
                lines.len()
            ),
        ));
    }

    let mut index = 0usize;
    let pair = take(&lines, &mut index)?;
    let (_, value, value_line) = expect_code(pair, 0, "dictionary")?;
    if value != DICTIONARY {
        return Err(LasError::new(
            "las.expected_dictionary",
            value_line,
            format!("expected `{DICTIONARY}`, found `{value}`"),
        ));
    }
    let pair = take(&lines, &mut index)?;
    let (_, value, value_line) = expect_code(pair, 0, "layer state")?;
    if value != STATE {
        return Err(LasError::new(
            "las.expected_layerstate",
            value_line,
            format!("expected `{STATE}`, found `{value}`"),
        ));
    }

    let pair = take(&lines, &mut index)?;
    let (_, raw, line) = expect_code(pair, 1, "state name")?;
    let name = validate_name(raw, line, "state name")?;

    let pair = take(&lines, &mut index)?;
    let (_, raw, line) = expect_code(pair, 91, "restore mask")?;
    let restore_mask = parse_i32(raw, line, 91)?;

    let pair = take(&lines, &mut index)?;
    let (_, description, _) = expect_code(pair, 301, "description")?;
    let description = description.to_string();

    let pair = take(&lines, &mut index)?;
    let (_, raw, line) = expect_code(pair, 290, "space value")?;
    let space = parse_i32(raw, line, 290)?;
    let space_raw = match space {
        0 => 0,
        1 => 1,
        other => {
            return Err(LasError::new(
                "las.space_raw",
                line,
                format!("group 290 must be 0 or 1, found {other}"),
            ))
        }
    };

    let pair = take(&lines, &mut index)?;
    let (_, raw, current_layer_line) = expect_code(pair, 302, "current layer")?;
    let current_layer = validate_name(raw, current_layer_line, "current layer name")?;

    let mut layers: Vec<LasLayerRow> = Vec::new();
    while index < lines.len() {
        let (code_line, code_text) = lines[index];
        let (_, next_value) = lines[index + 1];
        if code_text == "0" && next_value == STATE {
            return Err(LasError::new(
                "las.multiple_states",
                code_line,
                "only one LAYERSTATE per file is supported",
            ));
        }
        let pair = take(&lines, &mut index)?;
        let (_, raw, line) = expect_code(pair, 8, "layer name")?;
        let layer_name = validate_name(raw, line, "layer name")?;
        if layers.len() >= LAS_MAX_LAYERS {
            return Err(LasError::new(
                "las.too_many_layers",
                code_line,
                format!("the file exceeds the {LAS_MAX_LAYERS}-layer bound"),
            ));
        }
        if layers
            .iter()
            .any(|layer| layer.name.eq_ignore_ascii_case(&layer_name))
        {
            return Err(LasError::new(
                "las.layer_duplicate",
                line,
                format!("layer `{layer_name}` is listed twice"),
            ));
        }

        let pair = take(&lines, &mut index)?;
        let (_, raw, line) = expect_code(pair, 90, "layer flags")?;
        let flags = parse_i32(raw, line, 90)?;
        if !(0..=31).contains(&flags) {
            return Err(LasError::new(
                "las.layer_flags",
                line,
                format!("group 90 must be 0..=31, found {flags}"),
            ));
        }
        let flags = flags as u32;

        let pair = take(&lines, &mut index)?;
        let (_, raw, line) = expect_code(pair, 62, "layer colour")?;
        let color = parse_i32(raw, line, 62)?;
        if !(1..=255).contains(&color) {
            return Err(LasError::new(
                "las.color",
                line,
                format!("group 62 must be an ACI index 1..=255, found {color}"),
            ));
        }
        let color_aci = color as u8;

        let pair = take(&lines, &mut index)?;
        let (_, raw, line) = expect_code(pair, 370, "lineweight")?;
        let raw_lineweight = parse_i32(raw, line, 370)?;
        let lineweight = match raw_lineweight {
            -3 => LayerLineWeight::Default,
            -1 => LayerLineWeight::ByLayer,
            0..=65535 => LayerLineWeight::Hundredths(raw_lineweight as u16),
            other => {
                return Err(LasError::new(
                    "las.lineweight",
                    line,
                    format!(
                        "group 370 must be -3, -1 or 0..=65535 hundredths of a millimetre, \
                         found {other}"
                    ),
                ))
            }
        };

        let pair = take(&lines, &mut index)?;
        let (_, raw, line) = expect_code(pair, 6, "linetype")?;
        let linetype = validate_name(raw, line, "linetype name")?;

        let pair = take(&lines, &mut index)?;
        let (_, raw, line) = expect_code(pair, 2, "plot style")?;
        if raw.chars().any(char::is_control) {
            return Err(LasError::new(
                "las.plot_style_control",
                line,
                "the plot-style name contains a control character",
            ));
        }
        let plot_style = raw.to_string();

        let pair = take(&lines, &mut index)?;
        let (_, raw, line) = expect_code(pair, 440, "transparency")?;
        let transparency_raw = parse_i32(raw, line, 440)?;
        if transparency_raw != 0 {
            return Err(LasError::new(
                "las.transparency_unconfirmed",
                line,
                format!(
                    "group 440 value {transparency_raw} has no confirmed opacity mapping in this \
                     build; only 0 (opaque) is accepted"
                ),
            ));
        }

        layers.push(LasLayerRow {
            name: layer_name,
            off: flags & 1 != 0,
            frozen: flags & 2 != 0,
            locked: flags & 4 != 0,
            plottable: flags & 8 != 0,
            frozen_in_new_viewport: flags & 16 != 0,
            color_aci,
            lineweight,
            linetype,
            plot_style,
            transparency_raw,
        });
    }

    if layers.is_empty() {
        return Err(LasError::new(
            "las.no_layers",
            current_layer_line,
            "the state captures no layers",
        ));
    }
    if !layers
        .iter()
        .any(|layer| layer.name.eq_ignore_ascii_case(&current_layer))
    {
        return Err(LasError::new(
            "las.current_layer_missing",
            current_layer_line,
            format!("current layer `{current_layer}` is not one of the captured layers"),
        ));
    }
    Ok(LasLayerState {
        name,
        description,
        restore_mask,
        space_raw,
        current_layer,
        layers,
    })
}

fn export_name(text: &str, code: &'static str, what: &str) -> Result<(), LasEncodeError> {
    if text.is_empty() {
        return Err(LasEncodeError::new(code, format!("{what} is empty")));
    }
    if text.trim() != text {
        return Err(LasEncodeError::new(
            code,
            format!("{what} has surrounding whitespace"),
        ));
    }
    if text.chars().any(char::is_control) {
        return Err(LasEncodeError::new(
            code,
            format!("{what} contains a control character"),
        ));
    }
    Ok(())
}

fn push_pair(out: &mut String, code: i32, value: &str) {
    out.push_str(&code.to_string());
    out.push('\n');
    out.push_str(value);
    out.push('\n');
}

/// Encode one state as a single-state `.las` file.
///
/// Every unrepresentable attribute is refused by name (never silently dropped
/// or invented): xref-dependent rows, true-colour rows (no ACI index), rows
/// with non-opaque opacity, and names carrying control characters.
pub fn encode_layer_state_las(
    name: &str,
    description: &str,
    restore_mask: i32,
    space_raw: u8,
    current_layer: &str,
    layers: &[LasLayerData],
) -> Result<Vec<u8>, LasEncodeError> {
    export_name(name, "las.export_name", "state name")?;
    if description.contains('\n') || description.contains('\r') {
        return Err(LasEncodeError::new(
            "las.export_description",
            "the description contains a line break",
        ));
    }
    if space_raw > 1 {
        return Err(LasEncodeError::new(
            "las.export_space_raw",
            format!("the raw space value must be 0 or 1, got {space_raw}"),
        ));
    }
    export_name(
        current_layer,
        "las.export_current_layer",
        "current layer name",
    )?;
    if layers.is_empty() {
        return Err(LasEncodeError::new(
            "las.export_no_layers",
            "the state captures no layers",
        ));
    }
    if layers.len() > LAS_MAX_LAYERS {
        return Err(LasEncodeError::new(
            "las.export_too_many_layers",
            format!(
                "the state captures {} layers, more than the {LAS_MAX_LAYERS}-layer bound",
                layers.len()
            ),
        ));
    }

    let mut out = String::new();
    push_pair(&mut out, 0, DICTIONARY);
    push_pair(&mut out, 0, STATE);
    push_pair(&mut out, 1, name);
    push_pair(&mut out, 91, &restore_mask.to_string());
    push_pair(&mut out, 301, description);
    push_pair(&mut out, 290, &space_raw.to_string());
    push_pair(&mut out, 302, current_layer);

    let mut seen: Vec<&str> = Vec::with_capacity(layers.len());
    let mut current_found = false;
    for layer in layers {
        export_name(&layer.name, "las.export_layer_name", "layer name")?;
        if seen
            .iter()
            .any(|other| other.eq_ignore_ascii_case(&layer.name))
        {
            return Err(LasEncodeError::new(
                "las.export_duplicate_layer",
                format!("layer `{}` is listed twice", layer.name),
            ));
        }
        seen.push(&layer.name);
        if layer.name.eq_ignore_ascii_case(current_layer) {
            current_found = true;
        }
        let attributes = &layer.attributes;
        if attributes.xref_dependent {
            return Err(LasEncodeError::new(
                "las.export_xref_dependent",
                format!(
                    "layer `{}` is xref-dependent; a single-state .las has no field for that flag",
                    layer.name
                ),
            ));
        }
        let Some(aci) = attributes.color.aci else {
            return Err(LasEncodeError::new(
                "las.export_true_color",
                format!(
                    "layer `{}` has a true-colour value without an ACI index; group 62 cannot \
                     carry it",
                    layer.name
                ),
            ));
        };
        if aci == 0 {
            return Err(LasEncodeError::new(
                "las.export_color",
                format!(
                    "layer `{}` has ACI 0, which is not a colour index",
                    layer.name
                ),
            ));
        }
        if (attributes.opacity - 1.0).abs() > f32::EPSILON {
            return Err(LasEncodeError::new(
                "las.export_transparency",
                format!(
                    "layer `{}` has opacity {}; group 440 has no confirmed mapping in this build \
                     and only the opaque default (0) is written",
                    layer.name, attributes.opacity
                ),
            ));
        }
        export_name(&attributes.linetype, "las.export_linetype", "linetype name")?;
        let plot_style = attributes.plot_style.as_deref().unwrap_or("");
        if plot_style.chars().any(char::is_control) {
            return Err(LasEncodeError::new(
                "las.export_plot_style",
                format!(
                    "layer `{}` has a plot-style name with a control character",
                    layer.name
                ),
            ));
        }
        let flags: i32 = (attributes.off as i32)
            | ((attributes.frozen as i32) << 1)
            | ((attributes.locked as i32) << 2)
            | ((attributes.plottable as i32) << 3)
            | ((attributes.frozen_in_new_viewport as i32) << 4);
        let lineweight = match attributes.lineweight {
            LayerLineWeight::Default => -3,
            LayerLineWeight::ByLayer => -1,
            LayerLineWeight::Hundredths(value) => i32::from(value),
        };
        push_pair(&mut out, 8, &layer.name);
        push_pair(&mut out, 90, &flags.to_string());
        push_pair(&mut out, 62, &aci.to_string());
        push_pair(&mut out, 370, &lineweight.to_string());
        push_pair(&mut out, 6, &attributes.linetype);
        push_pair(&mut out, 2, plot_style);
        push_pair(&mut out, 440, "0");
    }
    if !current_found {
        return Err(LasEncodeError::new(
            "las.export_current_layer_missing",
            format!("current layer `{current_layer}` is not one of the captured layers"),
        ));
    }
    Ok(out.into_bytes())
}
