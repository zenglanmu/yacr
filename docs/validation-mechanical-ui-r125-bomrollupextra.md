# 机械设计域 R125 lane `bomrollupextra` 验证记录

分支：`solidworks/r125-bomrollupextra`（基于 main `adfcb56b2`）
状态：**全部 NOT RUN**（按本轮 lane 约束未运行 cargo/npm/截图命令；编译、契约测试与门禁由主控执行）。

## 1. 变更范围

- `crates/cad-app/src/app_drawing_bom_rollup.rs`：`BOMROLLUP` 汇总额外列、把
  `&session.bom_columns, &session.bom_derived` 传给共享 `render_rows`、更新诊断文案、在
  `tables/bom-rollup.json` 每行持久化可选 `values`。
- `crates/cad-app/src/app_drawing_bom_columns.rs`：`rebuild_every_table` 不再跳过 rollup 表，
  `BOMCOLUMN`/`BOMDERIVED` 定义变化时 rollup 表与普通表一样通过共享渲染器重排（否则 rollup
  建表后再定义派生列/额外列会永久显示旧列集；rollup 行仍只读）。
- `crates/cad-app/src/drawing_bom/validate.rs`：仅更新 `DrawingBomTable.rollup` 字段注释（不改
  `validate` 语义；它本来就允许 rollup 行带 `values`，不限制 key 集合）。
- `crates/cad-ui-core/src/session/bom_export.rs`：`BOMEXPORT` 对 rollup 表改为与打印一致
  （基础三列 + 额外列 + 派生列）。
- 测试：
  - 新增 `crates/cad-app/src/tests/drawing/bom_rollup_columns.rs`（注册于
    `crates/cad-app/src/tests/drawing/mod.rs`）。
  - 同步 `crates/cad-app/src/tests/drawing/bom/column.rs` 旧 rollup 断言（额外列头现在会打印；
    只在单一来源有值的 DESCRIPTION 仍不带入）。
  - 扩展 `crates/cad-app/tests/drawing_bom_rollup.rs`：rollup 行 `values` 随保存/重开保持。
  - 扩展 `crates/cad-ui-core/src/session/tests/tests_commands/bom_export.rs`：rollup CSV 含
    额外/派生列精确字节断言。
  - 扩展 `crates/cad-store-zip/tests/drawing_bom_minor.rs`：rollup 行 `values` 经归档透传。
- 无 schema / `FORMAT_MINOR` 变化（仍为 43 档；`values` 是行内可选字段）。
- 未改前端 / i18n / 依赖 / 其它 BOM 文件。

## 2. 规则

### 2.1 额外列汇总

- 零件组 = 所有非 rollup、非目标图纸的 BOM 表中 `PART` 名相同的来源行。
- 对 `session.bom_columns` 的每个额外列 key：收集组内**所有来源行**在该 key 的
  `row.values.get(key)`。
  - 全部存在、`trim()` 后非空、且 `trim()` 后彼此相同 → rollup 行
    `values[key] = <trim 后文本>`（存 trim 后值）。
  - 任一来源行缺失、trim 后为空（含纯空白）、或 trim 后不一致 → 不写入该 key，单元格由
    `render_rows` 打印为空。
- 只考虑 `session.bom_columns` 中已定义的 key；行上残留的已删除列值不参与 rollup。
- `BOMSET` 本身已 trim 并删除空值；从旧文档载入的行可能带未 trim/纯空白值，rollup 比较时同样
  按 trim 规则处理（测试直接注入此类行）。

### 2.2 派生列

- 不落任何派生值；由共享 `render_rows`（`app_drawing_bom.rs`）从 rollup 行的
  `row.quantity × row.values[source]` 数值计算并格式化为两位小数。
- 当某零件全部来源行额外列同值 `v` 时，rollup 的 `Σqty × v` 等于各来源行 `qty × v` 之和；
  额外列因缺失/空白/冲突未带入时，rollup 行没有 `source` 值，派生单元格为空（沿用
  `render_rows` 对缺失/非数值源的处理）。
- `BOMEXPORT` 复用同一 `BomDerivedColumn::value` helper，输出与打印一致。

### 2.3 QTY / 重编号 / cap / sources

- 按 PART 名汇总 QTY（饱和相加），按 PART 名排序重新编号 1..N，`BOM_CAP` 检查与 `sources`
  （来源图纸列表）保持不变；仍拒绝已有 BOM 的活动图纸（`drawing.bom_exists`）。

