> [English](../connectors.md) | **中文**

# 连接器与兼容性报告

`.ymodel` 是唯一原生格式。其它格式全部经**连接器**双向转换；每次转换都产出**对象级**
兼容性报告，而不是只给一个成功/失败。

## 注册表

`cad_app::ConnectorRegistry` 是唯一派发表：

- 导入：按 connector 顺序、每个 lane 的 probe 顺序求值，第一个 `true` 获胜。
- 导出：按 `format_id` 线性查找 writer。
- `ConnectorDescriptor` 由实现 crate 声明，`cad-app` 只接线。

导入 probe 顺序：

```text
SKP
→ DGN V7
→ OLE（DGN V8 经 DGN 自己的 sniff，否则交给 RVT）
→ DWG
→ DXF
→ IFC（Part 21 FILE_SCHEMA）
→ STEP
→ glTF
→ STL
→ PLY
→ OFF
→ OBJ
```

没有任何 lane 认领的字节得到显式的"不支持的输入"，而不是猜一个格式。

导出键（完整构建）：

```text
dxf  dwg  stl  stl-ascii  obj  ply  off  ifc  skp  glb  gltf
step dgn  rvt
```

其中 `step`/`dgn`/`rvt` 是"已知但没有写出器"：完整构建按
`export.<id>.not_implemented` 拒绝；slim 构建按 `unsupported-runtime: export.<key>` 拒绝。
未知键得到 `export.unknown_format`。

## 格式矩阵

| 格式 | 导入 | 导出 | 说明 |
|---|---|---|---|
| DWG | 是 | 实验性 | 写回是实验性的，逐条报告损失；不是无损往返 |
| DXF | 是（ASCII/二进制） | 是 | 目标版本可选；L1 不动点仍未验收 |
| DGN | V7/V8 | **否** | 只读；`export.dgn.not_implemented` |
| STEP | AP203/214/242 | **否** | 导入为显示/拾取网格；`export.step.not_implemented` |
| IFC | 2X3/4/4X3 | IFC4 | 报告 `Partial`；BIM 关系只导出 `contains`/`nests` |
| RVT | 预览网格 + BIM 元数据 | **否** | `export.rvt.not_implemented`；预览不等于精确几何 |
| SKP | 纹理三角网格 + 真实显示边 | 是 | 导出保留存储的自由边，合并为单次几何运行 |
| glTF / GLB | glTF 2.x | GLB + JSON `.gltf` | 纹理、PBR 通道按已实现能力导出 |
| STL | 是 | 是（二进制/ASCII） | 网格 |
| OBJ | 是 | 是 | MTL 不加载时按名报告 |
| PLY | 是 | 是 | 网格 |
| OFF / COFF | 是 | 是 | 网格 |

证据边界：

- 这些是**代码路径与契约测试**，不是厂商兼容性验收；
- DWG 具体版本、RVT/DGN 语义、STEP 几何精度都没有产品级验收；
- 真实 DWG 的 `YACR_TEST_DWG` 用例在未设置时跳过，跳过不是已运行证据；
- slim Web bundle 只编入 DWG/DXF 连接器，其它格式显式拒绝。

## SAVE 与 EXPORT

- `SAVE` 恒写 `.ymodel`（ADR-0041 D1）。源格式只贡献建议名里的 stem，不再按源扩展名切换
  写出器。没有归档的载体在打开选择器前就失败。
- `EXPORT` 是单个规范命令：
  - 裸 `EXPORT` 打开全格式选择器，建议名取源格式；
  - `EXPORT <TOKEN>` 是它的参数形式，不新增命令 id；
  - 目标扩展名是最终权威；不符在写前按 `export.format_mismatch` 拒绝；
  - Web 的裸 `EXPORT` 实际落盘仍是 `.dxf`（因为浏览器 bundle 只编了 DWG/DXF），显式
    `EXPORT DWG` 写实验性 DWG；其它格式按 `unsupported-runtime: export.<id>` 拒绝。

`SAVE` 不是连接器：它走 `.ymodel` 归档，不经过 `Exporter`。

## 兼容性报告

`CompatReport` 是对象级、双向的报告：

```rust
CompatReport {
    connector: &'static str,
    direction: ReportDirection,   // import | export
    level: FidelityLevel,         // L0 | L1
    counts: CompatCounts,         // exact/converted/dropped/bytes；import 时为 0 且落盘为 null
    entries: Vec<CompatEntry>,    // 每个能力行、转换、丢弃、全局说明
    capabilities: Vec<EntityCapability>,
    completeness: Completeness,   // Complete | Partial(reasons) | Missing(reasons) | Unverified
}
```

`CompatEntry` 带 `object`、`type_key`、`status`、`code`、`message`。`code` 是稳定标记，不是
格式化消息。

`SupportStatus` 五个值：

```text
verified | partial | unverified | not_implemented | unsupported
```

`EntityCapability` 分五列：`read`、`semantic`、`render`、`pick`、`measure`。能力行的总状态取
五列中最严重的一列，所以一行永远不会看起来比它最弱的阶段更好。

