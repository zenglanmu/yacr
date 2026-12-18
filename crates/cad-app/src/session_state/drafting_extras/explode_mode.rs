#![allow(unused_imports, unused_macros)]
use super::*;

impl DraftingExtras {
    /// `EXPLMODE`: whether EXPLODE decomposes non-uniformly scaled INSERTs.
    pub fn explode_mode(&self) -> bool {
        self.explode_mode
    }

    /// Store the `EXPLMODE` answer (session-only; nothing is written).
    pub fn set_explode_mode(&mut self, value: bool) {
        self.explode_mode = value;
    }

    pub fn qtext(&self) -> bool {
        self.qtext
    }

    pub fn fill(&self) -> bool {
        self.fill
    }

    pub fn tframes(&self) -> bool {
        self.tframes
    }

    pub fn regenauto(&self) -> bool {
        self.regenauto
    }

    pub fn isodraft(&self) -> bool {
        self.isodraft
    }

    /// The session `DRAGMODE` flag (default ON).
    pub fn dragmode(&self) -> bool {
        self.dragmode
    }

    /// The session object-snap aperture token (default 10).
    pub fn aperture(&self) -> u32 {
        self.aperture
    }

    /// Whether `APERTURE <n>` set the token (see the field docs).
    pub fn aperture_explicit(&self) -> bool {
        self.aperture_explicit
    }

    /// Set the session aperture token from a validated `APERTURE <n>` line.
    ///
    /// Validation (whole pixels inside `ViewAperture::RANGE`) is the command
    /// layer's job; this records that the token is now explicit, which is what
    /// makes it authoritative over `view.aperture.sizePixels`.
    pub fn set_aperture(&mut self, value: u32) {
        self.aperture = value;
        self.aperture_explicit = true;
    }

    /// The session isometric-plane token (default `Left`).
    pub fn isoplane(&self) -> IsoPlane {
        self.isoplane
    }

    /// The session `HIGHLIGHTNEW` flag (default ON).
    pub fn highlightnew(&self) -> bool {
        self.highlightnew
    }

    /// The session `TRAYSETTINGS` flag (default ON).
    ///
    /// The chrome's status-bar tray follows it (`cad_status.traySettings`), and
    /// the Tray Settings surface toggles this very flag.
    pub fn traysettings(&self) -> bool {
        self.traysettings
    }

    /// Whether the session text screen is open (`TEXTSCR`/`GRAPHSCR`).
    ///
    /// The chrome's text-screen surface shows the session command history while
    /// this is set (`cad_status.textScreen`).
    pub fn text_screen(&self) -> bool {
        self.text_screen
    }

    /// Whether a find includes block/xref text (`FINDINCLUDE`).
    pub fn find_include(&self) -> bool {
        self.find_include
    }

    /// Whether a find compares case-sensitively (`FINDMATCH`).
    ///
    /// `-FIND`/`FIND` read it for the report **and** the replacement: ON compares
    /// exact bytes, OFF (the default) compares ASCII case-insensitively.
    pub fn find_match_case(&self) -> bool {
        self.find_match_case
    }

    /// The session revision-cloud arc-length token (default 15).
    pub fn revcloud_arc_length(&self) -> f64 {
        self.revcloud_arc_length
    }

    /// The session `WIPEOUTFRAME` state (default ON).
    pub fn wipeout_frames(&self) -> WipeoutFrames {
        self.wipeout_frames
    }

    /// Store the session `WIPEOUTFRAME` state.
    pub fn set_wipeout_frames(&mut self, value: WipeoutFrames) {
        self.wipeout_frames = value;
    }

    /// The session `ATTDISP` display mode (default [`crate::AttributeDisplayMode::Normal`]).
    ///
    /// This is a **display setting** (ADR-0055 D6): the representation lane
    /// reads it when it expands a block reference's values. It is never written
    /// to the drawing, never bumps the revision and records no undo step.
    pub fn attribute_display(&self) -> crate::AttributeDisplayMode {
        self.attdisp
    }

    /// Whether attributes are drawn at all (`Normal`/`On` yes, `Off` no).
    ///
    /// This is the historical boolean view of the token; a caller that needs to
    /// distinguish "visible values only" from "every value including invisible
    /// ones" reads [`Self::attribute_display`].
    pub fn attdisp(&self) -> bool {
        self.attdisp != crate::AttributeDisplayMode::Off
    }

