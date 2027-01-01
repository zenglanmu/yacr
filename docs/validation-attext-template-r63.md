# Round 63 — `ATTEXT` template directives `C:QUOTE` / `C:DELIM`

Lane `attext-template`, branch `r63/attext-template` (based on `ed4ba29e4`),
date 2027-01-01. Extends the Round 61 lane (`docs/validation-attext-r61.md`)
and the Round 62 lane (`docs/validation-attext-dxf-r62.md`). **All Rust
behaviour below is specified by contract tests that were NOT RUN** (this lane is
forbidden from running cargo/npm); do not read this document as a passing test
record.

## Delivered capability (bounded)

| item | before (R62) | R63 |
|---|---|---|
| template line `C:QUOTE <char>` | refused `attext.template` | accepted: overrides the CDF character-field quote character (default `'`) for the whole template |
| template line `C:DELIM <char>` | refused `attext.template` | accepted: overrides the CDF field delimiter (default `, ` = comma + one space) for the whole template; when set, the single character separates fields with no extra space |
| CDF character value containing the effective quote character | single quote refused `attext.value` | refused `attext.value` for the effective quote character (default `'` or the `C:QUOTE` character); a single quote is ordinary text once `C:QUOTE` replaces it |
| CDF numeric field containing the effective delimiter | n/a (default comma cannot occur in a number) | refused `attext.value` (official rule: the field delimiter must not be a character that can appear in a numeric field) |
| SDF / DXF output | — | the directives are parsed and validated, then ignored (SDF is fixed width with no separators or string delimiters; DXF writes group pairs) |
| default CDF/SDF/DXF bytes without directives | pinned by R61/R62 tests | **unchanged, byte-identical** (no directive = `, ` separator and `'` quote) |
| template-free CDF (`ATTOUT` CSV) | — | untouched |
| command table / `ARGUMENT_SELECTORS` / `RefusalId` / `ExtendedCommandId` / `.ymodel` minor | — | unchanged; no new refusal code; no i18n key added |

Read-only / Viewer-legal unchanged: no transaction, no revision bump, no undo
entry; every refusal happens before `write_named_file` (zero write).

## Official basis

Autodesk, "About Setting Up an Attribute Extraction Template File" (AutoCAD
2023/2026/2027 help):
<https://help.autodesk.com/cloudhelp/2023/ENG/AutoCAD-Core/files/GUID-A1103600-54CB-4FF8-8A62-EF237C890A09.htm>
(and the same page under 2027 ENU/CHS). Quoting the relevant passage:

> By default, character fields are enclosed with single quotes (apostrophes).
> The default field delimiter is a comma. The following two template records
> can be used to override these defaults:
>
> `C:QUOTE c` (Character string delimiter)
> `C:DELIM c` (Field delimiter)
>
> The first nonblank character following the C:QUOTE or C:DELIM field name
> becomes the respective delimiter character. For example, if you want to
> enclose character strings with double quotes, include the following line in
> your attribute extraction template file: `C:QUOTE "`
>
> The quote delimiter must not be set to a character that can appear in a
> character field. Similarly, the field delimiter must not be set to a
> character that can appear in a numeric field.

The same wording appears in the AutoCAD 2010 User's Guide (archived):
<https://www.manualslib.com/manual/405917/Autodesk-057b1-41a111-1001-Autocad-Lt-2010.html?page=313>.
The official CDF sample output in the help page shows fields as
`'DESK', 120.0, 49.5, 'ACME INDUST.', '51-793W', 379.95` — single quotes and
`, ` separators, matching the existing R61 bytes.

### Directive semantics implemented

