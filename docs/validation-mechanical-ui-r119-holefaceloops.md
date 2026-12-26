# 第 119 轮机械设计域：`HOLE FACE` 环拓扑校验（唯一外环 + 内环不交、不嵌套）

分支：`solidworks/r119-holefaceloops`（工作树
`/home/zenglanmu/sources/rust/yacr-worktrees/r119-holefaceloops`，基于 main
`88ea9560d`，含第 118 轮全部工作）。

**本 lane 的测试、编译、check、clippy、fmt 校验、前端测试/构建/tsc、截图与其余门禁脚本全部
NOT RUN**：只编辑了源码、测试与文档，所有验证由主控统一运行。运行事实全部 NOT VERIFIED。

## 范围与证据边界

- 仅改 `HOLE FACE` 的**环分类/校验**：不再取“`|A|` 最大环”当外环，改为**拓扑判定**
  （唯一严格包含其它所有环的外环 + 内环严格在内、边不交、两两不交、不嵌套）；拓扑非法返回
  新稳定码 `hole.face_loops`，零写入。其余面积/形心公式、孔半径适配、`CBORE`/`CSINK`、
  调用序列、写入、事务/undo、outcome、诊断消息（`hole.applied`/`hole.thread` 等）逐字不变。
- 未改命令语法 / `HoleInput` / `CommandPayload` / `command_payload` / schema / `.ymodel` minor /
  i18n / 前端 / 任何参数定义。`HOLE <x> <y> ...`、`HOLE POINT ...`、显式形式行为不变。
- 未改面选择/平面/空面/CBORE/CSINK/线程等既有拒绝码；未改 `Unsupported` 环语义：
  仅 `Unsupported` 且无采样点 → 跳过环（所有环都被跳过 → `hole.face_empty`）；
  `Unsupported` 与可采样几何混合 → `hole.face_bounds`（沿用）。环采样/去重/退化环判定的
  `hole.face_bounds` 语义沿用。
- 契约测试仍是合成平面面夹具 + fake modeler（不链接真实内核）；无真实 GPU / 渲染 / 真机 /
  GUI 交互证据。曲边环按采样多边形（64 段圆 / 按扫角分段弧）处理，拓扑判定作用于采样多边形。

## 环拓扑算法（`crates/cad-app/src/app_hole/face_region.rs`）

流程（`FaceRegion::from_face`）：

1. 每个 `BrepLoop` 采样成闭合世界点列（既有采样、去重、`Unsupported` 处理逐字不变），映射到
   面平面 2D 帧；每环先算 shoelace 面积/形心；**退化环检查在前**：
   - 采样后少于 3 个不同点 → 既有 `hole.face_bounds`（`sample_loop`）；
   - 任一采样点非有限 → 既有 `hole.face_bounds`；
   - `|shoelace 面积| ≤ 1e-9`（常量 `AREA_EPSILON`，由 1e-15 调为 1e-9）或面积/形心非有限 →
     既有 `hole.face_bounds`（消息 `... degenerate boundary loop with no finite area`）。
   退化环沿用既有 `hole.face_bounds`，优先于拓扑判定（旧测试“共线零面积 → `hole.face_bounds`”
   保持）。
2. **外环判定**（`classify_outer_loop`）：
   - 只有一个环 → 它就是外环（无内环，不要求任何包含关系；因此单个凹面环仍是合法拓扑）。
   - 多个环：对每个候选环 `candidate`，要求它**严格包含**其它每个环的**每个顶点**
     （`point_strictly_inside`：点在环内且到该环所有边距离 `> TOPOLOGY_EPSILON = 1e-9`；
     边界上的点、顶点、近边界点都不算严格在内）。恰好一个候选 → 该环为外环；
     0 个候选 → `hole.face_loops` reason `no ring contains the others`；
     多个候选 → `hole.face_loops` reason `more than one ring contains the others`。
   - 注意：内环有一个顶点伸出/落在边界上时，外环本身不满足“严格包含所有其它环顶点”，
     结果是 0 个候选 → 同样 `hole.face_loops`（reason 为 `no ring contains the others`；
     测试 2/6 钉住该实际 reason）。