    /// The session drawing-log token (default OFF, shared by `DWGLOG`,
    /// `LOGFILEON` and `LOGFILEOFF`).
    ///
    /// This build writes no log file, so the token exists only so a caller can
    /// see that the commands were received; the handler says exactly that.
    pub fn dwglog(&self) -> bool {
        self.dwglog
    }

    pub fn set_qtext(&mut self, value: bool) {
        self.qtext = value;
    }

    pub fn set_fill(&mut self, value: bool) {
        self.fill = value;
    }

    pub fn body_edges(&self) -> bool {
        self.body_edges
    }

    pub fn toggle_body_edges(&mut self) -> bool {
        self.body_edges = !self.body_edges;
        self.body_edges
    }

    pub fn edge_color(&self) -> Option<[u8; 3]> {
        self.edge_color
    }

    pub fn set_edge_color(&mut self, color: Option<[u8; 3]>) {
        self.edge_color = color;
    }

    pub fn set_tframes(&mut self, value: bool) {
        self.tframes = value;
    }

    pub fn set_regenauto(&mut self, value: bool) {
        self.regenauto = value;
    }

    pub fn set_isodraft(&mut self, value: bool) {
        self.isodraft = value;
    }

    /// Set the session `DRAGMODE` flag.
    pub fn set_dragmode(&mut self, value: bool) {
        self.dragmode = value;
    }

    /// Set the session isometric-plane token.
    pub fn set_isoplane(&mut self, value: IsoPlane) {
        self.isoplane = value;
    }

    /// Set the session `HIGHLIGHTNEW` flag.
    pub fn set_highlightnew(&mut self, value: bool) {
        self.highlightnew = value;
    }

    /// Set the session `TRAYSETTINGS` flag.
    pub fn set_traysettings(&mut self, value: bool) {
        self.traysettings = value;
    }

    /// Set the session text-screen token (`TEXTSCR` = true, `GRAPHSCR` = false).
    pub fn set_text_screen(&mut self, value: bool) {
        self.text_screen = value;
    }

    /// Set the session `FINDINCLUDE` flag.
    pub fn set_find_include(&mut self, value: bool) {
        self.find_include = value;
    }

    /// Set the session `FINDMATCH` case-sensitivity flag.
    pub fn set_find_match_case(&mut self, value: bool) {
        self.find_match_case = value;
    }

    /// Set the session revision-cloud arc-length token.
    pub fn set_revcloud_arc_length(&mut self, value: f64) {
        self.revcloud_arc_length = value;
    }

    /// Flip `QTEXT` and return the new state.
    pub fn toggle_qtext(&mut self) -> bool {
        self.qtext = !self.qtext;
        self.qtext
    }

    /// Flip `FILL` and return the new state.
    pub fn toggle_fill(&mut self) -> bool {
        self.fill = !self.fill;
        self.fill
    }

    /// Flip `TFRAMES` and return the new state.
    pub fn toggle_tframes(&mut self) -> bool {
        self.tframes = !self.tframes;
        self.tframes
    }

    /// Flip `REGENAUTO` and return the new state.
    pub fn toggle_regenauto(&mut self) -> bool {
        self.regenauto = !self.regenauto;
        self.regenauto
    }

    /// Flip `ISODRAFT` and return the new state.
    pub fn toggle_isodraft(&mut self) -> bool {
        self.isodraft = !self.isodraft;
        self.isodraft
    }

    /// Flip `DRAGMODE` and return the new state.
    pub fn toggle_dragmode(&mut self) -> bool {
        self.dragmode = !self.dragmode;
        self.dragmode
    }

    /// Flip `HIGHLIGHTNEW` and return the new state.
    pub fn toggle_highlightnew(&mut self) -> bool {
        self.highlightnew = !self.highlightnew;
        self.highlightnew
    }

    /// Flip `TRAYSETTINGS` and return the new state.
    pub fn toggle_traysettings(&mut self) -> bool {
        self.traysettings = !self.traysettings;
        self.traysettings
    }

