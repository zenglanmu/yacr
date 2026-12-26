# 第 124 轮机械设计域：`HOLE FACE` 孔心材料归属改用精确点在环内（Line/Circle/Arc）

分支：`solidworks/r124-holefaceinside`（工作树
`/home/zenglanmu/sources/rust/yacr-worktrees/r124-holefaceinside`，基于 main `a92878c6a`，含第 123 轮
全部工作；`.ymodel` `FORMAT_MINOR` 仍为 95）。

**本 lane 的测试、编译、check、clippy、fmt 校验、前端测试/构建/tsc、截图与其余门禁脚本全部
NOT RUN**：只编辑了源码、测试与文档，所有验证由主控统一运行。运行事实全部 NOT VERIFIED。

## 范围与证据边界

- 只精确化 `HOLE FACE` 孔心材料归属判定（`ensure_radius_fits` 中“孔心在外环严格内且所有内环
  严格外”这一半）：一个环若只由 `Line` / `Circle` / `Arc` 边组成，则归属按**真实曲线**的
  2D 射线奇偶判定；否则该环回退到既有采样多边形判定。环分类（`classify_outer_loop` 外环严格
  包含分类、内环交叉/嵌套）、逐环简单性（`validate_ring_simplicity`）、`sample_loop` 采样点列、
  面积/形心（r121 精确积分）、孔圆适配距离（r122 精确点-曲线距离）**均未改**。
- 只改：
  - `crates/cad-app/src/app_hole/face_inside.rs`（新，精确点在环内 helper）；
  - `crates/cad-app/src/app_hole/face_region.rs`（声明 `face_inside` 子模块；`FaceRegion` 新增
    `center_inside: Vec<bool>`，在 `from_face` 用精确成员判定（回退采样 `point_strictly_inside`）；
    `ensure_radius_fits` 改用 `center_inside`；模块/函数文档同步；移除旧 `contains_point` 包装）；
  - `crates/cad-app/src/app_hole/face_distance.rs`（仅把既有 `map_point` / `map_radius` 可见性从
    私有提升为 `pub(crate)` 供 `face_inside` 复用；**行为未改**）；
  - `crates/cad-app/src/tests/drawing/hole_face_inside.rs`（新）+ `tests/drawing/mod.rs`（注册一行）；
  - `crates/cad-app/src/tests/drawing/hole_face_fit.rs` / `hole_face_exact.rs`（仅文件头注释：
    说明孔心材料归属已改为精确曲线判定并指向 `hole_face_inside.rs`；**未改任何断言**）；
  - 本验证文档。
- 未改：`app_hole.rs`、`face_area.rs` 行为、采样段数、thread、hole 语法/payload、`HoleInput`、
  `CommandPayload`、schema、`.ymodel` minor、i18n、前端、参数表、约束/assembly、孔心取法/几何/
  失败消息/诊断/事务与 undo。`ensure_radius_fits` 失败码与文案仍为
  `hole.face_bounds: the hole (radius {r:.2}) does not fit inside the face boundary`。
- 契约测试仍是合成平面面夹具 + fake modeler（不链接真实内核）；无真实 GPU / 渲染 / 真机 /
  GUI 交互证据。

## 算法（`face_inside.rs`）

### 2D 描述（与 `face_area` / `face_distance` 完全同一约定）

- 面帧复用 `FaceFrame { placement, origin, u, v, normal }` 与 `face_distance::map_point` /
  `map_radius`：先施加 `BrepPlacement`（`world = scale·(p·M) + t`），减去 `origin`（第一个环的
  第一个采样点），再投影到 `frame_from(outward, +X)` 的正交标架 `(u, v)`。2D 半径
  `r = radius × placement.scale`。
- **Line** `start → end` → 2D 端点 `a, b`。
- **Circle** `{ center, normal, radius, .. }` → 2D 圆心 `c`、半径 `r`；要求
  `curve_direction_sign(normal, placement, face_normal)` 为 `Some`（映射法向与面法向对齐，投影
  确为圆；倾斜圆 → 回退）。
