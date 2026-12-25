# 第 101 轮机械设计域：配置描述（`.ymodel` minor 82）

全部验证 **NOT RUN**（本次 lane 只编辑源码、测试与文档，由主控统一运行）。

## 语义

- SolidWorks ConfigurationManager 的配置属性 **Description** 是自由说明文字，随文档保存。
  本轮把它落为 `tables/configurations.json` 行上的可选 `description` 字符串：它只是元数据，
  **不**参与参数求值、覆盖/抑制计数或激活选择，也不改变派生几何。
- 领域模型 `cad_domain::param::ParamConfig` 新增 `pub description: String`（默认空串）。
  `ParamConfig::new` 初始化空串；新 `set_description(&mut self, text: &str)`：
  - 先拒绝控制字符（`char::is_control`，含换行/制表）→ `param.config_description`；
  - 再 trim，UTF-8 字节数上限 256（`PARAM_MAX_CONFIG_DESCRIPTION_BYTES`）超限 →
    `param.config_description`；
  - 空串（或纯空白）= 清除，存空串。
  - `ParamConfig::validate` 也校验描述的控制字符与长度（绕过 setter 直接赋值同样被拒绝）。
  - `ParamConfigTable` 新增 `get_mut(&mut self, name)`，既有 API 不变；配置表重命名保留描述。
- 命令语法：`-PARAMETERS CONFIGDESC <name> [<description...>]`
  - 大小写不敏感；`<name>` 是单个裸 token 或双引号 token（带空格名称必须引号）；
    描述是名称之后的**剩余 tail 整体 trim**，可含空格、可为空（空 = 清除）；双引号在描述里是
    普通字符（原始 tail）。
  - 缺 name、空引号 name、未闭合引号 name、name/描述含控制字符 → 语法拒绝
    （沿用 `-PARAMETERS` 现有 `param.invalid_value` / `unsupported CAD command` 风格）。
  - 未知配置名由宿主以 `param.unknown_config` 拒绝；描述超长/控制字符（若绕过语法）由宿主以
    `param.config_description` 拒绝。**active 配置也可设描述**（元数据，不做活跃限制）。
  - 成功写入走 `CommandId::Param`（不新增命令 id）：`ParamOp::ConfigDesc { name, description }`。
    与 `CONFIGNEW/CONFIGRENAME/CONFIGDELETE` 相同：`param_config_edit` 走
    `apply_param_config_table`，一次 revision + 仅 `TableKind::Configurations` 的 ChangeSet，
    **不可撤销**（配置表暂无 history patch 类型）；无实际变化时不 bump revision。
  - 前端本地语法 `isDashParametersArgument` 接受 `CONFIGDESC <name> [<tail>]`（描述为原始 tail，
    不要求引号配平）；控制字符拒绝；空引号 name 拒绝。
  - 前端 builder `configDescriptionCommand(name, description)`：
    name 复用 `paramTargetToken`（trim、含引号/换行拒绝、空白加引号）；描述 trim，
    空/纯空白产出清除形式（只有 name）；name 或描述含控制字符 → `null`；
    描述中的双引号作为字面 tail 保留。

## 持久化（`tables/configurations.json`，minor 82）

- `crates/cad-db/src/snapshot/configurations.rs`：
  - 写：`description` 仅在非空时写入行（空串省略键）；不改变既有 `name`/`parent`/`overrides`/
    `suppressed` 的必需键形状。
  - 读：`description` 键可选；缺失 = 空串；类型非字符串 →
    `tables/configurations.json row N: description: expected a string`；控制字符/超长 →
    `tables/configurations.json row N.description: param.config_description: …`。
  - 编码前/解码后仍走 `ParamConfigTable::validate`，所以写侧也拒绝自身读侧会拒绝的畸形描述。
  - `build/from_snapshot*.rs` 与 `build/snapshot_*.rs` 都经这两个中心 codec，无需逐文件补字段；
    `apply_param_config_table.rs` 通过 `next.validate` 自动获得描述校验。
- minor **82**：
  - `crates/cad-db/src/snapshot/config_descriptions_tier.rs`（新）：
    `DocumentSnapshot::has_config_descriptions()` = 任一 configuration 行有非空 `description` 字符串。
  - `crates/cad-store-zip/src/minor/format_minor_plain.rs`：
    `FORMAT_MINOR_CONFIG_DESCRIPTIONS = 82`；编译期断言
    `FORMAT_MINOR_CONSTRUCTION + 1 == FORMAT_MINOR_CONFIG_DESCRIPTIONS`；
    `document_minor` **最前面**判定 `has_config_descriptions()` → 82，其次 construction 81、
    drawing revisions 80…。
  - `crates/cad-store-zip/src/read/max_entry_bytes.rs`：读 gate 在 minor < 82 且带非空
    configuration `description` 时以 `ymodel.unsupported_minor` 拒绝。
  - `crates/cad-domain/src/ymodel/mod.rs`：`FORMAT_MINOR` 81 → **82** 并补 `82` 注释段。
  - `crates/cad-store-zip/src/minor.rs`：顶层档位断言改为
    `FORMAT_MINOR_CONFIG_DESCRIPTIONS == ymodel::FORMAT_MINOR`、
    `FORMAT_MINOR_CONSTRUCTION == 82 - 1`；导出新常量；文档表补 82 行。
  - `crates/cad-store-zip/tests/archive/archive_two_writes_of_one_snapshot_are_byte_identical.rs`：
    固定值 81 → 82，说明文字补 `configuration descriptions to 82`。
  - 新增 `crates/cad-store-zip/tests/config_description_minor.rs`：带描述写 82 重开保留并往返；
    仅配置无描述保持 minor 9、普通文档保持 minor 4；minor 81 带描述被
    `ymodel.unsupported_minor` 拒绝；minor 81 无描述仍可打开。

