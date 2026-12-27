# 验证记录：机械设计域第 158 轮 — `SHEETFORMAT` 迁移清除所有标准图框模板线与陈旧标准锚点标题文本（`sheetformatcleanup`）

分支：`solidworks/r158-sheetformatcleanup`（基于 main `d94574403`，含第 157 轮全部工作）
范围：`cad-app` 图纸 `SHEETFORMAT` 迁移（`app_drawing_sheet/sheet_format.rs`）+ 测试
（新增 `src/tests/drawing/sheet_format_overlap.rs`、`src/tests/drawing/mod.rs` 注册）+ 本文档。
**不改** `frame.rs`（r156 已改）、依赖/patch/schema/minor/命令 ID/前端/i18n/插件/assembly/hole/
loft/EXTRUDECUT。

所有验证由主控执行；本 lane **未运行** 任何 `cargo test` / `cargo build` / `cargo check` /
`npm test` / `npm run build` / `npx tsc` / 截图命令。下方验证命令全部为 **NOT RUN**。本 lane 只用
独立 `rustfmt --edition 2021` 格式化了改动的 Rust 文件（不是 `cargo fmt --all -- --check` 结果）。

## 1. 现行行为核对（r157 之后）

- `current_sheet_format` 未改：多完整框仍按 `SheetFormat::ALL`（A4→A3→A2→A1→A0）顺序返回第一个
  完整边框；无完整框时按 20 条边框模板线段计数唯一最大识别（r157），并列/无边返回 `None`。
- `sheet_format()`：
  - 入口仍要求活动空间 `SpaceId::Paper(layout)`（否则 `drawing.no_sheet`），仅作用于活动图纸。
  - `current == target` → `drawing.sheet_format_unchanged` 早返回（`changes: None`，无 revision/
    undo/对象），**不清理任何东西**（本轮保持，见 §4 边界）。
  - 迁移时 `old_width = current.width()`、`new_width = target.width()`（标题旧锚点按识别格式宽度）。
  - `paper_line(entity, layout)` 只接受 `SpaceId::Paper(layout)` 且 `LayerId(0)` 的 LINE；模板匹配
    只在 layer 0 paper 空间，保留原过滤范围，不扩大到其它图层或 Model 空间。
  - `template_lines(format)` = 4 边框（order 0–3）+ 4 视图区域框（4–7）+ 6 标题栏（8–13）= 14 条；
    5 个格式共 70 条标准模板线段（每对端点在格式间互异）。
  - 目标 14 条 `line_entity` 写入行为、`next_transaction_id()`、staged 事务、`change_set.scope.header()`、
    undo 记录/objects 列表结构均与旧行为一致。
  - 诊断 `drawing.sheet_format` 仍报告 `14 border, view-frame and title-block lines replaced` 与
    `{moved} title text rows moved`（`inserted.len() == 14`、`moved.len()` 为实际移动的字段数）。

## 2. 迁移算法（本轮变更）

### 2.1 模板线删除：所有标准格式

入口不再只取 `border_segments(current) + view_frame_segments(current) +
title_block_segments(current)`（当前格式 14 条），而是收集：

```
old_segments = 所有 format ∈ SheetFormat::ALL 的 template_lines(format)  // 5 × 14 = 70 条
```

删除所有 layer 0 paper-space LINE 中与 `old_segments` 任一条 `same_segment`（双向、1e-9 容差）
匹配的现有实体。效果：

- 单框（既有）：只匹配到该格式的 14 条模板线，行为与旧一致。
- 多完整框叠加（如 A4 + A3）：两套 14 条全删，随后写入目标 14 条，不重复、不残留其它格式。
- 残缺框 / 目标已有线（如 A4 完整 + A3 仅顶边）：A4 14 条与 A3 顶边都删，再写目标 14 条。
- 非标准模板坐标的自定义 layer 0 paper 线不匹配任何标准模板线段 → 保留。
- layer ≠ 0 的 paper 线、Model 空间线（即使坐标恰为模板坐标）不满足 `paper_line` 过滤 → 保留。
- 非 LINE 实体不在删除集合；viewport/layout 记录、视图副本线不动。
- 模板坐标相等的手绘线会被视为模板线（既有精确几何模板匹配模型的固有边界，文档化）。

