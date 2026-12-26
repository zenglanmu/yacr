# 第 116 轮机械设计域：`HOLE FACE` 面积形心 + 孔圆完全落在面内校验

分支：`solidworks/r116-holeface`（工作树
`/home/zenglanmu/sources/rust/yacr-worktrees/r116-holeface`，基于 main
`1c811a859`，含第 115 轮全部工作）。

**本 lane 的测试、编译、check、clippy、fmt 校验、前端测试/构建/tsc、截图与其余门禁脚本全部
NOT RUN**：只编辑了源码、测试与文档，所有验证由主控统一运行。运行事实全部 NOT VERIFIED。

## 范围与证据边界

- 仅改 `HOLE FACE` 语义：孔中心从“平面 B-Rep 面边界取样点平均（形心）”改为**面区域面积形心**，
  并新增**孔圆完全落在面区域内**的校验；不通过时返回 `hole.face_bounds`，零写入。
- 未改命令语法 / `HoleInput` / `CommandPayload` / `command_payload` / schema / `.ymodel` minor /
  i18n / 前端 / 任何参数定义。`HOLE <x> <y> ...`、`HOLE POINT ...` 行为不变。
- 未改所选平面面的既有选择校验/拒绝码：非面/多面/无环/外文档/实例路径/非精确 B-Rep →
  既有 `hole.face_selection`；曲面 → `hole.face_plane`；无边界点（无环或环只有不可采样曲线）→
  既有 `hole.face_empty`；`point+face` 冲突 → `hole.invalid_payload`；CBORE/CSINK 校验与
  `hole.counterbore_*` / `hole.countersink_*` / `hole.counterbore_csink` 不变。
- 其余孔几何（法向/内向、`THROUGH` 投影距离、盲孔深度、CBORE/CSINK 局部框与减法顺序、
  实体写入、事务/undo、outcome、诊断消息、`hole.applied`）逐字沿用既有实现；只替换中心点并新增
  半径适配校验。
- 契约测试是合成的平面面夹具 + fake modeler（不链接真实内核）；无真实 GPU / 渲染 / 真机 /
  GUI 交互证据。曲面/弧边按采样多边形近似，不是解析积分证据。

## 面积形心（`crates/cad-app/src/app_hole/face_region.rs`）

### 1. 边界采样

对所选平面 `BrepFace` 的每个 `BrepLoop` 按环方向采样成闭合世界空间折线（先按局部坐标取样，
再经 `placement.apply` 映射到世界）：

- `Line { start, .. }`：贡献 `start`（下一条曲线的 `start` 补上终点，与 tessellator
  `sample_loop` 一致）。
- `Circle { center, normal, u_dir, radius }`：固定 **64 段**弦（`t = 2π*i/64`），
  平面帧 `(u, v)` 由 `normal` 与 `u_dir` 构造（与 tessellator `frame_from` 一致）。
- `Arc { center, normal, u_dir, radius, start, end }`：按弧正常方向计算逆时针扫角
  `sweep ∈ (0, 2π)`，段数 `ceil(64 * sweep / 2π)`（至少 1）；贡献 `start` 与中间采样点，
  终点由下一条曲线贡献（与 tessellator 相同）。
- `Unsupported { .. }`：若该环还有其他可采样点 → `hole.face_bounds`（无法可靠界定区域）；
  若整环没有任何采样点 → 跳过该环；所有环都被跳过 → 既有 `hole.face_empty`。
- 环内相邻重复点（距离² ≤ `1e-18`）及首尾重复点被去重（同 tessellator 的 `dedupe_ring`）。
  去重后少于 3 个不同点的环 → `hole.face_bounds`。

平面 2D 帧：由外法向 `outward`（placement 映射后的面法向，`face.reversed` 时取反，已在调用方
归一化）以 `preferred_x = (1,0,0)` 构造 `(u, v)` 右手系（法向平行于 `(1,0,0)` 时回退到
`(0,1,0)`）；原点取第一条环的首个世界点；所有世界点投影为
`[dot(p − origin, u), dot(p − origin, v)]`。

