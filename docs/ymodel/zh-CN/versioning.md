> [English](../versioning.md) | **中文**

# 版本、迁移与拒绝

`.ymodel` 的版本信息在 `manifest.format`：

```json
"format": {"read": 2, "write": 2, "minor": 4}
```

三个数含义不同：

| 字段 | 语义 | 门禁 |
|---|---|---|
| `read` | 读端必须支持的容器/条目编码代数 | **等值**门禁：本构建只读 `read == 2` |
| `write` | 写出端写出的代数 | 当前 `2` |
| `minor` | 同一代数内的特性级别 | 大于本构建上限则拒绝 |

## 为什么 `read` 是等值门禁

`read = 2` 把每个受建模 JSON 条目的 payload 从 deflate 改成 zip `Stored` 中的一帧 zstd，并在
manifest 增加 `codec`/`len_c`/`sha256_c`，`crc` 重新定义为存储 payload 的 CRC。

本构建没有 `read = 1` 的条目 codec。理论上可以写一个旧 codec，但打开到一半才发现条目无法解码，
比清晰的版本错误更糟。因此：

- `read != 2` → `ymodel.unsupported_version`；
- 支持路径是从源格式重新导入，不是直接打开旧归档。

版本探测必须**早于**完整 manifest 解析：只读 `format` 字段就做门禁。否则旧 manifest 会先因缺少
`codec`/`len_c` 报 `ymodel.invalid_document`，破坏标记契约。

## `minor` 是按文档取的

`minor` 不是"本构建能写到多新"，而是"这份文档实际用到了哪一级特性"。普通文档保持低 minor，
老构建才能打开它。特性检查的顺序从高到低，命中即取该级。

