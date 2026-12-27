# 机械设计域能力复刻第 149 轮 lane `angleperpaxisedge` 验证文档

范围：`MATE PERPENDICULAR` 与 `MATE ANGLE <deg>`（2 个子元素）在既有**面/边**（normal
分支）与**轴–轴**之外，新增支持 **轴–边混合线性参考**：`(Axis, Edge)`、`(Edge, Axis)`
（`MateRef::Axis` 与线性网格边 `MateRef::Edge` 任意顺序；圆柱轴 `radius: Some` 与圆锥轴
`radius: None` 均可）。第二参考所在组件绕**第二参考锚点**旋转，使第二方向垂直于第一方向
（Perpendicular，`MATEFLIP` 取反）或成指定夹角（Angle，`MATEFLIP` 镜像另一侧）；仅旋转、
无平移、位置自由；第一组件不动；一次事务/一步撤销；稳态无写入；保存/重开保留行（含
flipped）；Angle 0°/180° 的 `MATEFLIP` 仍拒绝且零写入。平面/球心混合与三元素组合仍按既有
码拒绝且零写入。无 schema/minor/命令/前端语法变化。

本 lane 是并行子智能体（分支 `solidworks/r149-angleperpaxisedge`，工作树
`/home/zenglanmu/sources/rust/yacr-worktrees/r149-angleperpaxisedge`，基于 main
`927f66779`，含第 148 轮全部工作）。**未运行**任何 `cargo test`/`cargo build`/`cargo check`/
`cargo clippy`/`cargo fmt`/`npm`/`npx tsc`/任何截图命令/门禁脚本；仅对 7 个改动 Rust 文件运行
`rustfmt --edition 2021` 与 `rustfmt --edition 2021 --check`（退出码 0）。以下所有构建/测试/
门禁验证项均为 **NOT RUN**，运行结论全部 **NOT VERIFIED**；由主控验证。主仓库
`/home/zenglanmu/sources/rust/yacr` 未改。

## 1. 改动文件

| 文件 | 行数 | 内容 |
|---|---|---|
| `crates/cad-app/src/assembly/mate_line.rs` | 78 → **130** | 新增 `pub(crate) fn line_perpendicular_delta(first_direction, second_anchor, second_direction, flipped) -> Option<Transform3>`：`target = direction_at_angle(first_direction, second_direction, FRAC_PI_2)?`，`flipped` 取反，`rotation_between(second_direction, target)?`，`rotated_about(second_anchor, &rotation)`（仅旋转）；新增 `pub(crate) fn line_angle_delta(first_direction, second_anchor, second_direction, value, flipped) -> Option<Transform3>`：调用 `super::mate_flip::angle_side_delta(MateKind::Angle, value, first_direction, second_direction, second_anchor, flipped)`（与轴–轴 Angle 同一 helper） |
| `crates/cad-app/src/assembly/assembly_mate.rs` | 1000 → **987**（压缩 13 行） | Axis 块（`matches!(first, Axis) || matches!(second, Axis)`）在 Coincident/Parallel 分支之后、`(Axis,Axis)` 解构之前新增 `kind == Perpendicular \|\| kind == Angle` 分支：`linear_reference` 取两参考（Axis/Edge 任意混合），分别调 `line_perpendicular_delta` / `line_angle_delta`，覆盖 Axis–Axis、Axis–Edge、Edge–Axis；原 `(Axis,Axis)` 内联 Perpendicular/Angle 分支删除（同一 helper 接管，行为逐字不变）；Distance/Coincident/Parallel/Concentric 与 Edge–Edge/Face–Face/Face–Edge normal 分支未改 |
| `crates/cad-app/src/app_assembly.rs` | 1000 → **997**（零增长） | 子元素校验链 `else if matches!(kind, MateKind::Angle \| MateKind::Perpendicular) && line_pair {}`（`line_pair = (first_axis \|\| first_edge) && (second_axis \|\| second_edge)`；Axis–Axis/Edge–Edge/Axis–Edge/Edge–Axis 通过；Edge–Edge 与 Face–Face 既有接受性不变）；通用 `concentric_reference` 消息把 “when both references are axes” 改为 “when both references are linear (axis/edge)”，保留其余子串（含 “by a coincident mate when both references are linear (axis/edge)”） |
| `crates/cad-app/src/assembly/mate_flip.rs` | 142 → **143**（仅注释） | `angle_side_delta` 文档补“face/edge directions or two linear (axis/edge) references”；逻辑未改（`MATEFLIP` 白名单已有 `(Angle/Perpendicular, _)`，经 `sub_element_delta(..., true)` 生成一次性 delta） |
| `crates/cad-app/src/assembly/transform_is_noop.rs` | 431（仅注释） | one-shot 注释把 angle/perpendicular 的线性参考从“two cylindrical/conical axes”改为“two linear axis/edge references”，说明对线性对 `angle_side_delta` 从当前第二方向推导侧别；逻辑未改（`Angle \| Perpendicular` 仍 one-shot，稳态 `flipped=false`） |
| `crates/cad-domain/src/assembly.rs` | 731 → **732**（仅注释） | `MateKind::Angle` / `Perpendicular` 文档扩展为任意两个线性参考（两轴、两边、轴+边任意顺序）绕第二参考锚点仅旋转；`flipped` 语义不变 |
| `crates/cad-app/tests/assembly_angle_perpendicular_axis_edge.rs` | **新**，987 行 | 9 个集成测试 + 最小 fixture/helper（见 §5） |
| `docs/validation-mechanical-ui-r149-angleperpaxisedge.md` | **新** | 本文件 |

