# Round 63 lane `mleaderalign-options`: `MLEADERALIGN` `DISTRIBUTE` / `COLUMN` (2027-01-01)

> 证据边界：本 lane 按约定**未运行** `cargo test/build/check/clippy` 与 `npm`/`tsc`；仅执行 `rustfmt`（解析通过）与 Python 静态门禁。全部测试均为**源码/契约级**，未编译、未运行、无宿主 UI/AutoCAD/ODA/截图/GPU 证据；合入后由主控统一编译与测试，测试名见下。若下游 `cargo clippy -D warnings` 或编译发现类型/借用/计数问题，以主控修复为准。

## 语法（在既有 `MLEADERALIGN` 文法上扩展，不新增 ARGUMENT 选择子/命令表条目）

```
MLEADERALIGN LEFT|L|RIGHT|R|CENTER|C [spacing]     （既有，逐字不变）
MLEADERALIGN DISTRIBUTE|D [spacing]                 （R63 新增）
MLEADERALIGN COLUMN|COL <count> <spacing>           （R63 新增）
```

- `spacing`：既有 `parse_positive_decimal` 形（`^[0-9]+(\.[0-9]+)?$`、有限且 `> 0`）；`0`、负号、`+2`、指数一律文法外（`mleaderalign.argument`）。
- `count`：纯 ASCII 数字、解析为 `usize` 且 `> 0`（`parse_positive_usize`）；负号、小数、溢出均文法外。
- 四种模式是一次调用的**互斥选项**，不可组合：`DISTRIBUTE LEFT`、`LEFT DISTRIBUTE`、`COLUMN 2 10 LEFT`、重复选项（`COLUMN 2 10 COLUMN 2 10`）均按 `mleaderalign.argument` 拒绝、零写入。依据：官方 `MLEADERALIGN` Options 提示是单选（`Distribute` / `Make leader segments parallel` / `Specify spacing` / `Use current spacing`），本仓无交互式子提示，故只把所选那一个动作编码进 typed line。
- 前端 `isMLeaderAlignArgument` 与 host 解析器逐 token 镜像：`DISTRIBUTE|D [positive decimal]`、`COLUMN|COL <positive ASCII integer (JS safe integer)> <positive decimal>`；超界/组合/缺值在 chrome 本地拒绝（`command.unsupported`），语义拒绝仍由 host `mleaderalign.*` 给出。host 的 `usize` 验收上界大于 JS 安全整数，超过 JS 安全整数的 token 在 chrome 侧视为文法外（声明边界，极端输入）。

## `DISTRIBUTE [spacing]` 语义（有界子集，声明规则）

- 官方 2026 `MLEADERALIGN` 的 `Distribute` 是交互式：在用户拾取的两点之间均匀分布内容。本仓**无拾取步骤**，因此端点取被选文字自身：
  - 选中 leaders 按**现有文字 X 升序**稳定排序；同 X 保持**选择顺序**（确定性，与选择列出顺序无关的只有 X 值）。
  - 省略 `spacing`：最左文字 X 与最右文字 X 固定，其余文字 X 以等步长 `(max_x - min_x) / (n - 1)` 插值；端点本身不变，故两条 leader 的 `DISTRIBUTE`（无间距）恒为 `mleaderalign.unchanged` 空操作。
  - 给定 `spacing`：最左文字 X 为锚点，rank `r` 的文字 `X = min_x + spacing * r`（最右文字可被移动）；`spacing` 须有限且严格为正。
  - **Y 全部保持不变**；Z 不变。
- 一条事务 / 一步撤销：只 staging 位置实际变化的实体（`|Δx|,|Δy| <= 1e-9` 视为不变）；全部不变 → `mleaderalign.unchanged` 诊断、无 ChangeSet、无 revision、无撤销步。
- 移动规则与既有 LEFT/RIGHT/CENTER 相同（`move_annotation`）：每条 leader line 的**第一个顶点（arrow）固定**；其余顶点、每个 root 的 `landing_point` 与文字位置按同一位移整体平移，`MultiLeaderGeometry::new` 重建派生显示（SPLINE 路径类型/狗腿连接保持，不撕裂）。
- 诊断：`mleaderalign.applied`（`MLEADERALIGN DISTRIBUTE: distributed N leader(s) along X min..max[ at pitch P]`）或 `mleaderalign.unchanged`。
- 溢出保护：任一目标 X 非有限（如 `spacing = 1e308`、rank 2 → 2e308）按 `mleaderalign.spacing` 拒绝零写入（先算完全部目标再 staging）。

