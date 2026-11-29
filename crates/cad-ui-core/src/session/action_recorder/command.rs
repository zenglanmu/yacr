#![allow(unused_imports, unused_macros)]
use super::*;

impl CadSession {
    /// Dispatch one typed command line through the ordinary funnel, capturing
    /// the successful steps of an active recording (ADR-0056).
    pub fn command(&self, text: &str) -> Result<(), String> {
        // Recorder controls are session commands and are never captured; the
        // wrapper is the one place a successful non-control line becomes a step.
        if let Some(outcome) = self.action_recorder_command(text) {
            return outcome;
        }
        let outcome = self.command_inner(text);
        if outcome.is_ok() {
            self.action_recorder_note_success(text);
        }
        outcome
    }

    /// Whether this carrier can persist macros (a real named-file bridge).
    pub fn action_recorder_supported(&self) -> bool {
        self.core.resources.supports_named_files()
    }

    /// The current recorder state for the Manage ▸ Action Recorder panel.
    ///
    /// A carrier without a file bridge refuses with
    /// [`ACTION_RECORDER_UNSUPPORTED`] instead of answering an empty list that
    /// would read as "this session has no macros".
    pub fn action_recorder(&self) -> Result<ActionRecorderSnapshot, String> {
        if !self.action_recorder_supported() {
            return Err(ACTION_RECORDER_UNSUPPORTED.to_string());
        }
        Ok(self.action_recorder.borrow().snapshot())
    }

    /// Dispatch one recorder control command, or `None` when the text is not one.
    pub(crate) fn action_recorder_command(&self, text: &str) -> Option<Result<(), String>> {
        let (selector, argument) = split_control(text)?;
        Some(match selector {
            ACTRECORD_SELECTOR => self.action_record_start(argument),
            ACTSTOP_SELECTOR | DASH_ACTSTOP_SELECTOR => self.action_record_stop(argument),
            ACTUSERINPUT_SELECTOR => self.action_record_input(argument),
            ACTUSERMESSAGE_SELECTOR | DASH_ACTUSERMESSAGE_SELECTOR => {
                self.action_record_message(argument)
            }
            ACTMANAGER_SELECTOR => self.action_manager(argument),
            _ => Ok(()),
        })
    }

    /// Append one successfully executed command to the live recording.
    pub(crate) fn action_recorder_note_success(&self, text: &str) {
        if is_action_recorder_command(text) {
            return;
        }
        let Some((command, argument)) = recorded_command(text) else {
            return;
        };
        let mut state = self.action_recorder.borrow_mut();
        let Some(recording) = state.recording.as_mut() else {
            return;
        };
        if recording.steps.len() >= ACTION_MACRO_MAX_STEPS {
            recording.truncated = true;
            return;
        }
        recording.steps.push(MacroStep::Command {
            command: command.to_string(),
            argument,
        });
    }

    /// Record a stable recorder refusal in the session error *and* the panel's
    /// own `lastError`, then return it.
    pub(crate) fn action_refuse(&self, reason: String) -> Result<(), String> {
        // A few call sites still hold the state borrow while they decide the
        // refusal; never panic on that (the session error is the authority).
        if let Ok(mut state) = self.action_recorder.try_borrow_mut() {
            state.last_error = Some(reason.clone());
        }
        self.refuse_argument(reason)
    }

    fn action_record_start(&self, argument: &str) -> Result<(), String> {
        if !self.action_recorder_supported() {
            return self.action_refuse(ACTION_RECORDER_UNSUPPORTED.to_string());
        }
        {
            let state = self.action_recorder.borrow();
            if state.recording.is_some() {
                return self.action_refuse(
                    "actrecord.already_recording: a recording is already active; stop it with \
                     ACTSTOP first"
                        .to_string(),
                );
            }
            if state.playback.is_some() {
                return self.action_refuse(
                    "actrecord.playback_active: finish or stop the playback before recording"
                        .to_string(),
                );
            }
        }
        let argument = argument.trim();
        if argument.contains('\0') {
            return self.action_refuse(
                "actrecord.name_invalid: the macro name or path contains a NUL byte".to_string(),
            );
        }
        let name = if argument.is_empty() {
            DEFAULT_MACRO_NAME.to_string()
        } else {
            macro_name(argument)
        };
        let path = (path_like(argument) && !argument.is_empty()).then(|| argument.to_string());
        self.action_recorder.borrow_mut().recording = Some(Recording {
            name: name.clone(),
            name_explicit: !argument.is_empty() && !path_like(argument),
            path: path.clone(),
            steps: Vec::new(),
            truncated: false,
        });
        self.action_recorder.borrow_mut().last_error = None;
        self.core.record_command(ACTRECORD_SELECTOR);
        *self.error.borrow_mut() = None;
        let destination = path
            .as_deref()
            .map(|path| format!("; save with ACTSTOP (pending path {path})"))
            .unwrap_or_else(|| "; save with ACTSTOP <path.json>".to_string());
        let _ = self
            .core
            .set_external_status(format!("ACTRECORD: recording {name:?}{destination}"));
        Ok(())
    }