未改：`crates/cad-app/src/assembly/assembly_mate_tests.rs`（grep 无 axis+edge
Perpendicular/Angle 为 `None` 的旧断言）；既有 `assembly_angle_axis.rs`/
`assembly_perpendicular_axis.rs`/`assembly_cone_concentric.rs`/`assembly_sphere_concentric.rs`/
`assembly_face_mate.rs`/`assembly_mate_flip_more.rs`/`assembly_parallel_axis_edge.rs`（旧拒绝
组均只含平面/球心/整组件等仍拒绝组合，无需移除）；依赖/`Cargo.lock`/patch；命令名/命令表/
语法/`CommandPayload`；前端 TS/TSX 与 i18n；`.ymodel` 表结构/`FORMAT_MINOR`；hole/约束/BOM/
loft/导出/状态/前端组件/其它命令；主仓库。

## 2. 公式

### 2.1 Perpendicular（`mate_line::line_perpendicular_delta`）

输入：第一方向 `first_direction`、第二锚点 `second_anchor`、第二方向 `second_direction`、
`flipped`。

1. `target = direction_at_angle(first_direction, second_direction, FRAC_PI_2)?`
   （`direction_at_angle`：`reference = normalized(first_direction)?`，取 `second_direction`
   在 `first_direction` 垂直平面上的投影单位方向 `perpendicular`（共线/零投影时用
   `normalized(cross(reference, helper))` 确定性垂直方向，helper 依 `reference.x.abs() < 0.9`
   取 +X 或 +Y）；`target = reference*cos(π/2) + perpendicular*sin(π/2)`，即与第一方向成 90°、
   尽量靠当前第二方向；对轴 Z 与默认边 Z 共线情形为 `cross(+Z,+X)=+Y`）；
2. `target = if flipped { −target } else { target }`；
3. `rotation = rotation_between(second_direction, target)?`（同向 → identity；一般角 → 最短轴
   旋转；反向 → 确定性 180° 轴）；
4. 返回 `rotated_about(second_anchor, &rotation)`（`T(anchor) * R * T(−anchor)`），仅旋转、
   无平移。

与 r135 `(Axis,Axis)` Perpendicular 的内联公式逐项一致，因此轴–轴行为不变。解后
`|dot(axis_dir, edge_dir)| < 1e-6`；第二方向为当前第二方向在第一/第二方向平面内的最近
垂直方向；`second_anchor' = second_anchor`（锚点世界坐标不变；第二组件 placement 平移项可能
随旋转变化）；位置/偏移自由。稳态 `direction_at_angle(first, current, π/2) = current` →
`rotation = identity` → `rotated_about(anchor, identity) = identity` → `transform_is_noop`
跳过，无对象/事务/undo。`flipped=true` 时第二方向反向（`dot = −1`，仍垂直），再翻回；undo 恢复
几何但保留 flipped flag（既有语义）。

### 2.2 Angle（`mate_line::line_angle_delta`）

