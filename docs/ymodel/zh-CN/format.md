> [English](../format.md) | **中文**

# 容器与编码

`.ymodel` 是一个 zip 归档。zip 只承担"一个文件装很多条目"的容器角色；格式语义由 manifest 和
条目路径决定，压缩语义由每个条目的 `codec` 决定。

## 条目布局

```text
manifest.json                 目录；永远是最后一个条目，且不登记自己
document.json                 DocumentHeader（zstd 帧）
schema/classes.json           类注册表（zstd 帧）
tables/models.json            Model 元数据（zstd 帧）
tables/<table>.json           每张存在的表一个条目（zstd 帧）
elements/<model>-<shard>.json 一个 Model 的一个元素分片（zstd 帧）
textures/<key>                文档基色纹理（raw）
resources/<kind>/<key>        内嵌字体/外部参照/图片/点云（raw）
raw/<anything>                外来/保留条目（opaque，永不解析）
```

路径是格式的一部分：

| 路径 | 规则 |
|---|---|
| `elements/<model raw>-<shard>.json` | `model raw` 必须是合法的 Model 持久 id；`shard` 是十进制非负整数 |
| `tables/<name>.json` | `<name>` 必须是本构建登记的表名，未知名字不是"外来条目"而是拒绝 |
| `textures/<key>` | `key` 是 `<32 位小写 hex>.png` 或 `.jpg`；hex 是图片 SHA-256 的前 32 位 |
| `resources/<kind>/<key>` | `kind ∈ {font,xref,image,pointcloud}`；`key` 是 `<32 位小写 hex>.<ext>`，扩展名有白名单（`pointcloud`：`las`、`ply`、`xyz`、`asc`、`pts`、`ptx`、`pcd`、`csv`） |
| `raw/*` | 外来条目；不参与建模，只复制 |
| `manifest.json` | 明文 JSON；不在自己的 `entries` 里（自引用哈希没有不动点） |

条目集合是**由当前文档数据决定的**，不是"上一份归档里没改的都留着"：

```text
新条目集合 = live 元素分片
           ∪ 被本次提交触及的分片（含旧的 prev 位置）
           ∪ 当前存在的表
           ∪ 当前存在的纹理/资源
           ∪ manifest 中登记的外来条目
```

被删除的 layout/block/model 的旧分片不会被复制回来，因此不会在重开时"复活"。

## zip 规则

- 本构建写出的每个条目都是 **`Stored`**（不压缩），payload 自己是一帧 zstd。这样 zip 层的
  `compressed_size` 就是 manifest 的 `len_c`，CRC 就是存储字节的 CRC。
- 外来条目按其原始压缩方法复制（可能是 deflate）；本构建不解码它，只保留字节。
- 条目按路径字典序写出，`manifest.json` 最后写。
- 每个 zip 条目使用固定的默认时间戳，避免同一快照两次保存因时钟产生不同字节。
- 一个归档里不允许出现两个同名条目。

## `manifest.json`

```json
{
  "format": {"read": 2, "write": 2, "minor": 4},
  "generator": "yacr/0.1.16",
  "document_uuid": "0f8fad5b-d9cb-469f-a165-70867728950e",
  "open_revision": 0,
  "saved_revision": 7,
  "saved_at": "2026-11-18T00:00:00Z",
  "shard_map": {
    "351843720888320": ["elements/351843720888320-0.json"]
  },
  "entries": [
    {
      "path": "document.json",
      "codec": "zstd",
      "sha256": "<64 位小写 hex>",
      "sha256_c": "<64 位小写 hex>",
      "len": 1234,
      "len_c": 567,
      "crc": 22136,
      "foreign": false
    }
  ]
}
```

| 字段 | 含义 |
|---|---|
| `format.read` | 读端必须支持的容器/条目编码代数；当前为 `2` |
| `format.write` | 写出端写出的代数；当前为 `2` |
| `format.minor` | 本文档实际使用的特性级别（按文档取，见 [versioning.md](versioning.md)） |
| `generator` | 诊断用的写出器标识 |
| `document_uuid` | 文档级 UUID；另存为生成新值，元素 GUID 保留 |
| `open_revision` | 导入时的基线 revision；**永不随保存推进** |
| `saved_revision` | 最后一次成功保存对应的 revision；打开时用它给内存 revision 播种 |
| `saved_at` | 调用方格式化的时间戳或 `null`；store 不读时钟 |
| `shard_map` | `模型 raw id（十进制字符串） → 该模型的元素分片路径（排序）` |
| `entries` | 除 `manifest.json` 外的每个条目各一行，按 `path` 排序 |

