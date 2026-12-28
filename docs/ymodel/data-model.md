> **English** | [中文](zh-CN/data-model.md)

# Data model

This page describes how `.ymodel` expresses document data: identity, the document
header, Models, elements, the class registry, tables, resources and numbers. Entry
paths are in [format.md](format.md); the complete table list is in
[reference.md](reference.md).

## Identity

### Persistent ids

An element/layer/block/layout identifier on disk is an `i64` composite key:

```text
(kind << 45) | seq          kind: u8 (8 bits), seq: 45 bits
```

- The total value is always ≤ 2^53, so `f64`-backed tooling such as `jq` and
  browser `JSON.parse` keeps it exact.
- Identifying integers above 2^53 (for example `DatabaseId` and a temporary
  `DocumentIdentity`) are written as decimal strings.
- `seq` is **never reused**. Deletion only makes the id disappear; no tombstone is
  written, and a dangling reference becomes an explicit `Unresolved` on read.

Kind values are format constants and are never renumbered:

| kind | Value | Purpose | Notes |
|---|---:|---|---|
| Entity | 1 | Element/object | `EntityId` and `ObjectId` share this space |
| Layer | 2 | Layer | |
| Block | 3 | Block definition | |
| Layout | 4 | Layout | `LayoutId(0)` is synthetic model space, not a row |
| Style | 5 | Text style | |
| DimStyle | 6 | Dimension style | |
| MLeaderStyle | 7 | Multileader style | |
| Linetype | 8 | Linetype | |
| Scale | 9 | Named scale | |
| ModelSpace | 10 | Model-space Model | sequence is always 0 |
| SubCategory | 11 | Subcategory | v1 derives it from the element `layer` |
| Relationship | 12 | Relationship | Reserved; no separate relationship table yet |
| Aspect | 13 | Aspect | Reserved; no separate aspect table yet |
| PaperModel | 14 | Paper-space Model | sequence = owning layout id, never 0 |
| BlockModel | 15 | Block Model | sequence = owning block id, never 0 |
| DefinitionModel | 16 | Document-level definition Model | sequence is always 0 |

Model ids are **derived** from their space, not allocated separately:
`ModelSpace`(10,0), `PaperModel`(14,layout), `BlockModel`(15,block),
`DefinitionModel`(16,0). Layout/block allocators never reuse a sequence, so the
derived Model ids never reuse one either.

### High-water counters

`document.json`'s `next` holds the next sequence number of the nine
per-document families:

```json
{"entity": 42, "block": 3, "layer": 8, "layout": 2, "style": 4,
 "dim_style": 2, "mleader_style": 2, "linetype": 6, "scale": 3}
```

- A new document starts every counter at `1`; sequence `0` is reserved for model
  space and synthetic ids.
- The valid range is `1 ..= 2^45`. Counters are restored verbatim on read and must
  be in range. **Never** rebuild them from `max(id)+1`: after deleting the largest
  id and reopening, that id would be handed out again, violating "never reuse".
- At the ceiling, allocation fails; it never wraps.

## `document.json`

The document header holds everything document-level that is not an element row:

```json
{
  "database": "1",
  "units": {
    "source": "mm",
    "display": "m",
    "display_per_source": 0.001,
    "decimal_places": 4
  },
  "identity": {"kind": "temporary", "value": "1"},
  "resource_keys": ["arial.ttf"],
  "next": {"entity": 42, "block": 3, "layer": 8, "layout": 2, "style": 4,
           "dim_style": 2, "mleader_style": 2, "linetype": 6, "scale": 3},
  "variables": {
    "linetype_scale": 2.5,
    "point_display_mode": 3,
    "point_display_size": -1.0,
    "insertion_base": null,
    "limits_min": [0.0, 0.0],
    "limits_max": [420.0, 297.0],
    "code_page": "ANSI_936"
  }
}
```

