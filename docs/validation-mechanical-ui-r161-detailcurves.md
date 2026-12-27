# 验证记录：机械设计域第 161 轮 — `DETAILVIEW` 复制被裁剪的 CIRCLE/ARC（线段近似）与边界内 POINT（`detailcurves`）

分支：`solidworks/r161-detailcurves`（基于 main `6e20ab53d`，含第 160 轮全部工作）
范围：`crates/cad-app/src/app_drawing_detail.rs`（dispatch/边界点包含/诊断）、新
`crates/cad-app/src/app_drawing_detail_curves.rs`（采样与点/线副本收集）、
`crates/cad-app/src/app_drawing_detail_ellipse.rs`（`ellipse_contains_point`）、
`crates/cad-app/src/app_drawing_detail_poly.rs`（`point_in_or_on_polygon`）、
`crates/cad-app/src/lib.rs`（`mod app_drawing_detail_curves;`）、测试与本文档。
**不改** 依赖/patch/schema/`FORMAT_MINOR`/命令 ID/`command_payload.rs`/`cad-ui-core` 语法/
前端/i18n/插件/assembly/hole/loft/EXTRUDECUT/sheet_format/frame。

所有验证由主控执行；本 lane **未运行** 任何 `cargo test` / `cargo build` / `cargo check` /
`npm test` / `npm run build` / `npx tsc` / 截图命令。下方验证命令全部为 **NOT RUN**。
本 lane 只用 `rustfmt --edition 2021` 对改动的 Rust 文件做了本地格式化（不是
`cargo fmt --all -- --check` 结果）。

## 1. 交付内容

`DETAILVIEW`（圆/矩形/多边形/椭圆四类边界）现在：
- 除既有的 `LINE` / `POLYLINE` 逐段裁剪外，也复制模型 `CIRCLE`、`ARC`：采样为折线弦段，
  逐段用该边界的 `Boundary::clip_segment` 裁剪，内部线段写成 `DETAIL_<id>` 图层上的普通
  `LINE` 实体（**近似**，诊断 `drawing.detail_approx` 显式标注）。
- 复制边界内或边界上的 `POINT`：写成 `DETAIL_<id>` 图层上的 `AcDbPoint`（`SemanticGeometry::Point`，
  `SpaceId::Model`，`z = 0`）。
- 原有 LINE/POLYLINE 裁剪、边界实体、`DETAIL A` 标签、父标记、视口 fit/布局、
  `layer_overrides`、一步事务/一步 undo、保存/重开行为不变。

### 1.1 采样规则（`app_drawing_detail_curves.rs`）

- 角度约定与项目既有 loft/sweep 弧采样一致：角度为弧度，点为
  `center + r * (cos angle, sin angle)`；`Arc.sweep` 有符号，正值为逆时针。曲线按模型 XY 处理：
  取 `center.(x, y)` 与标量 `radius`，不投影/旋转 `normal` 与 `z`。
- **CIRCLE**：`CIRCLE_SEGMENTS = 64` 段/整圆。采样点 `k = 0..64` 位于角
  `2π k / 64`，弦为 `(point[k], point[(k + 1) % 64])`；最后一段显式闭合回第 0 点（不依赖
  `cos 2π` 的浮点值）。完全在边界内 → 64 条线段副本；部分在内 → 仅内部/被裁剪的弦段；
  完全在外 → 0 条，且不计入 approx 曲线数。
- **ARC**：`start` 为起始角，`sweep` 为有符号扫角。
  - `|sweep| >= 2π - 1e-9`（整圈或更多）：按 `start + 2π k / 64` 采样 64 点并闭合为 64 条弦
    （与方向/多圈无关，统一为一个整圆折线）；
  - 否则段数 `count = ceil(|sweep| / 2π * 64)`，钳制到 `2..=256`；点
    `k = 0..=count` 位于角 `start + sweep * k / count`；输出 `count` 条相邻点弦段。
  - 例：`sweep = π/2` → 16 段；`sweep = 0.01` → 2 段（最少 2 段）。
  - 非正/非有限 `radius`、非有限 `center.(x,y)`、非有限 `start`/`sweep`、`|sweep| <= 1e-9`
    的 ARC 被跳过（不产生副本，也不计入近似计数）。
