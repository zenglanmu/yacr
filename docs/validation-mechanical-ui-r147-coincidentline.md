# 机械设计域能力复刻第 147 轮 lane `coincidentline` 验证文档

范围：`MATE COINCIDENT`（`MateKind::Coincident`，2 个子元素）在既有**面–面**
（法向反向/翻转同向）与**边–边**（既有 normal 分支：方向对齐 + 锚点重合）之外，新增支持
**两条线性参考共线**：轴–轴（两个圆柱/圆锥面轴 `MateRef::Axis`）、轴–边、边–轴
（`MateRef::Axis` 与线性网格边 `MateRef::Edge`，任意顺序混合）。把**第二参考所在组件**
旋转并平移，使第二线性参考落到第一线性参考所在直线上（方向 ±平行，翻转时反向；锚点
到第一直线距离 0；沿直线位置自由）。仅第二组件移动；`MATEFLIP` 对 `(Coincident, 2)` 既有
白名单生效（翻转 flag 由稳态 solver 传入，与 Concentric 轴对同属纯函数翻转，幂等）；
`Center`（球心）、平面面、面+边混合仍按既有规则拒绝。无 schema/minor/命令/前端语法变化。

本 lane 是并行子智能体（分支 `solidworks/r147-coincidentline`，工作树
`/home/zenglanmu/sources/rust/yacr-worktrees/r147-coincidentline`，基于 main `c6ec0240a`，
含第 146 轮全部工作）。**未运行** `cargo test`/`cargo build`/`cargo check`/`cargo clippy`/
`npm`/截图/门禁脚本；仅对改动文件运行 `rustfmt --edition 2021` 格式化并以
`rustfmt --edition 2021 --check` 复核（退出码 0）。以下所有构建/测试验证项均为 **NOT RUN**，
运行结论全部 NOT VERIFIED；由主控验证。主仓库 `/home/zenglanmu/sources/rust/yacr` 未改。

## 1. 改动文件

