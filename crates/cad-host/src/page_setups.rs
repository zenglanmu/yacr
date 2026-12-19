//! The named page-setup library read: the bounded drawing-level library.
//!
//! Host content only: the projection walks the session's bounded
//! [`cad_app::PageSetupLibrary`] store and never mutates it. The library is
//! persisted with the drawing (`document.json` → `variables.page_setups`), so an
//! opened archive lists the page setups it saved; the read itself writes
//! nothing. The store exists even with no drawing open, so no document is an
//! empty list with the real cap (`32`), never an error; a carrier with no seam
//! still answers the kind's own refusal at the wire layer.
//!
//! Every field is real stored data: the paper name/dimensions, the margins, the
//! custom scale, the rotation, the plot area and the paper unit come from what
//! the page setup itself carries, never from the active layout.

use super::HostCore;

/// One stored named page setup the Page Setup Manager and the Plot dialog list.
#[derive(Debug, Clone, PartialEq)]
pub struct PageSetupSummary {
    /// Stored name, trimmed.
    pub name: String,
    /// Paper-size name exactly as stored (a printed name may contain spaces).
    pub paper_size_name: String,
    /// Physical paper width in `paper_units`.
    pub paper_width: f64,
    /// Physical paper height in `paper_units`.
    pub paper_height: f64,
    /// Unprintable margins, in the paper's own units.
    pub margin_left: f64,
    pub margin_bottom: f64,
    pub margin_right: f64,
    pub margin_top: f64,
    /// Rotation as one of the four quarter turns in degrees.
    pub rotation: i16,
    /// Custom scale numerator.
    pub scale_numerator: f64,
    /// Custom scale denominator.
    pub scale_denominator: f64,
    /// Plot-area token (`layout`, `extents`, `limits`, `view`, `window`,
    /// `display`).
    pub plot_type: String,
    /// Paper-unit token (`mm`, `in`, `px`).
    pub paper_units: String,
}

/// The stored named page setups plus the store's fixed cap.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PageSetupList {
    /// Entries in save order (oldest first).
    pub setups: Vec<PageSetupSummary>,
    /// The maximum number of entries the store retains.
    pub cap: u32,
}

impl HostCore {
    /// The session's named page-setup library and the store cap.
    ///
    /// The library is session state and exists even before a drawing is opened:
    /// no document answers an empty list with the real cap, never an error.
    pub fn page_setups(&self) -> PageSetupList {
        let controller = self.controller.borrow();
        let store = &controller.session.page_setups;
        PageSetupList {
            setups: store
                .setups()
                .map(|setup| PageSetupSummary {
                    name: setup.name.clone(),
                    paper_size_name: setup.paper_size_name.clone(),
                    paper_width: setup.paper_width,
                    paper_height: setup.paper_height,
                    margin_left: setup.margins.left,
                    margin_bottom: setup.margins.bottom,
                    margin_right: setup.margins.right,
                    margin_top: setup.margins.top,
                    rotation: setup.rotation.to_degrees() as i16,
                    scale_numerator: setup.scale_numerator,
                    scale_denominator: setup.scale_denominator,
                    plot_type: cad_db::plot_type_token(setup.plot_type).to_string(),
                    paper_units: cad_db::paper_units_token(setup.paper_units).to_string(),
                })
                .collect(),
            cap: store.cap() as u32,
        }
    }
}
