# 机械设计域能力复刻第 221 轮：`BOMROLLUP` 冲突原因三态化（lane `bomrollupreasons`，2026-12-28）

本 lane 只改 Rust：`drawing.bom_rollup_conflict` 的格原因由旧的两种
（`values differ` / `missing or blank`）细分为三种——`values differ`（两个来源行有不同非空值）、
`column missing`（来源行 `values` 无该键）与 `blank cell`（来源行有该键但 `trim` 后为空）。
列表仍按 `零件/列` 排序、最多 8 项、超出 `... (+N more)`；冲突集合、留空语义、一致值路径、
行/诊断顺序、纸面渲染、派生列与 JSON 持久化均不变。无 schema/minor/命令 ID/i18n/前端/插件/
依赖改动；不新增诊断码（仍为 `drawing.bom_rollup_conflict`）。

分支 `solidworks/r221-bomrollupreasons`，基于 main `c2a349c68`（含第 220 轮全部工作）。

**本 lane 未运行任何 cargo test/build/check、npm test/build/tsc 或截图**；主控验证命令见 §5。

## 1. 改动文件

| 文件 | 内容 |
|---|---|
| `crates/cad-app/src/app_drawing_bom_rollup.rs` | 私有 `ConflictReason` 改为 `ValuesDiffer` / `ColumnMissing` / `BlankCell`（label 分别为 `values differ` / `column missing` / `blank cell`，删除 `MissingOrBlank`）；新增私有 `enum CellState { Value(String), Missing, Blank }` 与模块级 `fn cell_state(row, key)`（`values.get` 为 `None` → `Missing`；`Some(text)` 且 `trim().is_empty()` → `Blank`；否则 `Value(trim)`）；`PartGroup.values: BTreeMap<String, Option<String>>` 改为 `cells: BTreeMap<String, CellState>`（记录每 key 当前一致状态；冲突时 remove），`conflicts` 仍 `BTreeMap<String, ConflictReason>`；合并匹配按三态分类；输出行仅把 `CellState::Value` 收进 `BomRow.values`；删除旧 `trimmed_value`；模块文档同步三原因与首 None 归类规则。 |
| `crates/cad-app/src/tests/drawing/bom_rollup_conflict_reason.rs` | 旧 `missing or blank` 断言按每例实际来源更新为新标签；3 个测试改名（见 §3）；新增 4 个测试（见 §4）。 |
| `crates/cad-app/src/tests/drawing/bom_rollup_conflict_diagnostic.rs` | 1 处冲突消息拆成 `(column missing)` + `(blank cell)`；2 个测试改名（见 §3）；模块注释同步。 |
| `AGENTS.md` | `BOMROLLUP` 句原因改为 `values differ`、`column missing` 或 `blank cell`，补“多个无值来源行先于值出现时按首个无值行归类”，保留 8 项/`... (+N more)`、`values`/minor 43 描述。 |
| `docs/validation-mechanical-ui-r221-bomrollupreasons.md` | 本文件（验证 NOT RUN）。 |

未改：schema/minor（`tables/bom-rollup.json`/minor 43 结构不变）、命令 ID/词表、i18n 目录、前端、
插件、依赖、`drawing.bom_rollup_created` 文案/实体/行/顺序、`rollup_to_json`/`rollup_from_json`。

## 2. 三态分类与合并规则

`cell_state(row, key)`：

- `row.values.get(key) == None` → `CellState::Missing` → 原因 `column missing`；
- `Some(text)` 且 `text.trim().is_empty()` → `CellState::Blank` → 原因 `blank cell`；
- 其它 → `CellState::Value(text.trim().to_string())`。

`PartGroup.cells: BTreeMap<String, CellState>` 记录每个 key 当前所有已见来源行的一致状态；
`conflicts: BTreeMap<String, ConflictReason>` 记录首次冲突的原因（冲突粘滞）。

- **首行（新 part）**：对 `column_keys` 每 key 直接 `cells.insert(key, cell_state(row,key))`。
  `Value` 保留 trim 值；`Missing`/`Blank` 保留首个无值类型（两者都表示无值）。
- **后续行**：若 key 已在 `conflicts` → 跳过（粘滞，不重分类）。
  `incoming = cell_state(row,key)`，与 `group.cells.get(key)` 比对：
  * `Value` vs `Value` 且相等 → 不变（仍为 `Value`）；
  * `Value` vs `Value` 不等 → `ValuesDiffer`；
  * `Value` vs `Missing` → `ColumnMissing`；
  * `Value` vs `Blank` → `BlankCell`；
  * `Missing` vs `Value` → `ColumnMissing`（保留首个无值行的类型）；
  * `Blank` vs `Value` → `BlankCell`（同上）；
  * `Missing`/`Blank` vs `Missing`/`Blank` 任意组合 → **不冲突**，保持 `cells` 中原来的首个无值类型
    （不覆盖；旧行为 `None == None` 不冲突，一致）；
  * 若 `cells.get(key)` 为 `None`（冲突后被 remove 且已在上方跳过，理论上不可达）→ `continue`。
  产生冲突时 `conflicts.insert(key, reason)` 并 `cells.remove(key)`。