- **裁剪**：每条采样弦调用 `boundary.clip_segment(a, b)`（复用既有圆/矩形/多边形/旋转椭圆
  裁剪）；区间 `hi - lo > 1e-9` 才保留，点由 `point_at(a, b, t)` 求值（与 LINE/POLYLINE 相同）。
- **曲线近似计数**：只有某条 CIRCLE/ARC 至少产生一条线段副本时 `copies.curves += 1`；
  `detail_approx` 的 `N` 是这类曲线的条数（不是线段条数）。

### 1.2 POINT 点包含判定（`Boundary::contains_point`）

模型 `SemanticGeometry::Point(position)` 取 `(x, y)`；非有限坐标不复制。判定（**边界上算内**）：

| 边界 | 判定 | 容差 |
|---|---|---|
| Circle | `hypot(p.x - cx, p.y - cy) <= r + 1e-9` | 1e-9 模型单位 |
| Rect | `min.x - 1e-9 <= x <= max.x + 1e-9` 且 `min.y - 1e-9 <= y <= max.y + 1e-9` | 1e-9 模型单位 |
| Ellipse | 与 `clip_to_ellipse` 相同的逆旋转 + `1/rx,1/ry` 缩放得到 `(u, v)`；`u² + v² <= 1 + 1e-9` | 单位圆盘隐式值 1e-9（含旋转角） |
| Poly | `point_in_or_on_polygon(p, vertices)`：`point_strictly_inside`（既有射线法严格内部）或任一边 `point_on_segment`（既有叉积容差 `1e-12 * scale` + 包围盒 `±1e-9`） | 与既有 poly 裁剪/校验一致 |

复制的 POINT：`type_key = "AcDbPoint"`、`geometry = SemanticGeometry::Point((x, y, 0))`、
`space = SpaceId::Model`、`layer = DETAIL_<id>`，`draw_order` 由统一规则赋予（见 1.4）。
POINT 不产生近似诊断。

### 1.3 诊断与错误文案

- `drawing.detail_created` 仍为 `outcome.diagnostics[0]`，文案格式不变（圆/矩形/多边形/椭圆
  四个既有消息逐字保留）；`detail_rows`（`N rows`）现在按实际 detail 实体数计算，POINT 副本会
  增加行数。
- 当 `copies.curves > 0` 时追加第二条诊断：
  - code：`drawing.detail_approx`
  - message（英文，面向用户，无内部实现名）：
    `DETAILVIEW: copied N CIRCLE/ARC curve(s) as clipped line-segment approximations`
    （`N` 为至少产生一条线段副本的 CIRCLE/ARC 条数）
- 仅 LINE/POLYLINE/POINT 的明细（无 CIRCLE/ARC 副本）只有 `drawing.detail_created`，不追加
  approx 诊断。
- `drawing.detail_empty` 的错误文案扩展为：
  `the detail {kind} contains no model LINE/POLYLINE/CIRCLE/ARC/POINT geometry`
  （code 与触发条件不变：本次没有任何线段副本且没有任何 POINT 副本）。

### 1.4 draw_order 规则

`detail_view` 中 detail 实体的写入顺序不变，仍由末端统一赋值 `8000 + index`：

