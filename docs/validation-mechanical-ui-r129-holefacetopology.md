# 第 129 轮机械设计域：`HOLE FACE` 单环简单性与内环嵌套改用精确曲线判定（Line/Circle/Arc；采样回退）

分支：`solidworks/r129-holefacetopology`（工作树
`/home/zenglanmu/sources/rust/yacr-worktrees/r129-holefacetopology`，基于 main `06462365c`，含第 128 轮
全部工作；`.ymodel` `FORMAT_MINOR` 不变）。

**本 lane 的测试、编译、check、clippy、fmt 校验、前端测试/构建/tsc、截图与其余门禁脚本全部
NOT RUN**：只编辑了源码、测试与文档，所有验证由主控统一运行。运行事实全部 NOT VERIFIED。

## 范围与证据边界

- 第 128 轮已精确化：跨环边相交（`face_intersect::exact_rings_intersect`）、外环/内环分类的
  严格包含顶点测试（`face_inside::exact_point_strictly_inside_loop`，作用于**采样顶点**）。
- 本轮（r129）精确化两处仍为采样多边形的拓扑检查：
  1. **单环简单性/自交**（`validate_ring_simplicity`）：新增
     `face_intersect::exact_ring_self_intersects(loop_: &BrepLoop, frame: &FaceFrame) -> Option<bool>`；
     `Some(false)` 跳过该环的采样 `ring_is_simple`，`Some(true)` 按既有消息拒绝，`None`
     （`Unsupported`/倾斜圆/退化/空环）保留采样检查。
  2. **内环嵌套**（`classify_outer_loop` 的 `nested`）：两处采样
     `point_strictly_inside(*vertex, &loops[...])` 改为既有
     `vertex_strictly_inside_ring(vertex, loops, sampled_loops, index, frame)`
     （`exact_point_strictly_inside_loop` + 采样回退）。
- **保留的采样检查**（未改）：`sample_loop` 采样点列（整圆 64 弦/按扫角比例/去重）、
  `sample_loop` 的最少 3 个不同点与 `Unsupported` 混合拒绝、`face_area` 前的零/非有限面积检查
  （在简单性之前，因此零面积对称领结仍为 `hole.face_bounds`）、中心材料归属（r124 精确 + 采样
  回退）、面积/形心（r121 精确 + 采样回退）、边界距离（r122 精确 + 采样回退）、跨环相交（r128
  精确 + 采样回退）、外环分类（r128 精确 + 采样回退）、孔圆适配、CBORE/CSINK 等。
- **不改**：跨环相交/外环分类/中心材料归属/面积形心/边界距离/孔圆适配；无 schema/minor/payload/
  前端/i18n/命令语法变化。

## 算法：`exact_ring_self_intersects`

- 用共享 `edge_to_2d` 把全部边投影到同一 2D 面帧（`FaceFrame`）；任一边不可转（`Unsupported`、
  映射法向不与面法向共线/反共线、半径非正/非有限、弧扫角非 proper、坐标非有限）→ `None`；
  空环 → `None`。
- **单边环**：`FullCircle` 或 proper `Arc`（或单线）→ `Some(false)`。`arc_angles` 保证弧 sweep
  落在 `(0, 2π)`，且 `sweep == 2π`（整圈）按 `ArcAngleIssue::NotProper` 拒绝、`edge_to_2d`
  返回 `None`；因此 `|sweep| > 2π + 1e-9` 的“回绕重复”分支是防御性的、经 `edge_to_2d` 不可达
  （`Arc` 的 sweep 是正扫角，不是有符号角）。