3. **内环校验**（每个非外环）：
   - (a) 其所有顶点严格在外环内；违反 → `hole.face_loops`
     reason `an inner loop is not strictly inside the outer loop`；
   - (b) 其任一边与外环任一边**不相交**：
     `segments_intersect` 判定**闭线段**相交——真交叉、端点接触、共享端点、共线重叠、
     以及 `TOPOLOGY_EPSILON` 内的近接触都算相交（保守拒绝）；违反 →
     `hole.face_loops` reason `an inner loop crosses the outer loop`；
   - (c) 两两内环：边不相交（含端点/共线）→ reason `inner loops overlap`；
     且任一内环不得包含另一内环的顶点（双向检查，严格在内）→ reason
     `an inner loop is nested inside another inner loop`（岛中岛一律拒）。
   - 线段相交用定向数（`orient` 叉积）判真交叉，再加端点/近端点距离兜底；包围盒先做带
     容差的快速排除。
4. **面积校验**（拓扑通过之后，沿用既有 `hole.face_bounds` 语义）：
   - `A_out = |area(outer)|`，`A_in = |area(inner)|`；
   - `A_out ≤ 1e-9` → `hole.face_bounds`；
   - 任一内环 `A_in ≥ A_out − 1e-9` → `hole.face_bounds`（消息 `encloses no finite area`）；
   - `A_out − Σ A_in ≤ 1e-9` 或非有限 → `hole.face_bounds`。
5. 之后公式**不变**（只是外环/内环来自校验后的分类，而非最大 `|A|`）：

```text
A_out = |signed_area(outer)|,  A_in_i = |signed_area(inner_i)|
C = (A_out · C_outer − Σ A_in_i · C_inner_i) / (A_out − Σ A_in_i)
```

   `C_i` 仍是 shoelace 多边形形心，`A_i` 仍取绝对值（绕向无关）；世界中心
   `origin + u·x + v·y`；曲线环仍是采样多边形的精确面积/形心（弦高近似）。
6. 之后 `ensure_radius_fits` **不变**：`r = max(主孔/2, CBORE/2, CSINK 口径/2)`；中心须在外环内、
   所有内环外（奇偶 point-in-polygon），到所有环所有边距离 `≥ r − 1e-9`；不满足 →
   `hole.face_bounds: the hole (radius {r:.2}) does not fit inside the face boundary`。半径
   非有限/非正也仍按 `hole.face_bounds` 守卫。
7. 以上全部发生在任何 `THROUGH` 距离计算、modeler 查找/忙碌检查、内核调用与事务之前：
   `hole.face_loops` 拒绝时 revision 不变、无 undo、实体数不变、目标 B-Rep 不变、无 kernel 调用。

### 两码分工

- **拓扑非法 → `hole.face_loops`**：`hole.face_loops: the face rings are not one outer loop
  with holes`（可附上述 reason）。覆盖：两个互不包含的环、内环部分伸出/顶点在边界、内环边
  穿外环边、两内环相交/重叠、内环嵌套岛、两个及以上外环候选。
- **退化/面积/几何放不下 → `hole.face_bounds`**：零/非有限/共线面积、`A_in ≥ A_out − 1e-9`、
  `A_out − ΣA_in ≤ 1e-9`、半径非有限、中心不在材料内（凹面形心在材料外 / 同心环带形心在
  内孔内）、孔圆距任一边 < `r − 1e-9`、`Unsupported` 混合环、`Unsupported` 与采样几何并存等。
- 选择/平面/空面/CBORE/CSINK/线程等其它码不变。
- 判序：先退化环 `hole.face_bounds` → 再拓扑 `hole.face_loops` → 再面积 `hole.face_bounds` →
  再半径适配 `hole.face_bounds`。

## 行为变更（相对第 118 轮）

