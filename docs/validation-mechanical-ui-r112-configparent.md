# 第 112 轮机械设计域：配置父链编辑（CONFIGPARENT）

全部验证 **NOT RUN**（本 lane 只编辑源码、测试与文档，由主控统一运行）。

## 语法与语义

- 新增 `-PARAMETERS CONFIGPARENT <config> <parent|NONE>`（3 个 token）：
  重设一个已存在命名配置的父配置（`tables/configurations.json` 行 `parent` 字段）。
  - `<config>` 与 `<parent>` 各为一个 token，带空格的名称用双引号（与 `CONFIGSET` /
    `CONFIGSUPPRESS` 相同的 `take_token` 规则）；配置名非空、不含控制字符，否则
    `param.invalid_value`。
  - 裸 `NONE`（大小写不敏感）清除父配置；双引号 `"NONE"` 视为名为 `NONE` 的字面配置名
    （与存储名称精确匹配规则一致）。
  - 缺参 / 多参 / 空引号 / 未闭合引号 / 控制字符 → `param.invalid_value`（会话层统一转成
    既有 `unsupported CAD command` 拒绝文本）；与 `CONFIGSET` / `CONFIGSUPPRESS` 一致。
  - 未知 `<config>` → `param.unknown_config`；未知 `<parent>` → `param.unknown_config`
    （消息形状与 `ParamConfigTable::validate` 的 `names unknown parent` 一致，也与
    `CONFIGNEW <name> PARENT <unknown>` 的错误码一致）。
  - 自引用（`CONFIGPARENT Base Base`）→ `param.config_cycle`
    （`configuration "Base" is part of a parent cycle`），与 `CONFIGNEW Base PARENT Base`
    经整表校验得到的码/消息形状一致。
  - 环（把配置的父设为它的某个后代）→ `param.config_cycle`。`param_config_edit` 在写入前沿
    新 parent 的父链逐级上行，若遇到被编辑配置就拒绝（表原本无环，新环必经过被编辑行）；
    `ParamConfigTable::validate` 仍是写入时的兜底。拒绝发生在 `set_parent` 之前，零写入。
- 领域层（`crates/cad-domain/src/param/config.rs`）：
  - 新增 `ParamConfig::set_parent(&mut self, parent: Option<String>) -> Result<(), ParamError>`：
    `Some(name)` 复用 `validate_name` 的规则（非空、`PARAM_MAX_NAME_BYTES` 预算，失败
    `param.invalid_value`）；`name == self.name` 以 `PARAM_CONFIG_CYCLE` 拒绝（避免把行设为
    自身祖先）；`None` 清除。拒绝时保留旧父链。父配置是否存在、长链是否成环属于表级校验
    （`ParamConfigTable::validate`），setter 不读其他行，与既有 `with_parent` 分工一致。
  - 继承语义（`resolve_active` / `Status`）**未改**：沿父链自顶向下应用 override/suppression，
    子覆盖父；`CONFIGPARENT` 只移动链上的边。

## no-op 契约

- 设置与当前相同的 parent（`next == drawing.param_configs()`）→
  `unchanged_outcome("PARAM configparent: nothing to change")`，
  `CommandOutcome.changes == None`、诊断码 `param.unchanged`，不 bump revision、不加 undo。
- 对已无父配置的行执行 `CONFIGPARENT <config> NONE` → 同样 `param.unchanged` no-op。
- 未知名 / 自引用 / 环是拒绝（`param.unknown_config` / `param.config_cycle`），失败发生在
  `apply_param_config_table` 之前，revision 与存储表、undo 深度全部不变。

## 存储（`tables/configurations.json`，**无 schema / minor 变更**）

- `ParamConfig.parent: Option<String>` 是既有字段；本轮只新增修改它的命令行 / `ParamOp`
  路径，字段形状、归档 schema、`FORMAT_MINOR` 均不变，不升 minor。
- `ParamOp` 新变体（`crates/cad-app/src/command_payload/payload_extra/param.rs`）：
  `ConfigParent { name: String, parent: Option<String> }`；`label()` 补 `configparent`；
  `plan()` 的配置表 invariant 分支补全；`param_command` 把该变体与既有配置表 op 一起派发到
  `param_config_edit`；不新增 `CommandId` / payload 线格式。
- 写路径：`param_config_edit` clone `drawing.param_configs()` → 修改 → 与既有配置表 op 同一尾部
  `apply_param_config_table(next, new_active, transaction, reason)`：整表校验成功后一次
  revision、`ChangeSet.scope` 只标记 `TableKind::Configurations`（无对象变化、无 shard/header）。
- **不进撤销**：没有 configuration-table history patch 类型；直接发布 candidate、不 push
  history，`undo_depth` 不变。
- 配置表编辑本身不重算绑定几何（`apply_param_config_table` 既有语义）：`-PARAMETERS` 列表
  / `param_values()` 立即反映新父链；已绑定几何在下一次改变选择的激活（切走再切回该配置）后
  重算。激活状态下执行 `CONFIGPARENT` 时，列表与单元格值已更新、几何保持旧值直到重新激活。

## 读取端投影（既有通道，无新增读取通道）

- `cad_param_list` 既有投影 `configurations[].parent` 直接来自存储字段；每个配置列的
  `rows[].configs[]` 使用该配置自身父链的 `resolve_active`，在 `CONFIGPARENT` 后立即反映
  新的继承值/状态。本轮未修改 cad-host / wire 结构。

## 前端本地准入

