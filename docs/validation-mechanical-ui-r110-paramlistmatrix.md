# 第 110 轮机械设计域：`cad_param_list` 每配置有效参数单元（Design Table 数据源）

全部验证 **NOT RUN**（本 lane 只编辑源码、测试与文档，由主控统一运行）。

## 契约：wire 结构（additive，无 schema/minor）

`cad_param_list` 的 host-read 答案在每条参数行上新增 `configs` 数组：

```jsonc
{
  "kind": "paramList",
  "active": "Small",              // 活动配置名，或 null（基表）
  "configurations": [
    { "name": "Base",  "parent": null,   "description": "", "active": false,
      "overrides": 1, "suppressed": 0 },
    { "name": "Child", "parent": "Base", "description": "", "active": true,
      "overrides": 1, "suppressed": 0 }
  ],
  "rows": [
    { "seq": 1, "name": "r", "kind": "length", "unit": "mm",
      "value": 12.0, "status": "overridden",
      "configs": [
        { "name": "Base",  "value": 12.0, "status": "overridden" },
        { "name": "Child", "value": 12.0, "status": "overridden" }
      ] }
  ],
  "total": 1
}
```

- 新结构 `ParamConfigCell { name: String, value: f64, status: String }`，host
  （`cad_host::param::ParamConfigCell`）与 wire（`cad_ui_core::param::ParamConfigCell`，
  经 `cad_ui_core` 重导出）同名同形；wire 侧 serde camelCase（字段本身全小写，序列化为
  `name` / `value` / `status`）。
- 每个 `ParamListRow` 新增 `configs: Vec<ParamConfigCell>`（wire `configs` 数组）。
  **顺序恒等于 `configurations` 数组顺序**（`ParamConfigTable::rows()` 的名称序，
  `BTreeMap` 字典序）；无配置时是 `[]`。
- wire `ParamListRow.configs` 带 `#[serde(default)]`：旧 host 答案缺 `configs` 字段时
  解码为 `[]`，不报错（同时保留既有 `configurations[].description` 的
  `#[serde(default)]`）。
- 没有新命令名 / CommandId / IPC 通道；host-read 仍走既有 `{ "kind": "paramList" }`
  （`cad_param_list` shared host-read row）。不新增 `cad-db` 表、不改
  `tables/parameters.json` / `tables/configurations.json` 的 schema，不升 `FORMAT_MINOR`。
- 前端 lane `designtableui` 按同一契约读取 `rows[].configs`：列名/顺序取自
  `configurations`，单元格取 `configs` 同序的 `{ name, value, status }`；本 lane 不改任何
  TS/TSX 文件，不写 i18n 文案。

## value / status 语义（以 `cad_domain::param::resolve_active` 为准）

host `HostCore::param_list()` 对**每一个**配置名 `name`（`database.param_configs().rows()`
顺序）独立调用：

```rust
let (table, column_status) =
    param::resolve_active(database.parameters(), database.param_configs(), Some(&name))?;
let values = param::evaluate_table(&table)?;
```

再按基表行（`database.parameters().rows()`）为每行取该列的值与状态：

- `status` 判定与主行相同：`column_status.suppressed` 含该 seq → `"suppressed"`；
  否则 `column_status.overridden` 含该 seq → `"overridden"`；否则 `"inherited"`。
- `value = values.get(seq).map(|v| v.value)`；suppressed 行不在 effective 表里，回退到
  `param::evaluate_table(database.parameters())` 的基表值（每个需要 suppressed 回退的列
  才求值一次），基表也不能求值时为 `0.0`（与主行 suppressed 回退语义一致）。
- **父配置继承**：`resolve_active` 的 `ConfigStatus.overridden` 是**整条父链**覆盖的 seq
  集合（`crates/cad-domain/src/param/config.rs` 368–419 行：沿 `chain` 逐层插入
  `status.overridden`，子覆盖还会把该 seq 从 `suppressed`/`inherited` 移除）。因此：
  - 父配置覆盖 `r`、子配置不覆盖 `r` → 子配置的 `r` cell **value 来自父覆盖**，
    `status` 为 `"overridden"`（不是 `"inherited"`）；测试已按此断言。
  - 子配置自己覆盖的参数为 `"overridden"`；父覆盖被子覆盖时取子值，仍
    `"overridden"`。
  - 父链抑制的参数为 `"suppressed"`，value 回退基表值。
- **cells 与活动选择无关**：每列始终按该配置名自身的父链解析。`active` 只影响主行
  （`rows[].value/status`）与 `configurations[].active`；激活某配置时，对应列的 cell
  与主行 value/status 必然一致，切换配置不会改变任何 `rows[].configs`。
- 空答案：无文档时既有 `ParamList::default()` 不变（`active: None`、`rows: []`、
  `total: 0`、`configurations: []`）；有文档但无配置时 `configurations: []` 且每行
  `configs: []`。

## 错误传播

- 每列调用 `param::resolve_active` 与 `param::evaluate_table` 失败时，以
  `CadError::InvalidInput(format!("{}: {}", error.code(), error.detail()))` 从
  `HostCore::param_list()` 返回，文本形状与 `cad-db` 的 `to_cad(ParamError)` 一致
  （稳定 `param.*` 标记保留）。活动配置路径仍走既有的 `database.param_config_status()?`
  / `database.param_values()?`。
- 这意味着一个**非活动**配置若解析/求值失败，也会让 `cad_param_list` 以 `param.*` 错误
  返回（cells 必须能对每个配置求值，不能静默留空）；这是本轮明确的契约：不伪装成功、
  不返回半张表。

## 改动文件

