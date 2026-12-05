> **English** | [中文](zh-CN/connectors.md)

# Connectors and compatibility reports

`.ymodel` is the only native format. Every other format goes through a **connector**
in both directions, and every conversion produces an **object-level** compatibility
report rather than just success/failure.

## Registry

`cad_app::ConnectorRegistry` is the only dispatch table:

- Import: evaluate connectors in order, then each lane's probes; the first `true`
  wins.
- Export: a linear lookup of the writer by `format_id`.
- `ConnectorDescriptor` is declared by the implementing crate; `cad-app` only wires
  it up.

Import probe order:

```text
SKP
→ DGN V7
→ OLE (DGN V8 via the DGN adapter's own sniff, otherwise RVT)
→ DWG
→ DXF
→ IFC (Part 21 FILE_SCHEMA)
→ STEP
→ glTF
→ STL
→ PLY
→ OFF
→ OBJ
```

Bytes that no lane claims get an explicit "unsupported input", never a guessed
format.

Export keys (full build):

```text
dxf  dwg  stl  stl-ascii  obj  ply  off  ifc  skp  glb  gltf
step dgn  rvt
```

`step`/`dgn`/`rvt` are "known but no writer": a full build refuses them with
`export.<id>.not_implemented`; a slim build refuses with
`unsupported-runtime: export.<key>`. An unknown key gets `export.unknown_format`.

## Format matrix

| Format | Import | Export | Notes |
|---|---|---|---|
| DWG | Yes | Experimental | Write-back is experimental with per-object loss reports; not a lossless round trip |
| DXF | Yes (ASCII/binary) | Yes | Target version selectable; the L1 fixed point is still not accepted |
| DGN | V7/V8 | **No** | Read-only; `export.dgn.not_implemented` |
| STEP | AP203/214/242 | **No** | Imports as display/pick meshes; `export.step.not_implemented` |
| IFC | 2X3/4/4X3 | IFC4 | Reports `Partial`; BIM relations export only `contains`/`nests` |
| RVT | Preview mesh + BIM metadata | **No** | `export.rvt.not_implemented`; a preview is not exact geometry |
| SKP | Textured triangle mesh + real display edges | Yes | Export keeps stored free edges and merges them into one geometry run |
| glTF / GLB | glTF 2.x | GLB + JSON `.gltf` | Textures and PBR channels export within implemented capabilities |
| STL | Yes | Yes (binary/ASCII) | Mesh |
| OBJ | Yes | Yes | Reported by name when MTL is not loaded |
| PLY | Yes | Yes | Mesh |
| OFF / COFF | Yes | Yes | Mesh |

Evidence boundary:

- These are **code paths and contract tests**, not vendor compatibility acceptance;
- specific DWG versions, RVT/DGN semantics and STEP geometric precision have no
  product-level acceptance;
- a real-DWG `YACR_TEST_DWG` case is skipped when the variable is unset, and a skip
  is not evidence that it ran;
- the slim Web bundle compiles only DWG/DXF connectors and refuses the rest
  explicitly.

## SAVE vs EXPORT

- `SAVE` always writes `.ymodel` (ADR-0041 D1). The source format only contributes
  the stem of the suggested name; it no longer switches the writer by source
  extension. A carrier with no archive fails before opening the picker.
- `EXPORT` is one canonical command:
  - bare `EXPORT` opens the all-formats picker and suggests a name from the source
    format;
  - `EXPORT <TOKEN>` is its argument form and does not add a new command id;
  - the target extension is the final authority; a mismatch is refused before
    writing with `export.format_mismatch`;
  - on Web, bare `EXPORT` still lands as `.dxf` (the browser bundle ships only
    DWG/DXF); explicit `EXPORT DWG` writes experimental DWG; other formats are
    refused with `unsupported-runtime: export.<id>`.

`SAVE` is not a connector: it goes through the `.ymodel` archive, not an `Exporter`.

## Compatibility reports

`CompatReport` is object-level and bidirectional:

```rust
CompatReport {
    connector: &'static str,
    direction: ReportDirection,   // import | export
    level: FidelityLevel,         // L0 | L1
    counts: CompatCounts,         // exact/converted/dropped/bytes; zero for import, null on disk
    entries: Vec<CompatEntry>,    // one per capability row, conversion, drop or global note
    capabilities: Vec<EntityCapability>,
    completeness: Completeness,   // Complete | Partial(reasons) | Missing(reasons) | Unverified
}
```

`CompatEntry` carries `object`, `type_key`, `status`, `code` and `message`. `code`
is a stable marker, not a formatted message.

The five `SupportStatus` values:

```text
verified | partial | unverified | not_implemented | unsupported
```

`EntityCapability` has five columns: `read`, `semantic`, `render`, `pick`,
`measure`. A capability row's overall status is the most severe column, so a row can
never look better than its weakest stage.

`Completeness` severity:

```text
Complete < Partial < Unverified < Missing
```

`Complete` appears only when nothing was converted or dropped. Do not read it as
"pixel-identical".

## The two persisted tables

