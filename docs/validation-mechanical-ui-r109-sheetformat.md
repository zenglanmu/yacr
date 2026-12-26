# R109 `sheetformat` 验证记录（机械设计域工程图：图纸格式 / 图纸大小）

分支：`solidworks/r109-sheetformat`（工作树 `r109-sheetformat`，基于 main `78897c341`）。
范围：`MAKEDRAWING [A4|A3|A2|A1|A0]` 与 `NEWSHEET [A4|A3|A2|A1|A0]` 的可选图纸格式。

**无 schema / minor 变更，无新增 CommandId / 命令名 / 前端生产面板逻辑 / i18n 文案改动**（现有
i18n 的 `drawing.item.make` / `drawing.item.new_sheet` 只写“新建图纸”/“New sheet”，没有 A4 字样）。
本轮只编辑源码、测试与本文档；**除 `python3` 的 JSON 解析与行数统计外，所有命令均为 NOT RUN，
由主控执行验证**。

## 1. 图纸格式与几何

### 1.1 尺寸表（`crates/cad-app/src/command_payload/payload_extra/sheet_format.rs`）

| `SheetFormat` | `token()` | `width()` | `height()` |
|---|---|---|---|
| `A4`（默认） | `A4` | 297 | 210 |
| `A3` | `A3` | 420 | 297 |
| `A2` | `A2` | 594 | 420 |
| `A1` | `A1` | 841 | 594 |
| `A0` | `A0` | 1189 | 841 |

- `Debug, Clone, Copy, PartialEq, Eq`；`ALL` 顺序 `[A4, A3, A2, A1, A0]`。
- `parse(token)` 大小写不敏感并 `trim`；`""`、`"A"`、`"A5"`、`"A4 X"`、`"A40"` 返回 `None`。
- `lib.rs` 根导出 `SheetFormat`；`CommandPayload::SheetFormat(crate::SheetFormat)` 新变体
  （`command_payload.rs` 压缩两处 OFFSET 注释后仍为 **1000 行**）；`payload_extra.rs` 增加
  `mod sheet_format; pub use sheet_format::*;`。

### 1.2 `create_sheet` 的 payload 解析（`sheet_w.rs`）

- `CommandPayload::None` → `A4`（旧行为，裸命令默认）。
- `CommandPayload::SheetFormat(format)` → 该格式。
- 其它 payload → `drawing.sheet_payload: {command_name} takes an optional sheet format A4, A3, A2, A1 or A0`
  （`MAKEDRAWING`/`NEWSHEET` 均如此；替换原先 `require_none_payload` 的 `{name} needs no payload`）。
- `make_drawing` / `new_sheet` 不再单独 `require_none_payload`，统一把 payload 解析交给
  `create_sheet`；`NEWSHEET` 仍追加 `SheetN` 并切换到活动图纸，命名不变。

### 1.3 图框与标题栏（按 W/H 参数化）

- 纸面外边 `4` 条 LINE（顺序与原实现一致）：
  `(10,10)→(W−10,10)→(W−10,H−10)→(10,H−10)→(10,10)`。
- 视图框 `4` 条 LINE 固定为 `(30,60)→(277,60)→(277,190)→(30,190)→(30,60)`（见 §3）。
- 标题栏以右下锚定：`title_left = W − 130`、`title_right = W − 10`、`bottom = 10`、`top = 48`；
  6 条 LINE 顺序保持原实现：
  1. `(left,10)→(right,10)`
  2. `(right,10)→(right,48)`
  3. `(right,48)→(left,48)`
  4. `(left,48)→(left,10)`
  5. `(left,29)→(right,29)`（水平分隔，`y=10+19`）
  6. `(left+63,10)→(left+63,48)`（竖直分隔；A4 `167+63=230`）
- 3 个 `DrawingTitleField` TEXT（默认文本、字高 4.0、`layer 0`、`draw_order` 与原实现相同）：
  `Title` 锚 `(left+3, 33)`、`Sheet` 锚 `(left+66, 33)`、`Scale` 锚 `(left+3, 15)`。
  实现上 `DrawingTitleField::anchor_on(sheet_width)` 计算 `left = sheet_width − 130`；
  `anchor()` 保留为 `anchor_on(297.0)`。