| rule | behaviour |
|---|---|
| effect | global for the whole template: a directive applies to records regardless of whether it appears before, between or after the field lines (the official text gives no positional rule; the template records are read as a set of overrides) |
| defaults | `quote = '` (single quote), `delimiter = comma + one space` (`, `); no directive keeps the exact R61 bytes |
| `C:QUOTE <char>` | replaces the character-field quote character; character fields are written `"<char><value><char>"` |
| `C:DELIM <char>` | replaces the field separator with exactly `<char>` (one character, **no** extra space). `C:DELIM ,` therefore writes `'A1',2.5`, not `'A1', 2.5`; the default (no `C:DELIM`) keeps `, ` |
| directive name | ASCII case-insensitive (`c:quote`, `C:Delim`); canonical spelling reported in diagnostics is `C:QUOTE` / `C:DELIM` |
| argument | exactly one token holding one non-blank, non-control character after the directive name; separated from the name by whitespace (`C:QUOTE "`, `C:QUOTE |`, `C:DELIM ;`). Any single Unicode scalar is accepted and written verbatim as one character (ASCII recommended) |
| occurrence | each directive may appear at most once in a template; a repeated `C:QUOTE` or `C:DELIM` is `attext.template` |
| field count | directive lines are not field lines: they do not count toward `ATTRIBUTE_EXTRACT_MAX_FIELDS` (256), do not occupy a field-order slot, do not affect the "same field name once" rule, and do not satisfy the "at least one attribute-tag field" rule (a `BL:`-only template plus directives is still refused) |
| quote vs delimiter | the effective quote and delimiter characters must differ; `C:DELIM '` with the default quote, or `C:QUOTE ;` plus `C:DELIM ;`, is `attext.template` (an empty character field `''` would be ambiguous) |
| malformed | missing argument (`C:QUOTE`, `C:DELIM`), a blank-only argument (`C:DELIM\t`), a multi-character token (`C:DELIM ;;`, `C:QUOTE ""`), extra text after the character (`C:DELIM ; EXTRA`), a control character (`C:DELIM \x01`) and a non-whitespace-separated name (`C:QUOTE"` is an unknown directive token) are all `attext.template` with the file path and line number |
| unknown directives | any other `C:` directive (`C:FOO ;`, bare `C:`) is `attext.template`; any other prefixed field (`FOO:BAR`, still `BL:`-checked first) is `attext.template` |
| CDF values | a character value containing the effective quote character is `attext.value` (no escaping invented; a single quote is ordinary text when `C:QUOTE` replaced it); a numeric field whose formatted text contains the effective delimiter is `attext.value` (e.g. `C:DELIM .` with `2.5`); a delimiter inside a quoted character value is ordinary text (`C:DELIM ;` + `'A;1'`); CR/LF/NUL remain `attext.value` |
| SDF | directives are validated and ignored: fields stay padded to their template width with no separator and no quote; values containing `'`, `"` or the delimiter are ordinary characters |
| DXF | directives are validated and ignored: no quote character or field delimiter exists in the DXF group-pair output; a template with directives produces the same bytes as the same template without them, and the CDF numeric-delimiter rule does not apply |
| template-free CDF | unaffected (still the exact `ATTOUT` value CSV) |

### Bounded strictness versus the official wording

The official reader takes "the first nonblank character following the C:QUOTE
or C:DELIM field name" and ignores the rest of the line. This build requires
the character to be the only remaining token on the line: trailing text
(`C:DELIM ; EXTRA`) is refused instead of silently dropped. It also refuses a
repeated directive and an effective quote equal to the effective delimiter;
the official help does not spell out those cases (the official contract only
forbids a quote character that can appear in a character field and a delimiter
that can appear in a numeric field). Those official value constraints are
enforced at write time as the `attext.value` refusals above. The directive
character is taken from the line as a single Unicode scalar, so a multi-byte
character is accepted as one character (the official template is an ASCII
file); no escape sequences (`\t`, `\\`) are interpreted — a backslash is
itself a valid delimiter character.

## Exact CDF bytes (examples pinned by the tests)

Template `ROOM C005000` + `FLOOR N004001`, row ROOM=`A,1`, FLOOR=`2.5`:

```text
no directive:              'A,1', 2.5
C:DELIM ;                  'A,1';2.5
C:DELIM ,                  'A,1',2.5
C:QUOTE " + C:DELIM |      "A,1"|2.5
```

Template `ROOM C005000` + `FLOOR N005003`, row ROOM=`O'Brien`, FLOOR=`2.5`,
with `C:QUOTE "`:

```text
"O'Brien", 2.500
```

Missing tag with `C:QUOTE "` (`NOTE C003000`): `""` (the fill rule unchanged,
wrapped in the effective quote). `C:DELIM .` with FLOOR `2.5` is refused
(`attext.value`) because the formatted number contains the delimiter;
`C:DELIM .` with a C-only template and ROOM `A.1` writes `'A.1'`. SDF/DXF with
the same directive template as the plain template are byte-identical
(`{:<6}{:>4}{:<9}` SDF row, and DXF ATTRIB values `A;1` / `say "hi"` remain
unquoted group-1 text).