| minor | 特性 | 低版本读端会缺什么 |
|---:|---|---|
| 4 | 普通文档（无资源、无 BIM、无参数化） | — |
| 5 | 内嵌资源：`resources/<kind>/<key>`、`tables/resources.json`、`embed_resources` | 资源字节与映射 |
| 6 | **只读遗留档**：BIM 元素/定义，但没有关系表 | 本构建可读；重存写 7 |
| 7 | BIM：元素 `bim` 块、`tables/bim-definitions.json`、`tables/bim-relations.json` | BIM 定义与关系 |
| 8 | 参数行或元素 `params` 绑定：`tables/parameters.json` | 参数表与绑定 |
| 9 | P1 表达式/配置：`neg`/`pow`/`fn`/`if`、`tables/configurations.json` | 表达式节点与配置 |
| 10 | 特征定义：`tables/features.json` | 特征 schema |
| 11 | 上下文关系：`tables/relations.json` | 关系边 |
| 12 | 厂商语义：`tables/vendor.json` | 天正/vendor 行 |
| 13 | `document.json.application_domain` | 文档所属应用域 |
| 14 | 块属性：`cad:AttributeDefinition`、`cad:Insert.attributes` | 属性定义与值 |
| 15 | `cad:Text.mirrored` | 镜像文字标志 |
| 16 | 未使用（原 2D 约束预留） | — |
| 17 | 实体组：`tables/groups.json` | 组表 |
| 18 | 命名视图：`tables/views.json` | 视图表 |
| 19 | 文档材质：`tables/materials.json` | 材质表 |
| 20 | 场景：`tables/scenes.json` | 场景表 |
| 21 | 逐实体柔化角：`render_attributes.soften` | 柔化角 |
| 22 | 文档显示记录：`tables/display.json`（Shadows/Fog） | 显示设置 |
| 23 | 场景可见标签快照：`tables/scenes.json` 行的 `tags` | 场景标签 |
| 24 | 场景阴影/雾快照：场景行 `display` | 场景显示快照 |
| 25 | 逐面材质涂刷：`tables/materials.json` 行的 `faces` | 面涂刷 |
| 26 | 构造参考线：`tables/guides.json` | 参考线表 |
| 27 | 参考线点标记：guide point-only 行 | 点标记 |
| 28 | 场景显式柔化快照：场景行 `soften` | 柔化快照 |
| 29 | 场景柔化清除表：场景行 `soften_cleared` | 清除列表 |
| 30 | guide 样式行：`tables/guides.json` 行 `style` | 颜色/线型样式 |
| 31 | 场景隐藏实体快照：场景行 `hidden` | 隐藏 id 快照 |
| 32 | 剖面：`tables/sections.json`、场景行 `section` | 剖切平面 |
| 33 | 二维约束：`tables/constraints.json` | 2D 关系图 |
| 34 | 轴/坐标尺寸行：`tables/constraints.json` | 轴/坐标驱动 |
| 35 | 终点坐标尺寸行 | 终点驱动 |
| 36 | POINT 坐标尺寸行 | 点驱动 |
| 37 | 装配配合：`tables/mates.json` | 配合图 |
| 38 | 已应用特征历史：`tables/feature-history.json` | 特征历史 |
| 39 | 工程图 BOM 行：`tables/drawing-bom.json` | BOM 行 |
| 40 | BOM 列模板：`tables/drawing-bom-template.json` | 表头/列宽/字高 |
| 41 | 额外 BOM 列：`tables/drawing-bom-columns.json` | 文档级列 |
| 42 | 特征回滚标记：`tables/feature-rollback.json` | 回滚上限 |
| 43 | 跨图纸 BOM 汇总：`tables/bom-rollup.json` | 汇总行 |
| 44 | 焊件结构件：`tables/weldment.json` | 结构件行 |
| 45 | 焊件端盖：`tables/weldment-features.json` | 端盖行 |
| 46 | 焊件角撑板：`tables/weldment-gussets.json` | 板行 |
| 47 | 焊件焊缝：`tables/weldment-welds.json` | 焊缝行 |
| 48 | 焊件型材库：`tables/weldment-profiles.json` | 截面目录 |
| 49 | 焊件切割清单：`tables/weldment-cutlist.json` | 派生清单 |
| 50 | BOM 派生列：`tables/drawing-bom-derived.json` | 公式列 |
| 51 | 焊件端部修剪：`tables/weldment.json` 行 `end_trim` | 斜切端 |
| 52 | 多体回滚标记：`tables/feature-rollback.json` 行 `{target,order}` | 多 target 回滚 |
| 53 | 焊缝符号：`tables/weldment-symbols.json` | 符号行 |
| 54 | 命名 BOM 模板：`tables/bom-templates.json` | 模板行 |
| 55 | 材质行纹理：`tables/materials.json` 行 `texture` | 材质纹理键 |
| 56 | 太阳投射阴影开关：`tables/display.json` 的 `shadows.cast` | 投射阴影请求 |
| 57 | body 的 `kernel_record` sidecar | 精确 pcurve |
| 58 | 导入源视图/图纸/视口：`tables/source-views.json`（仅元数据；带相机的 3D 行链接命名视图） | 项目浏览器源行 |
| 59 | 源视图派生相机/工作平面：`tables/source-views.json` 行的 `view` 块 | 通过 `VIEWSOURCE` 打开 canonical 平面源视图 |
| 60 | 命名视图/场景的平面视图范围：可选 `view_range` 块（top/cut/bottom/depth + crop） | `VIEW RESTORE` / `SCENE RESTORE` 恢复视图范围；旧读取器拒绝未知字段 |
| 61 | 命名视图隐藏实体快照：`tables/views.json` 行可选 `hidden` id 列表 | `VIEW RESTORE` 恢复视图的顶层隐藏集；旧读取器拒绝未知字段 |
| 62 | 点云实体（`cad:PointCloud`）或 `pointcloud` 内嵌资源（`resources/pointcloud/<key>`） | `cad:PointCloud` 几何与内嵌点云字节；旧读取器拒绝未知 class/资源 kind |
| 63 | 布局视口对象化的 `PaperViewport` 行字段：`AcDbViewport` 帧链接（`frame`）、导入 `source_handle`、`locked` 与 `hide_plot` 标志（默认值均省略） | 帧链接与打印/锁定标志；旧读取器拒绝未知视口字段而不是丢弃链接或标志 |
| 64 | 填充边界关联：`cad:Hatch` 可选 `assoc` 块（`paths`：逐环 `loop_index` + 来源实体 `boundaries`） | 记录的来源实体 id；旧读取器拒绝未知字段（省略 = 非关联，保持 pre-64 字段集） |
| 65 | 表格单元格数据格式与状态：`cad:Table` 单元行可选 `format` 对象（`data_type`/`unit_type`/`format_string`）与可选 `state` 整数（`0..=255` 位掩码） | 单元格格式三元组与锁/只读/关联状态位；默认值（General 格式 / `0`）时省略键，保持 pre-65 字段集逐字节一致，旧读取器拒绝未知字段 |
| 99 | 已持久化的 `DRAWVIEW ... ROTATE <deg>` 记录：`tables/drawing-view-rotations.json` 行 `{ layout, layer, degrees, center: [x, y] }`（仅文档至少有一条旋转记录时写出；低于 99 且带该表的归档被旧读取器拒绝） | 重新打开旋转视图后 `DRAWMODELITEMS` 重放的角度与旋转前投影包围盒中心 |