    /// Flip `FINDINCLUDE` and return the new state.
    pub fn toggle_find_include(&mut self) -> bool {
        self.find_include = !self.find_include;
        self.find_include
    }

    /// Flip `FINDMATCH` and return the new state.
    pub fn toggle_find_match_case(&mut self) -> bool {
        self.find_match_case = !self.find_match_case;
        self.find_match_case
    }

    /// Advance the isometric plane token and return the new plane.
    pub fn cycle_isoplane(&mut self) -> IsoPlane {
        self.isoplane = self.isoplane.next();
        self.isoplane
    }

    /// Set the `ATTDISP` display mode and return it.
    pub fn set_attribute_display(
        &mut self,
        mode: crate::AttributeDisplayMode,
    ) -> crate::AttributeDisplayMode {
        self.attdisp = mode;
        self.attdisp
    }

    /// Toggle the bare `ATTDISP` form between `Normal` and `Off`.
    ///
    /// AutoCAD's bare command prompts for `Normal/On/Off`; this build has no
    /// in-command prompt, so the payload-free line is the visibility toggle that
    /// a ribbon button can perform. The typed line sets all three modes.
    pub fn toggle_attdisp(&mut self) -> crate::AttributeDisplayMode {
        self.attdisp = match self.attdisp {
            crate::AttributeDisplayMode::Off => crate::AttributeDisplayMode::Normal,
            crate::AttributeDisplayMode::Normal | crate::AttributeDisplayMode::On => {
                crate::AttributeDisplayMode::Off
            }
        };
        self.attdisp
    }

    /// Set the session drawing-log token (`LOGFILEON` = true, `LOGFILEOFF` =
    /// false).
    pub fn set_dwglog(&mut self, value: bool) {
        self.dwglog = value;
    }

    /// Flip the `DWGLOG` token and return the new state.
    pub fn toggle_dwglog(&mut self) -> bool {
        self.dwglog = !self.dwglog;
        self.dwglog
    }

    /// The session `ELEV` elevation token (default 0.0).
    ///
    /// Consumed by the shared create funnel (`app_drawing::elevation`): every
    /// entity a create command inserts is offset in z by this token, so the token
    /// is AutoCAD's "current elevation for new objects". A command write is
    /// session state only; the host snapshot saves it in
    /// `variables.file_settings`.
    pub fn elev(&self) -> f64 {
        self.elev
    }

    /// Set the session `ELEV` token (`ELEV <height>` / `SETVAR ELEV <height>`).
    ///
    /// Only a **finite** height is stored: a NaN/infinite value would poison every
    /// created coordinate, so it is refused by name (`elev.invalid_value`) rather
    /// than clamped. A command write records no database write, revision bump,
    /// history entry or undo step; the host snapshot saves it in
    /// `variables.file_settings`.
    pub fn set_elev(&mut self, value: f64) -> crate::CadResult<()> {
        if !value.is_finite() {
            return Err(crate::CadError::InvalidInput(format!(
                "elev.invalid_value: the ELEV height must be finite, got {value}; nothing was \
                 changed"
            )));
        }
        self.elev = value;
        Ok(())
    }

    /// The session `UCSICON` flag (default OFF, i.e. no icon).
    ///
    /// This build renders no UCS icon, so the flag has no renderer consumer; the
    /// handler says exactly that.
    pub fn ucsicon(&self) -> bool {
        self.ucsicon
    }

    /// Set the session `UCSICON` flag.
    pub fn set_ucsicon(&mut self, value: bool) {
        self.ucsicon = value;
    }

    /// Flip the `UCSICON` flag and return the new state.
    pub fn toggle_ucsicon(&mut self) -> bool {
        self.ucsicon = !self.ucsicon;
        self.ucsicon
    }

    /// The session `FSMODE` chain mode of `FS` (default OFF).
    ///
    /// OFF keeps the single-contact pass; ON chains through successive tangent
    /// contacts and refuses by name (see `app_drawing::fs_chain`). Session state
    /// only: no drawing write, revision, history entry or undo step.
    pub fn fs_mode(&self) -> bool {
        self.fs_mode
    }

