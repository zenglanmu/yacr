# 验证记录：机械设计域第 189 轮 — `DETAILVIEW` 模型源支持 SPLINE（lane `detailsplinesource`）

分支：`solidworks/r189-detailsplinesource`（工作树
`/home/zenglanmu/sources/rust/yacr-worktrees/r189-detailsplinesource`，基于 main `0cb75a2eb`，
含第 188 轮全部工作）。

**本 lane 的 `cargo test`、`cargo check`、`cargo build`、`cargo clippy`、`cargo fmt --all -- --check`、
`npm test`、`npm run build`、门禁脚本与截图全部 NOT RUN**：只编辑了文件，所有验证由主控统一运行。
运行事实全部 **NOT VERIFIED**。无 schema/minor、无新命令 ID、无新诊断码（沿用
`drawing.detail_created` / `drawing.detail_approx` / `drawing.detail_empty`）、无 i18n/前端/插件/依赖改动。

## 1. 本 lane 文件

| 文件 | 内容 |
|---|---|
| `crates/cad-app/src/app_drawing_detail_curves.rs`（836 → 951 行） | `Copies::add` 新增 `SemanticGeometry::Spline` 分支；新增 `xy_spline_points`、`spline_control_span`；常量 `XY_SPLINE_TOLERANCE = 1e-9`、`SPLINE_SAMPLE_EXTENT_FRACTION = 1e-4`、`SPLINE_SEGMENT_CAP = 512`、`SPLINE_SEGMENT_MIN = 8`；`exact_entity` 新增 `SemanticGeometry::Spline { .. } => "AcDbSpline"`；模块文档、`Copies.exact`/`curves`/`add` 与 `exact_entity` 文档同步 |
| `crates/cad-app/src/app_drawing_detail.rs`（999 → 999 行，未增行） | 只改模块文档与两条文案：`drawing.detail_empty` 括入 SPLINE；`drawing.detail_approx` 改为 `DETAILVIEW: copied N CIRCLE/ARC/ELLIPSE/SPLINE curve(s) as clipped line-segment approximations`（字符串在 `clipped` 后换行续接，行数不变）；未改命令逻辑/结构 |
| `crates/cad-app/src/app_drawing_sheet/sheet_w.rs`（558 → 563 行） | `model_bounds` 新增 `SemanticGeometry::Spline` 分支（控制点 XY 包围），使仅 SPLINE 模型可通过 `MAKEDRAWING` 并让 `DETAILVIEW` 取得父视图 bounds（与 r186 为 ELLIPSE 增加 bounds 的先例一致） |
| `crates/cad-app/src/tests/drawing/detail_spline_source.rs`（新增 953 行，9 个 `#[test]`）+ `crates/cad-app/src/tests/drawing/mod.rs`（注册 `mod detail_spline_source;`） | 见 §3 |
| 既有测试同步 | `detail_exact_curves.rs`（5 处）、`detail_curves.rs`（4 处）、`detail_arc_inside.rs`（2 处）、`detail_ellipse_source.rs`（2 常量）的 `CIRCLE/ARC curve(s)`/`CIRCLE/ARC/ELLIPSE curve(s)` 文案字面量改为 `CIRCLE/ARC/ELLIPSE/SPLINE curve(s)`；`detail_ellipse.rs` 与 `detail_ellipse_source.rs` 的 `detail_empty` 文案断言补 `SPLINE`；断言语义均未放宽 |
| `AGENTS.md`（DETAILVIEW 句） | 补“源 SPLINE（XY 平面）完全位于边界内 → 精确 SPLINE，其余采样线段近似并计 `drawing.detail_approx`（非 XY 平面跳过）” |
| `docs/validation-mechanical-ui-r189-detailsplinesource.md`（新增） | 本记录 |

所有改动文件均 ≤1000 行；`app_drawing_detail.rs` 保持 999 行。未改 `app_drawing_detail_poly.rs`、
`app_drawing_detail_ellipse.rs`、其余 sheet 模块、schema/minor、命令 ID、i18n、前端、插件。
无 `part<数字>` 命名、无 `enum`/`namespace`/参数属性、新诊断文案为英文。

## 2. SPLINE 源判定规则

### 2.1 跳过条件（`Copies::add` Spline 分支 + `xy_spline_points`）

- `control_points.len() < 2` → 跳过（不采样/不复制/不计数）。
- `cad_geometry::NurbsCurve::new(degree as usize, control_points, knots, weights)` 返回 `Err` → 跳过：
  覆盖 degree 0、`n < degree + 1`、非有限控制点、knots 长度不对/非有限/非单调、weights 长度不对/
  非有限/非正、knot domain 为空（空 weights 由 `NurbsCurve::new` 补为全 1）。
- 仅 XY 平面：控制点任一 `|z| > 1e-9` → 跳过；采样后任一点非有限或 `|z| > 1e-9` → 跳过。
- 采样点少于 2 个 → 跳过。
- 非 XY 平面/非法样条静默跳过（无诊断、不计 `curves`）；模型只有这类样条 → `drawing.detail_empty`。

### 2.2 采样（`xy_spline_points`）

