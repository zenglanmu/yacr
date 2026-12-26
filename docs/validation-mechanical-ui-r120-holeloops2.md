# 第 120 轮机械设计域：`HOLE FACE` 单环自交校验（逐环多边形必须简单）

分支：`solidworks/r120-holeloops2`（工作树
`/home/zenglanmu/sources/rust/yacr-worktrees/r120-holeloops2`，基于 main `7da9d5e4c`，含第 119 轮
全部工作）。

**本 lane 的测试、编译、check、clippy、fmt 校验、前端测试/构建/tsc、截图与其余门禁脚本全部
NOT RUN**：只编辑了源码、测试与文档，所有验证由主控统一运行。运行事实全部 NOT VERIFIED。

## 范围与证据边界

- 仅补上第 119 轮记录的已知差距：**每个采样环（外环与每个内环）必须是简单多边形**；自交/
  折返/非相邻边端点接触 → `hole.face_loops`（可附 reason），零写入，发生在跨环拓扑校验之前、
  面积守卫/形心/孔圆校验/内核/事务之前。
- 已补差距：第 119 轮 `docs/validation-mechanical-ui-r119-holefaceloops.md` 的“已知边界”说明
  “不校验单个环的多边形自交”；本轮起单环自交/折返一律被拒。其余环采样、面积/形心公式、
  外环判定、内环校验、孔圆适配、诊断文案、事务/undo、`hole.applied`/`hole.thread` 逐字不变。
- 未改命令语法 / `HoleInput` / `CommandPayload` / `command_payload` / schema / `.ymodel` minor /
  i18n / 前端 / 任何参数定义；未改 `app_hole.rs`；未改 `app_hole/thread.rs`、payload 或任何
  同轮其它 lane 的文件。
- 契约测试仍是合成平面面夹具 + fake modeler（不链接真实内核）；无真实 GPU / 渲染 / 真机 /
  GUI 交互证据。曲边环按采样多边形（64 段圆 / 按扫角分段弧）做简单性判定。

## 简单性判定（`crates/cad-app/src/app_hole/face_region.rs`）

对每个环的采样 2D 多边形（环按 `face.loops` 顺序逐环检查，外环与每个内环都检查）：

- **非相邻边**（环 `n` 条边；边 `i` 与边 `j` 非相邻 = `j != i`、`j != i+1`、`j != i-1`
  (mod n)）不得相交。相交检测复用 `segments_intersect`：**含端点接触、T 形（顶点落在另一条
  边内部）、共线重叠、以及 `TOPOLOGY_EPSILON = 1e-9` 内的近接触**；全部算非法。重复顶点
  会使环上不同位置的边在该顶点相遇，非相邻边端点接触 → 非法。
- **相邻边**（共享一个环顶点）只允许在该共享顶点相接：不得共线重叠/折返（如
  `(0,0) -> (10,0) -> (4,0)` 里 `(4,0)` 落回前一条边 `(0,0)-(10,0)` 上；或原路反向重叠）。
  用 `adjacent_edges_overlap`：检查两个非共享端点是否落在对方线段上
  （`point_to_segment <= TOPOLOGY_EPSILON`，双向），覆盖同向重叠与 180° 折返。两非共享端点
  位于共享顶点异侧的**直线延续**（内角 180°、只共享顶点、不重叠）允许；它不产生重叠或
  折返。
- 零长边 / 连续重复点：`dedupe_ring` 已在采样阶段去除连续与首尾重合点（阈值 `1e-18` 平方
  距离）；若两个不同位置的点重合/近重合，相邻边重叠检查或非相邻边端点接触检查会拒绝。
  仅剩的连续重复点不会到达简单性检查。
- 判定函数：`ring_is_simple`（`n < 3` 返回 false，虽然采样/面积守卫已先行拦截）、
  `adjacent_edges_overlap`、`validate_ring_simplicity`。