1. 裁剪后的 LINE 副本（来自 LINE/POLYLINE/CIRCLE/ARC，按模型实体顺序、每条几何的裁剪段顺序）；
2. 复制的 POINT 实体（按模型实体顺序）；
3. 边界实体（CIRCLE/ELLIPSE 1 个；RECT 4 条 LINE；POLY 每边 1 条 LINE）；
4. 纸面 `DETAIL A` 标签；
5. 之后追加的父标记实体仍固定为 `DETAILMARK_ORDER = 9600`（RECT/POLY 每条边 `9600 + index`）
   与 `DETAILMARK_LABEL_ORDER = 9610`，不受 detail 行数影响。

因此新增曲线/点副本会改变其后的 detail 行 `draw_order`（例如边界、标签），但不会改变父标记
的 9600/9610；无 CIRCLE/ARC/POINT 的既有模型输出与旧值逐位一致。

### 1.5 不变项

- 只采集模型空间顶层实体（`entity.space == SpaceId::Model`）；副本全部写入 `DETAIL_<id>` 图层。
- 边界实体（CIRCLE/ELLIPSE/4 LINE/n LINE）、父标记、`DETAIL A` 固定纸面锚点、视口 fit/分带、
  `layer_overrides`/跨图纸冻结、一步事务、一步 undo、`outcome.objects`、保存/重开路径均未改。
- 无新 schema 字段 / 无 `FORMAT_MINOR` 变化 / 无命令 ID 或 payload 变化 / 无前端/i18n 变化；
  曲线副本是既有 `AcDbLine`，POINT 副本是既有 `AcDbPoint`。
- `crates/cad-app/src/lib.rs` 仅新增 `mod app_drawing_detail_curves;`。

## 2. 文件与行数

- `crates/cad-app/src/app_drawing_detail.rs`：952 → 973 行（≤1000）。模块文档更新；
  `Boundary`/`clip_segment` 改 `pub(crate)`；新增 `Boundary::contains_point`；删除旧 `clipped`
  （逻辑移入新文件）；`detail_view` 改用 `Copies`、写入 POINT、追加 `drawing.detail_approx` 诊断、
  扩展 `detail_empty` 文案。
- `crates/cad-app/src/app_drawing_detail_curves.rs`（新，197 行）：`CIRCLE_SEGMENTS`、
  `Copies { segments, points, curves }`、`add`/`is_empty`、`circle_segments`、`arc_segments`、
  `point_entity`。
- `crates/cad-app/src/app_drawing_detail_ellipse.rs`：127 → 145 行，新增
  `ellipse_contains_point`。
- `crates/cad-app/src/app_drawing_detail_poly.rs`：281 → 290 行，新增
  `point_in_or_on_polygon`。
- `crates/cad-app/src/lib.rs`：+1 行模块注册。
- `crates/cad-app/src/tests/drawing/detail_curves.rs`（新，663 行）。
- `crates/cad-app/src/tests/drawing/mod.rs`：注册 `mod detail_curves;`。
- `crates/cad-app/src/tests/drawing/detail_ellipse.rs`、`detail_rect.rs`、`detail_poly.rs`：
  旧断言按新事实同步（见 2.3）。
- `crates/cad-app/tests/drawing_detail_view.rs`：新增加曲线/点 detail 的保存/重开用例。
- `docs/validation-mechanical-ui-r161-detailcurves.md`（本文档）。

### 2.1 新测试 `detail_curves.rs`（6 项）

夹具 `curves_app`（边界 = 圆 `(0,0) r=8`）：
- LINE `(-10,0)-(10,0)`；CIRCLE `(0,0) r=5`（完全在内）；CIRCLE `(6,0) r=4`（部分相交）；
  ARC `(4,0) r=6 start=0 sweep=π/2`（部分在内）；ARC `(20,0) r=5 start=0 sweep=π/2`（完全在外）；
  POINT `(0,0)`（内）、`(8,0)`（边界上）、`(9,0)`（外）。

