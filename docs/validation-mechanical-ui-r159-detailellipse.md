# 验证记录：机械设计域第 159 轮 — `DETAILVIEW ELLIPSE cx cy rx ry` 椭圆边界局部放大视图（`detailellipse`）

分支：`solidworks/r159-detailellipse`（基于 main `2c0ca09b7`，含第 158 轮全部工作）
范围：`DETAILVIEW` 椭圆边界（`crates/cad-app/src/app_drawing_detail.rs` + 新
`app_drawing_detail_ellipse.rs`、`crates/cad-ui-core` 语法解析 + 新模块、测试、本文档）。
**不改** 依赖/patch/schema/`FORMAT_MINOR`/命令 ID/前端/i18n/插件/assembly/hole/loft/EXTRUDECUT/
sheet_format/sheet_size。`crates/cad-app/src/command_payload.rs` 未改。

所有验证由主控执行；本 lane **未运行** 任何 `cargo test` / `cargo build` / `cargo check` /
`npm test` / `npm run build` / `npx tsc` / 截图命令。下方验证命令全部为 **NOT RUN**。
本 lane 只用 `rustfmt --edition 2021` 对改动的 Rust 文件做了本地格式化（不是
`cargo fmt --all -- --check` 结果；`rustfmt --check` 对改动文件通过）。

## 1. 交付内容

`DETAILVIEW ELLIPSE cx cy rx ry` 新增轴对齐椭圆边界的局部视图；既有 `DETAILVIEW cx cy r`（圆）、
`DETAILVIEW RECT x1 y1 x2 y2`（矩形）、`DETAILVIEW POLY x1 y1 x2 y2 ...`（简单多边形）的语法、
校验码/文案、实体数量/顺序/坐标与诊断消息逐字不变（`detail_poly.rs`/`detail_rect.rs` 的精确文案
回归测试仍由主控验证，本轮未改其断言）。

### 1.1 语法解析（`crates/cad-ui-core/src/session/drawing_arguments/`）

- 新模块 `detail_ellipse_argument.rs`（`mod detail_ellipse_argument;` 注册于
  `drawing_arguments.rs`）：`parse_detail_ellipse_argument(words, text) -> Result<DetailViewInput, String>`。
- `drawtitle_argument.rs::parse_detailview_argument` 在 `POLY` 分支之后、`RECT` 分支之前识别首词
  （`eq_ignore_ascii_case("ELLIPSE")`）并转交新 helper；`POLY`/`RECT`/圆形分支未改。
- 语法：`DETAILVIEW ELLIPSE cx cy rx ry`，`ELLIPSE` 大小写不敏感；`cx,cy` 为模型中心，`rx,ry` 为
  椭圆的 X/Y 半轴（**无旋转**，轴对齐）。
- 拒绝条件（全部在 parser，错误以 `drawing.detail_argument:` 开头）：
  - `ELLIPSE` 后缺参/少参/多参（必须恰好 4 个值）、非数 token、`NaN`/`inf`；
  - `rx <= 0` 或 `ry <= 0`；
  - 消息统一：`drawing.detail_argument: DETAILVIEW ELLIPSE takes four finite model values
    (cx cy rx ry) with rx > 0 and ry > 0; got {text}`。
- `DETAILVIEW 1 2 3`（圆）、`DETAILVIEW RECT …`、`DETAILVIEW POLY …` 的解析与拒绝文案不变；
  `DETAILVIEW 1 2 3 4 5` 仍走圆形分支拒绝。
- `argument_table.rs` 的选择器与 `point_style/argument_command.rs` 的 `"DETAILVIEW"` 分派不变
  （`ELLIPSE` 是 `DETAILVIEW` 的参数关键字，不新增命令 id/选择器）。

### 1.2 payload 结构（`crates/cad-app/src/app_drawing_detail.rs`）

