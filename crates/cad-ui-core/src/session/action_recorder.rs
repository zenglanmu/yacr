//! The session half of the action recorder (ADR-0056).
//!
//! `ACTRECORD` starts a recording buffer, every **successfully executed** typed
//! command is appended by [`CadSession::command`]'s wrapper, and `ACTSTOP`
//! writes the buffer through the host's named-file bridge. `ACTMANAGER` lists,
//! plays and deletes the session-visible macros.
//!
//! # Boundaries
//!
//! * The recorder lives in the session because that is where the typed command
//!   line is parsed and where the file strategy is reachable. It never writes
//!   `cad-db` directly: playback re-enters [`CadSession::command`], so every
//!   replayed step keeps the ordinary authorization, transaction, revision and
//!   undo boundaries.
//! * A runtime with no named-file bridge (the browser/wasm carrier) refuses
//!   start/stop/list/play with [`ACTION_RECORDER_UNSUPPORTED`]; it never
//!   fabricates an in-memory macro that cannot be saved.
//! * Recorder control commands are never recorded and cannot appear in a macro
//!   file, so playback cannot recurse.
//! * A playback refusal names the one-based step and stops. Already executed
//!   steps are not rolled back: the user's ordinary `UNDO` owns that history.

#![allow(unused_imports, unused_macros)]
use std::path::Path;

use cad_platform::NamedFileError;

use crate::action_recorder::{
    decode_action_macro, encode_action_macro, ActionMacro, ActionMacroSummary,
    ActionPlaybackSnapshot, ActionRecorderSnapshot, ActionRecordingSnapshot, MacroStep,
    ACTION_MACRO_MAX_STEPS, ACTION_RECORDER_UNSUPPORTED, RECORDER_CONTROL_NAMES,
};

use super::CadSession;

mod action_manager_delete;
mod actrecord_selector;
mod command;
pub(crate) use action_manager_delete::recorded_command;
pub(crate) use actrecord_selector::{
    is_action_recorder_command, macro_name, path_like, split_control, valid_destination,
    write_reason, ActionRecorderState, Playback, Recording, SavedMacro, DEFAULT_MACRO_NAME,
};
pub use actrecord_selector::{
    ACTMANAGER_SELECTOR, ACTRECORD_SELECTOR, ACTSTOP_SELECTOR, ACTUSERINPUT_SELECTOR,
    ACTUSERMESSAGE_SELECTOR, DASH_ACTSTOP_SELECTOR, DASH_ACTUSERMESSAGE_SELECTOR,
};