## `COLUMN <count> <spacing>` 语义（**声明扩展**，非官方 MLEADERALIGN 选项）

- 官方 2026 `MLEADERALIGN` 没有 `Column` 选项（列/行整理是 `MLEADERCOLLECT` 的 Vertical/Horizontal/Wrap 语义）；本仓把列排作为 `MLEADERALIGN` 的有界声明扩展实现，并在 `docs/compatibility.md` 与命令覆盖表显式标注。
- 选中 leaders 按**现有文字 Y 从高到低**稳定排序；同 Y 保持**选择顺序**（与现有 `spacing` 纵排的排序规则一致）。
- 网格锚点 = 选择文字位置的 `(min X, max Y)`（包围盒左上角）；`rank` 按升序 0..n-1 行主序填格：
  - `column = rank % count`，`row = rank / count`；
  - 目标 `X = anchor_x + spacing * column`，`Y = anchor_y - spacing * row`；Z 不变。
  - 即：前 `count` 条文字组成顶行（自左向右），其后每 `count` 条为下一行；列间距与行距均为 `<spacing>`。
- `<count>` 必须为 `1..=选择条数`：`0` 或 `> n` 为退化网格，programmatic payload 按 `mleaderalign.column_count` 拒绝零写入；typed line 中 `0`/非数字/溢出在文法层按 `mleaderalign.argument`。
- `<spacing>` 必填且有限、严格为正；programmatic payload 缺省/非正/非有限按 `mleaderalign.spacing`；任一目标坐标非有限同按 `mleaderalign.spacing`。
- `count == n` ⇒ 单行（每条文字独占一列，按 Y 从上到下从左到右）；`count == 1` ⇒ 单列（X 统一到 min X，Y 自 max Y 起按间距下排）。
- 移动/箭头锚定/事务/撤销/`unchanged` 与 DISTRIBUTE 相同（同一 `move_annotation` 与 `update_entities` 路径）；已吻合网格 → `mleaderalign.unchanged` 空操作零写入。
- 诊断：`mleaderalign.applied`（`MLEADERALIGN COLUMN: arranged N leader(s) into C column(s) at pitch P`）或 `mleaderalign.unchanged`。

## payload 形态

- `MLeaderAlignCommand { mode: MLeaderAlignMode, spacing: Option<f64>, columns: Option<usize> }`；
  - `MLeaderAlignMode` 新增 `Distribute`、`Column`，`token()` 分别返回 `"DISTRIBUTE"` / `"COLUMN"`。
  - `columns` 仅 `Column` 可携带：非 `COLUMN` 模式带 `columns: Some(_)` 按 `mleaderalign.payload` 拒绝零写入（payload 完整性拒绝，不静默忽略）。
  - `Column` 缺 `columns` 按 `mleaderalign.column_count`。
- 未新增 `.ymodel` 字段/minor，未改 DXF/DWG 写出器、`ARGUMENT_SELECTORS`、`ARGUMENT_COMMANDS`、命令表或 i18n 键数。

## 拒绝矩阵（全部命名、全部零写入、无事务/无 revision）

| 情形 | 代码 | 路径 |
| --- | --- | --- |
| 空选择 / 少于 2 条 | `mleaderalign.selection` | 既有（命令层，先于模式校验） |
| 非 MULTILEADER | `mleaderalign.not_mleader` | 既有 |
| 块成员（instance path）/ 子元素 / foreign 文档 ref | `mleaderalign.not_addressable` | 既有 |
| 纸面（非 Model） | `mleaderalign.space` | 既有 |
| 实体不存在（target missing） | `mleaderalign.target_missing` | 既有 |
| 非文本内容 / 保留断点 / 跨平面 | `mleaderalign.content` / `.reserved_breaks` / `.plane` | 既有 |
| payload 形态错误（非 `MLeaderAlign`；非 COLUMN 携带列数） | `mleaderalign.payload` | 既有 + 新增校验 |
| 间距缺省（COLUMN）/ 非正 / 非有限 / 目标溢出 | `mleaderalign.spacing` | 既有校验扩展 |
| COLUMN 缺列数 / 列数 0 / 列数 > 选择数 | `mleaderalign.column_count` | 新增 |
| typed line 文法外（组合模式、重复选项、缺/多 token、非数字 count、溢出 count、`+2`/`0`/指数 spacing） | `mleaderalign.argument` | 既有文法拒绝（parser 在 host 命令层之前） |

## 改动文件