- 违反 → `hole.face_loops: the face rings are not one outer loop with holes: <reason>`：
  - 外环自交 → reason `the outer loop self-intersects`；
  - 某内环自交 → reason `an inner loop self-intersects`。
  - 外/内标注：单环直接是外环；多环时，若自交环**严格包含其它每个环的每个顶点**
    （`point_strictly_inside`，复用既有严格包含）则视为外环，否则视为内环。若外环自交且
    恰好不严格包含某个伸出内环的顶点，reason 可能标成内环，但稳定码同为
    `hole.face_loops`（零写入）；合法夹具不会到达该歧义分支。

### 检查顺序（写清）

1. 采样/去重/`Unsupported` 处理，采样点非有限 → 既有 `hole.face_bounds`；
2. 逐环 `polygon_area_centroid`：采样不足/非有限/`|shoelace 面积| <= 1e-9` 零面积 →
   既有 `hole.face_bounds`（既有测试“共线零面积 → `hole.face_bounds`”保持）；
3. **逐环简单性** `validate_ring_simplicity` → 自交/折返/端点接触 → `hole.face_loops`
   （本轮新增，位于跨环拓扑校验之前）；
4. **跨环拓扑** `classify_outer_loop` → 唯一外环严格包含其余环、内环不越界/不交/不嵌套 →
   `hole.face_loops`（既有 reasons 逐字不变）；
5. 面积守卫（外环面积、内环 `A_in >= A_out - 1e-9`、材料面积 `<= 1e-9`、非有限）→
   既有 `hole.face_bounds`；
6. 区域形心、孔圆半径适配（`ensure_radius_fits`）→ 既有 `hole.face_bounds`；
7. 之后 `THROUGH` 距离、modeler、内核调用、事务、写入（全在拒绝之后）。

即：**退化（`hole.face_bounds`）→ 逐环简单性（`hole.face_loops`）→ 跨环拓扑（`hole.face_loops`
既有 reasons）→ 面积守卫/形心/孔圆校验（`hole.face_bounds`）**。

### 零面积蝴蝶结的顺序说明（重要事实校正）

- 对称蝴蝶结 `(0,0)-(10,0)-(0,8)-(10,8)` 的 shoelace 和恰为 0（`10*8 - 10*8 = 0`），
  它属于**零面积**；按既有顺序先命中 `polygon_area_centroid` 的零面积分支 →
  `hole.face_bounds: ... degenerate boundary loop with no finite area`（不是
  `hole.face_loops`）。
- 任务描述把 `(0,0)-(10,0)-(0,8)-(10,8)` 列为“非零面积蝴蝶结”与实际几何不符；非零面积自交
  用例改选 `(0,0)-(10,0)-(2,8)-(10,8)`（shoelace 和 16，面积 8；边 `(10,0)-(2,8)` 与
  `(10,8)-(0,0)` 真交叉）→ 通过退化检查 → 简单性拒绝 `hole.face_loops` reason
  `the outer loop self-intersects`。两种蝴蝶结分别由测试钉住。
- 同理，任一带零面积（或 |面积| <= 1e-9）的自交/折返环（即便是内环）仍先报
  `hole.face_bounds`；非零面积的自交/折返环报 `hole.face_loops`。

## 文件清单

- `crates/cad-app/src/app_hole/face_region.rs`（+91 行左右，745 行；新增
  `adjacent_edges_overlap`、`ring_is_simple`、`validate_ring_simplicity`，在 `from_face` 的
  面积/形心循环后、`classify_outer_loop` 前调用 `validate_ring_simplicity(&loops)?`；
  更新模块/函数文档。未拆新 helper 文件，未超 1000 行。）
- `crates/cad-app/src/tests/drawing/hole_face_selfintersect.rs`（新文件，9 项测试，423 行）。
- `crates/cad-app/src/tests/drawing/mod.rs`（注册 `mod hole_face_selfintersect;`，2 行含注释）。
- `docs/validation-mechanical-ui-r120-holeloops2.md`（本文件）。
- 未改 `hole_face_loops.rs` / `hole_face_region.rs`：既有夹具都是简单环或零面积环，与新校验
  不冲突，无需同步；未改 `app_hole.rs` / payload / 语法 / 前端 / 其它 hole 文件 / 约束 /
  assembly。

