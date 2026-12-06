//! The CAD command/input batch and the vendor tick for one host tick.

use std::sync::{Arc, Mutex};
use std::time::Instant;

use cad_desktop_shell::commands::{drain_orbits, drain_set_views, drain_standard_views};
use cad_ui_core::shell::{clear_host_error, note_host_error, HostErrorKind};

use super::{lock, Shared, CAD};

/// Drain the queue copies into the session, run one owner tick, then let the
/// vendor lane observe it. `cad_mode == false` skips the CAD batch but still runs
/// the vendor tick (it is a no-op without a session).
pub(super) fn drive(shared: &Arc<Mutex<Shared>>, cad_mode: bool) {
    if cad_mode {
        drive_cad(shared);
    }
    // Vendor input (records for an import, semantics for a `.ymodel`), settled
    // snapshot/semantics application, and the real `documentReady` state
    // (ADR-0030 D9). Display-only: no `cad-db` write.
    CAD.with(|cell| {
        if let Some(session) = cell.borrow().as_ref() {
            cad_desktop_shell::vendor::tick(shared, session);
        }
    });
}

/// The CAD half of [`drive`] (batches copied, lock released).
fn drive_cad(shared: &Arc<Mutex<Shared>>) {
    let (
        commands,
        mut standard_views,
        mut set_views,
        mut orbits,
        setting_writes,
        layer_writes,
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
    // The save dialog's self-containment choice (ADR-0040 D3), before this
    // batch's commands so a SAVE admitted in the same tick sees it. This
    // carrier has no `.ymodel` archive, so its command refuses before
    // queueing; the drain keeps a future carrier honest too.
    CAD.with(|cell| {
        cad_desktop_shell::state::drain_embed_resources(shared, cell.borrow().as_ref());
        cad_desktop_shell::state::drain_application_domains(shared, cell.borrow().as_ref());
    });
    let inputs_started = Instant::now();
    if queued > 0 {
        CAD.with(|cell| {
            if let Some(session) = cell.borrow().as_ref() {
                // Settings writes apply first: an Options change in this
                // batch is visible to the commands/inputs that follow.
                for (key, value) in setting_writes {
                    if let Err(error) = session.apply_setting(key, value) {
                        eprintln!("[probe] cad setting rejected: {error}");
                    }
                }
                // Typed layer writes (the React layer panel's three
                // mutations): the session resolves each name against the
                // drawing's own layer table and dispatches the ordinary layer
                // command; a refusal is the session's real error.
                super::layers::apply_writes(session, layer_writes);
                for command in &commands {
                    if let Err(error) = session.command(command) {
                        eprintln!("[probe] cad command rejected: {error}");
                    }
                }
                // Typed standard-view requests: each one dispatches the real
                // `CommandId::StandardView` through the session funnel.
                for error in
                    drain_standard_views(&mut standard_views, |view| session.standard_view(view))
                {
                    eprintln!("[probe] cad standard view rejected: {error}");
                }
                // Typed camera placements (`cad_set_view`): absolute poses or
                // fitted presets, applied through the same session funnel.
                for error in
                    drain_set_views(&mut set_views, |placement| session.set_view(placement))
                {
                    eprintln!("[probe] cad set view rejected: {error}");
                }
                // Typed orbit frames (the ViewCube's `cad_orbit`): applied in
                // admission order right after the views, through the session's
                // own funnel. `apply_orbit` rotates for Begin/Update and closes
                // the gesture (without rotating) on End.
                for error in drain_orbits(&mut orbits, |delta| session.apply_orbit(delta)) {
                    eprintln!("[probe] cad orbit rejected: {error}");
                }
                // Typed tool-parameter requests: applied before this batch's
                // inputs so a stepper change takes effect in the same batch.
                for (parameter, value) in &tool_parameters {
                    if let Err(error) = session.set_tool_parameter(*parameter, *value) {
                        eprintln!("[probe] cad tool parameter rejected: {error}");
                    }
                }
                // One render publication for the whole tick: every input is
                // still admitted/executed in order, but the derived render
                // state syncs once instead of once per event.
                if let Err(error) = session.handle_inputs(&inputs) {
                    eprintln!("[probe] cad input rejected: {error}");
                }
                // Terminal tool texts: applied after this batch's inputs (the
                // last point of a text tool may arrive in the same tick).
                for text in &tool_texts {
                    if let Err(error) = session.set_tool_text(text) {
                        eprintln!("[probe] cad tool text rejected: {error}");
                    }
                }
                // Panel text edits target the session's **current** selection,
                // resolved on the owner thread at apply time.
                for text in &selected_texts {
                    if let Err(error) = session.set_selected_text(text) {
                        eprintln!("[probe] cad selected text rejected: {error}");
                    }
                }
                // Panel property writes (the docked palette's
                // `SETENTITYPROPERTY` channel), resolved at apply time.
                for (key, value) in &selected_properties {
                    if let Err(error) = session.set_selected_property(key, value) {
                        eprintln!("[probe] cad selected property rejected: {error}");
                    }
                }
                // BIM-panel selection requests (`cad_select_entities`): every
                // id is validated against the open document and the whole
                // request is refused on an unknown id, so a stale row can never
                // half-select. A refusal is named and surfaces through
                // `cad_status.error`.
                for ids in &selection_requests {
                    if let Err(error) = session.select_entities(ids) {
                        eprintln!("[probe] cad selection rejected: {error}");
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

    let inputs_us = inputs_started.elapsed().as_micros();
    // One owner-thread tick (host file/open/save/metrics/preparation + pump).
    let tick_started = Instant::now();
    let tick = CAD.with(|cell| cell.borrow().as_ref().map(|session| session.tick()));
    let tick_us = tick_started.elapsed().as_micros();
    match tick {
        Some(Ok(())) => clear_host_error(&mut lock(shared).shell, HostErrorKind::Tick),
        Some(Err(error)) => note_host_error(
            &mut lock(shared).shell,
            HostErrorKind::Tick,
            format!("cad tick failed: {error}"),
        ),
        None => {}
    }
    if std::env::var_os("YACR_PROBE_CAD_LOG").is_some() && queued > 0 {
        eprintln!("[probe] cad-stage queued={queued} input_us={inputs_us} tick_us={tick_us}");
    }
}
