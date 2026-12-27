# 验证记录：机械设计域第 175 轮 — `DRAWVIEW` 精确投影复制 CIRCLE/ARC（lane `drawviewcurves`）

分支：`solidworks/r175-drawviewcurves`（工作树
`/home/zenglanmu/sources/rust/yacr-worktrees/r175-drawviewcurves`，基于 main `55cc4173c`，
含第 174 轮全部工作）。

**本 lane 的 `cargo test`、`cargo check`、`cargo build`、`cargo clippy`、`cargo fmt --all -- --check`、
`npm test`、`npm run build`、门禁脚本与截图全部 NOT RUN**：所有编译/测试/门禁结论 **NOT VERIFIED**，
由主控统一运行。仅对改动过的 Rust 文件单独执行过 `rustfmt --edition 2021`（纯格式化，非验证）。
无 schema/minor、无新命令 ID、无新诊断码、无 i18n/前端/插件改动。

## 1. 本 lane 文件

| 文件 | 内容 |
|---|---|
| `crates/cad-app/src/app_drawing_view_curves.rs`（新增，313 行） | 纯函数投影模块：`project_geometry(geometry, rotation) -> CadResult<Option<SemanticGeometry>>`（LINE/POLYLINE/POINT 沿用 `transform_geometry` + `flatten` + 零长 LINE 跳过；CIRCLE/ARC 走精确投影）；`copy_type_key`（输出类别变化时给 `AcDbLine`/`AcDbEllipse`，否则保留源 key）；CIRCLE/ARC 投影内部实现（2×2 对称特征分解 = 投影帧 SVD、退化线段、弧参数区间极值、反射符号处理） |
| `crates/cad-app/src/app_drawing_view.rs`（872 → 893 行） | `copyable` 纳入 `Circle`/`Arc` 并更新注释；`flatten` 增加 Ellipse 分支（center/major_axis 的 z 清 0）；`bounds_of` 增加 Ellipse 的精确 AABB（paper 平面，`half_x = hypot(major.x, ratio·major.y)`、`half_y = hypot(major.y, ratio·major.x)`）；方向视图与 `STANDARD` 两个循环改为 `project_geometry` + `copy_type_key`（不再直接调 `transform_geometry`/行内零长判断）；其余图层/viewport/override/undo/诊断文案不变 |
| `crates/cad-app/src/lib.rs`（+1 行） | 注册 `mod app_drawing_view_curves;` |
| `crates/cad-app/src/tests/drawing/view_curves.rs`（新增，724 行） | 10 个 `#[test]`（见 §6） |
| `crates/cad-app/src/tests/drawing/view_curves_helpers.rs`（新增，385 行） | 测试夹具与几何断言 helper：`sheet_app`/`run`/`drawview`/`layer_entities`/`assert_segment`、`curve_point`（按域约定求 CIRCLE/ARC/ELLIPSE 参数点）、`assert_arc_matches_projection`（源弧参数 0/¼/½/¾/1 与副本参数同一比例投影一致）、`assert_circle_set_matches_projection`、`assert_ellipse`、`assert_view_centered` |
| `crates/cad-app/src/tests/drawing/mod.rs`（604 → 608 行） | 注册 `mod view_curves;`、`mod view_curves_helpers;` |
| `crates/cad-app/tests/drawing_projected_view.rs`（577 → 778 行） | 新增 `curved_database()` 与 `drawview_projects_circles_and_arcs_and_survives_reopen`：圆+弧模型 `DRAWVIEW FRONT` 后 `VIEW_TOP` 为 CIRCLE+ARC、`VIEW_FRONT` 为两条 LINE，经 `snapshot_document`/`install_snapshot` 保存重开后类型/半径/行数保持 |
| `AGENTS.md`（1 行） | `DRAWVIEW` 句由“静态、仅线/折线/点”改为“静态；LINE/POLYLINE/POINT 直接投影，CIRCLE/ARC 精确投影为圆/弧、侧视为线段、倾斜为精确椭圆” |
| `docs/validation-mechanical-ui-r175-drawviewcurves.md`（新增） | 本记录 |