- 载荷/类型：`crates/cad-app/src/command_payload/basic/two_line_command.rs`（`MLeaderAlignMode::{Distribute,Column}`、`columns` 字段、文档）、`crates/cad-app/src/command_payload/command_payload_types.rs`（`CommandPayload::MLeaderAlign` 文档）。
- 命令几何：`crates/cad-app/src/app_drawing/mleader_edit/mleader_edit_eps.rs`（`mleader_align` 的模式分支、校验、目标计算、诊断/空操作；沿用 `move_annotation`/`update_entities`）、`crates/cad-app/src/app_drawing/mleader_edit.rs`（模块文档语义）。
- 解析器：`crates/cad-ui-core/src/session/commands/mledit_selector.rs`（`parse_mleaderalign_argument` 扩展 + `parse_positive_usize`）、`crates/cad-ui-core/src/session/mleader_arguments.rs`（`mleaderalign.argument` 形式说明）、`crates/cad-ui-core/src/session/commands/mleader.rs`（模块文档）。
- cad-app 测试：`crates/cad-app/src/tests/extended_w9_mleader/align_options.rs`（新，11 个测试）、`crates/cad-app/src/tests/extended_w9_mleader.rs`（注册）、`crates/cad-app/src/tests/extended_w9_mleader/align_payload.rs`（helper 补 `columns: None` + `column_payload`）、`crates/cad-app/src/tests/extended_w9_mleader_edit/mleaderedit_spline_path.rs`（补 `columns: None`）。
- cad-ui-core 测试：`crates/cad-ui-core/src/session/tests/tests_commands/mleader_arguments/fresh_session.rs`（3 个既有期望补 `columns: None` + 新测试 `mleaderalign_argument_distributes_or_builds_a_column_grid`）、`crates/cad-ui-core/src/session/tests/tests_commands/mleader_arguments.rs`（注册）。
- 前端：`apps/desktop-ui/src/commands/argument-mleader-grammar.ts`（`isMLeaderAlignArgument` 扩展）、`apps/desktop-ui/test/argument-selector-rows.test.ts`（MLEADERALIGN 行增补 dispatched/refused）、`apps/desktop-ui/test/mleader-align-options.test.ts`（新，文法正反例 + 双语 hint 提及）。
- i18n：`crates/cad-ui-core/i18n/en.json`、`crates/cad-ui-core/i18n/zh-CN.json`（只更新既有 `draw.kind.mleaderalign.hint` 值，**无新增键**；键数仍 11554）。
- 文档：`docs/autocad-2026-command-coverage.md`（`MLEADERALIGN` 两行）、`docs/compatibility.md`（Wave 9 历史行 + Wave 26 续当前行）、本文件。

## 测试名（新增/更新，均 NOT RUN）

- cad-app 新测试（`crates/cad-app/src/tests/extended_w9_mleader/align_options.rs`）：
  - `mleaderalign_distribute_spaces_the_text_x_between_the_extremes`（无间距等距、箭头不动、狗腿/landing 平移、单事务、undo/redo）
  - `mleaderalign_distribute_honours_a_typed_pitch_regardless_of_selection_order`（`DISTRIBUTE 7`、选择顺序非左→右、Y 不变、引线连续）
  - `mleaderalign_distribute_breaks_x_ties_by_selection_order`（同 X 按选择顺序）
  - `mleaderalign_distribute_is_a_no_op_when_already_even_and_refuses_bad_pitch`（已均匀/两条/已满足 typed pitch → `unchanged` 零写入；间距 0/-1/NaN/∞ → `mleaderalign.spacing`）
  - `mleaderalign_distribute_refuses_overflowing_targets_without_writing`（1e308 → 目标 ∞ 拒绝零写入）
  - `mleaderalign_column_arranges_the_texts_on_a_grid`（`COLUMN 2 15` 网格、箭头不动、狗腿/landing、单事务、undo/redo）
  - `mleaderalign_column_orders_by_text_y_and_breaks_ties_by_selection_order`（Y 降序 + 同 Y 选择顺序 + 锚点 min X/max Y）
  - `mleaderalign_column_count_one_and_count_equal_to_the_selection_bound_the_grid`（count=n 单行；count=1 单列）
  - `mleaderalign_column_is_a_no_op_when_the_grid_already_matches`（`unchanged` 零写入）
  - `mleaderalign_column_refuses_bad_count_pitch_and_payload_shape`（count 0/超 n、缺间距、0/负/NaN/∞ 间距、缺 count、非 COLUMN 带 columns → 各自具名拒绝零写入）
  - `mleaderalign_options_reuse_the_selection_and_addressability_refusals`（空选择/1 条、非 MLEADER、纸面、块成员/子元素/foreign 文档 ref）
  - 既有 `mleaderalign_left_aligns_the_texts_and_keeps_the_arrows`、`mleaderalign_centers_and_spaces_the_texts_top_to_bottom`、`mleaderalign_refuses_a_single_leader_and_a_non_mleader_selection`、`mleaderalign_moves_the_annotation_and_keeps_a_spline_path` 仅补 `columns: None`，期望不变。
