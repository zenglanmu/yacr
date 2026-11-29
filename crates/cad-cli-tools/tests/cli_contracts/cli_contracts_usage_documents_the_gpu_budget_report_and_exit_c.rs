#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn usage_documents_the_gpu_budget_report_and_exit_code_seven() {
    let output = run(&[s("--help")]);
    assert!(output.status.success());
    let text = String::from_utf8(output.stdout).expect("usage is utf-8");
    for needle in [
        "--gpu-budget-mb",
        "--gpu-budget-percent",
        "--gpu-memory-detail",
        "YACR_GPU_BUDGET_MB",
        "YACR_GPU_BUDGET_PERCENT",
        // The report line and the refusal line are part of the documented
        // machine surface, not an implementation detail.
        "gpu-memory: total=",
        "budget_source=<vram-percent|explicit-bytes|unprobed>",
        "gpu-memory-refused: origin=",
        "7 GPU memory refused",
    ] {
        assert!(text.contains(needle), "usage must document {needle:?}");
    }
}
#[test]
pub(crate) fn missing_required_points_is_a_non_zero_failure_not_empty_success() {
    let dir = scratch("short-points");
    let dwg = write_minimal_dwg(&dir);
    let output = run(&[s("measure"), dwg.as_os_str(), s("--points"), s("0,0")]);
    assert_eq!(output.status.code(), Some(1));
    assert!(output.stdout.is_empty());
    let value = stderr_json(&output);
    assert_eq!(value["error"]["code"], "invalid_input");
    clean(&dir);
}

// ---------------------------------------------------------------------------
// Atomic --out
// ---------------------------------------------------------------------------
#[test]
pub(crate) fn out_writes_file_and_keeps_stdout_empty() {
    let dir = scratch("out");
    let dwg = write_minimal_dwg(&dir);
    let out = dir.join("result.json");
    let output = run(&[s("scan"), dwg.as_os_str(), s("--out"), out.as_os_str()]);
    assert!(output.status.success());
    assert!(output.stdout.is_empty(), "stdout must be empty with --out");
    let text = std::fs::read_to_string(&out).expect("out file exists");
    let value: serde_json::Value = serde_json::from_str(&text).expect("out is json");
    assert_eq!(value["operation"], "scan");
    clean(&dir);
}
#[test]
pub(crate) fn failed_run_leaves_no_partial_out_file() {
    // A structurally valid operation whose write target cannot be replaced:
    // `--out` points at an existing directory, so the atomic rename must fail,
    // the temp file must be removed, and no output file may appear.
    let dir = scratch("out-fail");
    let dwg = write_minimal_dwg(&dir);
    let target = dir.join("occupied-dir");
    std::fs::create_dir_all(&target).unwrap();

    let output = run(&[s("scan"), dwg.as_os_str(), s("--out"), target.as_os_str()]);
    assert_eq!(output.status.code(), Some(1));
    assert!(output.stdout.is_empty());
    let value = stderr_json(&output);
    assert_eq!(value["operation"], "scan");
    assert_eq!(value["error"]["code"], "output_write_failed");

    // No `.tmp` leftovers anywhere in the directory.
    let leftovers: Vec<_> = std::fs::read_dir(&dir)
        .unwrap()
        .filter_map(|e| e.ok())
        .filter(|e| e.file_name().to_string_lossy().ends_with(".tmp"))
        .collect();
    assert!(
        leftovers.is_empty(),
        "temp files left behind: {leftovers:?}"
    );
    clean(&dir);
}
#[test]
pub(crate) fn failed_operation_never_creates_the_out_file() {
    let dir = scratch("out-only-on-success");
    let out = dir.join("never.json");
    let output = run(&[s("scan"), s("/missing.dwg"), s("--out"), out.as_os_str()]);
    assert_eq!(output.status.code(), Some(1));
    assert!(!out.exists(), "a failed run must not create --out");
    clean(&dir);
}

// ---------------------------------------------------------------------------
// Locale independence of machine output
// ---------------------------------------------------------------------------
#[test]
pub(crate) fn locale_does_not_change_machine_keys() {
    let dir = scratch("locale");
    let dwg = write_minimal_dwg(&dir);

    let zh = run(&[s("scan"), dwg.as_os_str(), s("--locale"), s("zh-CN")]);
    let en = run(&[s("scan"), dwg.as_os_str(), s("--locale"), s("en")]);
    assert!(zh.status.success() && en.status.success());

    let zh_json = stdout_json(&zh);
    let en_json = stdout_json(&en);
    assert_eq!(zh_json, en_json, "--locale must not change machine output");

    // Both error documents must agree on every machine key; only the leading
    // human line differs.
    let zh_err = run(&[s("render"), dwg.as_os_str(), s("--locale"), s("zh-CN")]);
    let en_err = run(&[s("render"), dwg.as_os_str(), s("--locale"), s("en")]);
    let zh_doc = stderr_json(&zh_err);
    let en_doc = stderr_json(&en_err);
    assert_eq!(
        zh_doc, en_doc,
        "--locale must not change error machine keys"
    );
    clean(&dir);
}
pub(crate) fn clean(dir: &Path) {
    let _ = std::fs::remove_dir_all(dir);
}