- **Arc** `{ center, normal, u_dir, radius, start, end }` → 2D 圆心、半径；扫角复用
  `face_region::arc_angles(frame_from(normal, u_dir), start, end)`（绕曲线法向逆时针、
  `sweep ∈ (0, 2π)`），2D 遍历符号复用 `face_area::curve_direction_sign = sign(det M) ×
  sign(mapped_normal · face_normal)`；`theta0 = atan2(start₂d − c)`，2D 扫角
  `delta = sign × sweep`。采样、精确面积/形心、精确距离、精确成员判定使用同一角度约定。

### 边界规则

- 先调 `face_distance::exact_distance_to_loop(loop_, frame, point)`（r122 精确点-曲线距离）；
  该函数返回 `None`（`Unsupported`、投影非圆、非法半径/退化 frame/arc、非有限）→ helper 返回
  `None`，调用方回退采样判定。
- 距离 `≤ 1e-9`（`BOUNDARY_EPSILON`，与拓扑 `TOPOLOGY_EPSILON` 一致）→ `Some(false)`：
  严格内部不含边界。
- 距离 `> 1e-9` 才进入射线奇偶计数。

### 射线方向选择（确定性）

- 把几何绕测试点旋转 `−α`，使方向为 `α` 的射线映射到 +X 轴，测试点映射到旋转原点。
- 候选方向为固定角度表（弧度）：`0.0, 0.1234567, 0.371, 0.613, 0.947`，依次尝试，取第一个
  **无退化**方向。
- 退化定义（`RAY_EPSILON = 1e-9`）：
  - 任一线端点或弧端点落在射线直线上（旋转后 `|y| ≤ 1e-9`）——水平线 `y == py` 共线也被此
    条件覆盖；
  - 圆/弧与射线相切（`| |dy| − r | ≤ 1e-9`）。
- 奇偶结果与射线方向无关（只要方向有效）；固定角度表只固定“用哪条有效方向”。5 个方向全退化
  （理论极端情况）→ 返回 `None` 回退采样。

### 计数规则（even-odd）

- **Line**：旋转后标准 half-open 规则 `(y0 > 0) != (y1 > 0)`，交点
  `x = a₀ + t·(b₀ − a₀)`（`t = −a₁/(b₁ − a₁)`）`> 0` 才计 1。由于端点落在射线上的方向已被
  判为退化并换方向，实际计数的交点严格位于边内部（`t ∈ (0, 1)`）；顶点归属统一按边的参数
  `t ∈ [0, 1)`（起点计、终点不计）。
- **Circle（整圆）**：`|dy| < r` 时两个交点 `x = cx ± sqrt(r² − dy²)` 各自 `x > 0` 时计 1；
  `|dy| ≥ r` 不计（相切/无交；近边界由距离检查兜底）。整圆无端点，两个交点无条件参与计数。
- **Arc**：同样由 `|dy| < r` 求两个候选点（相对旋转原点 `x = cx ± half`，相对圆心
  `(±half, dy)`），对每个候选：`x > 0` 且其角在弧扫角范围内才计 1。角度从精确交点
  `atan2(dy, ±half)` 求旋转后角，再加 `α` 归一到未旋转 2D 角；按弧方向计算参数
  `u = travel / sweep ∈ [0, 1)`，`u ≈ 0` 计、`u ≈ 1`（`u ≥ 1 − 1e-12`）不计——多边环共享顶点
  只由“从该点出发”的那条边计一次。整圆（`sweep = 2π` 的 `Circle`）走整圆规则，不计 2×。
- 计数为奇数 → `Some(true)`；偶数 → `Some(false)`。每次方向 `O(edges)`。

## 精确化范围