## Template grammar (resulting rules)

Each non-empty line is one of:

* `field_name <space> Cwww000|Nwwwddd` — attribute-tag or bounded `BL:` field
  (unchanged from R61/R62);
* `C:QUOTE <char>` / `C:DELIM <char>` — the CDF directives described above.

Blank lines are skipped. At least one field line is required and at least one
must be an attribute-tag field; at most 256 field lines; first field occurrence
wins against duplicates (ASCII case-insensitive); template must be UTF-8
without BOM. Directives may appear anywhere, at most once each. Refusal code
for every template-grammar violation remains `attext.template: <path>[: line N]: ...`.

## Changed files

* `crates/cad-ui-core/src/session/commands/attribute/attribute_extract.rs` —
  `AttributeExtractTemplate` gains `quote: char` (resolved, default `'`) and
  `delim: Option<char>` (`None` = default `, `); parser accepts and validates
  the directives, checks quote≠delimiter after the field rules; `write_delimited_extraction`
  uses the effective quote/separator; `render_numeric_field` takes the template
  and refuses a numeric value containing the effective CDF delimiter;
  module docs updated (grammar, CDF bytes, refusal codes).
* New `crates/cad-ui-core/src/session/commands/attribute/attribute_extract_directive.rs`
  — the directive grammar (`is_cdf_directive_prefix`, `parse_cdf_directive`,
  `DEFAULT_CDF_QUOTE`, `DEFAULT_CDF_FIELD_DELIMITER`, `DEFAULT_CDF_FIELD_SEPARATOR`,
  `DIRECTIVE_USAGE`) and its official-basis/bounded-rules module docs.
* `crates/cad-ui-core/src/session/commands/attribute.rs` — declares the new
  module (`mod attribute_extract_directive;`) and updates the command-family
  grammar summary comment.
* `crates/cad-ui-core/src/session/commands/attribute/attribute_extract_dxf.rs` —
  module docs note that `C:QUOTE`/`C:DELIM` are CDF-only and ignored by DXF (no
  code change; the DXF writer already reads only the template fields).
* `crates/cad-ui-core/src/session/attribute_extraction.rs` — module docs note
  the directives (CDF only; SDF/DXF ignore).
* Tests: `crates/cad-ui-core/src/session/tests/tests_commands/attext_extract.rs`
  (directive acceptance/rejections, CDF writer bytes/refusals, SDF/DXF inert,
  session path + zero-write refusals; old "directives are refused" cases
  replaced), `crates/cad-ui-core/src/session/tests/tests_commands/attext_dxf_extract.rs`
  (new DXF session test proving directives are ignored).
* i18n: only the values of `draw.kind.attext.hint` and `draw.kind.eattext.hint`
  (EN + zh-CN) changed to say the template accepts `C:QUOTE`/`C:DELIM`; no key
  added or removed (key count unchanged).
* Docs: this file; `docs/validation-attext-r61.md` and
  `docs/validation-attext-dxf-r62.md` (R63 follow-up notes + stale
  "directives refused" boundary bullets corrected); `docs/compatibility.md`
  (new Round 63 overview bullet, Round 62 ATTEXT bullet boundary, `ATTEXT` /
  `EATTEXT` / `-EATTEXT` rows); `docs/autocad-2026-command-coverage.md`
  (ATTEXT supplement "R63 增补", `ATTEXT`/`EATTEXT`/`-EATTEXT` rows and the
  ID-table rows 86/332/333).

## Tests added / changed (names)

`crates/cad-ui-core/src/session/tests/tests_commands/attext_extract.rs`:

* new pure: `attext_cdf_template_directives_override_quote_and_delimiter`,
  `attext_sdf_and_dxf_templates_ignore_cdf_delimiter_directives`;
