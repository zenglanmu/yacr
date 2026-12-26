# 机械设计域 UI / 能力复刻第 117 轮 lane `sheetformatviewframe`（2026-12-26）

工作树：`/home/zenglanmu/sources/rust/yacr-worktrees/r117-sheetformatviewframe`，分支
`solidworks/r117-sheetformatviewframe`（基于 main `e7845407c`，含第 116 轮全部工作）。

本轮把 `SHEETFORMAT <A4|A3|A2|A1|A0>` 的迁移范围从“旧图框 4 条 + 旧标题栏 6 条”扩展到
**同时迁移视图区框线**（`create_sheet` 的模板索引 4..7 = `view_frame_segments(format)` 4 条）。
第 115/116 轮文档化的“视图区框线不迁移、保持旧坐标”边界本轮解除；视图/视口本身仍不移动、
不缩放。

无 schema / `.ymodel` minor 变更，无新依赖 / patch，无前端 / i18n / 命令表 / ribbon 改动。

## 1. 行为

### 1.1 当前格式识别（不变）

- 只认活动 layout 的 layer 0 paper 空间 LINE；`border_segments(format)` 的 4 条矩形边框线段
  全部精确匹配（端点任一方向、坐标容差 `1e-9`）即认定该格式；按 `SheetFormat::ALL`
  （A4→A0）顺序取第一个。
- 不依赖 `view_frame_segments`，因此旧视图区框线缺失（缺 1 条或多条）**不影响识别**；缺任意
  边框仍按既有 `drawing.sheet_frame_missing` 拒绝、零写入。
- 已是目标格式 → 既有 `drawing.sheet_format_unchanged` no-op（`changes: None`、
  `objects: []`、revision 不变、无 undo 记录）。

### 1.2 迁移范围（一事务 / 一步撤销，label `sheetformat`）

在原有迁移（旧边框 4 + 旧标题栏 6 删除、新边框 4 + 新标题栏 6 写入、Title/Sheet/Scale TEXT
移动）之外：

1. **删除旧视图区框线**：`view_frame_segments(current)` 的 4 条精确匹配线（layer 0、活动
   layout 的 paper 空间、双向 `same_segment` 容差 `1e-9`）。
   - 与旧边框、旧标题栏线合并在同一个 `old_segments` 列表里按“精确匹配模板”删除；重复的
     完全重合副本同样被删除（沿用既有规则）。
   - 缺失的旧视图区框线在实体集里找不到匹配，自然跳过、不报错；不会补删或伪造旧线。
2. **写入目标格式视图区框线**：`view_frame_segments(target)` 4 条，经既有 `line_entity`
   生成：`AcDbLine`、layer 0、目标 layout 的 paper 空间、z=0；`draw_order` 取模板索引
   4..7。**无论旧视图区框线是否完整，总是写满 4 条新线**。
3. 其余写入顺序与第 115/116 轮一致：新模板 14 条线全部在同一个 staged batch 中插入
   （`template_lines(target)` 顺序：边框 0..3、视图区框线 4..7、标题栏 8..13，`draw_order`
   同索引）；TEXT 移动只改 `position` 为新锚点、内容/字高/样式/layer/`draw_order` 保留；
   用户移离旧锚点的 TEXT 跳过不伪造。
4. 目标模板总计仍为 14 条线：迁移后活动 sheet 的纸面模板线数量为 14（旧模板线被整批替换，
   不是叠加）。

### 1.3 `outcome.objects` 顺序与数量

- 先按 `template_lines(target)` 的索引顺序列出 14 个新线 id：
  **边框 4（0..3）→ 视图区框线 4（4..7）→ 标题栏 6（8..13）**；
