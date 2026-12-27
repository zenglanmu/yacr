# 验证记录：机械设计域第 187 轮 — `DETAILVIEW` 模型源支持 ELLIPSE（lane `detailellipsesource`）

分支：`solidworks/r187-detailellipsesource`（工作树
`/home/zenglanmu/sources/rust/yacr-worktrees/r187-detailellipsesource`，基于 main `dd7bd7918`，
含第 186 轮全部工作）。

**本 lane 的 `cargo test`、`cargo check`、`cargo build`、`cargo clippy`、`cargo fmt --all -- --check`、
`npm test`、`npm run build`、门禁脚本与截图全部 NOT RUN**：只编辑了文件，所有验证由主控统一运行。
运行事实全部 **NOT VERIFIED**。无 schema/minor、无新命令 ID、无新诊断码（沿用
`drawing.detail_created` / `drawing.detail_approx` / `drawing.detail_empty`）、无 i18n/前端/插件/依赖改动。

## 1. 本 lane 文件

| 文件 | 内容 |
|---|---|
| `crates/cad-app/src/app_drawing_detail_curves.rs`（609 → 839 行） | `Copies::add` 新增 `SemanticGeometry::Ellipse` 分支；新增 `EllipseFrame`、`xy_ellipse_frame`、`ellipse_point`、`ellipse_fully_inside`、`boundary_contains_with_margin`、`ellipse_segments`；常量 `ELLIPSE_FULL_TURN_MARGIN = 1e-12`、`XY_ELLIPSE_TOLERANCE = 1e-9`；`exact_entity` 新增 `SemanticGeometry::Ellipse { .. } => "AcDbEllipse"`；模块文档、`Copies.exact`/`curves`/`add` 文档与 `exact_entity` 文档同步 |
| `crates/cad-app/src/app_drawing_view_curves.rs`（398 行，仅 1 处） | `ellipse_minor_direction` 由私有改为 `pub(crate)`，供 `DETAILVIEW` 复用 r186 的同一 `minor_dir` 约定（含退化回退），不产生第三份复制 |
| `crates/cad-app/src/app_drawing_detail.rs`（996 → 999 行） | 模块文档补 CIRCLE/ARC/ELLIPSE 源与 XY 平面限制；`drawing.detail_empty` 文案括入 ELLIPSE；`drawing.detail_approx` 文案改为 `copied N CIRCLE/ARC/ELLIPSE curve(s) as clipped line-segment approximations`；未改命令逻辑/结构 |
| `crates/cad-app/src/tests/drawing/detail_ellipse_source.rs`（新增 822 行，9 个 `#[test]`）+ `crates/cad-app/src/tests/drawing/mod.rs`（注册 `mod detail_ellipse_source;`） | 见 §3 |
| `crates/cad-app/tests/drawing_detail_view.rs`（764 → 910 行） | 新增 `curve_ellipse` helper 与 `an_exact_ellipse_source_copy_survives_save_and_reinstall`（保存/重开精确 ELLIPSE 副本与边界 CIRCLE） |
| 既有测试同步 | `detail_exact_curves.rs`（5 处）、`detail_curves.rs`（4 处）、`detail_arc_inside.rs`（2 处）的 `CIRCLE/ARC curve(s)` 文案字面量改为 `CIRCLE/ARC/ELLIPSE curve(s)`；`detail_ellipse.rs` 的 `detail_empty` 文案断言补 `ELLIPSE`；断言语义均未放宽 |
| `AGENTS.md`（DETAILVIEW 句） | 补“源 ELLIPSE（仅模型 XY 平面）完全位于边界内 → 精确 ELLIPSE，其余采样线段近似并计 `drawing.detail_approx`（非 XY 平面跳过）” |
| `docs/validation-mechanical-ui-r187-detailellipsesource.md`（新增） | 本记录 |

所有改动文件均 ≤1000 行；`app_drawing_detail.rs` 为 999 行。未改 `app_drawing_detail_poly.rs`、
`app_drawing_detail_ellipse.rs`、`app_drawing_sheet/`；`app_drawing_sheet::model_bounds` 的
Ellipse 包围（r186）已足够让仅 ELLIPSE 模型通过 `MAKEDRAWING`。无 `part<数字>` 命名、无
`enum`/`namespace`/参数属性、新诊断文案为英文。

## 2. 椭圆源判定规则

### 2.1 参数化与跳过条件（`xy_ellipse_frame`）