## 2. 几何字段与角度约定（读 `crates/cad-domain/src/semantic.rs` 确认）

- `Circle { center: Point3, normal: Point3, radius: f64 }`；`Arc { center, normal, radius, start, sweep }`；
  `Ellipse { center, normal, major_axis: Point3, ratio: f64, start, sweep }`。
- **Circle/Arc 有任意 3D `normal`**（不是仅 XY 平面）；`normal` 长度必须 > 0（`cad-db` 校验），
  规范上任意非零向量，域内统一用 `arbitrary_axis(normal) = (u, v, n)` 归一化。
- 参数约定（`crates/cad-db/src/math.rs`、`cad-geometry/src/tessellate/tessellate_geometry.rs`、
  `cad-geometry/src/transform.rs` 一致）：
  - `p(t) = center + radius * (u cos t + v sin t)`，其中 `(u, v, n) = arbitrary_axis(normal)`。
  - 对 `normal = +Z`：`u = +X`、`v = +Y`，`t` 从 +X 逆时针；`start`/`sweep` 可正可负。
  - `arbitrary_axis` 算法：`n = normalize(normal)`（零向量退 +Z）；若 `|n.x|<1/64 && |n.y|<1/64`
    则 `ax = cross(+Y, n)`，否则 `ax = cross(+Z, n)`，归一化（零则 +X）；`ay = normalize(cross(n, ax))`。
- Ellipse 约定（`tessellate_geometry.rs`、`app_drawing_detail_ellipse.rs`）：
  `E(t) = center + major_axis·cos t + minor·sin t`，`minor = cross(normal, major_unit) * |major_axis| * ratio`；
  对 `normal=+Z` 即 `minor` 方向 = `J(major) = (-major.y, major.x)` 方向，`ratio > 0`。
- `cad_db::transform_geometry` 在**镜像**（det<0）时拒绝 Arc/Ellipse
  （`require_orientation_preserving`），因此 `DRAWVIEW RIGHT`（其矩阵 det = −1）下不能依赖它投影 Arc，
  本 lane 用自己按 2D 投影帧推导的参数映射。
- 视图矩阵（`projection_rotation`，模型 → paper 旋转，先变换后丢 z）：
  `FRONT: (x,y,z)→(x,z,−y)`；`RIGHT: (y,z,−x)`（det=−1 反射）；`LEFT: (−y,z,−x)`；
  `BACK: (−x,z,y)`；`BOTTOM: (x,−y,−z)`；`TOP`/top 层为 identity。det：RIGHT 为 −1，其余 +1。

## 3. CIRCLE/ARC 精确投影规则（`project_geometry`/`project_frame`）

设 `(u,v,n) = arbitrary_axis(normal)`；`R` 为视图旋转（线性部分）；缩放半径 `r = |radius|`。
投影像 2D 参数方程为 `P(t) = c2 + U cos t + V sin t`，其中
`c2 = (R·center).xy`，`U = r·(R·u).xy`，`V = r·(R·v).xy`。对 2×2 矩阵 `M = [U V]` 取其
`MᵀM = [[a,b],[b,d]]` 的对称特征分解（与 `cad-geometry` 的 `symmetric_eigen_2x2` 同一闭式，本模块内复制）：

- 特征值 `λ1 ≥ λ2`，`s1 = √(max(λ1,0))`，`s2 = √(max(λ2,0))`；`(ex,ey)` 为 `λ1` 的单位特征向量；
  `θ = atan2(ey, ex)`；主方向 `w1 = (U·ex + V·ey)/s1`（归一化）；`mirrored = det(U,V) < 0`。
- 容差 `RELATIVE_TOLERANCE = 1e-12`、最小长度 `MIN_EXTENT = 1e-12`（与既有零长 LINE 跳过一致）。