- 再按 `DrawingTitleField::ALL`（Title、Sheet、Scale）顺序列出被移动的 TEXT id（最多 3 个）；
- 删除的旧线 id 不在 `objects` 中（实体已不存在）。
- 典型 A4→A3（3 个字段都在锚点）：`objects = 14 + 3 = 17`（第 115 轮为 13）。
  用户移动某个标题 TEXT 后：14 + 仍在锚点的字段数（例如 16）。
- `changes` 仍为候选库一步事务的 `ChangeSet`；`scope.header()` 仍标记（新 id 在批前分配）。
- 诊断：成功仍为 `drawing.sheet_format`。消息随迁移范围更新为
  `SHEETFORMAT: sheet format A4 -> A3 on layout N (14 border, view-frame and title-block lines
  replaced, 3 title text rows moved); existing views and viewports keep their coordinates`
  （原为 “10 border and title-block lines replaced”；计数现在包含视图区框线 4 条）。
  诊断码、no-op 码与所有拒绝码/文案不变。

### 1.4 拒绝与零写入（不变）

| 情形 | 错误码 | 说明 |
|---|---|---|
| payload 不是 `CommandPayload::SheetFormat` | `drawing.sheet_format_payload` | 文案不变；零写入 |
| 活动空间非 paper | `drawing.no_sheet` | 零写入 |
| 活动 layout 无完整标准边框 | `drawing.sheet_frame_missing` | 只看边框 4 条；零写入 |
| layer 0 锁定 | `layer.locked` | 事务 staging 拒绝；零写入；新视图区框线同样不写 |
| 已是目标格式 | `drawing.sheet_format_unchanged` | no-op；无实体/undo/revision 变化 |

## 2. 语义边界（本轮明确文档化）

- **只迁移“结算线”（drawn template lines）**：边框、视图区框线与标题栏线这 14 条模板线随
  格式切换整批换到目标坐标；视图区框线现在与目标 `view_region` 及新图框匹配（A3 视图区
  `(30,60)-(400,277)`、A4 `(30,60)-(277,190)`，其余格式按
  `view_region(W,H) = ((30,60),(W-20,H-20))`）。
- **已存在的 paper viewport / 视图实体不改**：`PaperViewport` 的 `clip`、
  `model_to_paper` 矩阵、锁定/图层覆盖等字段原样保留；各 `VIEW_*`/`SECTION_*`/`DETAIL_*`
  投影副本图层的实体坐标原样保留；BOM/表格/注释/符号等其它纸面实体同样不动。不重排、不
  缩放、不重新投影。既有测试继续断言 viewport clip 在 A4→A3 前后逐值相等。
- **`view_region(target)` 只影响后续**：格式切换后新建的 `DRAWVIEW`/`SECTIONVIEW`/
  `DETAILVIEW` 与 `DRAWTITLE`（经 `sheet_size` 推导的新锚点）使用新格式的视图区与新锚点。
- **A4→A3**：旧视图仍在原 A4 区域位置，新 A3 视图区框线包住更大的区域（旧视图自然落在新
  框内，不会被移动或放大）。
- **A3→A4**：旧视图仍在原 A3 坐标位置，可能部分或全部落在新 A4 视图区框线之外（不移动、
  不缩放、不裁剪、不删除）；用户仍可继续编辑/删除这些视图。新视图区框线是后续视图/
  `DRAWTITLE` 的参考区域，不是对旧视图的裁剪边界。
- 视图区框线本身是普通 layer 0 paper LINE 实体：若用户自绘了与旧模板线完全重合的副本，也会
  按“精确匹配模板”规则被一并删除（沿用既有边界）。

## 3. 代码改动

- `crates/cad-app/src/app_drawing_sheet/sheet_format.rs`（304 行）：
  - 模块注释更新为“迁移边框/视图区框线/标题栏模板线；视图与视口坐标保留；新视图区仅影响
    之后新建的视图”。
  - `old_segments` 追加 `view_frame_segments(current)`。
  - 删除 `new_indexes` 白名单（旧 [0..3, 8..13]），改为遍历 `template_lines(target)` 的
    全部 14 项 `(index, (a, b))`，以 `index as i64` 为 `draw_order` 调用 `line_entity`。
  - 成功诊断消息把 “border and title-block lines replaced” 改为
    “border, view-frame and title-block lines replaced”（计数 `inserted.len()` 现为 14）。
  - 检测、TEXT 移动、no-op、拒绝路径、undo/patches 结构、`objects` 顺序（ inserted 后
    moved）保持不变。