    /// Store the session `FSMODE` chain mode (`FSMODE ON|OFF`, `SETVAR FSMODE`).
    ///
    /// `FS` reads the token; `FSMODE` is the only setter, so both passes are
    /// reachable from the command line. Session state only: no drawing write,
    /// revision, history entry or undo step.
    pub fn set_fs_mode(&mut self, value: bool) {
        self.fs_mode = value;
    }

    /// The session `LWEIGHT` lineweight-display token (default ON).
    ///
    /// The renderer cannot consume this flag in this build: it has no wide-line
    /// rasterization path, so every line draws at one hairline width and
    /// `render.lineweight_not_drawn` reports the carried-but-undrawn weights
    /// (see the `lweight_display` field). The handler says exactly that instead of
    /// claiming a visual change.
    pub fn lweight_display(&self) -> bool {
        self.lweight_display
    }

    /// The session `COLOR` current-colour ACI (default 256 = ByLayer).
    ///
    /// Every entity the shared create funnel inserts reads this token: `256`
    /// writes no per-entity override (symbolic `ByLayer`), `0` stores `ByBlock`
    /// and `1..=255` stores that ACI's sRGB colour. The token is set through the
    /// `COLOR` command's `CurrentColor` payload; the Select Color dialog is still
    /// NOT IMPLEMENTED.
    pub fn current_color(&self) -> i16 {
        self.current_color
    }

    /// Set the session `COLOR` current-colour ACI.
    ///
    /// The closed domain is enforced here so the create funnel can never read an
    /// unrepresentable token: `0` is ByBlock, `1..=255` are the ACI palette
    /// entries and `256` is ByLayer. Anything else is refused by name
    /// (`color.invalid_value`), never clamped.
    pub fn set_current_color(&mut self, aci: i16) -> crate::CadResult<()> {
        if !(0..=256).contains(&aci) {
            return Err(crate::CadError::InvalidInput(format!(
                "color.invalid_value: COLOR needs an ACI in 0..=256 (0 = ByBlock, 1..=255 = ACI, \
                 256 = ByLayer), got {aci}"
            )));
        }
        self.current_color = aci;
        Ok(())
    }

    /// The session `CETRANSPARENCY` current-transparency token (default `ByLayer`).
    pub fn current_transparency(&self) -> &str {
        &self.current_transparency
    }

    /// Store the canonical `CETRANSPARENCY` token (validated by the `SETVAR` writer).
    pub fn set_current_transparency(&mut self, value: String) {
        self.current_transparency = value;
    }

    /// The session `CELTYPE` current-linetype token (default `ByLayer`).
    pub fn current_linetype(&self) -> &str {
        &self.current_linetype
    }

    /// Store the canonical `CELTYPE` token (validated against the drawing by
    /// the `SETVAR` writer).
    pub fn set_current_linetype(&mut self, value: String) {
        self.current_linetype = value;
    }

    /// The session `CELWEIGHT` current-lineweight token (default `ByLayer`).
    pub fn current_lineweight(&self) -> &str {
        &self.current_lineweight
    }

    /// Store the canonical `CELWEIGHT` token (validated by the `SETVAR` writer).
    pub fn set_current_lineweight(&mut self, value: String) {
        self.current_lineweight = value;
    }

    /// The session `TEXTSTYLE` current-text-style token (default `Standard`).
    ///
    /// New TEXT/MTEXT/TOLERANCE/ATTDEF/SHAPE entities resolve their style row
    /// through this name. Session state only: never written to the drawing.
    pub fn current_text_style(&self) -> &str {
        &self.current_text_style
    }

    /// Store the `TEXTSTYLE` token (validated against the drawing's style table
    /// by the `SETVAR` writer). Session state only.
    pub fn set_current_text_style(&mut self, value: String) {
        self.current_text_style = value;
    }

    /// The stored CHAMFER/FILLET construction modes (session state only).
    ///
    /// See [`CornerModes`] for the exact meaning of each consumed field.
    pub fn corner_modes(&self) -> CornerModes {
        self.corner_modes
    }

    /// Mutable access to the stored corner modes (the single setter channel a
    /// wiring lane uses; every value is validated by the `CornerModes` setters).
    pub fn corner_modes_mut(&mut self) -> &mut CornerModes {
        &mut self.corner_modes
    }
}