| 文件 | 内容 |
|---|---|
| `crates/cad-app/src/assembly/mate_line.rs`（**新**，52 行） | 新增 `pub(crate) fn line_coincident_delta(first_anchor, first_direction, second_anchor, second_direction, flipped) -> Option<Transform3>`：与既有 `(Axis, Axis)` Concentric 完全相同的共线几何（见 §2）；供 Concentric 轴对与线性 Coincident 共用 |
| `crates/cad-app/src/assembly.rs`（+1 行，仅注册） | `mod mate_line;`（无 re-export；兄弟模块 `assembly_mate` 用 `super::mate_line::line_coincident_delta`） |
| `crates/cad-app/src/assembly/assembly_mate.rs`（998 → **1000** 行） | `sub_element_delta` Axis 块（`if matches!(first, Axis) || matches!(second, Axis)`）：在 Distance 分支后新增 `kind == MateKind::Coincident` 分支，用局部闭包 `line(MateRef)` 取 `Axis`/`Edge` 的 `(anchor, direction)`（其它 `Face`/`Center` 返回 `None`）并调用 `line_coincident_delta`；Axis 块的 `(Axis, Axis)` Concentric 尾段改为同一 `line_coincident_delta` 调用（把原先内联的 `target`/`rotation_between`/`rotated_about`/`along`/`closest`/`translation.matrix_mul(&rotated)` 逐字移入 helper，行为不变）；Edge–Edge、Face–Face/Face–Edge Coincident 仍落既有 normal 分支（逐字未改）；Parallel/Perpendicular/Angle/Distance 轴对、`(Axis, Center)`/`(Axis, Face)` 等其它组合不变；注释同步（`MateRef::Axis` 文档与圆柱面解析注释） |
| `crates/cad-app/src/app_assembly.rs`（1000 → **1000** 行，零增长） | 把 `let line_pair = (first_axis \|\| first_edge) && (second_axis \|\| second_edge);` 从 Distance/Symmetric 分支内提升为 `sub_mode` 校验块内的公共局部（两处删除、一处新增，净 -1 行）；末尾 `else` 链新增空分支 `} else if kind == MateKind::Coincident && line_pair && (first_axis \|\| second_axis) {`（+1 行，抵消后恰好 1000 行）：仅当 Coincident 含至少一个 Axis 且两参考均为线性（Axis/Edge 任意混合）时通过；Edge–Edge Coincident 仍落入原 `else` 的 `same_kind = face_face \|\| edge_pair`（行为不变）；axis/center 拒绝消息补 “by a coincident mate when both references are linear (axis/edge)”（前缀 `assembly.mate.concentric_reference` 与其它子串保留） |
| `crates/cad-domain/src/assembly.rs`（723 → **730** 行，仅注释） | `MateKind::Coincident` 文档补充：两 `brep:face:` 子元素时可对齐两平面面，或把两线性参考（两轴/两边/轴+边任意顺序）变为共线（第二线方向对齐、翻转反向，锚点移到第一线上，沿线滑动自由）；无字段/serde/schema/minor 变化 |
| `crates/cad-app/src/assembly/mate_flip.rs`（仅注释） | `flipped_mate_delta` 文档补充：稳态方向配合（face/face、edge/edge、线性 axis/axis/axis/edge/edge/axis 的 `COINCIDENT`、axis/axis `CONCENTRIC`）作为 `flipped` flag 的纯函数由 solver 直接应用；不在本一次性 helper 表中；逻辑未改 |
| `crates/cad-app/src/assembly/transform_is_noop.rs`（仅注释） | `solved_mate_entities` 注释补充：线性 Coincident 与 Concentric 轴对同属纯函数翻转；线性 Coincident 把第二锚点移到第一直线并保留轴向滑动，稳态（无论 flipped）无写入；逻辑未改 |
| `crates/cad-app/src/assembly/assembly_mate_tests.rs`（+2 行） | 单测 `concentric_axis_mate_rejects_planar_and_mixed_references`：`Coincident(Axis, Axis)` 由 `none` 改为 `some`；新增 `Coincident(Edge, Axis)` `some` 与 `Coincident(Axis, Face)` 仍 `none` |
| `crates/cad-app/tests/assembly_concentric_mate.rs`（-20 行） | 移除旧拒绝组 “Cylindrical faces are still refused by an axis-less coincident mate”（两圆柱轴 Coincident 现合法；`Concentric` 自身的非轴引用/whole-component/whole-body 拒绝保留） |
| `crates/cad-app/tests/assembly_cone_concentric.rs`（-14 行） | 移除旧拒绝组 “A cone face is an axis reference: axis-less sub-element mates refuse it”（两圆锥轴 Coincident 现合法，由新测试文件覆盖；其余 concentric/symmetric 拒绝保留） |
| `crates/cad-app/tests/assembly_coincident_line.rs`（**新**，1000 行） | 9 个集成测试 + 最小 fixture/helper（见 §5） |
| `docs/validation-mechanical-ui-r147-coincidentline.md`（**新**） | 本文件 |

未改：`assembly_distance_axis_edge.rs`/`assembly_distance_*.rs`/`assembly_face_mate.rs`/
`assembly_sphere_concentric.rs`/`assembly_roundtrip*`（grep 核对，见 §6）；依赖/`Cargo.lock`/
patch；命令名/命令表/语法/`CommandPayload`；前端 TS/TSX 与 i18n；`.ymodel` 行结构/
`FORMAT_MINOR`；hole/约束/BOM/loft/导出/状态/前端组件/其它命令；主仓库。

## 2. 公式（`mate_line::line_coincident_delta`）

输入：第一直线锚点 `first_anchor`、方向 `first_direction`；第二直线锚点 `second_anchor`、
方向 `second_direction`；`flipped`（来自 `sub_element_delta` 的 `flipped` 实参，稳态 solver
对非 one-shot 的 Coincident 传 `mate.flipped`，`MATEFLIP` 直接切换该 flag 后重解）。

