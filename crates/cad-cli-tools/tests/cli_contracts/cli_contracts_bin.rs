#![allow(unused_imports, unused_macros)]
use super::*;

/// The compiled CLI binary under test.
pub(crate) const BIN: &str = env!("CARGO_BIN_EXE_cad-cli-tools");
/// A unique scratch directory per test.
pub(crate) fn scratch(tag: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "yacr-cli-{}-{}-{}",
        tag,
        std::process::id(),
        unique()
    ));
    std::fs::create_dir_all(&dir).expect("create scratch dir");
    dir
}
pub(crate) fn unique() -> u64 {
    use std::sync::atomic::{AtomicU64, Ordering};
    static COUNTER: AtomicU64 = AtomicU64::new(0);
    COUNTER.fetch_add(1, Ordering::Relaxed)
}
/// Write a minimal header-only `AC1015` DWG.
///
/// The importer is failsafe: a valid version signature with no recoverable
/// content yields an empty document, which is exactly what the success-path
/// contracts need without shipping authorized CAD fixtures.
pub(crate) fn write_minimal_dwg(dir: &Path) -> PathBuf {
    let mut bytes = vec![0u8; 2048];
    bytes[0..6].copy_from_slice(b"AC1015");
    let path = dir.join("minimal.dwg");
    std::fs::write(&path, bytes).expect("write dwg");
    path
}
pub(crate) fn run(args: &[&std::ffi::OsStr]) -> Output {
    Command::new(BIN).args(args).output().expect("spawn cli")
}
pub(crate) fn s(value: &str) -> &std::ffi::OsStr {
    std::ffi::OsStr::new(value)
}
pub(crate) fn stdout_json(output: &Output) -> serde_json::Value {
    let text = String::from_utf8(output.stdout.clone()).expect("stdout is utf-8");
    serde_json::from_str(&text)
        .unwrap_or_else(|e| panic!("stdout is not pure JSON ({e}): {text:?}"))
}
pub(crate) fn stderr_json(output: &Output) -> serde_json::Value {
    let text = String::from_utf8(output.stderr.clone()).expect("stderr is utf-8");
    // The human line comes first; the structured document is the first JSON
    // value in the stream. Trailing human text (e.g. usage) is ignored.
    let start = text
        .find('{')
        .unwrap_or_else(|| panic!("no structured error document in stderr: {text:?}"));
    let mut stream =
        serde_json::Deserializer::from_str(&text[start..]).into_iter::<serde_json::Value>();
    stream
        .next()
        .unwrap_or_else(|| panic!("no JSON value in stderr: {text:?}"))
        .unwrap_or_else(|e| panic!("stderr error document is not JSON ({e}): {text:?}"))
}

// ---------------------------------------------------------------------------
// stdout is pure JSON; success exits zero
// ---------------------------------------------------------------------------
#[test]
pub(crate) fn scan_success_is_pure_json_on_stdout() {
    let dir = scratch("scan");
    let dwg = write_minimal_dwg(&dir);
    let output = run(&[s("scan"), dwg.as_os_str()]);
    assert!(output.status.success(), "exit: {:?}", output.status);
    assert!(
        output.stderr.is_empty(),
        "success must not write to stderr: {:?}",
        String::from_utf8_lossy(&output.stderr)
    );
    let value = stdout_json(&output);
    assert_eq!(value["schema_version"], 1);
    assert_eq!(value["operation"], "scan");
    assert!(value.get("entities").is_some());
    clean(&dir);
}
#[test]
pub(crate) fn measure_success_reports_structured_numbers() {
    let dir = scratch("measure");
    let dwg = write_minimal_dwg(&dir);
    let output = run(&[s("measure"), dwg.as_os_str(), s("--points"), s("0,0;3,4")]);
    assert!(output.status.success());
    let value = stdout_json(&output);
    assert_eq!(value["operation"], "measure");
    assert_eq!(value["measurement"]["value"], 5.0);
    assert_eq!(value["measurement"]["units"], "DrawingUnits");
    clean(&dir);
}