### 2. 面积与形心公式

对每个环（闭合点列 `p_0 … p_{n−1}`，`n ≥ 3`）：

```text
twice_area = Σ_{i=0}^{n-1} (x_i·y_{i+1} − x_{i+1}·y_i)       （下标模 n）
A_i        = twice_area / 2                                   （有符号面积）
C_i.x      = (1 / (6·A_i)) · Σ (x_i + x_{i+1}) · (x_i·y_{i+1} − x_{i+1}·y_i)
C_i.y      = (1 / (6·A_i)) · Σ (y_i + y_{i+1}) · (x_i·y_{i+1} − x_{i+1}·y_i)
```

- 以 **`|A_i|` 最大的环**为外环（与 tessellator 对平面面 `outer = largest |ring_area|` 的
  分类一致；不按绕向）。其余环作为内环（孔环）扣减。
- 每个环使用 **`|A_i|`**（与绕向无关；绕向相反的环仍得同一 `C_i`，因为 `C_i` 的分子分母
  同时变号而抵消）。
- 总面积与区域形心：

```text
A_out = |A_outer|
A_in  = Σ_{inner} |A_inner|
A     = A_out − A_in
C     = (A_out·C_outer − Σ A_inner·C_inner) / A          （逐分量）
```

- 外方 40×40、内方 6×6 位于 `[30,36]²` 的测试：`A_out = 1600`, `C_out = (20,20)`,
  `A_in = 36`, `C_in = (33,33)` → `C = (7703/391, 7703/391) ≈ (19.7008, 19.7008)`。
- 若某环 `|A_i| ≤ 1e-15`（退化/共线）、面积/加权和非有限、`A ≤ 1e-15`（内环总面积等于或
  超过外环、无材料面积）、或形心/世界形心非有限 → `hole.face_bounds`（消息按具体原因：
  `the selected face has a degenerate boundary loop with no finite area` /
  `the selected face boundary encloses no finite area` /
  `the selected face boundary has no finite area centroid` 等）。
- 世界坐标：`world = origin + u·C.x + v·C.y`，经有限性检查后作为孔中心（替换旧的平均点；
  `z` 与旧实现一样随平面位置自然得到）。
- 消息仍使用既有 `hole.applied` 文本与 `"face centroid"` 字样（`HOLE FACE` 分支的中心参数
  来源唯一变化为上述面积形心）。

### 3. 采样/近似边界

- 直线边界：面积为精确多边形值、形心精确。
- 圆/弧边界：`Circle` 64 段弦、`Arc` 按扫角比例段数；形心/面积是对**该采样多边形**的精确值，
  是真实曲边区域的弦高近似（与 tessellator 对弧边界标注近似一致；圆形孔环在对称情况下
  形心仍精确等于圆心，因为正多边形形心与圆心重合）。
- 没有做弧的解析面积/形心积分；改变采样密度会微调曲边形心/面积。

## 孔圆完全落在面内校验

在校验完面选择并算出面积形心 `c`（`FaceHoleGeometry.region`）后、任何 `THROUGH` 距离计算或
内核调用/事务之前（`app_hole.rs` 的 `FACE` 分支）：

```text
r = max(input.diameter/2,
        counterbore.diameter/2  （若存在 CBORE）,
        countersink.diameter/2  （若存在 CSINK，取锥口最大半径）)
```

- 采用**最大刀具半径**：沉孔/锥孔的口径比主孔更大，因此面内适配按最宽刀具判定，避免
  CBORE/CSINK 轮廓越出边界。`features` 已由共享 `validate_features` 校验为有限正半径。
- **区域归属（奇偶规则 point-in-polygon）**：
  - `c` 必须在外环多边形内部；
  - `c` 必须在**所有内环之外**（若 `c` 落在外环内但落在某内环内，形心位于材料之外 → 拒绝）。
  - 注意：即使 `c` 到边界距离 ≥ `r`，凹陷面/环带的 `c` 仍可能不在材料内，故 membership
    检查是必需的（测试 7/8）。
