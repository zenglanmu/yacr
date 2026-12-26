# 第 128 轮机械设计域：`HOLE FACE` 跨环相交改用精确曲线求交（Line/Circle/Arc；采样回退）

分支：`solidworks/r128-holefacecross`（工作树
`/home/zenglanmu/sources/rust/yacr-worktrees/r128-holefacecross`，基于 main `f29125222`，含第 127 轮
全部工作；`.ymodel` `FORMAT_MINOR` 不变）。

**本 lane 的测试、编译、check、clippy、fmt 校验、前端测试/构建/tsc、截图与其余门禁脚本全部
NOT RUN**：只编辑了源码、测试与文档，所有验证由主控统一运行。运行事实全部 NOT VERIFIED。

## 范围与证据边界

- 本轮修复第 127 轮验收发现的遗留缺陷：外圆 `r=10` 与其 64 边形之间的 sliver 内的内环
  （`r=4.995`，中心距 `5`，偏移方向 `π/64`；真实曲线最小间距 `0.005`）被旧采样跨环相交
  `rings_intersect`（以及旧采样顶点包含分类）误判为相交/不包含，拒绝为
  `hole.face_loops: the face rings are not one outer loop with holes`。
- 只精确化两处：
  1. 跨环边相交（`an inner loop crosses the outer loop` / `inner loops overlap`）：内环对
     外环、内环对内环的 `rings_intersect` 改为 `face_intersect::exact_rings_intersect`
     （原始 `BrepLoop` + `FaceFrame`；`Some(true)` 按原消息/码拒绝、`Some(false)` 通过、
     `None` 回退既有采样 `rings_intersect`）。
  2. 外环/内环分类的“严格包含其它环的采样顶点”（`classify_outer_loop`）：候选外环对其它环
     每个采样顶点改用 `face_inside::exact_point_strictly_inside_loop`（`None` 回退采样
     `point_strictly_inside`），内环在 outer 内的复核同样用精确（回退采样）。**分类仍然作用于
     采样顶点**，不是整条曲线（见下“分类精确化”）。
- **保留的采样检查**：`validate_ring_simplicity`（逐环简单性/自交）、内环嵌套 `nested`
  （`point_strictly_inside` 采样顶点）、`sample_loop` 采样点列（64 弦/按扫角比例）；
  中心材料归属（r124 精确 + 采样回退）、面积/形心（r121 精确 + 采样回退）、边界距离（r122
  精确 + 采样回退）行为不变。
- 未改：错误消息文本/稳定码（`hole.face_loops: the face rings are not one outer loop with
  holes: ...` 各 detail 逐字不变）、孔心/半径/孔几何、事务/undo/诊断、`app_hole.rs`、
  `HoleInput`/payload、schema、`.ymodel` minor、i18n、前端、参数表/约束/assembly。
- 契约测试仍是合成平面面夹具 + fake modeler（不链接真实内核）；无真实 GPU / 渲染 / 真机 /
  GUI 交互证据。

## 文件清单

- 新 `crates/cad-app/src/app_hole/face_intersect.rs`：共享 `Edge2d`/`edge_to_2d`
  （原在 `face_inside.rs`，逐字迁移，行为不变）+ `exact_rings_intersect` 及解析求交 helper。
- `crates/cad-app/src/app_hole/face_inside.rs`：删除本地 `Edge2d`/`edge_to_2d`，改为
  `use super::face_intersect::{edge_to_2d, Edge2d}`；其余射线/半开弧参数约定不变。
- `crates/cad-app/src/app_hole/face_region.rs`：
  - 声明 `#[path = "face_intersect.rs"] pub(crate) mod face_intersect;`；
  - `from_face` 把 `FaceFrame` 构建提前到分类之前；
  - 新增 `vertex_strictly_inside_ring`（精确点在环内 + 采样回退）与 `rings_intersect_exact`
    （精确跨环相交 + 采样回退）；
  - `classify_outer_loop` 接收 `sampled_loops: &[&BrepLoop]` 与 `FaceFrame`，候选外环、内环在
    outer 内的顶点包含检查走精确（回退采样）；两处跨环相交检查改走 `rings_intersect_exact`；
    嵌套检查仍采样；
  - 模块/函数文档同步（精确曲线、采样顶点边界、回退契约）。