直接调用 `mate_flip::angle_side_delta(MateKind::Angle, value, first_direction,
second_direction, second_anchor, flipped)`（与 r136 轴–轴 Angle、面/边 Angle 同一 helper）：

1. `radians = value.filter(|v| v.is_finite() && (0.0..=180.0).contains(v))?.to_radians()`
   （无值/负值/超 180/NaN/∞ → `None`，`app_assembly` 或 delta 处按既有
   `assembly.mate.invalid_value` 拒绝；`value` 来自 `MATE ANGLE <deg>`）；
2. 若 `flipped`：`radians.sin().abs() < 1e-12`（0°/180°）→ `None`（`MATEFLIP` 预校验拒绝
   `mateflip.unsupported_reference: the last angle mate has no flipped solution`，零写入）；
   否则 `sweep = −radians`；未翻转 `sweep = radians`；
3. `target = direction_at_angle(first_direction, second_direction, sweep)?`（在当前第二方向
   所在侧成 `radians`；共线时确定性垂直平面方向，例如轴 Z 与边 Z 取 `cross(+Z,+X)=+Y`）；
4. `rotation = rotation_between(second_direction, target)?`；
5. 返回 `rotated_about(second_anchor, &rotation)`，仅旋转、无平移。

解后 `dot(axis_dir, edge_dir) = cos(value)`（保留当前侧符号），无符号夹角 = `value`；
`second_anchor` 不动。稳态（第二次相同 MATE ANGLE、重开重解）`direction_at_angle(first,
current, radians) = current` → identity → 无写入（`Angle` one-shot：稳态 solver 强制
`flipped=false`）。`MATEFLIP` 镜像到第一方向另一侧（如轴 Z + 边从 30° 侧镜像为
`dir1 + dir0 = 2·cos30°·axis`，x/叉积符号翻转），再 `MATEFLIP`（或 `MATEFLIP <index>`）翻回；
undo 恢复翻转前几何且保留 flag。

## 3. `sub_element_delta` 分发（`assembly_mate.rs`）

Axis 块（至少一方为 `MateRef::Axis`）内：

1. `Concentric` 的 Center/Axis 特例（sphere–sphere / sphere–axis）逐字未改；
2. `Distance`：`face_axis_distance_delta` / `line_center_pair_distance_delta` /
   `axis_edge_distance_delta`（r142/143/145）不变；
3. `Coincident`（r147）：`linear_reference` → `line_coincident_delta` 不变；
4. `Parallel`（r148）：`linear_reference` → `line_parallel_delta` 不变；
5. **新增** `kind == Perpendicular || kind == Angle`：`linear_reference(first)` 取
   `first_direction`，`linear_reference(second)` 取 `second_anchor, second_direction`；
   Perpendicular → `line_perpendicular_delta`，Angle → `line_angle_delta`。覆盖 `(Axis,Axis)`、
   `(Axis,Edge)`、`(Edge,Axis)`；`(Axis,Face)`/`(Axis,Center)` 在 `linear_reference` 返回
   `None`（与先前一致）；
6. `(Axis,Axis)` 解构（其它混合组合失败 → `None`）：`Distance` 仍 `line_pair_distance_delta`；
   Concentric 仍 `line_coincident_delta`；原 Perpendicular/Angle 内联分支已删除；
7. 非 Axis 块（`(Edge,Edge)`、`(Face,Face)`、`(Face,Edge)` 等）：normal 分支的
   Coincident/Parallel/Perpendicular/Angle 逻辑逐字未改（Edge–Edge 与 Face+Edge 既有行为
   不变：Edge–Edge Angle/Perpendicular 经 normal 分支 `angle_side_delta`；Face+Edge Angle/
   Perpendicular 在 `app_assembly` 仍按 `assembly.mate.reference_mix` 拒绝）。

## 4. `apply_mate` 校验与消息（`app_assembly.rs`）

`line_pair = (first_axis || first_edge) && (second_axis || second_edge)`。

- 合法（Angle/Perpendicular）：
  - `(Axis, Axis)`（圆柱/圆锥轴，任意两顺序）；
  - `(Axis, Edge)`、`(Edge, Axis)`（新）；
  - `(Edge, Edge)`（`line_pair` 为真；原经 else `same_kind = edge_pair` 合法，现在先命中
    该分支，几何仍 normal 分支，结果不变）；
  - `(Face, Face)`：`line_pair` 为假 → else `same_kind = face_face` 仍合法（既有）。
