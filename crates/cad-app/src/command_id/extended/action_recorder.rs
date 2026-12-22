//! The action recorder's seven typed command-line names (ADR-0056).
//!
//! Split out of `extended.rs` (a coherent semantic group, not a line-gate
//! fragment) so the main extended enum stays inside the code-size limit. Their
//! state, macro file and playback live in `cad-ui-core`'s session
//! (`session::action_recorder`); the application entries only refuse the
//! typed-payload/IPC forms that carry no command-line text.

/// One action-recorder command-line selector.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ActionRecorderCommandId {
    /// `ACTRECORD [<name-or-path>]`: start recording successful typed commands.
    ActRecord,
    /// `ACTSTOP [<path.json>]`: stop and write the recorded macro.
    ActStop,
    /// `-ACTSTOP [<path.json>]`: the command-line spelling of `ACTSTOP`.
    DashActStop,
    /// `ACTUSERINPUT [<message>]`: record an input-pause step.
    ActUserInput,
    /// `ACTUSERMESSAGE <text>`: record a user-message step.
    ActUserMessage,
    /// `-ACTUSERMESSAGE <text>`: the command-line spelling of `ACTUSERMESSAGE`.
    DashActUserMessage,
    /// `ACTMANAGER [LIST|PLAY <name>|DELETE <name>|CONTINUE]`: manage macros.
    ActManager,
}

impl ActionRecorderCommandId {
    /// The stable uppercase selector (the `COMMAND_TABLE` name).
    pub fn selector(self) -> &'static str {
        match self {
            Self::ActRecord => "ACTRECORD",
            Self::ActStop => "ACTSTOP",
            Self::DashActStop => "-ACTSTOP",
            Self::ActUserInput => "ACTUSERINPUT",
            Self::ActUserMessage => "ACTUSERMESSAGE",
            Self::DashActUserMessage => "-ACTUSERMESSAGE",
            Self::ActManager => "ACTMANAGER",
        }
    }
}
