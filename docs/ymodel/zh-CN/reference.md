> [English](../reference.md) | **中文**

# 速查表

本文汇总格式常量、条目/表清单、id kind、字段 kind 与稳定标记。语义解释见其余各页。

## 常量

| 常量 | 值 | 位置 |
|---|---:|---|
| `FORMAT_NAME` | `"ymodel"` | `cad-domain::ymodel` |
| `FORMAT_READ` | `2` | 同上 |
| `FORMAT_WRITE` | `2` | 同上 |
| `FORMAT_MINOR` | `99` | 同上 |
| `SEQ_BITS` | `45` | 同上 |
| `MAX_SEQ` | `2^45 - 1` | 同上 |
| `MAX_ID` | `2^53 - 1` | 同上 |
| `COUNTER_CEILING` | `2^45` | 同上 |
| `SHARD_ELEMENTS` | `2048` | 同上 |
| `MANIFEST_ENTRY` | `"manifest.json"` | `cad-store-zip` |
| `MAX_ENTRY_BYTES` | `1 GiB` | `cad-store-zip::read` |
| `MAX_RESOURCE_BYTES` | `32 MiB` | `cad-store-zip::resources` |
| Web 序列化预算 | `256 MiB` | 载体传入的 sink |
| `MAX_EXPORT_RECORDS` | `32` | `cad-app::host` |
| zstd level | `6` | `cad-store-zip::codec` |

## 条目

| 路径 | 内容 | codec | 何时存在 |
|---|---|---|---|
| `manifest.json` | 目录、版本、每条目哈希/长度/CRC | 明文 | 总是；最后写；不登记自己 |
| `document.json` | `DocumentHeader` | `zstd` | 总是 |
| `schema/classes.json` | class 注册表 | `zstd` | 总是 |
| `tables/models.json` | Model 元数据 | `zstd` | 总是 |
| `tables/<table>.json` | 行表 | `zstd` | 表存在时 |
| `elements/<model>-<shard>.json` | 元素分片 | `zstd` | 该 Model 有元素时 |
| `textures/<key>` | 基色纹理 | `raw` | 文档有纹理时 |
| `resources/<kind>/<key>` | 内嵌资源 | `raw` | 文档打包资源时 |
| `raw/*` | 外来条目 | `opaque` | 存在外来数据时 |
| 未列出的条目 | 外来条目 | `opaque` | 存在外来数据时 |

`manifest.json` 的 `entries` 只列除自己以外的条目。`shard_map` 必须与 `elements/` 条目一致。

## 表

