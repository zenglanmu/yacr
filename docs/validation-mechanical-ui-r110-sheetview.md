# R110 `sheetview` 验证记录（机械设计域工程图：视图投影区随图纸格式扩展）

分支：`solidworks/r110-sheetview`（工作树 `r110-sheetview`，基于 main `3f730c997`，含第 109 轮
`MAKEDRAWING/NEWSHEET [A4|A3|A2|A1|A0]` 全部工作）。
范围：图纸视图投影区（viewport clip / 视图框 / 投影视图 / 剖视 / 详图 / 模型项尺寸）按图纸实际
格式的纸面尺寸计算，不再固定 A4。

**无 schema / minor 变更，无新增 CommandId / 命令名 / payload / 前端生产逻辑 / i18n 文案改动**。
本轮只编辑源码、测试与本文档。**按 lane 约束未运行 `cargo test`/`cargo build`/`cargo check`/
`cargo fmt`/`cargo clippy`/任何截图命令；下列验证命令全部 NOT RUN，由主控执行。**
（仅用 `python3` 做了行数统计与浮点期望值核算。）

## 1. 共享几何 helper（新文件 `crates/cad-app/src/app_drawing_sheet/frame.rs`）

`app_drawing_sheet.rs` 注册 `mod frame;` 并 `pub(crate) use`：
`sheet_size`、`view_region`、`layout_view_region`、`two_band_split`、`standard_view_clips`、
`detail_band_split`。`drawing_title.rs` 的 `sheet_width` 保留为 `sheet_size(..).0` 兼容包装。

### 1.1 `sheet_size(drawing, layout) -> (f64, f64)`

- 只扫描该 layout 的 `SpaceId::Paper(layout)`、`layer == LayerId(0)` 的 LINE。
- 底边框：`start ≈ (10,10)`、`end.y ≈ 10`、`end.x > 20`，容差 `1e-6`；
  `W = end.x + 10`，多条取最长。
- 左边框：LINE 两端 `x ≈ 10`，一端 `y ≈ 10`、另一端 `y > 20`，容差 `1e-6`；
  `H = max(y) + 10`，多条取最长。接受上下两个方向：`create_sheet` 实际按
  `(10, H-10) -> (10, 10)` 写出左边框（与底边 `(10,10) -> (W-10,10)` 方向相反），两种方向均匹配。
- 任一缺失（含无图框 / 手工布局）→ 回退 A4 `(297, 210)`（两边一起回退）。
- `MAKEDRAWING/NEWSHEET` 写入的外边 `(10,10)-(W-10,10)` 与 `(10,10)-(10,H-10)` 可被精确还原：
  A4→(297,210)、A3→(420,297)、A2→(594,420)、A1→(841,594)、A0→(1189,841)。

### 1.2 `view_region(width, height)`

```
view_region(w, h) = ((30.0, 60.0), (w - 20.0, h - 20.0))
```

| 格式 | W×H | view region |
|---|---|---|
| A4 | 297×210 | `(30,60)-(277,190)`（逐值等于旧 `VIEW_MIN`/`VIEW_MAX`） |
| A3 | 420×297 | `(30,60)-(400,277)` |
| A2 | 594×420 | `(30,60)-(574,400)` |
| A1 | 841×594 | `(30,60)-(711,574)` |
| A0 | 1189×841 | `(30,60)-(1169,821)` |

`layout_view_region(drawing, layout) = view_region(sheet_size(..))`。

### 1.3 分带公式（按 A4 基准比例缩放，A4 逐值不变）

- 两带水平分割 `two_band_split(region)` → `(left_max_x, right_min_x)`：
  `available = (max_x - min_x) - 10`；
  `left_max = min_x + available * 120 / 237`；`right_min = left_max + 10`。
  A4：`available=237`，`left_max=150`，`right_min=160`（与旧 `VIEW_MID=150`、`VIEW_MID+10=160` 一致）。
  A3：`available=360`，`left_max = 212.27848101265823`，`right_min = 222.27848101265823`。