| Field | Type | Meaning |
|---|---|---|
| `database` | decimal string | `u128` database identity; not limited to 2^53 |
| `units.source` | token | Source drawing unit: `drawing`, `mm`, `cm`, `m`, `in`, `ft` |
| `units.display` | token | Display unit |
| `units.display_per_source` | number or null | Exact source → display conversion; `null` means no conversion |
| `units.decimal_places` | integer | Display decimal places |
| `identity` | object | `{"kind":"temporary","value":"<decimal>"}` or `{"kind":"sha256","value":"<64 lowercase hex>"}` |
| `resource_keys` | string array | Logical resource keys the document references (fonts, etc.) |
| `embed_resources` | boolean, written only when `true` | Whether the document embeds external resources; absent decodes to `false` |
| `application_domain` | string, optional | `cad2d` / `bim` / `concept` / `mechanical`; absent means not chosen |
| `next` | object | The nine id high-water counters |
| `variables` | object | Header variables owned by `cad-db`: `linetype_scale`, `point_display_mode`, `point_display_size`, `insertion_base`, `limits_min`/`limits_max`, `code_page`, `active_annotation_scale`, plus on-demand `metadata`, `units_display`, `layer_pmode`, `file_settings`, `named_ucs`, `multiline_styles`, `layer_states`, `page_setups`, `document_times`. Every on-demand block is opt-in (a document that never wrote it keeps the documented default and an old archive decodes to that default), and adding a key does not bump the format minor. This layer only guarantees that `variables` is an object and round-trips it verbatim |

Unknown fields, wrong types, unknown unit tokens and unknown domain tokens are all
refused. There is no "assume millimetres" fallback (B31 was a real defect that
guessed an unknown unit as metres).

## Models

`tables/models.json` is an array of Model metadata, sorted by model id:

```json
[
  {"key": 351843720888320, "kind": "model", "name": null, "owner": null},
  {"key": 492581209243649, "kind": "paper", "name": "Sheet",
   "owner": 140737488355329}
]
```

| Field | Meaning |
|---|---|
| `key` | Raw value of the Model persistent id (≤ 2^53) |
| `kind` | `model` / `paper` / `block` / `definitions`; must agree with the family decoded from the id |
| `name` | Layout/block name, may be `null` |
| `owner` | The persistent id that owns this Model, may be `null` |

Model families and dimensionality:

- `cad:ModelSpace` and `cad:BlockModel` may mix 2D and 3D; `cad:PaperSpace` is
  still 2D.
- Element dimensionality is derived from geometry at write time; no redundant flag
  is stored.
- Each element belongs to exactly one Model; parent and child stay in the same
  Model and form no cycle.
- In the object model, a block definition lives in the document-level
  `cad:DefinitionModel`, and each block has a `cad:BlockModel` for its member
  elements; `INSERT` references the definition and does not copy its members. In
  v1 the block definition **rows** live in `tables/blocks.json` (see the storage
  deviation below).

v1 storage deviation: style, layer, linetype, scale, layout and block definition
**rows** live in `tables/*.json` rather than DefinitionElement element rows.
`tables/models.json` still describes the Model itself; `ChangeScope::TableKind` is
the explicit carrier of this deviation.

## Elements

Elements live in `elements/<model>-<shard>.json`. Within one Model they are sharded
by `seq / 2048`; each shard is a JSON array sorted by element id. The shard rule is
a format contract: element ids are never reused, so an element changes shard only
when it changes Model (delete the old shard, insert the new one).

Each row is a `cad:Element` envelope:

```json
{
  "class": "cad:Element",
  "id": 35184372088833,
  "type_key": "AcDbLine",
  "space": {"kind": "model"},
  "layer": 70368744177665,
  "source_handle": "2A",
  "invisible": false,
  "render_attributes": {
    "transparency": {"kind": "bylayer"},
    "color": {"kind": "explicit", "value": [255, 0, 0]},
    "lineweight": {"kind": "bylayer"},
    "linetype": {"kind": "bylayer"},
    "linetype_scale": 1.0,
    "geometry_source": {"kind": "analytic"},
    "annotative": {"kind": "none"},
    "clip": null
  },
  "geometry": {
    "class": "cad:Line",
    "start": {"x": 0.0, "y": 0.0, "z": 0.0},
    "end": {"x": 10.0, "y": 0.0, "z": 0.0}
  }
}
```

Field rules:

| Field | Meaning |
|---|---|
| `class` | The element envelope is always `cad:Element` |
| `id` | Entity persistent id; the same identity as the shard index |
| `type_key` | Source type name (e.g. `AcDbLine`) for diagnostics/provenance, not the geometry discriminator |
| `space` | `{"kind":"model"}` / `{"kind":"paper","id":<LayoutId>}` / `{"kind":"block","id":<BlockId>}` |
| `layer` | Layer persistent id; a wrong family is refused |
| `source_handle` | Source handle string or `null` |
| `invisible` | Persisted hidden flag |
| `render_attributes` | Colour/lineweight/linetype/transparency/annotative/clip/geometry source; enum variants are objects with stable string tags |
| `geometry` | The element's own geometry class object; its field set is decided by the descriptor |
| `bim` | Optional; written only when the element has BIM data; `null` is not a legal spelling |
| `params` | Optional; written only when the element has parameter bindings; `null` is not a legal spelling |