## 状态读取（`cad_param_list`）

- `crates/cad-host/src/param.rs`：`ParamConfigRow` 加 `pub description: String`，由
  `ParamConfig.description` 投影。
- `crates/cad-ui-core/src/param.rs`：wire `ParamConfigRow` 加
  `#[serde(default)] pub description: String`（旧宿主缺字段解码为 `""`）；序列化/反序列化
  往返携带该字段。
- `apps/desktop-ui/src/params/params.ts`：`ParamConfigRow` 加 `readonly description: string`；
  `parseParamListAnswer` 缺字段/非字符串 → `''`（沿用现有宽松默认风格，不丢整行）。

## UI（ConfigurationManager）

- `apps/desktop-ui/src/domains/mechanical/ConfigurationManager.tsx`：
  - 非空描述在行内显示（带 `title` 完整文本与 i18n `aria-label`）。
  - 每行新增“编辑描述”入口：内联输入（预填当前 `config.description`）+ 保存/取消；
    Enter 保存 / Escape 取消。保存调用
    `configDescriptionCommand(name, descriptionValue)`，经既有 `send(...)` + `cad_command`
    漏斗，成功后 `load()` 重读 `cad_param_list`，从不本地打补丁。
  - 空文本提交 = 清除描述。宿主拒绝原文显示在既有 `error` 状态；本地 `null` 命令（控制字符等）
    显示新键 `configurations.invalid_description`。
  - 不新增 IPC 通道、不新增命令 id；激活/新建/重命名/删除/Tree Order 行为不变。
- i18n 双目录成对新增：
  `configurations.description`、`configurations.edit_description`、
  `configurations.description_placeholder`、`configurations.invalid_description`；
  既有 `configurations.*` 键未改。

## 测试新增/更新（源码，未运行）

- `crates/cad-domain/src/param/config/tests.rs`：描述 trim/空清除、控制字符/超长拒绝且不改原值、
  精确 256 字节可存、绕过 setter 的 `validate` 拒绝。
- `crates/cad-db/src/snapshot/configurations/tests.rs`：描述往返与空串省略键；非字符串/控制字符/
  超长读拒绝；写侧拒绝畸形描述。
- `crates/cad-store-zip/tests/config_description_minor.rs`：见上。
- `crates/cad-host/src/tests/param_list.rs`：`cad_param_list` 投影 `description`。
- `crates/cad-ui-core/src/host_read/tests.rs`：wire 字段序列化、旧宿主缺字段默认空、往返。
- `crates/cad-ui-core/src/session/tests/tests_param/circle.rs`：`CONFIGDESC` 语法成功/拒绝
  （裸 name、引号 name、带空格描述、空清除、控制字符、缺/空 name、未闭合引号），
  会话级设置/清除/未知配置 `param.unknown_config`/超长 `param.config_description` 且拒绝时不写入；
  未知选项 reason 列出 `CONFIGDESC`。
- `apps/desktop-ui/test/parameters.test.ts`：`configDescriptionCommand` 精确拼写与控制字符拒绝；
  `isDashParametersArgument` 的 `CONFIGDESC` 准入与拒绝；`parseParamListAnswer` 的
  `description` 读取/缺省/非法类型回退。
- 新增 `apps/desktop-ui/test/mechanical-configuration-description.test.ts`：builder、语法、
  解析、面板源级断言（读 `config.description`、编辑 UI、经既有漏斗、无新 IPC/命令名、
   相对导入后缀、无 CJK、i18n 双目录键值与 copy、相关文件 ≤1000 行）。
- `apps/desktop-ui/test/mechanical-configuration-order.test.ts`：既有断言按新事实核对后仍成立
  （`cad_*` 字面量仍仅 `'cad_command'`、无 CJK、无新 IPC、文件 ≤1000 行），无需改断言文本。

## 主控验证命令（全部 NOT RUN）

```bash
cargo test -p cad-domain param::config --locked
cargo test -p cad-db snapshot::configurations --locked
cargo test -p cad-store-zip --test config_description_minor --locked
cargo test -p cad-store-zip --test archive --locked
cargo test -p cad-store-zip minor --locked
cargo test -p cad-host param_list --locked
cargo test -p cad-ui-core the_typed_configdesc_line_sets_and_clears_a_description --locked
cargo test -p cad-ui-core the_configuration_description_grammar --locked
cargo test -p cad-ui-core host_read --locked
cargo test -p cad-app param_configuration --locked
(cd apps/desktop-ui && node --test test/mechanical-configuration-description.test.ts test/parameters.test.ts test/mechanical-configuration-order.test.ts)
python3 scripts/check-i18n.py
python3 scripts/check-file-size.py
python3 scripts/check-architecture.py
cargo fmt --all -- --check
```

## 证据边界

- 本 lane **未运行**任何 cargo test/build/check、npm test/build、tsc 或截图命令；上述测试与门禁
  全部为 **NOT RUN**，由主控执行。
- 未改依赖、未加 Cargo patch；未新增 `CommandId`；`crates/cad-app/src/command_id/ids.rs` 与
  `crates/cad-app/src/command_payload.rs` 未改。配置描述在 ConfigurationManager 的渲染/交互
  视觉证据 NOT VERIFIED（本文件只登记纯源码契约与合成测试）。
