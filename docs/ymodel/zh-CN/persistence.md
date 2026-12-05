> [English](../persistence.md) | **中文**

# 保存、恢复与保真

`.ymodel` 的保存模型是**显式保存 + 原子替换 + 恢复快照**。没有 write-behind，没有库内事务，
没有 WAL。崩溃恢复的粒度是"上次成功保存或上次恢复快照"。

## 两个 revision

文档内有两个不能混用的 revision：

| 字段 | 含义 | 何时变化 |
|---|---|---|
| `manifest.open_revision` | 导入时的基线 | **永不随保存推进** |
| `manifest.saved_revision` | 最后一次成功保存对应的状态 | 每次成功保存后推进 |

打开时：

```text
DrawingDatabase.revision := manifest.saved_revision
PersistenceState.saved_revision := manifest.saved_revision
PersistenceState.open_revision := manifest.open_revision
```

dirty 的机械定义是：

```text
dirty = database.revision != persistence.saved_revision
```

如果只有一个 revision，编辑后保存再打开会重新满足"未修改"谓词，从而把修改后的内容伪装成
原始字节直通。两个 revision 是 L0 的前提，不是可选优化。

## `ChangeScope`

dirty 的**范围**不由 `ChangeSet` 推出。`ObjectChange` 只带 id 与一个 5 bit mask，不带值、不带
表；图层/布局/样式/线型/头变量写入甚至发布空 `changes` 列表。

所以每个写入路径都必须填 `ChangeScope`：

```rust
ChangeScope {
    shards: BTreeSet<(ModelKey, Shard)>,      // 新位置
    prev_shards: BTreeSet<(ModelKey, Shard)>, // 旧位置（移动/删除）
    tables: BTreeSet<TableKind>,              // 信息性：store 按快照重写全部存在的表
    header: bool,                             // document.json 需要重写
}
```

- `ChangeScope` 是内存对象，不落盘。
- 它不属于 `DrawingDatabase`（后者 `Clone` + `Arc` 共享 + `Arc::make_mut`，批次会在克隆时分叉）。
- 宿主按命令 / interaction / plugin commit / engine funnel 累积；打开、New、Close 与成功保存后
  清空。
- 新增写入路径必须填它，否则保存会复制旧分片——库层测试不会发现这类漏写，只有覆盖该路径的
  宿主契约才会。

`tables` 目前是信息性的：store 从 `DocumentSnapshot` 重写每一张存在的表。标记它是给命令层与
诊断用的"脏表答案"，不是 raw-copy 开关。

## 保存算法

```text
1. 从 ChangeScope 取脏分片/脏表/header；计算 live entry 集合
2. 在同目录写唯一临时文件 foo.ymodel.<pid>-<nonce>.tmp
   - 未修改且仍存在的条目：从上一份归档 raw-copy（压缩字节级）
   - 脏条目：重新编码
   - manifest.json：最后写
3. fsync；重开校验 manifest 与每个条目的 sha256 + len + CRC
4. 原子替换：
   - 先 link(target → target.bak)（无硬链接则复制）
   - 再 rename(tmp → target)
   - Linux/macOS 加目录 fsync；Windows 用 ReplaceFileW
   - 绝不先 rename(target → bak)（会留下"目标不存在"的窗口）
5. saved_revision := revision；清 dirty；清掉或替换恢复快照
6. 清理孤儿 .tmp（打开时扫描本目录）
```

### 增量 raw-copy

未触及的分片、未变的资源与外来条目通过 `ZipWriter::raw_copy_file` 原样复制。复制条目的
manifest 记录逐字段继承自上一归档（包括真实的 `sha256_c`），下一次打开会在解压前校验帧哈希。

首次保存没有上一份归档，因此每个条目都重编码。删除的 layout/block/model 的旧分片不会被复制
回来，因此不会在重开时复活。

### 冲突检测

打开时记下目标文件的 `(sha256, mtime)`；保存前重算，不一致则显式拒绝（`ymodel.conflict`）并
建议另存为。不引入 lockfile：Web/SAF 本来就不允许旁路文件。

## 原子替换与载体差异

| 载体 | 文档所有者 | 打开 | 保存 |
|---|---|---|---|
| Linux Wayland / Windows / macOS | native | 宿主文件 | 临时文件 + 原子替换 + `.bak` |
| Android | native | SAF 流读入应用私有缓存（zip 读需要 Seek） | 临时文档 + `DocumentsContract` 替换 + 私有 `.bak`（**非原子**） |
| Linux X11/XWayland | wasm | Tauri 对话框，宿主读字节 | 宿主写临时文件 + 替换 + 回 ACK |
| Web（FSA 可用） | wasm | 文件选择器，整份读入 | FSA 原地写回，`close()` 后才清 dirty |
| Web（无 FSA） | wasm | 同上 | 下载副本；UI 明示，不冒充"已保存" |

