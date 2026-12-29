# BIM 域 R7：Revit 族载入 `LOADFAMILY` / `LOADFAMILYTYPE`（2026-12-30）

本轮实现官方“载入族”能力：从 `.rfa` / `.rft` 读取 `PartAtom` 族元数据，把有名字的族类型
合并进当前文档的 `tables/bim-definitions.json`（`BimDefinition::Type`），供项目浏览器 /
族面板 / 属性面板使用。不新增持久表，不抬高 `.ymodel` minor。

## 1. 命令与入口

| 命令 | 语法 | 行为 |
|---|---|---|
| `LOADFAMILY` | `LOADFAMILY <path.rfa|rft>` | 读取族的全部有名字类型，确定性地插入 / 更新到文档定义表 |
| `LOADFAMILYTYPE` | `LOADFAMILYTYPE <path.rfa|rft> <type-name>` | 只处理名字与 `<type-name>`（trim 后精确相等）的第一个类型 |

两者都是 `ExtendedCommandId` 命令（`LoadFamily` / `LoadFamilyType`），Work-only，已进入
Rust `COMMAND_TABLE` / `ARGUMENT_SELECTORS` 与前端 `ARGUMENT_COMMANDS` / `BIM_COMMANDS` /
`COMMAND_CATALOG` / `HOST_NAMES` 镜像。frontend 保留 tail 大小写（路径 + 类型名）。

### 语法与 split

- `LOADFAMILY`：整个 trim 后参数即路径；必须非空、无控制字符、扩展名 `.rfa`/`.rft`（大小写不敏感）。可含空格。
- `LOADFAMILYTYPE`：路径也可含空格；按**空白边界**寻找最短前缀，其末尾以 `.rfa`/`.rft`
  结尾（大小写不敏感），该前缀为路径，剩余 trim 后为类型名；类型名可含空格，必须非空。
  整个参数不得含控制字符。类型名按 trim 后精确匹配（不折叠大小写）。

## 2. 会话层（`cad-ui-core`）

`session/load_family.rs`：

1. 解析语法（`parse_load_family_argument` / `parse_load_family_type_argument`）。
2. Work 模式授权（`authorize`）；Viewer 模式按既有 `PermissionDenied` 拒绝。
3. 通过 `HostResources::read_named_file` 读取文件（会话保持无文件系统依赖；wasm / 无
   文件系统载体走 trait 默认 `Unavailable`）。
4. 记录命令日志（`LOADFAMILY` 或 `LOADFAMILYTYPE`），把字节与参数装入
   `CommandPayload::LoadFamily(LoadFamilyCommand { path, bytes, type_name })` 交给
   `cad-app`。
5. 成功后设置外部状态行 `LOADFAMILY|LOADFAMILYTYPE: loaded family metadata from <path>` 并清除错误；
   失败把原因同时写入状态行与 `cad_status.error`。

### 稳定拒绝

| marker | 触发 |
|---|---|
| `loadfamily.path` | 语法不合法（缺 path、扩展名非 `.rfa`/`.rft`、控制字符、缺 type-name 等） |
| `unsupported-runtime: loadfamily` | 宿主无 user-named 文件系统（`NamedFileError::Unavailable`） |
| `loadfamily.read: cannot read <path>: <reason>` | 文件不存在 / 不可读 / 超宿主读取上限 |
| `loadfamily.parse` | 不是合法 CFB / 不是可读族 / PartAtom 类型表不可读；或克隆构建未编译 `formats-rvt`（`unsupported-runtime: loadfamily`） |
| `loadfamily.empty` | 解析成功但没有有效类型行（无命名类型，或全部类型名超 BIM 字符串预算） |
| `loadfamily.type_missing` | `LOADFAMILYTYPE` 请求的类型名在族的不存在 |
| `loadfamily.payload` | IPC 直接调用但缺少 `CommandPayload::LoadFamily` |

所有失败都零写入、零 revision、零 undo、零 history。

## 3. 解析层（`cad-connector-rvt`）

- `family::read_family_bytes(bytes, limits)`：用与 RVT 导入相同的 `OpenLimits` 打开
  CFB，只读 `PartAtom`（`rvt` 0.31 的 `PartAtom::family_types()`），不运行几何导出。
  `rvt::research::native_family_types` **未作为 fallback**：它不提供族名、分类/分类法或
  Revit 打印的参数值/单位，无法诚实构造本 schema 的 `Family`/元数据 psets；无 `PartAtom`
  的族按 `loadfamily.parse` 拒绝（报告为未实现边界）。
