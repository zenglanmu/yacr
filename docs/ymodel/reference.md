> **English** | [中文](zh-CN/reference.md)

# Quick reference

This page collects format constants, the entry/table inventory, id kinds, field
kinds and stable markers. Semantics are explained on the other pages.

## Constants

| Constant | Value | Location |
|---|---:|---|
| `FORMAT_NAME` | `"ymodel"` | `cad-domain::ymodel` |
| `FORMAT_READ` | `2` | same |
| `FORMAT_WRITE` | `2` | same |
| `FORMAT_MINOR` | `99` | same |
| `SEQ_BITS` | `45` | same |
| `MAX_SEQ` | `2^45 - 1` | same |
| `MAX_ID` | `2^53 - 1` | same |
| `COUNTER_CEILING` | `2^45` | same |
| `SHARD_ELEMENTS` | `2048` | same |
| `MANIFEST_ENTRY` | `"manifest.json"` | `cad-store-zip` |
| `MAX_ENTRY_BYTES` | `1 GiB` | `cad-store-zip::read` |
| `MAX_RESOURCE_BYTES` | `32 MiB` | `cad-store-zip::resources` |
| Web serialization budget | `256 MiB` | carrier-provided sink |
| `MAX_EXPORT_RECORDS` | `32` | `cad-app::host` |
| zstd level | `6` | `cad-store-zip::codec` |

## Entries

| Path | Content | codec | Present when |
|---|---|---|---|
| `manifest.json` | Table of contents, versions, per-entry hashes/lengths/CRC | plain | Always; written last; does not list itself |
| `document.json` | `DocumentHeader` | `zstd` | Always |
| `schema/classes.json` | Class registry | `zstd` | Always |
| `tables/models.json` | Model metadata | `zstd` | Always |
| `tables/<table>.json` | Row table | `zstd` | When the table exists |
| `elements/<model>-<shard>.json` | Element shard | `zstd` | When that Model has elements |
| `textures/<key>` | Base-colour texture | `raw` | When the document has textures |
| `resources/<kind>/<key>` | Embedded resource | `raw` | When the document packs resources |
| `raw/*` | Foreign entry | `opaque` | When foreign data exists |
| Unlisted entries | Foreign entry | `opaque` | When foreign data exists |

`manifest.json`'s `entries` lists every entry except itself. `shard_map` must agree
with the `elements/` entries.

## Tables

| `TableKind` | Entry | Owner | Introduced minor |
|---|---|---|---:|
| Layers | `tables/layers.json` | `cad-db` | 4 |
| Layouts | `tables/layouts.json` | `cad-db` | 4 (viewport objectification fields 63) |
| Styles | `tables/styles.json` | `cad-db` | 4 |
| DimStyles | `tables/dimstyles.json` | `cad-db` | 4 |
| MLeaderStyles | `tables/mleaderstyles.json` | `cad-db` | 4 |
| Linetypes | `tables/linetypes.json` | `cad-db` | 4 |
| Scales | `tables/scales.json` | `cad-db` | 4 |
| PlotSettings | `tables/plot-settings.json` | `cad-db` | 4 |
| ExternalReferences | `tables/xrefs.json` | `cad-db` | 4 |
| Blocks | `tables/blocks.json` | `cad-db` | 4 |
| Resources | `tables/resources.json` | `cad-db` | 5 (point-cloud kind 62) |
| Sources | `tables/sources.json` | `cad-app` | 2 (current minimum write is 4) |
| Compat | `tables/compat.json` | `cad-app` | 2 (current minimum write is 4) |
| BimDefinitions | `tables/bim-definitions.json` | `cad-db` | 7 (6 is read-only) |
| BimRelations | `tables/bim-relations.json` | `cad-db` | 7 |
| Parameters | `tables/parameters.json` | `cad-db` | 8 |
| Configurations | `tables/configurations.json` | `cad-db` | 9 |
| Features | `tables/features.json` | `cad-db` | 10 |
| Relations | `tables/relations.json` | `cad-db` | 11 |
| Vendor | `tables/vendor.json` | `cad-app` | 12 |
| Groups | `tables/groups.json` | `cad-db` | 17 |
| Views | `tables/views.json` | `cad-db` | 18 (hidden 61) |
| Source views | `tables/source-views.json` | `cad-db` | 58 (derived camera/work plane: 59) |
| Plan view range | `tables/views.json` / `tables/scenes.json` row `view_range` | `cad-db` | 60 |
| Materials | `tables/materials.json` | `cad-db` | 19 (faces 25, texture 55) |
| Scenes | `tables/scenes.json` | `cad-db` | 20 (tags 23, display 24, soften 28/29, hidden 31, section 32) |
| Display | `tables/display.json` | `cad-db` | 22 (cast 56) |
| Guides | `tables/guides.json` | `cad-db` | 26 (points 27, style 30) |
| Sections | `tables/sections.json` | `cad-db` | 32 |
| Constraints | `tables/constraints.json` | `cad-db` | 33 (coordinate rows 34/35/36) |
| Mates | `tables/mates.json` | `cad-app` | 37 |
| FeatureHistory | `tables/feature-history.json` | `cad-app` | 38 (symmetric 85, shell opening 98) |
| DrawingBom | `tables/drawing-bom.json` | `cad-app` | 39 |
| DrawingBomTemplate | `tables/drawing-bom-template.json` | `cad-app` | 40 |
| DrawingBomColumns | `tables/drawing-bom-columns.json` | `cad-app` | 41 |
| FeatureRollback | `tables/feature-rollback.json` | `cad-app` | 42 (multi-target 52) |
| BomRollup | `tables/bom-rollup.json` | `cad-app` | 43 |
| Weldment | `tables/weldment.json` | `cad-app` | 44 (end_trim 51) |
| WeldmentFeatures | `tables/weldment-features.json` | `cad-app` | 45 |
| WeldmentGussets | `tables/weldment-gussets.json` | `cad-app` | 46 |
| WeldmentWelds | `tables/weldment-welds.json` | `cad-app` | 47 |
| WeldmentProfiles | `tables/weldment-profiles.json` | `cad-app` | 48 |
| WeldmentCutList | `tables/weldment-cutlist.json` | `cad-app` | 49 |
| DrawingBomDerived | `tables/drawing-bom-derived.json` | `cad-app` | 50 |
| WeldmentSymbols | `tables/weldment-symbols.json` | `cad-app` | 53 |
| BomTemplates | `tables/bom-templates.json` | `cad-app` | 54 |
| DrawingViewRotations | `tables/drawing-view-rotations.json` | `cad-app` | 99 |

