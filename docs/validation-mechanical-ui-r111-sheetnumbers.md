# R111 `sheetnumbers` 验证记录（机械设计域工程图：标题栏页码 `SHEET n/N` 自动维护）

分支：`solidworks/r111-sheetnumbers`（工作树 `r111-sheetnumbers`，基于 main `8613d15bf`，含第 109
轮 `MAKEDRAWING/NEWSHEET [A4|A3|A2|A1|A0]` 与第 110 轮图纸格式视图投影区全部工作）。
范围：图纸标题栏的 Sheet 页码字段随 `MAKEDRAWING` / `NEWSHEET` / `LAYOUT COPY` /
`LAYOUT DELETE` 自动维护为 `SHEET <位置>/<总数>`（位置按 `DrawingDatabase::layouts()` 的
LayoutId 升序，即布局表顺序/标签顺序）。

**无 schema / minor 变更（只改写既有 TEXT 实体文本）；无新增 CommandId / 命令名 / payload /
前端生产逻辑 / i18n 文案改动。**

按 lane 约束未运行 `cargo test`/`cargo build`/`cargo check`/`cargo fmt --all`/`cargo clippy`/
任何截图命令；下列验证命令全部 NOT RUN，由主控执行。（仅对本 lane 改动的 Rust 文件运行了
`rustfmt --edition 2021` 做源码格式化，并做了行数统计；没有构建或测试。）

## 1. 共享 helper（`crates/cad-app/src/drawing_title.rs`）

- `pub(crate) fn sheet_number_text(index: usize, total: usize) -> String`：
  `format!("SHEET {index}/{total}")`。
- `pub(crate) fn parse_sheet_number(text: &str) -> Option<(usize, usize)>`：
  **精确**匹配 `SHEET <d+>/<d+>`——大写 `SHEET ` 前缀（一个空格、大小写敏感）、其余部分只允许
  ASCII 数字与**一个** `/`、无额外空白/后缀/前缀；`/` 两侧都必须非空。前导零按数字解析
  （`SHEET 01/02` → `(1, 2)`，改写时写规范形式 `SHEET i/N`）。其它文本（`SHEET A/B`、
  `SHEET A`、`SHEET 1/2 EXTRA`、`sheet 1/2`、`SHEET 1 / 2`、前后空白等）返回 `None`。
- `pub(crate) fn is_default_sheet_number(text: &str) -> bool`：`parse_sheet_number(text).is_some()`。
- `DrawingTitleField::default_text` 的 `Sheet` 分支改为 `sheet_number_text(1, 1)`（仍是
  `"SHEET 1/1"`，单张图纸默认值不变；多张图纸的页码由 `create_sheet` 按位置直接写出）。
- `pub(crate) fn anchor_matches(position, field, sheet_width) -> bool`（原私有函数改为
  `pub(crate)`，公式与容差不变）：与 `DRAWTITLE` 相同的 `1e-6` x/y/z 锚点匹配。
- `pub(crate) struct SheetNumberPatch { before: DbEntity, after: DbEntity }` 与
  `pub(crate) fn renumber_sheet_titles(drawing: &DrawingDatabase, layouts: &[LayoutId]) -> Vec<SheetNumberPatch>`：
  按 `layouts` 顺序 `i = 1..n`，对每个 layout：
  1. 用该 layout 自己的 `sheet_width(drawing, layout)`（= `sheet_size(drawing, layout).0`；
     图框缺失/不完整回退 A4 297）计算 `DrawingTitleField::Sheet.anchor_on(W)`；
  2. 用 `field_entity(drawing, layout, Sheet)` 定位——**复用 `DRAWTITLE` 的查找规则**：在该 layout 的
     `SpaceId::Paper(layout)` 中按实体表顺序取**第一个**锚点匹配的 TEXT 实体（多处同锚点取第一个，
     与 `DRAWTITLE` 一致）；
  3. 若该 TEXT 的 `text` 是默认样式（`is_default_sheet_number`）且不等于目标
     `SHEET i/n`，生成 `before`/`after` 两个 TEXT 实体（同 id、同坐标/样式/图层/绘制顺序等其它
     字段，只改 `text`）；
  4. 锚点缺失、锚点实体不是 TEXT、或文本不是默认样式 → 跳过，不报错（保留用户自定义文本）；
  5. 只计算替换列表，不直接写库；调用方把 `(after.id, Some(after))` 并入**同一条**
     `apply_drawing_changes_with_blocks_display_layers_and_layouts*` 批写，
     并把 `(id, Some(before), Some(after))` 并入同一撤销记录。

