# 机械设计域能力复刻第 182 轮：`BOMROLLUP` 冲突诊断（lane `rollupconflictdiag`，2026-12-27）

本 lane 只改 Rust：跨图纸 `BOMROLLUP` 汇总额外列时，来源行不一致（不同值，或一方有值而另一方缺失/空白）
导致单元格留空时，在 outcome 诊断中新增 `drawing.bom_rollup_conflict`，按 `零件/列` 列出冲突项。
无 schema/minor/命令 ID/i18n/前端/插件/依赖改动；不新增命令；不改变既有 `drawing.bom_rollup_created`
诊断码与文案。

分支 `solidworks/r182-rollupconflictdiag`，基于 main `0b6a292f0`（含第 181 轮全部工作）。

## 1. 改动文件

| 文件 | 内容 |
|---|---|
| `crates/cad-app/src/app_drawing_bom_rollup.rs` | `PartGroup.values` 改为 `BTreeMap<String, Option<String>>`（`None` = 截至目前所有来源均缺失/空白）并新增 `conflicts: BTreeSet<String>`；首行对 `session.bom_columns` 每个 key 记录 trim 后非空值或 `None`；后续来源行逐 key 比较，不等即标记冲突并从 `values` 清除、之后保持冲突；比较只针对 `session.bom_columns` 的 key。成功诊断仍以 `drawing.bom_rollup_created` 为首条；冲突列表非空时追加 `drawing.bom_rollup_conflict`。模块文档同步。 |
| `crates/cad-app/src/tests/drawing/bom_rollup_conflict_diagnostic.rs` | 新增 11 个单测（见 §4）。 |
| `crates/cad-app/src/tests/drawing/mod.rs` | 注册 `mod bom_rollup_conflict_diagnostic;`。 |
| `crates/cad-app/tests/drawing_bom_rollup.rs` | 新增 `a_bom_rollup_persists_conflicting_extra_column_cells_as_blank`：冲突留空在保存/重开后保持。 |
| `AGENTS.md` | `BOMROLLUP` 句最小同步：来源不一致/缺失/空白时该格留空并在诊断 `drawing.bom_rollup_conflict` 列出冲突（零件/列）。 |
| `docs/validation-mechanical-ui-r182-rollupconflictdiag.md` | 本文件（验证 NOT RUN）。 |

未改：schema/minor（保持 62/97 等现状）、命令 ID/词表、i18n 目录（诊断是 Rust 英文消息，不做 UI i18n）、
前端、插件、依赖、`drawing_bom` 行/表 JSON 结构（仍只有可选 `values`）。

## 2. 冲突判定规则

对每个零件（part 名，按 `BTreeMap` 排序）与 `session.bom_columns` 的每个 key：

1. 取来源行该 key 的值，`trim()` 后非空为“有效值”，否则视为缺失（`None`）。
2. 首个来源行：每个 key 记下 `Option<String>`（有效值或 `None`），不产生冲突；单来源（含只有一行）无比较、
   无冲突。
3. 后续来源行（同一零件跨表/跨行，含同一图纸内重复行）：与当前已约定值比较：
   - 相等（同为 `None`，或同为相同非空值）→ 保持；
   - 不等（值不同，或一方 `Some` 一方 `None`）→ 标记该 `(part, key)` 冲突，从 `values` 移除并保持冲突
     （之后再遇到一致值也不恢复）。
4. 冲突 key 不写入 `values`（单元格留空，既有行为不变）；一致的非空值写入 `values`（trim 后、既有行为不变）。
5. **全体来源都缺失/空白**：始终 `None` 相等，不产生冲突、不写 `values`、不追加诊断。
6. 只比较 `session.bom_columns` 的 key；行里已删除列的休眠值不参与汇总/诊断。
7. 数量饱和加法 `saturating_add` 与派生列渲染不变。

边界示例：首行缺失某列而后行有值 → 冲突；首行有值而后行缺失/空白/不同 → 冲突；两来源 trim 后相同（一边带
前后空格）→ 一致、保留 trim 值。

## 3. 诊断文案、排序与截断