- 仍拒绝（零写入）：
  - `(Face, Axis)` / `(Axis, Face)`：`line_pair` 假，else 中 `first_axis || second_axis` →
    `assembly.mate.concentric_reference: an axis or spherical-centre face reference is only
    accepted by a concentric mate, by an angle, parallel or perpendicular mate when both
    references are linear (axis/edge), by a coincident mate when both references are linear
    (axis/edge), or by a tangent mate against a plane, another spherical face, a cylindrical
    face or a conical face`；
  - `(Center, Axis)` / `(Axis, Center)` / `(Center, Edge)` / `(Edge, Center)`：同
    `assembly.mate.concentric_reference`（含球心）；
  - `(Face, Edge)` / `(Edge, Face)`（如轴体平面 face 1 + 边）：`assembly.mate.reference_mix`；
  - 3 个参考：`assembly.mate.needs_two_components`；`MATE ANGLE` 无值/负值/超 180/NaN →
    `assembly.mate.invalid_value`；
  - 整组件带情况与其它 kind 校验不变。
- 通用消息中旧句 “when both references are axes” 改为 “when both references are linear
  (axis/edge)”；保留旧子串 “by a coincident mate when both references are linear
  (axis/edge)”（`assembly_coincident_line.rs` 仍断言该句）以及 `assembly.mate.concentric_reference`
  前缀、`MATE ANGLE`/`MATE PERPENDICULAR` 命令语法。

## 5. 新测试 `crates/cad-app/tests/assembly_angle_perpendicular_axis_edge.rs`（987 行，9 项）

fixture（最小 B-rep + mesh；`FACE0 = brep:face:0/0`、`EDGE = mesh:edge-vertices:0:1`）：

- 100：圆柱轴 Z 过原点（face 1 平面法向 +Y）；
- 103：圆锥轴 Z 过 (8,0,0)（`MateRef::Axis.radius = None`）；
- 104：球心 (3,0,0)、半径 2（仅 face 0 球面）；
- 200：网格边沿 +X 过 (0,4,8)，锚点 (5,4,8)；
- 202：网格边沿 +Z 过原点，锚点 (0,0,5)（与轴 100 初始共线）；
- 203：网格边与 +Z 成 30° 过 (0,6,0)（初始即满足 30° 夹角）；
- 204：平面体（face 0 法向 +Z，z=5）。

控制 helper 复制/裁剪自 `assembly_angle_axis.rs`、`assembly_perpendicular_axis.rs`、
`assembly_parallel_axis_edge.rs`、`assembly_distance_axis_edge.rs`：`controller_with`、`select`、
`execute`、`mate_with_value`、`perpendicular`、`angle_mate_with_value`、`angle_mate`、
`mateflip`、`mateflip_index`、`undo_depth`、`has_diagnostic`、`body_axis`
（精确 B-rep face 0 圆柱/圆锥的 world anchor+direction）、`body_edge`（显示网格 `0:1` 边中点
+方向）、`body_placement`、`assert_same_placement`、`unsigned_angle`。

1. `axis_first_edge_second_perpendicular_rotates_the_edge_and_flips`（100 轴先，202 边后）：
   初始共线（dot=1）；`MATE PERPENDICULAR` → 行 kind Perpendicular、value None、
   `!flipped`、sub_elements `[FACE0, EDGE]`；轴 100 placement/锚点/方向不变；边 202 方向
   变为确定性回退 `+Y = cross(+Z,+X)`（`dot(edge,axis) ≈ 0`、`edge ≈ +Y`）、边锚点
   (0,0,5) 不变；undo +1；重复 MATE 无写入、undo 不变、行数 1；`MATEFLIP` → 
   `mateflip.applied`、flag true、边方向与翻转前 `dot ≈ −1`、仍垂直、锚点不变、undo +1；
   `MATEFLIP 1` 翻回方向、flag false；再
   `MATEFLIP`（反向）后 `UNDO` → 几何回翻转前、flag 保留 true；轴 100 全程不变。