1. `d1 = normalized(first_direction)?`、`d2 = normalized(second_direction)?`
   （退化/零方向返回 `None`；来自 `resolve_mate_ref` 的方向已是单位向量）；
2. `target = if flipped { −d1 } else { d1 }`；
3. `rotation = rotation_between(d2, target)?`（同向 → identity；反向/一般角 → 最短轴旋转，
   180° 用确定性垂直轴）；
4. `rotated = rotated_about(second_anchor, &rotation)`（`T(second_anchor) * R * T(−second_anchor)`，
   绕第二锚点，锚点不动）；
5. 第一直线上离第二锚点最近的点：
   `v = second_anchor − first_anchor`、`along = dot(v, d1)`、
   `closest = first_anchor + d1 * along`；
6. `translation = Transform3::translation(closest − second_anchor)`；
7. 返回 `translation.matrix_mul(&rotated)`（先旋转后平移；与既有 Concentric 尾段顺序一致）。

这正是第 146 轮前 `sub_element_delta` 中 `(Axis, Axis)` Concentric 的内联公式（逐项对应），
因此 `MATE CONCENTRIC` 轴–轴结果不变；新增的线性 Coincident 复用同一公式（`flipped=true`
时第二轴/边方向反向，仍与第一直线共线）。

结果：`d2' = target` 与 `d1` 共线（`dot = ±1`）；`second_anchor' = closest` 在第一直线上
（到直线距离 0，沿第一方向的坐标 = `dot(second_anchor − first_anchor, d1)` 保持不变，轴向
滑动自由）。稳态再解：`rotation = identity`、`closest − second_anchor = 0` → delta 为
identity → `transform_is_noop` 跳过（含 `flipped=true` 的稳态），不产生更新/事务/undo。

## 3. `sub_element_delta` 分发（`assembly_mate.rs`）

Axis 块（`matches!(first, Axis) || matches!(second, Axis)`）内：

0. `Tangent` 仍最先走 `mate_tangent::tangent_delta`；`Concentric` 的 `Center`/`Axis` 特例
   （sphere–sphere、sphere–axis、axis–sphere 纯平移）仍最先处理（逐字未改）。
1. `Distance`：既有 `face_axis_distance_delta` / `line_center_pair_distance_delta` /
   `axis_edge_distance_delta`（r142/143/145）不变。
2. **新增** `kind == MateKind::Coincident`：`line(first)`/`line(second)` 取 `Axis` 或 `Edge`
   的 `(anchor, direction)`，任一为 `Face`/`Center` 则 `None`；否则返回
   `line_coincident_delta(first_anchor, first_direction, second_anchor, second_direction, flipped)`。
   因此覆盖 `(Axis, Axis)`、`(Axis, Edge)`、`(Edge, Axis)`；`(Edge, Edge)` 不含 Axis，
   不进入该块，仍走下面 normal 分支的既有边–边逻辑。
3. `(Axis, Axis)` 解构（其它混合组合解构失败返回 `None`，如 `(Axis, Center)`/`(Axis, Face)`）：
   - `Distance` 仍走 `line_pair_distance_delta`（直接调用，行为不变）；
   - `Parallel`/`Perpendicular`/`Angle` 不变；
   - `Concentric` → `line_coincident_delta(...)`（行为与旧内联公式一致）；
   - 其它 kind → `None`（不变）。
4. 非 Axis 块：`Distance`（face/edge、face/center、line/center）不变；normal 分支的
   `Coincident` 仅处理 `(Face, Face)`（`target = −first_normal`，翻转取反）与
   `(Edge, Edge)`（`target = first_normal`，翻转取反；`rotation_between` + `rotated_about` +
   `T(first_anchor − second_anchor) * rotated`），**逐字未改**；`(Face, Edge)`/`(Edge, Face)`
   仍返回 `None`（校验层 `reference_mix` 拒绝）。

## 4. `apply_mate` 校验（`app_assembly.rs`）