- `crates/cad-app/src/tests/drawing/sheet_format.rs`（876 行）：
  - 新增 `a3_view_frame()` 与 `seg_eq()` 测试 helper；模块注释同步。
  - 既有用例按新行为同步（如下节）。
  - 新增用例 `sheetformat_skips_a_missing_old_view_frame_line_and_writes_the_target_frame`。
- 未改 `crates/cad-app/src/app_drawing_sheet/sheet_w.rs`：`template_lines` 已是
  `pub(crate)` 且 `create_sheet` 已使用它；`view_frame_segments` 只需在 `sheet_format.rs`
  内部使用，无需暴露新 helper。
- 未改 `drawing_title.rs`、layout、hole/assembly/前端/i18n/命令表/参数。

## 4. 测试（`crates/cad-app/src/tests/drawing/sheet_format.rs`）

### 4.1 既有用例同步（精确计数/坐标）

1. `sheetformat_a4_to_a3_relocates_border_title_block_and_texts`
   - `outcome.objects.len()` 13 → **17**（14 条新线 + 3 移文本）。
   - 新增 `none_present(a4_view_frame)`、`all_present(a3_view_frame)`；14 条纸面线总数断言
     保留（消息更新为 “all 14 template lines are the target template”）。
   - draw_order 校验表加入 4 条 A3 视图区框线（4..7），与边框 0..3、标题栏 8..13 一起断言
     layer 0 / paper / `AcDbLine` / `draw_order`。
   - 原有 viewport clip 不变断言保留（并注释只迁移绘制框线）；`sheet_size` (420,297) 与
     TEXT 新锚点/旧锚点清空断言不变。
2. `sheetformat_is_a_noop_when_the_sheet_is_already_the_target_format`：不变（`a4_template`
   含视图区框线 4 条，仍全部存在）。
3. `sheetformat_refuses_a_payload_that_is_not_a_sheet_format_without_writing`：不变。
4. `sheetformat_refuses_a_sheet_without_a_complete_standard_frame`：不变。
5. `sheetformat_requires_an_active_paper_sheet`：不变。
6. `sheetformat_refuses_a_locked_layer_zero_without_writing`：不变（锁层拒绝发生在 staging，
   新视图区框线同样零写入）。
7. `sheetformat_undo_restores_the_a4_frame_lines_and_anchor_positions`：新增断言 undo 后
   `all_present(a4_view_frame)`、`none_present(a3_view_frame)`；总数仍 14。
8. `drawtitle_after_sheetformat_uses_the_new_format_anchors`：不变。
9. `sheetformat_a3_to_a4_is_the_reverse_migration`：新增 `none_present(a3_view_frame)`、
   `all_present(a4_view_frame)` 与 14 条纸面线总数断言。
10. `sheetformat_changes_only_the_active_sheet_of_a_multi_sheet_drawing`：新增活动 sheet
    无 A4 视图区框线/有 A3 视图区框线、另一张 sheet 保留 A4 视图区框线/无 A3 视图区框线。
11. `sheetformat_skips_a_title_text_the_user_moved_off_its_anchor`：`outcome.objects.len()`
    12 → **16**（14 条新线 + 仍在锚点的 2 个文本）。

### 4.2 新增用例

`sheetformat_skips_a_missing_old_view_frame_line_and_writes_the_target_frame`：

- MAKEDRAWING 建 A4 sheet 后，用 fixture 事务（`TransactionId(903)`）手工删除
  `a4_view_frame()[0]` 对应的 layer 0 paper LINE；断言它已不存在。