2. `edge_first_axis_second_perpendicular_rotates_the_axis_and_flips`（202 边先，100 轴后）：
   初始共线；行 sub_elements `[EDGE, FACE0]`；边 202 placement/锚点/方向不变；轴 100 方向
   变 `+Y`（`dot(axis, expected) ≈ 1`、`dot(axis,edge) ≈ 0`）、锚点 (0,0,0) 不变、placement
   平移项不变；undo +1；重复无写入；`MATEFLIP` → 轴反向（`dot = −1`，仍垂直）、锚点不变；
   `MATEFLIP 1` 翻回方向、flag false；再 `MATEFLIP` 后 `UNDO` → 几何翻回、flag 保留 true；
   边 202 不变。
3. `cone_axis_and_edge_are_perpendicular`：圆锥 103（`radius: None`）先 + 边 202 后 →
   `MATE PERPENDICULAR` 成功、行 Perpendicular；圆锥 placement/锚点/方向不变；边方向
   `+Y` 且 `|dot(edge, Z)| ≈ 0`、锚点 (0,0,5) 不变。
4. `axis_first_edge_second_angle_rotates_the_edge_and_mirrors_when_flipped`（100 轴先，200
   边后）：初始 90°（+X）；`MATE ANGLE 30` → 行 Angle、value Some(30)、`!flipped`、
   sub_elements `[FACE0, EDGE]`；轴 100 placement/锚点/方向不变；边 200 锚点 (5,4,8) 不变；
   方向 = `cos30·Z + sin30·X`（`dot(edge,axis) ≈ cos30`、无符号角 30°、与期望方向
   `dot ≈ 1`）；undo +1；重复 `MATE ANGLE 30` 无写入、undo 不变；`MATEFLIP` → 同角镜像
   （`dir1 + dir0 ≈ 2·cos30·axis`、x 分量与 `cross(axis,dir)` 的 y 符号翻转）、锚点不变、
   flag true、undo +1；`MATEFLIP 1` → 方向回 dir0、flag false；再 `MATEFLIP` 后 `UNDO` → 几何回
   dir0、flag 保留 true；轴 100 全程不变。
5. `edge_first_axis_second_angle_forty_five_degrees_moves_the_axis`（202 边先，100 轴后）：
   初始共线（+Z）；`MATE ANGLE 45` → 行 Angle、value Some(45)、sub_elements `[EDGE,
   FACE0]`；边 202 placement/锚点/方向不变；轴 100 方向 `= cos45·Z + sin45·Y`（无符号角
   45°、锚点 (0,0,0) 不变）；undo +1；重复无写入。
6. `already_perpendicular_and_angle_axis_edge_pairs_write_nothing`：
   - 轴 100 Z + 边 200 X（已垂直）`MATE PERPENDICULAR` → `assembly.mate.applied`、
     objects 空、undo 不变、行数 1（kind Perpendicular）；无写入由 objects/undo 断言；
   - 轴 100 Z + 边 203（已 30°）`MATE ANGLE 30` → objects 空、undo 不变、行 Angle/value
     30、边仍与 +Z 成 30°。
7. `perpendicular_and_angle_axis_edge_rows_survive_reopen`：
   - Perpendicular：100+202 应用 + `MATEFLIP` 后 snapshot 行 kind `"perpendicular"`、
     `flipped=true`、sub_elements `["brep:face:0/0","mesh:edge-vertices:0:1"]`、无 value；
     `install_snapshot` 重开 → 行 Perpendicular + flipped true；边方向与快照前一致且
     仍垂直 Z、锚点不变、轴 100 仍 +Z；重开稳态再 MATE → objects 空、undo 不变、行数 1；
   - Angle：100+200 `MATE ANGLE 30` + `MATEFLIP` 后 snapshot 行 kind `"angle"`、
     value 30、`flipped=true`、sub_elements 同上；重开 → 行 Angle/value 30/flipped true；
     边方向与快照前一致、与 Z 无符号夹角 30°、锚点不变；重开稳态再 MATE ANGLE 30 →
     objects 空、undo 不变、行数 1、flag 仍 true。