## 测试

### 新文件 `crates/cad-app/src/tests/drawing/hole_face_selfintersect.rs`

夹具：复制 `hole_face_loops.rs` 的最小 helper（`square`、`face_from_cycles`），新增
`top_face_with_loops`、`circle_loop`、`arc_loop` 与零写入断言 helper
（`expect_face_loops_refusal`、`expect_face_bounds_code`、`expect_face_bounds_radius`），
复用 `hole_face.rs` 的 `face_fixture`/`face_hole`/`face_of`/`top_face_mut`/`with_exact`/
`SHIFTED_SHELL` 与 `hole.rs` 的 `run_hole`/`select`/`stored_shell_id`。

1. `hole_face_refuses_a_nonzero_area_bowtie_outer_loop`：单环（无内环）外环
   `(0,0)-(10,0)-(2,8)-(10,8)`（面积 8，非零）→ `hole.face_loops` reason
   `the outer loop self-intersects`，revision/undo/实体数/存储 B-Rep/kernel 调用全不变。
2. `hole_face_keeps_face_bounds_for_a_zero_area_symmetric_bowtie`：单环对称蝴蝶结
   `(0,0)-(10,0)-(0,8)-(10,8)`（shoelace 0）→ `hole.face_bounds` 消息含
   `degenerate boundary loop with no finite area`，零写入（退化优先，既有顺序）。
3. `hole_face_refuses_a_self_intersecting_inner_loop`：外 40×40 方 + 内环非零面积蝴蝶结
   `(5,5)-(15,5)-(7,13)-(15,13)`（面积 8，四顶点严格在外环内）→ `hole.face_loops` reason
   `an inner loop self-intersects`，零写入。
4. `hole_face_refuses_a_fold_back_outer_loop`：外环
   `(0,0)-(10,0)-(4,0)-(10,4)-(0,4)`，相邻边 `(0,0)-(10,0)` 与 `(10,0)-(4,0)` 在
   `(10,0)` 相接并沿 `(4,0)-(10,0)` 重叠；shoelace 面积 28 非零 → `hole.face_loops` reason
   `the outer loop self-intersects`，零写入。
5. `hole_face_refuses_a_repeated_vertex_where_non_adjacent_edges_touch`：外环
   `(0,0)-(10,0)-(10,10)-(0,0)-(-10,10)-(-10,0)`，`v0 == v3 == (0,0)` 使非相邻边
   `(0,0)-(10,0)` 与 `(10,10)-(0,0)` 在重复顶点端点接触；面积 100 非零、相邻边无重叠
   （闭合竖边与底边在 `(0,0)` 直线延续）→ `hole.face_loops` reason
   `the outer loop self-intersects`，零写入。
6. `hole_face_still_accepts_two_simple_inner_loops`：外 40×40、内方 `[2,10]²` 与
   `[29,37]×[26,34]`（后者顺时针）→ 仍成功（`hole.applied`、revision +1、shell id 7、
   3 次 kernel 调用）。
7. `hole_face_keeps_face_bounds_for_a_simple_concentric_ring`：合法简单拓扑的同心环带
   （外 40×40、内 `[14,26]²`，形心 (20,20) 在内孔内）→ 仍 `hole.face_bounds`
   （radius 2.00），零写入。
8. `hole_face_keeps_face_bounds_for_the_concave_u_shape`：U 形凹单环（合法简单多边形，形心
   `(5, 53/12)` 在凹口）→ 仍 `hole.face_bounds`（radius 1.00），零写入。