    fn action_record_stop(&self, argument: &str) -> Result<(), String> {
        if !self.action_recorder_supported() {
            return self.action_refuse(ACTION_RECORDER_UNSUPPORTED.to_string());
        }
        let (mut name, name_explicit, pending_path, steps, truncated) = {
            let state = self.action_recorder.borrow();
            let Some(recording) = state.recording.as_ref() else {
                return self.action_refuse(
                    "actstop.not_recording: no action recording is active; start one with \
                     ACTRECORD"
                        .to_string(),
                );
            };
            (
                recording.name.clone(),
                recording.name_explicit,
                recording.path.clone(),
                recording.steps.clone(),
                recording.truncated,
            )
        };
        let argument = argument.trim();
        let path = if argument.is_empty() {
            pending_path
        } else {
            Some(argument.to_string())
        };
        if !name_explicit {
            if let Some(path) = path.as_deref() {
                name = macro_name(path);
            }
        }
        let Some(path) = path else {
            return self.action_refuse(
                "actstop.path: ACTSTOP needs a destination ending in `.json`; type `ACTSTOP \
                 <path.json>` (no file dialog exists in this build)"
                    .to_string(),
            );
        };
        if !valid_destination(&path) {
            return self.action_refuse(format!(
                "actstop.path: {path:?} has no `.json` destination; type `ACTSTOP <path.json>`"
            ));
        }
        let macro_file = ActionMacro::new(name.clone(), steps.clone());
        let encoded = match encode_action_macro(&macro_file) {
            Ok(encoded) => encoded,
            Err(error) => return self.action_refuse(error.reason),
        };
        if let Err(error) = self
            .core
            .resources
            .write_named_file(Path::new(&path), encoded.as_bytes())
        {
            return self.action_refuse(write_reason(&path, &error));
        }
        {
            let mut state = self.action_recorder.borrow_mut();
            state.upsert(SavedMacro {
                name: name.clone(),
                path: Some(path.clone()),
                steps,
            });
            state.last_macro = Some(name.clone());
            state.recording = None;
        }
        self.action_recorder.borrow_mut().last_error = None;
        self.core.record_command(ACTSTOP_SELECTOR);
        *self.error.borrow_mut() = None;
        let suffix = if truncated {
            "; the step cap was reached, later commands were not captured"
        } else {
            ""
        };
        let _ = self.core.set_external_status(format!(
            "ACTSTOP: wrote {} bytes to {path} ({} step(s){suffix})",
            encoded.len(),
            macro_file.steps.len()
        ));
        Ok(())
    }

    fn action_record_input(&self, argument: &str) -> Result<(), String> {
        if !self.action_recorder_supported() {
            return self.action_refuse(ACTION_RECORDER_UNSUPPORTED.to_string());
        }
        let message = argument.trim();
        let mut state = self.action_recorder.borrow_mut();
        let Some(recording) = state.recording.as_mut() else {
            return self.action_refuse(
                "actuserinput.not_recording: ACTUSERINPUT records a pause only while ACTRECORD \
                 is active"
                    .to_string(),
            );
        };
        if recording.steps.len() >= ACTION_MACRO_MAX_STEPS {
            recording.truncated = true;
            return self.action_refuse(format!(
                "actuserinput.too_many_steps: the macro already holds {} steps",
                recording.steps.len()
            ));
        }
        recording.steps.push(MacroStep::Input {
            message: (!message.is_empty()).then(|| message.to_string()),
        });
        drop(state);
        self.action_recorder.borrow_mut().last_error = None;
        self.core.record_command(ACTUSERINPUT_SELECTOR);
        *self.error.borrow_mut() = None;
        let _ = self
            .core
            .set_external_status("ACTUSERINPUT: recorded an input pause".to_string());
        Ok(())
    }

    fn action_record_message(&self, argument: &str) -> Result<(), String> {
        if !self.action_recorder_supported() {
            return self.action_refuse(ACTION_RECORDER_UNSUPPORTED.to_string());
        }
        let text = argument.trim();
        if text.is_empty() {
            return self.action_refuse(
                "actusermessage.message: ACTUSERMESSAGE needs a non-empty message".to_string(),
            );
        }
        let mut state = self.action_recorder.borrow_mut();
        let Some(recording) = state.recording.as_mut() else {
            return self.action_refuse(
                "actusermessage.not_recording: ACTUSERMESSAGE records a message only while \
                 ACTRECORD is active"
                    .to_string(),
            );
        };
        if recording.steps.len() >= ACTION_MACRO_MAX_STEPS {
            recording.truncated = true;
            return self.action_refuse(format!(
                "actusermessage.too_many_steps: the macro already holds {} steps",
                recording.steps.len()
            ));
        }
        recording.steps.push(MacroStep::Message {
            text: text.to_string(),
        });
        drop(state);
        self.action_recorder.borrow_mut().last_error = None;
        self.core.record_command(ACTUSERMESSAGE_SELECTOR);
        *self.error.borrow_mut() = None;
        let _ = self
            .core
            .set_external_status("ACTUSERMESSAGE: recorded a message step".to_string());
        Ok(())
    }

