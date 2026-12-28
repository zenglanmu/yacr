> **English** | [中文](zh-CN/README.md)

# The ymodel format

> A developer-facing description of the `.ymodel` document format. The structure
> follows Bentley's iModel/BIS developer documentation: data, file and tables
> first, then schema, versioning, editing and the code entry points. It describes
> the format **as implemented today**, not a compatibility promise for a released
> product; the format may still evolve.

`.ymodel` is yacr's only native document format. One file is one document: a **zip
container + sharded JSON + binary blobs**. Every modelled JSON entry is a single
standard zstd (RFC 8878) frame carrying UTF-8 JSON. Entries this build does not
model are preserved byte-for-byte: never parsed, never re-compressed, never
dropped.

The conceptual skeleton follows the five iModel/BIS primitives — **Element /
Model / Relationship / Aspect / Code** — with CAD semantics in the subclasses.
The important differences from iModel are:

1. iModel connectors usually project one way; ymodel aims for an L1 semantic
   round trip (`ymodel → format → ymodel`), and reserves a path for L0 source-byte
   passthrough.
2. BIS has no opaque channel for arbitrary source objects; ymodel does
   (`cad:Opaque` + `raw/*` foreign entries).
3. ymodel treats unit provenance, display scale and annotation scale as
   first-class document data.
4. A BIS Model holds either 2D or 3D; ymodel model spaces and block models may
   mix both, with dimensionality derived from geometry at write time.

## A quick look

```text
my-drawing.ymodel
├── manifest.json                 # table of contents, version gate, per-entry hashes/lengths/CRC
├── document.json                 # header: units, identity, resource keys, id high-water marks, variables
├── schema/classes.json           # class registry, materialised at save time
├── tables/models.json            # Model metadata
├── tables/layers.json            # row table: layers, blocks, layouts, styles, ...
├── elements/<model>-<shard>.json # one element shard of one Model (zstd frame)
├── textures/<key>                # document-owned base-colour textures (raw bytes)
├── resources/font/<key>          # embedded fonts / xrefs / images (raw bytes)
└── raw/<anything>                # foreign entries, preserved verbatim
```

Inspect an archive:

```bash
unzip -p my-drawing.ymodel manifest.json | jq .
unzip -p my-drawing.ymodel document.json | zstd -d | jq .
unzip -p my-drawing.ymodel 'elements/351843720888320-0.json' | zstd -d | jq '.[0]'
```

## The data

The object model is a CAD subclass of the BIS skeleton:

| Concept | Shape in ymodel |
|---|---|
| **Element** | The graphic object itself: line, circle, arc, polyline, text, dimension, hatch, block reference, mesh, solid, ... |
| **Model** | Element container: `cad:ModelSpace`, one `cad:PaperSpace` per layout, one `cad:BlockModel` per block, a document-level `cad:DefinitionModel` |
| **Relationship** | Model membership, parent/child, references, subcategory membership; v1 mostly expresses these as attribute references and derived Models |
| **Aspect** | Data attached to an element; `cad:RawSource` and `cad:UnitProvenance` are designed examples |
| **Code** | A scoped unique name with diagnostics; duplicates are preserved and reported as `code.duplicate`, never auto-renamed |

The current build stores **definition rows** (layers, styles, linetypes, scales,
layouts, block definitions) in `tables/*.json` rather than in
`elements/<model>-<shard>.json`. This is an explicit v1 storage deviation
(ADR-0037 D7), not a silent downgrade: it keeps a one-row edit from rewriting a
whole shard, at the cost of those definitions not yet appearing as
DefinitionElement rows.

An element row is a `cad:Element` envelope plus a `geometry` sub-object:

```json
{
  "class": "cad:Element",
  "id": 35184372088833,
  "type_key": "AcDbLine",
  "space": {"kind": "model"},
  "layer": 70368744177665,
  "source_handle": "2A",
  "invisible": false,
  "render_attributes": {"color": {"kind": "bylayer"}, "...": "..."},
  "geometry": {"class": "cad:Line", "start": {"x": 0, "y": 0, "z": 0}, "end": {"x": 10, "y": 0, "z": 0}}
}
```

