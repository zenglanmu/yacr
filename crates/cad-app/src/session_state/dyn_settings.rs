//! The seven dynamic-input preference tokens
//! (`DYNPIVIS`/`DYNPICOORDS`/`DYNPIFORMAT`/`DYNDIGRIP`/`DYNDIVIS`/`DYNTOOLTIPS`/
//! `DYNINFOTIPS`) as their own `impl SessionState` block.
//!
//! Every one of them is a **persisted preference** (the same `interaction.*`
//! leaves the host keeps in `preference.json`), so the host seeds these session
//! mirrors from the effective config on startup and after a document
//! replacement, and writes a changed mirror back through the settings path.
//! The command layer (`SETVAR`/`SYSVDLG` and the status projection) reads the
//! mirror; a write touches no drawing row, revision or history entry.
//!
//! | token | storage | default | domain |
//! |---|---|---|---|
//! | `DYNPIVIS` | `interaction.dynPiVis` | `1` | `0..=2` (`0` only while typing at a point prompt, `1` automatically at a point prompt, `2` always) |
//! | `DYNPICOORDS` | `interaction.dynPiCoords` | `0` | `0..=1` (`0` relative, `1` absolute) |
//! | `DYNPIFORMAT` | `interaction.dynPiFormat` | `0` | `0..=1` (`0` polar, `1` Cartesian) |
//! | `DYNDIGRIP` | `interaction.dynDigrip` | `31` | `0..=31` bitcode |
//! | `DYNDIVIS` | `interaction.dynDiVis` | `1` | `0..=2` |
//! | `DYNTOOLTIPS` | `interaction.dynTooltips` | `1` | `0..=1` |
//! | `DYNINFOTIPS` | `interaction.dynInfoTips` | `1` | `0..=1` |
//!
//! Only `DYNPIVIS` and `DYNPICOORDS` have a live consumer in this build (the
//! near-cursor overlay and the typed coordinate/direct-distance lane); the
//! other tokens are stored, reported and editable through `SETVAR`/`SYSVDLG`
//! without pretending a behaviour that is not wired.

#![allow(unused_imports, unused_macros)]
use super::*;

/// One dynamic-input preference system variable.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DynInputSetting {
    /// `DYNPIVIS`: when pointer input is displayed.
    PiVis,
    /// `DYNPICOORDS`: relative (`0`) or absolute (`1`) second/next point.
    PiCoords,
    /// `DYNPIFORMAT`: polar (`0`) or Cartesian (`1`) second/next point.
    PiFormat,
    /// `DYNDIGRIP`: which dynamic dimensions are shown while stretching grips.
    DiGrip,
    /// `DYNDIVIS`: how many dynamic dimensions are shown while stretching grips.
    DiVis,
    /// `DYNTOOLTIPS`: which tooltips follow the tooltip appearance settings.
    Tooltips,
    /// `DYNINFOTIPS`: whether the Shift/Ctrl grip tips are shown.
    InfoTips,
}

impl DynInputSetting {
    /// Every token, in the sysvar report order.
    pub const ALL: [Self; 7] = [
        Self::PiVis,
        Self::PiCoords,
        Self::PiFormat,
        Self::DiGrip,
        Self::DiVis,
        Self::Tooltips,
        Self::InfoTips,
    ];

