# 机械设计域能力复刻第 202 轮：`BOMROLLUP` 冲突原因标注（lane `bomrollupreason`，2026-12-27）

本 lane 只改 Rust：`drawing.bom_rollup_conflict` 现在为每个冲突格标注原因——`values differ`
（两个来源行有不同非空值）或 `missing or blank`（某来源行缺失/空白而另一行有值）。列表仍为
`零件/列` 排序、最多 8 项、超出 `... (+N more)`；冲突集合、留空语义、一致值路径、行/诊断顺序均不变。
无 schema/minor/命令 ID/i18n/前端/插件/依赖改动；不新增诊断码（仍为 `drawing.bom_rollup_conflict`）。

分支 `solidworks/r202-bomrollupreason`，基于 main `1a00e4c12`（含第 201 轮全部工作）。

## 1. 改动文件

| 文件 | 内容 |
|---|---|
| `crates/cad-app/src/app_drawing_bom_rollup.rs` | 新增私有 `ConflictReason`（`ValuesDiffer`/`MissingOrBlank`，`label()` 返回 `"values differ"`/`"missing or blank"`）；`PartGroup.conflicts` 由 `BTreeSet<String>` 改为 `BTreeMap<String, ConflictReason>`；首次冲突时按 `(agreed, incoming)` 分类（两 `Some` 不等 → `values differ`，其余 → `missing or blank`）；`conflict_cells` 为 `Vec<(String, String, ConflictReason)>`；列举项格式 `PART/KEY (reason)`；模块文档同步说明原因标注/8 项上限/`... (+N more)`。 |
| `crates/cad-app/src/tests/drawing/bom_rollup_conflict_diagnostic.rs` | 既有 7 处冲突消息断言按新格式同步（见 §4）。 |
| `crates/cad-app/src/tests/drawing/bom_rollup_conflict_reason.rs` | 新增 9 个单测（见 §5）。 |
| `crates/cad-app/src/tests/drawing/mod.rs` | 注册 `mod bom_rollup_conflict_reason;`。 |
| `AGENTS.md` | `BOMROLLUP` 句同步：诊断列出冲突（零件/列，附原因 `values differ` 或 `missing or blank`，最多列 8 项，超出追加 `... (+N more)`）。 |
| `docs/validation-mechanical-ui-r202-bomrollupreason.md` | 本文件（验证 NOT RUN）。 |

未改：schema/minor（`tables/bom-rollup.json`/minor 43 结构不变）、命令 ID/词表、i18n 目录、前端、插件、
依赖、`drawing.bom_rollup_created` 的文案/实体/行/顺序、`rollup_to_json`/`rollup_from_json`。

## 2. 原因分类判定与旧冲突集合一致性

对每个零件与 `session.bom_columns` 每个 key，判定流程与旧代码逐语句一致，只有“首次插入冲突时”额外
计算一个 `ConflictReason`：

- 首行：`values.insert(key, trimmed_value(row,key))`（有效值 `Some` 或缺失/空白 `None`），不产生冲突。
- 后续行：若 `conflicts.contains_key(key)`（旧为 `contains`）→ 跳过（冲突粘滞，不重分类）。
- 取 `incoming = trimmed_value(row,key)`、`agreed = values.get(key).cloned().flatten()`；
  **冲突条件仍是唯一的 `agreed != incoming`**（未改判定/顺序），因此进入冲突集合的 `(part,key)` 集合
  与旧实现完全相同。
- 仅在条件成立时分类：`(Some(a), Some(b)) if a != b` → `values differ`；其余
  （`Some` vs `None`、`None` vs `Some`）→ `missing or blank`。其中 `agreed == None` 包含“之前所有来源行
  均缺失/空白”与冲突后已清空两种情况，但因冲突后 `conflicts.contains_key` 先跳过，这里只会是前者
  首次遇 `Some` → `missing or blank`（与旧行为一致：冲突被插入，值清空）。
- 冲突后 `values.insert(key, None)`；冲突判定 sticky；全体来源缺失/空白时 `None == None` 从不冲突。
- 排序：`groups` 为 `BTreeMap`（part 升序），`conflicts` 改为 `BTreeMap`（key 升序，与旧 `BTreeSet`
  迭代顺序相同）。

边界示例：`AL` vs `CU` → `values differ`；`Plate` vs 缺失 → `missing or blank`；首行缺失、后行 `Plate`
→ `missing or blank`；`Plate` vs `"  Plate  "` → trim 后相等、无冲突；全体空白/缺失 → 无冲突无诊断。

## 3. 诊断文案、排序与截断