- **边界净距**：对每个环的每条闭合边（含曲线采样的折线边），计算
  `d_i = distance(c, segment(p_i, p_{i+1}))`；要求
  `d_i ≥ r − 1e-9`（`DISTANCE_EPSILON = 1e-9`）。任一边 `d_i < r − 1e-9` 或非有限 → 拒绝。
- 拒绝统一为：

```text
hole.face_bounds: the hole (radius {r:.2}) does not fit inside the face boundary
```

  发生在任何内核调用/写入前：revision 不变、无 undo、目标实体 B-Rep 不变、无 kernel 调用。
- 边界上视为不通过（距离为 0 < r − eps，对正常正半径必然拒绝）；半径非有限/非正在此处也按
  `hole.face_bounds` 守卫（上游 `hole.diameter` 已先拒绝）。
- 通过后：中心使用 `c`（`x,y,z`）；`inward`、深度、CBORE/CSINK 创建/顺序、`commit_hole_body`
  逐字沿用；一条事务/一步撤销与既有相同。

### 拒绝码一览（`FACE`）

| 条件 | 码 |
|---|---|
| 选择不是恰一个平面精确实体的面（既有） | `hole.face_selection` |
| 面非平面（既有） | `hole.face_plane` |
| 面没有任何可采样边界点（既有） | `hole.face_empty` |
| 面边界退化/零面积/非有限/不支持曲线混采样/环点不足 3 个（**新**，统一 `hole.face_bounds`） | `hole.face_bounds` |
| 孔中心不在材料内（外环外或内环内）（**新**） | `hole.face_bounds` |
| 孔圆（含 CBORE/CSINK 最大半径）距任一边界边 < `r − 1e-9`（**新**） | `hole.face_bounds` |
| 其它（直径/深度/特征尺寸/距离/模型器/忙碌/Viewer 等，既有） | 既有码不变 |

## 代码放置（行数）

- `crates/cad-app/src/app_hole.rs`（804 行）：模块文档更新（新语义/公式/拒绝码）；
  `mod face_region;`；`FaceHoleGeometry` 增加 `region`；删除旧 `face_centroid`；
  `hole_face_selection` 调用 `FaceRegion::from_face`；`FACE` 分支计算最大刀具半径并调用
  `ensure_radius_fits`。其余代码不变。
- `crates/cad-app/src/app_hole/face_region.rs`（490 行，新增）：环采样、2D 平面帧、
  shoelace 面积/形心、内外环扣减、point-in-polygon、点到边距离与 `ensure_radius_fits`。
- `crates/cad-app/src/tests/drawing/hole_face_region.rs`（551 行，新增）。
- `crates/cad-app/src/tests/drawing/mod.rs`：注册 `mod hole_face_region;`（+2 行注释+声明）。
- `docs/validation-mechanical-ui-r116-holeface.md`（本文件）。

## 测试（新 `hole_face_region.rs`，9 项）

夹具：复用 `exact_target(BODY)` 的 unit-box 精确体，经 `with_exact` + `top_face_mut` 替换顶面
（面 id 1）的平面/环，由 `plane_face` 生成直线环；fake modeler 记录 `FaceHoleCall`
（`Extrude`/`Transform`/`Subtract`），与既有 `hole_face.rs` 同一方式。

1. `hole_face_uses_the_area_centroid_of_a_rectangular_face`：4×2 矩形面 → 中心
   `(2,1,1)`，半径 0.2/深度 0.5；断言 3 次 kernel 调用、`hole.applied` 含
   `face-normal`/`face centroid`、revision +1、实体数不变、目标 B-Rep 原位替换
   （shell id 7）、subtract 左操作数为目标体/右为变换后刀具、一步 undo 恢复 shell id 0。