- `semantics/family.rs::map_family`：沿用 RVT 导入的同一映射。`category` 取
  `categories` 第一个非空项；若 `categories` 全空，取 `taxonomies` 第一个非空
  `label`，否则其 `term`（本轮补充）。

## 4. 定义 schema

`cad-app`（`app_load_family.rs`，仅 `formats-rvt` feature）用
`cad_connector_rvt::RvtSemantics::from_family` 把选中的族类型映射为：

- `id`：`type:rvt-family:<family-name>:<type-name>`（确定性）；同一族内重名类型依次加
  `#0`、`#1`…（`###` 由 connector 的既有 `family_type_id` 规则生成）；`LOADFAMILYTYPE`
  选中重名时取文件顺序第一项。
- `name`：类型名。
- `class`：`Some("FamilyType")`。
- `category`：第一个非空 category / taxonomy label / taxonomy term（见上）。
- `psets`：
  - `Family`：`Name`（族名）、`Categories`（`", "` 连接）、`OmniClass`（存在时）、
    `Taxonomies`（`term: label`，`"; "` 连接，存在时）。
  - `Revit Type Parameters`：每个类型参数的文本值（Revit 打印原样，如 `800.00`）。
  - `Revit Type Parameter Metadata`：`<name>.displayName` / `.typeOfParameter` /
    `.units` / `.kind`（非空时）。
  - 沿用 `BIM_MAX_*` 预算：超预算的条目被 connector 计数丢弃，不截断字符串。
- `source`：`BimSource { connector: "rvt", document_id: None, id: Some("<family>:<type>"),
  native_id: None }`。
- `evidence`：`BimEvidence::Declared`（PartAtom 显式声明每个值）。

这些行正是 `CadBimFamilyStatus::from_database`（`Family/Name` 文本）分组到
`cad_status.bimFamilies` 的数据来源，且 `Family` pset 之外的参数会出现在类型参数列表/属性面板。

## 5. 合并语义（masks）

命令读取当前定义表，逐行处理：

| 既有状态 | 动作 | 诊断计数 |
|---|---|---|
| 同 id 不存在 | 插入 | `added += 1` |
| 同 id 已存在且整行不同 | 整行替换 | `updated += 1` |
| 同 id 已存在且整行相同 | 保留 | `skipped += 1`（unchanged） |
| 解析阶段无名字类型被跳过 | 不发明类型 | `LOADFAMILY` 时 `skipped += skipped_unnamed_types` |
| 选中类型因超预算未生成行 | 不写入 | `skipped += selected_count - mapped_count` |

`LOADFAMILY` 诊断 `loadfamily.applied` 文本示例：
`LOADFAMILY: family \`Family A\` from <path>: 2 added, 0 updated, 1 skipped; types: [Type A, Type B]`。
`LOADFAMILYTYPE` 的 `skipped` 只统计被选中的那一个类型（不把未选中的其他类型计入）。

### 幂等 / 无变化

若 `added == 0 && updated == 0`：仍成功返回 `loadfamily.applied`（附 `(no document change)`，
含 skipped 数），但**不写表、不开事务、不抬 revision、不记 undo**（避免“空变更”占用
撤销步；与 `DESIGNTABLEIMPORT` 的 no-op 策略一致）。

## 6. 事务 / 撤销 / 持久化

- `cad-db` 新增 `BimDefinitionsPatch { before, after }` 与
  `DrawingDatabase::apply_bim_definitions(next, transaction, reason)`：校验完整定义表
  （形状、预算、编码长度、元素 level/type/material 引用），一次写入 = 一个 revision，
  `ChangeScope.tables` 标记 `TableKind::BimDefinitions`；相同表按
  `bim.definitions.no_change` 拒绝。`BimDefinitions::upsert` 支持同 id 替换。
- `cad-history` 新增 `DrawingHistoryStep.bim_definition_patches` 独占 lane：
  一步 undo record 只能携带恰好一个前后不同的整表 patch，不允许与实体/其他表 lane 混合，
  不可合并；字节预算把两侧表全部字符串计入。
- `cad-app` 的 `bim_definition_replay` 在 `apply_drawing_patches` 开头分流：
  undo 应用 `before`，redo 应用 `after`，都走同一个 `apply_bim_definitions`。
- 持久化沿用既有 `tables/bim-definitions.json` 与现有 snapshot 编解码，**不需要新
  `.ymodel` minor**，旧档仍可读。

## 7. feature / 架构

