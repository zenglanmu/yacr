//! Read-only inspection of CTB/STB plot style table files.
//!
//! acadrust's `plot_style` module already owns the real file codec: a
//! 60-byte header followed by a zlib-compressed text body, the CTB colour
//! entries and the STB named entries. This module only **projects** that
//! parsed model into a serializable inspection report. It never edits a
//! table, never writes bytes and never applies a table to a plot: the caller
//! reads the file through the host's user-named-file bridge and the answer is
//! a pure description of what the file says (`readOnly` / `applied: false`
//! are attached by the shared wire response).
//!
//! The only acadrust model touched here is its public `PlotStyleTable` /
//! `PlotStyleEntry` API; no third-party type escapes this module.

use std::collections::BTreeMap;

use acadrust::plot_style::{PlotStyleEntry, PlotStyleTable};
use serde::{Deserialize, Serialize};

/// Stable refusal: the file name is not a `.ctb` or `.stb` plot style table.
pub const PLOT_STYLE_UNSUPPORTED_FORMAT: &str = "plotstyle.unsupported_format";
/// Stable refusal prefix: the bytes are not a readable plot style table.
pub const PLOT_STYLE_INVALID_FORMAT: &str = "plotstyle.invalid_format";
/// Stable refusal prefix: the file header names the other table type.
pub const PLOT_STYLE_FORMAT_MISMATCH: &str = "plotstyle.format_mismatch";

/// One inspected entry of a CTB (colour-indexed) or STB (named) table.
///
/// Only fields acadrust 0.6.9 actually models are reported. `dithering` is not
/// part of that model and is therefore never fabricated here; `grayscale` is
/// the real `color_policy & 2` bit that `resolve_color` applies.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlotStyleEntryInspection {
    /// ACI colour index (`1..=255`) for a CTB entry; `None` for an STB style.
    pub aci: Option<u8>,
    /// Entry name (`Color_<aci>` for an unnamed CTB row, the map key for STB).
    pub name: String,
    /// Localized name exactly as stored.
    pub localized_name: String,
    /// Entry description exactly as stored.
    pub description: String,
    /// Explicit colour override as stored (RGB 0..=255), or `None` = object colour.
    pub color: Option<[u8; 3]>,
    /// Effective print colour after the colour policy's grayscale bit, when one
    /// can be resolved (CTB: acadrust `resolve_color`; STB: the stored override).
    pub resolved_color: Option<[u8; 3]>,
    /// Raw lineweight code: `0`/`255` use the object lineweight, otherwise
    /// entry `lineweight - 1` of the table's lineweight list.
    pub lineweight: u8,
    /// Effective lineweight in millimetres after the table's scale factor, or
    /// `None` when the object lineweight is used / the code is out of range.
    pub lineweight_mm: Option<f32>,
    /// Screen percentage 0..=100 as stored (100 = opaque).
    pub screening: u8,
    /// Effective screening factor 0..=1 (acadrust `resolve_screening`).
    pub screening_factor: f32,
    /// Raw colour policy byte.
    pub color_policy: u8,
    /// `color_policy & 2`: print as greyscale (what `resolve_color` applies).
    pub grayscale: bool,
    pub physical_pen_number: u16,
    pub virtual_pen_number: u16,
    pub linepattern_size: f32,
    pub linetype: u8,
    pub adaptive_linetype: bool,
    pub fill_style: u8,
    pub end_style: u8,
    pub join_style: u8,
}

/// The inspected metadata and entries of one CTB/STB file.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlotStyleTableInspection {
    /// File name without directory, e.g. `monochrome.ctb` or `named.stb`.
    pub name: String,
    /// True for a named-style table (STB); false for a colour-based table (CTB).
    pub is_stb: bool,
    /// Table description exactly as stored.
    pub description: String,
    /// Global lineweight scale factor as stored.
    pub scale_factor: f32,
    /// Whether `scale_factor` is applied to every lineweight.
    pub apply_factor: bool,
    /// Custom lineweight display unit code as stored.
    pub custom_lineweight_display_units: u8,
    /// The table's effective lineweight list in millimetres.
    pub lineweights: Vec<f32>,
    /// CTB: entries in ACI order (`1..=255`). STB: named entries with `Normal`
    /// first, then ascending name order (the order acadrust itself writes).
    pub entries: Vec<PlotStyleEntryInspection>,
    /// What acadrust had to tolerate while reading the file (bad checksum,
    /// short length, a Windows code page); empty when the file read cleanly.
    pub load_warnings: Vec<String>,
}