9. `hole_face_accepts_sampled_circle_and_arc_loops`：两种曲边环夹具都在 unit box 顶面
   `z = 1` 上、圆心 `(0.5, 0.5)`、半径 `0.4`：
   - 单个 `BrepCurve::Circle`（采样 64 弦凸多边形）→ 通过简单性，成功（`hole.applied`、
     revision +1、shell id 7、3 次调用）；
   - 两条半圆 `BrepCurve::Arc`（`0 -> π` 与 `π -> 2π`，采样同一 64 弦简单多边形）→ 同样
     通过并成功。
   用以确认曲线环采样多边形不会被简单性检查误拒。

### 既有测试回归（由主控运行）

- `hole_face_loops.rs` 的 9 项：全部环都是简单环（两个不相交方、U 形外环、重叠/嵌套内环、
  贴边内环、两个内环成功、外环不先、同心环带、U 形凹面）→ 简单性通过，跨环 reason 与
  成功/`hole.face_bounds` 断言应保持不变。
- `hole_face_region.rs` 的共线零面积环（3 点全共线）仍先命中面积退化 → `hole.face_bounds`
  （消息 `no finite area`）；`Unsupported` 混合环仍在采样阶段 `hole.face_bounds`；其余矩形/
  L 形/内孔环带/撞环/同心/U 形/CBORE/CSINK 夹具都是简单多边形，断言应不变。
- `hole_face.rs` / `hole_face_features.rs` / `hole_thread.rs` / `hole_point*.rs` 的面夹具
  （unit box 顶面方环、斜平面平行四边形环、放置/反向环）都是简单环，断言应不变。
- 未改任何前端 / TS / TSX / i18n / schema / payload / 语法文件；无新增 `enum` / `namespace` /
  参数属性 / TS 中文硬编码；新 Rust 诊断 reason 均为英文。

## 验证（全部 NOT RUN）

主控请运行（顺序按依赖）：

```bash
cargo test -p cad-app hole_face_selfintersect --locked
cargo test -p cad-app hole_face_loops --locked
cargo test -p cad-app hole_face_region --locked
cargo test -p cad-app hole_face --locked
cargo check -p cad-app --all-targets --locked
cargo fmt --all -- --check
cargo clippy -p cad-app --all-targets --locked -- -D warnings
python3 scripts/check-file-size.py
python3 scripts/check-file-naming.py
```

以上在本 lane 全部 **NOT RUN**；`hole.face_loops` 运行时行为、测试通过数、clippy/fmt/文件大小
门禁结论均为 **NOT VERIFIED**。

## 已知边界与风险

- 简单性判定基于**采样多边形**（Line 精确；Circle 64 弦、Arc 按扫角分段）；曲边环的“简单”
  是采样折线意义上的简单，极小几何或边间距 `< TOPOLOGY_EPSILON = 1e-9` 会被保守拒绝（近接触
  算相交/重叠）。半径约小于 `1e-8` 的圆弧采样弦长会落入该容差量级，属已知保守边界。
- 零面积（`|shoelace| <= 1e-9`）的自交/折返环仍按既有退化顺序报 `hole.face_bounds`，不再
  细分自交 reason；这是有意保持的检查顺序（既有“共线零面积 → face_bounds”测试不放宽）。
- 相邻边的“直线延续”（内角 180°、只共享顶点、无重叠）是允许的；拒绝的是共线重叠、原路
  折返和近容差接触。相邻边零长/连续重复点在采样 `dedupe_ring` 已去除；非连续重复点按非相邻
  边端点接触处理。
- 多环原因标注使用“该自交环是否严格包含其它所有环的每个顶点”判定外/内；存在外环自交又
  不严格包含伸出内环顶点的病态输入时，reason 可能标成内环，但稳定码同为 `hole.face_loops`
  且零写入；不影响合法输入与既有跨环 reasons。
- 外环判定、内环校验、面积/形心公式、`ensure_radius_fits`、内核调用/写入路径未改；因此除
  新增的简单性拒绝分支外，合法输入的结果与第 119 轮逐字一致。
- 未运行任何 cargo/npm/门禁/截图命令（按 lane 约束）；上述验证与运行时都会由主控执行并
  回填证据。
