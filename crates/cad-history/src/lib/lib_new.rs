#![allow(unused_imports, unused_macros)]
use super::*;

impl History {
    pub fn new(memory_budget_bytes: usize) -> Self {
        History {
            memory_budget_bytes,
            undo: VecDeque::new(),
            redo: Vec::new(),
            pending: None,
            used_bytes: 0,
        }
    }

    pub fn can_undo(&self) -> bool {
        !self.undo.is_empty()
    }

    pub fn can_redo(&self) -> bool {
        !self.redo.is_empty()
    }

    pub fn undo_depth(&self) -> usize {
        self.undo.len()
    }

    pub fn redo_depth(&self) -> usize {
        self.redo.len()
    }

    /// Estimated bytes of retained undo entries.
    pub fn used_bytes(&self) -> usize {
        self.used_bytes
    }

    pub(crate) fn recompute_used_bytes(&mut self) {
        self.used_bytes = self.undo.iter().map(|step| step.approx_bytes()).sum();
    }

    pub(crate) fn enforce_budget(&mut self) {
        while self.used_bytes > self.memory_budget_bytes && self.undo.len() > 1 {
            let Some(removed) = self.undo.pop_front() else {
                break;
            };
            self.used_bytes = self.used_bytes.saturating_sub(removed.approx_bytes());
        }
    }

    /// Discard all history, including any pending drawing step.
    pub fn clear(&mut self) {
        self.undo.clear();
        self.redo.clear();
        self.pending = None;
        self.used_bytes = 0;
    }

    /// Undo the most recent drawing step, returning its patches.
    ///
    /// The caller applies the `before` entities through the drawing database's
    /// own validated write path; the step is only moved to the redo stack after
    /// the caller reports success via [`History::finish_drawing`].
    /// This method pops the step and holds it until finished, so a failed
    /// apply cannot silently lose or duplicate the step.
    /// Other history writes are rejected until this step is finished or canceled.
    pub fn begin_drawing_undo(&mut self) -> CadResult<DrawingHistoryStep> {
        self.ensure_no_pending_drawing()?;
        let step = self
            .undo
            .pop_back()
            .ok_or_else(|| CadError::InvalidInput("nothing to undo".into()))?;
        self.used_bytes = self.used_bytes.saturating_sub(step.approx_bytes());
        self.pending = Some(PendingDrawing {
            step: step.clone(),
            direction: UndoDirection::Undo,
        });
        Ok(step)
    }

    /// Redo the most recently undone drawing step, returning its patches.
    pub fn begin_drawing_redo(&mut self) -> CadResult<DrawingHistoryStep> {
        self.ensure_no_pending_drawing()?;
        let step = self
            .redo
            .pop()
            .ok_or_else(|| CadError::InvalidInput("nothing to redo".into()))?;
        self.pending = Some(PendingDrawing {
            step: step.clone(),
            direction: UndoDirection::Redo,
        });
        Ok(step)
    }

    /// Commit the pending drawing undo/redo after the database accepted it.
    pub fn finish_drawing(&mut self) -> CadResult<()> {
        let pending = self
            .pending
            .take()
            .ok_or_else(|| CadError::Invariant("no pending drawing undo".into()))?;
        match pending.direction {
            UndoDirection::Undo => self.redo.push(pending.step),
            UndoDirection::Redo => {
                self.used_bytes += pending.step.approx_bytes();
                self.undo.push_back(pending.step);
                self.enforce_budget();
            }
        }
        Ok(())
    }

    /// Put a pending drawing undo/redo back where it came from.
    ///
    /// Called when the database rejected the patch after
    /// [`History::begin_drawing_undo`]/[`History::begin_drawing_redo`] popped it:
    /// the step must not be lost. The byte accounting mirrors `finish_drawing`.
    pub fn cancel_pending_drawing(&mut self) {
        let Some(pending) = self.pending.take() else {
            return;
        };
        match pending.direction {
            UndoDirection::Undo => {
                self.used_bytes += pending.step.approx_bytes();
                self.undo.push_back(pending.step);
            }
            UndoDirection::Redo => {
                self.redo.push(pending.step);
            }
        }
    }

    pub(crate) fn ensure_no_pending_drawing(&self) -> CadResult<()> {
        if self.pending.is_some() {
            return Err(CadError::InvalidInput(
                "finish or cancel the pending drawing history step first".into(),
            ));
        }
        Ok(())
    }
}
pub(crate) enum UndoDirection {
    Undo,
    Redo,
}
pub(crate) struct PendingDrawing {
    step: DrawingHistoryStep,
    direction: UndoDirection,
}