## 2. 命令集成点（同一事务 / 同一撤销记录）

| 命令 | 集成 |
|---|---|
| `MAKEDRAWING [format]` / `NEWSHEET [format]`（`app_drawing_sheet/sheet_w.rs::create_sheet`） | 新 layout 取 `next_layout_id()`（恒为最大 id+1，排在布局表末尾）；`total = 现有 layout 数 + 1`、`index = total`；新 sheet 的 Sheet 标题文本直接写 `SHEET {index}/{total}`（首张 `MAKEDRAWING` = `SHEET 1/1`）。既有 layout 经 `renumber_sheet_titles` 改写并合入同一次 `apply_drawing_changes_with_blocks_display_layers_and_layouts_and_styles` 批写与同一 `DrawingUndoRecord`（`patches` 追加旧标题的 `before/after`）。新 sheet 的实体 id 仍在 `outcome.objects`；既有 `drawing.sheet_created` 诊断文本未改。 |
| `LAYOUT COPY <source> <new>`（`app_layout_copy.rs::copy_layout`） | 新 layout 取 `next_layout_id()`，排在末尾，`total = 现有 layout 数 + 1`、新 sheet 位置 = total。被复制的 paper 实体（含源 sheet 的 Sheet 标题 TEXT）用新 id 克隆进新 layout 的 paper 空间；在待写入的克隆实体中按源图框宽度 `sheet_width(candidate, source_id)` 的 Sheet 锚点取**第一个** TEXT，若其为默认样式则直接改写为 `SHEET {total}/{total}`（自定义文本保持原样）；既有 layout 经 `renumber_sheet_titles` 改写为新总数。克隆实体与旧标题改写都在同一次 `apply_drawing_changes_with_blocks_display_layers_and_layouts` 批写、同一撤销记录（克隆实体 `None → Some`；旧标题 `Some(before) → Some(after)`）。`outcome.objects` 仍只含克隆实体 id；既有诊断（`layout.copied` / `layout.copy.viewport_frame` / `layout.copy.viewport_frames`）文本未改。 |
| `LAYOUT DELETE <name>`（`app_layout/layout_command.rs`） | 删除前先按布局表顺序计算剩余 layout 列表（排除被删 layout）；`renumber_sheet_titles(candidate, remaining)` 改写剩余 sheets 的默认页码。**同一批**里同时写入：被删 layout 的 paper 实体删除（`Some(before) → None`）、剩余 sheets 的标题更新（`Some(before) → Some(after)`）、以及 layout 行删除；同一 `DrawingUndoRecord`（`patches` + `layout_patches`）。最后一张仍按 `layout.last_layout` 在任何写入之前拒绝（拒绝无改写、无 revision、无撤销）；活动 layout 被删的回退（第一个剩余 layout，否则 model）与 maximized 标记清理与原来一致；非活动 sheet 删除同样会 renumber。诊断：保留 `layout.deleted`；当被删 layout 含有**非视口帧**的 paper 实体时追加 `layout.delete.paper_entities`（"removed N paper-space entity/entities with the deleted layout"）。 |
| `LAYOUT RENAME` | 不改（页码按位置，不按名称）。 |

### 2.1 `LAYOUT DELETE` 的 paper 实体行为变化（需主控知悉）

