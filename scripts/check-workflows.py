#!/usr/bin/env python3
"""Validate the layered GitHub Actions CI workflows.

Standard library only (PyYAML is used only as an optional extra parse). What it
checks:

  * at least one workflow file exists under ``.github/workflows`` and is
    non-empty;
  * every **required** job is declared as a job key in some workflow and still
    contains its expected command fragment, so the job keeps mirroring the real
    gate instead of drifting into an empty success. The required jobs are the
    genuine compile/check gates that survive the UI replacement:
    ``core-quality``, ``wasm-check``, ``i18n-contracts``, ``shader-validation``,
    ``linux-app``, ``windows-check``, ``macos-check``, ``android-check``; plus
    ``linux-host-smoke``, the headless Wayland runtime gate over the real host
    (presentation/geometry only; software Vulkan);
  * the four release packaging jobs (``linux-release``, ``windows-release``,
    ``macos-release``, ``android-release``) are declared,
    call their real entry point, and keep the ``v*`` tag / manual-dispatch event
    gate so a routine push can never build a release artifact. When credentials
    exist they may **sign** the artifact they build with repository-held
    **self-signed** material (a Windows PFX, an Android keystore, ad-hoc macOS
    ``codesign``, a repository GPG key for the Flatpak OSTree commit); they still
    never publish. The retirement machinery remains
    for future use, but no job is retired today;
  * every **retired** job (none today) is still declared, hard-disabled with an
    unconditional ``if: false`` and a ``RETIRED`` marker, and its only step
    fails non-zero (``exit 1``) if it is ever run. It must NOT carry a mutable
    capability variable (``vars.…``) or a ``secrets.…`` publish path;
  * no required or retired job declares ``continue-on-error: true`` (job-level or
    step-level);
  * the browser pipeline entry points (``scripts/build-web.sh`` plus the shared
    ``scripts/lib/wasm-toolchain.sh``, ``scripts/web-smoke.cjs`` and
    ``scripts/deploy-cloudflare-pages.sh``) are real: the build re-reads the
    ``wasm-bindgen`` pin from ``Cargo.toml`` and compares it with the CLI, runs
    ``cargo build -p app-web --target wasm32-unknown-unknown --profile wasm --locked``
    under the size profile, shrinks the module with pinned ``wasm-opt -Oz`` and
    enforces the 25 MiB Cloudflare Pages ceiling, emits the ``--target web`` glue
    and writes the documented
    ``apps/app-web/dist`` directory it then prints; the smoke waits for the typed
    ``start: ok`` status and labels software rendering; the deploy entry point
    validates every bundle artifact before it hands the directory to wrangler and
    publishes to the project's own ``pages.dev`` hostname (it must not manage a
    custom domain). The ``web-build`` / ``web-smoke`` / ``web-deploy`` jobs are
    required jobs, and ``web-deploy`` must stay gated to ``v*`` tags or a manual
    dispatch.

Each guarantee is enforced structurally (and, when PyYAML is importable, with a
real parse as well) so a mutation that removes a fragment or a disable guard is
reported rather than silently accepted. The script is a guard rail, not a
replacement for a YAML parser or for actually running the workflow.
"""
from __future__ import annotations

import os
import pathlib
import re
import sys

_LIB_DIR = pathlib.Path(__file__).resolve().parent / "lib"
if str(_LIB_DIR) not in sys.path:
    sys.path.insert(0, str(_LIB_DIR))

# The contract tables and the structural/YAML/checkout passes live in
# `scripts/lib/check_workflows/` so each code file stays under the 500-line bound.
# They are re-exported here (unchanged objects) because the workflow contract
# tests load this entry script and call them directly.
from check_workflows.contracts import (  # noqa: E402
    BUILD_WEB_FRAGMENTS,
    BUILD_WEB_OUT_DIR,
    BUILD_WEB_OUT_DIR_RE,
    BUILD_WEB_REPORT_RE,
    BUILD_WEB_SCRIPT,
    CUSTOM_DOMAIN_RE,
    DEPLOY_FRAGMENTS,
    DEPLOY_SCRIPT,
    GATED_JOBS,
    REQUIRED_JOBS,
    RETIRED_JOBS,
    ROOT,
    WASM_TOOLCHAIN_FRAGMENTS,
    WASM_TOOLCHAIN_SCRIPT,
    WEB_SMOKE_FRAGMENTS,
    WEB_SMOKE_SCRIPT,
    WORKFLOW_DIR,
)
from check_workflows.passes import (  # noqa: E402,F401 - re-exported for the tests
    is_true,
    job_block,
    load_yaml,
    structural_pass,
    submodule_checkout_errors,
    workflow_files,
    yaml_pass,
)