- 首条（始终保留，文案与原实现逐字相同）：

  `drawing.bom_rollup_created`:
  `BOMROLLUP: aggregated {sources} source sheet(s) into {rows} read-only rows on layout {layout}; {extra} extra column(s) rolled up where every source row agrees and {derived} derived column(s) rendered`

  其中 `extra` 仍是 `session.bom_columns.len()`（含本次因冲突留空的列），既有断言不变。
- 冲突列表非空时追加恰一条（`object: None`）：

  `drawing.bom_rollup_conflict`:
  `BOMROLLUP: {count} extra-column cell(s) left blank because source rows disagree: {list}`

  - `count` = 冲突 `(part, key)` 单元数；
  - `list` = 按 part 升序（`BTreeMap` 顺序）再按 key 升序（`BTreeSet` 顺序）的 `PART/KEY`，以 `", "` 连接；
  - 最多列 8 项；超过 8 项时在列表后追加 `, ... (+N more)`（`N = count - 8`）；
  - 无冲突时诊断仍只有 1 条；冲突诊断只追加一次；确定性输出。
  - part 名由 BOM 校验保证非空/≤128 字节/无控制字符；key 由列校验保证 `[A-Z0-9_]{1,16}`。

## 4. 测试要点

新增 `crates/cad-app/src/tests/drawing/bom_rollup_conflict_diagnostic.rs`（复用 `super::bom` 的
`bom_app`/`execute`/`edit`/`column`/`derived`/`rollup` helper 与既有 sheet/row/纸面文本断言方式）：

1. `bomrollup_agreed_values_emit_only_the_created_diagnostic`：两来源同值 → 保留 `values`，诊断恰 1 条
   `drawing.bom_rollup_created`；另一零件全体缺失 → 仍无冲突诊断。
2. `bomrollup_differing_values_leave_the_cell_blank_and_report_the_conflict`：`LEFT` vs `RIGHT` → 留空，
   诊断 2 条，第二条 code/message 精确匹配，`bom_rollup_created` 在首；纸面无冲突值文本。
3. `bomrollup_missing_or_blank_value_conflicts_with_a_present_value`：一方有值、另一方缺失或用空白串
   （直接改 session 行模拟加载文档，`BOMSET` 本身会 trim/清空）→ 留空 + 2 项冲突诊断，排序为
   `PART_A/DESCRIPTION, PART_A/MATERIAL`。
4. `bomrollup_trim_equal_values_are_not_a_conflict`：`Plate` vs `"  Plate  "` → trim 后一致，保留 `Plate`，无冲突。
5. `bomrollup_three_sources_keep_a_conflict_even_when_two_agree`：`Plate`/`Other`/`Plate` → 冲突粘滞，留空 + 诊断，
   数量 6。
6. `bomrollup_conflicts_are_sorted_by_part_and_column`：两零件 × 两列分列冲突 → 精确顺序
   `PART_A/DESCRIPTION, PART_A/MATERIAL, PART_B/DESCRIPTION, PART_B/MATERIAL`。
7. `bomrollup_conflict_list_truncates_after_eight_cells`：9 个零件同列冲突 → 消息列出前 8 项并追加
   `, ... (+1 more)`；行仍按 part 排序、数量正确。
8. `bomrollup_columns_missing_or_blank_on_every_source_are_silent`：DESCRIPTION 全体缺失、MATERIAL 全体空白 →
   不写 `values`、无冲突诊断、表头仍渲染。
9. `bomrollup_conflict_keeps_quantity_and_derived_columns_unchanged`：WEIGHT 冲突 → 留空、DESCRIPTION 一致保留、
   数量合计 4、`TOTAL` 表头仍在但派生单元格为空（无 `2.5`/`3.0`/`10.00`/`12.00`），created 文案仍报
   `2 extra column(s)` 与 `1 derived column(s)`。
10. `bomrollup_repeated_rollup_reports_conflicts_from_the_current_sources`：首次冲突（2 条诊断），改源后在新空图纸
    重跑 → 仅 1 条 created 诊断、值保留、revision +1 / undo +1（按既有 refresh 语义）。
11. `bomrollup_conflict_cells_are_omitted_from_persisted_rows`：`rollup_to_json` 不含冲突 key、保留一致 key，
    `rollup_from_json` 重开后冲突格仍为空。