| 情形 | 判定 | 输出 | 参数 |
|---|---|---|---|
| 侧视（平面垂直于纸面） | `s2 ≤ 1e-12·s1` | `Line`（圆 → 直径线；弧 → 参数区间投影坐标的 min/max 线段） | 见下 |
| 平面平行纸面 | `s1 − s2 ≤ 1e-12·s1` | `Circle`（同半径 `s1`）/`Arc`（半径 `s1`） | `alpha = atan2(U.y, U.x)`；非镜像 `start' = start + alpha, sweep' = sweep`；镜像 `start' = alpha − start, sweep' = −sweep` |
| 倾斜 | 其余且 `s2 > 1e-12·s1` | `Ellipse`（`normal=(0,0,1)`、`center=c2,z=0`、`major_axis = w1·s1`、`ratio = s2/s1`） | 弧：非镜像 `start' = start − θ, sweep' = sweep`；镜像 `start' = θ − start, sweep' = −sweep`；整圆（源 Circle）：`start=0, sweep=TAU` |
| 退化 | `s1 ≤ 1e-12` 或线段 `hi−lo ≤ 1e-12` | 跳过该副本（沿用既有零长 LINE 跳过规则） | — |

- **侧视线段**：`a = U·w1`、`b = V·w1`、`rho = hypot(a,b)`；整圆取 `[-rho, rho]`；弧在闭区间
  `[start, start+sweep]`（按正负排序为 `[lo,hi]`）上取 `q(t)=a cos t + b sin t` 的 min/max：
  候选为两个端点 + 区间内所有极值点 `delta + kπ`（`delta = atan2(b,a)`；`|sweep| ≥ TAU−1e-12` 直接取全范围
  `[-rho,rho]`）。因此端点在内部极值处被含入（如 0..π 半圆 → 直径；π/2..3π/2 → 半直径 `[center−rho·w1, center]`）。
  两端输出 `c2 + q_min·w1`、`c2 + q_max·w1`（z=0）。
- **反射（BOTTOM、RIGHT、以及 FRONT/LEFT/BACK 下法向翻转的平面）**：镜像在圆/弧参数上表现为
  `start' = alpha − start, sweep' = −sweep`（圆）或 `θ − start, −sweep`（椭圆弧），保证
  `start` 仍映到源 `start` 的投影、`start+sweep` 仍映到源末端、中点/四分点同比例对应。
- **XY 平面圆 `(cx,cy,cz)` 半径 r 的侧视结果**（本 lane 测试锁定）：
  FRONT → `(cx−r, cz)–(cx+r, cz)`；RIGHT → `(cy−r, cz)–(cy+r, cz)`；LEFT → `(−cy−r, cz)–(−cy+r, cz)`；
  BACK → `(−cx−r, cz)–(−cx+r, cz)`；线的 y 坐标均为模型 z。`BOTTOM`：圆为 `Circle`（center `(cx,−cy,0)`、normal +Z、同半径），
  弧为 `start' = −start, sweep' = −sweep`（`alpha = 0`）。
- **倾斜示例**（测试锁定，normal `(1,1,1)/√3`、半径 1、弧 `0..π/2`）：
  FRONT → Ellipse center(0,0)、major_axis `(−1/√2, 1/√2, 0)`、ratio `1/√3`、start `π/3`、sweep `−π/2`；
  BACK → major_axis `(1/√2, 1/√2, 0)`、start `−π/3`、sweep `π/2`；TOP → major_axis `(−1/√2, 1/√2, 0)`、start 0、sweep `π/2`。
- **不变量**：投影后几何 z 全为 0，圆/椭圆 normal 为 `(0,0,1)`；`Ellipse` 输出 ratio > 0、major 长 `s1 > 1e-12`，
  通过 `cad-db` 校验（normal 与 major 不平行）。圆心/圆弧半径不改写（视图比例为 1；`SCALE` 只作用于 viewport fit，不改副本坐标）。
- **零近似**：所有输出均为解析精确曲线/线段（无 64 弦采样），不产生新诊断；`drawing.view_empty` 语义不变
  （仅当某层投影后无任何可绘制几何时仍按原文案拒绝）。
