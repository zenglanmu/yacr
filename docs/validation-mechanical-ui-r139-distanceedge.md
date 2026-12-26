# 机械设计域能力复刻第 139 轮 lane `distanceedge` 验证文档

范围：`MATE DISTANCE <value>` 支持**两条直线网格边（`MateRef::Edge`）**（两个
`mesh:edge-vertices:<a>:<b>` 子元素解析为 `MateRef::Edge`）：把第二组件**仅平移**到
两**支撑直线**最短距离 = value 的位置（保持第二边当前所在的一侧；异面边沿公垂线、
平行边沿垂直分离方向），两边方向不变；`MATEFLIP` 把第二组件移到第一边另一侧同距离处。
第 138 轮的两圆柱/圆锥轴线距离与第 120 轮的面–面距离行为**逐字不变**，三者共用同一
直线对距离 helper。分支 `solidworks/r139-distanceedge`（工作树
`/home/zenglanmu/sources/rust/yacr-worktrees/r139-distanceedge`，基于 main
`be466e15b`，含第 138 轮全部工作）。

本 lane 是并行子智能体：未运行 `cargo test`/`cargo build`/`cargo check`/`cargo clippy`/
`npm`/截图/门禁脚本；仅对改动文件运行了 `rustfmt --edition 2021 --check`（仅格式，
不构建）。以下所有验证项均为 **NOT RUN**，运行结论全部 NOT VERIFIED。

## 1. 改动文件

| 文件 | 内容 |
|---|---|
| `crates/cad-app/src/assembly/assembly_mate.rs`（985 行） | 新增共享 helper `line_pair_distance_delta(first_anchor, first_direction, second_anchor, second_direction, value, flipped) -> Option<Transform3>`（从第 138 轮 Axis/Axis Distance 原样抽出，公式逐字不变）；Axis/Axis 分支改为调用该 helper（仅旋转/平移语义与数值完全一致）；Face/Edge 通用解构之后 `MateKind::Distance` 分支：`!is_face`（即 `(Edge, Edge)`）调用同一 helper；`sub_element_delta` 文档注释同步 |
| `crates/cad-app/src/app_assembly.rs`（993 行） | `apply_mate` 子元素校验：`face_face`/`edge_pair` 布尔提前定义（`same_kind = face_face \|\| edge_pair` 复用，等价替换原 `matches!` 块）；`MateKind::Distance` 合法 = `(face && face) \|\| (axis && axis) \|\| (edge && edge)`；退化预检 `degenerate = (axis_pair \|\| edge_pair) && sub_element_delta(kind, value, f, s, false).is_none()`；消息更新为含 “or two linear edge references”；`MATEFLIP` 文档注释同步（白名单 `(Distance, _)` 未改） |
| `crates/cad-app/src/assembly/mate_flip.rs`（126 行） | **仅注释**：`flipped_mate_delta` 文档与 Distance 2 子元素分支注释补 “two cylindrical/conical axes or two linear mesh edges / axis/axis or edge/edge”；逻辑未改（既有 `Distance if sub_elements.len() == 2` 分支直接支持两边对） |
| `crates/cad-app/src/assembly/transform_is_noop.rs`（417 行） | **仅注释**：one-shot 说明补 `edge/edge` distance；求解逻辑未改（2 子元素 `Distance` 既有 one-shot，稳态强制 `flipped=false` 保持当前侧） |
| `crates/cad-domain/src/assembly.rs`（696 行） | **仅注释**：`MateKind::Distance` 文档补直线边支持线距离/仅平移/无唯一方向；`MateRow.sub_elements` 文档补线性网格边可作 face/edge 配合与 distance、持久化拼写 `mesh:edge-vertices:<a>:<b>`；`flipped` 文档补 axis/axis、edge/edge distance；无字段/serde/schema/minor 变化 |
| `crates/cad-app/tests/assembly_distance_edge.rs`（新，926 行） | 6 个集成测试（见 §7） |
| `crates/cad-app/tests/assembly_distance_face.rs`（802 行） | 原 `distance_refuses_non_face_sub_elements_without_writing` 中 `edge-edge` 用例（当时按拒绝断言）改为 `edge-axis` 拒绝用例，并改名为 `distance_refuses_mixed_face_edge_axis_sub_elements_without_writing`；仍是 4 组 `assembly.mate.distance_reference` 零写入断言（未放宽） |
| `docs/validation-mechanical-ui-r139-distanceedge.md`（新） | 本文件 |