* new session: `attext_cdf_template_directives_set_the_delimiter_and_quote_characters`;
* changed:
  `attext_template_parser_reads_the_official_field_format_and_validates_it`
  (defaults; `C:QUOTE`/lower-case `c:quote`/`C:DELIM` accepted before/between/
  after fields; Unicode char; 256 fields + directives accepted, 257 refused;
  invalid list now covers directive-only, `BL:`-only-with-directive, missing/
  blank/multi-char/extra-text/duplicate/control/unknown `C:` directives,
  quote==delimiter, other prefixed fields; the old
  `C:QUOTE "\nROOM C005000` refusal case moved to the accepted assertions),
  `attext_browser_runtime_and_bad_templates_refuse_with_zero_write`
  (bad-template list now includes the malformed directive cases; the old
  `("delimiter", "C:QUOTE \"\n")` entry became `("directive-only", ...)`), and
  the old single-quote refusal assertion in
  `attext_writers_pin_cdf_and_sdf_bytes_and_refusals` still holds (default
  quote is unchanged).

`crates/cad-ui-core/src/session/tests/tests_commands/attext_dxf_extract.rs`:

* new: `attext_dxf_with_template_ignores_cdf_delimiter_directives` (plain and
  directive template produce identical DXF bytes; values containing `;`, `'`
  and `"` are emitted verbatim).

Existing CDF/SDF/DXF/ATTOUT contract tests are unchanged and expected to keep
passing: the default (no directive) path keeps the exact R61/R62 bytes, and
`AttributeExtractTemplate` is only constructed by the parser (no test or other
crate builds the struct literal).

## Counts and main-control merge notes

* `ARGUMENT_SELECTORS` / `ARGUMENT_COMMANDS` / `RefusalId::ALL` /
  `ExtendedCommandId::ALL` / `COMMAND_TABLE`: **unchanged** (no selector,
  command id or refusal variant added).
* `.ymodel` minor: unchanged (no persistence).
* Front-end grammar: unchanged (template content is host-side; the front-end
  only admits the typed line). Front-end tests untouched.
* i18n key count unchanged; only 2 existing values per catalog changed
  (`draw.kind.attext.hint`, `draw.kind.eattext.hint`, EN + zh-CN). `-EATTEXT`
  hint text was not changed (it never mentioned the directives).
* New test file? No — the new tests are added to the existing included files
  `attext_extract.rs` / `attext_dxf_extract.rs`; `attribute_file.rs` is
  untouched. `attribute_extract.rs` declares the new sibling module
  `attribute_extract_directive` via `attribute.rs` (one new line).
* File sizes: `attribute_extract.rs` 964 lines, `attribute_extract_directive.rs`
  118, `attext_extract.rs` (tests) 985, `attext_dxf_extract.rs` (tests) 527 —
  all ≤ 1000.
* No other lane file touched; no command table / ARGUMENT / count edits.

## Validation status

* **cargo test / cargo check / clippy / npm test / npm run build: NOT RUN** —
  this lane was forbidden from running cargo/npm. All Rust behaviour above is
  contract-test specification, **NOT RUN**.
* `rustfmt --edition 2021 --config skip_children=true` run on every changed
  `.rs` file.
* Static gates run in this worktree (`check-file-size.py`,
  `check-file-naming.py`, `check-i18n.py`, `check-command-docs.py`,
  `check-architecture.py`); results recorded in the lane report. These are
  static checks, not Rust compile/test evidence.
* Evidence boundary: Rust contract tests are NOT RUN until the integrator runs
  them; `cargo check`/`clippy` NOT RUN. No GUI/GPU/pixel/real-device/native
  carrier run. Web/Windows/macOS/Android/iOS NOT VERIFIED.

## Explicit boundaries / not implemented

* The directives affect **CDF only**; SDF and DXF validate and ignore them
  (they have no quote character or field delimiter). A template that uses
  `C:QUOTE`/`C:DELIM` with SDF/DXF is accepted, not refused.
* No escape mechanism: a delimiter/quote character cannot be represented inside
  an unquoted numeric field (refused) or inside a character field for the quote
  character (refused); a delimiter inside a quoted character field is allowed.
* No trailing-text tolerance: the directive character must be the only token
  after the directive name (official reader ignores the remainder; this build
  refuses it).
* No per-field quoting/delimiter overrides, no multi-character delimiters, no
  blank/tab delimiters, no comment lines, no duplicate directives (all
  `attext.template`).
* Directive arguments outside single Unicode scalars (multi-character tokens),
  control characters, missing arguments and the quote==delimiter combination
  are refused; the directives do not count toward the 256-field limit and do
  not replace the attribute-tag requirement.
* `-ATTEXT` remains `-attext.unsupported`; no extraction dialog/wizard; no
  automatic template generation; `constant` is still not special-cased.