- **类别 key**：`copy_type_key` 仅在输出变体与源变体不同时改 key：CIRCLE/ARC → LINE 得 `AcDbLine`，
  CIRCLE/ARC → ELLIPSE 得 `AcDbEllipse`；同变体保留源 `type_key`。`draw_order` 仍逐副本复制源实体的值，
  副本在各自目标层内按源实体迭代顺序分配新 id；图层/顺序/override/undo/诊断均沿用既有结构。

## 4. `bounds_of` / `flatten` / `copyable` 同步

- `copyable`：`Line | Polyline | Circle | Arc | Point`；Body3d、Spline、Ellipse 等仍不复制（不进入源集合）。
- `flatten`：新增 Ellipse（center.z、major_axis.z 清 0；本项目输出的椭圆已在 z=0）。
- `bounds_of`：新增 Ellipse AABB（按 paper 平面 `normal=+Z` 的 `minor = ratio·J(major)` 推导）：
  `half_x = hypot(major_axis.x, major_axis.y·ratio)`、`half_y = hypot(major_axis.y, major_axis.x·ratio)`，
  以 `center ± (half_x, half_y)` 计入。Circle/Arc 仍按既有 `center ± radius` 计入（对弧为保守上界）；
  投影为 LINE 的圆/弧直接按两端点计入。
- `model_bounds`（`app_drawing_sheet/sheet_w.rs`）未改：源模型包含 Circle/Arc 时已支持；本 lane 的
  DRAWVIEW 输出椭圆只出现在副本层，不影响 `empty_model` 判定。其他命令不依赖 View 图层。

## 5. 现有测试同步点

- `crates/cad-app/tests/drawing_projected_view.rs` 既有 6 个用例的夹具全是 LINE（100×60×40 线框），
  复制数量/图层/extent/scale 断言不变，无需修改。
- `crates/cad-app/src/tests/drawing/sheet_view_region.rs`、`sheet_format_partial.rs` 的 DRAWVIEW 夹具为
  矩形/线框 LINE，clip/fit/行数不变。
- `crates/cad-app/src/tests/drawing/detail*.rs` / `section.rs` 中 `DRAWVIEW` 仅作前置步骤；
  `detail_ellipse.rs` 的 `ellipse_detail_after_a_side_view_takes_the_right_bottom_band` 模型含一个 XY 圆
  （(50,30) r8），新增 `VIEW_TOP` 副本圆会进入后续 DetailView 的模型源（detail 椭圆包含它），
  但该测试只断言 viewport 数/clip/layer_overrides，不断言行数或几何，故按原样通过（未改）。
- 未发现断言“圆/弧不复制 / 视图为空 / 复制计数含圆或弧”的旧测试；`drawing.view_empty` 无专门旧断言。
- 诊断文案（`drawing.view_created` 的 `(... copied rows)` 等）无 “LINE/POLYLINE/POINT” 字样，不需要改；
  无 i18n 键变化。

## 6. 新测试与期望（`crates/cad-app/src/tests/drawing/view_curves.rs`，10 个；另 1 个集成用例）

1. `drawview_projects_an_xy_circle_to_a_line_in_every_side_elevation`：
   XY 圆 center (10,20,3) r5 在 FRONT/RIGHT/LEFT/BACK → `VIEW_<dir>` 为 `AcDbLine`，排序端点分别为
   `(5,3)-(15,3)`、`(15,3)-(25,3)`、`(-25,3)-(-15,3)`、`(-15,3)-(-5,3)`；`VIEW_TOP` 为同参数圆
   `(10,20,0)` r5 normal +Z；每视图 2 viewport。
2. `drawview_bottom_keeps_a_circle_and_mirrors_an_arc_on_the_paper_plane`：
   `BOTTOM` 的 `VIEW_TOP` 保持原圆/弧（精确相等）；`VIEW_BOTTOM` 圆变 `(10,-20,0)` normal +Z r5、
   弧 `start=π/6 → -π/6`、`sweep=π/2 → -π/2`；按参数 5 等分逐点校验投影一致。