"Owner" is where the row content is authoritative: rows owned by `cad-db` are
produced by the database snapshot; rows owned by `cad-app` are host-owned document
metadata that `cad-db` carries as opaque JSON.

## id kinds

| kind | Value | Allocation |
|---|---:|---|
| Entity | 1 | Per-document counter |
| Layer | 2 | Per-document counter |
| Block | 3 | Per-document counter |
| Layout | 4 | Per-document counter |
| Style | 5 | Per-document counter |
| DimStyle | 6 | Per-document counter |
| MLeaderStyle | 7 | Per-document counter |
| Linetype | 8 | Per-document counter |
| Scale | 9 | Per-document counter |
| ModelSpace | 10 | Derived, seq 0 |
| SubCategory | 11 | Structural/derived |
| Relationship | 12 | Reserved; no current producer |
| Aspect | 13 | Reserved; no current producer |
| PaperModel | 14 | Derived, seq = layout id (non-zero) |
| BlockModel | 15 | Derived, seq = block id (non-zero) |
| DefinitionModel | 16 | Derived, seq 0 |

Persistent id: `(kind << 45) | seq`, ≤ `2^53 - 1`.

## Model kinds

| `tables/models.json` `kind` | `ModelKey` | id kind |
|---|---|---|
| `model` | `ModelSpace` | 10, seq 0 |
| `paper` | `Paper(LayoutId)` | 14, seq = layout |
| `block` | `Block(BlockId)` | 15, seq = block |
| `definitions` | `Definitions` | 16, seq 0 |

The recorded `kind` must agree with the family decoded from the id, or the archive
is invalid.

## Geometry classes

| ordinal | type_key |
|---:|---|
| 1 | `cad:Line` |
| 2 | `cad:Polyline` |
| 3 | `cad:Circle` |
| 4 | `cad:Arc` |
| 5 | `cad:Ellipse` |
| 6 | `cad:Spline` |
| 7 | `cad:Point` |
| 8 | `cad:Mesh` |
| 9 | `cad:Body3d` |
| 10 | `cad:Insert` |
| 11 | `cad:Text` |
| 12 | `cad:Shape` |
| 13 | `cad:Opaque` |
| 14 | `cad:Compound` |
| 15 | `cad:Dimension` |
| 16 | `cad:Hatch` |
| 17 | `cad:MultiLeader` |
| 18 | `cad:Table` |
| 19 | `cad:Image` |
| 20 | `cad:Mask` |
| 21 | `cad:AttributeDefinition` |
| 22 | `cad:PointCloud` |

The element envelope is a different schema (`ELEMENT_SCHEMA = 2`, ordinal 1) with
`type_key` `cad:Element`.

## Field kind tokens

`fields[].kind` in `schema/classes.json` is only ever one of these tokens:

