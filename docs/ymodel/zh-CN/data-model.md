> [English](../data-model.md) | **中文**

# 数据模型

本文描述 `.ymodel` 如何表达文档数据：身份、文档头、Model、元素、类注册表、表、资源与数值。
具体条目路径见 [format.md](format.md)，完整表清单见 [reference.md](reference.md)。

## 身份

### 持久 id

磁盘上的元素/图层/块/布局等标识是一个 `i64` 复合键：

```text
(kind << 45) | seq          kind: u8（8 位），seq: 45 位
```

- 总值始终 ≤ 2^53，因此 `jq`、浏览器 `JSON.parse` 等基于 `f64` 的工具也能精确显示。
- 超过 2^53 的标识性整数（例如 `DatabaseId`、临时 `DocumentIdentity`）写成十进制字符串。
- `seq` **永不复用**。删除只让 id 消失，不写 tombstone；悬空引用在读取时显式成为 `Unresolved`。

kind 数值是文件格式常量，永不重编号：

| kind | 值 | 用途 | 备注 |
|---|---:|---|---|
| Entity | 1 | 元素/对象 | `EntityId` 与 `ObjectId` 共享这个空间 |
| Layer | 2 | 图层 | |
| Block | 3 | 块定义 | |
| Layout | 4 | 布局 | `LayoutId(0)` 是合成的 model space，不是行 |
| Style | 5 | 文字样式 | |
| DimStyle | 6 | 标注样式 | |
| MLeaderStyle | 7 | 多重引线样式 | |
| Linetype | 8 | 线型 | |
| Scale | 9 | 命名比例 | |
| ModelSpace | 10 | 模型空间 Model | sequence 恒为 0 |
| SubCategory | 11 | 子类别 | v1 由元素 `layer` 派生 |
| Relationship | 12 | 关系 | 已保留，当前无独立关系表 |
| Aspect | 13 | 切面 | 已保留，当前无独立切面表 |
| PaperModel | 14 | 图纸空间 Model | sequence = 所属 layout id，永不为 0 |
| BlockModel | 15 | 块 Model | sequence = 所属 block id，永不为 0 |
| DefinitionModel | 16 | 文档级定义 Model | sequence 恒为 0 |

Model id 由空间**派生**，不另设分配器：`ModelSpace`(10,0)、`PaperModel`(14,layout)、
`BlockModel`(15,block)、`DefinitionModel`(16,0)。layout/block 分配器永不复用，派生出的 Model id
也就不复用。

### 高水位计数

`document.json` 的 `next` 持有 9 个按文档分配的家族的下一个序列号：

```json
{"entity": 42, "block": 3, "layer": 8, "layout": 2, "style": 4,
 "dim_style": 2, "mleader_style": 2, "linetype": 6, "scale": 3}
```

- 新建文档每个计数从 `1` 开始；sequence `0` 保留给 model space 与合成 id。
- 计数范围是 `1 ..= 2^45`。读取时原样恢复，断言在范围内，**禁止**用 `max(id)+1` 重建：
  删除最大 id 后重开会把该 id 再发出去，违反"永不复用"。
- 到顶后分配失败，不回绕。

## `document.json`

文档头是除元素行外的全部文档级数据：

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

| 字段 | 类型 | 说明 |
|---|---|---|
| `database` | 十进制字符串 | `u128` 数据库身份；没有 2^53 限制 |
| `units.source` | token | 图纸单位来源：`drawing`、`mm`、`cm`、`m`、`in`、`ft` |
| `units.display` | token | 显示单位 |
| `units.display_per_source` | number 或 null | 源 → 显示的精确换算；`null` 表示无换算 |
| `units.decimal_places` | 整数 | 显示小数位 |
| `identity` | 对象 | `{"kind":"temporary","value":"<十进制>"}` 或 `{"kind":"sha256","value":"<64 位小写 hex>"}` |
| `resource_keys` | 字符串数组 | 文档引用的逻辑资源键（字体等） |
| `embed_resources` | 布尔，仅 `true` 时写 | 文档是否内嵌外部资源；缺失解码为 `false` |
| `application_domain` | 字符串，可选 | `cad2d` / `bim` / `concept` / `mechanical`；缺失表示未选择 |
| `next` | 对象 | 9 个 id 高水位计数 |
| `variables` | 对象 | `cad-db` 拥有的头变量：`linetype_scale`、`point_display_mode`、`point_display_size`、`insertion_base`、`limits_min`/`limits_max`、`code_page`、`active_annotation_scale`，以及按需写入的 `metadata`、`units_display`、`layer_pmode`、`file_settings`、`named_ucs`、`multiline_styles`、`layer_states`、`page_setups`、`document_times`。每个按需块都是 opt-in（从未写过的文档保持文档化默认值，旧档解出同一默认值），新增键也不会抬高格式 minor。本层只保证 `variables` 是对象并原样往返 |

