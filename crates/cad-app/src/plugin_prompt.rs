//! The plugin `Editor` prompt state: one asynchronous prompt, answered by the
//! host's ordinary input funnel.
//!
//! The WebView cannot see native clicks, so a prompt lives in the **session**
//! (here, on the controller the owner thread owns) and is resolved by the same
//! interactions a user already produces: a point capture, a click pick, typed
//! text, Enter and Esc. A resolved prompt is stored as an [`ApiPromptResult`] and
//! travels back to the plugin through the existing submit/poll lane — never as a
//! return value of the submit call.
//!
//! # One prompt at a time
//!
//! [`HostController::begin_api_prompt`] refuses while another prompt is pending
//! (`api.prompt.busy`) and while the completed-answer queue is full
//! ([`API_PROMPT_RESULTS_FULL`]). A settled answer is **never** dropped: the
//! controller refuses new prompts instead, so the queue is bounded by
//! [`CAD_API_PROMPT_RESULT_CAP`] plus at most the one prompt that was already
//! active when it filled.
//!
//! # Re-prompt semantics
//!
//! Invalid input does not produce an answer: the prompt stays pending and
//! [`HostController::api_prompt_error`] carries the sentence explaining why. The
//! next valid input completes it and clears the sentence.
//!
//! Nothing here writes `cad-db`; a prompt only reads geometry/selection and
//! publishes a selection the same way `SELECTALL`/`Select` already do.