- cad-ui-core（`fresh_session.rs`）：`mleaderalign_argument_distributes_or_builds_a_column_grid`（DISTRIBUTE/D、COLUMN/COL 正例；组合/重复/缺值/零值/符号/指数/溢出反例）；`mleaderalign_argument_is_a_mode_and_an_optional_positive_spacing` 期望补 `columns: None`。
- 前端：`apps/desktop-ui/test/mleader-align-options.test.ts` 两个测试（`MLEADERALIGN admits the R63 DISTRIBUTE and COLUMN shapes and nothing else`、`both locales name the DISTRIBUTE and COLUMN options in the MLEADERALIGN hint`）；`argument-selector-rows.test.ts` 的 MLEADERALIGN 行新增 5 条 dispatched 与 13 条 refused。

## 本 lane 实际执行（2027-01-01）

| 命令 | 结果 |
| --- | --- |
| `rustfmt --edition 2021 --config skip_children=true <全部改动的 .rs>` | 通过（解析通过；未编译） |
| `python3 scripts/check-file-size.py` | 通过（9452 code files，上限 1000；新测试文件 879 行） |
| `python3 scripts/check-i18n.py` | 通过（11554 keys，两目录一致；无新增键） |
| `python3 scripts/check-command-docs.py` | 通过（`OK: 0 mismatches`） |
| `python3 scripts/check-file-naming.py` | 通过 |
| `python3 scripts/check-architecture.py` | 通过（42 packages） |
| `cargo test -p cad-app mleaderalign_ --locked` | **NOT RUN**（本 lane 禁止运行 cargo） |
| `cargo test -p cad-ui-core mleaderalign_argument --locked` | **NOT RUN** |
| `cargo clippy ... --all-targets -- -D warnings` | **NOT RUN** |
| `node --test test/mleader-align-options.test.ts test/argument-selector-rows.test.ts` | **NOT RUN**（本 lane 禁止 npm/node 测试运行） |

## 主控合并注意点

1. **编译/测试**：本 lane 未编译；合入后请先 `cargo test -p cad-app mleaderalign_ --locked`、`cargo test -p cad-ui-core mleaderalign_argument --locked`、前端 `node --test test/mleader-align-options.test.ts test/argument-selector-rows.test.ts`，并跑 clippy `-D warnings`（测试与生产代码均在 `--all-targets` 内）。
2. **i18n/计数**：仅改 `draw.kind.mleaderalign.hint` 的值（en/zh），**未新增键**，i18n 计数保持 11554；未触碰那 44 个计数断言文件。`extended-wave9.test.ts` 对 hint 的“one undo step / nothing written on refusal / 一步撤销 / 零写入”措辞仍满足（已核对）。
3. **命令/ARGUMENT 计数**：未新增命令、未改 `ARGUMENT_SELECTORS`/`ARGUMENT_COMMANDS`/`COMMAND_TABLE`/`ToolParameter`；`argument-3d-and-leader-grammar.ts` 未改（MLEADERALIGN 文法在 `argument-mleader-grammar.ts`）。
4. **其他 lane 文件**：未触碰 flatshot/bedit/hatch-gap-ui/clipboard-history-ui/attext-template/viewbase-ui/xline-ray-io。
5. **参考快照**：`docs/command-conformance/catalog-status.json` 中一条历史 observed error 仍写着旧 payload 文案（`MLeaderAlign { mode, spacing }`）；那是旧运行抓取，未改写；主控若重新生成该快照会自然更新。
6. **行为差异**：`mleaderalign.spacing` 拒绝文案由 “the vertical spacing must be finite and positive” 改为 “the spacing must be finite and positive”（现也覆盖 DISTRIBUTE/COLUMN 的水平/网格间距）；无测试断言旧文案（已核对）。`MLeaderAlignMode` 新增两个变体后所有 match 已覆盖（`mleader_align` 为唯一模式分派点）。