`sub_mode` 校验块内新增公共局部 `line_pair = (first_axis || first_edge) && (second_axis || second_edge)`，
并在末尾 `else` 链的 axis/center 拒绝之前新增空分支条件
`kind == MateKind::Coincident && line_pair && (first_axis || second_axis)`：

- 合法（Coincident）：
  - 既有 `(Face, Face)`（`face_face`，落原 `else` 的 `same_kind`）；
  - 既有 `(Edge, Edge)`（`edge_pair`，落原 `else` 的 `same_kind`；**路径保持**）；
  - 新增 `(Axis, Axis)`、`(Axis, Edge)`、`(Edge, Axis)`（含圆柱轴 `radius: Some` 与圆锥轴
    `radius: None`，任意顺序；命中新分支直接通过）。
- 仍拒绝（Coincident，零写入）：
  - `(Center, Center)`、`(Center, Axis)`、`(Axis, Center)`、`(Center, Face)`、`(Face, Center)`、
    `(Center, Edge)`、`(Edge, Center)` → 落 axis/center 拒绝，消息
    `assembly.mate.concentric_reference: … by a coincident mate when both references are
    linear (axis/edge) …`；
  - `(Face, Axis)`、`(Axis, Face)` → 同上（`line_pair` 为 false，含轴且非合法线性对）；
  - `(Face, Edge)`、`(Edge, Face)` → 落原 `else` 的 `same_kind` 失败，消息
    `assembly.mate.reference_mix: a face mate needs two faces and an edge mate two edges`；
  - 整组件/whole body 的 `Concentric`、`Tangent`/`Symmetric` 校验、数值/查看器校验不变。
- 其它 kind 校验（Distance/Symmetric/Concentric/Tangent/Parallel/Angle/Perpendicular）不变；
  `line_pair` 提升后表达式与原先在 Distance/Symmetric 内各自计算的值逐字相同。

## 5. 新测试 `crates/cad-app/tests/assembly_coincident_line.rs`（1000 行，9 项）

fixture（最小 B-rep + mesh；`FACE0 = brep:face:0/0`、`FACE1 = brep:face:0/1`、
`EDGE = mesh:edge-vertices:0:1`）：

- 100：圆柱轴沿 Z 过原点；101：圆柱轴沿 X 过 (10,5,7)（初始垂直偏斜，线距 5）；
- 103：圆锥轴沿 Z 过 (8,0,0)（`MateRef::Axis.radius = None`）；
- 105：圆柱轴沿 Z 过 (0,0,3)（与 100 同一直线，初始已共线）；
- 200：网格边沿 X 过 (0,4,8)（锚点 (5,4,8)）；201：网格边沿 Z 过 (5,0,0)（锚点 (5,0,5)）；
  202：网格边沿 Z 过原点（锚点 (0,0,5)，与 100 同一直线）；
- 104：球心 (3,0,0) 半径 2（face 0 → `Center`）；107：球心 (10,5,7)（第二个球，供球–球拒绝）。
- 控制 helper 复制自 `assembly_concentric_mate.rs`/`assembly_distance_axis_edge.rs`：
  `install`/`controller_with`、`select`、`execute`、`coincident`、`mateflip`、`undo_depth`、
  `has_diagnostic`、`body_axis`（读取精确 B-rep 圆柱/圆锥 face 0 的 world anchor+direction）、
  `body_edge`（读取显示网格 `0:1` 边中点+方向）、`body_placement`（精确 B-rep placement
  矩阵/平移/缩放）、`assert_same_placement`、`line_distance`（两条无限支撑线的最短距离）、
  `assert_collinear`。

