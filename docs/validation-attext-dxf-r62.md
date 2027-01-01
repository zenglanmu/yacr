# Round 62 — `ATTEXT` DXF extraction and `BL:` block template fields

Lane `attext-dxf`, branch `r62/attext-dxf` (based on `ccd0e0a53`), date 2027-01-01.
Extends the Round 61 lane (`docs/validation-attext-r61.md`). **All Rust/front-end
behaviour below is specified by contract tests that were NOT RUN** (this lane is
forbidden from running cargo/npm); do not read this document as a passing test
record.

> **R63 follow-up (`docs/validation-attext-template-r63.md`)** supersedes the
> `C:QUOTE` / `C:DELIM` boundary below: the two CDF template directives are now
> accepted (custom character-field quote character and field delimiter for CDF;
> SDF and DXF validate and ignore them). Everything else in this file records
> the R62 state.

## Delivered capability (bounded)

| item | before (R61) | R62 |
|---|---|---|
| `ATTEXT`/`-EATTEXT`/`EATTEXT <path> DXF` | refused `attext.dxf_unsupported` | writes a **bounded ASCII DXF extraction subset** through the host `write_named_file` channel; success diagnostics report the format as `DXF` and the count as `block record(s)` |
| `... DXF TEMPLATE <path>` | refused `attext.dxf_unsupported` | template is read/validated through the host `read_named_file` lane; its attribute-tag fields select and order the `ATTRIB` records (bounded extension: official AutoCAD needs no template for DXF) |
| template `BL:` fields | refused `attext.template` | the 15 official `BL:` block fields are accepted (kinds validated) and mix with attribute tags in template order; a template with only `BL:` fields is refused (official rule: at least one attribute-tag field) |
| `C:QUOTE` / `C:DELIM` | refused | still refused by name (`attext.template`) in R62; **R63 implements them** (`docs/validation-attext-template-r63.md`) |
| `-ATTEXT` | `-attext.unsupported` | unchanged: **still refused** (no new ARGUMENT selector, no command-table count change) |

Read-only / Viewer-legal unchanged: no transaction, no revision bump, no undo
entry; the only writes are the host file write and the session status/error state.
Every refusal happens before `write_named_file` (zero write).

## DXF format decision and basis

Official AutoCAD command reference for `-ATTEXT` (2026):
<https://help.autodesk.com/view/ACD/2026/CHS/?guid=GUID-BE49A430-DACA-4B9C-A0B0-34EB55D0EE26>
says the DXF option "Produces a subset of the AutoCAD Drawing Interchange File
format containing only block reference, attribute, and end-of-sequence objects.
DXF-format extraction requires no template. The file name extension `.dxx`
distinguishes the output file from normal DXF files."

A classic AutoCAD `.dxx` file is a **bare entity stream**: `0 INSERT` (group 5
handle, `100 AcDbEntity`, group 8 layer, `66 = 1`, `100 AcDbBlockReference`,
group 2 block name, 10/20/30 insertion point, 41/42/43 scales, 50 rotation),
then per attribute `0 ATTRIB` (`100 AcDbAttribute`, group 1 value, group 2 tag,
group 70 flags), then `0 SEQEND` (`100 AcDbSequenceEnd`), ending in `0 EOF`, with
**no `SECTION` wrapper**. (Record layout confirmed from archived AutoCAD DXX
output samples, e.g. the 2003 EPDM-to-CAD sample:
<http://archive-direct.midrange.com/mapics-l/200304/msg00037.html>; the 2007
MJTD forum sample shows the same codes plus `100 AcDbAttribute`.)

### What this build writes (documented bounded format)

The same record types inside a **valid ASCII DXF file** so a DXF reader can read
them back:

```text
  0
SECTION
  2
HEADER
  9
$ACADVER
  1
AC1015
  0
ENDSEC
  0
SECTION
  2
ENTITIES
  0
INSERT
  5
<handle>
100
AcDbEntity
  8
<layer>
 66
1
100
AcDbBlockReference
  2
<block>
 10
<x>
 20
<y>
 30
<z>
 41
<sx>
 42
<sy>
 43
<sz>
 50
<rotation degrees>
  0
ATTRIB
100
AcDbEntity
100
AcDbAttribute
  1
<value>
  2
<tag>
 70
0
  ... (one ATTRIB per emitted attribute, in stored order or template order)
  0
SEQEND
100
AcDbEntity
100
AcDbSequenceEnd
  0
ENDSEC
  0
EOF
```

* CRLF line endings; group code right-aligned in a three-character field
  (`"  0"`, `" 66"`, `"100"`); reals have a decimal point (`0.0`, `1.0`,
  `90.0`, `33.035638`); negative zero is normalised to `0.0`.