- `DetailViewInput` 新增变体（枚举仍 `Debug, Clone, PartialEq`）：
  ```rust
  pub enum DetailViewInput {
      Circle { center: [f64; 2], radius: f64 },
      Rect { min: [f64; 2], max: [f64; 2] },
      Poly { vertices: Vec<[f64; 2]> },
      Ellipse { center: [f64; 2], rx: f64, ry: f64 },
  }
  ```
  字段空间与 `Circle`/`Rect` 一致（模型 XY，`[f64; 2]`）。
- `CommandPayload::DetailView` 变体名与 `command_payload.rs` 不变；`DetailViewInput` 由
  `lib.rs` 既有 `pub use` 导出。
- 错 payload 文案更新为 `DETAILVIEW takes a DetailViewInput circle, rect, poly or ellipse payload`
  （仅 `drawing.detail_payload` 路径；既有测试未断言旧文案）。
- 其它 `DetailViewInput` 构造点只构造 `Circle`/`Rect`/`Poly`，无 exhaustive match，未改。

### 1.3 命令层校验（`crates/cad-app/src/app_drawing_detail.rs`）

校验顺序：payload → 活动 paper sheet → 形状参数（含 `drawing.detail_center` /
`drawing.detail_ellipse`）→ layout 存在 → 至少一个视口 → 视口数 < 3 → 裁剪非空 →
模型 bounds。所有校验在 `next_transaction_id`/分配 id 之前，失败零写入。

| 条件 | 码 | 备注 |
|---|---|---|
| 活动空间不是 paper layout / layout 不存在 | `drawing.no_sheet` | 与圆/矩形/多边形一致 |
| 无已有视图 | `drawing.no_view` | 与圆/矩形/多边形一致 |
| 已有 3 个视口 | `drawing.detail_limit` | 与圆/矩形/多边形一致（共享三视口上限） |
| 圆形中心/半径 | `drawing.detail_center` / `drawing.detail_radius` | 逐字不变 |
| 矩形坐标/退化 | `drawing.detail_rect` | 逐字不变 |
| 多边形非法 | `drawing.detail_poly` | 逐字不变 |
| 椭圆中心非有限（payload 直达） | `drawing.detail_center` | 文案 `DETAILVIEW needs finite model coordinates` |
| 椭圆半轴非有限 / ≤0 / >10000（payload 直达） | **`drawing.detail_ellipse`** | 文案 `DETAILVIEW ELLIPSE needs positive semi-axes of at most 10000 model units`（上界与圆半径 10000 一致） |
| 裁剪结果为空 | `drawing.detail_empty` | 圆/矩形/多边形原文案不变；椭圆 `the detail ellipse contains no model LINE/POLYLINE geometry` |
| 模型无 bounds | `drawing.empty_model` | 与其它边界一致 |

椭圆不要求落在模型 bounds 内（与矩形/多边形一致）；只要裁剪结果非空即可，整体在模型外 →
`drawing.detail_empty`。非有限半轴/≤0 在 session parser 已拒绝，host 面再校验 payload 直达路径。

### 1.4 裁剪算法（`app_drawing_detail_ellipse.rs::clip_to_ellipse`）

椭圆区域：`((x - cx) / rx)^2 + ((y - cy) / ry)^2 <= 1`（`rx > 0`、`ry > 0`，轴对齐，无旋转）。

对模型线段 `a + t(b - a), t ∈ [0, 1]`：

1. 端点变换到单位圆盘坐标：`u = (x - cx) / rx`、`v = (y - cy) / ry`（仿射映射保持参数 `t` 不变）；
2. 复用既有 ``clip_to_disc``（`app_drawing_detail.rs`，改为 `pub(crate)`，算法/输出不变）在单位圆盘
   `center = (0, 0)`、`radius = 1` 上求解区间：二次方程 `aa t² + bb t + cc = 0`，
   `aa = du² + dv²`、`bb = 2(fu·du + fv·dv)`、`cc = fu² + fv² - 1`；`disc < 0` → 无区间；
   否则取 `t0,t1` 与 `[0,1]` 相交；