未改：依赖/`Cargo.lock`/patch；命令名/命令表/语法/`CommandPayload`；前端 TS/TSX 与
i18n（`draw.kind.mateflip.hint` 未改；现有 hint 为通用 distance 描述，风险见 §11）；
`assembly_mate_tests.rs`；`assembly.rs`（模块注册未变，helper 不用跨模块导出）；
`.ymodel` 行结构/`FORMAT_MINOR`；hole/约束/BOM/loft/导出/状态/前端组件/其它命令；
主仓库 `/home/zenglanmu/sources/rust/yacr` 未改。

## 2. 共享 helper 公式（`line_pair_distance_delta`）

记第一参考 `anchor = a1`、单位方向 `d1raw`，第二参考 `a2`、`d2raw`；`resolve_mate_ref`
对 `mesh:edge-vertices:<a>:<b>` 给出边端点的中点作为 `anchor`、`unit(v_b − v_a)` 作为
`direction`（`a < b`，世界坐标，随体变换移动/保持索引）：

1. `value = value.filter(|v| v.is_finite() && *v >= 0.0)?`；
   `d1 = normalized(d1raw)?`、`d2 = normalized(d2raw)?`。
2. 方向 `n`：
   - 非平行（`|cross(d1,d2)| > 1e-12`）：`n = normalized(cross(d1, d2))` —— 两异面
     直线公垂线方向；
   - 平行/反平行（`normalized(cross(d1,d2)) == None`）：
     `offset = a2 − a1`、`along = dot(offset, d1)`、
     `n = normalized(offset − d1·along)?` —— 两平行直线的垂直分离方向；
   - 若平行且垂直分离 ≈ 0（两支撑直线共线/重合：锚点相同或锚点差沿 `d1` 方向）→
     `normalized(...)` 返回 `None` → 函数返回 `None`；`apply_mate` 预校验按
     `assembly.mate.distance_reference` 拒绝、零写入。
3. `signed = dot(a2 − a1, n)`；异面时 `|signed| = 两直线最短距离`；平行时 `n` 取当前
   分离方向，`signed = +|垂直分离|`。
4. `side = if signed < -1e-12 { -1.0 } else { 1.0 }`；
   `target_signed = if flipped { −side * value } else { side * value }`；
   `shift = target_signed − signed`。
5. delta：`Transform3::translation(n * shift)`，**只有平移、没有旋转**；两边方向保持
   不变，因此异面边平移后仍异面、平行边平移后仍平行；边界/线段端点不参与距离计算
   （参考是无限支撑直线）。
6. 解后 `dot(a2' − a1, n) = target_signed`：
   - 异面（公式断言）：
     `|(a2'−a1)·(d1×d2)| / |d1×d2| = |target_signed| = value` ✓
   - 平行：第二边到第一直线距离 `= |target_signed| = value` ✓
7. 选择顺序决定哪条边保持不动（first 固定，second 平移）；第一组件不动。

Axis/Axis 调用 helper 的参数与第 138 轮 Axis/Axis Distance 分支完全相同（原来内联
的表达式原样搬入 helper），故 r138 的 `assembly_distance_axis` 断言逐字不变、应全过。

## 3. 稳态求解、幂等与翻转（`solved_mate_entities` / `transform_is_noop` / `mate_flip`）

- `transform_is_noop` 的 `one_shot` 已包含 `mate.kind == MateKind::Distance`（未改）：
  两个子元素的 Distance（面–面、轴–轴或边–边）在稳态求解中强制 `flipped = false`，
  保持当前几何所在的一侧；`MATEFLIP` 命令自己施加一次性翻转 delta。