    /// The stable system-variable name.
    pub const fn name(self) -> &'static str {
        match self {
            Self::PiVis => "DYNPIVIS",
            Self::PiCoords => "DYNPICOORDS",
            Self::PiFormat => "DYNPIFORMAT",
            Self::DiGrip => "DYNDIGRIP",
            Self::DiVis => "DYNDIVIS",
            Self::Tooltips => "DYNTOOLTIPS",
            Self::InfoTips => "DYNINFOTIPS",
        }
    }

    /// The documented initial value.
    pub const fn default_value(self) -> u8 {
        match self {
            Self::PiVis => 1,
            Self::PiCoords => 0,
            Self::PiFormat => 0,
            Self::DiGrip => 31,
            Self::DiVis => 1,
            Self::Tooltips => 1,
            Self::InfoTips => 1,
        }
    }

    /// The inclusive upper bound; every token accepts `0..=max`.
    pub const fn max_value(self) -> u8 {
        match self {
            Self::PiVis | Self::DiVis => 2,
            Self::PiCoords | Self::PiFormat | Self::Tooltips | Self::InfoTips => 1,
            Self::DiGrip => 31,
        }
    }

    /// The human-readable domain (`0..=2`), for stable refusal messages.
    pub const fn range_text(self) -> &'static str {
        match self {
            Self::PiVis | Self::DiVis => "0..=2",
            Self::PiCoords | Self::PiFormat | Self::Tooltips | Self::InfoTips => "0..=1",
            Self::DiGrip => "0..=31",
        }
    }

    /// Resolve one system-variable name (case-insensitive) to its token.
    pub fn from_name(name: &str) -> Option<Self> {
        let name = name.trim();
        Self::ALL
            .into_iter()
            .find(|setting| setting.name().eq_ignore_ascii_case(name))
    }

    /// Parse one value: ASCII digits only, one token, `0..=max`; no clamp.
    pub fn parse_value(self, text: &str) -> Option<u8> {
        let trimmed = text.trim();
        if trimmed.is_empty() || !trimmed.bytes().all(|byte| byte.is_ascii_digit()) {
            return None;
        }
        trimmed
            .parse::<u32>()
            .ok()
            .filter(|value| *value <= u32::from(self.max_value()))
            .map(|value| value as u8)
    }

    /// Read this token from a stored set.
    pub const fn get(self, settings: &DynInputSettings) -> u8 {
        match self {
            Self::PiVis => settings.pi_vis,
            Self::PiCoords => settings.pi_coords,
            Self::PiFormat => settings.pi_format,
            Self::DiGrip => settings.digrip,
            Self::DiVis => settings.di_vis,
            Self::Tooltips => settings.tooltips,
            Self::InfoTips => settings.info_tips,
        }
    }

    /// Store a validated value into a set.
    pub const fn set(self, settings: &mut DynInputSettings, value: u8) {
        match self {
            Self::PiVis => settings.pi_vis = value,
            Self::PiCoords => settings.pi_coords = value,
            Self::PiFormat => settings.pi_format = value,
            Self::DiGrip => settings.digrip = value,
            Self::DiVis => settings.di_vis = value,
            Self::Tooltips => settings.tooltips = value,
            Self::InfoTips => settings.info_tips = value,
        }
    }
}

/// The seven dynamic-input preference values as one copyable session block.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DynInputSettings {
    /// `DYNPIVIS` (default `1`).
    pub pi_vis: u8,
    /// `DYNPICOORDS` (default `0`).
    pub pi_coords: u8,
    /// `DYNPIFORMAT` (default `0`).
    pub pi_format: u8,
    /// `DYNDIGRIP` (default `31`).
    pub digrip: u8,
    /// `DYNDIVIS` (default `1`).
    pub di_vis: u8,
    /// `DYNTOOLTIPS` (default `1`).
    pub tooltips: u8,
    /// `DYNINFOTIPS` (default `1`).
    pub info_tips: u8,
}

impl Default for DynInputSettings {
    fn default() -> Self {
        Self {
            pi_vis: DynInputSetting::PiVis.default_value(),
            pi_coords: DynInputSetting::PiCoords.default_value(),
            pi_format: DynInputSetting::PiFormat.default_value(),
            digrip: DynInputSetting::DiGrip.default_value(),
            di_vis: DynInputSetting::DiVis.default_value(),
            tooltips: DynInputSetting::Tooltips.default_value(),
            info_tips: DynInputSetting::InfoTips.default_value(),
        }
    }
}

impl DynInputSettings {
    /// Read one token's value.
    pub const fn get(&self, setting: DynInputSetting) -> u8 {
        setting.get(self)
    }
}

/// Parse `SETVAR`/`SYSVDLG` text for one of the seven names, or `None` when the
/// name is not one of them or the value is outside its closed domain.
pub fn parse_dyn_input_setting(name: &str, text: &str) -> Option<u8> {
    DynInputSetting::from_name(name)?.parse_value(text)
}

impl SessionState {
    /// The current dynamic-input preference mirror (defaults until seeded).
    pub fn dyn_input_settings(&self) -> DynInputSettings {
        self.dyn_settings
    }

    /// Read one dynamic-input preference token.
    pub fn dyn_input_setting(&self, setting: DynInputSetting) -> u8 {
        setting.get(&self.dyn_settings)
    }

    /// Set one dynamic-input preference token through the session mirror.
    ///
    /// Out-of-domain values are an explicit refusal, never clamped.
    pub fn set_dyn_input_setting(&mut self, setting: DynInputSetting, value: u8) -> CadResult<()> {
        if value > setting.max_value() {
            return Err(CadError::InvalidInput(format!(
                "dyn.input_value: {} needs one integer in {}, got {value}",
                setting.name(),
                setting.range_text()
            )));
        }
        setting.set(&mut self.dyn_settings, value);
        Ok(())
    }

    /// Replace the session mirror wholesale (host seeding from the effective
    /// preference, document replacement, or a rolled-back persistence sync).
    pub fn set_dyn_input_settings(&mut self, settings: DynInputSettings) {
        self.dyn_settings = settings;
    }

    /// The effective `DYNPICOORDS` (`0` relative, `1` absolute).
    pub fn dyn_pi_coords(&self) -> u8 {
        self.dyn_settings.pi_coords
    }
}