### 2.4 只读

- rollup 行编辑/模板/清除/重编号/插入/复制/排序/模板保存仍按 `drawing.bom_rollup` 拒绝
  （测试覆盖 `BOMSET`、`BOMDELETE`、`BOMCLEAR`、`BOMRENUMBER`、`BOMINSERT`、`BOMTEMPLATE`、
  `BOMTEMPLATESAVE`）。
- `BOMCOLUMN` / `BOMDERIVED` 是文档级定义命令，不是对活动表的行编辑；允许执行并重排所有表
  （含 rollup 表），不会修改 rollup 行。

## 3. 渲染与布局

- rollup 表模板仍只有三个基础表头（ITEM/PART/QTY）；额外列/派生列由 `render_rows` 追加列宽、
  表头与单元格。
- 有额外列时基础 y 使用 `BOM_Y_WIDE = 50`，无额外列时使用 `BOM_Y = 12`（测试断言表头 y：
  3 行 + 额外列 = 76.5；2 行 + 无额外列 = 30.5）。
- 诊断 `drawing.bom_rollup_created` 新文案：

  `BOMROLLUP: aggregated <n> source sheet(s) into <m> read-only rows on layout <id>; <e> extra column(s) rolled up where every source row agrees and <d> derived column(s) rendered`

  其中 `<e>` = `session.bom_columns.len()`，`<d>` = `session.bom_derived.len()`；不再包含
  `NOT IMPLEMENTED`。
- `cad_status.drawingBom` 的行投影直接读 `table.rows`（`values` 与派生值自动带出），无需改动。

## 4. 持久化（`tables/bom-rollup.json`，minor 43 不变）

- `rollup_to_json`：每行在 `item/part/quantity` 之外，当 `values` 非空时写
  `"values": { "<KEY>": "<text>", ... }`；空 map 省略（与 `DrawingBomTable::to_json` 一致）。
- `rollup_from_json`：
  - 缺省 `values` → 空 map（旧文档兼容）。
  - `values` 非对象 → `drawing.bom_rollup_row: row {i} values is not an object`。
  - 值非字符串 → `drawing.bom_rollup_row: row {i} value "{key}" is not a string`。
  - key 不符合大写/数字/下划线且 1..=16、或文本 >128 字节/含控制字符 →
    `drawing.bom_rollup_row: row {i} value "{key}" is invalid`。
  - 空字符串值忽略（不入 map），其余字符串原样保存在 `BomRow.values`。
- `DrawingBomTable::validate` 不限制 `values` key 集合；rollup 行带 `values` 无需放宽校验；
  普通表的校验语义不变。
- 边界：
  - 旧读取器（本功能之前的 `rollup_from_json`）只读 item/part/quantity，忽略未知 `values`
    字段：新→旧可打开，但保存会丢失 rollup 行的额外列值（打印几何文本仍在图纸中）；旧→新
    载入为空格值。这是可选行字段的无 minor 演进代价，如实记录。
  - `BOMROLLUP` 仍不能在同一张已有 BOM（含 rollup）的图纸上重跑（`drawing.bom_exists`）；
    刷新方式是新开空图纸再运行 `BOMROLLUP`（旧 rollup 表不作为来源）。
  - 撤销只回退图纸实体（现有 BOM 编辑机制，session 行不回退）；测试断言 undo 后 rollup 图纸
    TEXT 消失而 session rollup 行保留。

## 5. `BOMEXPORT` 决策

- 之前 `bom_export_csv` 对 `table.rollup` 跳过额外列与派生列；现删除该分支，rollup 与普通表
  一样输出 基础三列 + 额外列（缺失空）+ 派生列（`qty × 源额外列` 两位小数），与打印一致。
- 非 rollup 表输出不变。
- 移除 rollup 行的额外列/派生列之前，rollup 导出的 CSV 只有三列；这是本轮的用户可见变化。

## 6. 测试清单

`crates/cad-app/src/tests/drawing/bom_rollup_columns.rs`：