- 新 `crates/cad-app/src/tests/drawing/hole_face_cross.rs` + `tests/drawing/mod.rs` 注册一行。
- 本验证文档。
- `face_area.rs` / `face_distance.rs` 未改。

## 算法（`face_intersect.rs`）

### 2D 描述（与 `face_inside` / `face_area` / `face_distance` 同一约定）

- 复用 `FaceFrame { placement, origin, u, v, normal }`、`face_distance::map_point` /
  `map_radius`、`face_region::{arc_angles, frame_from}`、`face_area::curve_direction_sign`：
  - `Line { start, end }` → 2D 端点；
  - `Circle { center, normal, radius, .. }` → 2D 圆心、`radius × placement.scale`；
    经 `curve_direction_sign` 判可投影（与精确面积/距离同一规则）；
  - `Arc { center, normal, u_dir, radius, start, end }` → 2D 圆心、半径、起点角
    `theta0 = atan2(start₂d − c)`、遍历方向 `sign = sign(det M) × sign(mapped_normal · face_normal)`、
    正扫角 `sweep ∈ (0, 2π)`（`arc_angles` 绕曲线法向逆时针）。
- 共享 `Edge2d` 类型由 `face_inside` 与 `face_intersect` 共用，避免两套投影/扫角约定。

### 容差

- 绝对距离容差 `INTERSECT_EPSILON = 1e-9`（与 `TOPOLOGY_EPSILON` / `BOUNDARY_EPSILON` 相同）。
- 弧角度容差 `1e-9 / radius` 弧度；线段参数容差 `1e-9 / length`；直线-直线非平行判定
  `|cross(r, s)| > 1e-9 · |r| · |s|`。
- 端点落在对方曲线判定：`Line` 用 `point_to_segment ≤ 1e-9`；`Circle` 用
  `| |p − c| − r | ≤ 1e-9`；`Arc` 用“距端点 ≤ 1e-9 或（径向 ≤ 1e-9 且角在闭扫角范围 ± 容差）”。

### 边对判据

- **Line–Line**（`segments_intersect_exact`）：退化（长度 ≤ 1e-9）按点-段处理；非平行时解
  `a + t r = c + u s`，`t ∈ [0,1]±tol_t`、`u ∈ [0,1]±tol_u` 即相交（含端点接触、T 形）；
  平行时 `c`、`d` 到直线 `ab` 的垂距均 ≤ 1e-9 判共线，共线时把 `c,d` 投影到 `ab`，区间
  `[0,|r|]` 与 `[tc,td]` 有交（±1e-9）即重叠。
- **Line–Circle/Arc**（`line_circle_intersects`）：线段退化按点；否则求圆心到直线垂距
  `d = |cross(direction, center − start)| / length`，`d > r + ε` 不相交；交点参数
  `t = t0 ± sqrt(max(0, r² − d²)) / length`，`t ∈ [0,1]±ε/length` 才保留；切点（`d ≈ r`）
  只产生一个候选点。候选点经 `point_on_circle_edge` 验证（整圆径向；弧还需闭扫角范围或端点
  容差）。
- **Circle/Arc–Circle/Arc**（`circle_circle_intersects`）：
  - 圆心距 `d`：`d > r1 + r2 + ε` 或 `d < |r1 − r2| − ε` → 不相交（分离/内含）。
  - `d ≤ ε`：`|r1 − r2| > ε` → 不相交（同心异半径）；否则为同一圆
    （`coincident_circle_overlap`）：任一方为整圆 → 相交 true；两段弧则任一段弧的端点落在
    另一段弧的闭扫角范围（含端点容差）→ true，否则 false。
  - 否则标准两点公式：`along = (r1² − r2² + d²)/(2d)`，`h² = r1² − along²`，基点
    `center_a + along·unit`。`h² ≤ 0`（在 ε 内的外切/内切）→ 切点须同时在两曲线闭扫角范围
    内（整圆恒 true）；`h² > 0` → 两候选点须各自在两边上（径向 + 弧范围/端点容差）。