原实现只在被删 layout 的 paper 实体恰好是 viewport 帧时把帧与 layout 同批删除；含图框/标题文本等
其它 paper 实体的 layout 会走 `cad_db::DrawingDatabase::delete_layout`，因 `layout.in_use` 被拒绝
（即 `MAKEDRAWING`/`NEWSHEET` 创建的图纸实际上无法通过 `LAYOUT DELETE` 删除）。本轮为了让
"删除图纸后对其余 sheet 维护 `SHEET i/N`" 对真实图纸可达，`LAYOUT DELETE` 改为把被删 layout 的
**全部 paper 空间实体**（图框、标题栏、标题 TEXT、纸面注释、viewport 帧及其它纸面内容）与 layout
行、plot settings 放在同一批删除并记录同一撤销补丁（与 `ERASE` 一样经合并批写的验证路径；若其中
任一实体在锁定图层上，整次删除按既有图层锁规则拒绝且不写入任何内容）。`cad-db` 自身的
`delete_layout` / `layout.in_use` 规则未改（其单元测试不受影响）。`LAYOUTMERGE` 未改（见边界）。

## 3. 撤销覆盖

- `create_sheet`（MAKEDRAWING/NEWSHEET）：`entity_changes` 同时包含新 sheet 的插入与既有 sheets
  的标题更新；撤销记录的 `patches` 对既有标题携带 `before`/`after`，因此一步撤销既移除新 sheet
  的实体与 layout，也把旧 sheets 的页码恢复为上一状态。
- `copy_layout`：克隆实体为插入补丁，旧标题改写带 `before`/`after`；一步撤销移除新 layout 与
  克隆实体（含新标题），并恢复旧 sheets 的页码。
- `LAYOUT DELETE`：被删 layout 的每个 paper 实体记录 `Some(before) → None` 的删除补丁，配合
  layout 删除补丁；一步撤销同时恢复 layout、其全部 paper 实体、以及剩余 sheets 的旧页码，同时
  撤销记录内的旧标题补丁恢复其它 sheets 的 `before` 文本。

## 4. 边界 / 规则

- 位置编号按 `DrawingDatabase::layouts()` 顺序：底层为 `BTreeMap<LayoutId, Layout>`，即 LayoutId
  升序；`MAKEDRAWING`/`NEWSHEET`/`LAYOUT COPY` 的新 layout 使用 `next_layout_id()`（最大 id+1），
  所以总是追加在末尾。`LAYOUT RENAME` 不改变位置或名称到页码的映射。
- 默认样式判定**只按文本形状**：用户在 `DRAWTITLE SHEET ...` 写入形如 `SHEET <d>/<d>` 的文本
  （例如 `"SHEET 9/9"`）会在下一次 renumber 被按位置改写；其它文本（含 `"SHEET A"`、
  `"SHEET A/B"`、`"SHEET 1/2 EXTRA"`、`"CUSTOM"`、`"DRAWING"`）保留不动。
- 锚点/文本缺失：手工 layout 无标题栏、或标题实体不在锚点 → 跳过不报错；该 layout 仍占据一个位置
  （总数包含所有 layout）。历史文档里已经错误的页码（如所有 sheet 都是 `SHEET 1/1`）会在下一次
  `NEWSHEET` / `LAYOUT COPY` / `LAYOUT DELETE` 时修正为当前总数。
- 每个 layout 使用自己的图框宽度（`sheet_size`，A4 回退）；A3/A2 等混合格式多 sheet 各自按自己的
  锚点定位并改写，位置不变（只改文本，不动坐标）。
- 同锚点多个 TEXT：与 `DRAWTITLE` 一致，取实体表顺序中的**第一个** TEXT；其余同锚点文本不参与。
- `LAYOUT NEW` / `LAYOUTWIZARD` / `LAYOUTMERGE` 不在本轮 renumber 集成范围内：前两者创建的
  layout 通常无标题栏（若其 paper 空间有默认样式 TEXT，下一次有标题栏的 sheet 变更时仍按位置被
  renumber；本轮不为它们单独触发）；`LAYOUTMERGE` 删除源 layout 并把其 paper 实体移入目标 layout
  后，剩余 sheets 的页码本轮**不**重算（已知边界，未改其既有行为/诊断）。
