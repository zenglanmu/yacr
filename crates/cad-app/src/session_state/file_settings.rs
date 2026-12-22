//! The session half of the file-level `.ymodel` settings.
//!
//! AutoCAD 2024 saves `SNAPUNIT`, `GRID`, `SNAP`, `ORTHO`, `TEXTSIZE`,
//! `WIPEOUTFRAME`, `CVPORT`, `ELEV`, `CECOLOR`, `CELTYPE`, `CELWEIGHT`,
//! `CETRANSPARENCY`, `TEXTSTYLE`, the four stored-only Layer Settings
//! (`LAYEREVAL`, `LAYERNOTIFY`, `VISRETAIN`, `XREFOVERRIDE`) and the named UCS
//! table **in the drawing**.
//! This build keeps them on [`SessionState`] while a document is open (the
//! live owner) and writes/reads them through the `.ymodel` header
//! (`document.json` → `variables.file_settings` / `variables.named_ucs`):
//!
//! * [`HostController::capture_snapshot_input`] carries the session values and
//!   [`crate::host::SnapshotInput::build`] writes them into the snapshot header;
//! * [`HostController::install_snapshot`] restores them after the session is
//!   rebuilt from the archive.
//!
//! The registry-level `OSMODE`/`QPMODE`/`QPLOCATION` and the not-saved
//! `FSMODE`/`EXPLMODE`/`EXPMODE` stay session-only and are not persisted here.

use super::*;

impl SessionState {
    /// The live file-level settings in the header block shape.
    pub(crate) fn persisted_file_settings(&self) -> cad_db::DocumentFileSettings {
        let text_size = match self.tool_parameter(ToolParameter::TextHeight) {
            ToolValue::Number(height) => height,
            // `TextHeight` is always a number after validation; the fallback is
            // the documented project default, never a fabricated user value.
            ToolValue::Flag(_) => crate::draw_tool::TEXT_DEFAULT_HEIGHT,
        };
        cad_db::DocumentFileSettings {
            snap_unit: self.snap_spacing,
            grid: self.grid_enabled,
            snap: self.snap_grid_enabled,
            ortho: self.ortho_enabled,
            text_size,
            wipeout_frame: self.drafting_extras.wipeout_frames().value(),
            cvport: self.viewport_markers.iter().collect(),
            elev: self.drafting_extras.elev(),
            current_color: self.drafting_extras.current_color(),
            current_linetype: self.drafting_extras.current_linetype().to_string(),
            current_lineweight: self.drafting_extras.current_lineweight().to_string(),
            current_transparency: self.drafting_extras.current_transparency().to_string(),
            current_text_style: self.drafting_extras.current_text_style().to_string(),
            layereval: self.layer_drawing.layereval,
            layernotify: self.layer_drawing.layernotify,
            visretain: self.layer_drawing.visretain,
            xrefoverride: self.layer_drawing.xrefoverride,
        }
    }

    /// The named UCS table in the header row shape (definition order).
    pub(crate) fn persisted_named_ucs(&self) -> Vec<cad_db::NamedUcsEntry> {
        self.ucs
            .named()
            .iter()
            .map(|row| cad_db::NamedUcsEntry {
                name: row.name.clone(),
                plane: row.plane,
            })
            .collect()
    }

    /// Install the file-level settings decoded from a `.ymodel` archive.
    ///
    /// The header codec has already validated every value, so this restore
    /// bypasses command authorization and Viewer/Work gates: opening a drawing
    /// must not depend on the current session mode.
    pub(crate) fn restore_file_settings(&mut self, settings: &cad_db::DocumentFileSettings) {
        self.grid_enabled = settings.grid;
        self.snap_grid_enabled = settings.snap;
        self.snap_spacing = settings.snap_unit;
        self.ortho_enabled = settings.ortho;
        self.tool_parameters.set(
            ToolParameter::TextHeight,
            ToolValue::Number(settings.text_size),
        );
        self.drafting_extras.set_wipeout_frames(
            WipeoutFrames::from_number(i64::from(settings.wipeout_frame))
                .unwrap_or(WipeoutFrames::On),
        );
        // Rebuild the marker map from the archive: a layout with no stored
        // marker stays absent, and model space gains nothing fabricated.
        self.viewport_markers = ViewportMarkers::default();
        for (layout, index) in &settings.cvport {
            self.viewport_markers.set_current(*layout, *index);
        }
        // The codec validated finiteness/range; these setters cannot refuse.
        let _ = self.drafting_extras.set_elev(settings.elev);
        let _ = self
            .drafting_extras
            .set_current_color(settings.current_color);
        self.drafting_extras
            .set_current_linetype(settings.current_linetype.clone());
        self.drafting_extras
            .set_current_lineweight(settings.current_lineweight.clone());
        self.drafting_extras
            .set_current_transparency(settings.current_transparency.clone());
        self.drafting_extras
            .set_current_text_style(settings.current_text_style.clone());
        self.layer_drawing = LayerDrawingSettings {
            layereval: settings.layereval,
            layernotify: settings.layernotify,
            visretain: settings.visretain,
            xrefoverride: settings.xrefoverride,
        };
    }

    /// Install the named UCS table decoded from a `.ymodel` archive.
    pub(crate) fn restore_named_ucs(&mut self, rows: Vec<cad_db::NamedUcsEntry>) {
        self.ucs.install_named(
            rows.into_iter()
                .map(|row| NamedUcs {
                    name: row.name,
                    plane: row.plane,
                })
                .collect(),
        );
    }
}