- 旧逻辑“`|A|` 最大环为外环、其余一律扣减”被拓扑校验取代：**非法嵌套/重叠/两不相交环/
  内环伸出或贴边不再被当作孔扣减**，而是 `hole.face_loops` 零写入。
- 既有测试夹具“内环与外环完全重合（unit 方 + 相同 unit 方）”原先断言 `hole.face_bounds`
  （消息 `encloses no finite area`，因为相减后材料面积为 0）；新逻辑在面积相减前先判拓扑
  （两相同环互不严格包含 → 0 个外环候选），现在断言 **`hole.face_loops`**
  （reason `no ring contains the others`），仍保持 revision/undo/B-Rep/无 kernel 的零写入断言
  不放宽。该夹具已从 `hole_face_region.rs` 的退化面积测试移到新测试
  `hole_face_refuses_an_inner_loop_equal_to_the_outer_loop_with_face_loops`。
- `AREA_EPSILON` 由 `1e-15` 调为 `1e-9`；新增每内环 `A_in ≥ A_out − 1e-9` 守卫；新增
  `TOPOLOGY_EPSILON = 1e-9`。合法的大尺寸环夹具面积远大于阈值，不受影响。
- 合法面的结果（中心、半径校验、调用序列、写入、undo、诊断）逐字不变；绕向仍无关；
  环在 `face.loops` 中的顺序不再影响外环选择（测试 8 把外环放最后仍成功）。

## 测试

### 新文件 `crates/cad-app/src/tests/drawing/hole_face_loops.rs`（9 项，注册于
`tests/drawing/mod.rs`）

夹具：复制 `hole_face_region.rs` 的最小 helper（`square`、`face_from_cycles`、
`face_with_loop_order`、独立 shoelace 面积/形心/区域形心、零写入断言 helper），复用
`hole_face.rs` 的 `face_fixture`/`face_hole`/`face_of`/`SHIFTED_SHELL` 与 `hole.rs` 的
`run_hole`/`select`/`stored_shell_id`。

1. `hole_face_refuses_two_disjoint_rings_with_face_loops`：两个 10×10 正方形
   `[0,10]²`、`[20,30]×[0,10]`，互不包含 → `hole.face_loops`（reason `no ring contains the
   others`），revision / undo / 实体数 / B-Rep / kernel 调用全不变。
2. `hole_face_refuses_an_inner_loop_that_protrudes_outside_the_outer_loop`：外 40×40、内 15×15
   位于 `[30,45]²`（两角在外）→ `hole.face_loops` 零写入。
3. `hole_face_refuses_an_inner_loop_edge_that_crosses_the_outer_loop`：U 形外环
   `(0,0)-(10,0)-(10,10)-(7,10)-(7,3)-(3,3)-(3,10)-(0,10)` 与桥接内矩形 `[1,9]×[5,6]`；
   内矩形四顶点都严格在 U 形材料内（外环候选成立），但上下边横穿凹口壁 → 精确命中边相交分支，
   reason `an inner loop crosses the outer loop` 零写入。
4. `hole_face_refuses_two_overlapping_inner_loops`：外 40×40，内方 `[5,15]²` 与 `[10,20]²`
   重叠 → `hole.face_loops` reason `inner loops overlap` 零写入。
5. `hole_face_refuses_a_nested_inner_loop`：外 40×40，内方 `[5,25]²` 内含 `[10,15]²`
   （岛中岛）→ `hole.face_loops` reason `an inner loop is nested inside another inner loop`
   零写入。
6. `hole_face_refuses_an_inner_loop_vertex_on_the_outer_edge`：外 40×40，内方 `[30,40]²`
   的顶点落在外边 x=40 与外角 (40,40) → `hole.face_loops`（reason
   `no ring contains the others`）零写入。
7. `hole_face_accepts_two_inner_loops_and_uses_the_area_centroid`：外 40×40，两个 8×8 内孔
   `[2,10]²`（心 (6,6)）与 `[29,37]×[26,34]`（心 (33,30)，**顺时针**钉住绕向无关）；
   独立 shoelace 断言材料形心 `(461/23, 464/23)`（≠ 外环中心 (20,20)）→ 成功、3 次调用、
   shell id 7、`hole.applied`、变换 origin = 该形心、内法向 (0,0,−1)。