- **端点覆盖**（每对边除解析解外的稳健兜底）：`Line`/`Arc` 的两个端点（整圆无端点）检查是否
  落在对方曲线上（距离 ≤ ε 且弧角在闭范围内），覆盖端点接触、T 形与端点相切；共线重叠与
  线段交叉由解析分支覆盖。
- 全部闭合/包含端点接触、切点、共线重叠、同心重合弧；均与旧采样规则“相交即拒绝”的保守性
  一致，只是改用真实曲线。

### 返回值与回退

- `exact_rings_intersect(first, second, frame) -> Option<bool>`：先把两个环的每条边都转成
  `Edge2d`，**任一边失败即 `None`**（`Unsupported`、映射法向与面法向垂直/不可投影、非法
  半径/退化 frame/arc、非有限坐标）；空环（无任何边）→ `None`。全部可转换后逐边对判定：
  任一对相交 → `Some(true)`，全部不相交 → `Some(false)`。
- 调用点 `rings_intersect_exact`：
  `exact_rings_intersect(...).unwrap_or_else(|| rings_intersect(&loops[first], &loops[second]))`。
  端到端路径上 `sample_loop` 仍先对混合 `Unsupported` 环报
  `hole.face_bounds: ... unsupported boundary curve`（零写入），纯 `Unsupported` 环跳过，
  因此端到端回退只发生在“采样能通过但 2D 精确描述不存在”的情形（如投影非圆的倾斜边）。

## 分类精确化（r127 被丢弃实现的重做）

- 旧 `classify_outer_loop`：候选外环严格包含其它环顶点、内环顶点在 outer 内，均用采样
  `point_strictly_inside(point, &loops[...])`。
- 现 `classify_outer_loop`：
  - 候选判定：对每个候选 `candidate`，其它每个环的每个采样顶点 `v` 用
    `exact_point_strictly_inside_loop(sampled_loops[candidate], frame, v)`
    （`None` → `point_strictly_inside(v, &loops[candidate])`）；
  - 唯一候选后，每个内环的每个采样顶点在 outer 内复核同法；
  - 跨环相交检查 `rings_intersect_exact`（精确 + 采样回退）；
  - 简单性（`validate_ring_simplicity`）与内环嵌套（`nested`）仍用采样。
- **边界（事实）**：分类只把“对方环的**采样顶点**”放到候选环的真实曲线上测严格内
  （`exact_point_strictly_inside_loop` 本身会先测点到真实曲线距离 ≤ 1e-9 即非严格内）；
  不是对对方整条真实曲线做包含证明。跨环边相交则对两边真实曲线做解析求交。
- 对 sliver 夹具：内环采样顶点到外圆真实边界的最近距离约 `0.003`（`> 1e-9`）→ 精确分类
  `Some(true)`（旧采样多边形因内环顶点在采样外环外而失败，报
  `no ring contains the others`）；`exact_rings_intersect` 对内环/外圆
  `d = 5 < |4.995 − 10| − 1e-9` → `Some(false)`（旧采样 `rings_intersect` 为 true，报
  `an inner loop crosses the outer loop`）。两处都精确化后端到端接受该面。
- 真实内切（中心距 `5.005`，半径 `4.995` 与 `10`；切点在偏移方向 `π/64`，不是采样顶点
  方向）→ 精确分类通过 → 精确相交 `Some(true)` → 仍拒绝
  `an inner loop crosses the outer loop`。真实相交/越界（内圆 `r=5` 圆心 `(28,20)`，外圆
  `r=10` 圆心 `(20,20)`）→ 内环采样顶点在真实外圆外 → 精确分类无候选 →
  `no ring contains the others`（零写入）；helper 层 `exact_rings_intersect` 本身
  `Some(true)`。

## 测试（`crates/cad-app/src/tests/drawing/hole_face_cross.rs`，已注册）

