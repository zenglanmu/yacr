# 验证记录：机械 UI 第 156 轮 — `sheet_size` 支持任意边框边子集（`sheetborder`）

分支：`solidworks/r156-sheetborder`（基于 main `b3aa09b17`，含第 155 轮全部工作）
范围：`cad-app` 的 `sheet_size` 边框尺寸推导（`app_drawing_sheet/frame.rs`）+ 测试
（`src/tests/drawing/sheet_size_borders.rs`）**不改**依赖/patch/schema/minor/命令 ID/前端/i18n/
插件/assembly/hole/loft/EXTRUDECUT。

所有验证由主控执行；本 lane **未运行** 任何 `cargo test` / `cargo build` / `cargo check` /
`npm test` / `npm run build` / `npx tsc` / 截图命令。下方验证命令全部为 **NOT RUN**。

## 1. 现状与模板几何核对（读源码）

### 1.1 旧实现

`crates/cad-app/src/app_drawing_sheet/frame.rs` `sheet_size(drawing, layout) -> (f64, f64)`：

- 只遍历 layer 0 + `SpaceId::Paper(layout)` 的 `SemanticGeometry::Line`。
- 底边：要求**起点** `(10, 10)`、终点 `y = 10`、`end.x > 20`，取 `width = end.x + 10`（最大者）。
- 左边：`start.x = end.x = 10`，`low = 10`、`high > 20`，取 `height = high + 10`（最大者，已处理
  上下双向存储）。
- `match (width, height) { (Some, Some) => ..., _ => A4_SIZE }`：任一维缺失 → **整体**回退
  `(297, 210)`。

后果：删除底边或左边框（或只剩顶边/右边）时回退 A4，`drawing_title::sheet_width`（`DRAWTITLE`、
`title_fields`、`anchor_matches`、`renumber_sheet_titles`、`LAYOUT COPY` 页码）、
`layout_view_region`（`DRAWVIEW`/`SECTIONVIEW`/`DETAILVIEW` 的区域）、`DRAWMODELITEMS` 的落纸
检查（`app_drawing_items.rs` 用 `sheet_size` 取 `(sheet_w, sheet_h)`）全部拿到 A4 尺寸。

### 1.2 `create_sheet` / `SHEETFORMAT` 写入的 layer 0 paper 几何（`sheet_format.rs`）

`crates/cad-app/src/app_drawing_sheet/sheet_w.rs` `create_sheet` 对每个新布局写
`super::sheet_format::template_lines(format)` 共 14 条 LINE，全部由 `line_entity` 生成：
`layer = LayerId(0)`、`space = SpaceId::Paper(layout)`、`z = 0`，`draw_order` 依序 0..13。
`sheet_format.rs` `template_lines` 的顺序为：边框 4 条（0-3）、视图区域框 4 条（4-7）、
标题栏 6 条（8-13）；`SHEETFORMAT` 迁移时删除旧模板线并按同一模板重写 14 条（同坐标同图层）。

坐标（`W = SheetFormat.width()`，`H = SheetFormat.height()`）：

| 组 | 线 | 坐标 / 规则 |
|---|---|---|
| 边框（order 0-3） | 底 | `(10, 10) -> (W-10, 10)` |
| | 右 | `(W-10, 10) -> (W-10, H-10)`（底→顶） |
| | 顶 | `(W-10, H-10) -> (10, H-10)`（右→左） |
| | 左 | `(10, H-10) -> (10, 10)`（顶→底） |
| 视图区域框（4-7） | 四条 | `(30,60)-(W-20,60)`、`(W-20,60)-(W-20,H-20)`、`(W-20,H-20)-(30,H-20)`、`(30,H-20)-(30,60)` |
| 标题栏（8-13） | 外框 | `title_left = W-130`，`title_right = W-10`：`(left,10)-(right,10)`、`(right,10)-(right,48)`、`(right,48)-(left,48)`、`(left,48)-(left,10)` |
| | 分格 | `(left,29)-(right,29)`、`(left+63,10)-(left+63,48)` |