未知字段、错误类型、未知单位 token、未知 domain token 都拒绝，不做"默认毫米"之类的猜测
（B31 就是把未知单位猜成米的真实缺陷）。

## Model

`tables/models.json` 是 Model 元数据数组，按模型 id 排序：

```json
[
  {"key": 351843720888320, "kind": "model", "name": null, "owner": null},
  {"key": 492581209243649, "kind": "paper", "name": "Sheet",
   "owner": 140737488355329}
]
```

| 字段 | 说明 |
|---|---|
| `key` | Model 持久 id 的 raw 数值（≤ 2^53） |
| `kind` | `model` / `paper` / `block` / `definitions`；必须与 id 解码出的家族一致 |
| `name` | 布局/块名，可为 `null` |
| `owner` | 拥有这个 Model 的持久 id，可为 `null` |

Model 家族与维度规则：

- `cad:ModelSpace` 与 `cad:BlockModel` 允许 2D/3D 混装；`cad:PaperSpace` 仍是 2D。
- 元素维度由几何在写入时派生，不落冗余标记。
- 每个元素恰属一个 Model；父子同 Model 且无环。
- 对象模型中块定义住文档级 `cad:DefinitionModel`，每个块另有一个 `cad:BlockModel` 装成员元素；
  `INSERT` 引用定义，不复制成员。v1 的块定义**行**存在 `tables/blocks.json`（见下面的存储偏差）。

v1 的存储偏差：样式、图层、线型、比例、布局与块定义**行**存在 `tables/*.json`，而不是
DefinitionElement 元素行。`tables/models.json` 仍描述 Model 本身；`ChangeScope::TableKind`
是这份偏差的显式载体。

## 元素

元素存在 `elements/<model>-<shard>.json`。每个 Model 内按 `seq / 2048` 分片，每片一个 JSON
数组，按元素 id 排序。分片规则是格式契约：元素 id 永不复用，所以只有"换 Model"会让元素换分片
（旧分片删除、新分片插入）。

每一行是 `cad:Element` 信封：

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

字段规则：

| 字段 | 说明 |
|---|---|
| `class` | 元素信封固定为 `cad:Element` |
| `id` | Entity 持久 id；与分片索引同一身份 |
| `type_key` | 源对象类型名（如 `AcDbLine`），用于诊断/溯源，不是几何判别 |
| `space` | `{"kind":"model"}` / `{"kind":"paper","id":<LayoutId>}` / `{"kind":"block","id":<BlockId>}` |
| `layer` | Layer 持久 id；家族错误拒绝 |
| `source_handle` | 源句柄字符串或 `null` |
| `invisible` | 持久化的隐藏标志 |
| `render_attributes` | 颜色/线宽/线型/透明度/注释性/裁剪/几何来源等；枚举变体是带稳定字符串 tag 的对象 |
| `geometry` | 该元素自己的 geometry class 对象，字段集由 descriptor 决定 |
| `bim` | 可选，仅元素有 BIM 数据时写；`null` 不是合法写法 |
| `params` | 可选，仅元素有参数绑定时写；`null` 不是合法写法 |

`geometry` 支持 22 个 class（ordinal 1–22，见 [reference.md](reference.md)）：

```text
Line, Polyline, Circle, Arc, Ellipse, Spline, Point, Mesh, Body3d, Insert,
Text, Shape, Opaque, Compound, Dimension, Hatch, MultiLeader, Table, Image,
Mask, AttributeDefinition, PointCloud
```