纯 helper（`crate::app_hole::face_region::face_intersect::exact_rings_intersect`，单位顶面帧
`FaceFrame`；单/双边 `BrepLoop` 直造；采样对照为本地复刻的 64 弦环 + 旧 `segments_intersect`）：

1. sliver 分离：外圆 `r=10 (20,20)`、内圆 `r=4.995` 中心 `(20+5cos(π/64), 20+5sin(π/64))`：
   精确 `Some(false)`（对称参数再断言）；采样环有内顶点不在采样外环严格内；采样
   `rings_intersect` 为 true。
2. 端到端 sliver 成功：同一几何，`HOLE FACE` 直径 2 深度 0.5 成功（`hole.applied`、3 次内核
   调用、一次 revision、`SHIFTED_SHELL`、undo 恢复 0）；孔心为精确环带形心
   `(A_out·C_out − A_in·C_in)/(A_out − A_in)`（误差 < 1e-6，z=1）；形心距内圆边 ≈ `1.667`
   （断言 > 1 且 ≈ 1.667）。
3. 真实内切拒绝：偏移 `5.005`，切点在 `π/64` 方向（非采样顶点方向）；helper `Some(true)`；
   `hole.face_loops` 含 `an inner loop crosses the outer loop`，零写入、无 undo、无内核调用。
4. 真实相交/越界拒绝：内圆 `r=5` 圆心 `(28,20)`；helper `Some(true)`；
   `hole.face_loops` 含 `no ring contains the others`，零写入。
5. 内环重叠拒绝 + 不相交对照：外圆 `r=10 (20,20)`；两内圆 `r=2` 圆心 `(20,21)`、`(20,22.5)`
   （距 `1.5 < 4`）→ helper `Some(true)`、`hole.face_loops` 含 `inner loops overlap`、零写入；
   对照两内圆 `r=1.5` 圆心 `(20,23)`、`(20,17)`（距 `6 > 3`，均严格内含）→ helper
   `Some(false)`、`HOLE FACE` 直径 2 成功、孔心 `(20,20,1)`（精确材料形心）、一次 revision、
   undo。
6. 边对分类（helper）：
   - Line–Line：交叉、端点接触、T 形、平行分离、共线重叠、共线分离、反向线段；
   - Line–Circle：割线、切线（`y=3`）、相离（`y=4`）、交点在段外（`x=10`）；
   - Line–Arc（上半圆 `r=3`）：割线过弧顶（true）、只过下半圆（false）、顶切线（true）、
     底切线在弧范围外（false）、线段端点碰弧端点（true）；反向绕向四分之一弧
     （`normal = −Z`）过象限 1（true）/象限 3（false）；
   - Circle–Circle：分离、内含、内切、外切、两交、同心等半径（重合 → true）、同心异半径
     （false）；
   - Arc–Arc 同圆：不相交象限（false）、共享端点（true）、扫角重叠（true）、弧对同圆整圆
     （true）；圆-弧：外切在弧端点 `(3,0)`（true）、相切点在弧范围外 `(0,−3)`（false）；
   - 两半圆弧拼整圆：sliver 内圆 `Some(false)`、内切内圆 `Some(true)`。
7. `None` 回退：`Unsupported` 边、倾斜圆（`normal = +X`）、零半径圆、空环，作为第一或第二
   参数均 `None`（由调用点 `unwrap_or_else` 回退采样）。
8. 既有 `hole_face_region` / `hole_face_loops` / `hole_face_selfintersect` / `hole_face_exact` /
   `hole_face_fit` / `hole_face_inside` / `hole_face` 全回归由主控复跑。静态核对：这些用例的
   拓扑夹具均为直线/方形环（`Line` 的精确点在环内与旧采样判定一致）或单环（`classify_outer_loop`
   在单环直接返回）、或“外方+内圆/同心圆”且圆严格在内/相交判定与旧采样一致；预期无断言需
   同步。若主控发现任何断言按新事实变化，按新事实同步且不放宽断言。

## 主控验证命令（本 lane 全部 NOT RUN）

```bash
cargo test -p cad-app hole_face_cross --locked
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