2. `hole_face_center_is_the_polygon_area_centroid_not_the_boundary_sample_average`：
   L 形面 `(0,0)-(4,0)-(4,2)-(2,2)-(2,4)-(0,4)`；测试内用 shoelace 独立算
   `(5/3,5/3)`，旧边界取样平均为 `(2,2)`；断言孔中心 = `(5/3,5/3,1)` 且不等于旧平均
   （变换平移 origin；内法向 `(0,0,-1)`）。
3. `hole_face_with_an_inner_loop_subtracts_the_hole_area_from_the_centroid`：
   外方 40×40 + 内方 6×6 `[30,36]²`（内环**顺时针**，钉住 `|A|` 绕向无关）；
   断言中心 `(7703/391, 7703/391, 1)`（与独立加权公式一致、≠ 外环中心 `(20,20)`）；
   半径 2（diameter 4）的孔落在环带材料内 → 成功、revision +1、shell id 7。
4. `hole_face_refuses_a_hole_that_does_not_clear_an_inner_loop`：同一环带，diameter 30
   → `r = 15.00`；形心到内环最近角点距离 `≈ 14.57 < 15`，而到外环 `≈ 19.70` → 仅内环
   导致拒绝；断言 `hole.face_bounds` + 消息、revision 不变、无 undo、B-Rep 不变、无 kernel。
5. `hole_face_refuses_a_hole_that_crosses_the_outer_boundary`：40×40 实心面，diameter 50
   → `r = 25.00 > 20` → `hole.face_bounds` 零写入。
6. `hole_face_refuses_a_centroid_that_falls_inside_an_inner_loop`：外 40×40 + 同心内
   12×12 `[14,26]²`；形心 `(20,20)` 落在内环内，半径 2 距内环边 6（距离检查本可通过）→
   仍按“中心不在材料内”拒绝 `hole.face_bounds`（消息 `radius 2.00`）零写入。
7. `hole_face_refuses_a_centroid_outside_a_concave_face_even_when_the_radius_clears_every_edge`：
   U 形面 `(0,0)-(10,0)-(10,10)-(7,10)-(7,3)-(3,3)-(3,10)-(0,10)`；独立算形心
   `(5, 53/12)` 位于凹口内、到最近边（凹口底边）距离 `17/12 ≈ 1.42 > r=1`，仅外环
   point-in-polygon 能拒绝 → `hole.face_bounds` 零写入。
8. `hole_face_bounds_checks_the_largest_cutter_radius_for_cbore_and_csink`：
   单位方顶面（中心 `(0.5,0.5,1)`，边距 0.5）：
   - CBORE 主孔 diameter 0.2（r=0.1）但沉孔径 1.2（r=0.6）→ `hole.face_bounds`
     含 `radius 0.60`，零写入/无 kernel；沉孔径 0.8（r=0.4）→ 成功、6 次调用、
     shell id 7；
   - CSINK 主孔 r=0.1 但锥口径 1.2（r=0.6），angle 120°（锥高 `≈0.289 < 0.5`，
     特征校验通过）→ `hole.face_bounds` 含 `radius 0.60`，零写入/无 kernel。

9. `hole_face_refuses_degenerate_or_unbounded_face_areas_with_face_bounds`：
   共线零面积闭合环、与外环重合的内环（总面积 0）、以及 Line + `Unsupported` 混合环 →
   均 `hole.face_bounds`（对应消息片段：`no finite area` / `encloses no finite area` /
   `unsupported boundary curve`），revision/undo/B-Rep 不变、无 kernel 调用。

### 既有测试兼容性

- 既有 `hole_face.rs` 与 `hole_face_features.rs` 均在对称面（单位方顶面/侧面/45° 斜方
  面）上放置半径 ≤ 0.4 的孔（面中心到边 ≥ 0.5），面积形心与旧平均一致且孔圆完全在面内，
  因此断言逐字不变；未发现旧测试断言“非对称面取取样平均”的用例。未修改既有测试文件。
