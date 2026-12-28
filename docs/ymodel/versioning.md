> **English** | [中文](zh-CN/versioning.md)

# Versions, migration and refusals

The version information lives in `manifest.format`:

```json
"format": {"read": 2, "write": 2, "minor": 4}
```

The three numbers mean different things:

| Field | Meaning | Gate |
|---|---|---|
| `read` | The container/entry codec generation the reader must support | **Equality** gate: this build reads only `read == 2` |
| `write` | The generation the writer emits | Currently `2` |
| `minor` | The feature tier within one generation | Refused if greater than this build's ceiling |

## Why `read` is an equality gate

`read = 2` changed every modelled JSON entry's payload from deflate to one zstd
frame inside a zip `Stored` entry, added `codec`/`len_c`/`sha256_c` to the
manifest, and redefined `crc` as the CRC of the stored payload.

This build has no `read = 1` entry codec. In principle an old codec could be
written, but discovering halfway through opening that an entry cannot be decoded is
worse than a clear version error. Therefore:

- `read != 2` → `ymodel.unsupported_version`;
- the supported path is to re-import from the source format, not to open the old
  archive directly.

Version probing must run **before** full manifest parsing: gate on the `format`
field alone. Otherwise an old manifest would fail first with a missing
`codec`/`len_c` error (`ymodel.invalid_document`), breaking the marker contract.

## `minor` is chosen per document

`minor` is not "the newest this build can write"; it is "the highest feature tier
this document actually uses". Ordinary documents stay at a low minor so older
builds can open them. Feature checks run from highest to lowest and the first hit
wins.