- `NurbsCurve::discretize(tolerance, &TessellationParams { tolerance, max_segments: 512,
  min_segments: 8 })`：自适应二分，确定性；`tolerance = max(控制点包围盒 3D 对角线 × 1e-4, 1e-9)`。
- `discretize` 输出按参数顺序的采样点，包含 domain 首尾；它本身不追加闭合段。
- **`closed` 处理**：`closed == true` 且采样首尾点距离 `> 1e-9` 时，把首点追加到末尾以形成闭合段；
  首尾已重合（常见的首尾控制点重合的 clamped 闭合样条）则不追加。`closed` 标志原样保留在精确副本里。
- 采样点转 2D `(x, y)`。

### 2.3 完全位于边界内 → 精确 SPLINE

- 所有采样点（闭合时含追加的闭合段端点）满足 `boundary_contains_with_margin(point, boundary)`（余量
  `1e-6`，圆/矩形/旋转椭圆/多边形四种边界与 r187 共用同一判定）→ `exact.push(geometry.clone())` 并返回，
  不增 `curves`、不产 `drawing.detail_approx`。
- 有限采样点之间若存在穿出边界的短凸起可能漏判（与 r174/r179/r187 同级保守采样边界，已写入模块文档）。
- 贴边/内切：余量 `1e-6` 使其不成立 → 落入近似路径。

### 2.4 穿越/部分在边界内 → 线段近似

- 相邻采样点组成线段，逐段 `boundary.clip_segment(a, b)`，`hi - lo > 1e-9` 才写入 `segments`
  （`add_curve`）；至少一条线段时 `curves += 1`。
- 完全在外：inside 判定失败且裁剪无段 → 不复制不计数。
- 近似/精确副本实体（`exact_entity`）：Spline → `type_key = "AcDbSpline"`；保留
  `degree/knots/control_points/weights/closed` 原样，仅换 id、`DETAIL_<id>` 图层、`SpaceId::Model`、
  `draw_order`（`detail_view` 统一 `8000 + index`）。

### 2.5 诊断文案

- `drawing.detail_approx`（`copies.curves > 0` 时）：`DETAILVIEW: copied N CIRCLE/ARC/ELLIPSE/SPLINE
  curve(s) as clipped line-segment approximations`，N 只计近似曲线（精确副本不计；一次近似样条计 1）。
- `drawing.detail_empty`：`the detail {kind} contains no model
  LINE/POLYLINE/CIRCLE/ARC/ELLIPSE/SPLINE/POINT geometry`。

## 3. 新测试夹具与用例（`detail_spline_source.rs`，9 项）

helper 复制 `detail_ellipse_source.rs` 风格：`base_builder`、`model_spline_raw`/`model_spline`（raw 接受
自定义 knots/weights，`object.type_key = "AcDbSpline"`）、`model_open_spline`（degree 2 控制点
`(0,0),(2,4),(4,0)`，clamped knots，weights 全 1）、`model_crossing_spline`（`(8,0),(12,6),(16,0)`）、
`model_line/model_circle/model_arc/model_ellipse/xy_ellipse/model_point`、`execute`、`detail_with`、
`detail_circle/detail_rect/detail_poly/detail_ellipse`、`app_with`（先 `MAKEDRAWING`）、`drawing_of`、
`detail_layer`、`detail_lines`、`detail_splines`、`exact_caret_spline`、`approx_message`、`label_order`。