- **幂等**：未翻转稳态下已解到 `|signed| = value` 时，`target_signed = side*value`
  与当前 `signed` 同值，`shift = 0` → identity（1e-9 容差）→ 无更新、无事务、
  `objects` 空、undo 深度不变、mate 行去重（`has_mate`）。翻转后稳态：`MATEFLIP` 把
  second 移到另一侧，下一遍稳态求解取当前几何的 `side`，`target_signed` 等于当前
  `signed` → identity，**不会翻回去**；`flipped` 只记录一次性侧移。
- **MATEFLIP**：`flip_last_mate` 白名单（既有 `(MateKind::Distance, _)`）与
  `side_flip` 分支未改；`flipped_mate_delta` 的 `Distance if sub_elements.len() == 2`
  分支对边–边解析两个 `mesh:edge-vertices:` 引用后调用
  `sub_element_delta(Distance, Some(value), first_ref, second_ref, true)`，得到反向侧
  平移；`value > 0` 过滤（0 距离无另一侧，见 §4）；`!transform_is_noop(&delta)` 过滤
  无效翻转。命令在切换 session flag 前预校验该 delta；成功后把 delta 应用到工作图，
  再以切换后的 relations 跑 `solved_mate_entities`（稳态 `flipped=false` 保持新侧）。
  每次翻转一事务/一步 undo；undo 恢复翻转前几何，但 `session.assembly_mates` 的
  `flipped` 标志保留（mate 元数据不进 undo 记录）。退化/不可解析引用：
  `flipped_mate_delta` 返回 `None` → `mateflip.unsupported_reference: the last
  distance mate has no flipped solution`，零写入。
- 保存/重开：`snapshot_document` → `mates_to_table`（既有 `MateTable` 允许 Distance +
  两子元素键 + value ≥0 + flipped）→ `install_snapshot` → `mates_from_table` →
  `retain_valid_mates`（两个边键解析回 Edge）→ `apply_mates_to_database` →
  `solved_mate_entities`（one-shot 用 `flipped=false`，保持保存侧）；重开后保持距离、
  翻转侧、边方向与锚点，无写入。

## 4. value = 0

- 边–边 Distance 0：`side*0 = 0`；未翻转时 `target_signed = 0`，`shift = −signed`，
  第二边平移到与第一边相交/重合处（平行边：垂直分离 0 → 支撑直线重合；异面边：
  `|signed| = 0` → 两边支撑直线相交）。
- `flipped=true` 对 value=0：`flipped_mate_delta` 以
  `value.filter(|v| v.is_finite() && *v > 0.0)?` 先过滤，`MATEFLIP` 预校验返回 `None`
  → `mateflip.unsupported_reference: the last distance mate has no flipped solution`，
  零写入（与面–面、轴–轴 Distance 对 value=0 的行为一致）。
- 两支撑直线共线/重合（平行且垂直分离 ≈0）**无唯一分离方向**：不是 value=0 的特例；
  `apply_mate` 的 edge_pair 退化预检（`sub_element_delta` 返回 `None`）直接按
  `assembly.mate.distance_reference` 拒绝、零写入。

## 5. `apply_mate` 合法组合与诊断码

值校验（既有、未改）：`(MateKind::Distance, Some(value)) if value.is_finite() &&
value >= 0.0`；无值/负值/NaN/∞ → `assembly.mate.invalid_value: a distance mate needs a
finite, non-negative value`，零写入。

`sub_mode`（两个子元素）校验链顺序：**`Distance`（首位）→ `Symmetric` →
`Concentric` → `Tangent` → `Parallel` → `Angle|Perpendicular && axis && axis` →
通用 `else`**：