| minor | Feature | What an older reader would miss |
|---:|---|---|
| 4 | Ordinary document (no resources, BIM or parametric data) | — |
| 5 | Embedded resources: `resources/<kind>/<key>`, `tables/resources.json`, `embed_resources` | Resource bytes and mapping |
| 6 | **Read-only legacy tier**: BIM elements/definitions without a relation table | This build can read it; a resave writes 7 |
| 7 | BIM: element `bim` block, `tables/bim-definitions.json`, `tables/bim-relations.json` | BIM definitions and relations |
| 8 | Parameter rows or element `params` bindings: `tables/parameters.json` | Parameter table and bindings |
| 9 | P1 expressions/config: `neg`/`pow`/`fn`/`if`, `tables/configurations.json` | Expression nodes and configurations |
| 10 | Feature definitions: `tables/features.json` | Feature schema |
| 11 | In-context relations: `tables/relations.json` | Relation edges |
| 12 | Vendor semantics: `tables/vendor.json` | Tianzheng/vendor rows |
| 13 | `document.json.application_domain` | The document's application domain |
| 14 | Block attributes: `cad:AttributeDefinition`, `cad:Insert.attributes` | Attribute definitions and values |
| 15 | `cad:Text.mirrored` | Mirrored-text flag |
| 16 | Unused (originally reserved for 2D constraints) | — |
| 17 | Entity groups: `tables/groups.json` | Group table |
| 18 | Named views: `tables/views.json` | View table |
| 19 | Document materials: `tables/materials.json` | Material table |
| 20 | Scenes: `tables/scenes.json` | Scene table |
| 21 | Per-entity soften angle: `render_attributes.soften` | Soften angle |
| 22 | Document display record: `tables/display.json` (Shadows/Fog) | Display settings |
| 23 | Scene visible-tag snapshot: the `tags` key in `tables/scenes.json` rows | Scene tags |
| 24 | Scene shadow/fog snapshot: the scene row's `display` | Scene display snapshot |
| 25 | Per-face material paint: the `faces` key in `tables/materials.json` rows | Face paint |
| 26 | Construction guides: `tables/guides.json` | Guide table |
| 27 | Guide point markers: point-only guide rows | Point markers |
| 28 | Scene explicit soften snapshot: the scene row's `soften` | Soften snapshot |
| 29 | Scene soften-clear list: the scene row's `soften_cleared` | Clear list |
| 30 | Guide style row: the `style` key in `tables/guides.json` rows | Colour/linetype style |
| 31 | Scene hidden-entity snapshot: the scene row's `hidden` | Hidden id snapshot |
| 32 | Sections: `tables/sections.json`, the scene row's `section` | Section plane |
| 33 | 2D constraints: `tables/constraints.json` | 2D relation graph |
| 34 | Axis/coordinate dimension rows in `tables/constraints.json` | Axis/coordinate drives |
| 35 | End-point coordinate dimension rows | End-point drives |
| 36 | POINT coordinate dimension rows | Point drives |
| 37 | Assembly mates: `tables/mates.json` | Mate graph |
| 38 | Applied feature history: `tables/feature-history.json` | Feature history |
| 39 | Drawing BOM rows: `tables/drawing-bom.json` | BOM rows |
| 40 | BOM column template: `tables/drawing-bom-template.json` | Headers/widths/height |
| 41 | Extra BOM columns: `tables/drawing-bom-columns.json` | Document-level columns |
| 42 | Feature rollback marker: `tables/feature-rollback.json` | Rollback cap |
| 43 | Cross-sheet BOM rollup: `tables/bom-rollup.json` | Rollup rows |
| 44 | Weldment structural members: `tables/weldment.json` | Member rows |
| 45 | Weldment end caps: `tables/weldment-features.json` | Cap rows |
| 46 | Weldment gussets: `tables/weldment-gussets.json` | Plate rows |
| 47 | Weld beads: `tables/weldment-welds.json` | Bead rows |
| 48 | Weldment profiles: `tables/weldment-profiles.json` | Section catalog |
| 49 | Weldment cut list: `tables/weldment-cutlist.json` | Derived list |
| 50 | BOM derived columns: `tables/drawing-bom-derived.json` | Formula columns |
| 51 | Weldment end trims: the `end_trim` key in `tables/weldment.json` rows | Angled ends |
| 52 | Multi-target rollback marker: `{target,order}` rows in `tables/feature-rollback.json` | Multi-target rollback |
| 53 | Weld symbols: `tables/weldment-symbols.json` | Symbol rows |
| 54 | Named BOM templates: `tables/bom-templates.json` | Template rows |
| 55 | Material texture key: the `texture` key in `tables/materials.json` rows | Material texture key |
| 56 | Sun cast-shadow switch: `shadows.cast` in `tables/display.json` | Cast-shadow request |
| 57 | Body `kernel_record` sidecar | Exact pcurves |
| 58 | Imported source views/sheets/viewports: `tables/source-views.json` (metadata only; camera-bearing 3D rows link to named views) | Project-browser source rows |
| 59 | Derived source-view camera/work plane: the `view` block in a `tables/source-views.json` row | Open a canonical world-XY plan source view through `VIEWSOURCE` |
| 60 | A named view/scene plan range: the optional `view_range` block (top/cut/bottom/depth + crop) | A saved plan range restores with `VIEW RESTORE` / `SCENE RESTORE`; older readers refuse the unknown field |
| 61 | A named-view session-hidden snapshot: the optional `hidden` id list in `tables/views.json` | `VIEW RESTORE` replaces the view's top-level hidden set; older readers refuse the unknown field |
| 62 | A point-cloud entity (`cad:PointCloud`) or a `pointcloud` bundled resource (`resources/pointcloud/<key>`) | The `cad:PointCloud` geometry and the embedded point-cloud bytes; older readers refuse the unknown class/resource kind |
| 63 | Objectified layout viewport fields on a `PaperViewport` row: its `AcDbViewport` frame link (`frame`), imported `source_handle`, `locked` and `hide_plot` flags (each omitted at its legacy default) | The frame link and plot/lock flags; older readers refuse the unknown viewport field instead of dropping the link or flag |
| 64 | Hatch boundary association: the optional `assoc` block on `cad:Hatch` (`paths`: per-loop `loop_index` + source entity `boundaries`) | The recorded source entity ids; older readers refuse the unknown field (omitted = non-associative, the pre-64 field set) |
| 65 | Table cell data format and state: an optional `format` object (`data_type`/`unit_type`/`format_string`) and an optional `state` integer (`0..=255` bitmask) on a `cad:Table` cell row | The cell format triple and lock/read-only/linked state bits; each key is omitted at its default (General format / `0`), keeping the pre-65 field set byte-identical, and older readers refuse the unknown fields |
| 99 | Persisted `DRAWVIEW ... ROTATE <deg>` records: `tables/drawing-view-rotations.json` rows `{ layout, layer, degrees, center: [x, y] }` (written only when the document has at least one rotation; older readers refuse a lower-minor archive carrying the table) | The angle and pre-rotation projected bounds centre replayed by `DRAWMODELITEMS` after reopening a rotated view |