def build_web_errors(text: str) -> list[str]:
    """Contract errors for the local bundle script (`scripts/build-web.sh`)."""
    errors: list[str] = []
    if not text.strip():
        return [f"{BUILD_WEB_SCRIPT}: entry point is empty"]
    if "NOT IMPLEMENTED" in text:
        errors.append(
            f"{BUILD_WEB_SCRIPT}: is a retired stub again ('NOT IMPLEMENTED'); the "
            "local browser bundle build must stay runnable"
        )
    for fragment in BUILD_WEB_FRAGMENTS:
        if fragment not in text:
            errors.append(
                f"{BUILD_WEB_SCRIPT}: missing required fragment {fragment!r}"
            )
    declared = BUILD_WEB_OUT_DIR_RE.search(text)
    if declared is None:
        errors.append(
            f"{BUILD_WEB_SCRIPT}: no `readonly OUT_DIR=\"$REPO_ROOT/{BUILD_WEB_OUT_DIR}\"` "
            "declaration for the bundle directory"
        )
    elif declared.group("dir") != BUILD_WEB_OUT_DIR:
        errors.append(
            f"{BUILD_WEB_SCRIPT}: writes {declared.group('dir')!r} but the documented "
            f"bundle directory is {BUILD_WEB_OUT_DIR!r}"
        )
    if BUILD_WEB_REPORT_RE.search(text) is None:
        errors.append(
            f"{BUILD_WEB_SCRIPT}: does not print the directory it wrote (expected "
            "`printf 'artifacts in %s\\n' \"$OUT_DIR\"`)"
        )
    return errors


def wasm_toolchain_errors(text: str) -> list[str]:
    """Contract errors for the shared wasm toolchain (`scripts/lib/...`)."""
    errors: list[str] = []
    if not text.strip():
        return [f"{WASM_TOOLCHAIN_SCRIPT}: is empty"]
    for fragment in WASM_TOOLCHAIN_FRAGMENTS:
        if fragment not in text:
            errors.append(
                f"{WASM_TOOLCHAIN_SCRIPT}: missing required fragment {fragment!r} "
                "(wasm-bindgen pin check / wasm32 build / web glue)"
            )
    return errors


def web_smoke_errors(text: str) -> list[str]:
    """Contract errors for the headless browser smoke (`scripts/web-smoke.cjs`)."""
    errors: list[str] = []
    if not text.strip():
        return [f"{WEB_SMOKE_SCRIPT}: is empty"]
    if "NOT IMPLEMENTED" in text:
        errors.append(
            f"{WEB_SMOKE_SCRIPT}: claims NOT IMPLEMENTED; the smoke must drive the bundle"
        )
    for fragment in WEB_SMOKE_FRAGMENTS:
        if fragment not in text:
            errors.append(f"{WEB_SMOKE_SCRIPT}: missing required fragment {fragment!r}")
    if "process.exit(0)" in text:
        errors.append(
            f"{WEB_SMOKE_SCRIPT}: exits 0 unconditionally; a failing smoke must fail the job"
        )
    return errors


def deploy_script_errors(text: str) -> list[str]:
    """Contract errors for the Cloudflare Pages publish entry point."""
    errors: list[str] = []
    if not text.strip():
        return [f"{DEPLOY_SCRIPT}: is empty"]
    if "NOT IMPLEMENTED" in text:
        errors.append(
            f"{DEPLOY_SCRIPT}: is a retired stub again ('NOT IMPLEMENTED'); the publish "
            "entry point must stay runnable"
        )
    for fragment in DEPLOY_FRAGMENTS:
        if fragment not in text:
            errors.append(f"{DEPLOY_SCRIPT}: missing required fragment {fragment!r}")
    if CUSTOM_DOMAIN_RE.search(text):
        errors.append(
            f"{DEPLOY_SCRIPT}: manages a custom domain; the deployment target is "
            "the project's pages.dev hostname only"
        )
    # The artifact guard must run before the upload: a `pages deploy` invocation
    # that appears before any `[ -s "$DIST/…" ]` check would publish a partial
    # bundle.
    guard = text.find('[ -s "$DIST/')
    upload = text.find("pages deploy")
    if guard == -1:
        errors.append(
            f"{DEPLOY_SCRIPT}: no `[ -s \"$DIST/…\" ]` artifact guard; a partial bundle "
            "could be published"
        )
    elif upload != -1 and guard > upload:
        errors.append(
            f"{DEPLOY_SCRIPT}: the artifact guard runs after the pages upload"
        )
    return errors