| `TableKind` | 条目 | 拥有者 | 引入 minor |
|---|---|---|---:|
| Layers | `tables/layers.json` | `cad-db` | 4 |
| Layouts | `tables/layouts.json` | `cad-db` | 4（视口对象化字段 63） |
| Styles | `tables/styles.json` | `cad-db` | 4 |
| DimStyles | `tables/dimstyles.json` | `cad-db` | 4 |
| MLeaderStyles | `tables/mleaderstyles.json` | `cad-db` | 4 |
| Linetypes | `tables/linetypes.json` | `cad-db` | 4 |
| Scales | `tables/scales.json` | `cad-db` | 4 |
| PlotSettings | `tables/plot-settings.json` | `cad-db` | 4 |
| ExternalReferences | `tables/xrefs.json` | `cad-db` | 4 |
| Blocks | `tables/blocks.json` | `cad-db` | 4 |
| Resources | `tables/resources.json` | `cad-db` | 5（pointcloud 资源 kind 62） |
| Sources | `tables/sources.json` | `cad-app` | 2（当前最低写 4） |
| Compat | `tables/compat.json` | `cad-app` | 2（当前最低写 4） |
| BimDefinitions | `tables/bim-definitions.json` | `cad-db` | 7（6 只读） |
| BimRelations | `tables/bim-relations.json` | `cad-db` | 7 |
| Parameters | `tables/parameters.json` | `cad-db` | 8 |
| Configurations | `tables/configurations.json` | `cad-db` | 9 |
| Features | `tables/features.json` | `cad-db` | 10 |
| Relations | `tables/relations.json` | `cad-db` | 11 |
| Vendor | `tables/vendor.json` | `cad-app` | 12 |
| Groups | `tables/groups.json` | `cad-db` | 17 |
| Views | `tables/views.json` | `cad-db` | 18（hidden 61） |
| 源视图/图纸/视口 | `tables/source-views.json` | `cad-db` | 58（派生相机/工作平面：59） |
| 平面视图范围 | `tables/views.json` / `tables/scenes.json` 行的 `view_range` | `cad-db` | 60 |
| Materials | `tables/materials.json` | `cad-db` | 19（faces 25，texture 55） |
| Scenes | `tables/scenes.json` | `cad-db` | 20（tags 23，display 24，soften 28/29，hidden 31，section 32） |
| Display | `tables/display.json` | `cad-db` | 22（cast 56） |
| Guides | `tables/guides.json` | `cad-db` | 26（points 27，style 30） |
| Sections | `tables/sections.json` | `cad-db` | 32 |
| Constraints | `tables/constraints.json` | `cad-db` | 33（坐标行 34/35/36） |
| Mates | `tables/mates.json` | `cad-app` | 37 |
| FeatureHistory | `tables/feature-history.json` | `cad-app` | 38（symmetric 85，shell opening 98） |
| DrawingBom | `tables/drawing-bom.json` | `cad-app` | 39 |
| DrawingBomTemplate | `tables/drawing-bom-template.json` | `cad-app` | 40 |
| DrawingBomColumns | `tables/drawing-bom-columns.json` | `cad-app` | 41 |
| FeatureRollback | `tables/feature-rollback.json` | `cad-app` | 42（多体 52） |
| BomRollup | `tables/bom-rollup.json` | `cad-app` | 43 |
| Weldment | `tables/weldment.json` | `cad-app` | 44（end_trim 51） |
| WeldmentFeatures | `tables/weldment-features.json` | `cad-app` | 45 |
| WeldmentGussets | `tables/weldment-gussets.json` | `cad-app` | 46 |
| WeldmentWelds | `tables/weldment-welds.json` | `cad-app` | 47 |
| WeldmentProfiles | `tables/weldment-profiles.json` | `cad-app` | 48 |
| WeldmentCutList | `tables/weldment-cutlist.json` | `cad-app` | 49 |
| DrawingBomDerived | `tables/drawing-bom-derived.json` | `cad-app` | 50 |
| WeldmentSymbols | `tables/weldment-symbols.json` | `cad-app` | 53 |
| BomTemplates | `tables/bom-templates.json` | `cad-app` | 54 |
| DrawingViewRotations | `tables/drawing-view-rotations.json` | `cad-app` | 99 |

"拥有者"表示行内容的权威位置："`cad-db`" 的行由数据库快照产生；"`cad-app`" 的行是宿主拥有的
文档元数据，`cad-db` 仅作为不透明 JSON 携带。

## id kind

| kind | 值 | 分配 |
|---|---:|---|
| Entity | 1 | 每文档计数器 |
| Layer | 2 | 每文档计数器 |
| Block | 3 | 每文档计数器 |
| Layout | 4 | 每文档计数器 |
| Style | 5 | 每文档计数器 |
| DimStyle | 6 | 每文档计数器 |
| MLeaderStyle | 7 | 每文档计数器 |
| Linetype | 8 | 每文档计数器 |
| Scale | 9 | 每文档计数器 |
| ModelSpace | 10 | 派生，seq 0 |
| SubCategory | 11 | 结构/派生 |
| Relationship | 12 | 保留，无当前 producer |
| Aspect | 13 | 保留，无当前 producer |
| PaperModel | 14 | 派生，seq = layout id（非 0） |
| BlockModel | 15 | 派生，seq = block id（非 0） |
| DefinitionModel | 16 | 派生，seq 0 |

持久 id：`(kind << 45) | seq`，≤ `2^53 - 1`。

## Model kind

| `tables/models.json` 的 `kind` | 对应 `ModelKey` | id kind |
|---|---|---|
| `model` | `ModelSpace` | 10，seq 0 |
| `paper` | `Paper(LayoutId)` | 14，seq = layout |
| `block` | `Block(BlockId)` | 15，seq = block |
| `definitions` | `Definitions` | 16，seq 0 |

记录里的 `kind` 必须与 id 解码出的家族一致，否则归档非法。

## 几何 class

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

元素信封是另一个 schema（`ELEMENT_SCHEMA = 2`，ordinal 1），`type_key` 为 `cad:Element`。

## 字段 kind token

