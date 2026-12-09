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
SHOW [DATABASES | TABLES]
EXPLAIN [QUERY PLAN] <statement>
```

`SELECT` without `FROM` is allowed for scalar expressions (`SELECT 1 + 2`).
`JOIN` requires a `FROM`; `RIGHT`/`FULL OUTER JOIN` is refused by name.
Subqueries, CTEs, set operations, window functions, DDL, triggers and
`SAVEPOINT` are reserved and refused with `sql.unsupported`.

`SHOW DATABASES` returns the one open in-memory database (`id`, `document`,
`revision`): the engine has no multi-database mode, so there is never a second
row. `SHOW TABLES` returns the same catalog as `sql_tables` (`name`, `domain`,
`writable`, `columns`). Both are read-only and run with or without an open SQL
transaction. Any other `SHOW <word>` is `sql.syntax`.

## Expressions

- literals: `NULL`, `TRUE`, `FALSE`, integer, real, `'text'` (`''` escapes);
- identifiers: bare (case-insensitive) or `"quoted"` (exact); `t.column`;
- parameters: `?`, `?3`, `:name`, `@name`, `$name`; an implicit `?` is
  numbered in the order it appears in the statement (in `UPDATE`, the `SET`
  values come before the `WHERE` filter);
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


### `entity_bounds`, `drawing_bounds` (read-only)

`entity_bounds` is one AABB row per entity, foreign-keyed by `entity` to
`entities.id`. There is no DDL/FK enforcement in v1, so `entity` is the stable
join key rather than a declared constraint:

| column | meaning |
| --- | --- |
| `entity` | `entities.id` (foreign key) |
| `space` | `model`, a layout name, or `block:<id>` |
| `bounded` | `FALSE` when the entity's own geometry has no provable box (`INSERT`/`Opaque` or non-finite input) |
| `min_x/y/z`, `max_x/y/z` | conservative box, `NULL` when `bounded = FALSE` |

The box is the same conservative geometry AABB the document bounds use: curved
families grow by the transform's largest scale (the Frobenius norm, `sqrt(3)` at
identity), so a query never under-reports the extent. A block member
(`space = block:<id>`) is measured in its block-local frame; a bare
`INSERT`/`Opaque` row is `bounded = FALSE` rather than an invented box at the
origin.

`drawing_bounds` has exactly one row for the document's model-space extent and
the state of its revision-tagged memo:

| column | meaning |
| --- | --- |
| `bounded` | whether the drawing has any finite model-space geometry |
| `cached` | `TRUE` when this read was served by the memo, `FALSE` when it recomputed |
| `revision` | the revision the box describes |
| `min_x/y/z`, `max_x/y/z` | model-space AABB, `NULL` when `bounded = FALSE` |

The first read after a content change recomputes (`cached = FALSE`); a repeated
read at the same revision is `cached = TRUE` and scans no entity. That is the
`cad-db` `bounds()` memo, not a second SQL-side cache.

```sql
-- Which entities cross x = 15?
SELECT e.id, e.type FROM entities e
JOIN entity_bounds b ON e.id = b.entity
WHERE b.bounded AND b.max_x >= 15 AND b.min_x <= 15;

-- Is the document extent warm right now?
SELECT bounded, cached, revision, min_x, min_y, max_x, max_y FROM drawing_bounds;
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
  - **Table browser** (left pane): `sql_tables` fills the list and `sql_columns`
    fills one table's columns. A single click expands/collapses the column list;
    a double click opens the table as `SELECT * FROM "<table>" LIMIT 500` in the
    editor and result pane. Domain and read-only/writable state are shown, so a
    read-only table is never presented as editable.
  - **Result actions**: **Copy** writes the last result as TSV (header plus all
    returned rows, `NULL` as an empty cell, embedded tabs/newlines flattened to
    spaces). **Export CSV** writes RFC 4180 CSV (CRLF, quoted fields, UTF-8 BOM)
    through a client-side Blob + `<a download>`; it does not call the host's
    file API.
  - **Cell editing**: **Edit** is enabled only for a writable table opened from
    the table browser, and only while the result carries that table's primary
    key. Double-click a writable cell, type the value, then Enter/blur commits
    one bound `UPDATE "<table>" SET "<column>" = :value WHERE "<primary_key>" = :key`;
    Escape cancels. Numeric/boolean input is parsed by the catalog type before
    it is sent, and an unchanged cell sends nothing. The write stays staged
    until COMMIT; the console shows an uncommitted-changes banner and refreshes
    the SELECT so the grid shows the staged row. Read-only tables, joins and
    custom SQL keep Edit disabled (the tooltip names why); the UI never guesses
    a row identity.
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