def _read_script(rel: str, require_exec: bool = True) -> tuple[str | None, list[str]]:
    path = ROOT / rel
    if not path.is_file():
        return None, [f"{rel}: missing"]
    problems: list[str] = []
    if not os.access(path, os.R_OK):
        problems.append(f"{rel}: is not readable")
    if require_exec and not os.access(path, os.X_OK):
        problems.append(f"{rel}: is not executable (chmod +x required)")
    try:
        return path.read_text(encoding="utf-8"), problems
    except OSError as exc:
        return None, problems + [f"{rel}: cannot read ({exc})"]


def entry_point_pass() -> tuple[list[str], list[str]]:
    """Check the bundle build, the browser smoke and the publish entry point."""
    errors: list[str] = []
    ok: list[str] = []

    text, problems = _read_script(BUILD_WEB_SCRIPT)
    errors.extend(problems)
    if text is not None:
        found = build_web_errors(text)
        errors.extend(found)
        if not found and not problems:
            ok.append(
                f"local entry point '{BUILD_WEB_SCRIPT}' builds the browser bundle "
                f"into {BUILD_WEB_OUT_DIR}"
            )

    text, problems = _read_script(WASM_TOOLCHAIN_SCRIPT, require_exec=False)
    errors.extend(problems)
    if text is not None:
        found = wasm_toolchain_errors(text)
        errors.extend(found)
        if not found and not problems:
            ok.append(
                f"shared wasm toolchain '{WASM_TOOLCHAIN_SCRIPT}' keeps the wasm-bindgen "
                "pin check and the wasm32 size-profile build"
            )

    for rel, contract, label in (
        (WEB_SMOKE_SCRIPT, web_smoke_errors, "drives the built bundle in a browser"),
        (DEPLOY_SCRIPT, deploy_script_errors, "publishes only a validated bundle"),
    ):
        text, problems = _read_script(rel)
        errors.extend(problems)
        if text is None:
            continue
        found = contract(text)
        errors.extend(found)
        if not found and not problems:
            ok.append(f"entry point '{rel}' {label}")

    return ok, errors

def main() -> int:
    files = workflow_files()
    if not files:
        print(f"FAIL: no workflow files (*.yml/*.yaml) under {WORKFLOW_DIR}")
        return 1
    for path in files:
        if not path.read_text(encoding="utf-8").strip():
            print(f"FAIL: empty workflow file {path.relative_to(ROOT)}")
            return 1

    yaml_module = load_yaml()
    declared, retired_declared, errors = structural_pass(files)
    errors.extend(submodule_checkout_errors(files))
    if yaml_module is not None:
        mode = "PyYAML parse + structural pass"
        yaml_declared, yaml_retired, yaml_errors = yaml_pass(files)
        errors.extend(yaml_errors)
        for bucket, extra in ((declared, yaml_declared), (retired_declared, yaml_retired)):
            for key, locations in extra.items():
                bucket.setdefault(key, [])
                for location in locations:
                    if location not in bucket[key]:
                        bucket[key].append(location)
    else:
        mode = "structural text check (PyYAML unavailable)"

    print(f"workflow check mode: {mode}")
    print(f"workflow files: {len(files)}")
    for key in REQUIRED_JOBS:
        locations = declared.get(key, [])
        if locations:
            tag = " (gated)" if key in GATED_JOBS else ""
            print(f"  [ok]   required job '{key}'{tag} declared in {', '.join(sorted(set(locations)))}")
        else:
            print(f"  [FAIL] required job '{key}' is not declared")
            errors.append(f"required job '{key}' is not declared in any workflow")
    for key in RETIRED_JOBS:
        locations = retired_declared.get(key, [])
        if locations:
            print(
                f"  [ok]   retired job '{key}' declared (hard-disabled) in "
                f"{', '.join(sorted(set(locations)))}"
            )
        else:
            print(f"  [FAIL] retired job '{key}' is not declared")
            errors.append(
                f"retired job '{key}' is not declared in any workflow "
                "(a silent removal hides the capability gap)"
            )

    entry_ok, entry_errors = entry_point_pass()
    errors.extend(entry_errors)
    for line in entry_ok:
        print(f"  [ok]   {line}")
    # Entry-point failures are not workflow job failures, but they are still hard
    # errors: a silent stub or a drifted shared toolchain breaks the documented
    # local build.
    for error in entry_errors:
        print(f"  [FAIL] {error}")

    if errors:
        print(f"\n{len(errors)} problem(s):")
        for error in errors:
            print(f"  - {error}")
        return 1

    retired_note = (
        "retired jobs hard-disabled"
        if RETIRED_JOBS
        else "no retired jobs (release jobs are event-gated artifact builders)"
    )
    print(
        f"\nOK: required jobs present with commands intact, {retired_note}, "
        "browser build/smoke/deploy entry points real (deploy tag/dispatch gated), "
        "no continue-on-error: true"
    )
    return 0


if __name__ == "__main__":
    sys.exit(main())