3. 容差与圆裁剪完全一致：退化线段 `aa <= 1e-18` 时若点落在圆盘内返回 `(0, 1)`、否则 `None`；
   保留条件 `hi - lo > 1e-9`（`clipped()` 同样检查）；与椭圆相切/仅接触边界且无正长度内部
   区间时不产生副本；边界上的规范化关系 `u² + v² <= 1`（圆盘裁剪的二次式包含边界）。
4. 返回的参数区间直接用于原模型线段：`point_at(a, b, lo)` → `point_at(a, b, hi)`，与原线段方向
   一致，不改变端点顺序。

`clipped()` 与既有圆/矩形/多边形路径共用：只复制 `SpaceId::Model` 的 `LINE` 与 `POLYLINE`
（折线逐段裁剪、每段独立成 `LINE` 副本，不合并/不重连）；`POINT`、`CIRCLE`、`ARC` 等不复制。

### 1.5 边界实体选择：精确 `ELLIPSE`（非近似）

选择**精确 `SemanticGeometry::Ellipse`** 实体（1 个），不采用闭合多段线近似；核对依据（仅代码层，
渲染/截图未验证）：

- 字段（`crates/cad-domain/src/semantic.rs`）：`Ellipse { center, normal, major_axis, ratio, start, sweep }`。
- 构造（`app_drawing_detail_ellipse.rs::ellipse`）：
  - `center = (cx, cy, 0)`、`normal = (0, 0, 1)`；
  - `major_axis = (rx, 0, 0)`、`ratio = ry / rx`、`start = 0.0`、`sweep = TAU`（整圈）；
    minor 方向按 `cross(normal, major_axis)` 为 +Y，半长 `|major_axis| * ratio = ry`，点轨迹
    `(cx + rx cos t, cy + ry sin t)`，对任意 `rx, ry > 0`（含 `ry > rx`）精确成立
    （conic 构建用 `ratio.abs()`，不要求 `ratio <= 1`）；
  - `type_key = "AcDbEllipse"`、`space = SpaceId::Model`、`draw_order = 9000`（写入后统一改为
    `8000 + index`，标记层改为 9600）。
- 宿主/渲染支撑（代码核对）：
  - `crates/cad-representation/src/provider/default/geometry_arms.rs::conic_primitive` 对
    `SemanticGeometry::Ellipse` 生成解析 `DisplayPrimitive::Conic`（`chord_tessellation_params.rs::
    conic_from_geometry`，`full` 由 `sweep = TAU` 判定）；
  - `crates/cad-representation/src/layout/build/build_paper_space_3.rs` 对 `DisplayPrimitive::Conic`
    调用 `clip_conic` 做**精确视口裁剪**（与圆/弧同路径），不是未支持回退；
  - 论文空间视图缩放 `fit_transform` 为**均匀**缩放（`paper_per_model` 同时作用于 X/Y），
    因此 ELLIPSE 经视口变换后仍为精确椭圆（测试断言 `model_to_paper` 对角元相等）；
  - 持久化：`crates/cad-app/src/sql/tables.rs` 已读写 `SemanticGeometry::Ellipse`（含
    `ratio` 等槽），快照编解码不新增 schema/`FORMAT_MINOR`；新增的集成测试
    `an_ellipse_detail_view_survives_save_and_reinstall` 覆盖 snapshot → `install_snapshot` 往返。
- 结论：边界实体 1 个精确 ELLIPSE（`DETAIL_<id>` 层与 `DETAILMARK_<n>` 层各 1 个）；**没有**
  多段线近似，因此不需要 `approx` 标注。渲染/GPU/截图未验证（NOT RUN）。

### 1.6 写出实体（顺序/层/空间/draw_order）

一事务（`apply_drawing_changes_with_blocks_display_layers_and_layouts("detailview", ..)`）、一步撤销。
沿用圆/矩形/多边形路径；椭圆分支：

