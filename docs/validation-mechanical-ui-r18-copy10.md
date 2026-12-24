# Mechanical UI copy cleanup — round 18, copy lane 10

Date: 2026-12-25
Branch: `solidworks/r18-copy10` (based on `main`, worktree
`yacr-worktrees/sw26-r18-copy10`)

## Scope

This lane cleans the remaining development wording in every
`draw.kind.*.hint` value. No TSX, Rust, command routing, saves or other
behaviour changed.

Scanned all 749 `draw.kind.*.hint` keys in both catalogs for development
terms (`具名拒绝` / `Named refusal`, `本构建` / `this build`, `未实现` /
`not implemented`, `未建模` / `not modeled` / `not modelled`, `未接线`,
`宿主` / `host`, `pending`, `ADR`, stable codes such as `.unsupported:` /
`unsupported-runtime:` / `not_retained`, plus `按名拒绝` / `refused by name`,
`待定`, and `no-op`). The rewrite keeps the real command behaviours, limits,
command names and supported subsets.

Total: **324 hint keys changed** (321 Chinese values and 318 English values;
the difference is keys where only one locale used development wording). The
generic forms became user language:

- `具名拒绝：...` / `Named refusal: ...` → a plain unavailable sentence;
- `本构建` / `this build` → `当前版本` / `this version`;
- `未实现` / `未建模` / `未接线` → `暂不支持`; `not implemented` /
  `not modeled` / `not modelled` / `not wired` → `not supported`;
- `宿主` / `host` → `当前环境` / `current environment` (rewritten where the
  subject is the application or interface);
- `pending` / `待定` → `暂不可用` / `not available`;
- `.unsupported:`, `unsupported-runtime:` and `xdlist.not_retained` code
  prefixes/suffixes removed while keeping the real filesystem/refusal
  condition;
- `按名拒绝` / `按名称拒绝` / `refused by name` and named no-op wording
  rewritten to plain refusal/read-only wording;
- internal references such as `ADR` and the old stable-reason coverage note
  are absent.

Sampled preserved boundaries include `-BOUNDARY` options, `CLIP`/`CLIPIT`
convexity and refusal rules, `HATCH`/`HATCHEDIT` semantics, `DIMREASSOC`
read-only non-associative dimensions, `PTYPE` bit ranges, `PUBLISH` PDF/DSD
forms, `ATTIN`/`ATTOUT`/`DATAEXTRACTION` filesystem refusals, and the
`PUBLISH`/`SHEETSET` remaining unsupported forms.

No keys were added or removed. All 874 `draw.kind.*` labels are byte-for-byte
unchanged; the seven placeholder-bearing hints keep exactly `{command}` in
both locales.

## Files

- `crates/cad-ui-core/i18n/zh-CN.json` (321 values)
- `crates/cad-ui-core/i18n/en.json` (318 values)
- `apps/desktop-ui/test/ui-copy-clean-batch10.test.ts` (new contract test:
  all 749 hints in both catalogs free of development wording, key/placeholder
  parity, label-map SHA-256 baselines, and semantic samples for LINE/hatch/
  annotation/boundary/clip/ptype/publish)
- `apps/desktop-ui/test/*.test.ts` (affected exact and regex assertions
  aligned with the new copy in boundary, clip, data-extraction, fields,
  image, materials, pdf-options, pedit, point-style, publish(-dsd),
  revision-cloud, system-variables, table, text commands/front, xclip,
  UI-copy batches 5/7/9 and the extended-wave suites; the real command
  limit assertions remain)

## Validation

Tests and builds: **NOT RUN**. The lane brief forbade running test/build
commands and system screenshot tools. No runtime UI evidence is claimed.

Static checks performed:

- Both JSON catalogs parse; key sets remain identical (10593 keys).
- `draw.kind.*.hint` count is 749 in both locales; `draw.kind.*` label count
  is 874; label-map SHA-256 matches the pre-change baseline.
- Placeholder sets are identical between locales for all 749 hints; only the
  seven `{command}` keys carry placeholders and all retain `{command}`.
- Case-insensitive scan of all 749 hints in both locales leaves zero matches
  for the development-term set above.
- Single-line exact catalog assertions in the test tree were compared
  statically against the new catalogs (zero mismatches); multi-line exact
  assertions in the batch 5/7/9 tests were updated to the new values.
- `git diff --check` and `git status --porcelain` were reviewed before the
  explicit-path commit; no files outside the catalog, tests and this
  document are modified.