| 组合 | 结果 |
|---|---|
| Face + Face（两平面） | 接受（既有面–面 Distance 路径逐字未改） |
| Axis + Axis（圆柱/圆锥任意组合/顺序） | 接受（r138 既有；退化预检同前） |
| **Edge + Edge（线性网格边，任意方向/顺序）** | **新增接受**：`(first_edge && second_edge)`；再以 `sub_element_delta(Distance, value, refs, false)` 预校验，返回 `Some(delta)` 才继续，否则同码拒绝 |
| 两条边支撑直线共线/重合（平行且垂直分离 ≈0） | 拒绝 `assembly.mate.distance_reference`（无唯一分离方向；edge_pair 退化预检 `None`） |
| 边 + 面 / 面 + 边 | 拒绝 `assembly.mate.distance_reference` |
| 边 + 轴 / 轴 + 边 | 拒绝 `assembly.mate.distance_reference` |
| 边 + 球心 / 球心 + 边 | 拒绝 `assembly.mate.distance_reference` |
| 轴 + 面 / 面 + 轴 / 轴 + 球心 / 球心 + 轴 / 球心 + 球心 | 拒绝 `assembly.mate.distance_reference`（既有） |

拒绝消息（更新）：
`assembly.mate.distance_reference: a distance mate needs two planar face references, two
cylindrical/conical axis face references or two linear edge references with a unique
separation direction when applied to sub-elements`。

被接受的边–边 Distance 建立新行：`kind = distance`、`value = Some(value)`、
`sub_elements = [mesh:edge-vertices:<a>:<b>, mesh:edge-vertices:<a>:<b>]`、
`flipped = false`；随后 `solved_mate_entities` 平移第二组件，一个事务/一步 undo。
整组件 Distance（无子元素，两个 INSERT）**不变**（`distance_translation`）；Face/Edge
Coincident/Parallel/Angle/Perpendicular、Concentric、Tangent、Symmetric 的校验与求解
分支逐字未变；Edge/Edge 的 Parallel/Perpendicular/Angle 既有分支未改（normal 分支经
`is_face`/edge direction）。

## 6. 持久化、schema 与 minor

- `tables/mates.json` 行结构不变：`kind: "distance"`（已有）、`components`、
  `value`（既有距离数值）、`sub_elements: ["mesh:edge-vertices:<a>:<b>",
  "mesh:edge-vertices:<a>:<b>"]`、`flipped: true`（true 才按既有序列化写出）。
- 无新字段、无 schema 版本变化、**无 `FORMAT_MINOR` 提升**、无命令名/语法变化、
  无新 `CommandPayload`、无前端/TS/TSX 改动。
- 保存/重开见 §3 末条；新测试断言重开后 `kind`/`value`/`flipped`/边锚点/方向保持，
  且重开稳态再执行 `MATE DISTANCE 5` 无操作（`objects` 空、undo 深度不变、行数 1、
  `flipped` 仍为 true）。

## 7. 测试（全部 **NOT RUN**）

### 新集成测试 `crates/cad-app/tests/assembly_distance_edge.rs`（6 项）

夹具（复制 `assembly_distance_axis.rs` 的 fixture/控制/保存重开 helper，并参照
`assembly_face_mate.rs`/`assembly_distance_face.rs`/`assembly_tangent_cone.rs` 的 mesh
edge 构造）：每个边组件是 `Body3d`（`BodyExact::Exact(BrepData)` 含一个平面 face 0，
因 `BodyKind::Solid` 要求非空 B-rep 才能通过数据库校验）+ 一个三角形显示网格，边
`0:1`（规范键 `mesh:edge-vertices:0:1`）的端点为 `vertices[0]`/`vertices[1]`：
- 200：X 向边过 (0,0,0)，锚点 (5,0,0)
- 201：X 向边过 (20,8,0)，锚点 (25,8,0)（与 200 平行，Y 偏移 8）
- 203：Z 向边过 (0,4,0)，锚点 (0,4,5)（与 200 异面，Y 公垂线距离 4）
- 204：X 向边与 200 共线（锚点 (5.5,0,0)）
- 205：X 向边与 200 完全重合
- 210/211/212：平面 face（法向 +Z）、圆柱轴线（+Z）、球心（供边+面/边+轴/边+球心
  拒绝用例）
helper：`select`、`mate`/`distance`、`mateflip`、`execute`（Undo）、`undo_depth`、
`has_diagnostic`、`applied_message`、`body_edge`（读当前网格顶点 0/1 得中点+单位
方向）、`body_placement`（exact brep placement）、`assert_same_placement`、
`assert_same_matrix`、`line_distance`（平行/异面支撑线最短距离）、
`assert_edge_distance`、`approx`/`approx_point`。