- `DETAIL_<id>` 图层（`candidate.next_layer_id()`，命名规则不变）：
  - 裁剪副本 `LINE`（`SpaceId::Model`、该层、`draw_order = 8000 + index`，创建顺序在前）；
  - 椭圆边界：1 个 `ELLIPSE`（`SpaceId::Model`、该层、紧随副本 `8000 + index`）；
  - `DETAIL A` 标签：`SpaceId::Paper(layout_id)`、`LayerId(0)`、高 4.0、`draw_order = 8000 + index`
    （紧接边界），位置沿用固定纸面锚点 `(left_max + 14.0, min_y - 8.0)`（A4 = `(164, 52)`），
    不随椭圆变化（与圆/矩形/多边形一致）。
- `DETAILMARK_<n>` 图层（`LayerId(detail_layer.0 + 1)`）：
  - 父视图椭圆标记：同一 `ELLIPSE`（同 center/axes/ratio/TAU），`SpaceId::Model`、该层、
    `draw_order = 9600`（`DETAILMARK_ORDER`）；
  - 父视图 `A` 标签：`SpaceId::Paper(layout_id)`、该层、`draw_order = 9610`，锚点 = 椭圆
    **45° 边界点** `(cx + rx·√½, cy + ry·√½)`（与圆的 45° 圆周点规则一致），经父视口
    `model_to_paper.inverse()` 投影后沿 45° 外移 `2 mm`（`DETAILMARK_LABEL_OFFSET = 2.0`）。
  - 圆/矩形/多边形标记保持原样。
- 局部视口：`Boundary::Ellipse::fit_bounds()` 返回椭圆 AABB `((cx - rx, cy - ry),
  (cx + rx, cy + ry))`，`fit_transform` 将该 AABB 映射到右带；父视口 clip/变换、第二视图
  `detail_band_split`、`layer_overrides`（父视口显示 `DETAIL_` 与 `DETAILMARK_`、局部视口冻结
  标记层；所有已有视口冻结 `DETAIL_<id>`）、跨图纸 `freeze_layers_in_other_layouts` 逐字沿用
  既有路径。
- `outcome.objects` 列出所有新实体 id（副本、边界 ELLIPSE、`DETAIL A`、标记 ELLIPSE、标记 `A`
  标签），顺序同 entities。
- 诊断：`drawing.detail_created` + 消息以 `DETAILVIEW ELLIPSE:` 开头：
  `DETAILVIEW ELLIPSE: added a {DETAIL_<id>} detail view ({detail_rows} rows) from the top model
  projected into the ellipse and a {DETAILMARK_<n>} parent detail marker ({mark_rows} rows:
  boundary ellipse and A label); rotated ellipse boundaries, side-view details and associative
  updates are NOT IMPLEMENTED`。
  圆形/矩形/多边形诊断消息逐字不变。

### 1.7 边界（未实现，保持显式）

- 只支持**轴对齐椭圆**（`rx > 0`、`ry > 0`、有限、≤ 10000）；**无可选旋转**、无倾斜椭圆；
  旋转椭圆保持 `drawing.detail_ellipse`/`drawing.detail_argument` 拒绝（语法不提供旋转参数）。
- 不做关联更新；不从侧视/剖视取局部；仍取顶部模型空间实体（与圆/矩形/多边形一致）。
- 椭圆边界/AABB 不要求落在当前视图/模型 bounds 内；整体在外 → `detail_empty`。
- 不复制模型 `POINT`/`CIRCLE`/`ARC`（同圆/矩形/多边形）。
- session 层（cad-ui-core）在解析时拒绝非数字/少参/多参/`NaN`/`inf`/`rx <= 0`/`ry <= 0`；
  host 层（payload 直达）同样拒绝非有限半轴/≤0/>10000，且中心非有限按 `drawing.detail_center` 拒绝。
- 仅 active paper sheet（`SpaceId::Paper`）可用，边界与圆/矩形/多边形一致。

## 2. 测试（已写，**NOT RUN**）

### 2.1 `crates/cad-app/src/tests/drawing/detail_ellipse.rs`（注册于 `tests/drawing/mod.rs`）