- 竖向偏移 `band_y(region, a4_offset) = min_y + (max_y-min_y) * a4_offset / 130`。
  A4 高度 130；A3 高度 217。
- `standard_view_clips(region)`（`DRAWVIEW STANDARD` 的三个 clip `[top, front, right]`）：
  - top：`(min_x, band_y(58))-(left_max, max_y)`；A4 `(30,118)-(150,190)`。
  - front：`(min_x, min_y)-(left_max, band_y(50))`；A4 `(30,60)-(150,110)`。
  - right：`(right_min, min_y)-(max_x, max_y)`；A4 `(160,60)-(277,190)`。
  - A3：top `(30,156.81538461538463)-(212.27848101265823,277)`，
    front `(30,60)-(212.27848101265823,143.46153846153845)`，
    right `(222.27848101265823,60)-(400,277)`。
- `detail_band_split(region)` → `(second_bottom_y, second_top_y)`：
  `second_bottom = band_y(60)`、`second_top = band_y(68)`。
  A4 `(120, 128)`；A3 `(160.15384615384616, 173.5076923076923)`。

## 2. 各命令替换点

| 文件 | 旧（固定 A4 常量） | 新 |
|---|---|---|
| `app_drawing_sheet/sheet_w.rs` `create_sheet` | `VIEW_MIN/VIEW_MAX` 做模型适配 scale、初始 viewport clip、视图框 4 条 LINE | `view_region(format.width(), format.height())`；同时 **删除** `SHEET_W/SHEET_H/VIEW_MIN/VIEW_MAX` 常量及 `app_drawing_sheet.rs` re-export |
| `app_drawing_view.rs` `DRAWVIEW FRONT...` | `VIEW_MIN=(30,60)`、`VIEW_MID=150`、`VIEW_MAX=(277,190)` | `layout_view_region` + `two_band_split`：主视图 `left band`、投影视图 `right band` |
| `app_drawing_view.rs` `DRAWVIEW STANDARD` | `TOP_CLIP/FRONT_CLIP/RIGHT_CLIP` 常量 | `standard_view_clips(layout_view_region(..))` |
| `app_drawing_section.rs` `SECTIONVIEW` | `VIEW_MIN/VIEW_MID/VIEW_MAX` 做父 viewport、剖视 viewport、`SECTION A-A` 标签位 | `layout_view_region` + `two_band_split`；标签 `(left_max+14, max_y+3)` |
| `app_drawing_detail.rs` `DETAILVIEW` | `VIEW_MIN/VIEW_MID/VIEW_MAX` + `SECOND_TOP=128`/`SECOND_BOTTOM=120` | `layout_view_region` + `two_band_split` + `detail_band_split`；`DETAIL A` 标签 `(left_max+14, min_y-8)` |
| `app_drawing_items.rs` `DRAWMODELITEMS` | `on_sheet` 用 `SHEET_W=297`/`SHEET_H=210` 判断尺寸偏移线是否在纸内 | `sheet_size(drawing, layout)`（A4 仍为 297/210；大图纸按真实纸面） |

- `DRAWSMARTDIM`：原本就用 stored `viewport.paper_bounds()`（clip 推导），无改动；A3 clip 变大后
  自动接受 A4 纸外的投影线。
- `DRAWMODELITEMS` 的模型可见线过滤原本就用 stored viewport bounds，无改动；仅纸面范围检查改为
  实际图纸尺寸。
- 每张图纸独立：`DRAWVIEW`/`SECTIONVIEW`/`DETAILVIEW` 仍按活动 layout 的 `SpaceId::Paper(layout)`
  与图层 `layer_overrides` 隔离；`DRAWNOTE`/纸面表格锚点仍由输入坐标决定，不随 region 变化；
  `DRAWTITLE` 仍用 `sheet_width = sheet_size.0`。