- **多边环**，遍历所有边对 `(i, j), i < j`：
  - 非相邻对（`j != i+1` 且非 `(i=0, j=n−1)`）：复用既有闭环曲线判据 `edges_intersect`
    （Line–Line 闭环段含端点/T 接触与共线重叠；Line–Circle/Arc 二次式根点在段内且弧扫角内；
    Circle/Arc–Circle/Arc 分离/内含/相切/两交点/重合弧扫角重叠；另加端点落在对方曲线上的
    覆盖测试）→ 有交点即 `Some(true)`。
  - 相邻对：合法接触点 = 两边**共同端点**（`common_endpoints`，两边端点两两距离 ≤ 1e-9；
    整圆无端点；两个半圆/直径+半圆共享两个端点是合法的）。若共同端点集合为空，则任何交点都算
    自交（`edges_intersect`）；否则用 `edges_intersect_away_from`：任一线段/弧端点落在对方曲线
    上且距所有共同端点 > 1e-9、任一解析交点（`segment_segment_points`/`line_circle_points`/
    `circle_circle_points`）距所有共同端点 > 1e-9，或两面圆/弧同圆同半径时存在**正长度**角区间
    重叠（`coincident_circles_overlap_beyond`：端点严格落在对方开扫角内，或相同扫角时中点
    在对方开扫角内；整圆与任何同圆曲线重叠）→ `Some(true)`。
  - 容差：`INTERSECT_EPSILON` 绝对值 `1e-9`；角度比较 `1e-9 / radius`，线段参数 `1e-9 / length`
    （与 r128 精确相交一致）。
- 无任何边对相交且无非法相邻接触 → `Some(false)`。
- 判定作用于曲线本身（不是采样多边形）。

## `face_region.rs` 接入与错误消息映射

- `validate_ring_simplicity(loops, sampled_loops, frame)`：对每个环调用
  `exact_ring_self_intersects(sampled_loops[index], &frame)`。
  - `Some(true)` → 既有拒绝：`hole.face_loops` +
    `the face rings are not one outer loop with holes: the outer loop self-intersects` 或
    `... an inner loop self-intersects`（outer/inner 选择仍用原有“唯一环或严格包含其它环的采样
    顶点”的采样判定，消息逐字不变）。
  - `Some(false)` → 跳过该环的采样 `ring_is_simple`（曲线环采样可能误报），其它采样检查保留。
  - `None` → 保留既有采样 `ring_is_simple`（`segments_intersect` / `adjacent_edges_overlap`
    的 `TOPOLOGY_EPSILON = 1e-9` 规则）。
  - `validate_ring_simplicity` 内部只有“自交/简单性”这一项检查；顶点去重/最少三点/退化面积都在
    此函数之前（`sample_loop`、面积检查），未改。
- `classify_outer_loop` 嵌套：`nested` 改为
  `vertex_strictly_inside_ring(*vertex, loops, sampled_loops, inner, frame)` 或对 `other` 的
  对称调用；任一侧有采样顶点严格落在对方真实曲线内 → 既有拒绝 `hole.face_loops` +
  `... an inner loop is nested inside another inner loop`（逐字不变）。
- 既有消息/码全部不变（`hole.face_loops`、`hole.face_bounds`、`hole.face_empty`、
  `hole.applied`）。

## 本次文件

- `crates/cad-app/src/app_hole/face_intersect.rs`：新增 `push_unique`、
  `segment_segment_points`、`line_circle_points`、`circle_circle_points`、
  `angle_strictly_in_arc_span`、`coincident_circles_overlap_beyond`、
  `analytic_intersection_points`、`common_endpoints`、`edges_intersect_away_from`、
  `exact_ring_self_intersects`；既有 `exact_rings_intersect`/`edges_intersect` 行为不动。
- `crates/cad-app/src/app_hole/face_region.rs`：`validate_ring_simplicity` 接入精确自交；
  `classify_outer_loop` 的 `nested` 改用 `vertex_strictly_inside_ring`；模块/函数文档同步。