夹具（100x60 模型）：椭圆中心 `(50, 30)`、`rx = 30`、`ry = 20`；模型含水平穿越线
`(0,30)-(100,30)`、竖直穿越线 `(50,0)-(50,60)`、完全内置段 `(45,28)-(55,32)`、完全外置段
`(0,0)-(5,5)`、过中心斜线 `(0,5)-(100,55)`（`y = x/2 + 5`）、折线
`(40,30)→(60,30)→(60,45)→(75,45)`、内部 `POINT (50,30)`、`CIRCLE`（圆心 `(50,30)`、半径 8）。

1. `ellipse_detail_clips_the_top_geometry_to_the_ellipse`：
   - 7 条裁剪副本：水平线 → `(20,30)-(80,30)`；竖直线 → `(50,10)-(50,50)`；
     内置段原样保留；外置段丢弃；斜线 → `(26,18)-(74,42)`（解
     `(x−50)²/900 + (x/2−25)²/400 = 1` 得 `(x−50)² = 576`）；折线：两段完整保留
     `(40,30)-(60,30)`、`(60,30)-(60,45)`，第三段裁到
     `(60,45)-(50+30·√(1−(15/20)²),45) = (60,45)-(69.84313…,45)`；
   - 所有裁剪点满足 `u² + v² <= 1 + 1e-6`；内部 `POINT` 与 `CIRCLE` 不复制；
   - 边界 1 个 `ELLIPSE`：center `(50,30,0)`、normal `(0,0,1)`、major_axis `(30,0,0)`、
     ratio `20/30`、start `0`、sweep `TAU`、`SpaceId::Model`、`draw_order 8007`；
   - `DETAIL A` 标签 `(164,52)`、`LayerId(0)`、`Paper(layout_id)`、`draw_order 8008`；
   - 局部视口 clip `(160,60)-(277,190)`、layer override 同圆；椭圆 AABB `(20,10)-(80,50)` 经
     局部视口均匀缩放 `min(117/60, 130/40)·0.9 = 1.755` 映射到 `(165.85,89.9)` /
     `(271.15,160.1)`，`model_to_paper` 对角元相等；
   - `outcome.objects` 11 项（7 副本 + 边界 + `DETAIL A` + 标记椭圆 + 标记 `A`）；revision +1；
   - 诊断 `drawing.detail_created` 精确消息（9 rows / 2 rows、`DETAILVIEW ELLIPSE:` 开头）；
   - 一步 undo 移除全部（含两图层）回到单视口、实体数 −11。
2. `ellipse_detail_marks_the_parent_view_with_the_ellipse_and_an_a_label`：
   `DETAILMARK_<n>` 上 2 行（1 个 ELLIPSE + `A` 标签）；标记 ELLIPSE center/axes/ratio/TAU、
   `draw_order 9600`；`A` 标签文字 `A`、`Paper(layout_id)`、该层、`draw_order 9610`；位置 = 椭圆
   45° 边界点 `(50 + 30/√2, 30 + 20/√2)` 经父视口 `(model − (50,30))·1.08 + (90,125)` 投影后
   沿 45° 外移 2 mm → `(114.32447327281724, 141.68772003600253)`（容差 1e-6）；父视口不冻结
   标记层、局部视口冻结；undo 移除标记层。
3. `ellipse_detail_after_a_side_view_takes_the_right_bottom_band`：`DRAWVIEW FRONT` 后椭圆局部视图
   为第 3 视口，第 2 视口 clip `y >= 128`、局部视口 clip `y <= 120`；layer override 同圆/矩形/多边形。
4. `ellipse_detail_refuses_invalid_axes_and_empty_areas_without_writing`：`rx=0`、`ry=0`、负 `rx`/
   `ry`、`rx=NaN`、`ry=inf`、`rx=10000.5` → `drawing.detail_ellipse`；中心 `NaN`/`inf` →
   `drawing.detail_center`；均 revision/实体/图层/视口零变化。整体在外椭圆 `(500,500,5,5)` →
   `drawing.detail_empty` + 文案 `the detail ellipse contains no model LINE/POLYLINE geometry`，
   零写入且不生成 `DETAIL_` 层。