#![allow(unused_imports, unused_macros)]
use crate::host::HostController;
use crate::{Command, CommandId, CommandPayload, EntityId};
use cad_domain::{CadError, CadResult, Point3};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::host::HostController;

    fn controller() -> HostController {
        HostController::with_demo_document([800.0, 600.0]).expect("the demo document opens")
    }

    fn begin(controller: &mut HostController, kind: ApiPromptKind) -> ApiPrompt {
        let prompt = ApiPrompt::new("req-1", kind, None);
        controller
            .begin_api_prompt(prompt.clone())
            .expect("the prompt starts");
        prompt
    }

    fn results(controller: &mut HostController) -> Vec<ApiPromptResult> {
        controller.take_api_prompt_results()
    }

    #[test]
    fn a_second_prompt_is_refused_while_one_is_pending() {
        let mut controller = controller();
        begin(&mut controller, ApiPromptKind::Point);
        let error = controller
            .begin_api_prompt(ApiPrompt::new("req-2", ApiPromptKind::String, None))
            .expect_err("a second prompt is busy");
        assert!(
            matches!(&error, CadError::InvalidInput(marker) if marker == API_PROMPT_BUSY),
            "{error:?}"
        );
        assert_eq!(
            controller
                .api_prompt()
                .map(|prompt| prompt.request_id.as_str()),
            Some("req-1"),
            "the first prompt is untouched"
        );
    }

    #[test]
    fn a_full_result_queue_refuses_new_prompts() {
        let mut controller = controller();
        for index in 0..CAD_API_PROMPT_RESULT_CAP {
            controller.api_prompt_results.push(ApiPromptResult {
                request_id: format!("done-{index}"),
                reply: ApiPromptReply::Cancel,
            });
        }
        let error = controller
            .begin_api_prompt(ApiPrompt::new("req-1", ApiPromptKind::Point, None))
            .expect_err("the answer queue is full");
        assert!(
            matches!(&error, CadError::InvalidInput(marker) if marker == API_PROMPT_RESULTS_FULL),
            "{error:?}"
        );
    }

    #[test]
    fn a_point_prompt_completes_on_the_resolved_point() {
        let mut controller = controller();
        begin(&mut controller, ApiPromptKind::Point);
        controller.resolve_api_prompt(ApiPromptInput::Point(Point3 {
            x: 1.0,
            y: 2.0,
            z: 3.0,
        }));
        assert!(!controller.api_prompt_pending());
        assert_eq!(
            results(&mut controller),
            vec![ApiPromptResult {
                request_id: "req-1".to_string(),
                reply: ApiPromptReply::Point(Point3 {
                    x: 1.0,
                    y: 2.0,
                    z: 3.0,
                }),
            }]
        );
    }

    #[test]
    fn typed_text_parses_per_kind_and_reprompts_invalid_input() {
        let mut controller = controller();
        begin(&mut controller, ApiPromptKind::Double);
        controller.resolve_api_prompt(ApiPromptInput::Text("fast".to_string()));
        assert!(controller.api_prompt_pending(), "invalid input keeps it");
        assert_eq!(
            controller.api_prompt_error(),
            Some("invalid input: enter a number")
        );
        assert!(results(&mut controller).is_empty(), "nothing is answered");

        controller.resolve_api_prompt(ApiPromptInput::Text("2.5".to_string()));
        assert!(!controller.api_prompt_pending());
        assert_eq!(controller.api_prompt_error(), None, "the error clears");
        assert_eq!(
            results(&mut controller)[0].reply,
            ApiPromptReply::Number(2.5)
        );
    }

    #[test]
    fn an_integer_prompt_refuses_fractions_and_out_of_range_values() {
        let mut controller = controller();
        begin(&mut controller, ApiPromptKind::Integer);
        controller.resolve_api_prompt(ApiPromptInput::Text("1.5".to_string()));
        assert_eq!(
            controller.api_prompt_error(),
            Some("invalid input: enter a whole number")
        );
        controller.resolve_api_prompt(ApiPromptInput::Text("9007199254740993".to_string()));
        assert_eq!(
            controller.api_prompt_error(),
            Some("invalid input: enter a whole number"),
            "values beyond 2^53 cannot round-trip"
        );
        controller.resolve_api_prompt(ApiPromptInput::Text("-7".to_string()));
        assert_eq!(
            results(&mut controller)[0].reply,
            ApiPromptReply::Number(-7.0)
        );
    }

    #[test]
    fn a_keyword_wins_over_the_value_and_keeps_the_callers_spelling() {
        let mut controller = controller();
        let mut prompt = ApiPrompt::new("req-1", ApiPromptKind::String, None);
        prompt.keywords = vec!["Yes".to_string(), "No".to_string()];
        controller
            .begin_api_prompt(prompt)
            .expect("the prompt starts");
        controller.resolve_api_prompt(ApiPromptInput::Text("yEs".to_string()));
        assert_eq!(
            results(&mut controller)[0].reply,
            ApiPromptReply::Keyword("Yes".to_string())
        );
    }

    #[test]
    fn a_string_prompt_keeps_spaces_and_uses_the_default_on_enter() {
        let mut controller = controller();
        let mut prompt = ApiPrompt::new("req-1", ApiPromptKind::String, None);
        prompt.default = Some(ApiPromptDefault::String("plan A".to_string()));
        controller
            .begin_api_prompt(prompt)
            .expect("the prompt starts");
        controller.resolve_api_prompt(ApiPromptInput::Text(" two words ".to_string()));
        assert_eq!(
            results(&mut controller)[0].reply,
            ApiPromptReply::String(" two words ".to_string()),
            "a string answer is not trimmed"
        );

        let mut prompt = ApiPrompt::new("req-2", ApiPromptKind::String, None);
        prompt.default = Some(ApiPromptDefault::String("plan A".to_string()));
        controller
            .begin_api_prompt(prompt)
            .expect("the prompt starts");
        controller.resolve_api_prompt(ApiPromptInput::Confirm);
        assert_eq!(
            results(&mut controller)[0].reply,
            ApiPromptReply::String("plan A".to_string())
        );
    }

    #[test]
    fn enter_with_no_default_answers_none_and_escape_answers_cancel() {
        let mut controller = controller();
        begin(&mut controller, ApiPromptKind::Double);
        controller.resolve_api_prompt(ApiPromptInput::Confirm);
        assert_eq!(results(&mut controller)[0].reply, ApiPromptReply::None);

        begin(&mut controller, ApiPromptKind::Entity);
        controller.resolve_api_prompt(ApiPromptInput::Cancel);
        assert!(!controller.api_prompt_pending());
        assert_eq!(results(&mut controller)[0].reply, ApiPromptReply::Cancel);
    }

    #[test]
    fn an_entity_miss_reprompts_with_its_reject_sentence() {
        let mut controller = controller();
        let mut prompt = ApiPrompt::new("req-1", ApiPromptKind::Entity, None);
        prompt.reject_message = Some("Pick a line".to_string());
        controller
            .begin_api_prompt(prompt)
            .expect("the prompt starts");
        controller.resolve_api_prompt(ApiPromptInput::EntityMiss);
        assert!(controller.api_prompt_pending());
        assert_eq!(controller.api_prompt_error(), Some("Pick a line"));
    }

    #[test]
    fn without_a_prompt_the_input_belongs_to_the_normal_path() {
        let mut controller = controller();
        assert_eq!(
            controller.resolve_api_prompt(ApiPromptInput::Confirm),
            ApiPromptDisposition::NotPrompted
        );
    }

    #[test]
    fn select_all_runs_the_real_command_and_answers_its_ids() {
        let mut controller = controller();
        let ids = controller
            .plugin_select_all()
            .expect("the demo selects all");
        assert!(!ids.is_empty(), "the demo document has selectable geometry");
        let session_ids: Vec<EntityId> = controller
            .session
            .selection
            .refs()
            .iter()
            .map(|reference| reference.entity)
            .collect();
        assert_eq!(ids, session_ids, "the answer is the published selection");
    }
}
mod api_prompt_busy;
pub(crate) use api_prompt_busy::{
    empty_default_reply, expected_keywords, match_keyword, parse_point, typed_reply,
};
pub use api_prompt_busy::{
    ApiPrompt, ApiPromptDefault, ApiPromptDisposition, ApiPromptInput, ApiPromptKind,
    ApiPromptReply, ApiPromptResult, API_PROMPT_BUSY, API_PROMPT_RESULTS_FULL,
    CAD_API_PROMPT_RESULT_CAP,
};
