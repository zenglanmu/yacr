# Round 61 — classic attribute extraction (`ATTEXT` / `-EATTEXT` / `EATTEXT`)

Lane `attext`, branch `r61/attext` (based on `fa0df1913`). Date 2027-01-01.

> **R62 follow-up (`docs/validation-attext-dxf-r62.md`)** supersedes the R61
> DXF / `BL:` boundaries below: `DXF` is now a real bounded ASCII DXF extraction
> format (no template or with a template; the old `attext.dxf_unsupported`
> refusal is removed), the template accepts the 15 official `BL:` block fields
> alongside attribute tags, and `C:QUOTE`/`C:DELIM` stayed refused (superseded
> by the R63 note below). `-ATTEXT` is still `-attext.unsupported`. The rest of
> this file records the R61 state.
>
> **R63 follow-up (`docs/validation-attext-template-r63.md`)** supersedes the
> `C:QUOTE` / `C:DELIM` boundary as well: the CDF template directives are now
> accepted (custom character-field quote character and field delimiter for
> CDF; SDF and DXF validate and ignore them). `-ATTEXT` is still refused and
> the remaining R61 boundaries are unchanged.

## Delivered capability (bounded)

| command | syntax | behaviour |
|---|---|---|
| `ATTEXT` | `ATTEXT <path> [CDF\|SDF\|DXF] [TEMPLATE <path>]` | Extracts the stored attribute values of the **currently selected top-level `INSERT`s** into a user-named file through the host `write_named_file` channel. Read-only: no transaction, no revision bump, no undo entry; Viewer-legal (same selection/read-only shape as `ATTOUT`). |
| `-EATTEXT` | `-EATTEXT <path> [CDF\|SDF\|DXF] [TEMPLATE <path>]` | Command-line spelling of the same lane; identical grammar, formats, writes and `attext.*` refusals. |
| `EATTEXT` | `EATTEXT <path> [CDF\|SDF\|DXF] [TEMPLATE <path>]` | Same lane again, typed only. The bare command has no extraction wizard in this build: the front-end answers `command.unsupported`, a direct bare API call answers the stable `eatttext.needs_path`. |
| `-ATTEXT` | — | Unchanged: keeps the named refusal `-attext.unsupported` (not in `ARGUMENT_SELECTORS`, no typed grammar). It is not an alias of the new lanes. |

All three new spellings are typed-only: a bare `ATTEXT` / `-EATTEXT` / `EATTEXT` is
refused before IPC by the chrome (`requiresArgument: true`) and a bare direct host
call gets the stable `attext.needs_path` / `eatttext.needs_path` /
`-eatttext.needs_path` fallback (`CadError::Unsupported`, zero write). The parser and
format code live in `cad-ui-core`'s session (the same split `ATTOUT`/`ATTIN` use):
the native carrier reads/writes through `cad_platform`, a runtime without a
filesystem answers `unsupported-runtime: attext`.

## Command grammar

```text
ATTEXT <path> [CDF|SDF|DXF] [TEMPLATE <path>]
```

* First token = output path. `split_quoted_tokens` (same tokenizer as the other
  attribute grammars): double-quote a path that contains whitespace; the quotes are
  removed and the path spelling is kept (including its case).
* Options follow in either order, each at most once: a case-insensitive format
  token (`CDF`/`SDF`/`DXF`, default `CDF`) and `TEMPLATE <path>` (`TEMPLATE` is
  case-insensitive, the template path keeps its spelling).
* Unbalanced quote, unknown token, repeated format/template, missing `TEMPLATE`
  value → `attext.argument`.
* Empty output path or any control character in it → `attext.path`; empty template
  path or control character → `attext.template`.
* `DXF` is recognised and refused by name: `attext.dxf_unsupported` (no DXF
  extraction file is written; this is a declared boundary, not an AutoCAD DXF
  extraction clone).
* `SDF` without `TEMPLATE` → `attext.template_required`.
* The typed tail's case is preserved on the way to the host
  (`CASE_PRESERVING_ARGUMENTS` for `ATTEXT`, `-EATTEXT`, `EATTEXT`).

## Output formats (exact bytes)

### CDF without a template (bounded extension of this build)

