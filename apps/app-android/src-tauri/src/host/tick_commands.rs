//! The Android owner tick's queued CAD batch: commands, ordered inputs, typed
//! writes and the single `CadSession::tick`.

use std::sync::{Arc, Mutex};

use cad_ui_core::protocol::ProbeInput;
use cad_ui_core::shell::{clear_host_error, note_host_error, HostErrorKind};

use super::{lock, Shared, CAD};

/// Drain this tick's queued CAD work onto the session and run one owner tick.
pub(super) fn apply_batch(shared: &Arc<Mutex<Shared>>, partition_origin: (f32, f32)) {
    let (
        commands,
        mut standard_views,
        mut set_views,
        mut orbits,
        setting_writes,
        mut layer_writes,
        tool_parameters,
        tool_texts,
        selected_texts,
        selected_properties,
        selection_requests,
        inputs,
    ) = {
        let mut state = lock(shared);
        (
            std::mem::take(&mut state.shell.cad_commands),
            std::mem::take(&mut state.cad_standard_views),
            std::mem::take(&mut state.cad_set_views),
            std::mem::take(&mut state.cad_orbits),
            std::mem::take(&mut state.cad_setting_writes),
            std::mem::take(&mut state.cad_layer_writes),
            std::mem::take(&mut state.cad_tool_parameters),
            std::mem::take(&mut state.cad_tool_texts),
            std::mem::take(&mut state.cad_selected_texts),
            std::mem::take(&mut state.cad_selected_properties),
            std::mem::take(&mut state.cad_selection_requests),
            std::mem::take(&mut state.shell.cad_inputs),
        )
    };
    let queued = commands.len()
        + standard_views.len()
        + set_views.len()
        + orbits.len()
        + setting_writes.len()
        + layer_writes.len()
        + tool_parameters.len()
        + tool_texts.len()
        + selected_texts.len()
        + selected_properties.len()
        + selection_requests.len()
        + inputs.len();
    // A new admitted command is a new user action: the previous save's
    // "no previous copy" notice (if any) is superseded. A SAVE in this same
    // batch clears it here and re-latches it in `session.tick` below, so the
    // notice always describes the newest completed save.
    if !commands.is_empty() {
        crate::platform::clear_save_without_backup_notice();
    }
    // The save dialog's self-containment choice (ADR-0040 D3), before this
    // batch's commands so a SAVE admitted in the same tick sees it. The choice
    // is only admitted when the `.ymodel` seam is installed (`ymodel_host`,
    // registered in `crate::host_files`), so it can never store a flag this
    // carrier cannot persist.
    CAD.with(|cell| {
        cad_desktop_shell::state::drain_embed_resources(shared, cell.borrow().as_ref());
        cad_desktop_shell::state::drain_application_domains(shared, cell.borrow().as_ref());
    });
    if queued > 0 {
        CAD.with(|cell| {
            if let Some(session) = cell.borrow().as_ref() {
                // Settings first: an Options change in this batch is visible to
                // the commands/inputs that follow.
                for (key, value) in setting_writes {
                    let before = session.settings().gpu_budget_percent;
                    match session.apply_setting(key, value) {
                        Ok(settings) if settings.gpu_budget_percent != before => {
                            // The GPU budget is a renderer policy: install the new
                            // percentage on the live render session immediately.
                            if let Ok(percent) = u8::try_from(settings.gpu_budget_percent) {
                                session.render_session().set_gpu_budget_percent(percent);
                            }
                        }
                        Ok(_) => {}
                        Err(error) => log::warn!("[probe] cad setting rejected: {error}"),
                    }
                }
                for error in
                    cad_desktop_shell::commands::drain_layer_writes(&mut layer_writes, |write| {
                        write.apply(session)
                    })
                {
                    log::warn!("[probe] cad layer write rejected: {error}");
                }
                for command in &commands {
                    if let Err(error) = session.command(command) {
                        log::warn!("[probe] cad command rejected: {error}");
                    }
                }
                for error in
                    cad_desktop_shell::commands::drain_standard_views(&mut standard_views, |view| {
                        session.standard_view(view)
                    })
                {
                    log::warn!("[probe] cad standard view rejected: {error}");
                }
                // Typed camera placements (`cad_set_view`): absolute poses or
                // fitted presets, applied through the same session funnel.
                for error in
                    cad_desktop_shell::commands::drain_set_views(&mut set_views, |placement| {
                        session.set_view(placement)
                    })
                {
                    eprintln!("[probe] cad set view rejected: {error}");
                }
                // Typed orbit frames (the ViewCube's `cad_orbit`): applied in
                // admission order right after the views, through the session's
                // own funnel. `apply_orbit` rotates for Begin/Update and closes
                // the gesture (without rotating) on End.
                for error in cad_desktop_shell::commands::drain_orbits(&mut orbits, |delta| {
                    session.apply_orbit(delta)
                }) {
                    log::warn!("[probe] cad orbit rejected: {error}");
                }
                for (parameter, value) in &tool_parameters {
                    if let Err(error) = session.set_tool_parameter(*parameter, *value) {
                        log::warn!("[probe] cad tool parameter rejected: {error}");
                    }
                }
                // Partition-local -> canvas space: the native surface is the
                // full window, while the chrome reports positions relative to
                // its `.native-input` rect. Pointer and wheel positions get
                // that rect's origin added; `resize` (which carries the rect
                // itself) and the coordinate-free kinds pass through
                // untouched. No rescale, no `safe_insets`.
                //
                // The translation happens before the session sees the batch.
                // One render publication serves the whole tick: every input
                // is still admitted/executed in order, but the derived render
                // state syncs once instead of once per event.
                let translated: Vec<ProbeInput> = inputs
                    .iter()
                    .map(|input| {
                        let (x, y) = crate::input::canvas_position(
                            input.kind.as_str(),
                            partition_origin,
                            input.x,
                            input.y,
                        );
                        ProbeInput {
                            x,
                            y,
                            ..input.clone()
                        }
                    })
                    .collect();
                if let Err(error) = session.handle_inputs(&translated) {
                    log::warn!("[probe] cad input rejected: {error}");
                }
                // Terminal tool texts apply after this batch's inputs (the last
                // point of a text tool may arrive in the same tick).
                for text in &tool_texts {
                    if let Err(error) = session.set_tool_text(text) {
                        log::warn!("[probe] cad tool text rejected: {error}");
                    }
                }
                for text in &selected_texts {
                    if let Err(error) = session.set_selected_text(text) {
                        log::warn!("[probe] cad selected text rejected: {error}");
                    }
                }
                for (key, value) in &selected_properties {
                    if let Err(error) = session.set_selected_property(key, value) {
                        log::warn!("[probe] cad selected property rejected: {error}");
                    }
                }
                // BIM-panel selection requests (`cad_select_entities`): every
                // id is validated against the open document and the whole
                // request is refused on an unknown id, so a stale row can never
                // half-select.
                for ids in &selection_requests {
                    if let Err(error) = session.select_entities(ids) {
                        log::warn!("[probe] cad selection rejected: {error}");
                    }
                }
            }
        });
    }
    // Plugin-API submissions and prompt answers are drained on this tick (the
    // IPC thread cannot touch the `!Send` session); answers wait for the poll.
    CAD.with(|cell| {
        cad_desktop_shell::state::drain_api_calls(shared, cell.borrow().as_ref());
    });

    // One owner-thread tick (host file/open/save/metrics/preparation + pump).
    let tick_result = CAD.with(|cell| cell.borrow().as_ref().map(|session| session.tick()));
    match tick_result {
        Some(Ok(())) => clear_host_error(&mut lock(shared).shell, HostErrorKind::Tick),
        Some(Err(error)) => note_host_error(
            &mut lock(shared).shell,
            HostErrorKind::Tick,
            format!("cad tick failed: {error}"),
        ),
        None => {}
    }
}