```text
f64              opt_f64           u32               bool
string           opt_string        point3            vec_point3
vec_f64          f64x2             vec_f64x2         vec_u32x3
u8x3_list        vec_opt_sub_element                 mesh_pbr
geometry         vec_geometry      bytes             transform3
text_align_h     text_align_v      text_line_spacing
body_kind        body_exact        body_display
dimension_definition               dimension_style_values
display_source   hatch_loops       hatch_plane       hatch_style
hatch_fill       hatch_pattern_type  hatch_assoc
mleader_style_values               mleader_content   mleader_text
mleader_roots    mleader_lines     mleader_reserved
plane_frame      table_frame       table_columns     table_rows
table_style_values                 table_margins     table_display
opt_image_clip   image_adjust      space             render_attributes
bim              params            attribute_flags   attribute_text
attribute_values
id:<family>
```

`id:<family>` uses the lowercase spelling of an id kind: `entity`, `layer`,
`block`, `layout`, `style`, `dim_style`, `mleader_style`, `linetype`, `scale`,
`model_space`, `sub_category`, `relationship`, `aspect`, `paper_model`,
`block_model`, `definition_model`.

Nested shapes (`point3`, `dimension_definition`, etc.) are defined by their owning
codecs; the registry only names them and does not expand them.

## Stable markers

### Version/container

| Marker | Meaning |
|---|---|
| `ymodel.unsupported_version` | `format.read` is not the generation this build supports |
| `ymodel.unsupported_minor` | `format.minor` is newer, or a listed modelled entry is unknown |
| `ymodel.invalid_document` | Malformed archive |
| `ymodel.foreign_entries_unreadable` | A foreign entry could not be preserved |
| `ymodel.unrepresentable_model` | The writer met a Model key it could not read back |
| `ymodel.conflict` | The file changed on disk after opening |
| `web.persistence_too_large` | The carrier serialization budget was exceeded |

### Resources

| Marker | Meaning |
|---|---|
| `resource.unsupported_kind` | Resource kind/extension is not whitelisted |
| `resource.invalid_key` | The write-side key does not name the bytes |
| `resource.name_conflict` | Two keys claim the same logical name |
| `resource.unavailable` | A resource cannot be read |
| `resource.budget.entry` | One resource exceeds 32 MiB |
| `resource.budget.total` | Total resources exceed the budget |
| `resource.conflict` | The previous archive has different bytes at the same path |
| `recovery.resources_omitted` | A recovery archive dropped embedded resources |

### Connectors/import/export

| Marker | Meaning |
|---|---|
| `export.<id>.not_implemented` | Known format, no writer |
| `unsupported-runtime: export.<id>` | This carrier/build did not compile the format |
| `export.unknown_format` | Unknown export key |
| `export.format_mismatch` | The explicit token does not match the target extension |
| `unsupported-runtime: import.<id>` | This carrier/build did not compile the format |
| `import.<id>.*` | A named import downgrade/loss |

### Other

Each codec also owns its own stable markers, such as BIM budgets, parameter-table
budgets and format-specific `import.*`/`export.*`. Match the marker string, not the
natural-language message.

## Exit codes

| Code | Meaning |
|---:|---|
| 0 | Success |
| 1 | Generic failure |
| 2 | Backend policy error |
| 3 | postload-pan driver failure |
| 4 | Historical X11 refusal (no longer produced) |
| 5 | Windows missing WebView2 |
| 6 | `dom-canvas` missing WebGL2 |
| 7 | GPU budget refusal |
| 8 | Version-refusal mapping planned in ADR-0037 D13 (**not wired**; do not claim a host returns it) |

Most `.ymodel` stable markers have **no** process exit-code mapping. Classify by
the marker first.

## Inspection commands

```bash
# Structure
unzip -l doc.ymodel
unzip -p doc.ymodel manifest.json | jq .
unzip -p doc.ymodel manifest.json | jq '.format, (.entries | length)'

# Header
unzip -p doc.ymodel document.json | zstd -d | jq .

# Class registry
unzip -p doc.ymodel schema/classes.json | zstd -d | jq '.classes[] | {type_key, id}'

# Tables and elements
unzip -p doc.ymodel tables/models.json | zstd -d | jq .
unzip -p doc.ymodel tables/layers.json | zstd -d | jq '.[0]'
unzip -p doc.ymodel elements/351843720888320-0.json | zstd -d | jq '.[0]'

# Verify every zstd entry (example: decompress each to /dev/null)
for p in $(unzip -Z1 doc.ymodel | grep -v '^manifest.json$'); do
  case "$p" in
    textures/*|resources/*|raw/*) ;;  # raw/opaque are not zstd
    *) unzip -p doc.ymodel "$p" | zstd -t ;;
  esac
done
```

`unzip -p ... | zstd -d` gives a direct view of the format. Do not infer
compatibility from readability; real compatibility needs connector round-trip and
fixed-point tests.