- A4 逐值核对（W=297, H=210）：外边 `(10,10)-(287,10)-(287,200)-(10,200)-(10,10)`；
  标题栏 `left=167`、`right=287`、竖线 `x=230`、水平线 `y=29`、外框 `y=48`；
  TEXT `(170,33)`、`(233,33)`、`(170,15)`。与改动前代码逐值相同，`draw_order`/`type_key`
  （`AcDbLine`/`AcDbText`）/`layer` 均未改。
- A3/A2/A1/A0 标题栏与文本坐标（按同一公式）：

| 格式 | `left` | `right` | 竖线 `x` | `Title` x | `Sheet` x | `Scale` x |
|---|---|---|---|---|---|---|
| A4 | 167 | 287 | 230 | 170 | 233 | 170 |
| A3 | 290 | 410 | 353 | 293 | 356 | 293 |
| A2 | 464 | 584 | 527 | 467 | 530 | 467 |
| A1 | 711 | 831 | 774 | 714 | 777 | 714 |
| A0 | 1059 | 1179 | 1122 | 1062 | 1125 | 1062 |

> 说明：任务书 A3 测试段落写 `x=280..410`、`Title (283,33)`、`Sheet (346,33)`，与该任务书自身
> 反复给出的公式 `left = W − 130`（以及 A2 `464=594−130`、A0 `1059=1189−130`、A4 `167=297−130`
> 的核对结果）相差 10：`420−130=290`。实现按公式（`left=290`，文本 `293/356`，竖线 `353`），
> A4/A2/A0 与任务书逐值一致；A3 的 280/283/346 是任务书算术笔误。

## 2. `DRAWTITLE` / `title_fields` 的图框推导与回退（`drawing_title.rs`）

- 新增 `sheet_width(drawing, layout) -> f64`：在该 layout 的 paper 空间、layer 0 中查找 LINE，
  满足 `start ≈ (10,10)`、`end.y ≈ 10`、`end.x > 20`（底边框），取最长者的 `end.x + 10` 作为
  `W`；容差 `1e-6`。
- 找不到 qualifying 底边（无图框的旧/手工布局）→ 回退 `SheetFormat::A4.width()`（297）。
- `title_fields` 与 `field_entity` 都先推导 `W`，再用 `anchor_on(W)` 匹配；`draw_title` 经
  `field_entity` 因此自动在 A3/A2/… 的正确锚点找到并重写文本，A4 及无图框布局逐字保持旧行为
  （`(170,33)/(233,33)/(170,15)`）。
- 默认占位文本 `default_text(scale)` 不变。

## 3. 视图投影区（固定 A4 边界）

- `VIEW_MIN=(30,60)`、`VIEW_MAX=(277,190)` 不变；`create_sheet` 的 viewport clip、模型适配
  缩放/居中计算（`paper_per_model`、`model_to_paper`）完全未改。
- 因此 A3/A2/A1/A0 图纸上模型视图仍落在左上 A4 区域内，视图框 LINE 仍画在 `(30,60)-(277,190)`；
  图纸格式只改变外图框与标题栏位置。`app_drawing_view.rs` / `app_drawing_detail.rs` /
  `app_drawing_section.rs` / `app_drawing_items.rs` 未改；`SHEET_W`/`SHEET_H` 常量保留为 A4 值
  （`app_drawing_items.rs` 的 paper 坐标边界检查仍按 A4 范围，作为已知边界留在文档中）。
- 未改前端面板；`mechanical.make_drawing` / `mechanical.new_sheet` ribbon 仍发送裸命令（默认 A4）。

## 4. 语法（cad-ui-core 与前端）

- cad-ui-core：`MAKEDRAWING`/`NEWSHEET` 加入 `ARGUMENT_SELECTORS`（紧邻 `DRAWTITLE`）；
  `argument_command.rs` 分派到 `CadSession::sheet_format_argument(selector, id, argument, text)`；
  `drawing_arguments/sheet_format_argument.rs` 的 `parse_sheet_format_argument` 只接受单个
  `A4|A3|A2|A1|A0`（大小写不敏感、允许首尾空白），派发
  `CommandId::MakeDrawing`/`NewSheet` + `CommandPayload::SheetFormat(format)`。