- 视图框（4 条 LINE）改为写 region 边框：A3 `(30,60)-(400,277)`；A4 仍 `(30,60)-(277,190)`。

## 3. A4 逐值不变核对

- `view_region(297,210) == ((30,60),(277,190))`，等于旧 `VIEW_MIN`/`VIEW_MAX`。
- `two_band_split(A4) == (150,160)`。
- `standard_view_clips(A4) == [((30,118),(150,190)), ((30,60),(150,110)), ((160,60),(277,190))]`。
- `detail_band_split(A4) == (120,128)`。
- `create_sheet` A4：模型适配 scale 仍为 `min(247/100, 130/60)*0.9 = 1.95`；clip 与视图框不变；
  标题栏/文本不变（`drawing_title` 锚点函数未改）。
- `DRAWMODELITEMS` A4：`sheet_size` 回退/派生均为 `(297,210)`，与旧 `SHEET_W`/`SHEET_H` 相同。
- A3 模型适配 scale：`min(370/100, 217/60)*0.9 = 3.255`（A4 为 1.95），初始 viewport clip
  `(30,60)-(400,277)`。
- 所有带固定数值的 A4 旧断言（`drawing_projected_view.rs` STANDARD clips、`section.rs` 标签位、
  `detail.rs` 标记标签位等）未改动，因 helper 在 A4 上复现旧常量。

## 4. 文档边界 / 回退

- 图框缺失或只有一边（手工 layout、未调用 MAKEDRAWING 的布局）→ `sheet_size` 回退 `(297,210)`，
  region 回退 `(30,60)-(277,190)`，band 回退 A4 值；命令仍按现有 `drawing.no_sheet`/`drawing.no_view`
  拒绝条件执行。
- 大图纸仅改变存储的纸面矩形与模型适配比例；**真实像素/打印输出未验证（NOT VERIFIED）**。
- `command_payload/payload_extra/sheet_format.rs` 的模块注释仍写“does not scale the projected view
  region”，该文件不在本 lane 可改清单内，未修改（仅文档注释过期，不影响行为）。

## 5. 测试

### 5.1 既有测试同步（按新事实，未放宽断言）

- `crates/cad-app/src/tests/drawing/drawing_sheet.rs`
  `makedrawing_a3_draws_its_frame_title_block_and_anchors`：A3 clip 改为 `(30,60)-(400,277)`、
  视图框 4 条 LINE 改 400/277、模型中心映射用 A3 region 中心。
- `crates/cad-app/src/tests/drawing/multisheet.rs`
  `newsheet_accepts_a_sheet_format_and_bare_newsheet_stays_a4`：A2 clip 改为 `(30,60)-(574,400)`、
  视图框 4 条 LINE 改 574/400；裸 `NEWSHEET` A4 断言未动。
- `tests/drawing/mod.rs` 注册 `mod sheet_view_region;`。

### 5.2 新增测试

`crates/cad-app/src/tests/drawing/sheet_view_region.rs`：

1. `makedrawing_a3_clips_and_fits_the_larger_region_while_a4_is_unchanged`
   — A3 clip `(30,60)-(400,277)`、A3 fit scale `1/3.255`；A4 clip `(30,60)-(277,190)`、
   fit scale `1/1.95`。
2. `drawview_front_on_a3_uses_the_larger_two_band_region_and_keeps_a4_unchanged`
   — A3 两个 viewport clip = 左 `(30,60)-(212.278...,277)`、右 `(222.278...,60)-(400,277)`；
   `VIEW_FRONT` 副本经右侧 viewport 变换后全部落在右带内且纸面宽度 > A4 右带 117；A4 clip 仍
   `(30,60)-(150,190)` / `(160,60)-(277,190)`。
3. `drawview_standard_on_a3_splits_the_larger_region_and_keeps_a4_unchanged`
   — A3 三 viewport clip 与 `standard_view_clips` 公式一致；A4 三 clip 仍为旧常量。