1. `parallel_edges_distance_moves_only_the_second_along_the_separation`：平行边分离 8 →
   `MATE DISTANCE 5` → `assembly.mate.applied`、行
   `kind=distance, value=Some(5.0), flipped=false, sub_elements=[edge,edge]`；第二边锚点
   (25,8,0) → (25,5,0)、支撑线距离 = 5、第二方向不变、placement 矩阵不变且平移增量
   (0,−3,0)、第一组件不变；一事务/一步 undo；重复 `MATE DISTANCE 5` `objects` 空、行
   数 1、undo 深度不变；`MATEFLIP` → 锚点 (25,−5,0)、距离仍 5、`flipped=true`、诊断含
   `flipped=true`；稳态再求解仍 y=−5 无写入；再翻 → y=5、`flipped=false`；第三次翻 →
   y=−5；undo → 几何回 y=5 而 `flipped` 保留 true。
2. `skew_edges_distance_moves_along_the_common_perpendicular_only`：X 边(200) vs Z
   边(203)——公垂线 `n = unit(cross(+X,+Z)) = (0,−1,0)`，初始 `dot(a2−a1,n) = −4`；
   `MATE DISTANCE 2` → 仅 Y 变（锚点 (0,2,5)）、方向不变、用公式
   `|(a2'−a1)·(d1×d2)| / |d1×d2| = 2` 断言、仍异面、placement 平移增量 (0,−2,0)、
   rotation 矩阵不变、第一组件不变；`MATEFLIP` → `dot(a2−a1,n) = +2`、锚点 y=−2、
   最短距离仍 2；稳态保持 y=−2；再翻回 y=2、再翻 + undo 恢复 y=2 且 flag 保留 true。
3. `zero_edge_distance_coincides_or_intersects_and_refuses_mateflip`：平行边分离 8 →
   `MATE DISTANCE 0` → 支撑直线重合（y=0、距离 0）、第一组件不变；`MATEFLIP` →
   `mateflip.unsupported_reference: the last distance mate has no flipped solution`、
   `flipped` 仍 false、undo 深度不变、第二组件不变；异面边距离 4 → `MATE DISTANCE 0`
   → 支撑线距离 0（相交）且 `(a2−a1)·n = 0`。
4. `distance_refuses_edge_face_edge_axis_edge_center_and_degenerate_edges_without_writing`：
   10 组拒绝——边+面、面+边、边+轴、轴+边、边+球心、球心+边、200+204 共线、
   204+200 共线反向、200+205 重合、205+200 重合反向；均
   `assembly.mate.distance_reference`，mate 行空、undo 深度不变、8 个实体放置逐项不变。
5. `edge_distance_keeps_the_value_and_element_rejections`：`MATE DISTANCE` 无值/负值/
   NaN/∞ → `assembly.mate.invalid_value`，零写入；3 个子元素 →
   `assembly.mate.needs_two_components`，零写入。
6. `a_flipped_edge_distance_mate_survives_reopen_on_the_saved_side`：
   `MATE DISTANCE 5` + `MATEFLIP`（锚点 (25,−5,0)、`flipped=true`）→ 快照行
   `kind="distance"`、`value=5.0`、`flipped=true`、
   `sub_elements=["mesh:edge-vertices:0:1","mesh:edge-vertices:0:1"]`、
   `components=[200,201]`；重开后行/value/flag/锚点/边方向保持；重新选择后
   `MATE DISTANCE 5` 为稳态无操作（`objects` 空、undo 深度不变、行数 1、仍 y=−5、
   flag true）。

### 既有测试/断言同步

- `crates/cad-app/tests/assembly_distance_face.rs` 的
  `distance_refuses_mixed_face_edge_axis_sub_elements_without_writing`（原
  `distance_refuses_non_face_sub_elements_without_writing`）：`edge-edge` 用例现为
  合法组合，改为 `edge-axis` 拒绝用例（`101` 的 edge + `102` 的轴面）；仍有 4 组拒绝
  （face-edge、edge-axis、axis-face、face-axis），断言只检查消息含
  `assembly.mate.distance_reference` 子串，未放宽。
