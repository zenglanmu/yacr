> [English](../README.md) | **中文**

# ymodel 格式说明

> 面向开发者的 `.ymodel` 文档格式说明。结构参照 Bentley iModel/BIS 的开发者文档：
> 先讲数据、文件与表，再讲 schema、版本、编辑与代码入口。这里描述的是**当前代码实现的格式**，
> 不是已发布产品的兼容性承诺；格式仍可能随实现演进。

`.ymodel` 是 yacr 的唯一原生存档格式。一个文件就是一个文档：**zip 容器 + 分片 JSON + 二进制
大对象**。每个受建模的 JSON 条目是一帧标准 zstd（RFC 8878）承载的 UTF-8 JSON；未被本构建建模的
外来条目按原字节保留，永不解析、永不重新压缩、永不丢弃。

概念骨架取自 iModel/BIS 的五个基本概念——**Element / Model / Relationship / Aspect / Code**——
子类使用 CAD 语义。与 iModel 的关键差别是：

1. iModel 连接器通常单向投影；ymodel 要求 L1 语义往返（`ymodel → 格式 → ymodel` 语义相等），
   并为 L0 源字节直通保留位置。
2. BIS 没有任意源对象的 opaque 通道；ymodel 有（`cad:Opaque` + `raw/*` 外来条目）。
3. ymodel 把单位来源、显示比例与注释比例作为一等文档数据。
4. BIS 的一个 Model 只装 2D 或 3D；ymodel 的 model space / block model 允许混装，维度由几何
   在写入时派生。

## 快速看一眼

```text
my-drawing.ymodel
├── manifest.json                 # 目录、版本门禁、每条目的哈希/长度/CRC
├── document.json                 # 文档头：单位、身份、资源键、id 高水位、头变量
├── schema/classes.json           # 类注册表（保存时物化）
├── tables/models.json            # Model 元数据
├── tables/layers.json            # 行表：图层、块、布局、样式……
├── elements/<model>-<shard>.json  # 某个 Model 的一个元素分片（zstd 帧）
├── textures/<key>                # 文档自有基色纹理（原始字节）
├── resources/font/<key>          # 内嵌字体/外部参照/图片（原始字节）
└── raw/<anything>                # 外来条目，原样保留
```

查看一个归档：

```bash
unzip -p my-drawing.ymodel manifest.json | jq .
unzip -p my-drawing.ymodel document.json | zstd -d | jq .
unzip -p my-drawing.ymodel 'elements/351843720888320-0.json' | zstd -d | jq '.[0]'
```

## 数据（The Data）

对象模型是 BIS 骨架的 CAD 子类：

| 概念 | ymodel 中的形态 |
|---|---|
| **Element** | 图元本身：线、圆、弧、多段线、文字、标注、填充、块引用、网格、实体…… |
| **Model** | 元素容器：`cad:ModelSpace`、每个布局一个 `cad:PaperSpace`、每个块一个 `cad:BlockModel`、文档级 `cad:DefinitionModel` |
| **Relationship** | 模型归属、父子、引用、子类别归属；v1 主要以属性引用与派生 Model 表达 |
| **Aspect** | 附加在元素上的数据块；`cad:RawSource`、`cad:UnitProvenance` 是设计中的例子 |
| **Code** | 设计为带作用域与诊断的唯一名；v1 尚未持久化独立 Code 行，重名不自动改名 |

当前构建把图层、样式、线型、比例、布局、块定义等**定义行**存进 `tables/*.json`，而不是
`elements/<model>-<shard>.json`。这是 v1 的显式存储偏差（ADR-0037 D7），不是静默降级：它让改一行
只重写一个小条目，代价是这些定义暂时不以 DefinitionElement 元素行出现。

元素行本身是 `cad:Element` 信封加一个 `geometry` 子对象：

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

## 文件（The File）

- **容器是 zip**，但不是一个巨大的 JSON。元素按 Model 和分片（每片 2048 个元素）写入
  `elements/<model>-<shard>.json`，按 id 排序。