- Android 的 SAF 写入不是原子替换：上一版副本只在 provider 支持创建同名 `.bak` 文档时才有；
  否则成功覆盖后以 `save.no_backup` 明示。
- Web 每次保存都是新的浏览器下载（`download://<seq>/<name>` 句柄），不做原地覆盖，没有 `.bak`
  或恢复快照。下载成功 ≠ 已写回原文件。
- X11/XWayland 的 wasm 文档只有宿主回 ACK `{saved_revision, target_sha256, target_len}` 后才清
  dirty；禁止 fire-and-forget。

## 恢复快照

恢复快照是**载体私有的普通 `.ymodel`**：

```text
<config>/recovery/<key>.ymodel
<config>/recovery/<key>.json      # 记录 revision 等
```

- key 由宿主派生：有源文件时 `sha256(源 opaque 句柄)`，否则 `sha256("uuid:" + document_uuid)`；
  只允许 `[0-9a-f]`，所以 key 不可能逃出恢复目录。
- **先写字节、后写记录**：被撕裂的一对绝不会声称比实际字节更新的 revision。
- 脏文档最多每 60 s 写一次（选项可改，`0` = 关闭）；在 owner tick 上按 deadline 判断，没有
  定时线程。
- 成功保存后丢弃旧快照。
- 安装文档时 `record.revision <= saved_revision` 视为过期并丢弃，只有严格更新才提示恢复。
- 恢复 = 用现有 `OPEN` 打开这份 `.ymodel`；不是反向应用撤销栈，也不是回滚命令。
- 恢复不可用（载体无归档或私有目录）时显式说不可用，不假装有快照。
- v1 只有 native 载体实现恢复快照；Web 没有。

崩溃窗口是"上次保存/恢复快照之后的编辑"。这是显式保存模型的已知代价，必须写进用户文档。

## 撤销与 Revert

- 撤销/重做是会话内的；undo/redo 照常提升 revision。回到保存点仍是 dirty（安全方向）。
- `File > Revert` = 从磁盘重新加载，不是反向应用撤销栈（后者清不干净 dirty）。

## 保真契约：L0 / L1 / L3

| 级别 | 含义 | 承诺 |
|---|---|---|
| **L0** | 源对象被保留：`raw/source-*.bin` + `object_ref` | `revision == manifest.open_revision && source_retained` 时同格式导出 = 原字节 |
| **L1** | 已建模语义往返相等 | 不动点：`ymodel → 格式 → ymodel` 语义相等 |
| **L3** | 视觉/像素等同 | **永不承诺** |

L0 的"未修改"是机械谓词，不是感觉：

- 任何 commit（改图层名、改样式、改头变量）都使直通失效；
- `--no-retain-source` 时 `tables/sources.json` 记 `retained: false`，直通退化为"路径 + sha256
  可读"，不可用则 `export.l0_unavailable`；
- 源字节必须真的在归档里（`raw/source-*.bin`，`Stored`）。

当前的证据边界：

- L0 源字节直通**还没有证据**；
- DXF 的 L1 不动点**还没有证据**；
- 其它格式的导出是 L1 + 逐条损失报告，不是像素等同；
- 报告弹窗 UI 与 L0 增量拼接仍未实现。

不要把"已实现导出器"写成"已验收往返"。

## 预算

| 预算 | 值 | 层级 |
|---|---:|---|
| 单个条目逻辑/存储长度 | 1 GiB | 读端，解码前拒绝 |
| Web 序列化峰值 | 256 MiB | 载体传入 sink，逐块中止 |
| 单资源条目 | 32 MiB | 资源收集/读取 |
| 保存峰值磁盘 | 约 2× 文件大小 | 不含恢复快照；`.bak` 用硬链接可降低 |

Web 的 sink 必须分块且可中止（`begin/write_chunk/abort/commit`）；不允许先分配整块缓冲再检查。
超过预算以 `web.persistence_too_large` 中途 abort，不产生半份归档。

## 与 iModel 的差别

iModel 用 SQLite + changeset 提供线性、不可变的变更历史与 briefcase/lock 并发模型。ymodel 不是：

- 保存是整份归档的显式快照，不是 changeset 链；
- 没有 iModelHub、briefcase、lock 或 fork；
- 并发靠打开/保存时的 `(sha256, mtime)` 冲突检测与"另存为"，不靠锁；
- 恢复粒度是"上次保存或上次恢复快照"。

这是产品模型的选择，不是实现缺失。若将来要求"每条命令持久"，需要变更日志/数据库方案与新的
ADR，而不是在现有容器上补一个隐式事务层。
