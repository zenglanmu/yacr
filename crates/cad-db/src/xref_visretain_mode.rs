//! `VISRETAINMODE`: which xref-dependent layer properties are reloaded from the
//! referenced drawing when the host drawing's `VISRETAIN` is `1`.
//!
//! The variable is a bitcode saved with the user's preferences (initial `0`).
//! A set bit makes the next xref attach/reload take that **one** property from
//! the referenced layer while every other property keeps the host's value.
//! `VISRETAIN = 0` ignores the mask and replaces all properties (existing
//! behavior). Bit `1024` (Description) is inside the accepted `0..=2047` domain
//! but this database has no layer description field, so it changes nothing.
//!
//! `VISRETAINMODE` is a user preference, never a `.ymodel` / DXF drawing
//! field; this module only owns the bit table, the strict value grammar and the
//! per-property merge used by both the open-time splice and the runtime merge
//! plan.

use crate::LayerAttributes;

/// On/Off synchronized (bit 0).
pub const VISRETAINMODE_ON_OFF: u16 = 1;
/// Freeze/Thaw synchronized (bit 1).
pub const VISRETAINMODE_FREEZE_THAW: u16 = 2;
/// Lock/Unlock synchronized (bit 2).
pub const VISRETAINMODE_LOCK_UNLOCK: u16 = 4;
/// Plot/No Plot synchronized (bit 3).
pub const VISRETAINMODE_PLOT: u16 = 8;
/// Color synchronized (bit 4).
pub const VISRETAINMODE_COLOR: u16 = 16;
/// Linetype synchronized (bit 5).
pub const VISRETAINMODE_LINETYPE: u16 = 32;
/// Lineweight synchronized (bit 6).
pub const VISRETAINMODE_LINEWEIGHT: u16 = 64;
/// Transparency synchronized (bit 7).
pub const VISRETAINMODE_TRANSPARENCY: u16 = 128;
/// Plot style synchronized (bit 8).
pub const VISRETAINMODE_PLOT_STYLE: u16 = 256;
/// New VP Freeze synchronized (bit 9).
pub const VISRETAINMODE_NEW_VP_FREEZE: u16 = 512;
/// Description synchronized (bit 10): accepted in the mask, no layer field to
/// merge in this database.
pub const VISRETAINMODE_DESCRIPTION: u16 = 1024;

/// The greatest accepted bitcode value (`0..=2047`, the 11 defined bits).
pub const VISRETAINMODE_MAX: u16 = 2047;
/// The bits consumed by the layer table (all except `DESCRIPTION`).
pub const VISRETAINMODE_SUPPORTED_MASK: u16 = 1023;

/// Strict `VISRETAINMODE` grammar: one ASCII-digit integer in `0..=2047`.
///
/// Every other shape (`2048`, `-1`, `1.0`, `ON`, empty) is refused by returning
/// `None`; nothing is clamped.
pub fn parse_visretainmode(text: &str) -> Option<u16> {
    let trimmed = text.trim();
    if trimmed.is_empty() || !trimmed.bytes().all(|byte| byte.is_ascii_digit()) {
        return None;
    }
    trimmed
        .parse::<u32>()
        .ok()
        .filter(|value| *value <= u32::from(VISRETAINMODE_MAX))
        .map(|value| value as u16)
}

/// Merge the host and source attributes of one existing xref-dependent layer
/// according to `mode`.
///
/// A set bit copies that one property from `source`; an unset bit keeps the
/// host value. `xref_dependent` is always `true` (the row is an xref layer) and
/// the returned visibility feeds [`crate::Layer::visible`]. The description bit
/// has no field here. The caller keeps the host `LayerId` and name and is
/// responsible for replacing the row in place.
pub fn merge_xref_layer_attributes(
    host_attributes: &LayerAttributes,
    host_visible: bool,
    source_attributes: &LayerAttributes,
    mode: u16,
) -> (LayerAttributes, bool) {
    let mut merged = host_attributes.clone();
    merged.xref_dependent = true;
    if mode & VISRETAINMODE_ON_OFF != 0 {
        merged.off = source_attributes.off;
    }
    if mode & VISRETAINMODE_FREEZE_THAW != 0 {
        merged.frozen = source_attributes.frozen;
    }
    if mode & VISRETAINMODE_LOCK_UNLOCK != 0 {
        merged.locked = source_attributes.locked;
    }
    if mode & VISRETAINMODE_PLOT != 0 {
        merged.plottable = source_attributes.plottable;
    }
    if mode & VISRETAINMODE_COLOR != 0 {
        merged.color = source_attributes.color.clone();
    }
    if mode & VISRETAINMODE_LINETYPE != 0 {
        merged.linetype = source_attributes.linetype.clone();
    }
    if mode & VISRETAINMODE_LINEWEIGHT != 0 {
        merged.lineweight = source_attributes.lineweight;
    }
    if mode & VISRETAINMODE_TRANSPARENCY != 0 {
        merged.opacity = source_attributes.opacity;
    }
    if mode & VISRETAINMODE_PLOT_STYLE != 0 {
        merged.plot_style = source_attributes.plot_style.clone();
    }
    if mode & VISRETAINMODE_NEW_VP_FREEZE != 0 {
        merged.frozen_in_new_viewport = source_attributes.frozen_in_new_viewport;
    }
    // Visible is derived from On/Off and Freeze/Thaw. When neither bit reloads,
    // the host row's own visibility is kept verbatim so a legacy row whose
    // flags and visible field disagree is never silently rewritten.
    let visible = if mode & (VISRETAINMODE_ON_OFF | VISRETAINMODE_FREEZE_THAW) == 0 {
        host_visible
    } else {
        merged.is_visible()
    };
    (merged, visible)
}