集成测试 `crates/cad-app/tests/drawing_bom_rollup.rs` 新增 `a_bom_rollup_persists_conflicting_extra_column_cells_as_blank`：
两来源 WEIGHT `2.5` vs `3.0` → `BOMROLLUP`、快照 `tables/bom-rollup.json` 的 rollup 行无 `values`、重开后
rollup 行 `values` 为空且 rollup 图纸上只有 `WEIGHT` 表头、无 `2.5`/`3.0` 文本。

### 既有测试同步点

无需修改既有测试代码：grep 全仓 `bom_rollup_created`/`BomRollup` 后，既有断言只用
`.find(code == "drawing.bom_rollup_created")` 或 `.any(code == ...)`，**没有** `diagnostics.len() == 1` 断言。
但四个既有场景现在会额外产生 `drawing.bom_rollup_conflict`（仍未断言条数，不影响通过）：
- `bom_rollup_columns.rs::bomrollup_rolls_up_agreed_extra_values_and_renders_derived_columns`（PART_C X/Y 冲突）；
- `bom_rollup_columns.rs::bomrollup_drops_missing_blank_and_conflicting_extra_values`（PART_A WEIGHT 空白 vs 2.5）；
- `bom_rollup_columns.rs::bomrollup_stays_read_only_and_a_new_rollup_picks_up_changed_sources`（刷新后 WEIGHT 冲突）；
- `bom/column.rs::bomrollup_sums_every_sheet_into_one_read_only_table`（PART_A DESCRIPTION 仅一表有值）。
非冲突场景（如 `bomrollup_without_extra_columns...`、集成测试 agreed 用例）仍只有 1 条诊断。

## 5. 验证（NOT RUN）

硬性约束：本 lane 只编辑文件，**禁止运行** `cargo test/build/check`、`npm`、截图。
因此以下命令全部 **NOT RUN**；Rust 语法、类型、clippy、fmt、测试与持久化均未被本 lane 实际执行验证。

主控验证命令：

```bash
cargo test -p cad-app --lib bom_rollup --locked
cargo test -p cad-app --lib -- drawing_ --locked
cargo test -p cad-app --lib drawing --locked
cargo test -p cad-app --test drawing_bom_rollup --locked
cargo check -p cad-app --all-targets --locked
cargo clippy -p cad-domain -p cad-db -p cad-store-zip -p cad-app -p cad-ui-core -p cad-host -p cad-constraint -p cad-connector-acadrust -p cad-kernel-solidcore -p cad-cli-tools --all-targets --locked -- -D warnings
cargo fmt --all -- --check
python3 scripts/check-file-size.py
python3 scripts/check-file-naming.py
python3 scripts/check-command-docs.py
python3 scripts/check-i18n.py
```

期望：`bom_rollup` 相关单测（既有 `bom_rollup_columns` + 新 `bom_rollup_conflict_diagnostic`）全过；
`drawing_bom_rollup` 集成测试过（含新保存/重开用例）；`cad-app --all-targets` 编译通过；clippy/fmt 通过；
文件大小/命名（新测试文件名合规）/命令文档（无新命令）/i18n（无新键）门禁通过。

## 6. 风险点

- 本 lane 未编译/未跑测试：`PartGroup` 字段类型改变与冲突循环逻辑仅经人工审阅；首行 `None` 比较依赖
  `Option<String>` 相等语义（`None == None` 不冲突，`Some != None` 冲突）。
- 冲突诊断只针对 document 当前 `bom_columns` 的 key；已删除列的休眠行值不参与（符合既有“只汇总当前额外列”）。
- 冲突 `count`/列表按 `(part, key)` 单元计，不区分“不同值”与“缺失/空白”两类原因，消息统一为
  `source rows disagree`。
- `extra column(s) rolled up` 文案中的 `extra` 仍统计文档额外列总数（沿用既有行为/既有断言），并不等于实际写入
  `values` 的列数；本次不改以免破坏既有断言。
- 诊断列表上限 8 项，超出用 `... (+N more)`；超长零件名/多列组合下列表会较长（仅诊断消息，无 UI i18n）。
- 集成重开用例只验证 `values` 留空与纸面文本；不同几何/派生列的像素表现仍未验证。
