//! `MEASURE <distance>`: the typed interval form of the drawing command.

use cad_app::{CommandId, CommandPayload};

use super::commands::{invalid_measure_argument_reason, parse_measure_argument, MEASURE_SELECTOR};
use super::diagnostics::cad_error_text;

impl super::CadSession {
    /// Apply one typed `MEASURE <distance>` line.
    ///
    /// The current selection is the object (no pick inside the command), exactly
    /// like DIVIDE's zero-point shape, and the length is the only argument. The
    /// payload rides the ordinary command funnel, so the command layer owns every
    /// semantic refusal (`measure.needs_one`, `measure.not_addressable`,
    /// `measure.degenerate`, `measure.no_marks`, …) and nothing is written when it
    /// refuses. An argument outside the grammar is refused here, before IPC, with
    /// the same stable sentence the frontend shows.
    pub(super) fn measure_argument(&self, argument: &str, text: &str) -> Result<(), String> {
        let Some(interval) = parse_measure_argument(argument) else {
            return self.refuse_argument(invalid_measure_argument_reason(text));
        };
        let refs = {
            let controller = self.core.controller.borrow();
            controller.session.selection.refs().to_vec()
        };
        self.core.record_command(MEASURE_SELECTOR);
        match self.core.command(
            CommandId::MeasurePoints,
            CommandPayload::MeasurePoints { refs, interval },
        ) {
            Ok(()) => {
                *self.error.borrow_mut() = None;
                Ok(())
            }
            Err(error) => {
                let text = cad_error_text(&error);
                *self.error.borrow_mut() = Some(text.clone());
                Err(text)
            }
        }
    }
}
