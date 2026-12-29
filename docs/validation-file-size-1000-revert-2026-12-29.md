# File-size gate 500 → 1000 lines revert (2026-12-29)

The project's authoritative file-size gate limit is **1000 physical lines** again
(an earlier 2026-12-29 change to 500 was a mistake). The earlier round had
already split some files under the interim 500 limit; those splits stay — only
the gate default is restored.

Changes:

- `scripts/check-file-size.py`: `DEFAULT_LIMIT = 1000`; module docstring now
  says "default 1000-line ceiling".
- `scripts/test-check-file-size.py`: boundary fixture is 1000 lines (pass) /
  1001 lines (fail); the default-limit message, sorting fixture, exemption
  fixture sizes, missing-reason and late-marker expectations all use 1000.
- `AGENTS.md`: the file-size gate command comment says `代码文件 ≤1000 行`.

Not changed: historical validation documents (they record the limit in force at
the time of that round); `--limit N` still overrides the default; the
`file-size-exempt` header-comment contract is unchanged.

Validation (this environment):

- `python3 scripts/check-file-size.py` — PASS: `file-size OK: 8638 code file(s), limit 1000 lines`.
- `python3 scripts/test-check-file-size.py` — PASS (9 tests).