## The file

- **The container is zip**, but it is not one giant JSON document. Elements are
  written by Model and shard (2048 elements per shard) to
  `elements/<model>-<shard>.json`, sorted by id.
- **Every modelled entry is a zip `Stored` entry**, and its payload is one zstd
  frame. `manifest.json` itself is plain `Stored` JSON and can be read with
  `unzip -p`.
- **Integrity is checked before decompression**: the manifest records each
  entry's logical hash `sha256`, stored hash `sha256_c`, logical length `len`,
  stored length `len_c` and zip CRC. Check first, then allocate, then decode.
- **Saving is incremental**: a shard the commit did not touch is `raw-copy`ed
  from the document's own previous archive at the compressed-byte level; only
  dirty shards are re-encoded. Foreign entries are copied the same way.
- **Unknown entries are preserved verbatim**: an entry not listed by this build's
  manifest, or listed with `foreign: true`, is carried forward byte-for-byte on
  the next save. If it cannot be read back, the save fails explicitly instead of
  writing an archive that quietly lost data.

## The tables

`tables/*.json` are row arrays, grouped by purpose:

1. **Definitions and indexes**: layers, blocks, layouts, styles, dimstyles,
   mleaderstyles, linetypes, scales, plot-settings, xrefs.
2. **Document content**: groups, views, materials, scenes, display, guides,
   sections, constraints, mates, feature-history, drawing-view-rotations, the
   drawing-bom family, the weldment family.
3. **BIM and parametric data**: bim-definitions, bim-relations, parameters,
   configurations, features, relations, vendor.
4. **Host metadata**: sources (import provenance), compat (object-level
   compatibility reports), resources (logical name ↔ archive key mapping).

`tables/models.json` carries Model metadata separately; `document.json` carries
document-level scalars. See [reference.md](reference.md) for the complete list.

## Schema basics

- **The on-disk shape is decided by the class descriptor**: an element payload is
  a JSON object with the descriptor's field set; Rust types are only a view of it.
  `schema/classes.json` is materialised at save time, so a reader does not need to
  link the same build to know what the fields mean.
- **Ids are i64 composite keys**: `(kind << 45) | seq`, with an 8-bit kind and a
  45-bit sequence, always ≤ 2^53 so `jq` / browser `JSON.parse` keep them exact.
  Kind values are format constants and are never renumbered.
- **Parsing is strict**: unknown classes, missing fields, extra fields, wrong
  types and wrong id families are rejected; a newer minor is refused at the
  container level. The writer re-serializes whole entries, so it cannot preserve
  fields it does not model — refusing is better than silently losing data.
- **Numbers**: a finite `f64` uses the shortest round-trip representation;
  `NaN`/`±inf` use the documented escape
  `{"$f64":"nan"|"inf"|"-inf"}`. Unknown escapes are rejected.

See [data-model.md](data-model.md).

## Versioning

- `manifest.format` has three numbers: `read`, `write` and `minor`. `read` is an
  **equality gate**: this build reads only `read == 2` (the zstd entry codec);
  `write` is the writer's declaration. `minor` is a feature tier chosen per
  document, not a global constant.
- The current writer emits `write = 2` and a maximum `minor` of **65**. A newer
  minor is refused with `ymodel.unsupported_minor`; a different `read` is refused
  with `ymodel.unsupported_version`.
- The stable marker string is the contract; **there is currently no process exit
  code mapping** (the `8` in ADR-0037 D13 is only a plan). wasm/browsers have no
  exit code anyway.
- **There is no linear changeset history**: ymodel is explicit save + atomic
  replace + recovery snapshot, not the iModel briefcase/changeset version chain.
  A document has two revisions: `open_revision` (the import baseline, never
  advanced) and `saved_revision` (the last successful save).

See [versioning.md](versioning.md).

## Editing and saving