- 拒绝文案（稳定码 `drawing.sheet_format`）：
  `drawing.sheet_format: MAKEDRAWING takes an optional sheet format A4, A3, A2, A1 or A0; got <text>`
  （`NEWSHEET` 对应 selector）。空参数、`A9`、`A4 X`、`A40`、`A4,A3` 均拒绝。
- 无参数裸命令行不进入参数路径（`typed_command_argument` 仅拆分非空参数），仍走既有
  name-only 命令路径；未设 `requiresArgument`。
- golden 列表 `the_snapunit_grammar_is_the_documented_one_and_reuses_the_argument_machinery`
  在 `DRAWTITLE` 后同步插入 `MAKEDRAWING`、`NEWSHEET`（顺序与 `ARGUMENT_SELECTORS` 一致）。
  未新增命令 ID / 词表变体 / 命令计数。
- 前端：新 `apps/desktop-ui/src/commands/argument-drawing-sheet-grammar.ts` 导出
  `DRAWING_SHEET_ARGUMENT_COMMANDS`（`MAKEDRAWING`、`NEWSHEET`，各 `parse` = 单个格式 token，
  大小写不敏感，不设 `requiresArgument`）；`argument-commands.ts` 末尾 `...DRAWING_SHEET_ARGUMENT_COMMANDS`
  spread（993 → 995 行，≤1000）；3 个 `Object.keys(ARGUMENT_COMMANDS)` 精确快照
  （`point-display-sysvar.test.ts`、`zoom-argument.test.ts`、`zoom-window-previous.test.ts`）
  在末尾追加 `"MAKEDRAWING", "NEWSHEET"`，其余顺序不变。
- 新前端测试 `apps/desktop-ui/test/drawing-sheet-format.test.ts`：两个 selector 的本地语法
  接受 5 种格式（大小写/首尾空白），拒绝空串/`A5`/`A4 X`/`A`/`A40`/`A4,A3`，且不设
  `requiresArgument`（裸命令仍合法）。
- i18n：未发现含 `A4` 的 drawing hint 文案，无需改键；TS/TSX 未新增中文。

## 5. 拒绝 / 错误码汇总

| 触发 | 稳定码 | 层 |
|---|---|---|
| `MAKEDRAWING A5` / `A4 X` / 空参数 / 非法 token | `drawing.sheet_format` | cad-ui-core 参数语法 |
| `NEWSHEET` 同上 | `drawing.sheet_format` | cad-ui-core 参数语法 |
| 直接 IPC `MakeDrawing`/`NewSheet` 携带 `Points` 等非 `None`/`SheetFormat` payload | `drawing.sheet_payload` | cad-app `create_sheet` |
| 无模型几何（旧行为） | `drawing.empty_model` | cad-app |
| 缺 layer 0（旧行为） | `drawing.missing_layer` | cad-app |

## 6. 测试（全部新增用例，源码已写；**NOT RUN**）

cad-app（`crates/cad-app/src/tests/drawing/`）：

- `drawing_sheet.rs`：
  - `sheet_format_sizes_tokens_and_parse_cover_a4_through_a0`（5 格式尺寸/大小写/token/非法 token）；
  - `makedrawing_a3_draws_its_frame_title_block_and_anchors`（A3 外边、固定 A4 视图框、标题栏
    `290/410/353`、6 条标题栏线、TEXT `(293,33)/(356,33)/(293,15)`、3 个 viewport clip 仍 A4、
    适配中心仍映射模型中心、paper 实体数 17）；
  - `makedrawing_a0_draws_the_largest_frame_and_title_block`（A0 `1189×841`、标题栏
    `1059/1179/1122`、TEXT `(1062,33)/(1125,33)/(1062,15)`）；
  - `makedrawing_explicit_a4_matches_the_bare_default_entity_for_entity`（裸 vs 显式 A4 的
    全部纸面 LINE/TEXT 逐值相等，且 A4 锚点 `(170,33)/(233,33)/(170,15)`）；
  - `makedrawing_refuses_a_payload_other_than_none_or_sheet_format`（`MakeDrawing`/`NewSheet`
    携带 `Points` → `drawing.sheet_payload` 且零写入）；
  - `drawtitle_rewrites_the_title_at_the_a3_frame_anchor`（A3 上 `DRAWTITLE TITLE` 命中
    `(293,33)`，旧 `(170,33)` 不存在）；
  - `drawtitle_falls_back_to_a4_anchors_for_a_layout_without_a_frame`（无图框手工 layout：
    `sheet_width == 297`，`DRAWTITLE` 命中 `(170,33)` 并重写）；
  - 既有 A4 回归用例原样保留（`makedrawing_creates_one_sheet_title_block_and_projected_view_in_one_undo_step`、
    `makedrawing_refuses_an_empty_model_before_writing`、`makedrawing_writes_three_default_title_fields_at_their_anchors`、
    `drawtitle_rewrites_one_field_and_undo_restores_it`、`drawdim_measures_the_model_distance_between_two_paper_points`）。