`geometry` supports 22 classes (ordinals 1–22, see [reference.md](reference.md)):

```text
Line, Polyline, Circle, Arc, Ellipse, Spline, Point, Mesh, Body3d, Insert,
Text, Shape, Opaque, Compound, Dimension, Hatch, MultiLeader, Table, Image,
Mask, AttributeDefinition, PointCloud
```

- `Opaque` is the preservation channel for an unmodelled source object:
  `type_key` + `version` + hex payload.
- `Dimension`/`Hatch`/`MultiLeader`/`Table` currently persist their `display` (and
  `measurement`) verbatim; opening uses `from_persisted`, never a synthesizing
  constructor, so stored data is not changed and historical non-finite values are
  not rejected.
- `Insert.attributes` is the block-attribute value array;
  `cad:AttributeDefinition` is a block member entity.
- `Table` cell rows may carry an optional `format` object (minor 65):
  `{"data_type":"...","unit_type":"...","format_string":"..."}` and an optional
  `state` integer (`0..=255` bitmask: content lock, format lock, read-only,
  linked). Both are sparse — a cell with the General format and state `0` omits
  both keys, keeping the pre-65 field set byte-identical; they are stored only
  (rendering the locked state is not wired).
- `Hatch` may carry an optional `assoc` record (minor 64):
  `{"paths":[{"loop_index":0,"boundaries":[<entity id>, ...]}]}`. It records,
  for each stored loop that came from drawing entities, the source entity ids it
  was built from (strictly ascending in-bounds loop indices, non-empty distinct
  entity lists). It is provenance only — boundary edits do not rebuild the hatch
  automatically — and a non-associative hatch omits the key, keeping the pre-64
  field set byte-identical.
- `Mesh` carries `uvs`/`texture` (minor 3) and `pbr` (minor 4); `texture` is a
  document-owned texture key.
- `Body3d` may carry a `kernel_record` sidecar (minor 57) with exact kernel
  pcurves.
- `PointCloud` (minor 62) stores a local-to-world `transform`, an optional
  content-addressed `pointcloud` resource key, leaf bounds, `point_count` and
  `visible`; the point bytes live in `resources/pointcloud/<key>` and are never
  duplicated in the element.

## Class registry

`schema/classes.json` materialises the class descriptors at save time:

```json
{
  "classes": [
    {
      "id": {"schema": 1, "ordinal": 1},
      "type_key": "cad:Line",
      "fields": [
        {"name": "start", "kind": "point3"},
        {"name": "end", "kind": "point3"}
      ]
    }
  ]
}
```

- `schema` is the schema id: `1` = geometry classes, `2` = element envelope.
- `ordinal` increments within a schema; the class id is
  `(schema << 32) | ordinal`.
- The order is the `CLASSES` declaration order (schema, then ordinal), which is
  the format order. Fields are never reused or renumbered.
- `fields` only names fields and kinds; it does not expand nested shapes. The
  internal structure of `point3`, `dimension_definition`, etc. is defined by the
  owning codec.
- The on-disk field set is decided by the descriptor; the Rust type is only a
  view. Adding a field bumps `minor`; changing a type or removing a field bumps
  `read`/`write` and requires a migration.