8. `axis_edge_angle_and_perpendicular_refuse_invalid_and_mixed_pairs_without_writing`：
   选择 (100 FACE0, 200 EDGE) 时 `MATE ANGLE` 值 None/-1/180.5/NaN → 均
   `assembly.mate.invalid_value`、零 mate、undo 不变；6 组 concentric_reference
   （平面+轴、轴+平面、球心+轴、轴+球心、球心+边、边+球心）与 2 组 reference_mix（轴体
   平面 face 1 + 边、边 + 轴体平面 face 1）对 Angle 30 与 Perpendicular 双向均拒、
   零 mate、undo 不变；3 元素 `[(100,FACE0),(202,EDGE),(200,EDGE)]` 对两种 kind →
   `assembly.mate.needs_two_components`；全部 fixture body placement 不变。
9. `mateflip_refuses_degenerate_axis_edge_angle_flips_without_writing`：`MATE ANGLE 0` 与
   `MATE ANGLE 180`（100+200）成功求解后 `MATEFLIP` → 均
   `mateflip.unsupported_reference: the last angle mate has no flipped solution`；flag 仍
   false、行数 1、undo 不变、边方向与锚点不变（零写入）。

## 6. 旧拒绝组 / 消息同步（grep 核对）

- `grep -rn "when both references are axes" crates`：仅 `app_assembly.rs` 通用消息一处命中
  （已改为 “when both references are linear (axis/edge)”）；测试与其它源码无旧断言。
- `grep -rn "concentric_reference" crates/cad-app/tests`：命中 `assembly_perpendicular_axis.rs`
  （平面/轴、球心/轴等仍拒）、`assembly_angle_axis.rs`（同）、`assembly_coincident_line.rs`
  （断言消息含 `by a coincident mate when both references are linear (axis/edge)`，已保留）、
  `assembly_cone_concentric.rs`（仅模块注释；拒绝循环已移除 Perpendicular，保留其它组合）；
  均无 axis+edge Perpendicular/Angle 旧拒绝用例需要移除或改名。
- `assembly_mate_tests.rs`：`Perpendicular`/`Angle` 单测仅使用 Axis–Axis 或 Edge–Edge/Face，
  无 axis+edge 为 `None` 的旧断言；未改。
- `assembly_sphere_concentric.rs`：`sphere faces are refused` 仍为球面+轴，按
  `assembly.mate.concentric_reference` 前缀拒绝，未改（消息子串前缀保留）。
- `assembly_face_mate.rs` / `assembly_mate_flip_more.rs` / `assembly_parallel_axis_edge.rs`/
  `assembly_roundtrip*` 未改；`assembly_mate_flip_more` 的 face/face 与 origin Angle/
  Perpendicular flip 语义沿用既有 `angle_side_delta`/`origin_angle_flip_delta`，未受影响。
- 未放宽任何既有断言：本轮仅改通用消息中旧句并新增 Axis–Edge 接受性测试；旧拒绝组合
  （面+轴/轴+面/球心组合/三元素）仍在新增测试中按原错误码/前缀逐组断言。

## 7. 语义边界

| 情形 | 行为 |
|---|---|
| 轴–轴 Perpendicular/Angle | 合法，行为与 r135/r136 逐字一致（现经 `line_*_delta` helper，公式同） |
| 轴–边 / 边–轴 Perpendicular | 合法任意顺序；第二参考组件绕第二锚点旋转到 90° 最近方向（或 flipped 反向）；仅旋转；锚点世界坐标不变；偏移自由 |
| 轴–边 / 边–轴 Angle | 合法任意顺序；旋转到 `value` 度（0..=180）当前侧目标（或 flipped 镜像另一侧）；仅旋转；锚点不变；稳态幂等 |
| 圆锥轴（`radius: None`）– 边 | 合法；仅用 anchor+direction，不要求半径/半角/apex |
| Edge–Edge / Face–Face Angle/Perpendicular | 既有 normal 分支不变（合法） |
| Face+Edge / Face+Axis / 球心组合 | 仍拒绝（`reference_mix` / `concentric_reference`），零写入 |
| 初始已垂直 / 已 30° | delta identity → `transform_is_noop` 跳过，无对象/事务/undo；mate 行仍记录（去重）；重开稳态同 |
| 稳态（含 flipped=true 的 Angle/Perp） | one-shot：稳态 solver 强制 `flipped=false`；当前方向已在目标上 → identity，无写入；重开同 |
| `MATEFLIP` | 白名单已有；Perp → target 取反（仍垂直、方向反向）；Angle → `angle_side_delta` 镜像另一侧；0°/180° Angle flip 返回 None → `mateflip.unsupported_reference` 零写入；再翻回/undo 语义照既有 Angle/Perp flip 测试（undo 回几何、保留 flag） |
| 第一/第二组件 | 始终只旋转第二组件；第一组件 placement 不变（测试断言） |
| 撤销 | 一次 MATE 求解一条事务/一步 undo；undo 恢复几何，mate 行/flipped 不进 undo；稳态/拒绝无 undo 变化 |
| 保存/重开 | `tables/mates.json` 行既有结构（kind `perpendicular`/`angle`、2 components、2 sub_elements、Angle value、可选 flipped）；重开后 placement 与 flipped 保留，重解稳态无写入 |
| 无 schema/minor/命令/前端变化 | mates 行既有；`MATE`/`MATEFLIP` 命令、`CommandPayload`、前端 TS/TSX、i18n 未改；新 Rust 诊断英文 |