- **输出**：`BomRow.values` 由 `cells.into_iter()` 的 `Value(text)` 收集；`Missing`/`Blank` 不进入
  `values`（与旧 `Option::None` 时 `filter_map` 丢弃一致），因此渲染、派生列取值、纸面文本与
  JSON `values` 字节行为不变。
- **确定性**：`column_keys` 顺序来自 `session.bom_columns`（未变）；`groups`/`cells`/`conflicts`
  均为 `BTreeMap`，冲突列表仍按 part 升序再 key 升序；来源遍历顺序未变（`session.drawing_bom`
  顺序，排除 rollup 与活动表）。首 None 类型取决于首次遇到的无值来源行，规则确定。

边界示例：`AL` vs `CU` → `values differ`；`Plate` vs 行无该键 → `column missing`；
`Plate` vs 行有键 `"   "` → `blank cell`；首行缺失、后行空白、第三行 `Plate` → `column missing`
（首 None 类型）；首行空白、后行缺失、第三行 `Plate` → `blank cell`；全体缺失/全体空白/缺失与空白
混合但无值 → 无冲突无诊断；`Plate` vs `"  Plate  "` → trim 后相等、无冲突。

## 3. 既有测试同步（旧 → 新）

### `bom_rollup_conflict_reason.rs`

| 测试名（旧 → 新） | 断言旧（相关项） | 断言新 |
|---|---|---|
| `bomrollup_reason_missing_or_blank_when_a_source_lacks_the_value` → `bomrollup_reason_column_missing_and_blank_cell_when_a_source_lacks_the_value` | `PART_A/DESCRIPTION (missing or blank), PART_B/DESCRIPTION (missing or blank)` | `PART_A/DESCRIPTION (column missing), PART_B/DESCRIPTION (blank cell)`（PART_A 缺键、PART_B `"   "`） |
| `bomrollup_reason_missing_or_blank_when_the_first_source_is_blank` → `bomrollup_reason_column_missing_when_the_first_source_lacks_the_column` | `PART_A/DESCRIPTION (missing or blank)` | `PART_A/DESCRIPTION (column missing)`（首行缺 DESCRIPTION、后行 `Plate`） |
| `bomrollup_reason_all_sources_missing_or_blank_stay_silent` → `bomrollup_reason_all_sources_blank_stay_silent` | 无冲突消息断言（全空白静默） | 断言不变，仅改名（该例实际为两来源均空白） |
| `bomrollup_reason_multiple_conflicts_are_sorted_with_their_reasons` | `PART_A/DESCRIPTION (values differ), PART_A/MATERIAL (missing or blank), PART_B/DESCRIPTION (missing or blank)` | `PART_A/DESCRIPTION (values differ), PART_A/MATERIAL (column missing), PART_B/DESCRIPTION (column missing)`（两处均在 sheet2 缺键） |
| `bomrollup_reason_conflict_list_truncates_after_eight_cells_with_reasons` | `PART_H/DESCRIPTION (missing or blank)`（其余 7 项 `values differ`） | `PART_H/DESCRIPTION (column missing)`（sheet2 缺 DESCRIPTION；其余 7 项 `values differ` 不变；8 项 cap + `... (+1 more)`、总数 9 不变） |
| `bomrollup_reason_values_differ_when_two_sources_disagree` | `(values differ)` | 不变 |
| `bomrollup_reason_agreed_values_emit_only_the_created_diagnostic` | 仅 created | 不变 |
| `bomrollup_reason_conflict_leaves_blank_but_agreed_derived_columns_still_render` | `(values differ)` | 不变（派生/纸面文本断言未动） |
| `bomrollup_reason_diagnostics_keep_created_first_and_conflict_second` | `(values differ)` | 不变 |

### `bom_rollup_conflict_diagnostic.rs`