| 测试 | 夹具/数值 | 断言 |
|---|---|---|
| ① `open_spline_wholly_inside_circle_is_copied_exactly` | 边界圆 (0,0) R=15；源开口二次 arch | detail 层无 LINE；精确 SPLINE（type_key `AcDbSpline`、layer/space `Model`、draw_order 8000，degree/knots/control_points/weights/closed 逐项原样）；仅 1 条 SPLINE；诊断仅 `detail_created` `(3 rows)`、无 approx；detail 层实体数 2（SPLINE + 边界圆） |
| ② `curved_spline_inside_a_rotated_ellipse_boundary_is_exact` | 边界旋转椭圆 (0,0,rx10,ry8,30°)；degree 3 控制点 `(0,0),(1,3),(3,3),(4,0)` 非共线、weights `[1,2,1,1]` | 无 LINE；精确 SPLINE 保留 degree/knots/control_points/weights/closed，draw_order 8000，无 approx，`(3 rows)` |
| ③ `closed_spline_inside_keeps_its_closed_flag` | 边界圆 (4,0) R=15；degree 3 控制点 `(2,0),(4,-2),(6,0),(4,2),(2,0)`、`closed=true` | 无 LINE；精确 SPLINE 保留控制点/weights 且 `closed == true`，draw_order 8000，无 approx，`(3 rows)` |
| ④ `crossing_spline_is_sampled_into_clipped_chords_and_counted` | 边界圆 (0,0) R=10；源 arch `(8,0),(12,6),(16,0)` | detail 层 LINE 非空且端点 `x²+y² <= 100+1e-6`；SPLINE 数 0；诊断 2 条、approx 精确文案 `copied 1 ...` |
| ⑤ `spline_wholly_outside_is_skipped_and_an_empty_detail_writes_nothing` | 边界圆 (0,0) R=10；源 `(20,0),(22,4),(24,0)` | `drawing.detail_empty` 且消息含 `LINE/POLYLINE/CIRCLE/ARC/ELLIPSE/SPLINE/POINT`；revision/实体数不变、无 `DETAIL_` 层（零写入） |
| ⑥ `rect_ellipse_and_poly_boundaries_copy_inside_and_approximate_crossing_splines` | Rect [−10,10]²、旋转椭圆 (0,0,rx10,ry8,30°)、Poly 方形 [−10,10]²，各取 arch 在内 / crossing arch 在外 | 每种边界：在内 → 仅精确 SPLINE（Rect/Poly 仅 4 条边界 LINE、rows `(6 rows)`；椭圆边界无 LINE、rows `(3 rows)`），draw_order 8000、无 approx；穿越 → 裁剪 LINE 非空（Rect/Poly 多于 4）、SPLINE 数 0、approx `copied 1 ...` |
| ⑦ `non_xy_and_invalid_splines_are_skipped` | (a) 控制点 z=5 仅源；(b) 非法表：控制点 <2、degree 0、NaN 控制点、NaN knot、NaN weight、0 weight、weights 长度错、knots 长度错、非单调 knots（各配边界外 LINE）；(c) z=5 SPLINE + 合法 LINE | (a) `drawing.detail_empty` 零写入；(b) 每个均 `drawing.detail_empty`；(c) 仅 LINE 被复制（1 条 LINE）、SPLINE 数 0、无 approx、`(3 rows)` |
| ⑧ `mixed_exact_curve_sources_and_approximations_keep_order_and_count_only_approx` | 边界圆 R=10；源按 id 顺序：CIRCLE r=3（精确）、ARC 左半（精确）、开口 SPLINE（精确）、ELLIPSE（精确）、ARC 右半（近似）、crossing SPLINE（近似）、POINT | LINE 非空；精确 CIRCLE/ARC/SPLINE/ELLIPSE draw_order 依次 `base+1..+4`、边界圆 `+5`、`DETAIL A` `+6`；rows = `lines + 1 + 4 + 1 + 1`；诊断恰 2 条、approx `copied 2 ...`；detail 层精确 SPLINE 数 1 |
| ⑨ `exact_spline_source_copy_survives_save_and_reinstall` | 仅开口 SPLINE 源 + `MAKEDRAWING` + DETAILVIEW 圆 (0,0) R=15 → `HostController` snapshot/install | 重开后 `DETAIL_` 层恰 2 行（精确 SPLINE + 边界圆）；SPLINE type_key `AcDbSpline`/layer/space/degree/control_points/weights/closed 保持；边界圆半径 15 |

## 4. 主控验证命令（本 lane 均 NOT RUN）

```bash
cd /home/zenglanmu/sources/rust/yacr-worktrees/r189-detailsplinesource
cargo test -p cad-app --lib detail
cargo test -p cad-app --lib detail_spline_source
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

1. **保守采样**：精确判定只看 `discretize` 采样点，采样点之间的短凸起可能穿出边界而被漏判为“完全在内”
   （与 r174/r179/r187 同级边界；采样 tolerance `1e-4 × 控制网对角线`、上限 512 段、余量 1e-6）。
2. **`closed` 语义**：`NurbsCurve::discretize` 不追加闭合段；实现选择在 `closed == true` 且首尾采样点
   距离 `> 1e-9` 时追加首点以闭合近似段。若真实闭合样条的 `closed` 标志只表示元数据而实际首尾不重合，
   近似环会加一条首尾连线；精确副本仍原样保留 `closed` 与源几何。此决定已写入模块文档，待主控确认。
3. **`model_bounds` 扩到 SPLINE**（`sheet_w.rs`）：这是仅 SPLINE 模型能先通过 `MAKEDRAWING` 并在
   `DETAILVIEW` 取父视图 bounds 的必要改动（r186/r187 对 ELLIPSE 的同类先例）。副作用：`DRAWVIEW`
   以 `model_bounds.is_none()` 做的守卫对“仅 SPLINE 模型”不再拒绝，但 `DRAWVIEW` 本身不投影 SPLINE，
   会生成不含样条的视图行；当前无测试覆盖该组合，请主控决定是否需要在 `DRAWVIEW` 单独补拒绝或支持。
4. 非 XY 平面样条静默跳过（无诊断码，不计 `curves`）；仅非 XY/非法样条 → `drawing.detail_empty`。
5. `app_drawing_detail.rs` 仍为 999 行（上限 1000），curves 文件 951 行；后续改动需先压缩行数。
6. 诊断文案从 `CIRCLE/ARC/ELLIPSE` 改为 `CIRCLE/ARC/ELLIPSE/SPLINE`，已同步 `crates/` 内全部字面量
   断言（grep 仅剩 connector/constraint 的无关注释）；若仓库外脚本仍断言旧文案，需主控同步。
7. 旧测试夹具未含模型源 SPLINE，旧结果（点数/行数/draw_order）不变；只有文案字面量同步。