- **本轮精确**：孔心材料归属。`FaceRegion::from_face` 在精确面积/形心（r121）得到 2D 孔心后，
  对每个环调用 `exact_point_strictly_inside_loop(loop_, frame, center)`，`Some(b)` 用 `b`，
  `None` 回退该环的采样判定 `point_strictly_inside(center, &loops[index])`（既有多边形
  even-odd + 1e-9 边界排除）。`ensure_radius_fits` 要求外环 `center_inside[outer] == true`、
  每个内环 `center_inside[i] == false`（外环严格内 && 所有内环严格外；语义与原判定一致）。
- **仍用采样多边形（未改）**：逐环简单性/自交（r120）、外环严格包含分类与内环交叉/嵌套
  （r119）、`sample_loop` 64 弦采样点列、面积/形心回退（r121）、距离回退（r122）。
- **仍精确（前几轮，未改）**：面积/形心（r121 格林公式）、孔圆适配的边界距离（r122）。
- 行为变化：中心落在“圆与其 64 边形之间 sliver”时不再按采样多边形误判。整圆 r=5 的 64 弦
  内接多边形 apothem = `5·cos(π/64) ≈ 4.993977281`；方向 π/64（两采样顶点正中）半径 4.999
  的点采样判定为外，精确判定为内。

## 回退规则

- `exact_point_strictly_inside_loop` 对环逐边转换 2D 描述；任一边无法处理（`Unsupported`、
  圆/弧映射法向不与面法向对齐、非法/非有限半径、退化 `frame_from`/`arc_angles`、非有限坐标）→
  整个环返回 `None`；5 个候选方向全退化（任一边与射线共线/相切，或端点落在射线上）→ `None`。
- `face_region.rs` 用 `exact_point_strictly_inside_loop(...).unwrap_or_else(|| point_strictly_inside(center, &loops[index]))`：
  回退到既有采样多边形判定（inside + 1e-9 边界排除）。
- 端到端路径上 `sample_loop` 仍先对混合 `Unsupported` 环报
  `hole.face_bounds: ... unsupported boundary curve`（零写入），纯 `Unsupported` 环跳过；因此
  端到端回退只发生在“采样能通过但 2D 精确描述不存在”的情形（例如投影非圆的倾斜圆/弧）。

## 测试（`crates/cad-app/src/tests/drawing/hole_face_inside.rs`，已注册）

纯 helper（`crate::app_hole::face_region::face_inside::exact_point_strictly_inside_loop`，
单位顶面帧 `FaceFrame`；采样对照用本地复刻的 64 弦环 + 既有 even-odd/边界规则）：

1. 整圆 `r = 5`、圆心 `(0,0)`：
   - 中心 `(0,0)` → `Some(true)`（采样也 true）；
   - 角 0 处 `(4.999, 0)` → `Some(true)`（采样 64 边形在角 0 有顶点 `(5,0)`，采样也 true，对照）；
   - 角 π/64 方向半径 4.999 → 精确 `Some(true)`，采样 `false`（断言
     `apothem = 5·cos(π/64)` 在 `(4.99, 4.999)` 内、`4.999 > apothem`）；
   - 同方向半径 4.99（< apothem）→ 精确 `Some(true)` 且采样 true；
   - 同方向半径 5.01 → `Some(false)`；
   - 边界 `(5,0)` → `Some(false)`；
   - `(4.999999, 0)`（距边界 1e-6 > 1e-9）→ `Some(true)`；
   - `(5 − 5e-10, 0)`（距边界 5e-10 ≤ 1e-9）→ `Some(false)`；
   - `(5 − 2e-9, 0)`（距边界 2e-9 > 1e-9）→ `Some(true)`。
2. 上半圆环（线 `(0,0)-(10,0)` + 上半圆 `center (5,0) r=5`，弧 `(10,0)→(0,0)`）：
   - 内部 `(5,2)`、`(1,0.5)` → `Some(true)`；
   - 外部 `(5,6)`、`(−1,0.5)`、`(12,0.5)` → `Some(false)`；
   - 射线退化点 `(−5,0)`（+X 射线与底线共线且过两弧端点 → 换方向）→ `Some(false)`；
   - `(15,0)` → `Some(false)`；
   - 直径中点 `(5,0)`（边界）→ `Some(false)`。