// ---------------------------------------------------------------------------
// Error path: structured stderr + non-zero exit
// ---------------------------------------------------------------------------
#[test]
pub(crate) fn missing_input_exits_non_zero_with_structured_error() {
    let output = run(&[s("scan"), s("/definitely/not/here.dwg")]);
    assert!(!output.status.success());
    assert_eq!(output.status.code(), Some(1));
    // stdout must stay empty on failure — no partial JSON result.
    assert!(
        output.stdout.is_empty(),
        "stdout must be empty on error: {:?}",
        String::from_utf8_lossy(&output.stdout)
    );
    let value = stderr_json(&output);
    assert_eq!(value["schema_version"], 1);
    assert_eq!(value["operation"], "scan");
    assert_eq!(value["error"]["code"], "invalid_input");
    assert!(value["error"].get("message").is_some());
    assert!(value["error"].get("context").is_some());
}
// The old contract asserted `render` always returned `unsupported`. On native
// it now drives a real headless adapter; on wasm it still returns `unsupported`
// (documented in docs/cli.md and unit-tested under `cfg(target_arch = "wasm32")`).
// A drawing with no drawable bounds is an explicit `invalid_input` failure
// before any GPU work, on every native machine (adapter or not).
#[test]
pub(crate) fn render_on_empty_drawing_is_an_input_error_not_empty_success() {
    let dir = scratch("render-empty");
    let dwg = write_minimal_dwg(&dir);
    let output = run(&[s("render"), dwg.as_os_str()]);
    assert_eq!(output.status.code(), Some(1));
    assert!(output.stdout.is_empty());
    let value = stderr_json(&output);
    assert_eq!(value["operation"], "render");
    assert_eq!(value["error"]["code"], "invalid_input");
    clean(&dir);
}
#[test]
pub(crate) fn render_zero_width_is_a_usage_error() {
    let dir = scratch("render-bad-width");
    let dwg = write_minimal_dwg(&dir);
    let output = run(&[s("render"), dwg.as_os_str(), s("--width"), s("0")]);
    assert_eq!(output.status.code(), Some(2));
    assert!(output.stdout.is_empty());
    let value = stderr_json(&output);
    assert_eq!(value["error"]["code"], "usage");
    clean(&dir);
}
/// The `--view`/`--azimuth`/`--elevation`/`--fov`/`--legacy-shading` parser
/// wiring, end to end through the real binary.
///
/// A consistent 3D flag set is *accepted* (the empty fixture then fails as
/// `invalid_input` before any GPU work, not `usage`), and every inconsistent
/// combination exits `2` with a `usage` code before the drawing is even opened.
#[test]
pub(crate) fn render_view_flags_parse_and_inconsistent_combinations_are_usage_errors() {
    let dir = scratch("render-view-flags");
    let dwg = write_minimal_dwg(&dir);

    // Accepted: a preset, explicit angles with an FOV, and the shading flag.
    for args in [
        vec![s("--view"), s("isometric")],
        vec![s("--view"), s("ISOMETRIC")],
        vec![s("--azimuth"), s("0"), s("--elevation"), s("20")],
        vec![
            s("--azimuth"),
            s("-360"),
            s("--elevation"),
            s("90"),
            s("--fov"),
            s("60"),
        ],
        vec![s("--view"), s("front"), s("--fov"), s("1")],
        vec![s("--legacy-shading"), s("--view"), s("top")],
    ] {
        let mut command = vec![s("render"), dwg.as_os_str()];
        command.extend(args.iter().copied());
        let output = run(&command);
        assert_eq!(
            output.status.code(),
            Some(1),
            "a consistent flag set must parse; stderr: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        let value = stderr_json(&output);
        assert_eq!(
            value["error"]["code"], "invalid_input",
            "the empty fixture must fail on geometry, not usage"
        );
    }

    // Refused: every inconsistent or out-of-range combination is a usage error
    // with exit code 2.
    let cases: Vec<(Vec<&std::ffi::OsStr>, &str)> = vec![
        (vec![s("--view"), s("bogus")], "bogus"),
        (vec![s("--azimuth"), s("0")], "together"),
        (vec![s("--elevation"), s("20")], "together"),
        (
            vec![
                s("--view"),
                s("top"),
                s("--azimuth"),
                s("0"),
                s("--elevation"),
                s("20"),
            ],
            "mutually exclusive",
        ),
        (vec![s("--fov"), s("45")], "--fov"),
        (vec![s("--view"), s("top"), s("--fov"), s("0")], "--fov"),
        (vec![s("--view"), s("top"), s("--fov"), s("200")], "--fov"),
        (
            vec![s("--azimuth"), s("400"), s("--elevation"), s("0")],
            "--azimuth",
        ),
        (
            vec![s("--azimuth"), s("0"), s("--elevation"), s("91")],
            "--elevation",
        ),
    ];
    for (args, needle) in cases {
        let mut command = vec![s("render"), dwg.as_os_str()];
        command.extend(args.iter().copied());
        let output = run(&command);
        assert_eq!(
            output.status.code(),
            Some(2),
            "{args:?} must be a usage error; stderr: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        assert!(output.stdout.is_empty(), "{args:?} must not print a result");
        let value = stderr_json(&output);
        assert_eq!(value["error"]["code"], "usage", "{args:?}");
        let message = value["error"]["message"].as_str().unwrap_or_default();
        assert!(
            message.contains(needle),
            "{args:?}: message {message:?} should name {needle:?}"
        );
    }
    clean(&dir);
}
/// Real-frame contract, gated on an authorized sample checked by the operator.
///
/// Set `YACR_TEST_DWG` to a real DWG to exercise the full headless GPU path.
/// Without it the test prints a clear skip line and returns (no fake evidence).
#[test]
pub(crate) fn render_without_png_still_returns_structured_json() {
    let Some(sample) = std::env::var_os("YACR_TEST_DWG") else {
        eprintln!(
            "SKIP render_without_png_still_returns_structured_json: YACR_TEST_DWG is not set"
        );
        return;
    };
    let sample = PathBuf::from(sample);
    if !sample.is_file() {
        eprintln!(
            "SKIP render_without_png_still_returns_structured_json: YACR_TEST_DWG does not exist: {}",
            sample.display()
        );
        return;
    }

    // 1) No `--png`: a structured frame, stdout is pure JSON, no PNG claim.
    let output = run(&[s("render"), sample.as_os_str()]);
    assert!(
        output.status.success(),
        "render failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    // A successful render now reports its GPU memory on **stderr** (stdout stays
    // pure JSON): one `gpu-memory:` line, plus the documented budget/detail
    // notes. Anything else on stderr would still be a contract violation.
    let diagnostics = String::from_utf8_lossy(&output.stderr).to_string();
    assert!(
        diagnostics
            .lines()
            .any(|line| line.starts_with("gpu-memory: total=")),
        "a successful render must report its GPU memory: {diagnostics:?}"
    );
    for line in diagnostics.lines().filter(|line| !line.is_empty()) {
        assert!(
            line.starts_with("gpu-memory:")
                || line.starts_with("gpu-memory-detail:")
                || line.starts_with("gpu-memory-budget:")
                // The renderer's own note for a malformed `YACR_GPU_BUDGET_MB`
                // in the test runner's environment.
                || line.starts_with("yacr: ignoring "),
            "unexpected stderr on a successful render: {line:?}"
        );
    }
    let value = stdout_json(&output);
    assert_eq!(value["operation"], "render");
    assert_eq!(value["schema_version"], 1);
    assert!(
        value["adapter"]["backend"]
            .as_str()
            .map(|b| !b.is_empty())
            .unwrap_or(false),
        "adapter.backend must be a non-empty string: {value}"
    );
    // The sample has drawable geometry; a background-only frame would be a bug.
    assert!(
        value["pixels"]["non_background"].as_u64().unwrap_or(0) > 0,
        "expected drawn pixels: {value}"
    );
    assert!(value["png"].is_null(), "no --png means png is null");

    // 2) With `--png`: the file is a real PNG written only on success.
    let dir = scratch("render-png");
    let png = dir.join("frame.png");
    let output = run(&[
        s("render"),
        sample.as_os_str(),
        s("--png"),
        png.as_os_str(),
        s("--width"),
        s("800"),
        s("--height"),
        s("600"),
    ]);
    assert!(
        output.status.success(),
        "render --png failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    let value = stdout_json(&output);
    assert_eq!(value["png"]["path"], png.display().to_string());
    let bytes = std::fs::read(&png).expect("PNG written on success");
    assert!(
        bytes.starts_with(&[0x89, b'P', b'N', b'G', 0x0d, 0x0a, 0x1a, 0x0a]),
        "PNG signature missing"
    );
    assert!(value["png"]["bytes"].as_u64().unwrap_or(0) > 0);
    assert_eq!(value["png"]["bytes"].as_u64(), Some(bytes.len() as u64));
    clean(&dir);
}
#[test]
pub(crate) fn unknown_operation_exits_two_with_usage_code() {
    let output = run(&[s("bogus-operation"), s("x.dwg")]);
    assert_eq!(output.status.code(), Some(2));
    let value = stderr_json(&output);
    assert_eq!(value["error"]["code"], "usage");
}
#[test]
pub(crate) fn gpu_and_budget_options_reject_bad_values_as_usage() {
    let dir = scratch("gpu-usage");
    let dwg = write_minimal_dwg(&dir);
    for args in [
        vec!["render", dwg.to_str().unwrap(), "--gpu", "discrete"],
        vec!["render", dwg.to_str().unwrap(), "--gpu"],
        vec!["render", dwg.to_str().unwrap(), "--max-batches", "abc"],
        vec!["render", dwg.to_str().unwrap(), "--max-vertices", "-1"],
        vec!["render", dwg.to_str().unwrap(), "--max-batches"],
        vec!["render", dwg.to_str().unwrap(), "--gpu-budget-mb", "abc"],
        vec!["render", dwg.to_str().unwrap(), "--gpu-budget-mb", "-1"],
        vec!["render", dwg.to_str().unwrap(), "--gpu-budget-mb"],
        vec![
            "render",
            dwg.to_str().unwrap(),
            "--gpu-budget-mb",
            "18446744073709551615",
        ],
        vec![
            "render",
            dwg.to_str().unwrap(),
            "--gpu-budget-percent",
            "abc",
        ],
        vec!["render", dwg.to_str().unwrap(), "--gpu-budget-percent", "9"],
        vec![
            "render",
            dwg.to_str().unwrap(),
            "--gpu-budget-percent",
            "101",
        ],
        vec!["render", dwg.to_str().unwrap(), "--gpu-budget-percent"],
    ] {
        let output = run(&args.iter().map(|a| s(a)).collect::<Vec<_>>());
        assert_eq!(output.status.code(), Some(2), "args {args:?}");
        assert!(output.stdout.is_empty(), "args {args:?}");
        let value = stderr_json(&output);
        assert_eq!(value["error"]["code"], "usage", "args {args:?}");
    }
    clean(&dir);
}
#[test]
pub(crate) fn gpu_and_budget_options_accept_valid_values() {
    let dir = scratch("gpu-ok");
    let dwg = write_minimal_dwg(&dir);
    // render of an empty drawing still parses the options first and fails with
    // `invalid_input` (no drawable geometry) — proving `--gpu`/`--max-batches`
    // are accepted, not usage errors.
    let output = run(&[
        s("render"),
        dwg.as_os_str(),
        s("--gpu"),
        s("high"),
        s("--max-batches"),
        s("0"),
        s("--max-vertices"),
        s("1000000"),
        s("--gpu-budget-mb"),
        s("0"),
        s("--gpu-budget-percent"),
        s("90"),
        s("--gpu-memory-detail"),
    ]);
    assert_eq!(output.status.code(), Some(1));
    let value = stderr_json(&output);
    assert_eq!(value["error"]["code"], "invalid_input");
    clean(&dir);
}