规则：

- 只有文档真的携带某级数据时才写高 minor。例如只内嵌字体、没有 BIM 的文档是 minor 5；
  普通文档是 minor 4。
- 顶层 minor 与常量表由编译期断言和单元测试钉住：新增一级必须同时改常量和测试。
- 低 minor 文档仍可打开。缺省只允许文档化的例外（`cad:Mesh.uvs`/`texture`/`pbr`），其余
  缺字段是错误。
- 低 minor 但携带高 minor 字段的归档（例如 minor 22 的 display 行里出现 `cast`）会被拒绝，
  而不是保留或丢弃该字段。

## 拒绝标记

这些字符串是契约；当前没有进程退出码映射，不要依赖数字退出码：

| 标记 | 触发 |
|---|---|
| `ymodel.unsupported_version` | `format.read != 2` |
| `ymodel.unsupported_minor` | `format.minor > FORMAT_MINOR`，或列出本构建不认识的受建模条目 |
| `ymodel.invalid_document` | 归档畸形：缺条目、哈希/长度/CRC 不符、JSON 非法、键/路径不合规 |
| `ymodel.foreign_entries_unreadable` | 外来条目无法保留 |
| `ymodel.unrepresentable_model` | 写出侧遇到无法回读的 Model key（例如 `LayoutId(0)`） |
| `ymodel.conflict` | 打开后磁盘文件被外部改动 |
| `web.persistence_too_large` | 载体序列化预算超限 |
| `resource.unsupported_kind` | 资源扩展名不在白名单 |
| `resource.invalid_key` | 采集方算出的键与字节不符 |
| `resource.name_conflict` | 两个键声称同一个逻辑名 |
| `resource.unavailable` | 资源读不到 |
| `resource.budget.entry` | 单个资源超过 32 MiB |
| `resource.budget.total` | 资源总量超预算 |
| `resource.conflict` | 上一份归档在同一受建模资源路径上字节不同 |

当前 `.ymodel` 的稳定标记**没有进程退出码映射**。ADR-0037 D13 的 `8` 只是计划；代码里有
`EXIT_CODE_UNSUPPORTED = 8` 常量，但不要据此声称宿主会返回 8。wasm/浏览器本来就没有退出码。
匹配标记字符串，不要匹配退出码。

## 迁移

当前策略是"拒绝 + 重新导入"，不是"读旧代数再升级"：

- `read != 2`：没有旧 codec，重新从源格式导入。
- `minor` 更高：拒绝打开，因为写入器会整片重写，无法保留未知字段。
- `minor` 更低：正常打开；如果文件真的携带该 minor 不建模的字段，按上文的低 minor 检查拒绝。
- 另存为：新 `document_uuid`、保留元素 GUID、新 `database_id`。
- 恢复快照过期（`revision <= saved_revision`）直接丢弃，不用旧快照回滚文档。

ADR-0037 D13 规划的"确定性迁移链 + 历史样本"尚未成为代码路径；不要把它写成已实现。

## 维护者：新增一级特性

新增可持久化特性时，最低限度要同时改这些地方，否则会得到"保存成功但没写"或"读到一半才报错"：

1. **数据层**：在 `cad-domain` / `cad-db` 增加 payload 字段、表行 codec 或 `SemanticGeometry` 变体。
2. **注册表**：如果是新 class，加 descriptor 与 `CLASSES`；字段集必须与 codec 逐项一致。
3. **表**：如果是新 `TableKind`，同时加枚举变体、`table_entry` 映射、store 的表分派与读取镜像。
4. **minor**：在 `crates/cad-store-zip/src/minor/format_minor_plain.rs` 加常量，并在
   `document_minor()` 里加**按文档**的判定；把它接到链式断言与顶层测试。
5. **低版本拒绝**：如果旧 minor 读端会静默丢这个字段，读侧必须在解码后显式拒绝，而不是保留。
6. **测试**：加"写入 → 读取 → 重存"契约测试；如果是 shard/表，补 raw-copy 与确定性测试；
   如果是元素字段，补"低 minor 带该字段被拒"的测试。
7. **文档**：更新本目录的 minor 表与 reference；ADR 记录取舍。
