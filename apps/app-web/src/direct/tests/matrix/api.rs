//! The **mutating** transport on both carriers: submit/poll and the commit round
//! trip, compared through the same harness the read matrix uses.

#![allow(unused_imports, unused_macros)]
use super::*;

mod a_create_then_read_round_trip_is_the_same_on_bot;
mod object_read_cases;
pub(crate) use a_create_then_read_round_trip_is_the_same_on_bot::{
    a_create_then_read_round_trip_is_the_same_on_both_paths,
    an_editor_prompt_is_answered_on_both_paths,
    an_escaped_editor_prompt_answers_cancel_on_both_paths, desktop_poll,
    select_all_answers_immediately_on_both_paths,
};
pub(crate) use object_read_cases::{
    a_commit_round_trip_is_the_same_on_both_paths, desktop_submit_poll, direct_submit_poll,
    submission_args, the_desktop_submit_queue_refuses_a_duplicate_and_a_full_queue,
    OBJECT_READ_CASES,
};
