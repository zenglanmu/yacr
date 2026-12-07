# `yacr-sql/1` — SQL over the in-memory drawing

Status: **v1 implemented** (2026-12-08). The design decision is
[ADR 0117](adr/0117-sql-dialect-and-ast.md). This page is the practical grammar
and table reference for the SQL console and the plugin API.

`yacr-sql` is a bounded SQL dialect over the in-memory `cad-db` document (the
same model a `.ymodel` archive round-trips). It is **not** a second document
authority and **not** a file writer: `SAVE` remains the only archive writer.

## Statements

```sql
SELECT [DISTINCT] <projection>
  [FROM <table> [AS] <alias>
    [[INNER | LEFT [OUTER] | CROSS] JOIN <table> [AS] <alias> [ON <expr>]]...]
  [WHERE <expr>]
  [GROUP BY <expr>, ...]
  [HAVING <expr>]
  [ORDER BY <expr> [ASC|DESC], ...]
  [LIMIT <expr> [OFFSET <expr>]]

INSERT INTO <table> [(<column>, ...)] VALUES (<expr>, ...), ...
UPDATE <table> SET <column> = <expr>, ... [WHERE <expr>]
DELETE FROM <table> [WHERE <expr>]

BEGIN [DEFERRED|IMMEDIATE|EXCLUSIVE] | COMMIT | ROLLBACK
DESCRIBE <table>
EXPLAIN [QUERY PLAN] <statement>
```

`SELECT` without `FROM` is allowed for scalar expressions (`SELECT 1 + 2`).
`JOIN` requires a `FROM`; `RIGHT`/`FULL OUTER JOIN` is refused by name.
Subqueries, CTEs, set operations, window functions, DDL, triggers and
`SAVEPOINT` are reserved and refused with `sql.unsupported`.

## Expressions

- literals: `NULL`, `TRUE`, `FALSE`, integer, real, `'text'` (`''` escapes);
- identifiers: bare (case-insensitive) or `"quoted"` (exact); `t.column`;
- parameters: `?`, `?3`, `:name`, `@name`, `$name`;
- comparison: `=`, `==`, `!=`, `<>`, `<`, `<=`, `>`, `>=`;
- boolean: `AND`, `OR`, `NOT`; `IS [NOT] NULL`; `[NOT] IN (...)`;
  `[NOT] LIKE`; `[NOT] BETWEEN`;
- arithmetic: `+ - * / %`, concatenation `||`;
- `CASE [expr] WHEN ... THEN ... [ELSE ...] END`;
- `CAST(expr AS INTEGER|REAL|TEXT|BOOLEAN|GEOMETRY|JSON)`;
- scalar functions: `abs`, `length`, `lower`, `upper`, `trim`, `coalesce`,
  `round`, `substr`, `printf`, `cad_distance`;
- aggregates: `count` (including `COUNT(*)` and `COUNT(DISTINCT x)`), `sum`,
  `avg`, `min`, `max`.

Comparisons use SQLite affinity: a number and a numeric-looking text compare
numerically (`id = '1'`). Writes are strict: text columns reject numbers,
geometry columns reject text, and no value is silently truncated.

## Tables

### `entities` (read/write)

Primary key `id`. Columns:

| group | columns |
| --- | --- |
| identity | `id`, `type`, `class`, `handle`, `block` |
| placement | `layer`, `layer_id`, `space`, `draw_order` |
| appearance | `color`, `linetype`, `lineweight`, `transparency` |
| line | `start_x/y/z`, `end_x/y/z` |
| circle/arc/ellipse | `center_x/y/z`, `normal_x/y/z`, `radius`, `arc_start`, `arc_sweep`, `ellipse_ratio` |
| point/text | `x`, `y`, `z`, `text`, `height`, `rotation` |
| polyline/spline | `closed` |

`type` is insertable but not updatable; `id`, `class`, `handle`, `block` and
`layer_id` are derived and read-only. `INSERT` supports `line`, `circle`,
`point` and `text` in v1.

```sql
-- Recolor every circle in one commit.
UPDATE entities SET color = '#ff0000' WHERE type = 'circle';

-- Dimensions of the circles, with their layer name.
SELECT e.id, e.radius, l.name AS layer
FROM entities e JOIN layers l ON e.layer = l.name
WHERE e.type = 'circle' AND e.radius > 1
ORDER BY e.radius DESC;

-- Count entities per type, largest first.
SELECT type, COUNT(*) AS n
FROM entities
GROUP BY type
HAVING COUNT(*) >= 1
ORDER BY n DESC, type;

-- Insert one line and one circle, then commit.
INSERT INTO entities (type, layer, start_x, start_y, end_x, end_y)
VALUES ('line', '0', 0, 0, 10, 0);
INSERT INTO entities (type, layer, center_x, center_y, radius)
VALUES ('circle', '0', 5, 5, 2);
COMMIT;
```