    fn action_manager(&self, argument: &str) -> Result<(), String> {
        if !self.action_recorder_supported() {
            return self.action_refuse(ACTION_RECORDER_UNSUPPORTED.to_string());
        }
        let argument = argument.trim();
        let (option, tail) = match argument.find(char::is_whitespace) {
            Some(index) => (&argument[..index], argument[index..].trim()),
            None => (argument, ""),
        };
        let option = option.to_ascii_uppercase();
        match option.as_str() {
            "" | "LIST" | "?" => self.action_manager_list(),
            "PLAY" => self.action_manager_play(tail),
            "CONTINUE" => self.action_manager_continue(),
            "DELETE" => self.action_manager_delete(tail),
            _ => self.action_refuse(format!(
                "actmanager.option: unknown ACTMANAGER option {option:?}; use LIST, PLAY <name>, \
                 DELETE <name> or CONTINUE"
            )),
        }
    }

    fn action_manager_list(&self) -> Result<(), String> {
        self.action_recorder.borrow_mut().last_error = None;
        let state = self.action_recorder.borrow();
        self.core.record_command(ACTMANAGER_SELECTOR);
        *self.error.borrow_mut() = None;
        let line = if state.macros.is_empty() {
            "ACTMANAGER: no action macros are visible in this session".to_string()
        } else {
            let mut line = format!("ACTMANAGER: {} macro(s):", state.macros.len());
            for saved in &state.macros {
                line.push_str(&format!(
                    " {} ({} step(s){})",
                    saved.name,
                    saved.steps.len(),
                    saved
                        .path
                        .as_deref()
                        .map(|path| format!(", {path}"))
                        .unwrap_or_default()
                ));
            }
            line
        };
        drop(state);
        let _ = self.core.set_external_status(line);
        Ok(())
    }

    fn action_manager_play(&self, tail: &str) -> Result<(), String> {
        let target = tail.trim();
        if target.is_empty() {
            return self.action_refuse(
                "actmanager.play: PLAY needs a macro name (or a `.json` path)".to_string(),
            );
        }
        {
            let state = self.action_recorder.borrow();
            if state.recording.is_some() {
                return self.action_refuse(
                    "actmanager.recording: stop the recording with ACTSTOP before playing a macro"
                        .to_string(),
                );
            }
            if state.playback.is_some() {
                return self.action_refuse(
                    "actmanager.playback_active: a playback is already paused; use ACTMANAGER \
                     CONTINUE"
                        .to_string(),
                );
            }
        }
        let state = self.action_recorder.borrow();
        let found = state
            .macros
            .iter()
            .find(|saved| saved.name == target || saved.path.as_deref() == Some(target))
            .cloned();
        drop(state);
        let saved = match found {
            Some(saved) => saved,
            None if path_like(target) => self.action_manager_load(target)?,
            None => {
                return self.action_refuse(format!(
                    "actmanager.unknown_macro: no session macro named {target:?}; run ACTMANAGER \
                     LIST"
                ))
            }
        };
        {
            let mut state = self.action_recorder.borrow_mut();
            state.playback = Some(Playback {
                name: saved.name.clone(),
                steps: saved.steps.clone(),
                next: 0,
            });
            state.last_error = None;
        }
        self.run_playback()
    }

    fn action_manager_load(&self, path: &str) -> Result<SavedMacro, String> {
        let bytes = self
            .core
            .resources
            .read_named_file(Path::new(path))
            .map_err(|error| match error {
                NamedFileError::Unavailable => ACTION_RECORDER_UNSUPPORTED.to_string(),
                other => format!("actmanager.load_failed: {path}: {other}"),
            })?;
        let text = String::from_utf8(bytes.to_vec())
            .map_err(|error| format!("action_macro.invalid_json: {path} is not UTF-8: {error}"))?;
        let macro_file = decode_action_macro(&text).map_err(|error| error.reason)?;
        let saved = SavedMacro {
            name: macro_file.name.clone(),
            path: Some(path.to_string()),
            steps: macro_file.steps,
        };
        self.action_recorder.borrow_mut().upsert(saved.clone());
        Ok(saved)
    }
}