- 仅 XY 平面椭圆：`normal.x/normal.y` 绝对值 `<= 1e-9`、`|normal.z| - 1` 绝对值 `<= 1e-9`
  （法向 ∥ ±Z 且为单位长度）；`|major_axis.z| <= 1e-9`。
- 有限/正值：`center.x/center.y`、`normal` 三分量、`major_axis` 三分量、`ratio`、`start`、`sweep`
  全部有限；`ratio > 0`；`|major_axis| > 0`（3D 长度）；`|sweep| > 1e-9`（退化弧，沿用 ARC 跳过规则）；
  `minor = minor_dir_xy * |major_axis| * ratio` 必须有限。
- 任一不满足直接 `return`（不采样、不复制、不计 `curves`）。非 XY 平面椭圆（含 normal 倾斜或
  major 含 Z 分量）不进入局部视图，未来可扩展。
- 参数化复用 r186 DRAWVIEW 约定：`p(t) = center + major_axis cos t + minor_dir * |major_axis| * ratio sin t`，
  `minor_dir = app_drawing_view_curves::ellipse_minor_direction(normal, major_unit)`（即
  `normalize(cross(normalize(normal), normalize(major_unit)))`，退化回退 cross(+Z, major) 再 (1,0,0)）；
  `major=(major_axis.x, major_axis.y)`、`minor=minor_dir.xy * |major_axis| * ratio`。
- 整圈阈值：`|sweep| >= TAU - 1e-12` 视为整椭圆（判定、采样、诊断一致）。

### 2.2 完全位于边界内 → 精确 ELLIPSE（`ellipse_fully_inside`）

- 采样密度：整圈/整圈以上取 `CONTAINMENT_SAMPLES = 128` 点（`start + TAU*k/128`，不含重复终点）；
  部分弧取 `n = max(16, ceil(|sweep|/TAU*128))`（`start + sweep*k/n`，含两端），
  余量 `M = INSIDE_MARGIN = 1e-6`。
- 每个采样点按边界类型判定（`boundary_contains_with_margin`）：
  - Circle：`hypot(p - bc) <= R - M`（bc/R 必须有限）；
  - Rect：`x ∈ [min.x + M, max.x - M]` 且 `y ∈ [min.y + M, max.y - M]`；
  - Ellipse（可旋转）：参数校验后逆旋转/缩放 `u=(dx cos+dy sin)/rx`、`v=(-dx sin+dy cos)/ry`，
    `u²+v² <= 1 - M`；
  - Poly：`point_strictly_inside`（严格内部，触边/顶点算外）。
- 全部满足 → `self.exact.push(geometry.clone())` 并返回（不采样、不增 `curves`、不产
  `drawing.detail_approx`）。四种边界均为逐采样点判定；采样点之间穿出边界的极短凸起可能漏判
  （与 r174/r179 采样同级的理论边界，已写明；边界判定用 128 点/圈 + 16 点下限 + 1e-6 余量）。
- 贴边/内切：点恰在边界上时 `<= 1 - M`（或 `R - M`）不成立 → 非精确，落到近似路径。

### 2.3 穿越/部分在边界内 → 线段近似（`ellipse_segments`）

- 整圈/整圈以上：`CIRCLE_SEGMENTS = 64` 段闭合折线（点 k 在 `start + TAU*k/64`，末段闭合回点 0）。
- 部分弧：`ceil(|sweep|/TAU*64)` 段，`clamp(2, ARC_SEGMENT_CAP=256)`；`points.windows(2)` 得到弦。
- 每相邻点弦走 `boundary.clip_segment` 裁剪，`hi - lo > 1e-9` 才写入 `segments`；
  至少写入一条线段时 `curves += 1`（`add_curve`），没有线段（全在外）不计数。
- 完全在外由“inside 判定失败 + 裁剪无段”覆盖，不产副本也不计 `curves`。
- 精确副本实体（`exact_entity`）保留原 `center/normal/major_axis/ratio/start/sweep`，只换 id、
  `DETAIL_<id>` 层、`SpaceId::Model`、`draw_order`（`detail_view` 统一 `8000 + index`），
  `type_key = "AcDbEllipse"`；`is_empty`/rows/`objects` 自动计入 `exact`。

### 2.4 诊断文案

- `drawing.detail_approx`（`copies.curves > 0` 时）：`DETAILVIEW: copied N CIRCLE/ARC/ELLIPSE curve(s)
  as clipped line-segment approximations`，N 只计近似曲线（精确副本不计）。
- `drawing.detail_empty`：`the detail {kind} contains no model
  LINE/POLYLINE/CIRCLE/ARC/ELLIPSE/POINT geometry`。