The complete field-kind token list is in
[reference.md](reference.md#field-kind-tokens).

## Relationships, aspects and Code

v1 mainly expresses relationship semantics as **attribute references**, not
separate Relationship elements:

- Model membership: the element's `space` plus `owner` in `tables/models.json`.
- Parent/child: block members are represented by their `BlockModel`; `INSERT`
  references a `BlockId`.
- Style/layer/linetype: id attributes on the element or definition row.
- Subcategory: v1 derives it from the element's `layer`; `LayerCategory` is an
  object-model concept and is not written as a separate row.

`IdKind::Relationship` (12) and `IdKind::Aspect` (13) are reserved, but this build
has no `tables/relationships.json` / `tables/aspects.json` and no producer. Do not
assume relationships or aspects are persisted just because the kinds exist.

Code currently has no separate persisted row (and there is no `IdKind::Code`). The
design goal is "unique with diagnostics": real DWG files contain names that collide
after case folding; the data is preserved, disambiguated by Model scope, and
reported as `code.duplicate`, never auto-renamed. Until this is implemented and
persisted, do not describe Code as an existing capability.

## Tables

`tables/*.json` are **row arrays**, not object envelopes. Present but empty = `[]`;
absent = the document has no such table. (One exception:
`tables/resources.json` is a derived index of logical names ↔ archive keys.)

By purpose:

| Group | Tables |
|---|---|
| Definitions and indexes | `layers`, `blocks`, `layouts`, `styles`, `dimstyles`, `mleaderstyles`, `linetypes`, `scales`, `plot-settings`, `xrefs` |
| Document content | `groups`, `views`, `materials`, `scenes`, `display`, `guides`, `sections`, `constraints`, `mates`, `feature-history`, `drawing-view-rotations`, the `drawing-bom` family, the `weldment` family |
| BIM/parametric | `bim-definitions`, `bim-relations`, `parameters`, `configurations`, `features`, `relations`, `vendor` |
| Host metadata | `sources`, `compat`, `resources` |

Row shapes are owned by their codecs; the complete path/minor list is in
[reference.md](reference.md). Representative examples:

`tables/layouts.json` rows carry the layout `name` and its `viewports` array. A
viewport row may also carry the minor-63 objectification keys: `frame` (the
linked `AcDbViewport` frame entity id in the same paper space), `source_handle`
(imported source token), and the `locked` / `hide_plot` booleans. Each key is
omitted at its legacy default; the frame link is 1:1, same paper space, and
validated on write.

```json
// tables/sources.json: one row per import
{"source_id":"<sha256 or uuid:...>","identifier":"drawing","kind":"drawing",
 "checksum":"<64 lowercase hex> or null","retained":false,
 "connector":"dxf","open_revision":null}

// tables/compat.json: one row per import/export
{"connector":"dxf","direction":"import","level":"L1","counts":null,
 "completeness":{"kind":"partial","reasons":["..."]},
 "capabilities":[...],"entries":[...]}

// tables/resources.json: logical name -> content-addressed key
[{"key":"9f3a...c1.ttf","kind":"font","name":"arial.ttf",
  "source":"C:/proj/fonts/arial.ttf"}]
```

## Resources and textures

### Textures

`textures/<key>`, where `key = <32 lowercase hex>.png` or `.jpg`; the hex is the
first 32 characters of the image's SHA-256. The key is the integrity claim: on
read, the manifest's `sha256` must agree with the key prefix. `cad:Mesh.texture`
references this key.

### Embedded resources

`resources/<kind>/<key>`:

| kind | Allowed extensions |
|---|---|
| `font` | `shx`, `ttf`, `otf`, `ttc` |
| `xref` | `dwg`, `dxf` |
| `image` | `png`, `jpg`, `jpeg`, `tif`, `tiff`, `bmp`, `webp`, `gif` |
| `pointcloud` | `las`, `ply`, `xyz`, `asc`, `pts`, `ptx`, `pcd`, `csv` |

Keys are content-addressed too: `resources/<kind>/<32 lowercase hex>.<ext>`, and
both write and read assert that the hex prefix equals the first 32 characters of
the payload's SHA-256. Logical names live in `tables/resources.json`; identical
bytes are stored once (same content, same key).

`document.json.embed_resources = true` means the document intends to be
self-contained; `false` is not written, and absent decodes to `false`. When a
resource is missing, the host reports it with a `resource.*` marker; it never
pretends the resource was packed.

## Numbers

- A finite `f64` is written as a JSON number using the shortest round-trip form.
- `NaN` / `+inf` / `-inf` use `{"$f64":"nan"}`, `{"$f64":"inf"}`,
  `{"$f64":"-inf"}`.
- Reading accepts a number or exactly those three escapes; any other object, key
  or string is an error. There is no default `0.0`.
- New writes reject non-finite geometry; restoring a historical row
  (`RestoreStored`) preserves its original escaped value instead of refusing to
  save a document that contains `NaN`.
- Identifying integers stay ≤ 2^53; larger values are written as strings.

## Strictness

Reading is strict in both directions:

- Unknown classes / tags, missing fields, extra fields, wrong JSON types and wrong
  id families are all rejected;
- There are only two documented "absent means default" exceptions:
  `cad:Mesh.uvs`/`texture` (minor ≤ 2) and `cad:Mesh.pbr` (minor ≤ 3), scoped to
  `decode_mesh`;
- `bim`/`params` absent means `None`, but an explicit `null` is an error;
- A newer minor is refused at the container level rather than opened and then
  dropping fields it does not know.

The reason is that the writer re-serializes whole entries: it cannot preserve
fields it does not model, so it must refuse at open time instead of silently
losing data at save time.
