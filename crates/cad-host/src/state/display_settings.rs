#![allow(unused_imports, unused_macros)]
use super::*;

/// The session display tokens resolved into the renderer's one settings value.
///
/// Every field is **session state**, never drawing data: reading them writes no
/// `cad-db` row, opens no transaction, bumps no revision or history entry and
/// produces no `ChangeSet`. `WIPEOUTFRAME` maps its display/plot split here (the
/// display draws the frame for `ON` and `Display but not plot`; the plot path
/// resolves its own value), `FILL`/`QTEXT` are the two session toggles their
/// commands flip, `VIEWRES` is the validated 1..=1000 percentage the base
/// build turns into a chord-segment ceiling, and `VSCURRENT` maps to
/// `body_wireframe` (only `Wireframe` sets it; the default `Shaded` keeps the
/// filled body display).
pub(crate) fn display_settings(
    session: &cad_app::SessionState,
) -> cad_app::render_scene::DisplaySettings {
    cad_app::render_scene::DisplaySettings {
        wipeout_frames: matches!(
            session.drafting_extras.wipeout_frames(),
            cad_app::WipeoutFrames::On | cad_app::WipeoutFrames::DisplayNotPlot
        ),
        // `TFRAMES` is the global frame gate: ON shows the image frames and the
        // WIPEOUT frames their own token allows, OFF hides both. It is session
        // state only, never a `cad-db` write or a plot setting.
        frames_visible: session.drafting_extras.tframes(),
        fill: session.drafting_extras.fill(),
        qtext: session.drafting_extras.qtext(),
        // The session `ATTDISP` token is a single ON/OFF bool in this build; it
        // maps to Normal (ON: visible values draw, invisible ones do not) or Off
        // (every non-constant value hidden). The representation model already
        // carries all three states, so a later command lane can expose `On`
        // without changing the display contract.
        attdisp: if session.drafting_extras.attdisp() {
            cad_representation::AttributeDisplay::Normal
        } else {
            cad_representation::AttributeDisplay::Off
        },
        curve_segments: Some(cad_representation::viewres_segment_ceiling(
            session.view_extras.viewres_percent,
        )),
        body_wireframe: session.view_extras.visual_style == cad_app::VisualStyleToken::Wireframe,
        body_edges: session.drafting_extras.body_edges(),
        edge_color: session.drafting_extras.edge_color(),
    }
}
