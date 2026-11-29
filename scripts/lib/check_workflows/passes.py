"""Structural, YAML and checkout passes of `scripts/check-workflows.py`.

Split out of the entry script so each code file stays under the 500-line bound.
Every function takes the same arguments and returns the same buckets; `ROOT`
resolves to the repository root from this module's depth
(`scripts/lib/check_workflows/`), so `path.relative_to(ROOT)` is unchanged.
"""
from __future__ import annotations

import pathlib
import re

from .contracts import (
    GATED_JOB_IF,
    HARD_DISABLE_RE,
    MUTABLE_GATE_RE,
    REQUIRED_JOBS,
    RETIRED_JOBS,
    RETIRED_MARKER,
    ROOT,
    SECRETS_RE,
    TRUE_CONTINUE_ON_ERROR,
    WORKFLOW_DIR,
    WORKFLOW_SUFFIXES,
)


def workflow_files() -> list[pathlib.Path]:
    if not WORKFLOW_DIR.is_dir():
        return []
    return sorted(
        path
        for path in WORKFLOW_DIR.iterdir()
        if path.is_file() and path.suffix in WORKFLOW_SUFFIXES
    )


def is_true(value: object) -> bool:
    if value is True:
        return True
    return isinstance(value, str) and value.strip().lower() == "true"


def job_block(text: str, key: str) -> str | None:
    """Return the text of a top-level job (2-space key) up to the next job."""
    match = re.search(rf"^  {re.escape(key)}\s*:\s*$", text, re.MULTILINE)
    if match is None:
        return None
    rest = text[match.end():]
    if rest.startswith("\n"):
        rest = rest[1:]
    end = len(rest)
    for nxt in re.finditer(r"^  [A-Za-z0-9_-]+\s*:", rest, re.MULTILINE):
        end = nxt.start()
        break
    return rest[:end]

def structural_pass(
    files: list[pathlib.Path],
) -> tuple[dict[str, list[str]], dict[str, list[str]], list[str]]:
    declared: dict[str, list[str]] = {}
    retired_declared: dict[str, list[str]] = {}
    errors: list[str] = []
    for path in files:
        rel = str(path.relative_to(ROOT))
        try:
            text = path.read_text(encoding="utf-8")
        except OSError as exc:
            errors.append(f"{rel}: cannot read ({exc})")
            continue
        if not text.strip():
            errors.append(f"{rel}: workflow file is empty")
            continue
        for key, fragments in REQUIRED_JOBS.items():
            block = job_block(text, key)
            if block is None:
                continue
            declared.setdefault(key, []).append(rel)
            if TRUE_CONTINUE_ON_ERROR.search(block):
                errors.append(
                    f"{rel}: required job '{key}' contains 'continue-on-error: true'"
                )
            if key == "linux-app" and re.search(r"^    if:", block, re.MULTILINE):
                errors.append(f"{rel}: primary linux-app must not be capability-gated")
            for fragment in fragments:
                if fragment not in block:
                    errors.append(
                        f"{rel}: required job '{key}' is missing command fragment "
                        f"{fragment!r}"
                    )
            if key in GATED_JOB_IF and GATED_JOB_IF[key] not in block:
                errors.append(
                    f"{rel}: gated job '{key}' is missing its capability guard "
                    f"{GATED_JOB_IF[key]!r} (a gate must SKIP, never pass silently)"
                )
        for key in RETIRED_JOBS:
            block = job_block(text, key)
            if block is None:
                continue
            retired_declared.setdefault(key, []).append(rel)
            if not HARD_DISABLE_RE.search(block):
                errors.append(
                    f"{rel}: retired job '{key}' must be hard-disabled with an "
                    "unconditional 'if: false'"
                )
            if RETIRED_MARKER not in block:
                errors.append(
                    f"{rel}: retired job '{key}' is missing the 'RETIRED' marker "
                    "that documents its status"
                )
            # Belt-and-braces: even if the disable is ever removed, the retired
            # job's only step must fail non-zero, never pass as an empty success.
            if "exit 1" not in block:
                errors.append(
                    f"{rel}: retired job '{key}' must fail non-zero ('exit 1') if "
                    "it is ever run"
                )
            if MUTABLE_GATE_RE.search(block):
                errors.append(
                    f"{rel}: retired job '{key}' must not carry a mutable 'vars.…' "
                    "capability switch (it could re-enable a stub publish)"
                )
            if SECRETS_RE.search(block):
                errors.append(
                    f"{rel}: retired job '{key}' must not reference repository "
                    "secrets (a publish path was not fully retired)"
                )
            if TRUE_CONTINUE_ON_ERROR.search(block):
                errors.append(
                    f"{rel}: retired job '{key}' contains 'continue-on-error: true'"
                )
    return declared, retired_declared, errors