1. `axis_axis_coincident_aligns_two_axes_flips_and_is_idempotent`（100,101）：初始垂直、
   线距 5；`MATE COINCIDENT` → 行 kind/value `None`/`!flipped`/sub_elements `[FACE0,FACE0]`；
   仅 101 移动（100 placement 不变）；第二轴方向 +Z、锚点 (0,0,7)、线距 0、轴向滑动 7 保留；
   undo +1；重复 `MATE COINCIDENT` → 无对象、行数 1、undo 不变；`MATEFLIP` →
   `mateflip.applied` 含 `flipped=true`、flag true、第二轴 −Z、仍共线、锚点仍在 (0,0,7)、
   undo +1、第一组件不动；再重复 `MATE COINCIDENT`（稳态 flipped）无对象/无 undo；
   再 `MATEFLIP` 回到 +Z、flag false、锚点不变。
2. `axis_axis_coincident_is_one_transaction_and_one_undo_step`（100,101）：应用后 undo +1；
   `UNDO` → undo 恢复、两组件 placement 恢复初始、mate 行保留（元数据不进 undo）。
3. `axis_edge_coincident_moves_the_second_edge_and_flips`（100,200）：初始线距 4；解后
   200 移动、100 不动；边方向 +Z、锚点 (0,0,8)、线距 0、轴向滑动 8 保留；undo +1；
   重复无写入；`MATEFLIP` → 边方向 −Z、锚点不变、仍共线；再翻回 +Z。
4. `edge_axis_coincident_moves_the_second_axis_and_flips`（200,100）：解后 200 不动、
   轴 100 移动；sub_elements `[EDGE,FACE0]`；轴向 +X、锚点 (0,4,8)、线距 0、轴向滑动
   （相对边锚点沿 X）−5 保留；undo +1；重复无写入；`MATEFLIP` → 轴 −X、锚点不变、仍共线。
5. `axis_edge_coincident_accepts_a_cone_axis_in_either_order`：圆锥 103（`radius: None`）
   与边 201：圆锥先 → 仅边 201 移到 (8,0,5)、方向 +Z、线距 0、滑动 5 保留，103 不动；
   反向顺序（201 先，103 后）→ 仅圆锥轴 103 移到 (5,0,0)、方向 +Z、线距 0、滑动 −5 保留，
   201 不动；`MATEFLIP` → 圆锥轴 −Z、仍共线。
6. `already_collinear_linear_pairs_write_nothing`：(100,105) 两轴同线 → 有
   `assembly.mate.applied` 诊断但 objects 空、undo 不变、行数 1、两 placement 不变；
   (100,202) 轴+边同线 → 同样无写入、placement 不变。
7. `coincident_axis_edge_row_and_flip_survive_reopen`（100,200）：应用 + `MATEFLIP` 后
   snapshot：mate 行 kind `"coincident"`、sub_elements
   `["brep:face:0/0","mesh:edge-vertices:0:1"]`、无 `value`、`flipped=true`；
   `install_snapshot` 重开 → session 行 kind `Coincident`、flipped true；边方向 −Z、
   仍共线、锚点 (0,0,8)。
8. `coincident_refuses_spheres_planes_and_mixed_face_edge_pairs`：5 组拒绝
   （球+轴、轴+球、球+球、平面+轴、轴+平面）→ 均 `assembly.mate.concentric_reference` 且
   消息含新句 `by a coincident mate when both references are linear (axis/edge)`；
   零 mate 行、undo 不变、所有 fixture body placement 不变；面+边混合另测 →
   `assembly.mate.reference_mix`、零写入。
9. `edge_edge_coincident_keeps_the_existing_face_edge_path`（200,201）：边–边 Coincident
   仍走既有 normal 分支（方向对齐、锚点重合、undo +1、仅第二边移动）；`MATEFLIP` 仍反向
   第二边（−X）且保持共线。

模块内单元测试（`assembly_mate_tests.rs`）：
`concentric_axis_mate_rejects_planar_and_mixed_references` 更新为：
`Coincident(Axis, Axis)` 与 `Coincident(Edge, Axis)` → `Some`；`Coincident(Axis, Face)` →
`None`；`Concentric` 的 face/edge/mixed 拒绝与 `Parallel(Axis, Face)` 拒绝保持。

## 6. 旧拒绝组同步（grep 核对）