`entries[]` 的字段：

| 字段 | 含义 |
|---|---|
| `path` | zip 条目路径，非空、唯一 |
| `codec` | `zstd` / `raw` / `opaque` |
| `sha256` | **逻辑字节**（解码后）的 SHA-256，小写 hex |
| `sha256_c` | **存储字节**（zstd 帧或 raw 字节）的 SHA-256；`opaque` 恰为 `null` |
| `len` | 逻辑字节长度 |
| `len_c` | 存储字节长度，即 zip 的 `compressed_size` |
| `crc` | zip 中央目录记录的 CRC-32；本构建的 `Stored` 条目即存储字节的 CRC |
| `foreign` | 本构建是否只复制、不解析 |

manifest 的严格规则：

- `manifest.json` 不得登记自己；
- `entries` 按 `path` 排序，重复路径拒绝；
- `shard_map` 的键必须是十进制模型 id，值必须是排序后的字符串数组；
- 每个哈希必须是 64 位小写 hex；大写或长度不符拒绝；
- 未知 manifest 字段拒绝——更新的写出器写的字段会被下一次保存丢掉，所以不能装作理解。

### `opaque` / `raw` / `zstd` 的哈希约束

| codec | `sha256_c` | 其它约束 |
|---|---|---|
| `zstd` | 必有 | zip 条目必须 `Stored`；`len_c == zip.compressed_size == zip.size` |
| `raw` | 必有，且 `sha256_c == sha256` | zip 条目必须 `Stored`；`len == len_c` |
| `opaque` | 必须为 `null` | 只复制；zip 的 `size == len` 仍校验 |

## 编解码

### `zstd`

一个受建模的 JSON 条目 = 一帧标准 RFC 8878 zstd。实现使用纯 Rust 的
`structured-zstd =0.4.3`，固定 level **6**，并在帧头声明内容长度。

- 写端：JSON 先完整物化为字节，再压成一帧；因此 `sha256_c` 在写 zip 前就能算出来。
- 读端：先校验帧字节的 `sha256_c` 与 `len_c`，再读帧头声明的长度，要求它等于 manifest 的
  `len`，按 `len` 精确分配，然后解码；解码结果的 `sha256` 与长度再校验一次。
- 帧头说谎不能驱动分配：声明长度在解码任何块之前就与 manifest 比较。
- level 与实现版本是格式常量，不是调参旋钮。换实现或换 level 会改变归档字节，属于格式变更。

### `raw`

`textures/<key>` 与 `resources/<kind>/<key>` 的 payload 就是字节本身。它们仍走同一套
`len`/`sha256`/CRC 校验，只是没有帧。

### `opaque`

外来条目。本构建不读它、不解码它、不重新压缩它；下一次保存用 `raw_copy_file` 原样复制。
manifest 从源归档继承其记录（包括源 CRC），并校验它仍与 zip 中央目录一致。

- 一个**未在 manifest 中列出**的条目自动成为外来条目。
- 一个**列出且 `foreign: false`** 但本构建不认识的条目不是"外来"：读端以
  `ymodel.unsupported_minor` 拒绝，因为下一次保存会丢掉它。
- 外来路径与受建模路径冲突、或外来条目读不回来时，显式失败
  （`ymodel.foreign_entries_unreadable`），不覆盖、不丢弃。

## 完整性

读取顺序是固定的：

1. 读 `manifest.json`；只探测 `format` 并立即做版本门禁，**早于**解析其它 manifest 字段。
   这样旧代数归档得到的是 `ymodel.unsupported_version`，而不是缺字段的
   `ymodel.invalid_document`。
2. 对 manifest 列出的每个条目做 O(1) 检查：条目存在、zip CRC 匹配、`compressed_size == len_c`；
   受建模条目必须是 `Stored`；外来条目还要 `size == len`。