- 页面文本长度上限仍由 `DRAWTITLE` 的 256 字节限制约束（本轮不改）。
- 持久化：仅普通 TEXT 实体文本改写，无新表/字段/minor 变更；`.ymodel` 保存/打开按既有实体路径。
- `create_sheet` 既有 `drawing.sheet_created` 诊断文本里仍提到 “sheet text … NOT IMPLEMENTED for
  a fresh sheet”（历史文案）；按"不破坏既有诊断文本"本轮未改，实际 Sheet 页码已写入并自动维护。

## 5. 测试

### 5.1 既有测试同步

- `crates/cad-app/src/tests/drawing/multisheet.rs`
  `newsheet_accepts_a_sheet_format_and_bare_newsheet_stays_a4`：A2 第二张 sheet 的 Sheet 文本期望
  由 `"SHEET 1/1"` 改为 `"SHEET 2/2"`（同位置 `(530, 33)`、其余断言不变）。
- 已 grep 其余 `SHEET 1/1`/`SHEET` 断言：`drawing_sheet.rs` 的单张 `MAKEDRAWING` 用例
  （A4/A3/A0、标题栏默认值）仍为 `SHEET 1/1`，未改；`tests/layout_copy.rs`、
  `tests/layout_commands/*`、`layout_viewport_frames.rs` 的布局删除/复制用例 fixture 无标题文本，
  行为与诊断保持不变，未改。

### 5.2 新增测试（`crates/cad-app/src/tests/drawing/sheet_numbers.rs`，已在
`crates/cad-app/src/tests/drawing/mod.rs` 注册 `mod sheet_numbers;`）

1. `sheet_number_helpers_recognize_only_the_default_shape` — `sheet_number_text` 输出；
   `parse_sheet_number` 正例（含前导零规范化）与反例（大小写/空白/多 `/`/非数字/后缀/空串）；
   `is_default_sheet_number` 一致。
2. `makedrawing_keeps_sheet_one_of_one_on_a4_and_a3` — `MAKEDRAWING`（A4）Sheet1 =
   `SHEET 1/1`、锚点 `(233, 33)`；`MAKEDRAWING A3` 仍 `SHEET 1/1`、锚点 `(356, 33)`。
3. `newsheet_renumbers_every_sheet_and_one_undo_restores_the_previous_numbers` — `MAKEDRAWING` +
   `NEWSHEET`（A4）+ `NEWSHEET A2`：三张依次 `SHEET 1/3`/`SHEET 2/3`/`SHEET 3/3`；Sheet1/2 保持
   A4 锚点 `(233, 33)`、新 A2 sheet 用 `(530, 33)`；活动空间切到新 sheet；一次 revision 与一步
   undo；连续两次撤销：回到 2 张时 `SHEET 1/2`/`SHEET 2/2` 且第三张实体消失，再回到 1 张
   `SHEET 1/1`（每次撤销都是反向的一次 revision，共 `before + 4`）。
4. `custom_text_survives_newsheet_and_only_the_default_shape_is_rewritten` — Sheet1 经
   `DRAWTITLE SHEET CUSTOM` 后 `NEWSHEET`：保持 `CUSTOM`，Sheet2 为 `SHEET 2/2`；写入
   `SHEET 9/9` 后被下一次 `NEWSHEET` 改写为 `SHEET 1/3`（其余 `SHEET 2/3`/`SHEET 3/3`）；
   `SHEET A/B` 与 `SHEET 1/2 EXTRA` 在再下一次 `NEWSHEET` 后保持原样。