## 8. i18n / 文档边界

- 无 schema/`FORMAT_MINOR`/命令/命令表/`CommandPayload`/前端 TS/TSX 变化；mates 行结构不变。
- i18n hint **未改**：`draw.kind.mateflip.hint` 的“角度配合（含两轴线对）”“轴线垂直配合”
  措辞未同步到“轴/边线性参考”；可选 hint 本轮跳过，记录为遗留。不新增用户可见字符串（新
  Rust 诊断/测试文本均为英文），无 `check-i18n.py` 影响。
- 第 148 轮及更早的 `docs/validation-mechanical-ui-r*.md` 与
  `docs/mechanical-command-target.md` 未改（由主控/后续汇总维护）。

## 9. 主控验证命令（全部 **NOT RUN**，NOT VERIFIED）

```bash
cd /home/zenglanmu/sources/rust/yacr-worktrees/r149-angleperpaxisedge
cargo test -p cad-app --test assembly_angle_perpendicular_axis_edge --locked
cargo test -p cad-app --test assembly_angle_axis --locked
cargo test -p cad-app --test assembly_perpendicular_axis --locked
cargo test -p cad-app --test assembly_parallel_axis_edge --locked
cargo test -p cad-app --test assembly_cone_concentric --locked
cargo test -p cad-app --test assembly_sphere_concentric --locked
cargo test -p cad-app --test assembly_face_mate --locked
cargo test -p cad-app --test assembly_mate_flip_more --locked
cargo test -p cad-app --test assembly_coincident_line --locked
cargo test -p cad-app --lib assembly_mate_tests --locked
cargo check -p cad-app --all-targets --locked
cargo clippy -p cad-app --all-targets --locked -- -D warnings
cargo fmt --all -- --check
python3 scripts/check-file-size.py
```

以上构建/测试/门禁命令均 **NOT RUN**；本轮仅运行 `rustfmt --edition 2021` 与
`rustfmt --edition 2021 --check`（7 文件，退出码 0）。行数按 `wc -l` 读取：
`mate_line.rs` 130、`assembly_mate.rs` **987**、`app_assembly.rs` **997**、
`mate_flip.rs` 143、`transform_is_noop.rs` 431、`crates/cad-domain/src/assembly.rs` 732、
`assembly_angle_perpendicular_axis_edge.rs` **987**。

风险点（由主控验证确认）：
- 未运行编译/clippy/fmt：`line_perpendicular_delta`/`line_angle_delta` 的
  `super::mate_flip::angle_side_delta` 路径与 `direction_at_angle`（经
  `use super::*` 的 `pub(crate)` 重导出）可见性、测试文件导入/借用/类型与行为均未经运行
  验证；期望几何（方向/锚点/翻转/undo/重开/拒绝）按 §2 公式手工推导。
- 测试文件 987 行，已通过 `rustfmt --edition 2021 --check`，距 1000 行上限余 13 行；后续
  追加断言前需先压缩。
- `assembly_mate.rs` 由 1000 降至 987；`app_assembly.rs` 由 1000 降至 997，后续追加需继续
  压缩注释腾行。
- 既有 `assembly_mate_flip_more`/`assembly_angle_axis`/`assembly_perpendicular_axis` 回归
  未运行；通用消息文本变更（“axes”→“linear (axis/edge)”）若被外部文档/测试按旧全文
  匹配需同步（grep tests 仅见 preserving 的 Coincident 子串与错误前缀）。