- `apps/desktop-ui/src/commands/argument-extras-grammar.ts` 的 `isDashParametersArgument`：
  - `CONFIGPARENT` 恰好 3 个 token（option + config + parent|NONE；引号名称仍算一个 token，
    裸 `NONE` 与引号 `"NONE"` 都通过形状检查，语义由宿主决定）；
  - 控制字符仍整行拒绝；未知选项仍返回 `false`；缺参 / 多参返回 `false`。
- 无新命令 id / 命令名 / IPC 通道；`-PARAMETERS` 的既有选项提示（Rust 语法错误文本与
  `invalid_dash_parameters_argument_reason`）补列 `CONFIGPARENT`。i18n 未改（设计表提示属于
  另一 lane 的既有键，未枚举本轮新选项）。
- 未改 `DesignTable.tsx` / `params.ts` / 任何 UI 组件。

## 测试新增/更新（源码，未运行）

- `crates/cad-domain/src/param/config/tests.rs`：
  - `set_parent_sets_and_clears_the_parent_link`（设置/重复设置/清除/空清除幂等）；
  - `set_parent_validates_the_parent_name_and_keeps_the_old_link_on_refusal`
    （空、空白、超预算父名 `param.invalid_value`，旧链接保留）；
  - `set_parent_refuses_a_self_reference`（`param.config_cycle`，零修改）；
  - `a_three_level_parent_chain_resolves_grandparent_then_parent_then_child`（三级 override
    继承）；
  - `a_cycle_built_through_set_parent_is_refused_by_validate`（setter 让两条边成立，
    `validate` / `resolve_active` 以 `param.config_cycle` 拒绝）。
- `crates/cad-ui-core/src/session/tests/tests_param/param_config_parent.rs`（新文件，在
  `tests_param.rs` 注册并导出）：
  - `the_configparent_grammar_parses_names_parents_and_bare_none`（普通/引号/大小写 none/
    引号 "NONE"/以 NONE 为配置名）；
  - `the_configparent_grammar_refuses_missing_extra_and_empty_operands`
    （缺参、多参、空引号、控制字符、未闭合引号均 `param.invalid_value`）；
  - `the_unknown_option_reason_lists_the_configparent_form`；
  - `the_typed_configparent_links_inherits_and_none_clears_the_parent`
    （`CONFIGNEW Base/Child`、`CONFIGSET Base r 12`、`CONFIGPARENT Child Base` 后 Child 单元格
    `overridden` 值 12、激活 Child 主行 12 且圆半径 12；相同 parent 重复设置
    `param.unchanged` 不 bump revision；清 NONE 后列表回基表 20/`inherited`，几何在下一次
    激活后回到 20）；
  - `the_typed_configparent_builds_a_three_level_chain`（Grand → Parent → Child 各自 override
    被叶子继承，激活后三行值 12/4/3、半径 12）；
  - `the_typed_configparent_keeps_quoted_names_and_a_literal_none_configuration`
    （引号配置名链接、引号 "NONE" 作为字面配置名、裸 NONE 清除）；
  - `the_typed_configparent_refuses_unknown_names_self_references_and_cycles`
    （未知配置/未知 parent `param.unknown_config`、自引用与 Base→Child→Base 环
    `param.config_cycle`、语法拒绝 `unsupported CAD command`，全部零写入）。
- `crates/cad-app/src/tests/drawing/param/param_config_parent.rs`（新文件，在 `drawing/param.rs`
  注册并导出）：
  - `configuration_parent_writes_the_link_without_an_undo_step`（写入 revision+1、
    ChangeSet scope 仅 `TableKind::Configurations`、无 shard/header、undo 深度 0、
    `param_configs().get(..).parent` 落库；相同 parent 重设 `param.unchanged` 无 revision；
    `None` 清除又 +1；已无父再清 `param.unchanged`）；
  - `configuration_parent_refuses_unknown_self_and_cycle_without_writes`（未知配置/未知 parent/
    自引用/更长环全部拒绝且 revision、存储表、undo 深度不变）。
- `apps/desktop-ui/test/parameters.test.ts`：`isDashParametersArgument` 对
  `CONFIGPARENT Child Base`、引号名、`CONFIGPARENT Child NONE`、`CONFIGPARENT Child "NONE"`
  返回 `true`；缺参/多参返回 `false`（既有未知选项拒绝语义未变）。

## 主控验证命令（本 lane **全部 NOT RUN**）

```bash
# 领域层
cargo test -p cad-domain param::config::tests --locked

# 会话语法 + typed round-trip
cargo test -p cad-ui-core session::tests::tests_param --locked

# 应用层配置表编辑 / 投影 / undo
cargo test -p cad-app tests::drawing::param --locked

# 前端本地语法 predicate
(cd apps/desktop-ui && node --test test/parameters.test.ts)

# 门禁
python3 scripts/check-file-size.py
cargo fmt --all -- --check
```

## 风险点 / 备注

- 配置表编辑不重算已绑定几何（既有语义）：激活配置下执行 `CONFIGPARENT` 后，列表/单元格
  立即反映新继承值，但绑定几何需切走再切回该配置（测试按此路径断言几何）。
- 裸 `NONE` 区分靠解析前的引号检测；若未来需要转义引号名称，属于更大范围语法扩展。
- `ParamOp` 变体新增但无 serde/schema 变化、无 `CommandId` / payload 线格式变化、无 minor 升级。
- 本 lane 未运行任何编译/测试/格式化/截图命令（按约束），所有结果待主控验证。