- `hole_point.rs` 与显式 `HOLE <x> <y> ...` 路径未改动，既有测试保持。

## 主控验证命令（全部 NOT RUN）

```text
cargo test -p cad-app --lib hole_face_region --locked
cargo test -p cad-app --lib hole_face --locked
cargo test -p cad-app --lib hole_point --locked
cargo test -p cad-app --lib drawing::hole_face --locked
cargo check -p cad-app --all-targets --locked
cargo clippy -p cad-app --all-targets --locked -- -D warnings
cargo fmt --all -- --check
python3 scripts/check-file-size.py
python3 scripts/check-file-naming.py
```

以上命令在本 lane 全部 NOT RUN；结果以主控实际输出为准（本 lane 未运行 cargo test/build/check、
npm、tsc、截图或其它门禁）。

## 变更文件

- `crates/cad-app/src/app_hole.rs`
- `crates/cad-app/src/app_hole/face_region.rs`（新增）
- `crates/cad-app/src/tests/drawing/hole_face_region.rs`（新增）
- `crates/cad-app/src/tests/drawing/mod.rs`（注册新测试模块）
- `docs/validation-mechanical-ui-r116-holeface.md`（本文件）

## 边界与风险点

1. **面积形心不是任意点投影**：孔中心固定为面区域面积形心；对环带面，若内孔与外框同心，
   扣减后的形心恰好落在内孔（材料外）→ 会被 `hole.face_bounds` 拒绝（新测试 6 正是同心内环）；
   这是“中心必须在材料内”的预期结果。若要在环带上打孔，需要面形状使面积形心位于材料中
   （如测试 3 内孔偏置）。
2. **曲边按采样多边形近似**：圆 64 段、弧按扫角比例；形心/面积是采样多边形的精确值，
   不是解析曲边积分。曲边孔环若对称，形心与圆心一致；非对称弧边会有弦高级偏差。
   改变采样段数会改变结果（当前为固定常量）。
3. **内环分类按最大 `|A|`，不校验嵌套关系**：与既有 tessellator 对平面面的分类一致；
   若输入环列表包含彼此重叠/不在外环内的“内环”，会直接按面积扣减（不会检测非法拓扑）。
   这是 B-Rep 生产者的责任（既有行为边界）。
4. **仅 2D 面内校验**：只检查孔圆在面平面内完全落在面区域（外环内、内环外、到所有边界
   距离 ≥ r）；**不校验孔沿深度方向是否留在三维实体内**（盲孔可穿出斜体底面等），与既有
   “不检查 body-interior”的文档边界一致（现有模块文档已更新为只说明这一点）。
5. **容差**：点-in-polygon 用奇偶规则；边界净距用 `r − 1e-9`；面积退化阈值 `1e-15`。
   半径极小（≤ 1e-9）时净距容差会放宽到接近 0，但 membership 仍要求中心在材料内。
6. **`Unsupported` 曲线**：若环上混有受支持曲线与 `Unsupported`，由旧的“默默跳过”变为
   拒绝 `hole.face_bounds`（区域无法界定，安全优先）；全是 `Unsupported` 且无任何采样点的
   面仍走既有 `hole.face_empty`。无既有测试依赖旧跳过行为。
7. **未修改任何现有断言/测试**：旧测试全部在新语义下按预期通过需主控实际运行确认
   （本 lane 未运行）。`app_hole.rs` 804 行、`face_region.rs` 490 行、新测试 551 行，
   均 ≤ 1000；rustfmt 已在本地对改动文件执行（仅格式化，非构建/测试），主控仍以
   `cargo fmt --all -- --check` 为准。
8. **形状测试依赖 fake modeler**：`face_fixture` 返回的 fake modeler 不真正执行几何布尔，
   故测试只证明中心/半径判定/调用序列/写入行为，不证明真实内核产出的 B-Rep 几何或
   曲面面环采样；真实内核/宿主行为 NOT VERIFIED。
