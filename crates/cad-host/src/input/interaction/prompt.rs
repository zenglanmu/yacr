//! Pending plugin-prompt resolution for interaction dispatch.

use super::*;
use cad_app::plugin_prompt::{ApiPromptInput, ApiPromptKind};

impl HostCore {
    /// Answer a pending plugin prompt with one interaction, when one is pending.
    ///
    /// `Some(outcome)` means the prompt consumed the input (so the tool state
    /// machine must not also see it); `None` leaves the ordinary path untouched.
    /// Only the five prompt-bearing requests are intercepted — every pointer,
    /// scroll, pinch and tool request keeps its existing handling.
    pub(super) fn resolve_api_prompt(
        &self,
        request: &InteractionRequest,
    ) -> CadResult<Option<InteractionOutcome>> {
        let kind = self
            .controller
            .borrow()
            .api_prompt()
            .map(|prompt| prompt.kind);
        let Some(kind) = kind else {
            return Ok(None);
        };
        match request {
            InteractionRequest::CapturePoint(point) => {
                let point = self.world_point(*point)?;
                self.controller
                    .borrow_mut()
                    .resolve_api_prompt(ApiPromptInput::Point(point));
                Ok(Some(InteractionOutcome::PointCaptured))
            }
            InteractionRequest::SelectAt { point, .. } => {
                match kind {
                    ApiPromptKind::Point => {
                        // An idle click reaches the host as `SelectAt`, so a
                        // getPoint prompt takes it as the point (the same
                        // `world_point` conversion the capture path uses).
                        let world = self.world_point(*point)?;
                        self.controller
                            .borrow_mut()
                            .resolve_api_prompt(ApiPromptInput::Point(world));
                    }
                    ApiPromptKind::Entity => {
                        let logical = self.select_logical(*point)?;
                        let hit = self.pick_ref_at(logical)?;
                        self.controller.borrow_mut().resolve_api_prompt(match hit {
                            Some(reference) => ApiPromptInput::Entity(reference.entity),
                            None => ApiPromptInput::EntityMiss,
                        });
                    }
                    ApiPromptKind::Selection => {
                        // The ordinary click-toggle selection, published exactly
                        // like a non-prompt click.
                        let logical = self.select_logical(*point)?;
                        self.select_at_mode(logical, SelectionMode::Toggle)?;
                        self.controller
                            .borrow_mut()
                            .resolve_api_prompt(ApiPromptInput::SelectionChanged);
                    }
                    // A click during a text/point prompt is consumed harmlessly.
                    _ => {
                        self.controller
                            .borrow_mut()
                            .resolve_api_prompt(ApiPromptInput::SelectionChanged);
                    }
                }
                Ok(Some(InteractionOutcome::SelectionUpdated))
            }
            InteractionRequest::SetToolText { text } => {
                self.controller
                    .borrow_mut()
                    .resolve_api_prompt(ApiPromptInput::Text(text.clone()));
                Ok(Some(InteractionOutcome::Confirmed))
            }
            InteractionRequest::Confirm => {
                self.controller
                    .borrow_mut()
                    .resolve_api_prompt(ApiPromptInput::Confirm);
                Ok(Some(InteractionOutcome::Confirmed))
            }
            InteractionRequest::Cancel => {
                // Consumed: the prompt's Esc belongs to the prompt, never to the
                // tool machine.
                self.controller
                    .borrow_mut()
                    .resolve_api_prompt(ApiPromptInput::Cancel);
                Ok(Some(InteractionOutcome::Cancelled))
            }
            _ => Ok(None),
        }
    }
}