- grep 全仓 `distance_reference`：除上述测试与新测试外，只有 `app_assembly.rs` 消息
  与被本文件取代的旧验证文档（r120/r138）提及；无精确全消息断言需要同步。
- `assembly_mate_flip_more.rs` 的 sub-element Distance 翻转拒绝用例（面键无法解析）
  仍走 `flipped_mate_delta` 解析失败路径，未改；`assembly_distance_axis.rs` 8 项应
  全过（Axis/Axis 公式逐字不变）。
- 其它既有回归：Edge/Edge Parallel/Perpendicular/Angle（`assembly_mate_tests.rs`
  等）、`assembly_distance_face.rs`（面–面 Distance）、`assembly_parallel_axis.rs`、
  `assembly_perpendicular_axis.rs`、`assembly_angle_axis.rs`、
  `assembly_concentric_mate.rs`、`assembly_cone_concentric.rs`、
  `assembly_sphere_concentric.rs`、`assembly_mate_flip_more.rs`、
  `assembly_mateflip_index.rs`、`assembly_roundtrip*.rs`、整组件 Distance 用例预期
  不变；均 **NOT RUN**。
- 未新增/修改 `assembly_mate_tests.rs` 单元测试（本 lane 由集成测试覆盖公式与 UI/
  持久化全链）。

## 8. i18n / 前端 / 文档

- 无新命令名/命令表/语法/前端按钮/选择过滤；未改任何 TS/TSX，无新增中文硬编码。
- i18n 未改（`draw.kind.mateflip.hint` 现有文案为通用距离翻侧描述，不含“两边/两轴”
  专门字样；本 lane 选择不改以降低风险，见 §11）。`scripts/check-i18n.py` **NOT RUN**。
- 本文档是本轮唯一文档改动（未改 `docs/compatibility.md`/release notes/handoff 等）。

## 9. 边界（明确未实现 / 未承诺）

- 只约束两**支撑直线**的**最短距离**（异面 = 公垂线方向的距离；平行 = 垂直分离距离）；
  **线段端点不参与**（两边视为无限长直线，不检查最近点是否落在网格边段内）；不约束
  两边方向（保持原方向，不旋转）、不约束沿边滑动、不约束绕边滚转。
- 选择顺序决定哪条边保持不动（first 固定，second 平移）。
- 平行边的“侧”以当前分离方向定义（`n` 随分离方向，`signed` 恒正）；`MATEFLIP` 把
  第二边移到第一边另一侧（支撑线垂直距离仍 = value）。
- 异面边的 `n = normalized(cross(d1,d2))`；`flipped` 时 `signed` 符号翻转（沿固定 n）。
- 支撑直线共线/重合（平行且垂直分离 ≈0）无唯一方向：`apply_mate` 预校验拒绝
  `assembly.mate.distance_reference`，零写入；直接调用 `sub_element_delta` 返回 `None`。
- 两边支撑线相交（距离 0）是合法解：`MATE DISTANCE 0` 把第二边移到交线位置；
  `MATEFLIP` 对 value=0 拒绝（与面–面、轴–轴 Distance 一致）。
- 边 + 面、边 + 轴、边 + 球心、面 + 轴、轴 + 球心、球心 + 球心等仍拒绝
  `assembly.mate.distance_reference`；面–面与轴–轴 Distance 保持既有行为。
- 整组件 Distance（两个 INSERT）保持既有 `distance_translation` 行为。
- 网格边键 `mesh:edge-vertices:<a>:<b>` 以显示网格顶点索引持久化（既有规范化）；
  网格重拓扑改变顶点索引会使键失效，沿用既有 `retain_valid_mates`/解析失败跳过语义。
- 无 UI 按钮/选择过滤/面板 hint 改动；命令行走既有 `MATE DISTANCE <value>` 语法。

## 10. 主控验证命令（全部 **NOT RUN**）