- **每个受建模条目是 zip `Stored` 条目**，payload 是一帧 zstd。`manifest.json` 自身是
  `Stored` 明文 JSON，`unzip -p` 可直接读。
- **完整性在解压前校验**：manifest 记录每个条目的逻辑哈希 `sha256`、存储哈希 `sha256_c`、
  逻辑长度 `len`、存储长度 `len_c` 与 zip CRC。先校验，再分配、再解码。
- **保存是增量的**：本次提交没碰到的分片从文档自己上一份归档按压缩字节 `raw-copy`；只有脏分片
  重新编码。外来条目同样原样复制。
- **未知条目原样保留**：未在本构建的 manifest 中登记、或登记为 `foreign: true` 的条目，下一次
  保存仍按原字节带过去。读不出来时显式失败，而不是写一个悄悄丢数据的归档。

## 表（The Tables）

`tables/*.json` 是行数组，按用途分四类：

1. **定义与索引**：layers、blocks、layouts、styles、dimstyles、mleaderstyles、linetypes、scales、
   plot-settings、xrefs。
2. **文档内容**：groups、views、materials、scenes、display、guides、sections、constraints、mates、
   feature-history、drawing-view-rotations、drawing-bom 系列、weldment 系列。
3. **BIM 与参数化**：bim-definitions、bim-relations、parameters、configurations、features、
   relations、vendor。
4. **宿主元数据**：sources（导入溯源）、compat（对象级兼容性报告）、resources（逻辑资源名与
   归档键的映射）。

`tables/models.json` 单独承载 Model 元数据；`document.json` 承载文档级标量。完整清单见
[reference.md](reference.md)。

## Schema 基础（Schema Basics）

- **磁盘格式由 class descriptor 决定**：元素 payload 是 descriptor 字段集的 JSON 对象；Rust 类型
  只是它的视图。`schema/classes.json` 在保存时物化，读取端不必链接同一份构建也能知道字段含义。
- **id 是 i64 复合键**：`(kind << 45) | seq`，kind 8 位，seq 45 位，整体 ≤ 2^53，保证
  `jq` / 浏览器 `JSON.parse` 也能精确显示。每个 kind 的数值是文件格式常量，永不重编号。
- **解析是严格的**：未知 class、缺字段、多字段、错误类型、错误 id 家族都拒绝；未知的更高 minor
  在容器层拒绝。写入器会整片重写，所以它无法保留自己不认识的字段——宁可拒绝，也不静默丢数据。
- **数值**：有限 `f64` 走最短往返表示；`NaN`/`±inf` 用文档化转义
  `{"$f64":"nan"|"inf"|"-inf"}`；未知转义拒绝。

详见 [data-model.md](data-model.md)。

## 版本与变更历史（Versioning）

- `manifest.format` 有 `read`、`write`、`minor` 三个数。`read` 是**等值门禁**：本构建只读
  `read == 2`（zstd 条目编码）；`write` 是写出端声明。`minor` 是特性级别，按文档实际使用的
  特性取，不是全局常量。
- 当前 `write = 2`，最高 `minor = 65`。更高 minor 以 `ymodel.unsupported_minor` 拒绝；更高
  `read` 以 `ymodel.unsupported_version` 拒绝。
- 稳定标记字符串才是契约；**当前没有进程退出码映射**（ADR-0037 D13 的 `8` 只是计划），
  wasm/浏览器本来就没有退出码。
- **没有线性 changeset 历史**：ymodel 是显式保存 + 原子替换 + 恢复快照，不提供 iModel 那样的
  briefcase/changeset 版本链。文档内有两个 revision：`open_revision`（导入基线，永不推进）和
  `saved_revision`（最后一次成功保存的状态）。

详见 [versioning.md](versioning.md)。

## 编辑与保存（Editing）

- **显式保存**：Ctrl+S / 另存为。没有 write-behind、库内事务或 WAL。崩溃恢复粒度是"上次保存或
  上次恢复快照"。