- `crates/cad-host/src/param.rs`
  - 新增 `ParamConfigCell`；
  - `ParamListRow` 新增 `configs: Vec<ParamConfigCell>`；
  - `HostCore::param_list()` 对每个配置独立解析/求值并填 cells；
  - 新增本地 `param_error(ParamError) -> CadError`（<code>: <detail>）。
- `crates/cad-ui-core/src/param.rs`
  - 新增 wire `ParamConfigCell`；
  - `ParamListRow` 新增 `#[serde(default)] configs`；
  - `ParamListResponse::from_host` 映射 cells；
  - 文档更新 wire shape 示例与 cells 语义。
- `crates/cad-ui-core/src/lib.rs`
  - 重导出 `ParamConfigCell`（与 `ParamConfigRow` / `ParamListRow` 同处）。
- `crates/cad-host/src/tests/param_list.rs`
  - 夹具重构为 `param_database_with_configs(configs, active)` + `core_for_database`
    （原 `mix` 配置与断言保留）；
  - 既有断言同步 `configs` 字段；
  - 新增场景测试（见下）。
- `crates/cad-ui-core/src/host_read/tests.rs`
  - `ParamListRow` 构造补 `configs`；断言 wire `rows[0].configs[0]` 的
    `name/value/status` 形状；扩展旧 JSON 兼容测试：缺 `configs` 仍解码为 `[]`。
- 未改 `cad-db`（无需只读 helper：`database.parameters()` / `param_configs()` 与
  `cad_domain::param::resolve_active` / `evaluate_table` 已满足只读投影）；未改
  `ids.rs` / `command_payload.rs` / `cad-app` / 前端 / i18n。

## 测试（源码，未运行）

`crates/cad-host/src/tests/param_list.rs`：

- `the_base_table_lists_every_row_as_inherited`（既有，更新）：无活动配置但存在 `mix`
  时，`r`/`q`/`s` 的 cell 分别为
  `("mix","overridden",5.0)`、`("mix","inherited",10.0)`、`("mix","suppressed",7.0)`；
  cells 不依赖活动选择。
- `the_active_configuration_marks_overridden_inherited_and_suppressed_rows`（既有，更新）：
  激活 `mix` 后主行与对应 cell 的 `(value, status)` 一致。
- `no_document_answers_an_empty_list`（既有，不变）：无文档空回答。
- `no_configurations_list_empty_config_cells`：无配置 → `configurations == []` 且每行
  `configs == []`。
- `one_configuration_cells_project_override_and_inherited_values`：单配置 `small`
  覆盖 `r=12`（基值 20）→ `r` cell `overridden/12.0`，`q`/`s` cell
  `inherited/10.0`、`inherited/7.0`。
- `a_child_cell_inherits_the_parent_override_with_overridden_status`：
  `Base` 覆盖 `r=12`；`Child`（`parent = Base`）覆盖 `q=30`：
  - `Base` 列：`r overridden 12`、`q inherited 10`、`s inherited 7`；
  - `Child` 列：`r overridden 12`（继承父覆盖值且 status 按 `resolve_active` 为
    `overridden`）、`q overridden 30`、`s inherited 7`；
  - 列顺序与 `configurations` 一致（`Base`、`Child`）。
- `activating_a_configuration_matches_its_cell_and_leaves_cells_unchanged`：分别激活
  `Base`/`Child`，主行与对应列 cell 相等；激活前后所有 `rows[].configs` 完全相同。
- `configuration_cells_follow_the_table_after_rename_and_delete`：`rename("Base","Alpha")`
  后 `configurations` 与 cells 名称/顺序跟随为 `Alpha`、`Child`（`Child` 仍继承
  `Alpha` 的 `r=12`）；`remove("Child")` 后只剩 `Base` 一列且每行 1 个 cell。
- suppressed cell 说明：仓库没有 `CONFIGSUPPRESS` 命令行写路径（`ParamConfig::suppress`
  无 typed 命令入口）；按任务允许的「直接构造 drawing」方式，夹具用域 API
  `mix.suppress(ParamSeq(3))` 构造，已覆盖 suppressed cell 的值回退与状态。

`crates/cad-ui-core/src/host_read/tests.rs`：

- `a_parameter_list_answer_round_trips_with_its_kind`（更新）：序列化后
  `rows[0].configs[0].name == "mix"`、`value == 5.0`、`status == "overridden"`；
  缺失 `configs` 的旧答案解码后 `rows[0].configs.is_empty()`。

## 主控验证命令（全部 NOT RUN）

```bash
cargo test -p cad-host param_list --locked
cargo test -p cad-ui-core a_parameter_list_answer_round_trips_with_its_kind --locked
cargo test -p cad-ui-core param --locked
cargo check -p cad-host --all-targets --locked
cargo check -p cad-ui-core --all-targets --locked
cargo fmt --all -- --check
python3 scripts/check-file-size.py
python3 scripts/check-architecture.py
python3 scripts/check-i18n.py
```

## 边界与证据

- 本 lane **未运行**任何 `cargo test` / `cargo build` / `cargo check`、`npm test` /
  `npm run build`、`npx tsc` 或截图命令；以上测试与门禁全部为 **NOT RUN**。
- 本改动是 host-read 派生投影（additive）：无数据库写入、无事务/撤销改动、无
  `.ymodel` 格式变化、无 `FORMAT_MINOR` 变化、无 CommandId/payload 变化。
- 前端 `designtableui` lane 负责按本契约更新 TS 类型与 Design Table 面板；本 lane 未改
  `apps/desktop-ui`。UI 视觉/真机/性能 NOT VERIFIED。
- 性能：每个配置一次 `resolve_active` + `evaluate_table`（以及需要时一次基表回退求值），
  按配置数线性；合成规模测试未运行。