- `drawing.bom_rollup_created`：文案/实体/行/顺序不变，始终第一条。
- 冲突列表非空时追加恰一条（`object: None`）：

  `drawing.bom_rollup_conflict`:
  `BOMROLLUP: {count} extra-column cell(s) left blank because source rows disagree: {list}`

  - `count` = 冲突 `(part, key)` 单元数（不变）；
  - `list` = 按 part 升序再按 key 升序的 `PART/KEY (reason)`，以 `", "` 连接；`reason` 为
    `values differ` 或 `missing or blank`；
  - 最多列 8 项；超过 8 项时在列表后追加 `, ... (+N more)`（`N = count - 8`，未列项不标原因）；
  - 无冲突时诊断仍只有 1 条。

## 4. 既有测试同步（`bom_rollup_conflict_diagnostic.rs`，旧 → 新）

| 测试 | 旧断言项 | 新断言项 |
|---|---|---|
| `bomrollup_differing_values_leave_the_cell_blank_and_report_the_conflict` | `PART_A/DESCRIPTION` | `PART_A/DESCRIPTION (values differ)` |
| `bomrollup_missing_or_blank_value_conflicts_with_a_present_value` | `PART_A/DESCRIPTION, PART_A/MATERIAL` | `PART_A/DESCRIPTION (missing or blank), PART_A/MATERIAL (missing or blank)` |
| `bomrollup_three_sources_keep_a_conflict_even_when_two_agree` | `PART_A/DESCRIPTION` | `PART_A/DESCRIPTION (values differ)`（`Plate`/`Other` 首次冲突） |
| `bomrollup_conflicts_are_sorted_by_part_and_column` | `PART_A/DESCRIPTION, PART_A/MATERIAL, PART_B/DESCRIPTION, PART_B/MATERIAL` | 同样四项，各加 ` (values differ)` |
| `bomrollup_conflict_list_truncates_after_eight_cells` | 8 项无原因 + `... (+1 more)` | 8 项各加 ` (values differ)` + `... (+1 more)`；总计数仍 9 |
| `bomrollup_conflict_keeps_quantity_and_derived_columns_unchanged` | `PART_A/WEIGHT` | `PART_A/WEIGHT (values differ)`（`2.5` vs `3.0`） |
| `bomrollup_repeated_rollup_reports_conflicts_from_the_current_sources` | `PART_A/WEIGHT` | `PART_A/WEIGHT (values differ)`（`2.5` vs `3.0`） |

其余断言（条数 1 的无冲突用例、`values` 留空/保留、数量、派生、纸面文本、JSON 持久化）未改。
文件头模块文档补一句 “each annotated with its reason”。

其它测试检查：`bom_rollup_columns.rs`、`bom/column.rs`、`bom/clear_renumber.rs`、
`tests/drawing_bom_rollup.rs` 的 `bom_rollup_created` 断言均为 `.any(...)`，未断言冲突消息文本，
无需改动。

## 5. 新增测试（`bom_rollup_conflict_reason.rs`，9 项）

复用 `super::bom` 的 `bom_app`/`execute`/`edit`/`column`/`derived`/`rollup` helper，复制冲突诊断测试的
fixture helper（`active_layout`/`layout_texts`/`rollup_table`/`set_value`/`insert_part`/`sheet_row_mut`/
`assert_conflict_diagnostic`，后者要求恰 2 条诊断、`bom_rollup_created` 第一、`bom_rollup_conflict` 第二且
`object: None`、消息精确相等）：

1. `bomrollup_reason_values_differ_when_two_sources_disagree`：PART_A/MATERIAL `AL` vs `CU` → 精确消息
   `... PART_A/MATERIAL (values differ)`；数量 4、该格留空。
2. `bomrollup_reason_missing_or_blank_when_a_source_lacks_the_value`：sheet1 PART_A/DESCRIPTION `Plate`、
   PART_B/DESCRIPTION `Sheet`；sheet2 PART_A 缺 key、PART_B 为 `"   "` → 精确两项
   `PART_A/DESCRIPTION (missing or blank), PART_B/DESCRIPTION (missing or blank)`；两行 `values` 为空。
3. `bomrollup_reason_missing_or_blank_when_the_first_source_is_blank`：sheet1 缺 DESCRIPTION、sheet2 有
   `Plate` → `PART_A/DESCRIPTION (missing or blank)`；格留空。
4. `bomrollup_reason_agreed_values_emit_only_the_created_diagnostic`：两来源 MATERIAL 均为 `AL` → 仅 1 条
   `drawing.bom_rollup_created`，PART_A 保留 `AL`，PART_B 全体缺失为静默空。
5. `bomrollup_reason_all_sources_missing_or_blank_stay_silent`：两来源 DESCRIPTION 均空白（直接改 session 行）
   → 仅 1 条 created，`values` 全空。