8. `hole_face_accepts_inner_loops_when_the_outer_loop_is_not_first`：同一几何，`face.loops`
   顺序 `[内A, 内B, 外]`（外环最后），仍成功且孔心与测试 7 相同（包含关系判定而非 `|A|`
   或顺序）。
9. `hole_face_keeps_face_bounds_for_the_concentric_ring_and_concave_face`：合法拓扑的同心环带
   （外 40×40、内 `[14,26]²`，形心 (20,20) 在内孔内）→ 仍 `hole.face_bounds`（radius 2.00）；
   单环 U 形凹面（合法单环拓扑，形心在凹口）→ 仍 `hole.face_bounds`（radius 1.00）；均零写入。

### 既有测试同步与回归

- `crates/cad-app/src/tests/drawing/hole_face_region.rs`：
  - 新增 helper `expect_face_loops_code`（与 `expect_face_bounds_code` 同级的零写入断言）；
  - 把“内环与外环重合”夹具改为新测试
    `hole_face_refuses_an_inner_loop_equal_to_the_outer_loop_with_face_loops`（断言
    `hole.face_loops` + `no ring contains the others` + 零写入）；
  - 其余 8 项（矩形/L 形形心、偏置内孔环带成功、撞内环/越外环、同心环带形心在内环、
    U 形凹面、CBORE/CSINK 最大半径、共线零面积 + `Unsupported` 混合环）断言不变。
- 既有 `hole_face.rs` / `hole_face_features.rs` / `hole_thread.rs` / `hole_point*.rs` 的夹具
  都是单环面或合法偏置环带，拓扑校验通过，未改其断言（未修改这些测试文件）。
- 未改任何前端/TS/i18n/schema/payload/语法文件；无新增 `enum`/`namespace`/参数属性/中文硬编码
  TS 代码。

## 验证（全部 NOT RUN）

主控请运行（顺序按依赖）：

```bash
cargo test -p cad-app hole_face_loops --locked
cargo test -p cad-app hole_face_region --locked
cargo test -p cad-app hole_face --locked
cargo fmt --all -- --check
cargo clippy -p cad-app --all-targets --locked -- -D warnings
python3 scripts/check-file-size.py
```

以上在本 lane 全部 **NOT RUN**；`hole.face_loops` 运行时行为、测试通过数、clippy/fmt 结论均为
**NOT VERIFIED**。

## 已知边界与风险

- 拓扑校验基于**采样多边形**（Line 精确；Circle 64 弦、Arc 按扫角分段）：曲边环的包含/相交/
  嵌套判定按采样折线，极小几何或贴边（< 1e-9）会被保守拒绝。
- 不校验单个环的多边形自交（既有差距）：环内自交/扭曲环只受 shoelace 面积与采样点检查约束；
  跨环的共享顶点、接触、穿过、共线重叠、嵌套一律由拓扑判定拒绝。
- 外环判定要求严格包含所有其它环的每个顶点；对凹外环，内环顶点全在材料内但边跨越凹口的情况
  由边相交校验拒绝（测试 3）。内环部分伸出/贴边时 reason 是通用的
  `no ring contains the others`（外环候选失败），而非更具体的“内环越界”，但稳定码同为
  `hole.face_loops`。
- 面积阈值由 1e-15 提高到 1e-9、新增 `A_in ≥ A_out − 1e-9` 守卫；单位级/数十单位级夹具不受
  影响，亚 1e-9 面积的极小面会被 `hole.face_bounds` 拒绝。
- 孔圆适配（`ensure_radius_fits`）与孔几何/写入路径未变；除了环分类改为校验后的外环，
  合法输入的结果与第 118 轮逐字一致。
- 既有 `hole_face_region.rs` 的“重合内环”夹具由 `hole.face_bounds` 改为 `hole.face_loops`
  是**有意行为变更**（拓扑先于面积），零写入断言保持不放宽。