### 2.2 标题文本规则（`DrawingTitleField::ALL` = Title/Sheet/Scale，逐个字段）

1. **源**：`Paper(layout)` 空间中第一个满足 `anchor_matches(position, field, old_width)` 的 TEXT
   （保持既有“第一个”选择顺序）。
2. **源存在**：
   - 陈旧集合 = `Paper(layout)` 空间中除源实体外、满足 `anchor_matches(position, field,
     format.width())`（任一 `format ∈ SheetFormat::ALL`）的 TEXT（不论图层，与既有锚点文本识别
     一致）。
   - 删除陈旧集合全部实体（包括目标锚点处与源冲突的旧文本、其它格式锚点处残留文本、旧锚点处
     的重复文本）。
   - 源实体只改 `position = field.anchor_on(new_width)`，文本内容/字高/样式等保持，加入
     `moved`（诊断计 `title text rows moved`）。
3. **源不存在**（旧锚点没有该字段文本）：**不动任何文本**——不移动、不删除、不发明。手工摆在
   其它标准锚点的文本保留在原位置；若其位置已是目标锚点则自然保留。该字段不进入 `moved`。
4. 用户拖离所有标准锚点的文本不匹配任何字段锚点 → 不删除、不移动。
5. 每个“有源”字段迁移后恰 1 条文本且位于目标锚点（源移动、其余标准锚点候选删除）；“无源”字段
   保持现状（可能仍在旧标准锚点或不存在，见 §4 边界）。

实现上 `deleted` 先收集全部 70 条模板线匹配实体，再按字段追加陈旧文本（按 `EntityId` 去重），
`moved` 记录源的前后实体；仍为同一条 `sheetformat` staged 事务、一个 revision、一步 undo。

### 2.3 不变项

- 无新命令/命令语法/命令 ID，无 schema/`.ymodel` minor 变化，无前端/i18n/插件改动。
- `SHEETFORMAT` 仅作用于活动图纸；`current_sheet_format`、r157 缺边识别、`sheet_size`、
  `view_region` 均未改；迁移后目标 14 条模板线仍定义新尺寸与视图区域。
- 诊断 code 仍为 `drawing.sheet_format`；unchanged 仍为 `drawing.sheet_format_unchanged`。
- 失败路径（payload 错、无活动图纸、无标准框、layer 0 锁定）行为未变，写前拒绝。

## 3. 测试

### 3.1 新增 `crates/cad-app/src/tests/drawing/sheet_format_overlap.rs`

在 `crates/cad-app/src/tests/drawing/mod.rs` 注册 `mod sheet_format_overlap;`。夹具复制
`sheet_format.rs`/`sheet_format_partial.rs` 的最小 fixture：手动 layout 1（含 layer 0 与 layer 1）
插入 28 条/若干条 layer 0 paper LINE；`paper_text` 在指定格式的 `field.anchor_on(width)` 写入
标题文本；`insert_fixture_entity` 用独立 fixture 事务添加额外实体（非 layer 0 线、Model 线、
自定义线、偏离锚点文本）。断言 helper：`assert_only_template` 断言目标 14 条各恰 1 条、其它 4 个
格式 56 条模板线全不在、layer-0 paper 线总数恰 14；`assert_titles_at` 断言字段内容在目标锚点。

测试清单（10 项）：

1. `single_frame_migration_is_unchanged_and_undo_restores_the_old_frame`：单 A4 完整框 + 3 条 A4
   锚点文本 → `SHEETFORMAT A3`：17 对象、诊断 `A4 -> A3` 与 14 行替换/3 文本移动、revision+1、
   undo+1；恰 A3 14 条（layer 0/paper/`AcDbLine`，draw_order 0–13）、3 字段在 A3 锚点且内容保持；
   一步 undo 恢复 A4 14 条与 A4 锚点文本。
2. `overlapping_complete_frames_migrate_to_one_target_frame_and_undo_restores_both`：A4+A3 各 14
   条完整模板线 + 两套各 3 条锚点文本（值可区分）→ 初始 28 线/6 文本，识别 A4；
   `SHEETFORMAT A3`：17 对象、revision+1、undo+1、诊断含 `A4 -> A3`/14 行/3 文本；恰 A3 14 条
   （无 A4 线、无重复、无其它格式模板线）、`sheet_size=(420,297)`；恰 3 文本在 A3 锚点且内容为
   A4 源值、A3 陈旧文本已删、A4 旧锚点空；一步 undo 恢复 28 线 + 6 文本（A4/A3 各 3 原值）。