Rules:

- A higher minor is written only when the document really carries that feature.
  For example, a document that only embeds fonts and has no BIM data is minor 5;
  an ordinary document is minor 4.
- Compile-time assertions and unit tests pin the top tier and the constant chain:
  adding a tier requires changing both.
- Lower-minor documents still open. Missing fields are allowed only for the
  documented exceptions (`cad:Mesh.uvs`/`texture`/`pbr`); anything else is an
  error.
- An archive stamped at a lower minor but carrying a higher-minor field (for
  example a `cast` key in a minor-22 display row) is refused, not kept or dropped.

## Refusal markers

These strings are the contract; there is currently no process exit-code mapping,
so do not depend on a numeric exit code:

| Marker | Trigger |
|---|---|
| `ymodel.unsupported_version` | `format.read != 2` |
| `ymodel.unsupported_minor` | `format.minor > FORMAT_MINOR`, or a listed modelled entry this build does not know |
| `ymodel.invalid_document` | Malformed archive: missing entry, bad hash/length/CRC, invalid JSON, invalid key/path |
| `ymodel.foreign_entries_unreadable` | A foreign entry could not be preserved |
| `ymodel.unrepresentable_model` | The writer met a Model key it could not read back (e.g. `LayoutId(0)`) |
| `ymodel.conflict` | The disk file changed after opening |
| `web.persistence_too_large` | The carrier's serialization budget was exceeded |
| `resource.unsupported_kind` | Resource extension is not whitelisted |
| `resource.invalid_key` | The collector's key does not name the bytes |
| `resource.name_conflict` | Two keys claim the same logical name |
| `resource.unavailable` | A resource cannot be read |
| `resource.budget.entry` | One resource exceeds 32 MiB |
| `resource.budget.total` | Total resources exceed the budget |
| `resource.conflict` | The previous archive holds different bytes at the same modelled resource path |

There is **no process exit-code mapping** for `.ymodel` markers. The `8` in
ADR-0037 D13 is only a plan; the code has an `EXIT_CODE_UNSUPPORTED = 8` constant,
but do not claim a host returns it. wasm/browsers have no exit code anyway. Match
the marker string, not an exit code.

## Migration

The current strategy is "refuse + re-import", not "read an old generation and
upgrade it":

- `read != 2`: no old codec; re-import from the source format.
- Higher `minor`: refuse to open, because the writer re-serializes whole entries
  and cannot preserve unknown fields.
- Lower `minor`: open normally; if the file really carries a field that tier does
  not model, the low-minor checks above refuse it.
- Save As: a new `document_uuid`, preserved element GUIDs, a new `database_id`.
- An expired recovery snapshot (`revision <= saved_revision`) is discarded; it is
  never used to roll the document back.

The "deterministic migration chain + historical samples" planned in ADR-0037 D13
is not a code path yet; do not describe it as implemented.

## Maintainer checklist: adding a feature tier

At minimum, change all of these together, or you will get "saved successfully but
nothing was written" or "error halfway through reading":

1. **Data layer**: add the payload field, table row codec or `SemanticGeometry`
   variant in `cad-domain` / `cad-db`.
2. **Registry**: for a new class, add the descriptor to `CLASSES`; the field set
   must match the codec field by field.
3. **Table**: for a new `TableKind`, add the enum variant, the `table_entry`
   mapping, the store's table dispatch and the reader mirror.
4. **minor**: add the constant in
   `crates/cad-store-zip/src/minor/format_minor_plain.rs`, add the **per-document**
   decision in `document_minor()`, and wire it into the chain assertions and the
   top-tier test.
5. **Lower-version refusal**: if an older-minor reader would silently drop the
   field, the read side must reject explicitly after decoding, not preserve it.
6. **Tests**: add a "write → read → resave" contract test; for shards/tables, add
   raw-copy and determinism tests; for element fields, add a "lower minor carrying
   this field is refused" test.
7. **Docs**: update this minor table and the reference, and record the trade-offs
   in an ADR.