- `multisheet.rs`：
  - `newsheet_accepts_a_sheet_format_and_bare_newsheet_stays_a4`（A2：追加 Sheet2、切活动、
    frame `10..584/10..410`、标题栏 `464/584/527`、TEXT `(467,33)/(530,33)/(467,15)`、clip 仍 A4、
    17 个纸面实体；随后裸 `NEWSHEET` 生成 Sheet3 且为 A4 frame `10..287/10..200` 与标题栏 `167/230`）；
  - `newsheet_refuses_a_payload_other_than_none_or_sheet_format`（`Points` → `drawing.sheet_payload`，
    不追加 layout）；
  - 既有裸 NEWSHEET 用例原样保留。

cad-ui-core（`crates/cad-ui-core/src/session/tests/tests_commands/sheet_format_arguments.rs`）：

- `sheet_format_is_an_optional_argument_on_both_sheet_commands`（两个 selector 准入与拆分、
  裸命令 `None`、`A4/a4/A3/a2/A1/a0/ A3 ` 解析）；
- `sheet_format_refusals_name_the_optional_formats`（`A5`/`A4 X`/空串/`A`/`A40`/`A4,A3` 稳定码与
  文案，并走 session 路径确认拒绝）；
- `sheet_format_accepts_a_format_without_a_parse_refusal`（session 派发路径不出现解析拒绝）。

## 7. 主控验证命令（建议，**NOT RUN**）

```text
cargo check -p cad-app -p cad-ui-core --all-targets --locked
cargo test -p cad-app --lib drawing_sheet --locked
cargo test -p cad-app --lib multisheet --locked
cargo test -p cad-ui-core --lib sheet_format_arguments --locked
cargo test -p cad-ui-core --lib the_snapunit_grammar_is_the_documented_one_and_r --locked
cargo clippy -p cad-app -p cad-ui-core --all-targets --locked -- -D warnings
cargo fmt --all -- --check
(cd apps/desktop-ui && npm test)
(cd apps/desktop-ui && npm run build)
python3 scripts/check-file-size.py
python3 scripts/check-file-naming.py
python3 scripts/check-command-docs.py
python3 scripts/check-i18n.py
```

## 8. 已知边界 / 风险

- 视图投影区固定 A4 `(30,60)-(277,190)`：大图纸上视图不随纸面放大，模型视图仍集中在左上 A4 区域；
  `app_drawing_items.rs` 的 paper 坐标检查仍使用 `SHEET_W/SHEET_H`（A4）边界，大图纸上超出 A4 的
  `DRAWNOTE`/paper table 坐标会被旧边界拒绝（本 lane 按约束未改该文件）。
- `DRAWTITLE` 以图框底边推导纸宽：若用户在 layer 0 手工画一条更长的 `(10,10)→(x,10)` LINE，会被
  当作底边；若图框被移动/删除则回退 A4 锚点。
- 标题栏竖线位置 `left+63` 与水平线 `y=29` 是从 A4 原实现换算的相对偏移，未引入可配置标题栏尺寸。
- 前端本地语法把非法参数（如 `MAKEDRAWING A5`）在 chrome 侧以通用 `command.unsupported` 拦截，
  host 的 `drawing.sheet_format` 发送文由 Rust 侧测试覆盖。
- 仅 A4 有既有运行/渲染证据；A3/A2/A1/A0 为源码与契约测试层，真实渲染/打印/PDF 输出 **NOT VERIFIED**。