def yaml_pass(
    files: list[pathlib.Path],
) -> tuple[dict[str, list[str]], dict[str, list[str]], list[str]]:
    """Real parse when PyYAML is available; returns its own errors."""
    import yaml  # type: ignore  # local import: optional dependency

    declared: dict[str, list[str]] = {}
    retired_declared: dict[str, list[str]] = {}
    errors: list[str] = []
    for path in files:
        rel = str(path.relative_to(ROOT))
        try:
            text = path.read_text(encoding="utf-8")
        except OSError as exc:
            errors.append(f"{rel}: cannot read ({exc})")
            continue
        if not text.strip():
            errors.append(f"{rel}: workflow file is empty")
            continue
        try:
            data = yaml.safe_load(text)
        except yaml.YAMLError as exc:
            errors.append(f"{rel}: YAML parse error: {exc}")
            continue
        jobs = (data or {}).get("jobs")
        if not isinstance(jobs, dict):
            errors.append(f"{rel}: no 'jobs' mapping found")
            continue
        for key in REQUIRED_JOBS:
            job = jobs.get(key)
            if job is None:
                continue
            declared.setdefault(key, []).append(rel)
            if not isinstance(job, dict):
                errors.append(f"{rel}: required job '{key}' is not a mapping")
                continue
            if is_true(job.get("continue-on-error")):
                errors.append(
                    f"{rel}: required job '{key}' sets 'continue-on-error: true'"
                )
            if key in GATED_JOB_IF:
                condition = job.get("if")
                if not isinstance(condition, str) or GATED_JOB_IF[key] not in condition:
                    errors.append(
                        f"{rel}: gated job '{key}' is missing its capability guard "
                        f"{GATED_JOB_IF[key]!r} (a gate must SKIP, never pass silently)"
                    )
            steps = job.get("steps") or []
            if key == "linux-app" and "if" in job:
                errors.append(f"{rel}: primary linux-app must not be capability-gated")
            if not isinstance(steps, list):
                errors.append(f"{rel}: required job '{key}' has non-list 'steps'")
                continue
            for index, step in enumerate(steps, start=1):
                if isinstance(step, dict) and is_true(step.get("continue-on-error")):
                    label = step.get("name") or step.get("uses") or f"step {index}"
                    errors.append(
                        f"{rel}: required job '{key}' step '{label}' sets "
                        "'continue-on-error: true'"
                    )
        for key in RETIRED_JOBS:
            job = jobs.get(key)
            if job is None:
                continue
            retired_declared.setdefault(key, []).append(rel)
            if not isinstance(job, dict):
                errors.append(f"{rel}: retired job '{key}' is not a mapping")
                continue
            # `if: false` parses to the boolean False; any string condition (in
            # particular a `vars.…` switch) is a failure.
            if job.get("if") is not False:
                errors.append(
                    f"{rel}: retired job '{key}' must be hard-disabled with "
                    "'if: false' (got " + repr(job.get("if")) + ")"
                )
            if is_true(job.get("continue-on-error")):
                errors.append(
                    f"{rel}: retired job '{key}' sets 'continue-on-error: true'"
                )
    return declared, retired_declared, errors

def load_yaml() -> object | None:
    try:
        import yaml  # type: ignore
    except ImportError:
        return None
    return yaml

def submodule_checkout_errors(files: list[pathlib.Path]) -> list[str]:
    """Every checkout must fetch the `plugins/tch` submodule.

    The Tianzheng decoder lives in its own repository and is mounted at
    ``plugins/tch``. A job that checks out the superproject without submodules
    compiles/tests against an empty directory (or, worse, a stale build output),
    so every ``actions/checkout`` step must set ``submodules``.
    """
    errors: list[str] = []
    for path in files:
        text = path.read_text(encoding="utf-8")
        lines = text.splitlines()
        for index, line in enumerate(lines):
            if "uses: actions/checkout@" not in line:
                continue
            block = "\n".join(lines[index : index + 6])
            if not re.search(r"^\s+submodules:\s*(?:recursive|true)\s*$", block, re.MULTILINE):
                errors.append(
                    f"{path.relative_to(ROOT)}:{index + 1}: actions/checkout does not "
                    "set submodules; plugins/tch would be empty"
                )
    return errors