- `Opaque` 是未建模源对象的保留通道：`type_key` + `version` + hex 字节 payload。
- `Dimension`/`Hatch`/`MultiLeader`/`Table` 当前把 `display`（以及 `measurement`）原样持久化；
  打开时走 `from_persisted`，不重新合成，避免改变已存数据或拒绝历史非有限值。
- `Insert.attributes` 是块属性值数组；`cad:AttributeDefinition` 是块成员实体。
- `Table` 单元行可带可选的 `format` 对象（minor 65）：
  `{"data_type":"...","unit_type":"...","format_string":"..."}` 与可选 `state`
  整数（`0..=255` 位掩码：内容锁、格式锁、只读、关联）。两者都是稀疏的——General
  格式且 state `0` 的单元省略两个键，与 pre-65 字段集逐字节一致；当前仅持久化（锁定状态的显示渲染未接）。
- `Hatch` 可带可选的 `assoc` 记录（minor 64）：
  `{"paths":[{"loop_index":0,"boundaries":[<entity id>, ...]}]}`。它按存储环记录该环
  的来源实体 id（`loop_index` 严格升序且在界内，实体列表非空且不重复）；仅为来源记录——
  边界编辑不会自动重建 hatch；非关联 hatch 省略该键，与 pre-64 字段集逐字节一致。
- `Mesh` 带 `uvs`/`texture`（minor 3）与 `pbr`（minor 4）；`texture` 是文档自有纹理键。
- `Body3d` 可有 `kernel_record` sidecar（minor 57），保存内核精确 pcurve。
- `PointCloud`（minor 62）存储本地到世界的 `transform`、可选的 `pointcloud` 内容寻址资源键、包围盒、`point_count` 与 `visible`；点字节位于 `resources/pointcloud/<key>`，不在元素内重复。

## 类注册表

`schema/classes.json` 在保存时物化 class descriptor：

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

- `schema` 是 schema id：`1` = geometry 类，`2` = 元素信封。
- `ordinal` 在 schema 内递增；class id 是 `(schema << 32) | ordinal`。
- 顺序是 `CLASSES` 的声明顺序（先 schema，再 ordinal），即格式顺序，永不复用/重编号。
- `fields` 只命名字段与 kind，不展开嵌套形状。`point3`、`dimension_definition` 等嵌套对象的
  内部结构由各自的 codec 定义。
- 磁盘字段集由 descriptor 决定；Rust 类型只是视图。加字段 = 升 minor；改类型/删字段 = 升
  `read`/`write` 并写迁移器。