### `layers`, `blocks`, `layouts` (read-only)

- `layers`: `id`, `name`, `visible`, `off`, `frozen`, `frozen_in_new_viewport`,
  `locked`, `plottable`, `opacity`, `color`, `linetype`, `lineweight`,
  `plot_style`.
- `blocks`: `id`, `name`, `members`, `is_layout`, `dynamic_visibility`.
- `layouts`: `id`, `name`, `viewports`, `entities`.

`DESCRIBE <table>` returns the same catalog from the host, so a plugin can
discover the columns without a second hand-written list.

### Domain tables (read-only)

Every application domain is projected into the same SQL catalog. These tables
are read-only in v1; a write is refused with `sql.schema.read_only_table` until
the domain's own validated write path is wired (ADR 0117).

| table | domain | content |
| --- | --- | --- |
| `bim_elements` | BIM | per-entity category/name/source/level/type/material/evidence and inline PSets as JSON |
| `bim_definitions` | BIM | level/type/material definition rows |
| `bim_relations` | BIM | edges (`kind`, parent/child keys, label) |
| `params` | mechanical | parameter rows (`seq`, `name`, `kind`, `unit`, evaluated `value`) |
| `constraints` | mechanical | the session's 2D constraint relations |
| `features` | mechanical | applied feature history (`order`, `operation`, target, inputs, suppressed) |
| `mates` | mechanical | assembly mates (`kind`, components, value, sub-elements) |
| `drawing_bom` | mechanical | editable BOM rows per sheet (`item`, `part`, `quantity`, extra values JSON) |
| `weldment_members` / `_caps` / `_gussets` / `_welds` | mechanical | weldment structure rows and end trims |
| `weld_profiles` / `weld_symbols` | mechanical | profile catalog and weld symbols |
| `materials` | concept | document materials (`seq`, `name`, `color`, `transparency`, `texture`) |
| `scenes` | concept | saved scenes (style, space, captures, section plane) |
| `groups` | concept | groups (`seq`, `name`, description, selectable, members JSON) |
| `named_views` | concept | camera pose and projection |
| `guides` | concept | construction guides (`kind`, point/direction, style) |
| `sections` | concept | the document section plane (zero or one row) |
| `sql_tables` / `sql_columns` | system | catalog self-description (`domain`, writability, column types) |

```sql
-- What can I query, and where does it come from?
SELECT name, domain, writable FROM sql_tables ORDER BY name;

-- Every BIM element's type and external flag.
SELECT e.id, b.category, b.name, b.element_type
FROM entities e JOIN bim_elements b ON e.id = b.entity
WHERE b.category = 'IfcWall';

-- Mechanical features that are currently suppressed.
SELECT "order", operation, target FROM features WHERE suppressed = TRUE;
```


## Transactions

- The first write opens a per-document transaction (an explicit `BEGIN` also
  works). Writes apply only to a scratch clone; a later `SELECT` in the same
  transaction sees the staged rows.
- `COMMIT` replays the scratch/base difference through **one** real
  `DrawingTransaction`: one revision, one undo step, one `ChangeSet`, and the
  dirty `ChangeScope` the next `SAVE` needs. **It does not write a file.**
- `ROLLBACK` discards the scratch clone.
- A document replacement makes an old transaction `sql.tx.stale`; it is never
  replayed against a different drawing.
- At most one transaction per document. Result rows are capped at 10,000
  (`sql.limit.rows`); add `LIMIT` or use `COUNT(*)`.

## Entries

- UI: type `SQL` or use **Manage → SQL** to open the console. Run/Commit/Rollback
  are explicit; `Ctrl+Enter` runs the editor.
- Plugin: `DatabaseServices.database.sql` on the submit/poll lane with
  `{ database, sql, params }` (`params` is an array for positional parameters or
  an object for named parameters). The TypeScript client exposes
  `database.sql(statement, parameters?)`.

## Refusals

`sql.syntax`, `sql.unsupported`, `sql.schema.unknown_table`,
`sql.schema.unknown_column`, `sql.schema.ambiguous_column`,
`sql.schema.read_only_table`, `sql.schema.read_only_column`,
`sql.schema.unknown_function`, `sql.type.invalid_value`,
`sql.parameter.missing`, `sql.tx.active`, `sql.tx.none`, `sql.tx.stale`,
`sql.limit.rows`, `sql.internal`.

A refusal never half-applies: a statement that fails leaves the scratch state
unchanged for that statement, and `COMMIT` is the only step that touches the
authoritative document.

## Evidence boundary

The Rust engine and the host commit path have unit/contract tests. The UI
console has type/catalog/selector contracts. Linux real-window, real GPU,
Windows/macOS/Android/Web runtime and JOIN/aggregate performance are **NOT
VERIFIED** in this round.