* Only `INSERT` / `ATTRIB` / `SEQEND` records inside `HEADER` + `ENTITIES`; no
  block definitions, tables or objects. **No AutoCAD `.dxx` byte-compatibility
  claim** — the `SECTION`/`ENTITIES` wrapper is added, and the `HEADER` section
  declares `AC1015`.
* Group 5 (and `BL:HANDLE`) = the INSERT's stored DXF source handle
  (`DbObject::source_handle`) when the drawing carries one, otherwise the
  decimal stable entity id (`ATTOUT`'s `entity` token). A documented bounded
  mapping, not an AutoCAD handle registry.
* `ATTRIB` and `SEQEND` omit group 5 (their handles are not carried by the
  extraction model); `ATTRIB` omits group 8 (a reader defaults it to `0`) and
  always writes `70 = 0` (flags are not carried per extracted value).
* INSERT group 8 is the INSERT's real layer name from the drawing layer table
  (`"0"` when the layer id has no row); group 10/20/30 is the placement
  transform's translation; 41/42/43 are the lengths of the transformed local
  axes; 50 is the angle of the transformed local X axis in degrees.
* No template: every stored attribute of the INSERT is emitted in stored order.
  A selection whose INSERTs store no attribute value at all is `attext.empty`
  (session rule, same as template-free CDF).
* With `TEMPLATE`: only the attribute-tag fields produce `ATTRIB` records, in
  template order; a tag absent from the INSERT is filled with the CDF/SDF fill
  rule (empty text for `C`, template-formatted zero for `N`). `BL:` fields add
  no `ATTRIB` (the `INSERT` record already carries block name, handle, layer
  and placement).
* A DXF group value is one line: CR, LF or NUL in any emitted text (block name,
  handle, layer, tag, value) is `attext.value`. A single quote is ordinary DXF
  text (no quote delimiter in DXF), unlike CDF. A non-finite block property
  (insertion point, scale, rotation) is `attext.value`.

### Read-back

The tests parse the output with an independent test-local `(group code, value)`
pair/record reader and pin the exact bytes, the record order
(`SECTION/ENDSEC/SECTION` then `INSERT/ATTRIB…/SEQEND` then `ENDSEC/EOF`) and the
group values. **acadrust 0.7.0 read-back was NOT RUN.** The format was designed
against the acadrust 0.7.0 reader source: `read_entities` reads an `ENTITIES`
section, `read_insert` collects trailing `ATTRIB` entities when group `66 = 1`
until `SEQEND`, and `read_attrib` reads group 1 (value) and group 2 (tag) with
defaults for a missing layer/handle. `cad-ui-core` has no acadrust dependency,
so no acadrust assertion was added here.

## `BL:` block template fields (15 official fields)

Field list basis: Autodesk "About Setting Up an Attribute Extraction Template
File" (2027 ENU/CHS):
<https://help.autodesk.com/view/ACAD_E/2027/CHS/?guid=GUID-A1103600-54CB-4FF8-8A62-EF237C890A09>
(and the AutoCAD 2007 User's Guide list). Each `BL:` name accepts only its
official kind; canonical spelling is upper-case (`bl:name` parses as `BL:NAME`).
The same field may appear only once (ASCII case-insensitive, like attribute
tags). Up to `ATTRIBUTE_EXTRACT_MAX_FIELDS` = 256 fields.

| field | kind | value (bounded mapping) |
|---|---|---|
| `BL:NAME` | C | referenced block name |
| `BL:LEVEL` | N | block nesting level: always `1` (only top-level INSERTs are extracted) |
| `BL:X`, `BL:Y`, `BL:Z` | N | insertion point (placement transform translation) |
| `BL:NUMBER` | N | block counter: always `1` (plain INSERTs only; no MINSERT arrays) |
| `BL:HANDLE` | C | effective handle token: stored DXF source handle, else decimal stable entity id |
| `BL:LAYER` | C | INSERT layer name (`"0"` when the layer row is missing) |
| `BL:ORIENT` | N | rotation in degrees: `atan2` of the transformed local X axis; `0.0` when degenerate |
| `BL:XSCALE`, `BL:YSCALE`, `BL:ZSCALE` | N | lengths of the transformed local X/Y/Z axes |
| `BL:XEXTRUDE`, `BL:YEXTRUDE`, `BL:ZEXTRUDE` | N | unit image of the transformed local Z axis; all zeros when degenerate |

`AttributeExtractInsert` now carries `handle`, `layer`, `level`, `insertion`,
`rotation`, `scale`, `extrusion`, derived in the session from
`DbObject::source_handle`, the layer table and the INSERT's `Transform3`
(`attribute_extract_block_properties`). Values mix with attribute tags in
template order for CDF/SDF; in DXF they are represented by the INSERT record.

Refusals (`attext.template`, zero write): unknown `BL:` name; kind not matching
the official kind (`BL:NAME`/`BL:HANDLE`/`BL:LAYER` must be `C`,
`BL:LEVEL`/`BL:X`/`Y`/`Z`/`NUMBER`/`ORIENT`/`XSCALE`/`YSCALE`/`ZSCALE`/
`XEXTRUDE`/`YEXTRUDE`/`ZEXTRUDE` must be `N`); a template with no attribute-tag
field (e.g. `BL:` fields only); unknown or malformed prefixed fields. In R62
the `C:QUOTE`/`C:DELIM` directives were refused too; **R63 accepts them**
(CDF-only quote/delimiter overrides; SDF/DXF validate and ignore them, see
`docs/validation-attext-template-r63.md`).

## Stable refusal codes (delta from R61)

* **Removed**: `attext.dxf_unsupported` (DXF is now a real format).
* `attext.template`: extended with unknown/wrong-kind `BL:` fields and a
  template with no attribute-tag field (R62); R63 adds the malformed/unknown
  `C:` directive refusals while accepting valid `C:QUOTE`/`C:DELIM` directives.
* `attext.value`: extended to DXF CR/LF/NUL in any emitted text and non-finite
  block properties. (A CDF single-quote value is still `attext.value`; a DXF
  single quote is allowed. `N` field non-numeric value is still `attext.value`.)
* Unchanged: `attext.argument`, `attext.path`, `attext.template_required`,
  `attext.template_read_failed`, `attext.width`, `attext.no_selection`,
  `attext.not_insert`, `attext.empty`, `unsupported-runtime: attext`,
  `attext.write_failed`, `*.needs_path`, `-attext.unsupported`.

## Changed files

* `crates/cad-ui-core/src/session/commands/attribute/attribute_extract.rs` —
  template parser accepts the 15 `BL:` fields (kind validation, at least one
  attribute-tag field), `AttributeExtractInsert` carries handle/layer/block
  properties, `AttributeExtractField` resolves `BL:` values, CDF/SDF writer
  renders mixed `BL:` + tag fields in template order,
  `attribute_extract_block_properties` derives block properties from the
  placement transform; DXF dispatch hooks.
* New `crates/cad-ui-core/src/session/commands/attribute/attribute_extract_dxf.rs`
  — the bounded ASCII DXF extraction writer (module docs record the official
  `.dxx` record layout, the divergence and the group-code mapping).
* `crates/cad-ui-core/src/session/commands/attribute.rs` — declares
  `attribute_extract_dxf`; `parse_attribute.rs` re-exports
  `write_attribute_dxf_default`, `attribute_extract_block_properties`,
  `AttributeExtractBlockProperties`.
* `crates/cad-ui-core/src/session/attribute_extraction.rs` — module docs updated;
  builds the extended `AttributeExtractInsert` (handle/layer/transform
  properties); template-free DXF success path; `records`/label report DXF as
  `block record(s)`.
* Tests: `crates/cad-ui-core/src/session/tests/tests_commands/attext_extract.rs`
  updated (parse/template/BL/refusal changes); new included
  `crates/cad-ui-core/src/session/tests/tests_commands/attext_dxf_extract.rs`
  (DXF bytes/read-back/BL/session contracts); `attribute_file.rs` includes it.
* Front-end: `apps/desktop-ui/src/commands/argument-attribute-grammar.ts`
  (comment only, admission predicate unchanged); `apps/desktop-ui/test/attext-extract.test.ts`
  (comments + DXF-with-template admission cases).
* i18n: only two existing key values per catalog changed
  (`draw.kind.attext.hint`, `draw.kind.eattext.hint`, EN + zh-CN) to describe
  the real DXF format and the `BL:` fields; **no key added/removed** (catalog
  stays **11550** keys in this worktree).
* Docs: this file; `docs/validation-attext-r61.md` (R62 note);
  `docs/autocad-2026-command-coverage.md` (2027-01-01 ATTEXT supplement updated
  for DXF and `BL:`; `ATTEXT`/`-EATTEXT`/`EATTEXT` rows and ID rows 86/332/333);
  `docs/compatibility.md` (new Round 62 overview section; Round 61 ATTEXT bullet;
  `ATTEXT`/`EATTEXT`/`-EATTEXT` rows; ATTOUT boundary line).

## Tests added / changed (names)

`crates/cad-ui-core/src/session/tests/tests_commands/attext_dxf_extract.rs`:

* pure: `attext_dxf_default_writes_the_bounded_ascii_dxf_subset_bytes`,
  `attext_dxf_rejects_non_finite_block_properties_and_line_breaks`,
  `attext_dxf_with_template_orders_attrib_records_and_applies_the_fill_rule`,
  `attext_cdf_sdf_templates_mix_bl_fields_and_tags_in_template_order`,
  `attext_block_properties_derive_insertion_rotation_scale_and_extrusion`;
* session: `attext_dxf_extraction_writes_the_bounded_dxf_subset_and_is_read_only`,
  `attext_dxf_with_template_writes_template_ordered_attribs_and_bl_fields`,
  `attext_dxf_refusals_leave_no_file`.

`crates/cad-ui-core/src/session/tests/tests_commands/attext_extract.rs` (updated):
`attext_parse_accepts_the_documented_grammar_and_refuses_by_name` (DXF now
parses with/without a template), `attext_template_parser_reads_the_official_field_format_and_validates_it`
(`BL:` valid/invalid cases), `attext_writers_pin_cdf_and_sdf_bytes_and_refusals`
(DXF line-break refusal instead of the old DXF error),
`attext_and_eatttext_spellings_share_the_extraction_lane` (DXF byte parity across
the three spellings), `attext_browser_runtime_and_bad_templates_refuse_with_zero_write`
(browser DXF refusal; `BL:`-only/unknown/wrong-kind template cases instead of the
old `BL:` refusal case).

Front-end: `apps/desktop-ui/test/attext-extract.test.ts` — DXF-with-template
admission lines added; no test removed.

Existing CDF/SDF/ATTOUT tests unchanged and expected to keep passing (they use
the same writer path with `BL:`-free templates).

## Counts and main-control merge notes

* `ARGUMENT_SELECTORS` / `ARGUMENT_COMMANDS` / `RefusalId::ALL` /
  `ExtendedCommandId::ALL`: **unchanged** (no selector, command id or refusal
  variant added). `-ATTEXT` is deliberately not implemented.
* i18n key count unchanged (11550 in this worktree); only 2 key values per
  catalog changed.
* `selectable`? no. Conformance harness (`docs/command-conformance/specs/attext.json`,
  `status.json`, `status.md`) not regenerated; the old bare-`ATTEXT` spec entry
  and PASS record are stale as noted in R61.
* The new test file is included from `attribute_file.rs`; if another lane also
  edits that include list, merge both includes.
* `attribute_extract.rs` is 887 lines, `attribute_extract_dxf.rs` 209 lines and
  `attext_dxf_extract.rs` 475 lines (all ≤ 1000); `check-file-size.py` passes
  after `git add`.

## Validation status

* **cargo test / cargo check / clippy / npm test / npm run build: NOT RUN** —
  forbidden for this lane. All Rust/TS behaviour above is contract-test
  specification, NOT RUN.
* `rustfmt --edition 2021 --config skip_children=true` run on every changed
  `.rs` file; `--check` re-verified.
* Static gates run in this worktree (see final lane report): `check-i18n.py`,
  `check-file-size.py`, `check-file-naming.py`, `check-command-docs.py`,
  `check-architecture.py`.
* Front-end pure-logic tests: NOT RUN in this lane (no npm/node test run was
  performed). TypeScript syntax not executed.
* Evidence boundary: Rust contract tests are NOT RUN until the integrator runs
  them; no GUI/GPU/pixel/real-device/native-carrier run. Web/Windows/macOS/
  Android/iOS NOT VERIFIED. acadrust DXF read-back NOT RUN.

## Explicit boundaries / not implemented

* DXF extraction is the bounded format above, not AutoCAD `.dxx` byte
  compatibility: it adds `SECTION`/`ENTITIES`, carries no block definitions,
  tables or objects, omits `ATTRIB`/`SEQEND` handles and attribute layers, and
  always writes attribute flags `0`.
* MINSERT arrays, per-attribute layers/handles, block transform shear
  decomposition beyond X-axis angle + axis lengths, and `BL:LEVEL != 1` are not
  modeled; `BL:LEVEL`/`BL:NUMBER` are constants.
* `C:QUOTE` / `C:DELIM` directives (R62 boundary, **superseded in R63**): now
  accepted for CDF output and ignored by SDF/DXF; see
  `docs/validation-attext-template-r63.md`.
* `-ATTEXT` remains `-attext.unsupported`; use `ATTEXT`/`-EATTEXT`/`EATTEXT`.
* No template dialog/wizard, no interactive prompts, no "all INSERTs in the
  drawing" extraction; selection is the current selection of top-level INSERTs.
* No DXF template with zero attribute-tag fields (parser refuses; official rule).
* No AutoCAD `.dxx` file-extension requirement: the output path is taken as
  typed (`.dxf` or `.dxx`), like the CDF/SDF lanes.