- `grep -rn "coincident_reference\|concentric_reference\|reference_mix" crates/cad-app/tests crates/cad-app/src`：
  - `assembly_concentric_mate.rs`（原 L518–536）：两圆柱轴 + `Coincident` 旧断言拒绝 →
    **已移除**（新事实：`(Axis, Axis)` 合法；新测试 §5.1 接受性覆盖）。同函数其它
    whole-component/whole-body/planar/edge/mixed 拒绝均为 `Concentric` 自身规则，未动。
  - `assembly_cone_concentric.rs`（原 L672–684）：两圆锥轴 + `Coincident` 旧断言拒绝 →
    **已移除**（新事实：圆锥轴 `radius: None` 仍带 anchor+direction，`(Axis, Axis)` 合法；
    新测试 §5.5 以圆锥轴+边接受性覆盖）。同函数 concentric 非轴引用拒绝与 symmetric
    `cone symmetric` 拒绝未动。
  - `assembly_sphere_concentric.rs` L888：`[Coincident, Perpendicular]` 配合 sphere+sphere
    （两个 `Center`）→ **仍拒绝**（`assembly.mate.concentric_reference`），未动；L852 等
    `concentric_reference` 用例均为 `Concentric` 自身或混合面拒绝，未动。
  - `assembly_face_mate.rs` L399–407：whole body + face 混合引用 Coincident → 仍
    `assembly.mate.sub_element`/`reference_mix` 拒绝，未动；L183 face–face Coincident 回归不变。
  - `assembly_perpendicular_axis.rs`/`assembly_angle_axis.rs` 的 `concentric_reference`
    用例为轴与面/非轴组合，未动。
  - `assembly_mate_flip_more.rs` L838：whole-component `Coincident`（sub_elements 空）
    `MATEFLIP` 仍 `mateflip.unsupported_kind: coincident`，未动；`(Coincident, 2)` 既有白名单未动。
- `assembly_mate_tests.rs` L497 旧断言 `Coincident(Axis, Axis)` `none` → `some`（事实同步，
  未放宽其它断言；新增 `Edge, Axis` some 与 `Axis, Face` none）。
- 断言未放宽：移除的仅为“新合法组合原本必须失败”的两处旧拒绝用例与单测一行反转；
  其余既有断言逐字保留。

## 7. 语义边界

| 情形 | 行为 |
|---|---|
| 两圆柱/圆锥轴 Coincident | 合法；第二轴绕自身锚点旋转到第一轴方向（翻转时反向），再平移到第一直线上（最近点，轴向滑动自由）；仅第二组件动 |
| 轴–边 / 边–轴 Coincident | 合法（任意顺序）；第二参考（边或轴）组件移动；同样方向对齐 ± + 锚点落第一直线；边端点不约束（无限支撑线） |
| Edge–Edge Coincident | 仍走既有 normal 分支（锚点重合 + 方向对齐，翻转反向），逐字不变 |
| Face–Face / Face–Edge Coincident | 逐字不变（face–face 对齐法向；face–edge 仍 `reference_mix` 拒绝） |
| 初始已共线（同一直线） | delta identity → `transform_is_noop` 跳过，无对象/事务/undo；mate 行仍记录（去重） |
| 迭代/稳态（含 flipped=true） | 第二方向已 = target、锚点已在第一直线 → identity，无写入 |
| `MATEFLIP` | 白名单 `(Coincident, 2)` 已有；翻转 flag → solver 内 `target = −first_dir` → 第二轴/边反向，仍共线，轴向滑动保留；再次 MATEFLIP 翻回；稳态幂等 |
| 第一/第二组件 | 始终只移动第二组件；第一组件 placement 不变（测试逐项断言） |
| 撤销 | 一次 MATE 求解（第二组件更新）一条事务/一步 undo；undo 恢复几何，mate 行/flipped 不进 undo（既有语义）；稳态/拒绝无 undo 变化 |
| 保存/重开 | `tables/mates.json` 行既有结构（kind `coincident`、2 个 components、2 个 sub_elements，如 `brep:face:0/0` + `mesh:edge-vertices:0:1`、无 value、可选 flipped）；重开后 placement 与 flipped 保留，重解稳态无写入 |
| 球心（Center） | 不参与 Coincident：球+轴/球+球/轴+球均 `assembly.mate.concentric_reference` 拒绝（新消息含线性句），零写入 |
| 平面 + 轴 Coincident | 仍拒绝（`line_pair` false），`assembly.mate.concentric_reference` 新消息；零写入 |
| 面 + 边 Coincident | 仍拒绝（`reference_mix`）；零写入 |
| 圆锥轴 (`radius: None`) | 可作 Coincident 线性参考（轴–轴/轴–边/边–轴），仅用 anchor+direction |
| 无 schema/minor/命令/前端变化 | mates 行既有；`MATE`/`MATEFLIP` 命令、`CommandPayload`、前端 TS/TSX、i18n 未改；无用户可见中文新增（新 Rust 诊断英文） |