- 旧测试同步：仅上述字面量同步（`detail_exact_curves.rs` 5 处、`detail_curves.rs` 4 处、
  `detail_arc_inside.rs` 2 处；`detail_ellipse.rs` 1 处空消息）；旧测试夹具未含模型源 ELLIPSE，
  结果计数/draw_order/几何断言不变。

## 3. 新测试夹具与用例（`detail_ellipse_source.rs`，9 项）

helper 复制 `detail_exact_curves.rs` 风格：`base_builder`（layer 0）、`model_ellipse`（`object.type_key
= "AcDbEllipse"`，接受 normal/major/ratio/start/sweep）、`xy_ellipse`（normal +Z、major (rx,0,0)、
start 0、sweep TAU）、`model_line/model_circle/model_arc/model_point`、`execute`、`detail_with`、
`detail_circle/detail_rect/detail_poly/detail_ellipse`、`app_with`（插入实体后先 `MAKEDRAWING`）、
`drawing_of`、`detail_layer`、`detail_lines`、`ellipse_count`、`exact_ellipse`（按中心/长轴/ratio/start/sweep
匹配并返回实体）、`approx_message`、`label_order`。

| 测试 | 夹具/数值 | 断言 |
|---|---|---|
| ① `circle_boundary_copies_an_xy_ellipse_exactly` | 边界圆 (0,0) R=10；源 ELLIPSE center (0,0) major (5,0,0) ratio 0.5 start 0 sweep TAU | detail 层无 LINE；精确 ELLIPSE（type_key `AcDbEllipse`、layer/space `Model`、draw_order 8000，center/normal/major/ratio/start/sweep 逐项 0,0,0 / 0,0,1 / 5,0,0 / 0.5 / 0 / TAU）；ellipse 数 1；诊断仅 `detail_created` `(3 rows)`，无 approx；detail 层实体数 3 |
| ② `rotated_major_axis_ellipse_is_copied_exactly` | 边界圆 (0,0) R=6；major 30° 长半轴 5、ratio 0.5、整圈 | 无 LINE；精确 ELLIPSE（major 分量 5cos30/5sin30、z=0、normal +Z、ratio 0.5），draw_order 8000，无 approx，`(3 rows)` |
| ③ `partial_ellipse_arc_inside_keeps_its_original_parameters` | 边界圆 (0,0) R=10；源 center (2,2) major (4,0,0) ratio 0.5 start 0.5 sweep π/2 | 无 LINE；精确 ELLIPSE 保留 start=0.5、sweep=π/2，draw_order 8000，无 approx，`(3 rows)` |
| ④ `crossing_ellipse_is_sampled_into_clipped_chords_and_counted` | 边界圆 (0,0) R=10；源 center (8,0) major (5,0,0) ratio 0.5 整圈（最右 13>10） | detail 层 LINE 非空且端点 `x²+y² <= 100+1e-6`；ellipse 数 0；诊断 2 条（`detail_created` + `detail_approx`），approx 精确文案 `copied 1 CIRCLE/ARC/ELLIPSE curve(s)` |
| ⑤ `ellipse_wholly_outside_is_skipped_and_an_empty_detail_writes_nothing` | 边界圆 (0,0) R=10；源 center (20,0) major 5 ratio 0.5 | `drawing.detail_empty`，消息含新 `LINE/POLYLINE/CIRCLE/ARC/ELLIPSE/POINT`；revision/实体数不变、无 `DETAIL_` 层（零写入） |
| ⑥ `rect_rotated_ellipse_and_poly_boundaries_copy_inside_and_approximate_crossing_ellipses` | Rect [−10,10]²：源 center (0,0)/(8,0) major 5 ratio 0.5；旋转椭圆边界 (0,0, rx20, ry10, 30°)：源 center 沿 30° 距离 0/16、major 8 ratio 0.5；Poly 方形 [−10,10]²：源 (0,0)/(8,0) major 5 | 三种边界各自：在内 → 无近似弦（Rect/Poly 仅 4 条边界 LINE）、精确 ELLIPSE draw_order 8000、无 approx、rows `(6 rows)`（Rect/Poly）或 `(3 rows)`（椭圆边界）；穿越 → 裁剪 LINE 非空/多于边界、无源精确副本（椭圆边界只剩 1 条边界 ELLIPSE）、approx 1 圈 |
| ⑦ `ellipse_touching_or_just_outside_the_margin_falls_back_to_approximation` | 边界圆 (0,0) R=5；源 major 5（内切，t=0 点在边界）、major 5.001（微超出）、major 4.999（余量 1e-3>1e-6） | 5/5.001：非精确，裁剪 LINE 非空、ellipse 数 0、approx 1 圈；4.999：无 LINE、精确 ELLIPSE、无 approx（写清贴边+margin 实际判定） |
| ⑧ `non_xy_ellipses_and_invalid_parameters_are_skipped` | (a) normal (0,1/√2,1/√2) 仅源；(b) normal +Z 但 major (5,0,1) 仅源；(c) 合法 ELLIPSE+LINE 混合；(d) 非法参数表：ratio 0/−0.5、center NaN、major 0、sweep NaN、start NaN、sweep 0（各配一条边界外 LINE 让 `MAKEDRAWING` 可行）；(e) 倾斜 ELLIPSE + LINE | (a)(b) `drawing.detail_empty` 零写入；(c) 成功无 approx；(d) 每个均 `drawing.detail_empty`（未采样/未复制/未计数）；(e) 仅 LINE 被复制（1 条 LINE）、ellipse 数 0、无 approx、`(3 rows)` |
| ⑨ `mixed_exact_curve_sources_and_approximations_keep_order_and_count_only_approx` | 边界圆 R=10；源按 id 顺序：CIRCLE r=3（精确）、ARC (8,0) r=5 左半（精确）、ELLIPSE (0,0) major 4 ratio 0.5（精确）、ARC 右半（近似）、ELLIPSE (8,0) major 5 ratio 0.5（近似）、POINT (1,1) | LINE 非空；精确 CIRCLE/ARC/ELLIPSE draw_order 依次 `8000+lines+1/+2/+3`，边界 CIRCLE `+4`，`DETAIL A` `+5`；rows = `lines + 1 + 3 + 1 + 1`；诊断恰 2 条（`detail_created` + `detail_approx`），approx 精确文案 `copied 2 CIRCLE/ARC/ELLIPSE curve(s)`；Arc 精确数 1、Ellipse 精确数 1 |