6. `bomrollup_reason_multiple_conflicts_are_sorted_with_their_reasons`：3 个冲突（PART_A/DESCRIPTION
   `A1` vs `A2` → values differ；PART_A/MATERIAL 缺于 sheet2 → missing or blank；PART_B/DESCRIPTION 缺于
   sheet2 → missing or blank；PART_B/MATERIAL 两表均缺保持静默）→ 精确排序消息
   `PART_A/DESCRIPTION (values differ), PART_A/MATERIAL (missing or blank), PART_B/DESCRIPTION (missing or blank)`；
   数量 4/2。
7. `bomrollup_reason_conflict_list_truncates_after_eight_cells_with_reasons`：9 个零件同列冲突，PART_A–G
   `LEFT` vs `RIGHT`（values differ）、PART_H 在 sheet2 缺失（missing or blank）、PART_I `LEFT` vs `RIGHT`
   → 精确消息列出 8 项（7 个 `values differ` + `PART_H/DESCRIPTION (missing or blank)`）并追加
   `... (+1 more)`，总计数 9；9 行按 part 排序、`PART_I` 数量 2、`values` 全空。
8. `bomrollup_reason_conflict_leaves_blank_but_agreed_derived_columns_still_render`：DESCRIPTION `Plate` vs
   `Steel`（values differ）而 WEIGHT 两表 `2.5` 一致 → 仅 DESCRIPTION 留空；WEIGHT 保留 `2.5`，数量 4，
   派生 `TOTAL` 仍渲染 `10.00`；纸面无 `Plate`/`Steel`。
9. `bomrollup_reason_diagnostics_keep_created_first_and_conflict_second`：简单冲突场景 → 诊断码恰为
   `["drawing.bom_rollup_created", "drawing.bom_rollup_conflict"]`，created 消息以
   `BOMROLLUP: aggregated 2 source sheet(s)` 开头，冲突消息精确为
   `... PART_A/MATERIAL (values differ)`。

## 6. 验证（NOT RUN）

硬性约束：本 lane 只编辑文件，**禁止运行** `cargo test/build/check`、`npm`、截图。
因此以下命令全部 **NOT RUN**；Rust 语法、类型、clippy、fmt、测试与持久化均未被本 lane 实际执行验证
（仅用独立 `rustfmt --edition 2021 --check` 对改动 .rs 文件做过格式检查，不属于构建/测试验证）。

主控验证命令：

```bash
cargo test -p cad-app --lib bom_rollup --locked
cargo test -p cad-app --lib bomrollup --locked
cargo test -p cad-app --lib rollup --locked
cargo test -p cad-app --lib --locked
cargo test -p cad-app --test drawing_bom_rollup --locked
cargo check -p cad-app --all-targets --locked
cargo clippy -p cad-domain -p cad-db -p cad-store-zip -p cad-app -p cad-ui-core -p cad-host -p cad-constraint -p cad-connector-acadrust -p cad-kernel-solidcore -p cad-cli-tools --all-targets --locked -- -D warnings
cargo fmt --all -- --check
python3 scripts/check-file-size.py
python3 scripts/check-file-naming.py
python3 scripts/check-command-docs.py
python3 scripts/check-i18n.py
```

期望：既有 `bom_rollup_conflict_diagnostic`（同步后的精确消息）、`bom_rollup_columns` 与新增
`bom_rollup_conflict_reason` 全部通过；`bomrollup`/`rollup` 过滤的同族用例不回归；`cad-app --all-targets`
编译通过；clippy/fmt 与四项脚本门禁通过（新测试文件名 `bom_rollup_conflict_reason.rs` 合规；无新命令、
无新 i18n 键）。

## 7. 风险点

- 本 lane 未编译/未跑测试：`BTreeMap<String, ConflictReason>` 替换、`(agreed, incoming)` 匹配与
  `format!("{part}/{key} ({})", reason.label())` 仅经人工审阅；`ConflictReason` 为模块私有枚举，不新增公开 API。
- 既有断言按新格式逐条同步：若主控实现的消息空格/括号与测试不一致会立即失败（预期即 fail-fast，未放宽断言）。
- 判定逻辑保持 `agreed != incoming` 单一条件，原因仅记录首次冲突分类；后续来源行（即使原因不同）不再
  重分类（sticky），与旧“粘滞冲突”语义一致。
- `conflict_cells.len()` 仍为冲突总数（9 例消息计数 9），`(+1 more)` 未列项不标原因；8 项上限常量未改。
- 超长 part/key 组合下列表消息较长（仅诊断消息，无 UI i18n）；无渲染/持久化字节变化。