3. `drawview_right_keeps_a_yz_circle_and_arc_circular`：
   RIGHT 在 3D 为反射（det=−1），但在 YZ 平面（法向 +X）上的 2D 限制是保向的：
   圆 center (3,4,5) r4 normal +X → `VIEW_RIGHT` 为 `Circle` `(4,5,0)` r4 normal +Z；
   弧 center 0 r2 normal +X `0..π/2` → `Arc` center 0 r2 start 0 sweep `π/2`（不镜像，逐点投影一致）；
   `VIEW_TOP` 二者为 LINE：`(3,0)-(3,8)` 与 `(0,0)-(0,2)`。
4. `drawview_front_keeps_an_xz_circle_and_arc_circular`：
   法向 +Y 的 XZ 圆 (2,4,6) r5、弧 center 0 r2 `0..π/2` → `VIEW_FRONT` 为 `Circle` `(2,6,0)` r5 与
   `Arc` `(0,0,0)` r2 start `π`、sweep `−π/2`（逐点投影一致）；`VIEW_TOP` 两者退化为 LINE：
   `(-3,4)-(7,4)`、`(-2,0)-(0,0)`。
5. `drawview_front_and_back_project_a_tilted_arc_to_exact_ellipse_arcs`：
   倾斜弧 normal `(1,1,1)/√3`：FRONT → Ellipse `major=(-1/√2,1/√2)` ratio `1/√3` start `π/3` sweep `−π/2`；
   TOP → 同 major/ratio，start 0 sweep `π/2`；BACK → `major=(1/√2,1/√2)`，start `−π/3` sweep `π/2`；
   三者 `type_key = "AcDbEllipse"`，并按参数 5 等分校验投影点。
6. `drawview_projects_a_tilted_circle_to_a_full_ellipse`：
   倾斜整圆 FRONT → Ellipse center 0、major `(-1/√2,1/√2)`、ratio `1/√3`、start 0、sweep TAU；
   16 个整圆投影点满足椭圆方程；2 viewport。
7. `drawview_front_projects_arcs_to_segments_covering_their_extrema`：
   center (10,20,0) r5 的弧在 FRONT 的线段端点：`0..π/2`→`(10,0)-(15,0)`；`0..π`→`(5,0)-(15,0)`；
   `π/2..0`→`(10,0)-(15,0)`；`π/2..3π/2`→`(5,0)-(10,0)`（含内部极值）；`1.3..+TAU` 与 `0..TAU+0.5`→直径
   `(5,0)-(15,0)`；均 `AcDbLine`。
8. `drawview_standard_projects_circles_and_arcs_onto_three_layers`：
   STANDARD 三图层：`VIEW_TOP` 保持圆 (10,20,0) r5 与弧 (0,10,0) r2 `0..π/2`；`VIEW_FRONT` 两线为
   `(5,3)-(15,3)`、`(0,0)-(2,0)`；`VIEW_RIGHT` 两线为 `(15,3)-(25,3)`、`(10,0)-(12,0)`；3 viewport，
   fit 中心分别为 top `(6.5,16.5)`、front `(7.5,1.5)`、right `(17.5,1.5)`（圆/弧按 `center±radius` 入 bounds，
   椭圆 AABB 在同一 helper 中覆盖）。
9. `drawview_accepts_a_circle_only_model_and_still_refuses_an_empty_projection`：
   仅圆模型 `DRAWVIEW FRONT` 成功（`VIEW_TOP` 1 行、`VIEW_FRONT` 1 行、2 viewport）；仅竖直边（z 向线）模型
   的顶投影为零长被跳过 → 仍以 `drawing.view_empty` 拒绝且不写入（无 `VIEW_` 图层、实体数不变、1 viewport）。
10. `drawview_curve_copies_follow_source_order_keep_draw_order_and_class_keys`：
   线/圆/弧/点四实体：
   TOP 副本类型 `[Line,Circle,Arc,Point]`、draw_order `[11,12,13,14]`、type_key
   `[AcDbLine,AcDbCircle,AcDbArc,AcDbPoint]`；FRONT 副本类型 `[Line,Line,Line,Point]`、
   draw_order `[11,12,13,14]`、type_key `[AcDbLine,AcDbLine,AcDbLine,AcDbPoint]`，线段
   `(0,0)-(10,0)`、`(18,0)-(22,0)`、`(0,0)-(2,0)`，点 `(1,3,0)`；共 8 个对象；一次 Undo 移除图层/副本/第二 viewport。