### `tables/sources.json`

One row per successful import:

```json
{
  "source_id": "<sha256 or uuid:...>",
  "identifier": "drawing",
  "kind": "drawing",
  "checksum": "<64 lowercase hex> or null",
  "retained": false,
  "connector": "dxf",
  "open_revision": null
}
```

- `source_id`: the SHA-256 for a content identity, or `uuid:<serial>` for a
  temporary identity.
- `checksum`: a real SHA-256 or `null`. A temporary identity is never "hashed into
  something that looks like a checksum".
- `retained`: whether the source bytes are retained (an L0 prerequisite). The
  current writer reports `false`; L0 passthrough has no evidence yet.
- `identifier` is an open label, not a path: paths belong to the host and the
  catalogue does not need them.
- `open_revision`: there is no archive baseline at import time, so it is written as
  `null`; the baseline enters the manifest on the first save.

### `tables/compat.json`

One row per import/export:

```json
{
  "connector": "dxf",
  "direction": "import",
  "level": "L1",
  "counts": null,
  "completeness": {"kind": "partial", "reasons": ["..."]},
  "capabilities": [
    {"type_key": "AcDbLine", "read": "verified", "semantic": "verified",
     "render": "verified", "pick": "verified", "measure": "verified"}
  ],
  "entries": [
    {"object": 123, "type_key": null, "status": "partial",
     "code": "import.text.style_not_imported", "message": "..."}
  ]
}
```

Rules:

- An import row's `counts` is `null`, not fabricated `0/0/0/0`: an import has no
  exported-geometry tally.
- Only export rows write `{exact, converted, dropped, bytes}`.
- At most **32** export rows are kept (`MAX_EXPORT_RECORDS`), oldest first;
  import rows are not evicted.
- Reports never contain source bytes. Source bytes belong to `raw/source-*` (L0) or
  embedded resources, not to report tables.
- Reports are host-owned document metadata: `cad-db` carries them as opaque JSON
  and does not interpret them.

## Fidelity levels

| Level | Meaning | Use in reports |
|---|---|---|
| L0 | Source objects/bytes are retained | Requires source bytes + `revision == open_revision`; no evidence yet |
| L1 | Modelled semantics round-trip equal | The target of most connectors; not pixel equality |
| L3 | Visual/pixel equality | Never promised |

`CompatReport.level` has only `L0`/`L1`. The L1 fixed point still needs per-format
acceptance; "a file was written" is not "it reads back semantically equal".

## Vendor objects

`tables/vendor.json` (minor 12) stores version-independent vendor semantics:
class/status/attributes/params/refs/diagnostics, indexed by entity id. It records
import semantics, not `cad-db` geometry and not plugin primitives; raw class bodies
are not persisted by default.

A document with no vendor rows does not write the table and does not raise the
minor. Vendor plugins contribute UI through `@yacr/plugin-api`'s
`api.ui.register`; the data channel still passes shared admission.

## BIM

`.ymodel` BIM data lives in three places:

- the optional `bim` block on element rows;
- `tables/bim-definitions.json` (shared level/type/material definitions);
- `tables/bim-relations.json` (many-to-many relation edges).

They are written on IFC/RVT import, from minor 7. IFC export writes only
`contains`/`nests`; `aggregates`/`group`/`connects`/`other:*` are **not exported**
because the upstream plan API cannot express arbitrary product-to-product
relations. They are reported by kind as
`export.ifc.bim.relation_not_written`; an endpoint that was not exported counts as
`relation_endpoint_missing`. Do not substitute a container/nesting to pretend
otherwise.

BIM queries go through the shared host-read seam
(`HostReadRequest{kind:"bimQuery"}` → `HostReadAnswer`), not one file per carrier.
A carrier without the channel refuses with `unsupported-runtime: bimQuery`.

## Embedded resources and external references

- External references are linked by default (path + hash + status); only
  `--embed-xref` embeds them.
- With `document.json.embed_resources = true`, saving collects font, xref source
  and `IMAGE` raster bytes and writes `resources/<kind>/<key>` plus
  `tables/resources.json`.
- Collection failures are reported with `resource.*`; resources already embedded in
  an opened archive stay with the document.
- Web and X11/XWayland `dom-canvas` cannot read local directories, so
  `cad_ymodel_resource_preview` and `cad_set_embed_resources` refuse with
  `unsupported-runtime: embed_resources`; they do not lose already-embedded
  resources.

## Stable refusal markers

| Marker | Meaning |
|---|---|
| `export.<id>.not_implemented` | The format is known and compiled in, but has no writer |
| `unsupported-runtime: export.<id>` | This carrier/build did not compile the format |
| `export.unknown_format` | The registry does not know the export key |
| `export.format_mismatch` | The explicit token does not match the target extension; refused before writing |
| `import.<id>.*` | A named import downgrade/loss (for example a texture not imported) |
| `unsupported-runtime: import.<id>` | This carrier/build did not compile the format |

These markers are a contract shared by UI, CLI and tests. Do not match natural
language messages instead.