4. `sectionview_on_a3_uses_the_larger_region_for_both_viewports_and_label`
   — A3 父 viewport / 剖视 viewport clip；`SECTION A-A` 标签 `(left_max+14, 280)`。
5. `detailview_on_a3_uses_the_larger_right_column`
   — A3 单视图：detail 占整个右带 `(222.278...,60)-(400,277)`，`DETAIL A` 标签
   `(left_max+14, 52)`；有第二视图：第二视图 clip 上带 `(222.278...,173.507...,277)`、
   detail clip 下带 `(222.278...,60)-(400,160.153...)`。
6. `smart_dim_and_model_items_on_a3_accept_projected_lines_outside_the_a4_region`
   — A3 上 100 mm 模型投影到旧 A4 右边界（x=277）之外；`DRAWSMARTDIM` 仍成功（4 objects），
   `DRAWMODELITEMS` 成功（16 objects、5 个数值文本），纸面实体出现 x>297 且 ≤420 的尺寸线
   （旧 `SHEET_W=297` 会拒绝全部 4 条模型尺寸并返回 `drawitem.nothing`）。
7. `a_frame_less_manual_layout_falls_back_to_a4_sheet_size_and_region`
   — 手建无图框 layout：`sheet_size == (297,210)`、`view_region == A4`，
   `DRAWVIEW FRONT` 落位为 A4 两带 `(30,60)-(150,190)` / `(160,60)-(277,190)`。

`crates/cad-app/src/app_drawing_sheet/frame.rs` 内 `#[cfg(test)] mod tests`：

- `sheet_size_derives_every_iso_format_from_the_frame` — A4/A3/A2/A1/A0 五种图框尺寸反推。
- `sheet_size_falls_back_to_a4_without_a_complete_frame` — 只有底边无线 → `(297,210)`。
- `a4_region_and_band_splits_keep_the_historical_values` — A4 region 与全部 A4 分带逐值。
- `a3_region_is_larger_and_keeps_the_lower_left_origin` — A3 region / 分带定性+公式核对。

## 6. 主控验证命令（全部 NOT RUN）

```bash
git -C /home/zenglanmu/sources/rust/yacr-worktrees/r110-sheetview status --porcelain
cargo fmt --all -- --check
cargo test -p cad-app --lib tests::drawing::sheet_view_region --locked
cargo test -p cad-app --lib tests::drawing::drawing_sheet --locked
cargo test -p cad-app --lib tests::drawing::multisheet --locked
cargo test -p cad-app --lib tests::drawing::detail --locked
cargo test -p cad-app --lib tests::drawing::section --locked
cargo test -p cad-app --lib tests::drawing::model_items --locked
cargo test -p cad-app --lib tests::drawing::smart_dim --locked
cargo test -p cad-app --lib tests::drawing::smart_dim_angle --locked
cargo test -p cad-app --lib app_drawing_sheet::frame --locked
cargo test -p cad-app --lib tests::drawing:: --locked
cargo test -p cad-app --test drawing_projected_view --locked
cargo test -p cad-app --test drawing_section_view --locked
cargo test -p cad-app --test drawing_detail_view --locked
cargo test -p cad-app --test drawing_note --locked
cargo clippy -p cad-app --all-targets --locked -- -D warnings
python3 scripts/check-file-size.py
python3 scripts/check-file-naming.py
```

## 7. 验证状态

| 项目 | 状态 |
|---|---|
| `cargo test`（cad-app 全部相关测试） | **NOT RUN**（lane 禁跑，由主控执行） |
| `cargo build` / `cargo check` | **NOT RUN** |
| `cargo fmt --check` / `cargo clippy` | **NOT RUN** |
| 真实渲染/打印像素（A3/A2/A1/A0 视图落位） | **NOT VERIFIED** |
| 既有 A4 行为逐值不变 | 源码核对 + 断言同步；待主控测试确认 |