5. `ellipse_detail_requires_an_active_paper_sheet`：无图纸 → `drawing.no_sheet`。
6. `ellipse_detail_takes_a_view_slot_and_keeps_the_shared_three_view_limit`：椭圆作第 2 视口、
   矩形作第 3 视口后，第 4 个圆形局部视图 → `drawing.detail_limit`；两次 undo 回到单视口并移除
   两组 `DETAIL_`/`DETAILMARK_` 图层。

### 2.2 `crates/cad-app/tests/drawing_detail_view.rs`（新增 1 个集成用例）

- 既有 `a_detail_view_survives_save_and_reinstall`（圆形）未改。
- 新增 `an_ellipse_detail_view_survives_save_and_reinstall`：对同一 100x60 线框模型执行
  `DETAILVIEW ELLIPSE 50 30 30 20` → `snapshot_document()` → 新 `HostController::install_snapshot`，
  断言局部视口数 2、`DETAIL_` 层持久化 1 个精确 ELLIPSE（center `(50,30,0)`、normal `(0,0,1)`、
  major_axis `(30,0,0)`、ratio `20/30`、start 0、sweep `TAU`）、所有裁剪副本端点满足
  `u² + v² <= 1 + 1e-6`、`DETAIL A` 文本、`DETAILMARK_` 层 2 行（边界椭圆 + `A` 标签）且标记
  override 持久化（父视口显示、局部视口冻结）。

### 2.3 `crates/cad-ui-core/src/session/tests/tests_commands/detail_ellipse_arguments.rs`
（注册于 `tests_commands.rs`）

- `DETAILVIEW ELLIPSE 50 30 30 20` → `DetailViewInput::Ellipse { center: [50,30], rx: 30, ry: 20 }`；
  小写 `ellipse` 且 `rx == ry`（圆写成椭圆语法）解析成功；圆 `10 10 20`、矩形
  `RECT 10 10 60 40`、多边形 `POLY 0 0 10 0 10 10` 回归不变。
- `ELLIPSE` 无参、1/2/3 个值、5 个值、多余 token、非数、`NaN`、`inf`、`rx=0`、`ry=0`、负 `rx`、
  负 `ry` → 拒绝，`drawing.detail_argument:` 前缀 + 文案含 `rx > 0 and ry > 0` + `got {text}`。
- 空会话分派：合法椭圆参数落到 `drawing.no_sheet`/`drawing.no_view` 门；零半轴仍在 parser 拒绝；
  `normalize_command("DETAILVIEW") == Some(CommandId::DetailView)`（命令 id 未变）。

### 2.4 旧断言同步

- `detail_poly.rs` 的 `circle_and_rect_details_keep_their_messages_and_share_the_three_view_limit`
  精确断言圆/矩形旧消息——本轮未改其消息格式，无需同步。
- `detail_rect.rs`/`detail.rs`/`sheet_view_region.rs` 断言的实体/视口/标签位置——椭圆分支只新增
  枚举臂，旧路径逐字保留，无需同步。
- 本轮未发现需放宽或改写的旧断言；若主控全量运行发现差异，按新行为同步而不放宽。

## 3. 未改动声明

- 无新命令 id/选择器；`command_table`/`argument_table`/`command_payload.rs` 未改。
- 无 schema 变更、无 `FORMAT_MINOR` 变更；`SemanticGeometry::Ellipse` 的持久化沿用既有编解码。
- 无新 i18n 键、无前端/TSX/TS 改动（`DETAILVIEW` 在命令行由 `DETAILVIEW` 文本触发，`ELLIPSE`
  是其参数关键字，不新增 UI 入口文案）；`argument_command.rs` 的 `"DETAILVIEW"` 分派未改。
- 未改 `plugins/ai-agent`、i18n catalog、`docs/compatibility.md`、参数/约束/assembly/hole/loft/
  EXTRUDECUT/sheet_format/sheet_size。