Writes exactly the `ATTOUT` value CSV: header `block,entity,tag,value`, one row per
stored attribute value, rows ordered by decimal `EntityId` then stored attribute
order, RFC 4180 quoting (only fields containing `,`, `"`, CR or LF are double-quoted
with inner `"` doubled), CRLF after every record. A selection whose `INSERT`s store
no values is `attext.empty` (an empty file is never success). This template-free form
is a documented extension: AutoCAD requires a template for CDF/SDF.

### CDF with a template

One record per selected `INSERT`, columns in template order, fields separated by
`, ` (comma + one space), CRLF after every record. Character (`C`) fields are
single-quoted (`'A1'`); numeric (`N`) fields are unquoted and formatted with the
template's decimal count (`1.0`, `0.00`). Width is not used for CDF padding or
truncation. Example with template order `FLOOR N003001`, `PRICE N006002`,
`ROOM C005000`, `NOTE C004000` and rows ROOM=A1/FLOOR=1 and ROOM=B1/FLOOR=2
(PRICE/NOTE absent):

```text
1.0, 0.00, 'A1', ''
2.0, 0.00, 'B1', ''
```

### SDF with a template

One record per selected `INSERT`, columns in template order, each field padded with
spaces to exactly its template width, no separator or string delimiter, CRLF after
every record. Character fields are **left-aligned** (trailing spaces); numeric
fields are **right-aligned** (leading spaces). A formatted value wider than its field
is refused by name (`attext.width`), never truncated. Example for the template
`ROOM C006000`, `FLOOR N004001`, `PRICE N006002`, `MISSING C003000` with rows
ROOM=A1/FLOOR=2.5 and ROOM=B1/FLOOR absent:

```text
A1     2.5  0.00   
B1     0.0  0.00   
```

(each line is 6+4+6+3 = 19 characters followed by CRLF; the trailing spaces are
part of the fixed-width record.)

### Missing fields and constants