结论：视图区域框与标题栏线**也在 layer 0 paper 空间**，所以新识别必须排除它们。

## 2. 新 `sheet_size` 规则（`frame.rs`）

常量：`BORDER_TOLERANCE = 1e-6`（沿用）、`BORDER_INSET = 10.0`、
`MIN_BORDER_SPAN = 20.0`、`MIN_RIGHT_BORDER_TOP = 50.0`。只遍历 layer 0 + `Paper(layout)` 的
LINE；方向按端点排序，**不分存储方向**（与旧左边规则一致，并修正了旧底边只认 `(10,10)` 起点）。
每个候选按维度取 **max**（`keep_larger`）。

| 线型 | 条件（端点排序后） | 候选 |
|---|---|---|
| 横线 | `|y1-y2| <= 1e-6`，`min_x ≈ 10`，`max_x > 20`，两端 `y ≈ 10`（底边） | `width = max_x + 10` |
| 横线 | 同上但两端 `y > 20`（顶边，`y = H-10`） | `width = max_x + 10`；`height = max(y1,y2) + 10` |
| 竖线 | `|x1-x2| <= 1e-6`，`low_y ≈ 10`，`high_y > 20`，两端 `x ≈ 10`（左边） | `height = high_y + 10` |
| 竖线 | 同上，两端 `x > 20` 且 `high_y > 50`（右边，`x = W-10`） | `width = max(x1,x2) + 10`；`height = high_y + 10` |

回退：`match (width, height) { (Some, Some) => .., _ => (297, 210) }` **保持旧语义**——仅一维可用
（例如只有底边只有 width、只有左边只有 height）时**整体**回退 A4，不混搭“新 width + A4 height”，
也不产生半旧半新尺寸。没有任何候选（无边框、只有标题栏/视图区域框、杂线）→ A4。

### 2.1 防误判（依据 §1.2 实际坐标）

- **标题栏横线**：`x` 从 `W-130` 起（A4 最小 167，A0 1059），`min_x ≈ 10` 不成立 → 不会命中横线
  底/顶规则。
- **标题栏竖线**：`x ∈ {W-130, W-67, W-10}`，`y = 10..48`，`low_y ≈ 10`、`high_y = 48`。
  左边规则要求 `x ≈ 10`（排除）；右边规则要求 `x > 20` 且 `high_y > 50`，`48` 被
  `MIN_RIGHT_BORDER_TOP = 50` 拒绝。注意标题栏右竖线与真实右边框同在 `x = W-10`，只靠
  span 守卫区分（48 vs `H-10 >= 200`）。
- **视图区域框**：竖线从 `y = 60` 起（`low_y ≈ 10` 不成立）；横线从 `x = 30` 起
  （`min_x ≈ 10` 不成立）；竖线 x 为 `30` / `W-20`，即使命中也受 `y` 条件限制。都不会命中。
- **完整模板**：真实边框任一维候选不小于标题栏/视图框可产生的候选（且后者本就被排除）；取 max
  保证完整图框始终得正确尺寸。
- 已知边界：layer 0 paper 上的**手绘线与静态表格**若恰好落在内缩网格上（横线 `min_x≈10` 且
  `y>20` 跨度 >20；竖线 `low_y≈10`、`x>20`、`high_y>50`）会被当作边框候选。这是几何启发式的
  固有边界；`max` 保证真实边框存在时不会被缩小。放在 `(10, 10)` 的 `BIMTABLE`/`WELDCUTLIST` 等
  静态表格在旧实现下已通过底边+左边规则贡献过候选，本轮不新增该类特例。

## 3. 调用方获益与不变量

`sheet_size` 是唯一尺寸权威，以下调用方自动使用新尺寸，未改其锚点/区域算法：