3. 反向弧/双弧整圆（`arc_loop`：两段半圆弧拼整圆 `center (0,0) r=5`）：中心、sliver 半径 4.999
   方向 π/64、4.99、5.01、边界、圆内/圆外各点与整圆 `Circle` 结果逐一相等；断言中心 true、
   sliver true、5.01 false、边界 false。
4. 反向绕向环：反向半圆（线反向 + 弧 `normal = −Z`，同为上半点集）与正向半圆在内部/外部/
   退化射线/边界各点结果一致；整方形顶点反向同样与正向一致（绕向无关）。
5. `Unsupported`/混合/不可投影环 → `None`：纯 `Unsupported`、`Line + Unsupported`、倾斜圆
   （`normal = +X`）、半径 0 的圆、空环均 `None`（触发调用方采样回退；端到端混合 `Unsupported`
   仍由既有测试固定为 `hole.face_bounds` 拒绝，零写入）。
6. 端到端回归：
   - 成功用例：外方 40×40 + 内圆 `r=8`、圆心 `(10,20)`；`HOLE FACE` 直径 2.0 成功（3 次内核调用、
     一次 revision、`hole.applied`），孔心为精确材料形心
     `C = (A_out·C_out − A_in·C_in)/(A_out − A_in)`（`A_out = 1600`、`A_in = 64π`、`C_in = (10,20)`），
     x 误差 < 1e-6、y = 20、z = 1；断言精确成员判定：外方 `Some(true)`、内圆 `Some(false)`
     （与既有孔心一致）；undo 恢复原体。
   - 拒绝用例：同心圆环 外 `r=10` / 内 `r=8`，精确形心为公共圆心，位于内圆严格内部；半径 0.5
     的孔到内圆距离 8、到外圆距离 10 均满足，仅材料归属拒绝：`hole.face_bounds` +
     `the hole (radius 0.50) does not fit inside the face boundary`、零写、无 undo、无内核调用。
   - 既有 `hole_face_region.rs` / `hole_face_loops.rs` / `hole_face_selfintersect.rs` /
     `hole_face_exact.rs` / `hole_face_fit.rs` / `hole_face.rs` / `hole_face_features.rs` 断言由
     主控复跑；直线/方环的精确成员判定与既有采样判定一致（标准射线规则），曲线夹具孔心
     （整圆圆心、半圆/跑道/内圆环形心）在采样多边形内/外关系与精确判定一致，预期无需同步；
     若主控发现任何断言按新事实变化，再按新事实同步且不放宽断言。

## 边界（事实）

- 精确成员判定仅覆盖 `Line` / `Circle` / `Arc`；`Unsupported`、投影非圆、退化曲线/placement、
  全部候选射线退化回退采样多边形判定。
- 环分类、简单性、采样点列、回退路径仍采样（保守/近似），本轮只精确化“孔心材料归属”这一半。
- 无 schema、`FORMAT_MINOR`（仍 95）、命令 payload、i18n、前端改动；未做真实内核/GPU/渲染/GUI
  验证。

## 主控验证命令（本 lane 全部 NOT RUN）

```bash
cargo test -p cad-app hole_face_inside --locked
cargo test -p cad-app hole_face --locked
cargo check -p cad-app --all-targets --locked
cargo fmt --all -- --check
cargo clippy -p cad-app --all-targets --locked -- -D warnings
python3 scripts/check-file-size.py
python3 scripts/check-file-naming.py
python3 scripts/test-check-file-naming.py
python3 scripts/check-i18n.py
```

以上命令在本 lane **全部 NOT RUN**；任何编译/测试/fmt/clippy 结果以主控运行结果为准。