字段 kind 的完整 token 表见 [reference.md](reference.md#字段-kind-token)。

## 关系、切面与 Code

v1 的关系语义主要用**属性引用**表达，而不是独立的 Relationship 元素：

- Model 归属：元素的 `space` + `tables/models.json` 的 `owner`。
- 父子：块成员由其 `BlockModel` 表达；`INSERT` 引用 `BlockId`。
- 样式/图层/线型：元素或定义行里的 id 属性。
- 子类别：v1 由元素的 `layer` 派生；`LayerCategory` 是对象模型概念，不落独立行。

`IdKind::Relationship`（12）与 `IdKind::Aspect`（13）已保留，但当前构建没有
`tables/relationships.json` / `tables/aspects.json`，也没有 producer。不要因为 kind 存在就
假定关系/切面已经持久化。

Code 当前没有独立的持久化行（也没有 `IdKind::Code`）。设计目标是"带诊断的唯一"：真实 DWG
存在大小写折叠后重名，保留数据、按 Model 作用域消歧并记 `code.duplicate`，绝不自动改名。
在实现并落盘之前，不要把 Code 写成已存在的能力。

## 表

`tables/*.json` 是**行数组**，不是对象外壳。存在但没有行 = `[]`；不存在 = 文档没有这张表。
（一个例外：`tables/resources.json` 是逻辑名 ↔ 归档键的派生索引。）

按用途分组：

| 组 | 表 |
|---|---|
| 定义与索引 | `layers`、`blocks`、`layouts`、`styles`、`dimstyles`、`mleaderstyles`、`linetypes`、`scales`、`plot-settings`、`xrefs` |
| 文档内容 | `groups`、`views`、`materials`、`scenes`、`display`、`guides`、`sections`、`constraints`、`mates`、`feature-history`、`drawing-view-rotations`、`drawing-bom` 系列、`weldment` 系列 |
| BIM/参数化 | `bim-definitions`、`bim-relations`、`parameters`、`configurations`、`features`、`relations`、`vendor` |
| 宿主元数据 | `sources`、`compat`、`resources` |

行形状由各自的 codec 拥有；完整路径与所属 minor 见 [reference.md](reference.md)。几个代表性例子：

`tables/layouts.json` 行携带布局 `name` 与 `viewports` 数组。视口行还可带 minor 63 的
对象化键：`frame`（同图纸空间的 `AcDbViewport` 帧实体 id）、`source_handle`（导入源
标记）、`locked` / `hide_plot` 布尔。各键在旧默认值时省略；帧链接 1:1、同图纸空间，并在
写入时校验。

```json
// tables/sources.json：一次导入一行
{"source_id":"<sha256 或 uuid:...>","identifier":"drawing","kind":"drawing",
 "checksum":"<64 位小写 hex> 或 null","retained":false,
 "connector":"dxf","open_revision":null}

// tables/compat.json：一次导入/导出一行
{"connector":"dxf","direction":"import","level":"L1","counts":null,
 "completeness":{"kind":"partial","reasons":["..."]},
 "capabilities":[...],"entries":[...]}

// tables/resources.json：逻辑名 → 内容寻址键
[{"key":"9f3a...c1.ttf","kind":"font","name":"arial.ttf",
  "source":"C:/proj/fonts/arial.ttf"}]
```

## 资源与纹理

### 纹理

`textures/<key>`，`key = <32 位小写 hex>.<png|jpg>`，hex 是图片 SHA-256 的前 32 位。键就是完整性
声明：读取时 manifest 的 `sha256` 必须与键的前缀一致。`cad:Mesh.texture` 引用这个键。

### 内嵌资源

`resources/<kind>/<key>`：

| kind | 允许扩展名 |
|---|---|
| `font` | `shx`、`ttf`、`otf`、`ttc` |
| `xref` | `dwg`、`dxf` |
| `image` | `png`、`jpg`、`jpeg`、`tif`、`tiff`、`bmp`、`webp`、`gif` |
| `pointcloud` | `las`、`ply`、`xyz`、`asc`、`pts`、`ptx`、`pcd`、`csv` |

键同样是内容寻址：`resources/<kind>/<32 位小写 hex>.<ext>`，写入与读取都断言 hex 前缀等于
payload 的 SHA-256 前 32 位。逻辑名在 `tables/resources.json`；字节只存一份（同字节同键）。

`document.json.embed_resources = true` 表示文档有自包含意图；`false` 不写，缺失解码为 `false`。
资源缺失时宿主按 `resource.*` 标记报告，不假装已打包。

## 数值

- 有限 `f64` 用最短往返表示写为 JSON number。
- `NaN` / `+inf` / `-inf` 用 `{"$f64":"nan"}`、`{"$f64":"inf"}`、`{"$f64":"-inf"}`。
- 读取接受 number 或恰好这三种转义；其它对象、其它键、其它字符串都是错误，不默认 `0.0`。
- 新写入拒绝非有限几何；恢复历史行（`RestoreStored`）按原值转义保存，不因文件里有 `NaN`
  而拒绝保存。
- 标识性整数 ≤ 2^53；超出写字符串。

## 严格性

读取是双向严格的：

- 未知 class / 未知 tag / 缺字段 / 多字段 / 错误类型 / 错误 id 家族都拒绝；
- 只有两处文档化的"缺失即默认"例外：`cad:Mesh.uvs`/`texture`（minor ≤ 2）与
  `cad:Mesh.pbr`（minor ≤ 3），且只在 `decode_mesh` 内生效；
- `bim`/`params` 缺失是 `None`，但显式 `null` 是错误；
- 更高 minor 在容器层拒绝，而不是打开后丢掉不认识的字段。

这样做是因为写入器整片重写条目：它无法保留自己不认识的字段，所以必须在打开时拒绝，而不是
在保存时静默丢数据。
