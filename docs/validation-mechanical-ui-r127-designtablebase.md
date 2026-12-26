# 第 127 轮 lane `designtablebase`：`cad_param_list` 行基值 `base` 与 `DESIGNTABLEEXPORT` 的 `BASE` 列

> 本文件只记录本轮交付范围、契约、边界与**未运行**的验证项。所有 `cargo test` /
> `cargo check` / `cargo build` / `npm test` / `npx tsc` / 截图命令均 **NOT RUN**
> （由主控统一验证）。本 lane 未运行任何构建或测试命令。

## 1. 缺陷与修复

第 126 轮遗留缺陷：`cad_param_list` 的行 `value` 是**活动配置下的有效值**（抑制时回退基值），
`DESIGNTABLEEXPORT` 却把 `BASE` 列写成 `row.value`。当文档存在活动配置且该配置覆盖了某参数时，
导出 CSV 的 `BASE` 是活动有效值而非参数基值；`DESIGNTABLEIMPORT`（r126）用
`database.parameters()` 的基值校验 `|csv_base − current| ≤ 1e-9`
（`design-table-import.base`），因此会拒绝**自己刚导出的 CSV**。

修复：给参数列表行增加**基值**字段 `base`（基参数表 `param::evaluate_table(base_parameters)`
的该参数值，与活动配置及所有配置覆盖无关）；`DESIGNTABLEEXPORT` 的 `BASE` 列改用 `row.base`。
`value`、`configs[].value/status`、`status` 的语义与计算保持不变；`DESIGNTABLEIMPORT`
的基值校验逻辑不变（仍以 `database.parameters()` 的求值为准）。

## 2. 文档/wire 变更

| 位置 | 改动 |
|---|---|
| `crates/cad-host/src/param.rs` | `ParamListRow` 新增 `pub base: f64`（位于 `value` 之后）。`param_list` 无条件求值基表：`param::evaluate_table(base_parameters).map_err(param_error)?`；`base` 取该基值表的行值（缺行 `unwrap_or(0.0)`）；`value` 仍先取活动有效值，缺失时回退基值。选择**传播**基表求值错误（`param.*` 错误形状与活动路径一致），不再用 `.ok()` 静默归零。 |
| `crates/cad-ui-core/src/param.rs` | wire 结构 `ParamListRow` 新增 `#[serde(default)] pub base: f64`，JSON 字段名 `base`（位于 `value` 之后）；`ParamListResponse::from_host` 透传 `base`。缺失 `base` 的旧宿主回答解码为 `0.0`（与宿主的零回退一致）；`configs` 兼容规则不变。 |
| `crates/cad-ui-core/src/session/design_table_export.rs` | `BASE` 列改为 `row.base`；配置列仍按 `list.configurations` 名称顺序取 `row.configs` 的有效值；表头、行顺序、`PARAMETER`、无配置时的 `PARAMETER,BASE` 均不变。 |
| 前端 `apps/desktop-ui/src/params/params.ts` | `ParamRow` 新增 `readonly base: number`；`parseParamListAnswer` 读取有限数值 `base`，缺失/非有限时归一化为 `0`（旧宿主兼容）；无组件消费 `base`，未改任何 UI。 |

`param_list` 是 host-read 运行时响应，**不持久化**（不进入 `.ymodel` 分片），本轮不修改
`FORMAT_MINOR`/schema/命令表；`DESIGNTABLEEXPORT` 的 CSV 格式未变（仍为
`PARAMETER,<配置...>,BASE`）。

## 3. 导出/导入行为与边界

- 有活动配置 `small`（覆盖 `r=12`）、另一配置 `large`（覆盖 `r=30`）、基值 `r=20` 时，
  导出行为 `PARAMETER,large,small,BASE` + `r,30,12,20`：`BASE` 为基值 20，不是活动有效值 12。
  同一文档（活动仍为 `small`）导入该 CSV 成功；r126 会因 `BASE=12 ≠ 基值 20` 报
  `design-table-import.base` 失败（回归测试注释已写明）。
- 修改 CSV 的 `small` 单元为 `r=15`（`BASE=20`）再导入：活动 `small` 的覆盖变 15 并重导绑定的
  圆半径；基参数表仍为 `r=20`、`base` 仍 20；再导出 `r,30,15,20`。
- **配置列仍是“有效值”**：列值来自 `row.configs[].value`（每个配置自身沿 parent 链解析后的
  有效值），不是该配置的显式覆盖记录。若子配置没有自身覆盖、而是从 parent 继承父覆盖，
  导出的有效值在导入时会被写成**子配置的显式覆盖**（`|v − base| > 1e-9` → `set_override`）：
  数值一致，但覆盖结构可能从“继承”变为“显式子配置覆盖”。（r126 文档已写此边界，本轮未改。）