1. `bomrollup_rolls_up_agreed_extra_values_and_renders_derived_columns`：两来源图纸
   （A qty2+3 / B 单表 qty1 / C qty1+2 且 DESCRIPTION X/Y 冲突）；断言 rollup 行 values
   （A {DESCRIPTION:Plate, WEIGHT:2.5}、B {DESCRIPTION:Shaft}、C {}）、诊断计数
   `2 extra column(s)` / `1 derived column(s)` 且无 `NOT IMPLEMENTED`、一事务一步撤销计数、
   rollup 图纸 TEXT 含列头 DESCRIPTION/WEIGHT/TOTAL/TOTAL2 与 A 的 `Plate`/`2.5`/`12.50`、
   B/C 的 X/Y/派生值不出现、无额外列的 old layout 对照在测试 3；并断言加列后 rollup 表头 y。
2. `bomrollup_drops_missing_blank_and_conflicting_extra_values`：B 两表仅一表有 DESCRIPTION
   → 不带入（qty 仍 2）；`"  "` 空白视同缺失；`" Common "` trim 后等值 → 存 `"Common"`。
3. `bomrollup_without_extra_columns_keeps_the_three_column_layout_and_undoes`：无额外/派生列时
   仅三列、`BOM_Y=12`（表头 y 30.5）、诊断 `0 extra column(s)` / `0 derived column(s)`、一步
   Undo 移除图纸实体、session 行保留（既有机制）。
4. `bomrollup_json_round_trips_extra_column_values_and_accepts_legacy_rows`：
   `rollup_to_json`/`rollup_from_json` 保持 A 两键、C 空（空 map 省略）；旧行缺 `values` →
   空 map；`values` 非对象 / 值非字符串 / 非法 key 的错误码与消息。
5. `bomrollup_stays_read_only_and_a_new_rollup_picks_up_changed_sources`：只读命令保持
   `drawing.bom_rollup` 拒绝；改来源 WEIGHT 使其冲突后在新图纸重跑 rollup → WEIGHT 被清空、
   DESCRIPTION 保留。

同步/扩展测试：

- `crates/cad-app/src/tests/drawing/bom/column.rs`：
  `bomrollup_sums_every_sheet_into_one_read_only_table` 旧断言改为额外列头会打印、单来源
  DESCRIPTION 值不带入（`SHEET ONE` 仍不出现）。
- `crates/cad-app/tests/drawing_bom_rollup.rs`：
  `a_bom_rollup_persists_its_rolled_up_extra_column_values`：两来源 WEIGHT 均 2.5 + 派生 TOTAL；
  snapshot 中 BomRollup 行 `values.WEIGHT == "2.5"`；install 后 session rollup 行 values 保持、
  图纸 TEXT 含 WEIGHT/2.5/TOTAL/10.00。
- `crates/cad-ui-core/src/session/tests/tests_commands/bom_export.rs`：
  `bomexport_rollup_rows_include_extra_and_derived_columns`：rollup CSV 精确为
  `ITEM,PART,QTY,WEIGHT,TOTAL\r\n1,A,2,2.5,5.00\r\n2,B,1,,\r\n`，且不 bump 图纸 revision。
- `crates/cad-store-zip/tests/drawing_bom_minor.rs`：rollup fixture 行增加可选 `values`，断言
  读回保持、minor 仍为 43。

## 7. 主控验证命令（均 **NOT RUN**）

```bash
cd /home/zenglanmu/sources/rust/yacr-worktrees/r125-bomrollupextra
cargo test -p cad-app bomrollup --locked
cargo test -p cad-app --test drawing_bom_rollup --locked
cargo test -p cad-ui-core bom_export --locked
cargo test -p cad-store-zip --test drawing_bom_minor --locked
cargo check -p cad-app -p cad-ui-core -p cad-store-zip --all-targets --locked
cargo fmt --all -- --check
python3 scripts/check-file-size.py
python3 scripts/check-file-naming.py
```

## 8. 边界与未做

- 不汇总每个来源行的数量（per-source quantities）、不汇总不在 `session.bom_columns` 中的其它列。
- rollup 表自身模板仍是默认模板（rollup JSON 不存模板/额外列宽）；`extra_widths` 的 per-sheet
  宽度覆盖不适用于 rollup 表（默认 `DEFAULT_EXTRA_WIDTH`）。
- 本轮未改 `BOMEXPORT` 对非 rollup 表的任何行为；未改前端/i18n/状态 wire 结构。
- 全部验证结果 NOT RUN；运行证据由主控补录。