```bash
# 新集成测试（主目标）
cargo test -p cad-app --test assembly_distance_edge --locked
# 受影响的既有测试/回归
cargo test -p cad-app --test assembly_distance_axis --locked
cargo test -p cad-app --test assembly_distance_face --locked
cargo test -p cad-app --test assembly_face_mate --locked
cargo test -p cad-app --test assembly_tangent_cone --locked
cargo test -p cad-app --test assembly_mate_flip_more --locked
cargo test -p cad-app --test assembly_mateflip_index --locked
cargo test -p cad-app --test assembly_parallel_axis --locked
cargo test -p cad-app --test assembly_perpendicular_axis --locked
cargo test -p cad-app --test assembly_angle_axis --locked
cargo test -p cad-app --test assembly_concentric_mate --locked
cargo test -p cad-app --test assembly_roundtrip --locked
cargo test -p cad-app --lib assembly --locked
# 静态/格式/门禁
cargo fmt --all -- --check
cargo clippy -p cad-app -p cad-domain -p cad-ui-core --all-targets --locked -- -D warnings
python3 scripts/check-file-size.py
python3 scripts/check-file-naming.py
python3 scripts/check-i18n.py
python3 scripts/check-command-docs.py
git diff --check
```

以上均 **NOT RUN**；结果由主控在合并/验证阶段填入。

## 11. 已做的唯一检查

- 对 7 个改动/新增 Rust 文件运行 `rustfmt --edition 2021 --check`（仅格式检查，不构建、
  不运行测试）：无差异（通过）。
- 行数：`crates/cad-app/src/app_assembly.rs` **993**（≤1000）；
  `assembly_mate.rs` **985**；`mate_flip.rs` 126；`transform_is_noop.rs` 417；
  `cad-domain/src/assembly.rs` 696；新测试 `assembly_distance_edge.rs` **926**；
  `assembly_distance_face.rs` 802。

## 12. 风险点

1. **未编译验证**：未运行 `cargo check`/`test`/`clippy`；新 helper、边分支、测试夹具与
   断言按现有类型/签名与 r138 轴测试推断。主控需先跑 `assembly_distance_edge` 与
   `assembly_distance_axis`、`assembly_distance_face`。
2. **夹具 body 构造**：边组件必须带至少一个 B-rep face（`BodyKind::Solid` 校验规则
   `REASON_BODY_SOLID_WITH_EMPTY_BREP` 拒绝空 B-rep）；新测试 `edge_body` 已加一个
   平面 face 0（法向 `unit(cross(u, side))`），若 `validate_mesh`/B-rep 校验还有其它
   约束，主控跑测试时可能需微调（但平面/网格形状与既有 `plane_body` 同构）。
3. **消息文本变化**：`assembly.mate.distance_reference` 长消息更新；仓库内旧测试只
   断言子串 `assembly.mate.distance_reference`。若隐藏测试按旧完整消息断言需同步。
4. **行数余量**：`app_assembly.rs` 993 行（余量 7 行）；`assembly_mate.rs` 985 行
   （余量 15 行）；新测试 926 行。后续追加需先压缩。
5. **`MATEFLIP` 文档**：`mate_flip.rs` 仅改注释，逻辑复用既有 2 子元素 Distance
   分支；`draw.kind.mateflip.hint` 未改（通用 distance 描述，未列边对/轴对）。
6. **退化预校验**：`apply_mate` 在记录 mate 行前对 `(axis_pair || edge_pair)` 调用
   `sub_element_delta(Distance, value, refs, false)` 检测共线/重合（无唯一方向），
   拒绝消息复用 `assembly.mate.distance_reference`。
7. **数值几何**：测试用 `approx`（1e-9）断言锚点/支撑线距离/placement 平移增量；
   共线判定依赖 `normalized(offset − d1·along)` 的 1e-12 阈值与
   `transform_is_noop` 的 1e-9 容差（与 r138 轴–轴同一路径）。若主控发现稳态写入
   （非 no-op），检查该阈值。
8. **`edge_body` 的 `side` 参数**：测试夹具中 `side` 是相对 `start` 的第三顶点偏移
   （非绝对点）；`database()` 已按此约定调用（200/201/204/205 用 (0,0,1)，203 用
   (1,0,0)），确保 `cross(u, side)` 非零、`validate_mesh` 三角形非退化。