/// Inspect one `.ctb`/`.stb` file's bytes read-only.
///
/// `file_name` may be a full path (the directory is dropped); its extension
/// selects CTB vs STB semantics, exactly like acadrust's own loader. The bytes
/// are parsed with `acadrust::plot_style::PlotStyleTable::from_bytes`, so a
/// real file's entries, metadata and tolerance warnings come from the library
/// and never from a heuristic.
pub fn inspect_plot_style_table(
    file_name: &str,
    bytes: &[u8],
) -> Result<PlotStyleTableInspection, String> {
    let trimmed = file_name.trim();
    let name = trimmed
        .rsplit(['/', '\\'])
        .next()
        .filter(|part| !part.is_empty());
    let Some(name) = name else {
        return Err(format!(
            "{PLOT_STYLE_UNSUPPORTED_FORMAT}: the plot style table path is empty"
        ));
    };
    let lower = name.to_ascii_lowercase();
    let is_stb = if lower.ends_with(".stb") {
        true
    } else if lower.ends_with(".ctb") {
        false
    } else {
        return Err(format!(
            "{PLOT_STYLE_UNSUPPORTED_FORMAT}: `{name}` is not a .ctb or .stb plot style table name"
        ));
    };
    if bytes.is_empty() {
        return Err(format!("{PLOT_STYLE_INVALID_FORMAT}: `{name}` is empty"));
    }
    check_header_type(name, is_stb, bytes)?;

    let table = PlotStyleTable::from_bytes(name, bytes)
        .map_err(|error| format!("{PLOT_STYLE_INVALID_FORMAT}: `{name}`: {error}"))?;
    // A file that inflates to text without any plot-style section is not a
    // plot style table (for example a zlib stream of arbitrary text). Accept a
    // real table: STB must name entries; CTB must carry at least one entry
    // that differs from the model default (modern files name every row, legacy
    // files may only set values).
    let has_entries = if is_stb {
        !table.named_entries.is_empty()
    } else {
        table
            .aci_entries
            .iter()
            .skip(1)
            .any(|entry| !entry_is_default(entry))
    };
    if !has_entries {
        return Err(format!(
            "{PLOT_STYLE_INVALID_FORMAT}: `{name}` has no plot_style table entries; it is not a CTB/STB plot style table"
        ));
    }
    Ok(project(name, &table))
}

/// The header's declared table type, checked against the file extension.
fn check_header_type(name: &str, is_stb: bool, bytes: &[u8]) -> Result<(), String> {
    const PREFIX: &[u8] = b"PIAFILEVERSION_2.0,";
    let declared = if bytes.starts_with(b"PIAFILEVERSION_2.0,CTBVER1,compress\r\npmzlibcodec") {
        Some("CTB")
    } else if bytes.starts_with(b"PIAFILEVERSION_2.0,STBVER1,compress\r\npmzlibcodec") {
        Some("STB")
    } else if bytes.starts_with(b"PIAFILEVERSION_2.0,TTBVER1,compress\r\npmzlibcodec") {
        Some("TTB")
    } else if bytes.starts_with(PREFIX) {
        return Err(format!(
            "{PLOT_STYLE_INVALID_FORMAT}: `{name}` has an unknown plot style table header"
        ));
    } else {
        // Legacy files carry no current header; acadrust reads them as raw
        // deflate/zlib. No type claim to cross-check.
        None
    };
    match (declared, is_stb) {
        (Some("CTB"), false) | (Some("STB" | "TTB"), true) | (None, _) => Ok(()),
        (Some(declared), _) => {
            let expected = if is_stb { "STB" } else { "CTB" };
            Err(format!(
                "{PLOT_STYLE_FORMAT_MISMATCH}: `{name}` is named as a {expected} table but its header declares {declared}VER1"
            ))
        }
    }
}

