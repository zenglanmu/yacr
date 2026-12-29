//! Session-only drafting flags and tokens for the extended command batches.
//!
//! `QTEXT`, `FILL`, `TFRAMES`, `REGENAUTO` and `ISODRAFT` (pilot) plus the Wave 2
//! names `DRAGMODE`, `HIGHLIGHTNEW`, `TRAYSETTINGS`, `TEXTSCR`/`GRAPHSCR`,
//! `FINDINCLUDE`, `FINDMATCH`, `ISOPLANE` and `APERTURE`/`REVCLOUDPROPERTIES`
//! each own one flag or token here, Wave 5 adds the `ATTDISP` token and Wave 6
//! adds the `DWGLOG`/`LOGFILEON`/`LOGFILEOFF` drawing-log token. Wave 8 adds the
//! `ELEV` elevation token and the `UCSICON` flag. Command writes are **session
//! state only**: no database write, revision bump, `cad-history` entry or
//! `ChangeSet`; the file-level subset (`WIPEOUTFRAME`, `ELEV`, `CECOLOR`,
//! `CELTYPE`, `CELWEIGHT`, `CETRANSPARENCY`, `TEXTSTYLE`) is carried into the
//! `.ymodel` header (`variables.file_settings`) by the host snapshot. Most
//! tokens have no renderer/behaviour consumer, so their handler reports that the
//! effect is not implemented rather than pretending the drawing changed. Several
//! do: `FILL`, `QTEXT`, `TFRAMES`/`WIPEOUTFRAME` reach the derived display through
//! [`crate::render_scene::DisplaySettings`], `COLOR` reaches every entity the
//! create funnel inserts, `ELEV` is the elevation that same funnel creates new
//! entities at (`crate::app_drawing::elevation`), `FSMODE` selects which `FS`
//! contact pass runs, and others are consumed where they are stored:
//! `APERTURE` is the object-snap aperture
//! ([`crate::SessionState::interaction_tolerance`], once set explicitly),
//! `REVCLOUDPROPERTIES` is the `REVCLOUD` chord token, `ATTDISP` is the
//! block-attribute display mode the representation lane reads (ADR-0055 D6),
//! `FINDMATCH` is the comparison mode of `-FIND`/`FIND`, and
//! `TEXTSCR`/`GRAPHSCR`/`TRAYSETTINGS` are projected to the chrome through
//! `cad_status.textScreen`/`traySettings`, where the text-screen surface and the
//! status-bar tray read them.

#![allow(unused_imports, unused_macros)]
mod explode_mode;
mod explode_mode_set;
mod wipeout_frames;
pub use wipeout_frames::{ChamferMethod, CornerModes, DraftingExtras, IsoPlane, WipeoutFrames};