## Performance

- A plain `SELECT ... FROM entities LIMIT n` (no filter, join, grouping,
  `DISTINCT` or `ORDER BY`) stops after `OFFSET + LIMIT` projected rows.
- A statement with `LIMIT` reports the rows it actually returned; an unlimited
  statement reports the full result count. This is SQLite's "stop at LIMIT"
  behaviour: a filtered limited scan does not count the rest of the table.
- `entities` projection reads only the per-entity render attributes. The SQL
  columns never expose dynamic-visibility membership, and computing it scans
  every block per entity.
- A scan projects only the columns the statement reads (projection, filter,
  grouping, `HAVING`, `ORDER BY` source expressions). Values are written into a
  position-aligned vector, not a name-keyed map, and a row stops at its highest
  selected column; unread slots read as `NULL`. `COUNT(*)` therefore materialises
  no cell at all.
- A single-source `entities` query with `WHERE` and no join/group/aggregation/
  `DISTINCT` streams the filter: it evaluates the predicate on a row projected
  from only the filter columns, builds the output row only for a hit inside the
  `LIMIT/OFFSET` window, and stops once the window is full when `LIMIT` is
  present.
- `ORDER BY id` (ascending or descending) uses the database's own id order, so
  it does not sort and can stop at `OFFSET + LIMIT` rows.
- `entity_bounds` projects each entity's geometry once per statement
  (O(#entities), no SQL-side memo). `drawing_bounds` reuses the document's
  revision-tagged bounds memo: a repeated read at the same revision is O(1) and
  reports `cached = TRUE`, while the first read after a change recomputes and
  reports `cached = FALSE`.
- Local release measurements (`fixtures/unpublic`, Linux): on `complex-test.dwg`
  (44,591 entities, 1,081 blocks) `SELECT * FROM entities LIMIT 50` fell from
  ~2.52 s to <1 ms. Column pruning took `COUNT(*)` from ~0.36 s to **~10 ms**,
  `COUNT(type)`/filtered counts to **~24 ms**, `GROUP BY type` to **~42 ms**
  and `MAX(start_x)` to **~29 ms**. Early stopping took
  `SELECT * FROM entities WHERE type = 'line' LIMIT 50` to **~0.25 ms** and the
  same query projecting `id` to **~0.1 ms**. `ORDER BY id` fast paths are
  **~0.03 ms** for `id` and **~0.2 ms** for `SELECT *`; filtered `ORDER BY id`
  is **~0.3–0.4 ms**. `LIMIT 5000 OFFSET 100` is **~25 ms** because it still
  visits 5,100 matches. An unlimited filtered `SELECT *` over 17,885 matches
  still costs **~112 ms** and is refused by the 10,000-row cap. On
  `test-tangent-real.dwg` (87,299 entities) the limited read is ~0.5 ms.
- The authoritative `cad-db` entity index is still a
  `BTreeMap<EntityId, DbEntity>`; iterating all 44,591 entities there costs
  **~0.8 ms**, so it is not the SQL bottleneck. Replacing it with an arena/vector
  would be a cross-cutting `cad-db` change, not a SQL-layer optimization.
- Remaining headroom: an `ORDER BY` on a non-id column still collects every
  matching row before sorting; an unlimited query must still materialise every
  result row; and a large `OFFSET` scans that many matches before the window.

## Evidence boundary

The Rust engine and the host commit path have unit/contract tests. The UI
console has type/catalog/selector contracts, plus pure tests for the CSV/TSV
serializers, catalog decoding, identifier quoting, cell parsing and the
download-anchor path. **No DOM/React renderer is exercised** by the frontend
suite, and the actual CSV save is the WebView/browser download primitive: Linux
real-window, Windows/macOS/Android/Web runtime, real GPU,
JOIN/aggregate performance and native download-dialog behaviour are **NOT
VERIFIED** in this round.