fn entry_is_default(entry: &PlotStyleEntry) -> bool {
    entry.name.is_empty()
        && entry.localized_name.is_empty()
        && entry.description.is_empty()
        && entry.color.is_none()
        && entry.lineweight == 0
        && entry.screening == 100
        && entry.color_policy == 1
        && entry.physical_pen_number == 0
        && entry.virtual_pen_number == 0
        && entry.linepattern_size == 0.5
        && entry.linetype == 31
        && entry.adaptive_linetype
        && entry.fill_style == 73
        && entry.end_style == 4
        && entry.join_style == 5
}

fn project(name: &str, table: &PlotStyleTable) -> PlotStyleTableInspection {
    let entries = if table.is_stb {
        let mut ordered: BTreeMap<&str, &PlotStyleEntry> = BTreeMap::new();
        for (key, entry) in &table.named_entries {
            ordered.insert(key.as_str(), entry);
        }
        let mut names: Vec<&str> = ordered.keys().copied().collect();
        names.sort_by_key(|key| (*key != "Normal", *key));
        names
            .into_iter()
            .filter_map(|key| ordered.get(key).map(|entry| (key, *entry)))
            .map(|(key, entry)| project_entry(table, None, key, entry))
            .collect()
    } else {
        (1u8..=255)
            .filter_map(|aci| {
                table
                    .aci_entries
                    .get(aci as usize)
                    .map(|entry| project_entry(table, Some(aci), &format!("Color_{aci}"), entry))
            })
            .collect()
    };
    PlotStyleTableInspection {
        name: name.to_string(),
        is_stb: table.is_stb,
        description: table.description.clone(),
        scale_factor: table.scale_factor,
        apply_factor: table.apply_factor,
        custom_lineweight_display_units: table.custom_lineweight_display_units,
        lineweights: table.lineweights.clone(),
        entries,
        load_warnings: table.load_warnings.clone(),
    }
}

fn project_entry(
    table: &PlotStyleTable,
    aci: Option<u8>,
    fallback_name: &str,
    entry: &PlotStyleEntry,
) -> PlotStyleEntryInspection {
    let name = if entry.name.is_empty() {
        fallback_name.to_string()
    } else {
        entry.name.clone()
    };
    let grayscale = entry.color_policy & 2 != 0;
    let resolved_color = match aci {
        Some(index) => table.resolve_color(index).map(unit_rgb_to_u8),
        None => entry.color.map(|rgb| {
            if grayscale {
                let [r, g, b] = rgb;
                let gray = (0.299 * f32::from(r) + 0.587 * f32::from(g) + 0.114 * f32::from(b))
                    .round()
                    .clamp(0.0, 255.0) as u8;
                [gray; 3]
            } else {
                rgb
            }
        }),
    };
    let lineweight_mm = match aci {
        Some(index) => table.resolve_lineweight(index),
        None => {
            if matches!(entry.lineweight, 0 | 255) {
                None
            } else {
                table
                    .lineweights
                    .get(entry.lineweight as usize - 1)
                    .copied()
                    .map(|weight| {
                        if table.apply_factor {
                            weight * table.scale_factor.max(0.0)
                        } else {
                            weight
                        }
                    })
            }
        }
    };
    let screening_factor = match aci {
        Some(index) => table.resolve_screening(index),
        None => entry.screening.min(100) as f32 / 100.0,
    };
    PlotStyleEntryInspection {
        aci,
        name,
        localized_name: entry.localized_name.clone(),
        description: entry.description.clone(),
        color: entry.color,
        resolved_color,
        lineweight: entry.lineweight,
        lineweight_mm,
        screening: entry.screening,
        screening_factor,
        color_policy: entry.color_policy,
        grayscale,
        physical_pen_number: entry.physical_pen_number,
        virtual_pen_number: entry.virtual_pen_number,
        linepattern_size: entry.linepattern_size,
        linetype: entry.linetype,
        adaptive_linetype: entry.adaptive_linetype,
        fill_style: entry.fill_style,
        end_style: entry.end_style,
        join_style: entry.join_style,
    }
}

fn unit_rgb_to_u8(rgb: [f32; 3]) -> [u8; 3] {
    [
        (rgb[0] * 255.0).round().clamp(0.0, 255.0) as u8,
        (rgb[1] * 255.0).round().clamp(0.0, 255.0) as u8,
        (rgb[2] * 255.0).round().clamp(0.0, 255.0) as u8,
    ]
}