`Completeness` 的严重度：

```text
Complete < Partial < Unverified < Missing
```

`Complete` 只在没有任何转换或丢弃时出现。不要把它当作"像素等同"。

## 落盘的两张表

### `tables/sources.json`

每次成功导入一行：

```json
{
  "source_id": "<sha256 或 uuid:...>",
  "identifier": "drawing",
  "kind": "drawing",
  "checksum": "<64 位小写 hex> 或 null",
  "retained": false,
  "connector": "dxf",
  "open_revision": null
}
```

- `source_id`：内容身份时是 SHA-256；临时身份时是 `uuid:<serial>`。
- `checksum`：真实 SHA-256 或 `null`。临时身份不会被"哈希成一个看起来像校验和的东西"。
- `retained`：源字节是否保留（L0 直通的前提）。当前写出侧报告的是 `false`；L0 直通尚无证据。
- `identifier` 是打开标签，不是路径：路径归宿主，目录不需要它。
- `open_revision`：导入时还没有归档基线，落盘为 `null`；基线在第一次保存时进入 manifest。

### `tables/compat.json`

每次导入/导出一行：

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

规则：

- 导入记录的 `counts` 是 `null`，不是伪造的 `0/0/0/0`：导入没有"导出几何"的计数。
- 导出记录才写 `{exact, converted, dropped, bytes}`。
- 导出记录最多保留 **32** 条（`MAX_EXPORT_RECORDS`），最旧的先丢；导入记录不淘汰。
- 报告里不写源字节。源字节属于 `raw/source-*`（L0）或内嵌资源，不属于报告表。
- 报告是宿主拥有的文档元数据：`cad-db` 把它当不透明 JSON 携带，不解释。

## 保真等级

| 级别 | 含义 | 报告中的用法 |
|---|---|---|
| L0 | 源对象/源字节被保留 | 需要源字节 + `revision == open_revision`；当前无证据 |
| L1 | 已建模语义往返相等 | 大多数连接器报告的目标；不是像素等同 |
| L3 | 视觉/像素等同 | 永不承诺 |

`CompatReport.level` 只有 `L0`/`L1`。L1 不动点本身仍需每个格式单独验收；"写出了文件"不等于
"读回来语义相等"。

## 厂商对象

`tables/vendor.json`（minor 12）保存版本的厂商语义：class/status/attributes/params/refs/
diagnostics，按 entity id 索引。它记录导入语义，不是 `cad-db` 几何，也不是插件 primitive；
raw class-body 默认不落盘。

没有 vendor 行的文档不写该表、不改 minor。厂商插件通过 `@yacr/plugin-api` 的
`api.ui.register` 提供 UI 贡献；数据通道仍过共享准入。

## BIM

`.ymodel` 的 BIM 数据分三处：

- 元素行的可选 `bim` 块；
- `tables/bim-definitions.json`（共享 level/type/material 定义）；
- `tables/bim-relations.json`（多对多关系边）。

导入 IFC/RVT 时写入；minor 7 起。IFC 导出只写 `contains`/`nests`；`aggregates`/`group`/
`connects`/`other:*` 因上游 plan API 无法表达任意产品间关系而**不导出**，按 kind 报告
`export.ifc.bim.relation_not_written`；端点未导出计 `relation_endpoint_missing`。不要把它们
写成容器/嵌套来冒充。

BIM 查询走通用 host-read seam（`HostReadRequest{kind:"bimQuery"}` → `HostReadAnswer`），
不是每个载体一份文件。没有查询通道的载体按 `unsupported-runtime: bimQuery` 拒绝。

## 内嵌资源与外部参照

- 默认外部参照是外链（路径 + hash + 状态）；`--embed-xref` 才嵌入。
- `document.json.embed_resources = true` 时，保存会收集字体、xref 源与 `IMAGE` 栅格字节，
  写 `resources/<kind>/<key>` 与 `tables/resources.json`。
- 采集失败按 `resource.*` 报告；已打开归档里内嵌的资源随文档保留。
- Web 与 X11/XWayland 的 `dom-canvas` 读不到本地目录，`cad_ymodel_resource_preview` 与
  `cad_set_embed_resources` 按 `unsupported-runtime: embed_resources` 拒绝；它们不会丢失已
  内嵌的资源。

## 稳定拒绝标记

| 标记 | 含义 |
|---|---|
| `export.<id>.not_implemented` | 格式已知、本构建编入了它，但没有写出器 |
| `unsupported-runtime: export.<id>` | 本载体/构建没有编入该格式 |
| `export.unknown_format` | 注册表不认识的导出键 |
| `export.format_mismatch` | 显式 token 与目标扩展名不符，写前拒绝 |
| `import.<id>.*` | 导入侧的具名降级/丢失（例如纹理未导入） |
| `unsupported-runtime: import.<id>` | 本载体/构建没有编入该格式 |

这些标记是 UI、CLI、测试共享的契约；不要用自然语言消息代替它们做匹配。