5. `layout_copy_renumbers_all_sheets_and_one_undo_restores_two_sheets` — 2 张
   （`SHEET 1/2`/`SHEET 2/2`）后 `LAYOUT COPY Sheet1 Sheet1Copy`：ids 顺序为 copy 最后，页码
   `SHEET 1/3`/`SHEET 2/3`/`SHEET 3/3`；copy 的 Sheet 文本在 A4 锚点 `(233, 33)`、实体数 17；
   源标题实体 id 不变、copy 标题 id 不同（fresh id）；revision +1、undo depth +1；一步撤销回到
   2 张、`SHEET 1/2`/`SHEET 2/2`、copy 的 paper 实体全部消失。
6. `layout_delete_renumbers_remaining_sheets_and_undo_restores_them` — 3 张
   （`SHEET 1/3`..`SHEET 3/3`）后关掉活动 sheet1，删除中间的非活动 Sheet2：剩 2 张
   `SHEET 1/2`/`SHEET 2/2`，活动空间保持 Sheet1，Sheet2 的 17 个 paper 实体全部消失，诊断含
   `layout.deleted` 与 `layout.delete.paper_entities`，revision +1、undo depth +1；撤销后恢复
   3 张与 `SHEET 1/3`..`SHEET 3/3`、Sheet2 的 17 个实体（撤销本身再 +1 revision，即
   `before + 2`）。随后删除活动 Sheet2：剩余
   Sheet1/Sheet3 为 `SHEET 1/2`/`SHEET 2/2`，活动空间回退到 Sheet1。
7. `layout_delete_last_sheet_refuses_without_renumbering` — 单张 `MAKEDRAWING` 后
   `LAYOUT DELETE Sheet1`：`layout.last_layout` 拒绝，revision / undo depth / 页码 /
   `(233, 33)` 锚点 / 17 个实体都不变。
8. `missing_title_blocks_are_skipped_and_stale_numbers_are_corrected` — 手建三个 layout
   （1、3 只有 A4 锚点上的旧 `SHEET 1/1` 标题 TEXT，2 无标题栏）后 `NEWSHEET`：结果依次
   `SHEET 1/4`、`None`、`SHEET 3/4`、`SHEET 4/4`（缺标题跳过且仍计位置；旧错误页码被修正）。

## 6. 主控验证命令（全部 NOT RUN）

```bash
git -C /home/zenglanmu/sources/rust/yacr-worktrees/r111-sheetnumbers status --porcelain
cargo fmt --all -- --check
cargo test -p cad-app --lib tests::drawing::sheet_numbers --locked
cargo test -p cad-app --lib tests::drawing::multisheet --locked
cargo test -p cad-app --lib tests::drawing::drawing_sheet --locked
cargo test -p cad-app --lib tests::layout_copy --locked
cargo test -p cad-app --lib tests::layout_commands --locked
cargo test -p cad-app --lib tests::layout_viewport_frames --locked
cargo test -p cad-app --lib tests::drawing --locked
cargo test -p cad-app --test drawing_multisheet --locked
cargo clippy -p cad-app --all-targets --locked -- -D warnings
python3 scripts/check-file-size.py
python3 scripts/check-file-naming.py
python3 scripts/check-i18n.py
```

## 7. 验证状态

| 项目 | 状态 |
|---|---|
| `cargo test`（cad-app sheet_numbers / multisheet / drawing_sheet / layout_copy / layout_commands / layout_viewport_frames / drawing / drawing_multisheet） | **NOT RUN**（lane 禁跑，由主控执行） |
| `cargo build` / `cargo check` | **NOT RUN** |
| `cargo fmt --all -- --check` / `cargo clippy` | **NOT RUN**（仅对改动文件做过 `rustfmt --edition 2021` 格式化） |
| 行数门禁（全部改动文件 ≤1000 行） | 已核对：`drawing_title.rs` 296、`sheet_w.rs` 526、`app_layout_copy.rs` 264、`layout_command.rs` 588、`multisheet.rs` 622、`sheet_numbers.rs` 667、`drawing/mod.rs` 539 |
| 真实 GUI / 渲染 / 像素 / 性能 | **NOT VERIFIED** |
| 既有单张 `MAKEDRAWING` 页码值与坐标 | 源码核对 + 既有断言未变；待主控测试确认 |