- 解析依赖 `cad-connector-rvt` 仅在 `cad-app` 的 `formats-rvt`（默认 `formats-all`）下编译；
  `cad-ui-core` 不直接依赖 connector。无 `formats-rvt` 的 slim 构建（Web wasm）编译通过，
  并在运行时按 `unsupported-runtime: loadfamily` 显式拒绝。
- `cad-ui-core` 的 `[dev-dependencies]` 仅为测试启用 `cad-app` 的 `formats-rvt`（不进入
  共享/wasm 图）；会话测试通过真实命令入口与合成 CFB fixture 验证解析路径。
- 未改依赖版本、未加 Cargo patch、未改 `Cargo.lock` 依赖集合（`cfb` 已是 connector 依赖）。

## 8. 前端接线状态

已完成（命令路径）：

- `apps/desktop-ui/src/commands/argument-extras-grammar.ts`：`isLoadFamilyPathArgument` /
  `isLoadFamilyTypeArgument`。
- `apps/desktop-ui/src/commands/argument-commands.ts`：`ARGUMENT_COMMANDS` 末尾追加两项。
- `apps/desktop-ui/src/commands/command-text.ts`：`CASE_PRESERVING_ARGUMENTS` 追加两项，
  保留路径与类型名大小写。
- `apps/desktop-ui/src/commands/command-domains.ts`：`LOADFAMILY`/`LOADFAMILYTYPE` 归 BIM 域。
- `apps/desktop-ui/src/commands/catalog-extended.ts`：catalog 行复用已有
  `bim.item.load_family` / `bim.item.load_family_type`（不新增 i18n 键）。
- `apps/desktop-ui/test/helpers-host-names-a.ts`：主机词表镜像追加两项；6 个
  `ARGUMENT_COMMANDS` 快照测试同步（365→367，末尾 `LOADFAMILYTYPE`）。
- 新前端测试 `apps/desktop-ui/test/bim-r7-loadfamily.test.ts`。

**ribbon 仍未由 pending 改 live**（`bim.load_family` / `bim.load_family_type` 继续在
`bim-tabs.ts` 作为 pending，`fixtures/revit-2024-bim.json` 的 `pendingTools` 保持原样）：
当前没有带路径输入 / 文件选择器的 BIM 族面板，直接改 live 的裸命令会只走到
`loadfamily.payload` 拒绝。后续改 live 的精确清单：

1. 在 BIM Library 面板增加复用键的路径/文件选择入口（可用 `files/pick-file.ts` 的
   `pickFile`，过滤 `.rfa`/`.rft`），构造 `LOADFAMILY <path>` /
   `LOADFAMILYTYPE <path> <type>` 经 `runCommand`/唯一 IPC 入口派发；不得新增 i18n 键
   （标签复用 `bim.item.load_family` / `bim.item.load_family_type`，其余提示若需新文案需先
   批准）。
2. `bim-tabs.ts` 两行改 `{ ..., command: 'LOADFAMILY' }` /
   `{ ..., command: 'LOADFAMILYTYPE' }`，移除 `pending(...)`；
   `fixtures/revit-2024-bim.json` 的 `pendingTools` 移除两项。
3. `plugins/ai-agent/src/domains/command-ownership.ts`（子模块未初始化，本次跳过）镜像
   `LOADFAMILY`/`LOADFAMILYTYPE` 到 `bim` 域；并同步相关注册测试
   （新增 R7 registry 测试或扩展现有 `bim-r*-registry`）。

## 9. 未验证 / 阻塞点

- 本轮子代理按约束**未执行**任何 cargo/npm 编译或测试命令；验证记录见
  `docs/validation-bim-r7-loadfamily-2026-12-30.md`（全部 NOT RUN）。
- **真实 `.rfa` 大文件读取上限**：会话按契约走 `HostResources::read_named_file`，原生平台
  该通道上限为 `NAMED_FILE_MAX_BYTES = 1 MiB`（`cad-platform/src/named_file.rs`）。真实
  族文件常大于 1 MiB，会按 `loadfamily.read: ... over ...` 拒绝；这是宿主通道的既有限制，
  不是解析失败。若需支持大族，应新增/复用有更大显式上限的宿主读通道（如
  `read_named_drawing_file`）并保持无文件系统载体 `unsupported-runtime: loadfamily`；
  本轮未改宿主 trait 以免越界。
- 无 `PartAtom` 的非 PartAtom 族（仅 `FamilyTypeTable`）未实现 fallback（原因见 §3）。
- `plugins/ai-agent` / `plugins/tch` 子模块未初始化，插件镜像跳过。
- 真实 Autodesk 族样本的字段覆盖、非 ASCII 名称、`rvt` 解析差异未在真实样本上验证。