## 4. 主控验证命令（**全部 NOT RUN**）

```text
cargo test -p cad-app --lib detail_ellipse --locked                                   NOT RUN
cargo test -p cad-app --lib drawing::detail_ellipse --locked                          NOT RUN
cargo test -p cad-app --lib drawing --locked                                          NOT RUN
cargo test -p cad-app --lib detail --locked                                           NOT RUN
cargo test -p cad-app --lib detail_rect --locked                                      NOT RUN
cargo test -p cad-app --lib detail_poly --locked                                      NOT RUN
cargo test -p cad-app --test drawing_detail_view --locked                             NOT RUN
cargo test -p cad-ui-core --lib detail --locked                                       NOT RUN
cargo test -p cad-ui-core --lib detail_ellipse_arguments --locked                     NOT RUN
cargo test -p cad-ui-core --lib detail_arguments --locked                             NOT RUN
cargo test -p cad-ui-core --lib detail_poly_arguments --locked                        NOT RUN
cargo check -p cad-app -p cad-ui-core --all-targets --locked                          NOT RUN
cargo clippy -p cad-domain -p cad-db -p cad-store-zip -p cad-app -p cad-ui-core -p cad-host -p cad-constraint -p cad-connector-acadrust --all-targets --locked -- -D warnings  NOT RUN
cargo fmt --all -- --check                                                            NOT RUN
python3 scripts/check-file-size.py                                                    NOT RUN
python3 scripts/check-file-naming.py                                                  NOT RUN
python3 scripts/check-command-docs.py                                                 NOT RUN
python3 scripts/check-i18n.py                                                         NOT RUN
```

未运行：全部命令（本 lane 禁止运行构建/测试/截图）；未改前端，未运行 `npm test` /
`npm run build` / `npx tsc`；未运行任何截图或 GPU 呈现。
已额外注意事项：只有 `rustfmt --edition 2021 --check` 在本地改动文件上通过（非仓库门禁结论）。

## 5. 文件清单

- `crates/cad-app/src/app_drawing_detail.rs`（`DetailViewInput::Ellipse`、`DetailShape::Ellipse`、
  `Boundary::Ellipse` 与 clip/fit_bounds 臂、椭圆实体写出/标记/诊断；`clip_to_disc` 提升为
  `pub(crate)`；圆/矩形/多边形路径逐字保留；912 行 ≤1000）
- `crates/cad-app/src/app_drawing_detail_ellipse.rs`（新：`clip_to_ellipse`、`ellipse_bounds`、
  `ellipse` 边界实体构造；85 行）
- `crates/cad-app/src/lib.rs`（`mod app_drawing_detail_ellipse;`）
- `crates/cad-app/src/tests/drawing/detail_ellipse.rs`（新；638 行）
- `crates/cad-app/src/tests/drawing/mod.rs`（注册 `detail_ellipse`）
- `crates/cad-app/tests/drawing_detail_view.rs`（新增椭圆保存/重开集成测试）
- `crates/cad-ui-core/src/session/drawing_arguments.rs`（`mod detail_ellipse_argument;`）
- `crates/cad-ui-core/src/session/drawing_arguments/detail_ellipse_argument.rs`（新；35 行）
- `crates/cad-ui-core/src/session/drawing_arguments/drawtitle_argument.rs`（ELLIPSE 分支与文档注释）
- `crates/cad-ui-core/src/session/tests/tests_commands.rs`（注册 `detail_ellipse_arguments`）
- `crates/cad-ui-core/src/session/tests/tests_commands/detail_ellipse_arguments.rs`（新；120 行）
- `docs/validation-mechanical-ui-r159-detailellipse.md`（本文档）

未改：`crates/cad-app/src/command_payload.rs`、`crates/cad-app/src/command_id/ids.rs`、
`crates/cad-ui-core/src/session/commands/*`、`argument_table.rs`、前端 `apps/desktop-ui`、
i18n catalog、`docs/compatibility.md`、`plugins/*`、hole/assembly/loft/sheet_format/sheet_size。