- `drawing_title::sheet_width` → `DRAWTITLE` 的 `field_entity`/`anchor_matches`、`title_fields`
  （状态 wire）、`renumber_sheet_titles`（`MAKEDRAWING`/`NEWSHEET`/`LAYOUT DELETE` 页码）、
  `LAYOUT COPY` 的新页锚点（`app_layout_copy.rs`）。
- `app_drawing_sheet::layout_view_region` → `view_region` → `DRAWVIEW`（`app_drawing_view.rs`
  两处）、`SECTIONVIEW`（`app_drawing_section.rs`）、`DETAILVIEW`（`app_drawing_detail.rs`）的
  两带切分/裁剪。
- `app_drawing_items.rs` `DRAWMODELITEMS` 的 `on_sheet` 范围。
- 全部 `MAKEDRAWING`/`NEWSHEET`/`SHEETFORMAT` 生成的标准图框仍为 14 条模板线，行为不变。

**未改（范围外）**：`sheet_format.rs` 的 `current_sheet_format` / `SHEETFORMAT` 识别仍要求 4 条
边框线齐全（缺边时仍拒 `drawing.sheet_frame_missing`）；本轮只让 `sheet_size` 及其下游在缺边时
得到正确尺寸。`drawing_title.rs` 中 `sheet_width` 的注释仍写“lower border LINE 给 width”（该文件
不在本 lane 允许修改清单内；函数行为已随 `sheet_size` 正确）。

无新命令、无命令语法/ID 变化、无 schema/`.ymodel` minor 变化、无前端/i18n/插件改动。

## 4. 测试

新增 `crates/cad-app/src/tests/drawing/sheet_size_borders.rs`（在
`crates/cad-app/src/tests/drawing/mod.rs` 注册 `mod sheet_size_borders;`）。夹具直接构造
`DrawingDatabase`（layer 0 + layout 1 + layer-0 paper LINE）后调用
`crate::app_drawing_sheet::sheet_size`；边框/视图框/标题栏坐标按 §1.2 的 `sheet_format.rs` 模板
复刻。测试项：

1. `any_single_missing_border_still_yields_the_format_size`：A4/A3/A2/A1/A0 × 删除任一条边框
   （底/右/顶/左）→ 仍得该格式 `(W,H)`。
2. `top_and_right_borders_alone_yield_the_a3_size`：A3 仅顶+右、仅顶、仅右、仅底+左 → `(420,297)`。
3. `border_lines_in_either_direction_yield_the_format_size`：四边全部反向、混合方向 → `(420,297)`。
4. `a_partial_frame_without_width_or_height_falls_back_to_a4_as_a_whole`：A3 仅底（width 可推、
   height 不可推）、仅左、空 → 整体 A4 `(297,210)`。
5. `view_frame_and_title_block_lines_do_not_define_the_sheet_size`：仅视图区域框、仅标题栏、
   两者叠加 → A4；仅底边+标题栏 → A4（标题栏竖线高 48 不入 height）；仅底边+视图区域框 → A4；
   完整 A3 模板（边框+视图框+标题栏）→ `(420,297)`。
6. `deleting_one_border_keeps_the_size_with_the_template_still_drawn`：A3 模板齐全，分别删除
   底/右/顶/左任一 → `(420,297)`。
7. `unrelated_paper_lines_and_other_layers_do_not_define_the_size`：非网格横线/短竖线/x=12 长竖线/
   斜线 → A4；同样 A3 边框几何放到 layer 1 paper 或 Model 空间 → A4。
8. `title_and_view_region_follow_the_size_derived_from_the_remaining_borders`：A3 删底边后
   `drawing_title::sheet_width == 420`、`layout_view_region == ((30,60),(400,277))`；
   `Title.anchor_on(420) == (293,33)`，`anchor_matches` 认 A3 锚点、不认 A4 锚点。
9. `drawtitle_finds_and_rewrites_a_title_field_when_the_lower_border_is_deleted`：A3 删底边 +
   三个 A3 锚点 TEXT，`DRAWTITLE title "A3 BOTTOM DELETED"` 成功，`drawing_title_fields` 三项
   齐全且标题值/位置 `(293,33)` 正确。

