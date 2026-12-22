#![allow(unused_imports, unused_macros)]
use super::*;

impl PlotRotation {
    /// Rotation angle in degrees, counter-clockwise.
    pub fn to_degrees(self) -> f64 {
        match self {
            PlotRotation::None => 0.0,
            PlotRotation::Degrees90 => 90.0,
            PlotRotation::Degrees180 => 180.0,
            PlotRotation::Degrees270 => 270.0,
        }
    }
}
/// Unit of the stored paper dimensions.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum PlotPaperUnits {
    #[default]
    Millimeters,
    Inches,
    Pixels,
}
/// Which region of the drawing a plot settings record targets.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum PlotType {
    LastScreenDisplay,
    Extents,
    Limits,
    View,
    #[default]
    Window,
    Layout,
}
/// Unprintable margins of the sheet, in the paper's own units.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct PlotMargins {
    pub left: f64,
    pub bottom: f64,
    pub right: f64,
    pub top: f64,
}
impl PlotMargins {
    pub fn uniform(margin: f64) -> Self {
        PlotMargins {
            left: margin,
            bottom: margin,
            right: margin,
            top: margin,
        }
    }

    pub fn is_zero(&self) -> bool {
        self.left == 0.0 && self.bottom == 0.0 && self.right == 0.0 && self.top == 0.0
    }

    pub fn horizontal_total(&self) -> f64 {
        self.left + self.right
    }

    pub fn vertical_total(&self) -> f64 {
        self.top + self.bottom
    }
}
/// Where a [`PlotSettingsRecord`]'s values came from.
///
/// This is the honest provenance the UI/CLI surface: a `DefaultPage` record was
/// not read from the drawing, so no exactness is claimed for its values.
#[derive(Debug, Clone, PartialEq)]
pub enum PlotProvenance {
    /// Read from a PLOTSETTINGS object or the layout's embedded plot data.
    Imported,
    /// Authored at runtime by this build (`PAGESETUP`, `PSETUPIN`,
    /// `LAYOUTWIZARD`): the values were written deliberately, not read from the
    /// file and not a fallback.
    Authored,
    /// No plot settings were present; the page is an explicit fallback.
    DefaultPage {
        /// Machine-stable reason the fallback was used.
        reason: String,
    },
}
/// Plot configuration for one paper-space layout.
///
/// Every field is optional at the database level: an absent record is reported
/// by [`crate::DrawingDatabase::plot_settings_for`] as an explicit default page,
/// never as a guessed vendor configuration.
#[derive(Debug, Clone, PartialEq)]
pub struct PlotSettingsRecord {
    /// Layout this configuration belongs to.
    pub layout: LayoutId,
    /// Paper-size name as stored in the drawing (may be empty).
    pub paper_size_name: String,
    /// Physical paper width in `paper_units` (0 means unknown/not read).
    pub paper_width: f64,
    /// Physical paper height in `paper_units` (0 means unknown/not read).
    pub paper_height: f64,
    pub margins: PlotMargins,
    pub rotation: PlotRotation,
    /// Custom scale numerator (model units per paper unit for a model plot).
    pub scale_numerator: f64,
    /// Custom scale denominator.
    pub scale_denominator: f64,
    pub plot_type: PlotType,
    pub paper_units: PlotPaperUnits,
    /// Stored printer/plotter device name (`printer_name`/`plot_printer_name`
    /// on import), when the drawing carries a non-default one.
    ///
    /// Read-only provenance: this build applies no device or PC3 configuration
    /// and never inventories a plotter. `None` means the file named no device;
    /// the serialized row omits the key so an ordinary document keeps its lower
    /// minor tier.
    pub device_name: Option<String>,
    /// Stored plot style sheet name (`current_style_sheet`/`plot_style_sheet` on
    /// import), when non-default.
    ///
    /// Read-only provenance: no CTB/STB pen assignments are applied when
    /// plotting, and a non-default name is reported as unsupported on import.
    /// `None` means no table was named; the row omits the key at its default.
    pub plot_style_sheet: Option<String>,
    /// Named page setup this layout is currently bound to (`page_setup_name` on
    /// the row), when a named setup from the drawing's library was applied.
    ///
    /// `None` means the layout stores no name-to-layout binding: its values are
    /// authored/imported on their own (or the document predates the binding).
    /// The row omits the key at its default so an ordinary document keeps its
    /// lower minor tier; a present value must be a valid stored page-setup name.
    pub page_setup_name: Option<String>,
    /// Whether these values were read from the file or are a documented default.
    pub provenance: PlotProvenance,
}
impl PlotSettingsRecord {
    /// The size of the already-rotated sheet, in paper units.
    ///
    /// A 90°/270° rotation swaps the sheet's width and height, matching how the
    /// plot surface is presented to the printer.
    pub fn rotated_size(&self) -> (f64, f64) {
        match self.rotation {
            PlotRotation::Degrees90 | PlotRotation::Degrees270 => {
                (self.paper_height, self.paper_width)
            }
            _ => (self.paper_width, self.paper_height),
        }
    }
}