1. `circle_detail_clips_circles_and_arcs_and_copies_inside_or_boundary_points`：
   - 线段副本数 = 64（r=5 整圆）+ 38（r=4 圆被 r=8 圆盘截取：37 个采样点在内 → 36 条整段 +
     2 条跨边界裁剪段）+ 3（r=6 弧 16 段中 k=14..=16 在内 → 2 整段 + 1 裁剪段）+ 1（LINE）
     = 106；所有端点 `x² + y² <= 64 + 1e-6`；LINE 仍裁为 `(-8,0)-(8,0)`；
   - r=5 整圆 64 条弦：弦长 `2·5·sin(π/64)`、相邻采样角间隔精确 `2π/64`（闭合整圈）；
     部分 r=4 圆 38 条弦；弧 3 条弦；`(10,0)` 采样点被丢弃（无副本端点在该点）；
   - POINT：仅 `(0,0)` 与 `(8,0)` 复制（`AcDbPoint`、Model、`z=0`），`(9,0)` 不复制；
   - detail 图层上唯一的 `CIRCLE` 实体是边界圆 `(0,0,8)`（模型圆副本是 LINE，不是 CIRCLE）；
   - `draw_order`：106 条线段 `8000..8105`、2 个 POINT `8106/8107`、边界圆 `8108`、
     `DETAIL A` `8109`；父标记 2 行（圆 `9600` + A `9610`）；
   - 诊断：`[0] = drawing.detail_created` 含 `(110 rows)` 与
     `(2 rows: boundary circle and A label)`；`[1] = drawing.detail_approx` 消息精确为
     `DETAILVIEW: copied 3 CIRCLE/ARC curve(s) as clipped line-segment approximations`；
   - `outcome.objects.len() == 112`；revision +1；undo 一步回到 1 个视口、实体数复原。
2. `point_only_detail_succeeds_without_the_approx_diagnostic`：
   模型只有 POINT `(2,3)`，边界圆 `(0,0) r=5`：detail 成功（旧行为会报 `detail_empty`）；
   detail 图层 1 POINT + 1 边界 CIRCLE；诊断仅 1 条 `drawing.detail_created`（无 approx）；
   `outcome.objects.len() == 5`（POINT + 边界圆 + `DETAIL A` + 标记圆 + 标记 A）。
3. `rect_boundary_clips_a_circle_and_copies_points_inside_or_on_the_rectangle`：
   边界 `(-8,-8)-(8,8)`；CIRCLE `(0,0) r=10` 被矩形裁剪（副本 > 0）；所有线段端点满足矩形范围
   （±1e-6）；POINT `(0,0)` 与边界点 `(8,0)` 复制，`(20,20)` 不复制；有 1 条 approx 诊断。
4. `rotated_ellipse_boundary_clips_a_circle_and_copies_points_inside_or_on_it`：
   边界 `ELLIPSE 0 0 10 5 45`；CIRCLE `(0,0) r=6` 被裁剪为非空 LINE 副本，所有端点满足
   `u²+v² <= 1 + 1e-6`（`u=(x cos45 + y sin45)/10`、`v=(-x sin45 + y cos45)/5`）；
   POINT `(1,1)` 与边界参数点 `R(45°)·(10,0)` 复制，`(-4,4)` 不复制；有 1 条 approx 诊断。
5. `concave_polygon_boundary_clips_a_circle_and_copies_points_inside_or_on_edges`：
   U 形凹多边形（8 边）；CIRCLE `(20,35) r=8` 被裁剪（LINE 总数 > 8），所有端点满足
   `point_in_or_on_polygon`；POINT `(17,35)`（严格内部）与 `(25,35)`（内凹边边界上）复制，
   缺口内 `(40,35)` 不复制；有 1 条 approx 诊断。
6. `line_and_polyline_detail_keeps_the_output_and_adds_no_approx_diagnostic`：
   仅 LINE + POLYLINE 的模型：副本 3 条（1 line + 2 polyline 段），行为与旧一致；诊断仅
   `drawing.detail_created`（无 approx）；边界 CIRCLE `draw_order 8003`、`DETAIL A 8004`。