`schema/classes.json` 的 `fields[].kind` 只会是这些 token：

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

`id:<family>` 的 `<family>` 取 id kind 的小写拼写：`entity`、`layer`、`block`、`layout`、
`style`、`dim_style`、`mleader_style`、`linetype`、`scale`、`model_space`、`sub_category`、
`relationship`、`aspect`、`paper_model`、`block_model`、`definition_model`。

嵌套形状（`point3`、`dimension_definition` 等）由各自 codec 定义，注册表只命名，不展开。

## 稳定标记

### 版本/容器

| 标记 | 含义 |
|---|---|
| `ymodel.unsupported_version` | `format.read` 不是本构建支持的代数 |
| `ymodel.unsupported_minor` | `format.minor` 更新，或列出本构建不认识的受建模条目 |
| `ymodel.invalid_document` | 归档畸形 |
| `ymodel.foreign_entries_unreadable` | 外来条目无法保留 |
| `ymodel.unrepresentable_model` | 写出侧遇到无法回读的 Model key |
| `ymodel.conflict` | 文件在打开后被外部改动 |
| `web.persistence_too_large` | 载体序列化预算超限 |

### 资源

| 标记 | 含义 |
|---|---|
| `resource.unsupported_kind` | 资源 kind/扩展名不在白名单 |
| `resource.invalid_key` | 写入侧键与字节不符 |
| `resource.name_conflict` | 两个键声称同一逻辑名 |
| `resource.unavailable` | 资源读不到 |
| `resource.budget.entry` | 单个资源超过 32 MiB |
| `resource.budget.total` | 资源总量超预算 |
| `resource.conflict` | 上一份归档在同一路径上字节不同 |
| `recovery.resources_omitted` | 恢复归档丢弃了内嵌资源 |

### 连接器/导入导出

| 标记 | 含义 |
|---|---|
| `export.<id>.not_implemented` | 已知格式、没有写出器 |
| `unsupported-runtime: export.<id>` | 本载体/构建未编入该格式 |
| `export.unknown_format` | 未知导出键 |
| `export.format_mismatch` | 显式 token 与目标扩展名不符 |
| `unsupported-runtime: import.<id>` | 本载体/构建未编入该格式 |
| `import.<id>.*` | 导入侧具名降级/丢失 |

### 其它

各 codec 还拥有自己的稳定标记，例如 BIM 预算、参数表预算、格式特定的
`import.*`/`export.*`。匹配时以标记字符串为准，不要依赖自然语言消息。

## 退出码

| 码 | 含义 |
|---:|---|
| 0 | 成功 |
| 1 | 通用失败 |
| 2 | 后端策略错误 |
| 3 | postload-pan 驱动失败 |
| 4 | 历史 X11 拒绝（不再产生） |
| 5 | Windows 缺 WebView2 |
| 6 | `dom-canvas` 缺 WebGL2 |
| 7 | GPU 预算拒绝 |
| 8 | ADR-0037 D13 计划中的版本类拒绝映射（**未接线**；wasm 无退出码） |

`.ymodel` 的多数稳定标记**没有**进程退出码映射。分类以稳定标记行为第一依据。

## 检查命令

```bash
# 结构
unzip -l doc.ymodel
unzip -p doc.ymodel manifest.json | jq .
unzip -p doc.ymodel manifest.json | jq '.format, (.entries | length)'

# 文档头
unzip -p doc.ymodel document.json | zstd -d | jq .

# 类注册表
unzip -p doc.ymodel schema/classes.json | zstd -d | jq '.classes[] | {type_key, id}'

# 表与元素
unzip -p doc.ymodel tables/models.json | zstd -d | jq .
unzip -p doc.ymodel tables/layers.json | zstd -d | jq '.[0]'
unzip -p doc.ymodel elements/351843720888320-0.json | zstd -d | jq '.[0]'

# 校验所有 zstd 条目（示例：逐个解压并丢弃）
for p in $(unzip -Z1 doc.ymodel | grep -v '^manifest.json$'); do
  case "$p" in
    textures/*|resources/*|raw/*) ;;  # raw/opaque 不是 zstd
    *) unzip -p doc.ymodel "$p" | zstd -t ;;
  esac
done
```

`unzip -p ... | zstd -d` 的输出是格式的直接视图；不要用它的可读性反推兼容性。真实兼容性需要
连接器往返与固定点测试。