11. 集成 `drawview_projects_circles_and_arcs_and_survives_reopen`（`tests/drawing_projected_view.rs`）：
    圆 (10,20,0) r5 + 弧 center 0 r3 `0..π/2`，`DRAWVIEW FRONT` 后 `VIEW_TOP` 2 行（Circle r5/Arc r3，
    normal +Z、弧 start 0 sweep π/2），`VIEW_FRONT` 2 条 LINE（直径 `(5,0)-(15,0)` 与弧跨度
    `(0,0)-(3,0)`，容差 1e-9 比较端点）；snapshot→install 重开后图层/类型/半径/两行 LINE 保持。

## 7. 主控验证命令（本 lane 未运行）

```text
cargo test -p cad-app --lib view --locked
cargo test -p cad-app --lib drawing --locked
cargo test -p cad-app --test drawing_projected_view --locked
cargo check -p cad-app --all-targets --locked
cargo clippy -p cad-domain -p cad-db -p cad-store-zip -p cad-app -p cad-ui-core -p cad-host -p cad-constraint -p cad-connector-acadrust -p cad-kernel-solidcore -p cad-cli-tools --all-targets --locked -- -D warnings
cargo fmt --all -- --check
python3 scripts/check-file-size.py
python3 scripts/check-file-naming.py
python3 scripts/check-command-docs.py
python3 scripts/check-i18n.py
```

## 8. 风险点

- **未编译/未运行**：本 lane 只编辑文件；Rust 类型/借用/宏/`matches!` guard 等编译问题与 assertion 数值
  需主控验证确认。`rustfmt --edition 2021` 已单独作用于改动文件（因此文件内格式应接近 `cargo fmt` 输出），
  但全仓 `cargo fmt --all -- --check` 仍 NOT RUN。
- **数值容差**：投影分类用相对容差 `1e-12`；接近阈值（法向几乎垂直于/平行于纸面）的输入按线段/圆处理，
  误差量级 ≤1e-12·半径（远低于域内长度容差）。`arc_range` 中 `|sweep| ≥ TAU−1e-12` 按整圈处理，与
  tessellator 的 `TAU−1e-9` 钳制方向一致（阈值略紧）。
- **弧投影按参数区间 5 等分验证**：测试断言的是端点/四分之一点/中点与反射方向一致；对弧位于极值点附近
  的投影精度依赖同一套闭式推导。
- **`bounds_of` 对 Circle/Arc 仍是 `center±radius` 保守上界**（含弧），可能让视图 fit 略小于精确弧 bbox
  的最优值，但不会溢出 clip；Ellipse 使用精确支撑半轴。
- **DetailView 交互**：DRAWVIEW 新增的 `VIEW_*` 副本（SpaceId::Model）现在可能被后续 DETAILVIEW 的
  “顶层模型几何” 也纳入源集合（例如 `detail_ellipse.rs` 的侧视用例）。未改 DetailView 过滤规则（超出本 lane
  范围）；现有相关测试不断言行数，故预期不失败，但若主控希望 DETAIL 仅复制模型原几何，需要另轮排除 `VIEW_` 图层。
- **type_key 变化只限类别转换**：Circle/Arc→Line/Ellipse 写入对应 DXF key；同类别副本仍保留源 key
  （测试夹具中源 key 为 `AcDbEntity` 的旧行为不变）。
- **非本 lane 的既有边界**：源 Ellipse/Spline/Body3d 仍不复制（DRAWVIEW 会照旧跳过并可能 `drawing.view_empty`）；
  `model_bounds` 未纳入 Ellipse（仅影响以后以 Ellipse 为唯一模型几何的 `MAKEDRAWING`/`empty_model` 判定，本轮无变化）。