- `SHEETFORMAT A3` 成功（边框完整，识别不受影响）：
  - `outcome.objects.len() == 17`（目标总是写 14 条 + 3 个移动文本）；
  - 旧 A4 视图区框线 4 条全部不存在（缺失的那条跳过，其余 3 条正常删除）；
  - 新 A3 视图区框线 4 条全部存在，layer 0 / paper / `draw_order` 4..7；
  - 新 A3 边框与标题栏全部存在；纸面线总数为 14。
- 总模板线仍 14 条，旧边框/标题栏删除与新增照旧。

### 4.3 其它引用 SHEETFORMAT 的测试

`grep -rn "SHEETFORMAT\|CommandId::SheetFormat" crates/cad-app/src/tests` 仅命中
`sheet_format.rs` 自身；`sheet_view_region.rs`、`sheet_numbers.rs`、`multisheet.rs` 只通过
`MAKEDRAWING`/`NEWSHEET` 的 `SheetFormat` payload 建不同格式图纸，不调用 `SHEETFORMAT` 命令，
`create_sheet` 的 14 条模板线与视图区计算未变，故无需同步。未发现其它断言旧“视图框线不动”
或旧对象数的测试。

## 5. 主控验证命令（本 lane 全部 **NOT RUN**）

```bash
cargo test -p cad-app sheet_format --locked
cargo test -p cad-app sheetformat --locked
cargo test -p cad-app sheet_view_region --locked
cargo test -p cad-app sheet_numbers --locked
cargo test -p cad-app multisheet --locked
cargo test -p cad-app drawing --locked
cargo check -p cad-app --all-targets --locked
cargo fmt --all -- --check
cargo clippy -p cad-app --all-targets --locked -- -D warnings
python3 scripts/check-file-size.py
python3 scripts/check-file-naming.py
```

说明：本 lane 未运行 `cargo test` / `cargo build` / `cargo check` /
`npm test` / `npm run build` / `npx tsc` / 任何截图命令。仅对两个改动过的 Rust 文件运行了
`rustfmt --edition 2021 --check`（通过）；其余验证全部由主控执行。

## 6. 证据状态

- 第 5 节命令：**全部 NOT RUN**。
- 已运行：`rustfmt --edition 2021 --check`（本 lane 两个改动文件通过）；未运行任何编译/测试/
  运行/截图。
- 无运行时段、无 UI/像素/截图证据；行为结论仅来自源码与契约测试设计。

## 7. 风险点 / 边界

- **诊断消息文案更新**：成功消息中的 “10 border and title-block lines replaced” 改为
  “14 border, view-frame and title-block lines replaced”。诊断码与消息中的格式/布局/移动行数
  表述不变；若主控或前端有对旧字面量的断言需同步（仓库内 grep 未发现）。
- **A3→A4 视图可能在新视图区框外**：旧 A3 视图原坐标不动，新 A4 视图区框线更小；这些视图
  不裁剪、不移动、不删除，仍可编辑/删除（已文档化，不视为失败）。
- **旧视图区框线删除按精确模板匹配**：与旧模板完全重合的用户副本也会被删除（沿用第 115 轮
  规则）；缺失的旧线跳过且不报错（新增测试覆盖）。
- **未迁移实体的边界**：只迁移 14 条模板线与 3 个锚定 TEXT；BOM/注释/符号/投影副本/viewport
  记录保持坐标（既有测试覆盖 viewport clip）。
- **文档账本**：`docs/compatibility.md` 中第 115 轮历史描述仍写“视图区域框线（模板索引
  4..7）原坐标不动”；该文件按 lane 分工不在本轮改动范围，主控可同步更新能力账本。
- 文件行数：`sheet_format.rs` 304 行、`tests/drawing/sheet_format.rs` 876 行（均 ≤1000）。