### 2.2 集成测试 `crates/cad-app/tests/drawing_detail_view.rs`

新增 `a_detail_view_copies_clipped_curves_and_points_across_save_and_reinstall`：
模型 LINE `(20,30)-(80,30)` + CIRCLE `(50,30) r=10` + POINT `(50,30)`；
`DETAILVIEW` 圆边界 `(50,30) r=15` → `snapshot_document()` → 新 `HostController::install_snapshot`；
断言重开后：2 个视口；`DETAIL_` 图层 65 条 LINE（64 条 r=10 圆弦 + 裁剪到 `(35,30)-(65,30)`
的模型线）、1 个 POINT `(50,30)`、1 个边界 CIRCLE、`DETAIL A` 文本存在；所有线段端点距
`(50,30)` ≤ 15 + 1e-6。既有圆/椭圆/旋转椭圆保存用例未改（模型仅 LINE）。

### 2.3 旧断言同步清单（grep 核对）

- `detail_ellipse.rs`（模型含 POINT `(50,30)` 与完全在内的 CIRCLE `(50,30) r=8`）：
  旧“点和圆不复制”断言改为新事实：LINE 副本 7 → 71；`Point` 断言由“不存在”改为“存在
  `(50,30)`”（CIRCLE 仍不存在：模型圆复制为 LINE）；detail 层行数 8 → 74；边界 ELLIPSE
  `draw_order` 8007 → 8072（71 线段 + 1 点之后）；`DETAIL A` 8008 → 8073；
  `outcome.objects` 11 → 76；`detail_created` 消息 `(9 rows)` → `(74 rows)`；新增
  `detail_approx` 诊断断言（1 条曲线）；undo 实体差 11 → 76；空区域文案断言同步为扩展后的
  `...LINE/POLYLINE/CIRCLE/ARC/POINT geometry`；夹具注释同步。
- `detail_rect.rs`（模型含 POINT `(40,25)` 在矩形内）：旧“点不复制”改为复制断言
  `[(40,25)]`；4 条边界 `draw_order` 起点 `8000 + 7` → `8000 + 8`；`DETAIL A`
  `8000 + 11` → `8000 + 12`；`outcome.objects` 17 → 18；undo 差 17 → 18；夹具注释同步。
  其它 rect 用例（marker / side view / 拒绝 / 共存动态计数）未改。
- `detail_poly.rs`（模型含 POINT `(40,25)` 在三角形内）：旧“点不复制”改为复制断言
  `[(40,25)]`；3 条边界 `draw_order` 起点 `8000 + 7` → `8000 + 8`；`DETAIL A`
  `8000 + 10` → `8000 + 11`；`outcome.objects` 15 → 16；undo 差 15 → 16；夹具注释同步。
  凹多边形用例（模型仅 1 条 LINE，无点/曲线）计数 20/11/9 不变；动态行数用例不变。
- `detail.rs`、`detail_ellipse_rotated.rs`：夹具只有 LINE/POLYLINE，无计数/文案变化，未改。
- 其它引用 `DETAILVIEW` 的测试（`multisheet.rs`、`sheet_view_region.rs`）：夹具无
  CIRCLE/ARC/POINT，且不检查 detail 层行数/诊断，未改。
- 旧 `detail_empty` 文案断言仅 `detail_ellipse.rs` 一处包含 `LINE/POLYLINE geometry`，已同步；
  其它空区域用例只断 `drawing.detail_empty` code，不受影响。

## 3. 边界与未验证声明

- 曲线复制是**折线近似**：每段是弦，端点由边界裁剪得到；与精确圆/弧相比存在弦高误差
  `r(1 - cos(π/64))`（整圆）；弧按 `ceil(|sweep|/2π·64)` 段采样，最少 2 段、最多 256 段。