* A template tag not stored on an `INSERT` is filled per the official contract:
  spaces for a `C` field (`''` in CDF, width spaces in SDF), zeros for an `N` field
  (`0`, or `0.00` with the template's decimals; right-aligned in SDF).
* Template mode always emits one record per selected `INSERT`, even when the
  `INSERT` stores no attributes at all (all fields filled per the rule above).
* `constant` is not special-cased (same as `ATTOUT`): only the values stored on the
  `INSERT` are extracted. Attribute tags are matched ASCII case-insensitively; the
  first stored value of a repeated tag wins.
* A character value containing CR, LF or NUL is `attext.value` in both formats; a
  CDF character value containing the single-quote delimiter is `attext.value`
  (no invented escaping; use SDF). An `N` field value that does not parse as a
  finite number is `attext.value`; a missing `N` value is zero.

## Template grammar (official `ATTEXT` CDF/SDF form)

Each non-empty line is `field_name <space> Twwwppp`; blank lines are skipped.

* `T` is `C` (character) or `N` (numeric), case-insensitive;
* `www` is a three-digit field width (`001`..`999`; `000` refused);
* `ppp` is a three-digit decimal count; a `C` field must use `000`; an `N` field
  with `ppp > 0` needs `width >= ppp + 2` (digits + decimal point + decimals;
  `N006002` holds `249.95`);
* the same field name may appear only once (ASCII case-insensitive);
* at least one field line is required; at most `ATTRIBUTE_EXTRACT_MAX_FIELDS` (256);
* R61 supported only attribute-tag fields: `BL:` block-property fields and the
  `C:QUOTE` / `C:DELIM` delimiter-directive lines were refused by name
  (`attext.template`), as were extra tokens, a missing/invalid type char and a
  field name longer than 255 characters. **R62/R63:** the 15 official `BL:`
  fields and the `C:QUOTE`/`C:DELIM` directives are accepted (see
  `docs/validation-attext-dxf-r62.md` and
  `docs/validation-attext-template-r63.md`); extra tokens, a missing/invalid
  type char and a field name longer than 255 characters remain refused.

The template is read through the host `read_named_file` channel as UTF-8; a
non-UTF-8 template or one starting with a UTF-8 byte-order mark is
`attext.template` (a BOM would otherwise become part of the first field tag and
silently never match), a missing/unreadable one is
`attext.template_read_failed: <path>: <reason>`.

## Selection contract

Same as `ATTOUT`: the current selection, one or more directly addressable top-level
`INSERT`s in the command's document. Deduplicated by stable `EntityId` and ordered
by decimal id. Refusals (all zero-write):

* `attext.no_selection` — nothing is selected;
* `attext.not_insert` — no document open, a member/sub-element of a block instance,
  a missing entity, a non-`INSERT`, or a block without a registered name;
* `attext.empty` — template-free CDF with no stored attribute values.

`ATTEXT` extracts the **current selection** (not "all INSERTs in the drawing"): the
official prompts are replaced by the typed line + selection contract, exactly like
`ATTOUT`.

## Stable refusal codes

| code | when |
|---|---|
| `attext.argument` | unbalanced quote; unknown token; repeated format or `TEMPLATE`; missing template path |
| `attext.path` | output path empty or containing a control character |
| `attext.template` | template path empty/control; non-UTF-8 template; template outside the grammar (`attext.template: <path>: line N: ...`) |
| `attext.template_required` | `SDF` without `TEMPLATE` |
| `attext.dxf_unsupported` | `DXF` requested (with or without a template path) |
| `attext.template_read_failed: <path>: <reason>` | host cannot read the template |
| `attext.value` | non-numeric value for an `N` field; CR/LF/NUL in a character value; single quote in a CDF character value |
| `attext.width` | SDF value wider than its template field |
| `attext.no_selection` / `attext.not_insert` / `attext.empty` | selection rule (above) |
| `unsupported-runtime: attext` | this host has no filesystem (template read or output write) |
| `attext.write_failed: <path>: <reason>` | platform refused the write |
| `attext.needs_path` / `eatttext.needs_path` / `-eatttext.needs_path` | bare direct API call (no typed line); `CadError::Unsupported` fallback |
| `-attext.unsupported` | `-ATTEXT` kept as the Wave-5 named refusal |

Every refusal happens before `write_named_file`, so a refused extraction creates or
overwrites nothing. On success the session records the admitted selector
(`record_command(selector)`), clears the error and sets one external status line
(`ATTEXT: wrote N block record(s) / attribute value row(s) as CDF|SDF to <path>...;
the drawing was not modified`).

## Changed files

* New: `crates/cad-ui-core/src/session/commands/attribute/attribute_extract.rs`
  (pure grammar, template parser, CDF/SDF writers); re-exported from `parse_attribute.rs`,
  module declared in `commands/attribute.rs`.
* New: `crates/cad-ui-core/src/session/attribute_extraction.rs` (session dispatch:
  parse → authorize → selection → template read/parse → format → host write → record/status).
* New: `crates/cad-ui-core/src/session/tests/tests_commands/attext_extract.rs`
  (included from `attribute_file.rs`; shares the `ATTOUT`/`ATTIN` fixture).
* Selector constants: `attdef_selector.rs` (`ATTEXT_SELECTOR`, `DASH_EATTEXT_SELECTOR`,
  `EATTEXT_SELECTOR`); `ARGUMENT_SELECTORS` in `argument_table.rs` (+3 after
  `ATTOUT`/`ATTIN`); dispatch in `attribute_arguments.rs` and
  `point_style/argument_command.rs`; `mod attribute_extraction` in `session/mod.rs`.
* App fallback: `crates/cad-app/src/app_extended_refusals5.rs` — bare `ATTEXT` /
  `EATTEXT` / `-EATTEXT` fallbacks changed from the stale `*.unsupported` strings to
  `attext.needs_path` / `eatttext.needs_path` / `-eatttext.needs_path`; `-ATTEXT`
  keeps `-attext.unsupported`. `command_id/extended.rs` and `app_dispatch.rs` doc
  comments updated. `crates/cad-app/src/tests/extended_refusals5.rs` updated
  (`REFUSALS` 13 → 10 entries, new bare-fallback test).
* Front-end: `argument-attribute-grammar.ts` (`isAttributeExtractionArgument` +
  3 typed-only rows), `command-text.ts` (`CASE_PRESERVING_ARGUMENTS` +3),
  `argument-spec.ts` / `commands.ts` / `catalog-view-file.ts` comments.
* Front-end tests: new `attext-extract.test.ts`; `extended-wave5.test.ts` updated
  (ATTEXT/-EATTEXT/EATTEXT move from refusals to typed real commands; `-ATTEXT`
  stays a refusal); `ARGUMENT_COMMANDS` key-count 436 → 439 and the three full key
  snapshots updated.
* i18n: only the values of the four existing `draw.kind.{attext,dashattext,eattext,dasheattext}.hint`
  keys changed (EN + zh-CN); no key added/removed (catalog stays **11545** keys).
* Rust golden list: `the_snapunit_grammar_is_the_documented_one_and_r.rs` adds
  `"ATTEXT", "-EATTEXT", "EATTEXT"` after `"ATTIN"` (`ARGUMENT_SELECTORS` 320 → 323).
* Docs: `docs/autocad-2026-command-coverage.md` (new 2027-01-01 supplement, main
  table rows for `ATTEXT`/`EATTEXT`/`-EATTEXT`/`-ATTEXT`, ID-table rows 85/86/332/333,
  2026-12-06 note cross-reference); `docs/compatibility.md` (Wave 5 rows for
  `ATTOUT`, `ATTEXT`, `-ATTEXT`, `EATTEXT`, `-EATTEXT`); this file.

## Counts and main-control merge notes

* `ARGUMENT_SELECTORS` (Rust): 320 → **323** (+3: `ATTEXT`, `-EATTEXT`, `EATTEXT`,
  after `ATTOUT`/`ATTIN`); `-ATTEXT` deliberately not added. `check-command-docs.py`
  reports **323** argument selectors.
* Front-end `ARGUMENT_COMMANDS`: 436 → **439** (+3). The 21 files with a
  `length, 436` assertion were changed to 439 (this lane counted 21, not 20):
  `bim-r15/16/17/18/19-detail-level/20/21/22/23/25/26/27/28/31/36/45/52-registry.test.ts`,
  `design-table-import-command.test.ts`, `revision-table-export.test.ts`,
  `table-list-exports.test.ts`, `viewbase-argument.test.ts`.
* Full key snapshots updated with `"ATTEXT", "-EATTEXT", "EATTEXT"` right after
  `"ATTIN"`: `zoom-argument.test.ts`, `point-display-sysvar.test.ts`,
  `zoom-window-previous.test.ts`.
* `RefusalId::ALL` is **unchanged** (298): `ATTEXT`/`-ATTEXT`/`EATTEXT`/`-EATTEXT`
  were never `RefusalId` variants (they are `ExtendedCommandId` variants). The
  "refusal table" change is the app-side reason strings in
  `app_extended_refusals5.rs` and the `extended_refusals5.rs` contract list
  (13 → 10 old-reason entries + 3 new `needs_path` fallbacks).
* `ExtendedCommandId::ALL` unchanged; no new command id was introduced.
* i18n key count unchanged at **11545**; only 4 hint values in each catalog changed.
* `check-i18n.py`, `check-file-size.py`, `check-file-naming.py`,
  `check-command-docs.py` and `check-architecture.py` pass (static gates, see below).
* Merge with the `viewdetail` lane: it also edits the three snapshots and the
  count-test files. This lane's delta is exactly `+3` keys after `"ATTIN"` and
  `436 → 439`; the combined result should be `+5` keys and `436 → 441`.
* Conformance harness (NOT run, not hand-edited): `docs/command-conformance/specs/attext.json`
  still drives the bare `ATTEXT` line expecting `attext.unsupported`;
  `docs/command-conformance/status.json`/`status.md` record that old PASS. After
  this lane bare `ATTEXT` is refused locally (`command.unsupported`, typed-only)
  and a direct bare host call answers `attext.needs_path`; the spec/status must
  be regenerated by the conformance harness (outside this lane's scope).

## Tests added / changed (names)

cad-ui-core (`crates/cad-ui-core/src/session/tests/tests_commands/attext_extract.rs`,
run via the `attribute_file` test module):

* pure: `attext_parse_accepts_the_documented_grammar_and_refuses_by_name`,
  `attext_template_parser_reads_the_official_field_format_and_validates_it`,
  `attext_default_cdf_is_the_attout_value_csv`,
  `attext_writers_pin_cdf_and_sdf_bytes_and_refusals`;
* session: `attext_default_cdf_writes_the_same_bytes_as_attout_and_is_read_only`,
  `attext_cdf_with_template_writes_one_quoted_record_per_insert_in_template_order`,
  `attext_cdf_keeps_commas_and_double_quotes_inside_single_quoted_character_fields`,
  `attext_sdf_with_template_pads_fixed_width_fields_left_for_text_right_for_numbers`,
  `attext_template_mode_accepts_inserts_without_stored_values`,
  `attext_extraction_is_viewer_legal_and_writes_through_the_host_channel`,
  `attext_and_eatttext_spellings_share_the_extraction_lane`,
  `attext_browser_runtime_and_bad_templates_refuse_with_zero_write`.

cad-app (`crates/cad-app/src/tests/extended_refusals5.rs`, updated):
`every_wave5_refusal_answers_with_its_exact_stable_reason`,
`wave5_refusals_are_also_available_in_viewer_mode`,
`the_graduated_extraction_bare_forms_answer_needs_path_not_the_old_refusal`,
`a_caller_payload_is_refused_before_the_feature_reason`.

Front-end: `apps/desktop-ui/test/attext-extract.test.ts` (5 tests: admitted typed
forms, case-preserving paths, bare selectors, malformed lines, predicate mirror);
`extended-wave5.test.ts` updated for the three graduated spellings.

## Validation status

* **cargo test / cargo check / clippy / npm test / npm run build: NOT RUN** — this
  lane was explicitly forbidden from running cargo/npm. All Rust behaviour above is
  specified by the new and updated contract tests, which are **NOT RUN**; do not
  read this document as a passing test record.
* Front-end pure-logic tests were run directly with `node --test` (not `npm`):
  `test/attext-extract.test.ts` (**5/5 pass**); a combined run of
  `attribute-file.test.ts`, `extended-wave5.test.ts`, `zoom-argument.test.ts`,
  `point-display-sysvar.test.ts`, `zoom-window-previous.test.ts` and
  `bim-r15-registry.test.ts` reported **34 pass / 1 fail**, the single failure
  being `bim-r15-registry.test.ts` failing to load because the `plugins/ai-agent`
  submodule is absent in this worktree (environment, not this change); a rerun of
  `attribute-file.test.ts` + `extended-wave5.test.ts` + `point-display-sysvar.test.ts`
  was **18/18 pass**; `command-suggestions.test.ts` **29/29 pass**; and
  `viewbase-argument.test.ts` + `design-table-import-command.test.ts` +
  `revision-table-export.test.ts` + `table-list-exports.test.ts` **16/16 pass**
  (count assertions 439). TS syntax checked with
  `node --experimental-strip-types --check`.
* Static gates run in this worktree: `python3 scripts/check-i18n.py` (OK, 11545
  keys), `check-file-size.py` (OK), `check-file-naming.py` (OK),
  `check-command-docs.py` (OK; argument selectors 323), `check-architecture.py`
  (OK). `rustfmt --edition 2021 --config skip_children=true` was run (and
  `--check` re-verified) on every changed `.rs` file.
* Evidence boundary: Rust contract tests are NOT RUN until the integrator runs
  them; front-end evidence covers only the pure grammar/catalog logic above. No
  GUI/GPU/pixel/real-device/native-carrier run. Web/Windows/macOS/Android/iOS
  NOT VERIFIED.

## Explicit boundaries / not implemented

* DXF extraction: `attext.dxf_unsupported` (no DXF extract file is produced).
* `-ATTEXT`: keeps `-attext.unsupported`; use `ATTEXT`/`-EATTEXT`/`EATTEXT`.
* Template: R61 accepted attribute-tag fields only; `BL:` block-property
  fields, `C:QUOTE`/`C:DELIM` directives and comment lines were refused
  (`attext.template`). **R62/R63:** `BL:` fields and the two CDF directives are
  supported (see `docs/validation-attext-template-r63.md`); comment lines
  remain refused.
* No template `CDF`: bounded ATTOUT-compatible extension, not the official
  template-driven CDF (official CDF/SDF both require a template).
* No extraction dialog/wizard, no interactive prompts: typed line + current
  selection.
* Selection is the current selection, never "all INSERTs in the drawing".
* No CDF single-quote escaping (refused) and no SDF truncation (refused).
* `constant` is not special-cased; nested INSERT members/sub-elements are not
  extracted.
* No DXF/DWG attribute-extraction compatibility claim; the template parser is a
  strict subset of the official CDF/SDF template grammar.