| 测试名（旧 → 新） | 断言旧 | 断言新 |
|---|---|---|
| `bomrollup_missing_or_blank_value_conflicts_with_a_present_value` → `bomrollup_missing_and_blank_values_conflict_with_a_present_value` | `PART_A/DESCRIPTION (missing or blank), PART_A/MATERIAL (missing or blank)` | `PART_A/DESCRIPTION (column missing), PART_A/MATERIAL (blank cell)`（DESCRIPTION 缺键、MATERIAL `"   "`） |
| `bomrollup_columns_missing_or_blank_on_every_source_are_silent` → `bomrollup_columns_missing_and_blank_on_every_source_are_silent` | 无冲突消息断言（全体缺失/空白静默） | 断言不变，仅改名 |
| 其余 9 个测试（differing/trim/three_sources/sorted/truncates/derived/repeated/persisted 等） | 已为 `(values differ)` 或无冲突 | 不变 |

其它测试检查：`bom_rollup_columns.rs`、`bom/column.rs`、`bom/clear_renumber.rs`、
`tests/drawing_bom_rollup.rs` 的 `bom_rollup_conflict`/`bom_rollup_created` 断言仅 `.any(...)` 或
无原因文本，无需改动。全仓 cad-app 之外无诊断原因精确断言（仅历史验证文档）。

## 4. 新增测试（`bom_rollup_conflict_reason.rs`，4 项）

1. `bomrollup_reason_first_none_kind_is_column_missing_when_missing_precedes_blank`：
   sheet1 PART_A 缺 DESCRIPTION、sheet2 PART_A DESCRIPTION `"   "`、sheet3 `Plate` →
   精确消息 `PART_A/DESCRIPTION (column missing)`（首 None 类型）；不变量/行数不变。
2. `bomrollup_reason_first_none_kind_is_blank_cell_when_blank_precedes_missing`：
   sheet1 `"   "`、sheet2 缺键、sheet3 `Plate` → `PART_A/DESCRIPTION (blank cell)`。
3. `bomrollup_reason_all_sources_missing_stay_silent`：两来源均缺 DESCRIPTION →
   仅 `drawing.bom_rollup_created`，两行 `values` 为空。
4. `bomrollup_reason_missing_and_blank_without_a_value_stay_silent`：sheet1 空白、sheet2 缺键、
   无任何值 → 仅 created（`None == None` 不冲突），两行 `values` 为空。

上述新断言均精确匹配完整冲突消息（`assert_conflict_diagnostic`），不放宽。

## 5. 主控验证命令（本 lane 未运行，均为 NOT RUN）

```text
cargo test -p cad-app --lib bom_rollup
cargo test -p cad-app --lib bom
cargo check -p cad-app --all-targets --locked
cargo clippy -p cad-domain -p cad-db -p cad-store-zip -p cad-app -p cad-ui-core -p cad-host -p cad-constraint -p cad-connector-acadrust -p cad-kernel-solidcore -p cad-cli-tools --all-targets --locked -- -D warnings
cargo fmt --all -- --check
python3 scripts/check-architecture.py
python3 scripts/check-fixture-manifest.py
python3 scripts/check-file-size.py
python3 scripts/check-file-naming.py && python3 scripts/test-check-file-naming.py
python3 scripts/check-command-docs.py && python3 scripts/test-check-command-docs.py
python3 scripts/check-i18n.py
```

本轮无前端/i18n/命令 ID 变化，无需 `npm test`/`npm run build`；未新增截图或运行证据。

## 6. 风险点与边界

- **NOT RUN**：本 lane 只编辑文件，未运行任何测试/构建/截图；所有“应通过”判断来自源码与既有
  测试模式对照。
- 旧 `missing or blank` 不再作为诊断原因输出；若外部消费者（前端/文档/插件/日志分析）曾按该
  字符串匹配，需改为按 `column missing`/`blank cell` 区分——全仓检索（Rust/TS/TSX）未见此类
  消费者，仅有历史验证文档与描述性注释保留该措辞。
- 缺失与空白混合且尚无值时不冲突，并按**先遇到的无值行**定型；若后续有值出现，原因反映首个
  无值来源行而非“最近一次”或“多数”，这是本轮明确约定（测试 1、2 钉住）。
- `PartGroup` 内部字段由 `values: Option<String>` 改为 `cells: CellState`，属私有实现，无公开
  API/schema 影响；输出 `BomRow.values` 仍只含 `Some` 等价值，JSON/渲染/派生不变。
- 文件行数：`app_drawing_bom_rollup.rs` **435**、`bom_rollup_conflict_reason.rs` **564**、
  `bom_rollup_conflict_diagnostic.rs` **565**（均 ≤1000）。
- `ConflictReason`/`CellState` 为模块私有，未导给测试或外部；无死代码（`trimmed_value` 已删除，
  `cell_state` 在首行与后续行共用）。
- 确定性：来源表顺序仍为 `session.drawing_bom` 插入顺序，part/key 均 `BTreeMap` 升序；未引入
  哈希集合或非确定顺序。
- `docs/mechanical-command-target.md` 与 `docs/compatibility.md` 未改（主控负责）。
