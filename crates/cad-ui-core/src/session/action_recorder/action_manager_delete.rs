#![allow(unused_imports, unused_macros)]
use super::*;

impl CadSession {
    pub(crate) fn action_manager_delete(&self, tail: &str) -> Result<(), String> {
        let target = tail.trim();
        if target.is_empty() {
            return self.action_refuse(
                "actmanager.delete: DELETE needs a macro name (or a `.json` path)".to_string(),
            );
        }
        let mut state = self.action_recorder.borrow_mut();
        let before = state.macros.len();
        state
            .macros
            .retain(|saved| saved.name != target && saved.path.as_deref() != Some(target));
        if state.macros.len() == before {
            return self.action_refuse(format!(
                "actmanager.unknown_macro: no session macro named {target:?}; nothing was deleted"
            ));
        }
        if state.last_macro.as_deref() == Some(target) {
            state.last_macro = None;
        }
        drop(state);
        self.action_recorder.borrow_mut().last_error = None;
        self.core.record_command(ACTMANAGER_SELECTOR);
        *self.error.borrow_mut() = None;
        let _ = self.core.set_external_status(format!(
            "ACTMANAGER: deleted the session entry {target:?}; the macro file on disk was not \
             touched"
        ));
        Ok(())
    }

    pub(crate) fn action_manager_continue(&self) -> Result<(), String> {
        if self.action_recorder.borrow().playback.is_none() {
            return self.action_refuse(
                "actmanager.no_playback: no playback is paused; start one with ACTMANAGER PLAY \
                 <name>"
                    .to_string(),
            );
        }
        self.action_recorder.borrow_mut().last_error = None;
        self.run_playback()
    }

    /// Run the playback queue until it completes or pauses on an input step.
    ///
    /// Each command is re-entered through [`CadSession::command`], so it keeps
    /// the ordinary authorization/transaction/undo path. The one-based step
    /// number is reported on every refusal; the playback then stops (already
    /// executed steps are not undone).
    pub(crate) fn run_playback(&self) -> Result<(), String> {
        loop {
            let (index, step) = {
                let state = self.action_recorder.borrow();
                let Some(playback) = state.playback.as_ref() else {
                    return Ok(());
                };
                if playback.next >= playback.steps.len() {
                    let name = playback.name.clone();
                    let total = playback.steps.len();
                    drop(state);
                    self.action_recorder.borrow_mut().playback = None;
                    self.action_recorder.borrow_mut().last_error = None;
                    self.core.record_command(ACTMANAGER_SELECTOR);
                    *self.error.borrow_mut() = None;
                    let _ = self.core.set_external_status(format!(
                        "ACTMANAGER: played {total} step(s) of {name:?}"
                    ));
                    return Ok(());
                }
                (playback.next, playback.steps[playback.next].clone())
            };
            match step {
                MacroStep::Input { message } => {
                    {
                        let mut state = self.action_recorder.borrow_mut();
                        if let Some(playback) = state.playback.as_mut() {
                            playback.next = index + 1;
                        }
                    }
                    self.action_recorder.borrow_mut().last_error = None;
                    self.core.record_command(ACTMANAGER_SELECTOR);
                    *self.error.borrow_mut() = None;
                    let prompt = message
                        .map(|message| format!(": {message}"))
                        .unwrap_or_default();
                    let _ = self.core.set_external_status(format!(
                        "ACTMANAGER: paused before step {}{prompt}; run ACTMANAGER CONTINUE when \
                         ready",
                        index + 1
                    ));
                    return Ok(());
                }
                MacroStep::Message { text } => {
                    {
                        let mut state = self.action_recorder.borrow_mut();
                        if let Some(playback) = state.playback.as_mut() {
                            playback.next = index + 1;
                        }
                    }
                    let _ = self
                        .core
                        .set_external_status(format!("ACTMANAGER message: {text}"));
                }
                MacroStep::Command { command, argument } => {
                    {
                        let mut state = self.action_recorder.borrow_mut();
                        if let Some(playback) = state.playback.as_mut() {
                            playback.next = index + 1;
                        }
                    }
                    let step = MacroStep::Command { command, argument };
                    let line = step.command_line().expect("a command step has a line");
                    if let Err(reason) = self.command(&line) {
                        self.action_recorder.borrow_mut().playback = None;
                        return Err(format!(
                            "actmanager.step_failed: step {} `{line}`: {reason}",
                            index + 1
                        ));
                    }
                }
            }
        }
    }
}
/// The recorded `(canonical selector, verbatim argument)` for one successful
/// typed line, or `None` when the text is not a static command.
///
/// A multi-word canonical selector (`CIRCLE 2P`, `AREA OBJECT`) is recorded as
/// its whole name with no argument; a typed-argument selector keeps its base
/// selector and the tail exactly as typed (so a path is never case-folded).
pub(crate) fn recorded_command(text: &str) -> Option<(&'static str, Option<String>)> {
    let trimmed = text.trim();
    if trimmed.is_empty() {
        return None;
    }
    if let Some(name) = super::super::commands::canonical_command_name(trimmed) {
        return Some((name, None));
    }
    let (selector, argument) = super::super::commands::typed_command_argument(trimmed)?;
    Some((selector, Some(argument.to_string())))
}