- **Explicit save**: Ctrl+S / Save As. There is no write-behind, in-library
  transaction or WAL. The crash window is everything since the last save or
  recovery snapshot.
- **Save algorithm**: unique temp file in the same directory → write entries →
  fsync → reopen and verify → atomic replace (hard-link or copy `.bak`) → update
  `saved_revision` → discard the recovery snapshot.
- **The recovery snapshot is an ordinary `.ymodel`** written in a carrier-private
  directory; recovery means opening it with `OPEN`, not running a rollback
  command.
- **Fidelity levels**: L0 = source-byte passthrough (source bytes retained and
  unmodified); L1 = modelled semantics round-trip equal; L3 = visual/pixel
  equality, never promised. L0 and the DXF L1 fixed point still have no evidence.

See [persistence.md](persistence.md).

## Connectors

`.ymodel` is the only native format; every other format is converted through a
connector. Imports use an ordered registry probe; exports dispatch by `format_id`.
Every conversion produces an object-level `CompatReport`; import provenance lands
in `tables/sources.json`, reports in `tables/compat.json`. A format with no writer
is refused with `export.<id>.not_implemented`, never an empty success.

See [connectors.md](connectors.md).

## Code basics

| crate | Responsibility |
|---|---|
| `cad-domain::ymodel` | Identity kinds, `document.json` header, class descriptors, payload JSON codec; no I/O |
| `cad-db` | `DrawingDatabase`, transactions, `ChangeScope`, `DocumentSnapshot`, the `DocumentStore` contract |
| `cad-store-zip` | The only `DocumentStore` implementation: zip + zstd frames, pure Rust, wasm-compatible |
| `cad-app` / `cad-host` | Document slot, import/export registry, save orchestration, recovery snapshots and report tables |
| `apps/app-*` | Carrier-private file handles, atomic replace, `.bak`, recovery directory, browser download |

Core format source files:

- `crates/cad-domain/src/ymodel/` — id, header, json, descriptor, payload.
- `crates/cad-store-zip/src/` — manifest, codec, read, write, minor, resources.
- `crates/cad-db/src/snapshot/` — element row and per-table codecs.
- ADRs: [0037](https://github.com/zenglanmu/yacr/blob/main/docs/adr/0037-ymodel-schema-and-persistence.md)
  (overall design), [0046](https://github.com/zenglanmu/yacr/blob/main/docs/adr/0046-ymodel-zstd-entry-codec.md)
  (zstd entry codec), [0040](https://github.com/zenglanmu/yacr/blob/main/docs/adr/0040-ymodel-embedded-resources.md)
  (embedded resources), [0060](https://github.com/zenglanmu/yacr/blob/main/docs/adr/0060-web-ymodel-archive.md)
  (Web carrier).

## Documentation index

| Document | Contents |
|---|---|
| [format.md](format.md) | Container layout, manifest, codecs, integrity, read/write algorithms, foreign entries |
| [data-model.md](data-model.md) | Identity, document header, element envelope, Models, class registry, tables and resources |
| [versioning.md](versioning.md) | `read`/`write`/`minor`, the complete minor table, refusal markers, migration |
| [persistence.md](persistence.md) | Save semantics, atomic replace, recovery snapshots, incremental raw-copy, L0/L1/L3 |
| [connectors.md](connectors.md) | Connector registry, format matrix, compatibility reports and provenance tables |
| [reference.md](reference.md) | Quick reference for entries/tables/id kinds/field kinds/stable markers |

## Evidence boundary

This directory describes the format contract and code paths; it is not product
acceptance. Runtime evidence today is strongest on the Linux native carrier; the
`.ymodel` paths on Windows, macOS, Android and Web are mostly compile/contract
evidence, and their runtime is **NOT VERIFIED**. There is still no evidence for
real DWG/DXF L0 passthrough or L1 fixed points, cross-machine font metrics, or
real-device/real-GPU/pixel results. Platform status is authoritative in
[`../compatibility.md`](../compatibility.md) and the per-carrier docs; do not read
this directory as "some platform is accepted".