- `crates/cad-app/src/app_hole/face_inside.rs`、`face_distance.rs`：仅模块文档同步（不改行为）。
- `crates/cad-app/src/tests/drawing/hole_face_topology.rs`（新）：helper 单测 + 端到端契约。
- `crates/cad-app/src/tests/drawing/mod.rs`：注册 `hole_face_topology`。
- `crates/cad-app/src/tests/drawing/hole_face_exact.rs`、`hole_face_inside.rs`、
  `hole_face_selfintersect.rs`：仅头注释同步（断言未放宽/未改）。
- 本文件。

## 新增测试（`hole_face_topology.rs`）

1. `exact_ring_self_intersects_accepts_simple_line_and_arc_loops`：正方线环、线+半圆（共享两
   端点）、两线+两半圆 slot、单整圆、单弧、相邻线-弧仅共享端点 → 全部 `Some(false)`。
2. `exact_ring_self_intersects_refuses_crossing_and_overlapping_loops`：领结（非相邻线交叉）、
   共线折返、重复顶点/非相邻接触、相邻线-弧第二交点（直线端点落在弧内部）、两弧第二交点
   → `Some(true)`。
3. `exact_ring_self_intersects_falls_back_on_unsupported_edges`：单 `Unsupported` 边环、
   含 `Unsupported` 的混合环 → `None`。
4. `hole_face_refuses_a_self_intersecting_curve_loop_end_to_end`：曲线自交环（非零面积）→
   `hole.face_loops` + `the outer loop self-intersects`，零写入、无内核调用。
5. `hole_face_accepts_the_simple_circle_sliver_ring`：r128 圆 sliver（外圆 r10 (20,20)、内圆
   r4.995 中心距 5 方向 π/64）→ 应用成功（1 revision、SHIFTED_SHELL、3 次内核调用）。
6. `hole_face_refuses_nested_circular_inner_loops_and_accepts_disjoint_ones`：外圆 r10 (20,20)
   + 内圆 A r4 (20,25) + 内圆 B r1 (20,27)（B 在 A 内）→ `hole.face_loops` +
   `an inner loop is nested inside another inner loop`，零写入；另两不相交内圆（A r2 (15,20)、
   B r1 (25,20)）成功（回归，确认精确嵌套不会误拒）。

## 主控验证命令（本 lane 全部 NOT RUN，由主控执行）

```bash
cargo check -p cad-app --all-targets --locked
cargo test -p cad-app --lib hole_face_topology --locked
cargo test -p cad-app --lib hole_face --locked
cargo test -p cad-app --lib --locked
cargo clippy -p cad-app --all-targets --locked -- -D warnings
cargo fmt --all -- --check
python3 scripts/check-file-size.py
python3 scripts/check-file-naming.py
python3 scripts/check-architecture.py
python3 scripts/check-i18n.py
```

## 边界与风险

- 采样回退边界不变：`Unsupported`/倾斜圆/退化环仍走采样 `ring_is_simple` /
  `point_strictly_inside`。
- 相邻边合法接触定义为“共同端点”（两曲线端点重合，最多两个）；半圆+直径、两段半圆这类共享
  两个端点的合法闭环不被误判。
- 精确自交在 `Some(false)` 时跳过采样检查：若采样环因采样伪影自交而真实曲线简单，现在接受
  （符合“作用于曲线本身”的要求）；若真实曲线自交，`Some(true)` 仍拒绝。
- 单弧 sweep 由 `arc_angles` 归一化到 `(0, 2π)`，整圈弧不可由 `edge_to_2d` 表示（返回 `None`，
  回退采样/在采样点列上拒绝），未见 `sweep > 2π` 的可达路径（仅为防御分支）。
- 容差 1e-9 与 r128 精确相交/采样拓扑一致；极小几何/近相切依赖浮点容差，属既有精度边界。
- 本轮无 schema/minor/payload/前端/i18n 变化；`.ymodel` 格式不变。
- 本 lane 未运行任何构建/测试/截图；上述结论均为源码与测试夹具层面的设计事实，运行结果由主控
  验证后更新。
