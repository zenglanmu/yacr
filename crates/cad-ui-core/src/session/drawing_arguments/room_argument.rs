//! `ROOM <name>`: bind the current closed-boundary selection as one room.

use cad_app::{CommandId, CommandPayload, RoomInput};

impl super::super::CadSession {
    /// The name is the whole argument (spaces preserved); the boundary is the
    /// session's current selection, never a name.
    pub(crate) fn room_argument(&self, argument: &str, text: &str) -> Result<(), String> {
        let name = argument.trim();
        if name.is_empty() {
            return self.refuse_argument(format!("room.payload: ROOM takes <name>; got {text}"));
        }
        self.dispatch_typed_argument(
            "ROOM",
            CommandId::Room,
            CommandPayload::Architecture(cad_app::ArchCommand::Room(RoomInput {
                name: name.to_string(),
            })),
        )
    }
}