3. `overlapping_frames_can_migrate_to_a_third_format`：A4+A3 叠加 → `SHEETFORMAT A2`：恰 A2 14
   条、`sheet_size=(594,420)`、3 文本在 A2 锚点 (467,33)/(530,33)/(467,15) 且为 A4 源值，A3 陈旧
   文本删除、A3 锚点空。
4. `draw_order_of_the_overlapping_frames_does_not_change_the_result`：先放 A3 线/文本、后放 A4
   线/文本 → 仍识别 A4（ALL 顺序）；`SHEETFORMAT A3` 结果同交集规则：恰 A3 14 条、3 文本在 A3
   锚点且为 A4 源值。
5. `unchanged_target_leaves_a_second_standard_frame_in_place`：A4+A3 叠加 + 两套文本 →
   `SHEETFORMAT A4`（current==target）：`changes: None`、objects 空、revision/undo 不变、诊断
   `drawing.sheet_format_unchanged` 含 `already A4`、28 线与 6 文本全部原样保留（unchanged 分支
   不清理，边界文档化）。
6. `complete_frame_plus_a_partial_target_edge_migrates_to_one_target_frame`：A4 完整框 + A3 仅
   顶边（15 线）+ 两套文本，识别 A4 → `SHEETFORMAT A3`：A4 14 条与既有 A3 顶边均删、写 14 条
   A3（各恰 1 条），17 对象；3 文本在 A3 锚点为 A4 源值、A3 陈旧文本删除。
7. `a_field_without_source_text_is_left_untouched`：仅 A4 完整框；Title/Scale 有 A4 锚点文本，Sheet
   无 A4 锚点文本、手工摆在 A2 锚点 (530,33) → `SHEETFORMAT A3`：Title/Scale 移到 A3 锚点；
   Sheet 文本留在 A2 锚点（不移动、不删除、不发明），A4/A3 的 Sheet 锚点为空；
   `drawing_title_fields` 只返回 title/scale 两项。
8. `source_text_moves_and_target_and_other_standard_anchor_texts_are_deleted`：仅 A4 完整框；同一
   Title 字段在 A4（源）、A3、A2 三个标准锚点各一条文本 → `SHEETFORMAT A3`：恰剩 1 条文本，位于
   A3 锚点且为 A4 源值；A3 与 A2 陈旧文本均删除。
9. `non_template_lines_other_layers_models_and_off_anchor_texts_are_kept`：A4+A3 叠加 + 自定义
   layer 0 paper 斜线 + layer 1 paper 线（坐标恰为 A3 边框模板线）+ Model 空间线（坐标恰为 A3
   右边框）+ 两套文本 + 偏离锚点文本 (20,20) `NOTE` → `SHEETFORMAT A3`：A3 14 条各恰 1 条、无
   A4/其它格式模板线、layer-0 paper 线 15（14+自定义）、自定义线保留、layer 1 线保留、Model 线
   保持、文本 4 条（3 移动 + `NOTE` 原位）、A3 陈旧文本删。
10. `overlapping_frames_keep_viewports_and_default_title_texts`：`MAKEDRAWING` A4（14 线 + 默认
    3 文本 + 1 viewport）+ 添加 A3 14 线与 A3 3 文本 → `SHEETFORMAT A3`：17 对象、恰 A3 14 条、
    viewport clips 不变、`sheet_size=(420,297)`、3 文本在 A3 锚点且为 A4 默认值（`YACR DRAWING`/
    `SHEET 1/1`/`SCALE 1:` 前缀），A3 陈旧文本删除。

### 3.2 既有断言同步

核对 grep `sheet_format`/`SheetFormat`/`drawing.sheet_format` 于 `crates/cad-app/src/tests/drawing/`、
`crates/cad-app/tests/`：

- `sheet_format.rs`：夹具均为单格式模板（A4 或 A3）或完整边框+受控编辑（移动标题、删视图框线、
  锁定 layer 0 等），删除集合 70 条中只匹配到当前 14 条，行为与旧一致；标题源/锚点场景中没有
  其它标准锚点文本，新陈旧删除不触发。断言无需修改（未放宽）。