既有测试同步：**无断言需改**。核对：

- `frame.rs` 既有 `sheet_size_falls_back_to_a4_without_a_complete_frame`（仅底边）仍回退 A4
  （width 有、height 无 → 整体 A4）。
- `sheet_format.rs` 的 `current_sheet_format` 拒绝缺边图框测试仍拒绝（未改识别规则）；完整模板
  的 A4/A3/A2/A1/A0 迁移与 `sheet_size` 断言均基于 4 边齐全图框。
- `sheet_view_region.rs`/`multisheet.rs`/`sheet_numbers.rs`/`drawing_sheet.rs` 的尺寸断言均来自
  `MAKEDRAWING`/`NEWSHEET`/`SHEETFORMAT` 的完整 14 线模板，尺寸推导结果不变。
- 手工 layout 无边框（`sheet_view_region.rs` 的 `a_frame_less_manual_layout...`、
  `drawing_sheet.rs` 的 `drawtitle_falls_back...`）没有任何 paper 边框线 → 仍 A4。

`frame.rs` 既有单元测试（完整 ISO 格式、A4 区域/分带常量、A3 区域）未改，仍应通过。

## 5. 主控验证命令（全部 NOT RUN）

```text
cargo test -p cad-app --lib drawing::sheet_size_borders --locked            NOT RUN
cargo test -p cad-app --lib app_drawing_sheet::frame --locked               NOT RUN
cargo test -p cad-app --lib drawing --locked                                NOT RUN
cargo test -p cad-app --lib sheet --locked                                  NOT RUN
cargo check -p cad-app --all-targets --locked                               NOT RUN
cargo clippy -p cad-domain -p cad-db -p cad-store-zip -p cad-app -p cad-ui-core -p cad-host -p cad-constraint -p cad-connector-acadrust --all-targets --locked -- -D warnings  NOT RUN
cargo fmt --all -- --check                                                  NOT RUN
python3 scripts/check-file-size.py                                          NOT RUN
python3 scripts/check-file-naming.py                                        NOT RUN
python3 scripts/check-command-docs.py                                       NOT RUN
python3 scripts/check-i18n.py                                               NOT RUN
```

说明：本 lane 只编辑源码/测试/文档；改动文件已用独立 `rustfmt --edition 2021` 格式化（不是
`cargo fmt --all -- --check` 结果）。未运行任何构建、测试或截图。

## 6. 边界 / 风险点

1. **几何启发式**：尺寸仍由 layer 0 paper 线的内缩 10 mm 网格推导，没有 draw_order/实体来源标记；
   手绘线或表格线若精确落在网格上会产生候选（真实边框存在时 `max` 取大者，通常不被缩小）。本
   轮不限制标准格式集合，任意由边框边推得的尺寸都会用于标题锚点/视图区域。
2. **单维缺失整体回退 A4**：只有底边或只有左边（或只有 A3 的底边而 height 未知）时仍得到 A4，
   这是有意的既有语义，避免出现 `(新 width, A4 height)` 混搭。
3. **右边框 span 守卫**：`MIN_RIGHT_BORDER_TOP = 50` 用于排除标题栏竖线（y 到 48）；若将来有高度
   ≤ 60 mm 的非标准小图纸只留右边框，将无法从右边推 height。ISO A4..A0 最小高度 210，不受影响。
4. **`SHEETFORMAT` 识别未变**：`current_sheet_format` 仍要求 4 边齐全才认标准格式；缺边图纸仍拒
   `SHEETFORMAT`，但 `sheet_size` 及其下游已能正确取尺寸。
5. **注释**：`drawing_title.rs::sheet_width` 的文档注释仍描述旧的“仅底边”规则（不在允许修改文件
   清单内，未改）；`sheet_format.rs`/`frame.rs` 自己已更新。
