#![allow(unused_imports, unused_macros)]
use super::*;

/// `ACTRECORD [<name-or-path>]`.
pub const ACTRECORD_SELECTOR: &str = "ACTRECORD";
/// `ACTSTOP [<path.json>]`.
pub const ACTSTOP_SELECTOR: &str = "ACTSTOP";
/// `-ACTSTOP [<path.json>]`.
pub const DASH_ACTSTOP_SELECTOR: &str = "-ACTSTOP";
/// `ACTUSERINPUT [<message>]`.
pub const ACTUSERINPUT_SELECTOR: &str = "ACTUSERINPUT";
/// `ACTUSERMESSAGE <text>`.
pub const ACTUSERMESSAGE_SELECTOR: &str = "ACTUSERMESSAGE";
/// `-ACTUSERMESSAGE <text>`.
pub const DASH_ACTUSERMESSAGE_SELECTOR: &str = "-ACTUSERMESSAGE";
/// `ACTMANAGER [LIST|PLAY <name>|DELETE <name>|CONTINUE]`.
pub const ACTMANAGER_SELECTOR: &str = "ACTMANAGER";
/// The default macro name when `ACTRECORD` has no argument.
pub(crate) const DEFAULT_MACRO_NAME: &str = "macro";
/// The live recording buffer.
#[derive(Debug, Clone, Default)]
pub(crate) struct Recording {
    pub name: String,
    /// Whether the user typed the name (and it must win over a later STOP path).
    pub name_explicit: bool,
    pub path: Option<String>,
    pub steps: Vec<MacroStep>,
    /// Set once the step cap is reached: further successful commands are not
    /// captured, and the status says so on stop. The recording is not aborted,
    /// because the commands already ran.
    pub truncated: bool,
}
/// One macro saved (or loaded) in this session.
#[derive(Debug, Clone)]
pub(crate) struct SavedMacro {
    pub name: String,
    pub path: Option<String>,
    pub steps: Vec<MacroStep>,
}
/// A playback that is paused on an input step, or between steps.
#[derive(Debug, Clone)]
pub(crate) struct Playback {
    pub name: String,
    pub steps: Vec<MacroStep>,
    /// The index of the next step to run.
    pub next: usize,
}
/// The session's whole recorder state.
#[derive(Debug, Clone, Default)]
pub(crate) struct ActionRecorderState {
    pub recording: Option<Recording>,
    pub macros: Vec<SavedMacro>,
    pub last_macro: Option<String>,
    pub playback: Option<Playback>,
    /// The last recorder refusal (published in the host-read snapshot).
    pub last_error: Option<String>,
}
impl ActionRecorderState {
    pub(crate) fn snapshot(&self) -> ActionRecorderSnapshot {
        ActionRecorderSnapshot {
            recording: self
                .recording
                .as_ref()
                .map(|recording| ActionRecordingSnapshot {
                    name: recording.name.clone(),
                    path: recording.path.clone(),
                    steps: recording.steps.len(),
                }),
            macros: self
                .macros
                .iter()
                .map(|saved| ActionMacroSummary {
                    name: saved.name.clone(),
                    path: saved.path.clone(),
                    steps: saved.steps.len(),
                })
                .collect(),
            last_macro: self.last_macro.clone(),
            playback: self
                .playback
                .as_ref()
                .map(|playback| ActionPlaybackSnapshot {
                    name: playback.name.clone(),
                    next_step: playback.next + 1,
                    total: playback.steps.len(),
                }),
            last_error: self.last_error.clone(),
        }
    }

    pub(crate) fn upsert(&mut self, saved: SavedMacro) {
        if let Some(existing) = self.macros.iter_mut().find(|row| row.name == saved.name) {
            *existing = saved;
        } else {
            self.macros.push(saved);
        }
    }
}
/// Split one typed line into its recorder selector and verbatim argument.
///
/// The match is on the **first whitespace-separated token**, case-insensitively,
/// so `actrecord my path.json` is the same command as `ACTRECORD my path.json`.
pub(crate) fn split_control(text: &str) -> Option<(&'static str, &str)> {
    let trimmed = text.trim();
    let split = trimmed.find(char::is_whitespace).unwrap_or(trimmed.len());
    let (head, tail) = trimmed.split_at(split);
    let selector = RECORDER_CONTROL_NAMES
        .iter()
        .find(|name| name.eq_ignore_ascii_case(head))?;
    Some((selector, tail.trim_start()))
}
/// Whether typed text is one of the recorder control commands.
pub(crate) fn is_action_recorder_command(text: &str) -> bool {
    split_control(text).is_some()
}
pub(crate) fn path_like(argument: &str) -> bool {
    argument.contains('/')
        || argument.contains('\\')
        || argument.starts_with('.')
        || argument.ends_with(".json")
        || argument.ends_with(".JSON")
}
/// The display name for a typed path or name.
pub(crate) fn macro_name(argument: &str) -> String {
    if !path_like(argument) {
        return argument.to_string();
    }
    let base = argument
        .rsplit(['/', '\\'])
        .next()
        .unwrap_or(argument)
        .trim();
    let without_json = base
        .strip_suffix(".json")
        .or_else(|| base.strip_suffix(".JSON"))
        .unwrap_or(base);
    let without_actm = without_json
        .strip_suffix(".actm")
        .or_else(|| without_json.strip_suffix(".ACTM"))
        .unwrap_or(without_json);
    if without_actm.is_empty() {
        DEFAULT_MACRO_NAME.to_string()
    } else {
        without_actm.to_string()
    }
}
pub(crate) fn valid_destination(argument: &str) -> bool {
    let path = argument.trim();
    if path.is_empty() || path.contains('\0') {
        return false;
    }
    Path::new(path)
        .extension()
        .and_then(|extension| extension.to_str())
        .is_some_and(|extension| extension.eq_ignore_ascii_case("json"))
}
pub(crate) fn write_reason(path: &str, error: &NamedFileError) -> String {
    if matches!(error, NamedFileError::Unavailable) {
        return ACTION_RECORDER_UNSUPPORTED.to_string();
    }
    format!("actstop.write_failed: {path}: {error}")
}