- **保存算法**：同目录唯一临时文件 → 写条目 → fsync → 重开校验 → 原子替换（`.bak` 硬链接或
  复制）→ 更新 `saved_revision` → 清理恢复快照。
- **恢复快照是普通 `.ymodel`**，写在载体私有目录；恢复 = 用 `OPEN` 打开它，不是回滚命令。
- **保真等级**：L0 = 源字节直通（有源字节且未修改）；L1 = 已建模语义往返相等；L3 = 视觉/像素
  等同，永不承诺。当前 L0 与 DXF L1 不动点仍无证据。

详见 [persistence.md](persistence.md)。

## 连接器（Connectors）

`.ymodel` 是唯一原生格式，其它格式全部经连接器转换。导入是注册表式有序 probe，导出按 `format_id`
分派；每次转换产出对象级 `CompatReport`，导入记录落 `tables/sources.json`，报告落
`tables/compat.json`。没有写出器的格式按 `export.<id>.not_implemented` 明示拒绝，不做空成功。

详见 [connectors.md](connectors.md)。

## 代码入口（Code Basics）

| crate | 职责 |
|---|---|
| `cad-domain::ymodel` | 身份 kind、`document.json` 头、class descriptor、payload JSON 编解码；无 I/O |
| `cad-db` | `DrawingDatabase`、事务、`ChangeScope`、`DocumentSnapshot`、`DocumentStore` 契约 |
| `cad-store-zip` | 唯一的 `DocumentStore` 实现：zip + zstd 帧，纯 Rust，可编 wasm |
| `cad-app` / `cad-host` | 文档槽、导入/导出注册表、保存编排、恢复快照与报告表 |
| `apps/app-*` | 载体私有文件句柄、原子替换、`.bak`、恢复目录、浏览器下载 |

格式规范的核心文件：

- `crates/cad-domain/src/ymodel/` — id、header、json、descriptor、payload。
- `crates/cad-store-zip/src/` — manifest、codec、read、write、minor、resources。
- `crates/cad-db/src/snapshot/` — 元素行与各表 codec。
- ADR：[0037](https://github.com/zenglanmu/yacr/blob/main/docs/adr/0037-ymodel-schema-and-persistence.md)
  （总设计）、[0046](https://github.com/zenglanmu/yacr/blob/main/docs/adr/0046-ymodel-zstd-entry-codec.md)
  （zstd 条目编码）、[0040](https://github.com/zenglanmu/yacr/blob/main/docs/adr/0040-ymodel-embedded-resources.md)
  （资源内嵌）、[0060](https://github.com/zenglanmu/yacr/blob/main/docs/adr/0060-web-ymodel-archive.md)
  （Web 载体）。

## 文档索引

| 文档 | 内容 |
|---|---|
| [format.md](format.md) | 容器布局、manifest、codec、完整性、读写算法、foreign 条目 |
| [data-model.md](data-model.md) | 身份、文档头、元素信封、Model、类注册表、表与资源 |
| [versioning.md](versioning.md) | `read`/`write`/`minor` 语义、完整 minor 表、拒绝标记、迁移 |
| [persistence.md](persistence.md) | 保存语义、原子替换、恢复快照、增量 raw-copy、L0/L1/L3 |
| [connectors.md](connectors.md) | 连接器注册表、格式矩阵、兼容性报告与溯源表 |
| [reference.md](reference.md) | 条目/表/id kind/字段 kind/稳定标记速查 |

## 证据边界

本目录描述格式契约与代码路径，不代表产品验收。当前运行证据以 Linux 原生载体为主；Windows、
macOS、Android、Web 的 `.ymodel` 链路多数只有编译/契约证据，运行时 **NOT VERIFIED**。真实
DWG/DXF 的 L0 直通与 L1 不动点、跨机字体度量、真机/真实 GPU/像素结论都还没有。平台状态以
[`../compatibility.md`](../../compatibility.md) 与各载体文档为准，不要把本目录的格式描述当成
"某平台已验收"。