3. 解码前校验存储字节：`sha256_c`、`len_c`；zstd 再做帧长度与逻辑哈希校验。
4. 没列出的条目、或 `foreign: true` 的条目，永不打开展示为文档内容；它们作为
   `foreign_entries` 报告给调用方，并在下一次保存时保留。

上限：

| 上限 | 值 | 说明 |
|---|---:|---|
| 单个条目的逻辑/存储长度 | 1 GiB | 在分配前拒绝 manifest 声明的天文数字 |
| 单个内嵌资源 | 32 MiB | `resource.budget.entry` |
| Web 序列化预算 | 256 MiB | 由载体传入 sink；逐块检查，超限即中止（`web.persistence_too_large`） |

## 确定性

同一快照的两次保存产生逐字节相同的归档：

- 条目按路径排序；
- 每个 zip 条目 `Stored`，使用固定默认时间戳；
- 每帧由固定版本、固定 level 的编码器产生；
- 外来条目原样复制；
- `saved_at` 由调用方传入，store 自己不读时钟；同一快照的两次保存只有在传入相同 `saved_at`
  时才逐字节相同。宿主保存路径会传入一次真实时间，因此跨时间的两次保存不承诺字节相同。

**跨构建不承诺字节相同**：`serde_json` 的键序取决于本次构建启用的 feature，JSON 对象本身是
无序的，读取端一律按名字取值。测试不得固定键序，也不得把跨构建字节差异当作兼容性问题。

## 读写算法

### 打开

```text
open zip
  → 读 manifest（先 probe format，再完整解析）
  → 版本门禁
  → 条目存在性 / CRC / 长度 / Stored 检查
  → 校验 shard_map 与 elements/ 条目一致
  → document.json → schema/classes.json → tables/models.json
  → tables/* → resources/* → textures/* → elements/*
  → 用 saved_revision 播种内存 revision
```

### 保存

```text
从 ChangeScope 取脏分片/脏表/header
  → 计算 live entry 集合
  → 同目录唯一临时文件 foo.ymodel.<pid>-<nonce>.tmp
  → 未触及且仍存在的条目 raw-copy；脏条目重写
  → manifest.json 最后写
  → fsync
  → 重开校验 manifest 与每个条目的哈希/长度/CRC
  → 原子替换（先 .bak，再 rename / ReplaceFileW）
  → saved_revision := revision；清 dirty；清恢复快照
  → 清理孤儿 .tmp
```

具体载体差异与恢复快照见 [persistence.md](persistence.md)。

## 检查工具

```bash
# manifest 是明文
unzip -p doc.ymodel manifest.json | jq .

# 受建模 JSON 条目是 zstd 帧
unzip -p doc.ymodel document.json | zstd -d | jq .
unzip -p doc.ymodel tables/layers.json | zstd -d | jq '.[0]'
unzip -p doc.ymodel elements/351843720888320-0.json | zstd -d | jq '.[0]'

# 列出所有条目
unzip -l doc.ymodel

# 外来条目通常可直接读（其压缩方法由原写出器决定）
unzip -p doc.ymodel raw/whatever.bin | file -
```

## 失败标记

容器层的稳定标记（完整列表见 [reference.md](reference.md)）：

| 标记 | 含义 |
|---|---|
| `ymodel.unsupported_version` | `format.read` 不是本构建支持的代数 |
| `ymodel.unsupported_minor` | `format.minor` 更新，或列出了本构建不认识的受建模条目 |
| `ymodel.invalid_document` | 归档畸形：缺条目、哈希/长度/CRC 不符、JSON 非法、键不合规 |
| `ymodel.foreign_entries_unreadable` | 外来条目无法保留 |
| `ymodel.unrepresentable_model` | 写出侧遇到无法回读的 Model key，拒绝产生自读不了的归档 |
| `ymodel.conflict` | 打开后磁盘文件被外部改动 |
| `web.persistence_too_large` | 载体序列化预算超限 |

原生宿主当前**没有**把版本拒绝映射到进程退出码：ADR-0037 D13 的 **8** 仍是计划。其它宿主同
样按标记处理；wasm/浏览器没有进程退出码。