- `sheet_format_partial.rs`：单 A3/A2 模板与手工无框 layout；标题均在当前锚点唯一，诊断消息
  文本（`14 border, view-frame and title-block lines replaced`）本轮未改，断言无需修改。
- `sheet_size_borders.rs`：不调用 `sheet_format()`，`sheet_size` 未改，无需修改。
- `sheet_numbers.rs`/`drawing_sheet.rs`/`multisheet.rs`/`sheet_view_region.rs`：仅 `MAKEDRAWING`/
  `NEWSHEET` 格式 payload 或单格式 `SHEETFORMAT`；无多标准锚点叠加，无需修改。
- `crates/cad-app/tests/*.rs`：grep 无 `sheet_format` 依赖。
- 无旧断言放宽；诊断消息未改所以无需同步消息断言。

## 4. 边界 / 风险点

1. **多框全清**：迁移（current != target 且识别到 current）时删除全部 70 条标准模板线匹配实体
   并只写目标 14 条；迁移后图面只剩一套目标标准框。
2. **unchanged 分支不清理**：`current == target` 早返回保持原状；若图上叠加了其它完整框/陈旧
   文本而识别出的 current 恰等于目标，`SHEETFORMAT` 不删除它们（既有分支，本轮未改并测试）。
3. **无源字段不动文本**：旧锚点没有该字段文本时，不移动/不删除/不发明；其它标准锚点的手工文本
   保留原位（可能不在目标锚点）。要清理此类残留，需该字段在旧锚点有源文本后重新迁移。
4. **相同坐标手绘线视为模板线**：与 70 条标准模板线段坐标（双向、1e-9 容差）相同的手绘 layer 0
   paper 线会被删除——既有精确模板匹配模型的固有边界；非标准坐标线保留。
5. **标题文本图层**：源/陈旧文本按 `Paper(layout)` 空间匹配（与既有 `DRAWTITLE`/`drawing_title`
   锚点识别一致），不限图层；非文本实体不受标题规则影响。
6. **标题源缺失的罕见多框场景**：current 格式缺某字段文本，而其它标准框有该字段文本 → 保留全部
   候选文本原位（文档化边界，不丢内容）。
7. **识别/尺寸未改**：多完整框仍按 ALL 顺序识别；迁移后目标 14 条模板线决定 `sheet_size`/
   `view_region`；r157 缺边识别不变。
8. **诊断与对象计数**：`inserted.len()` 恒 14、`moved.len()` 为实际移动字段数（≤3）；被删除的
   陈旧文本/多框线数不计入消息计数（消息文本与数量断言沿用既有）；`outcome.objects` 仍为 14 新
   线 + 移动文本 id，不含被删实体。
9. **文件规模**：`sheet_format.rs` 387 行（原 352），新测试 967 行，均 ≤1000 行；无 `part<数字>`
   命名、无新 Rust 诊断、无 enum/namespace/参数属性。
10. **未测试的 r158 旧断言变化**：本轮未发现需同步的旧断言；若主控全量运行发现，需按新行为同步
    而不放宽。

## 5. 主控验证命令（全部 NOT RUN）

```text
cargo test -p cad-app --lib drawing::sheet_format_overlap --locked             NOT RUN
cargo test -p cad-app --lib drawing::sheet_format --locked                     NOT RUN
cargo test -p cad-app --lib drawing::sheet_format_partial --locked             NOT RUN
cargo test -p cad-app --lib drawing --locked                                   NOT RUN
cargo test -p cad-app --lib sheet --locked                                     NOT RUN
cargo check -p cad-app --all-targets --locked                                  NOT RUN
cargo clippy -p cad-domain -p cad-db -p cad-store-zip -p cad-app -p cad-ui-core -p cad-host -p cad-constraint -p cad-connector-acadrust --all-targets --locked -- -D warnings  NOT RUN
cargo fmt --all -- --check                                                     NOT RUN
python3 scripts/check-file-size.py                                             NOT RUN
python3 scripts/check-file-naming.py                                           NOT RUN
python3 scripts/check-command-docs.py                                          NOT RUN
python3 scripts/check-i18n.py                                                  NOT RUN
```