- 曲线按模型 XY 平面处理（`center.(x,y)`、`radius`、`start/sweep`）；不投影非 +Z `normal`
  的三维曲线，不保留 `z`（副本 `z=0`）；与现有 LINE/POLYLINE 的顶视扁平化一致。
- 圆弧 `|sweep| >= 2π - 1e-9` 统一近似为 64 弦整圆（方向/多圈不再区分）；退化 ARC（半径 ≤0
  或非有限、角度非有限、`|sweep| <= 1e-9`）被跳过；非有限 POINT 坐标被跳过。
- POINT 在边界上算内（各边界容差见 1.2）；拓扑边界与裁剪容差不完全同一量纲（椭圆用单位圆盘
  隐式值 1e-9，圆/矩形用模型单位 1e-9，多边形复用既有 1e-9/叉积容差）。
- 副本实体类型是 `AcDbLine`/`AcDbPoint`，不生成 `CIRCLE`/`ARC` 实体；不做关联更新；
  仅复制模型空间顶层实体；`DETAIL A`/视口/父标记不变。
- 无 schema/`FORMAT_MINOR`/命令 ID/选择器/前端/i18n/插件变更。
- **真实渲染/GPU/截图/宿主交互未验证（NOT RUN）**；测试层只覆盖命令层实体、诊断、draw_order、
  视口、undo 与 `snapshot_document`/`install_snapshot` 往返，不涉及 `.ymodel` schema 变化。

## 4. 主控验证命令（**全部 NOT RUN**）

```text
cargo test -p cad-app --lib detail_curves --locked                                       NOT RUN
cargo test -p cad-app --lib drawing::detail_curves --locked                              NOT RUN
cargo test -p cad-app --lib drawing --locked                                             NOT RUN
cargo test -p cad-app --lib detail --locked                                              NOT RUN
cargo test -p cad-app --test drawing_detail_view --locked                                NOT RUN
cargo check -p cad-app --all-targets --locked                                            NOT RUN
cargo clippy -p cad-domain -p cad-db -p cad-store-zip -p cad-app -p cad-ui-core -p cad-host -p cad-constraint -p cad-connector-acadrust --all-targets --locked -- -D warnings  NOT RUN
cargo fmt --all -- --check                                                               NOT RUN
python3 scripts/check-file-size.py                                                       NOT RUN
python3 scripts/check-file-naming.py                                                     NOT RUN
python3 scripts/check-command-docs.py                                                    NOT RUN
python3 scripts/check-i18n.py                                                            NOT RUN
```

未运行：全部命令（本 lane 禁止运行构建/测试/截图）；未改前端，未运行 `npm test` /
`npm run build` / `npx tsc`；未运行任何截图或 GPU 呈现。
已额外注意事项：`rustfmt --edition 2021` 在改动 Rust 文件上本地格式化通过（非仓库门禁结论）。

## 5. 风险点

- 测试数量断言（38/3/64 条弦、106/110 行、draw_order 数值）由采样公式与裁剪规则解析推导并已用
  独立数值脚本复核；若主控实际运行发现 `clip_to_disc`/`polygon` 容差或实体迭代顺序与假设不符，
  需按实际结果同步（不放宽断言）。
- 诊断消息 `drawing.detail_approx` 为新增第二条诊断；未 grep 到其它测试断言 `diagnostics.len()==1`
  或消息 `detail_empty` 全句（除已同步的 `detail_ellipse.rs`）；若主控全量测试暴露其它位置，
  按新事实同步。
- `detail_created` 消息未改文案，但 `N rows` 因 POINT 副本增加（ellipse 夹具 9 → 74、
  rect 12 → 13、poly 11 → 12）；使用动态计数的测试不受影响，使用固定数字的已同步。
- `detail_curves.rs` 模型夹具含 `Arc`/`Circle` 的 `normal=(0,0,1)`；非 +Z 法向曲线未做投影特判；
  合成测试通过不代表真实图形导入数据上的投影行为已验证。