## 8. i18n / 文档边界

- 无 schema/`FORMAT_MINOR`/命令/命令表/`CommandPayload`/前端 TS/TSX 变化；mates 行结构不变。
- i18n hint（如 `draw.kind.mateflip.hint`）**未改**：可选 hint 本轮跳过；不新增用户可见
  字符串（新 Rust 诊断均为英文），无 `check-i18n.py` 影响。
- 第 146 轮及更早的 `docs/validation-mechanical-ui-r*.md` 与
  `docs/mechanical-command-target.md` 未改（由主控/后续汇总维护）。

## 9. 主控验证命令（全部 **NOT RUN**，NOT VERIFIED）

```bash
cd /home/zenglanmu/sources/rust/yacr-worktrees/r147-coincidentline
cargo test -p cad-app --test assembly_coincident_line --locked
cargo test -p cad-app --test assembly_concentric_mate --locked
cargo test -p cad-app --test assembly_cone_concentric --locked
cargo test -p cad-app --test assembly_sphere_concentric --locked
cargo test -p cad-app --test assembly_face_mate --locked
cargo test -p cad-app --test assembly_distance_axis_edge --locked
cargo test -p cad-app --test assembly_mate_flip_more --locked
cargo test -p cad-app --test assembly_roundtrip --locked
cargo test -p cad-app --lib assembly_mate_tests --locked
cargo test -p cad-app --lib assembly --locked
cargo check -p cad-app --all-targets --locked
cargo clippy -p cad-app --all-targets --locked -- -D warnings
cargo fmt --all -- --check
python3 scripts/check-file-size.py
```

以上均 **NOT RUN**；本轮只执行了编辑文件后的 `rustfmt --edition 2021` 与
`rustfmt --edition 2021 --check`（退出码 0）。文件行数（`wc -l`）：
`mate_line.rs` 52、`assembly_mate.rs` **1000**（≤1000）、`app_assembly.rs` **1000**
（≤1000，零增长）、`crates/cad-domain/src/assembly.rs` 730、
`assembly_coincident_line.rs` **1000**（≤1000）。

风险点（由主控验证确认）：
- `app_assembly.rs` 新增的 Coincident 合法分支为**空 `else if` 块**（为保持 1000 行零增长）；
  rustfmt 保留该写法，但未运行 clippy，若 `clippy -D warnings` 对空分支有意见需改写成
  非空并通过压缩注释/表达式抵消行数。
- `line_coincident_delta` 对方向做 `normalized`，而旧 Concentric 内联用解析时已单位化的
  方向；数值上与旧公式在 1 ULP 级别可能不同（测试用 1e-9 容差），既有 concentric 回归
  测试由主控运行确认。
- 新测试文件恰为 1000 行；后续若 rustfmt 改动或补充断言会超限，需先压缩。
- 新测试 fixture 的期望几何（锚点/方向/undo/重开）未经运行验证，按 §2 公式手工推导。