- **suppressed 行**：宿主 `param_list` 对抑制行在 `value` 与配置单元值上回退到基值
  （配置列用 `column.base_values`，即基表求值；基表求值失败时为 0）。导出时 `BASE` 是基值，
  该配置列也写基值回退。导入时单元格与基值相等会调用 `clear_override`（不存在的覆盖无操作），
  **不修改 suppression 本身**；parent/description 等配置字段保持不变。
- 无活动配置/无覆盖的既有导出测试断言不变；无配置时仍只写 `PARAMETER,BASE`。

## 4. 测试

- 宿主 `crates/cad-host/src/tests/param_list.rs`：
  - `every_row_reports_the_base_value_independently_of_the_active_configuration`：
    `small`/`large` 配置与活动切换下 `base==20`、`value==12/30`，配置单元 `large=30/small=12`；
    无活动配置时 `value==base`。
  - `a_suppressed_row_keeps_the_base_value_in_both_columns`：活动配置抑制 `s` 时
    `base==7`、`value==7`、抑制单元 `value==7/status=="suppressed"`；被覆盖的 `r` 仍 `base==20`。
  - `a_child_configuration_without_its_own_override_still_reports_the_base_value`：
    `child`（parent=`small`、无自身覆盖）为活动配置时 `base==20`、`value==12`。
- `crates/cad-ui-core/src/host_read/tests.rs`：`ParamListRow` fixture 补 `base: 20.0`，
  断言序列化含 `rows[0].base == 20.0`，并新增“缺少 `base` 的旧回答解码为 0.0”用例。
- `crates/cad-ui-core/src/session/tests/tests_commands/design_table_export.rs`：
  新增 `active_override_database()`（base `r=20/q=10/w=12.5`；`large` r=30,w=3；`small` r=12、
  抑制 q；`small` 活动）与
  `designtableexport_writes_the_parameter_base_value_not_the_active_effective_value`，
  精确断言完整 CSV 为
  `PARAMETER,large,small,BASE\r\nr,30,12,20\r\nq,10,10,10\r\nw,3,12.5,12.5\r\n`。
- `crates/cad-ui-core/src/session/tests/tests_commands/design_table_import.rs`：
  新增 `designtableimport_round_trips_an_export_under_an_active_configuration`：
  激活 `small` → 导出（断言 `BASE=20`）→ 导入自身导出成功（表一致、no-op、revision 不变）→
  导入修改 CSV（`small r=15`，`BASE=20`）成功、圆半径重导为 15、基表仍 20、`base==20/value==15`
  → 再导出 `r,30,15,20`。
- 前端：`apps/desktop-ui/test/parameters.test.ts` 与 `design-table.test.ts` 的 wire row fixture
  补 `base`，`parameters.test.ts` 断言 `base` 透传与抑制行基值保留。测试断言未放宽。

## 5. 主控验证命令（全部 NOT RUN）

```bash
cargo test -p cad-host param_list --locked                          # NOT RUN
cargo test -p cad-ui-core host_read --locked                       # NOT RUN
cargo test -p cad-ui-core design_table --locked                    # NOT RUN
cargo test -p cad-ui-core designtableexport --locked               # NOT RUN
cargo test -p cad-ui-core designtableimport --locked               # NOT RUN
cargo test -p cad-ui-core param_config --locked                    # NOT RUN
cargo fmt --all -- --check                                         # NOT RUN
cargo clippy --workspace --exclude app-android --exclude app-web --all-targets --locked -- -D warnings  # NOT RUN
(cd apps/desktop-ui && node --test test/parameters.test.ts test/design-table.test.ts)  # NOT RUN
(cd apps/desktop-ui && npm test)                                   # NOT RUN
python3 scripts/check-file-size.py                                 # NOT RUN
python3 scripts/check-i18n.py                                      # NOT RUN
python3 scripts/check-command-docs.py                              # NOT RUN
```

## 6. 风险点 / 说明

- 本 lane 未编译/未运行任何命令；上述静态核对可能仍有类型或测试细节需主控验证。
- `param_list` 现在**无条件**求值基表并传播 `param.*` 错误（此前仅在存在抑制行时用 `.ok()`
  求值基表，失败会被隐藏成 0）。这是本轮有意选择：基表是权威，失败应如实报告；
  需要确认没有既有测试依赖“基表求值失败但 `param_list` 仍成功”的路径。
- 旧宿主回答缺少 `base` 时解码/归一化为 `0.0`；新宿主总会写 `base`。前端无组件消费 `base`。
- `crates/cad-app/src/app_design_table_import.rs` 未改动；其基值校验仍用
  `database.parameters()` 求值，与本轮 `base` 定义一致。