集成测试 `tests/drawing_detail_view.rs::an_exact_ellipse_source_copy_survives_save_and_reinstall`：
仅 ELLIPSE 源 center (50,30)、major (8,0,0)、ratio 0.5、整圈 → `MAKEDRAWING` + `DETAILVIEW` 圆
(50,30) R=15 → snapshot/install → detail 层恰 3 行（精确 ELLIPSE + 边界 CIRCLE + DETAIL A，无 LINE），
精确副本 type_key `AcDbEllipse`/layer/space/center/normal/major/ratio/start/sweep 保持，边界圆半径 15。

## 4. 主控验证命令（本 lane 均 NOT RUN）

```bash
cd /home/zenglanmu/sources/rust/yacr-worktrees/r187-detailellipsesource
cargo test -p cad-app --lib detail
cargo test -p cad-app --lib detail_ellipse_source
cargo test -p cad-app --test drawing_detail_view
cargo check -p cad-app --all-targets --locked
cargo clippy -p cad-app --all-targets --locked -- -D warnings
# 10-crate clippy（与主控一致，见 AGENTS.md 全量门禁）
cargo fmt --all -- --check
python3 scripts/check-file-size.py
python3 scripts/check-file-naming.py
python3 scripts/check-command-docs.py
python3 scripts/check-i18n.py
```

## 5. 风险点 / 待主控确认

1. 采样保守性：椭圆源的四类边界均按 128 点/圈（弧最少 16 点、含两端）采样判定，采样点之间的
   短凸起可能被漏判为“完全在内”（同样存在于既有 r174/r179 的 ellipse/poly 边界判定）；余量
   1e-6 只防止贴边误判，不提供解析保证。
2. `ratio <= 0` 按任务要求跳过（r186 DRAWVIEW 对源 ELLIPSE 用 `ratio.abs()` 投影；本轮局部视图
   不复制负/零 ratio）。
3. 非 XY 平面椭圆静默跳过（无诊断码，不计 `curves`）；若模型只有非 XY 椭圆 → `drawing.detail_empty`。
4. `|sweep| <= 1e-9` 视为退化并跳过（与 ARC 一致；含 sweep=0）。
5. `app_drawing_detail.rs` 已 999 行（上限 1000），后续改动需先压缩行数。
6. 诊断文案从 `CIRCLE/ARC` 改为 `CIRCLE/ARC/ELLIPSE`，已同步代码内全部字面量断言；若仓库还有
   检查该文案的隐藏/外部脚本或文档，需要主控 grep 后同步（本 lane grep `crates/` 与 `tests/` 仅上述 4 个文件）。
