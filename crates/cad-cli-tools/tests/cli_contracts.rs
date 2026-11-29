//! Integration contracts for the headless CLI binary.
//!
//! These tests invoke the *built* binary (via `CARGO_BIN_EXE_...`) so they
//! exercise the real argument parsing, stdout/stderr split, exit codes and the
//! atomic `--out` write — not just the library API.
//!
//! `assert_cmd` is deliberately not used: it is not a dependency of this
//! workspace, and the audit requires no new third-party crates for this.

#![allow(unused_imports, unused_macros)]
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

#[path = "cli_contracts/cli_contracts_bin.rs"]
mod cli_contracts_bin;
#[path = "cli_contracts/cli_contracts_usage_documents_the_gpu_budget_report_and_exit_c.rs"]
mod cli_contracts_usage_documents_the_gpu_budget_report_and_exit_c;
pub(crate) use cli_contracts_bin::{
    gpu_and_budget_options_accept_valid_values, gpu_and_budget_options_reject_bad_values_as_usage,
    measure_success_reports_structured_numbers, missing_input_exits_non_zero_with_structured_error,
    render_on_empty_drawing_is_an_input_error_not_empty_success,
    render_view_flags_parse_and_inconsistent_combinations_are_usage_errors,
    render_without_png_still_returns_structured_json, render_zero_width_is_a_usage_error, run, s,
    scan_success_is_pure_json_on_stdout, scratch, stderr_json, stdout_json, unique,
    unknown_operation_exits_two_with_usage_code, write_minimal_dwg, BIN,
};
pub(crate) use cli_contracts_usage_documents_the_gpu_budget_report_and_exit_c::{
    clean, failed_operation_never_creates_the_out_file, failed_run_leaves_no_partial_out_file,
    locale_does_not_change_machine_keys,
    missing_required_points_is_a_non_zero_failure_not_empty_success,
    out_writes_file_and_keeps_stdout_empty,
    usage_documents_the_gpu_budget_report_and_exit_code_seven,
};
