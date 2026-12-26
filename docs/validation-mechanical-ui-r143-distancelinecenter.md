# 机械设计域能力复刻第 143 轮 lane `distancelinecenter` 验证文档

范围：`MATE DISTANCE <value>` 支持**直线（圆柱/圆锥面轴线或线性网格边）与球心（球面面心）距离**——
一个线性参考（`MateRef::Axis` 或 `MateRef::Edge`，均视为无限支持线）与一个 `MateRef::Center`，
以球心到直线的**垂直距离** = value；用户选择顺序决定移动哪个组件（球心先 → 移动轴线/边组件；
线性参考先 → 移动球心组件），仅平移、无旋转。球心已落在线上时用确定性垂直方向
（与 `MATE TANGENT` 球/圆柱同一规则：`cross(d, X)`，`d` 近于 X 时改用 `cross(d, Y)`）。
`MATEFLIP` 把参考移到直线另一侧同距离，零距离无另一侧并按既有
`mateflip.unsupported_reference: the last distance mate has no flipped solution` 拒绝、零写入。
第 120 轮面–面、第 138 轮轴–轴、第 139 轮边–边、第 140 轮平面面–球心、第 141 轮双球心、
第 142 轮平面面–平行轴 Distance 行为不变；平面 + 不平行轴仍拒绝。

本 lane 是并行子智能体（分支 `solidworks/r143-distancelinecenter`，工作树
`/home/zenglanmu/sources/rust/yacr-worktrees/r143-distancelinecenter`，基于 main `91c7034d5`，
含第 142 轮全部工作）。**未运行** `cargo test`/`cargo build`/`cargo check`/`cargo clippy`/
`npm`/截图/门禁脚本；仅对改动文件运行了 `rustfmt --edition 2021`（格式工具，不是验证）。
以下所有验证项均为 **NOT RUN**，运行结论全部 NOT VERIFIED；由主控验证。主仓库
`/home/zenglanmu/sources/rust/yacr` 未改。

## 1. 改动文件

| 文件 | 内容 |
|---|---|
| `crates/cad-app/src/assembly/mate_distance.rs`（201 → **330** 行） | 新增 `line_center_distance_delta(line_anchor, line_direction, center_anchor, value, center_moves, flipped) -> Option<Transform3>`、双方向分发 `line_center_pair_distance_delta(first, second, value, flipped)` 与私有确定性垂直 `perpendicular_to`；模块文档补充 line/centre 对语义；既有 face/centre、centre/centre、face/axis helper 未改 |
| `crates/cad-app/src/assembly/assembly_mate.rs`（984 → **996** 行） | `sub_element_delta` 的 Axis 块（`matches!(first, Axis) || matches!(second, Axis)`）在既有 `face_axis_distance_delta` 之后、`(Axis, Axis)` 解包之前新增 `MateKind::Distance` 调用 `line_center_pair_distance_delta`（`(Center, Axis)`/`(Axis, Center)` 现解出）；normal 分支的 `MateKind::Distance` 块在 `face_or_center_distance_delta` 之后新增同一调用（`(Center, Edge)`/`(Edge, Center)`）；其它 Distance 组合与其它 kind 逐字不变 |
| `crates/cad-app/src/app_assembly.rs`（999 → **1000** 行） | 抽出 `first_edge`/`second_edge`（`edge_pair = first_edge && second_edge`）；`face_center` 扩为 `(first_center && second_face) \|\| (second_center && first_face) \|\| (first_center && (second_center \|\| second_axis \|\| second_edge)) \|\| (second_center && (first_axis \|\| first_edge))`（即原 face/centre + centre/centre + line/centre 四顺序组合；`valid` 表达式不变）；`degenerate` 预检不变（line/centre 不参与提前拒绝，确定性垂直方向兜底）；更新 `assembly.mate.distance_reference` 消息；删除 Axis-Axis Angle/Perpendicular 分支的冗余注释行以保持 ≤1000；无 schema/minor/命令变化 |
| `crates/cad-app/src/assembly/mate_flip.rs`（132 → **133** 行） | **仅注释**：`flipped_mate_delta` 文档与 2 子元素 Distance 分支注释补 cylindrical/conical axis or linear mesh edge + spherical face centre；逻辑未改（`Distance if sub_elements.len()==2` 仍 `value > 0` 过滤后调 `sub_element_delta(..., true)`） |
| `crates/cad-app/src/assembly/transform_is_noop.rs`（422 → **422** 行） | **仅注释**：one-shot 列表补 `axis-or-edge/sphere-centre`；逻辑未改（`MateKind::Distance` 仍在 `one_shot` 中，稳态强制 `flipped = false`） |
| `crates/cad-domain/src/assembly.rs`（710 → **715** 行） | **仅注释**：`MateKind::Distance` 文档补轴线/线性边 + 球面面心的垂直点到支持线距离（仅平移、确定性垂直方向、flipped 另一侧）；无字段/serde/schema/minor 变化 |
| `crates/cad-app/tests/assembly_distance_line_center.rs`（**新**，839 行） | 7 个集成测试 + 最小 fixture/helper（见 §5） |
| `crates/cad-app/tests/assembly_distance_point.rs`（932 → 882 行） | 同步旧拒绝组：删除整个 `distance_refuses_center_axis_and_center_edge_without_writing`（4 组球心+轴/轴+球心/球心+边/边+球心现均合法），删除未用的 `EDGE` 常量，模块注释指向新测试 |
| `crates/cad-app/tests/assembly_distance_axis.rs`（996 → 994 行） | 同步旧拒绝组：删除 `axis then sphere`/`sphere then axis` 2 项（5 → 3 组），函数改名 `distance_refuses_degenerate_axes_without_writing`；未用 body 109/110 从断言集合移除（fixture 保留）；模块注释指向新测试 |
| `crates/cad-app/tests/assembly_distance_center.rs`（792 → 678 行） | 同步旧拒绝组：删除 4 组球心+轴/轴+球心/球心+边/边+球心用例后该拒绝循环为空，删除循环、未用 `EDGE` 常量、`cylinder_body`、`refusal_database`、`unit`、`cross`；函数改名 `distance_refuses_bad_values_without_writing`（保留球心/球心坏值拒绝）；模块注释指向新测试 |
| `crates/cad-app/tests/assembly_distance_edge.rs`（926 → 925 行） | 同步旧拒绝组：删除 `edge-sphere`/`sphere-edge` 2 项（10 → 8 组），函数改名 `distance_refuses_edge_face_edge_axis_and_degenerate_edges_without_writing`，body 212 从断言集合移除（fixture 保留）；模块与 fixture 注释同步 |
| `crates/cad-app/tests/assembly_distance_face_axis.rs`（906 → 905 行） | 同步旧拒绝组：删除 `axis+centre`/`centre+axis` 2 项（4 → 2 组），函数改名 `distance_refuses_a_non_parallel_axis_without_writing`；模块注释指向新测试 |
| `docs/validation-mechanical-ui-r143-distancelinecenter.md`（**新**） | 本文件 |

未改：依赖/`Cargo.lock`/patch；命令名/命令表/语法/`CommandPayload`；前端 TS/TSX 与 i18n
（`draw.kind.mateflip.hint` 未改，见 §7）；`assembly_mate_tests.rs`；`.ymodel` 行结构/
`FORMAT_MINOR`；hole/约束/BOM/loft/导出/状态/前端组件/其它命令；主仓库。

## 2. 公式（`mate_distance.rs` 的 `line_center_distance_delta`）

输入：线锚点 `line_anchor`、线方向 `line_direction`（`Axis.anchor/direction` 或
`Edge.anchor/direction`；`resolve_mate_ref` 已归一方向）、球心 `center_anchor`、`value: Option<f64>`、
`center_moves: bool`（`true` = 第二参为 `Center`，移动球心组件；`false` = 第二参为 `Axis`/`Edge`，
移动直线组件）、`flipped: bool`。

1. `d = normalized(line_direction)?`；`v = value.filter(|v| v.is_finite() && *v >= 0.0)?`。
2. `offset = center_anchor − line_anchor`；`along = dot(offset, d)`；
   `perp = offset − d * along`；`dist = |perp|`（`!dist.is_finite()` → `None`）。
3. `radial = if dist > 1e-12 { perp / dist } else { perpendicular_to(d)? }`；
   `perpendicular_to(d)` 与 `mate_tangent.rs` 的私有同名 helper 同规则：
   `helper = if |d.x| < 0.9 { (1,0,0) } else { (0,1,0) }`，`normalized(cross(d, helper))`
   —— 对 `+Z` 轴为 `+Y`，对 `+X` 边为 `+Z`（测试锁定）。
4. `target = if flipped { −value } else { value }`（沿当前 `radial` 的有符号目标）。
5. `shift = if center_moves { target − dist } else { dist − target }`；
   `delta = Transform3::translation(radial * shift)` —— **纯平移、无旋转**。
   - **center_moves = true**（`(Axis, Center)`/`(Edge, Center)`，移动球心组件）：
     新垂直偏移 = `radial * (dist + shift) = radial * target` → 有符号距离 = `target`，
     `|target| = value`。`flipped` → `target = −value`，中心沿 `radial` 越过直线到另一侧。
   - **center_moves = false**（`(Center, Axis)`/`(Center, Edge)`，移动直线组件）：
     线锚点沿 `radial` 平移后新偏移 `center − (anchor + radial*shift)` 的垂直分量 =
     `radial * (dist − shift) = radial * target` → 有符号距离 = `target`。
   - 稳态 `flipped = false`：`dist = value` 时 `shift = 0` → identity → no-op（幂等）。
6. `value = 0`：`target = 0` → 球心落到支持线上（`center_moves` 时中心沿径向移动 `−dist`；
   直线移动时线锚点沿径向移动 `+dist`）。`MATEFLIP` 在 `mate_flip.rs` 以 `value > 0` 过滤
   零距离 → 拒绝且不写入，与其它 Distance 一致。
7. 中心已在线上（`dist ≈ 0`）：方向用 `perpendicular_to(d)`；`MATE DISTANCE 3` 时球心沿该
   确定性方向移动 `+3`，或直线沿该方向移动 `−3` 使球心位于 +3 侧。
8. 支持线是**无限直线**：用 `perp` 向线方向投影，线方向坐标不参与；线段端点/锚点沿轴滑动
   自由（`center_moves` 时中心沿轴位置不变；线移动时沿自身方向的滑动不改变距离）。

## 3. `apply_mate` 校验与 `sub_element_delta` 分发

- `app_assembly.rs`（1000 行）子元素路径：
  - `first_edge`/`second_edge` 抽出，`edge_pair = first_edge && second_edge`（与 r139 等价）。
  - `face_center`（Distance valid 项）现在覆盖所有含球心的合法组合：
    `(center, face)/(face, center)`、`(center, center)`、`(center, axis)/(center, edge)`、
    `(axis, center)/(edge, center)`。
  - `MateKind::Distance`：`valid = face_face || axis_pair || edge_pair || face_center || face_axis`
    （face_center 已含 line/centre 四顺序）；`degenerate = (axis_pair || edge_pair || face_axis)
    && first_ref.zip(second_ref).is_some_and(|(f, s)| sub_element_delta(kind, value, f, s,
    false).is_none())` —— line/centre 不在此列（中心在线上有确定性方向，不是退化）。
  - 非 Distance 分支对 axis/centre 的既有拒绝不变（`face_center` 变量只在 Distance 的 `valid`
    中使用）。
  - 消息更新为：
    `assembly.mate.distance_reference: a distance mate needs two planar face references, two
    cylindrical/conical axis face references, two linear edge references, a planar face
    reference and an axis parallel to it, a cylindrical/conical axis or a linear edge reference
    and a spherical centre reference, a planar face reference and a spherical centre reference
    or two spherical centre references with a unique separation direction when applied to
    sub-elements`
    （保留既有子串 `two spherical centre references`；新增 `a cylindrical/conical axis or a
    linear edge reference and a spherical centre reference`）。
  - 平面 + 不平行轴仍被拒（`face_axis` 真、`sub_element_delta` 返回 `None` → degenerate）；
    球心+球心、平面+球心、面–面、轴–轴、边–边不变。
- `assembly_mate.rs::sub_element_delta`（996 行）：
  - Axis 块（`matches!(first, Axis{..}) || matches!(second, Axis{..})`）的 `kind == Distance`
    分支先调 `face_axis_distance_delta`（r142，不变），再调 `line_center_pair_distance_delta`：
    `(Center, Axis)` → `center_moves = false`（轴组件移动）；`(Axis, Center)` →
    `center_moves = true`（球心组件移动）；返回 `None` 的组合继续落到原 `(Axis, Axis)` 解包
    （`else { return None; }`），所以轴+中心之外的行为不变。
  - normal 分支的 `MateKind::Distance` 块先调 `face_or_center_distance_delta`（r140/r141，
    不变），再调 `line_center_pair_distance_delta`：`(Center, Edge)` → `center_moves = false`
    （边组件移动）；`(Edge, Center)` → `center_moves = true`（球心组件移动）。
  - 其它 Distance 组合与其它 kind 逐字不变；`Concentric`、`Tangent`、`Angle`、`Parallel`、
    `Perpendicular` 路径未改。
- `mate_flip.rs`：2 子元素 `Distance` 仍以 `value > 0` 过滤后调
  `sub_element_delta(Distance, Some(value), refs, true)` → 新 helper 的 `flipped = true`
  路径；零距离拒绝沿用既有错误消息。
- `transform_is_noop.rs`：`MateKind::Distance` 仍在 `one_shot` 中，稳态 `flipped = false`；
  新 helper 稳态 `dist = value` 时 delta 为 identity 被跳过。

## 4. 语义边界

| 情形 | 行为 |
|---|---|
| 轴线/边支持线 + 球心（四顺序组合），`value ≥ 0` 有限 | 记录 Distance mate；第二参为球心时球心组件平移，第二参为线时线组件平移；仅平移、无旋转；线方向不变 |
| 圆柱轴 `radius: Some(r)` / 圆锥轴 `radius: None` | 都接受；只用 `anchor`/`direction`，半径/半角/顶点不参与 |
| 线性网格边 | 用 `mesh:edge-vertices:<a>:<b>` 解析出的 anchor（中点）与单位 direction；视为无限支持线，端点不约束距离 |
| 中心在线上（`dist ≤ 1e-12`） | 用 `perpendicular_to(d)` 确定性方向（`+Z` 轴 → `+Y`，`+X` 边 → `+Z`）；可解、非退化 |
| `value = 0` | 中心落到线上（轴线穿过球心 / 球心落到边线）；`MATEFLIP` 因 `value > 0` 过滤被拒，零写入 |
| `MATEFLIP`（`value > 0`） | 沿当前 radial 定向到 `−value`：中心在线另一侧同距离（或线锚点移到使中心在另一侧同距离）；后续稳态求解保持新侧、不写回 |
| 稳态 `MATE DISTANCE <value>` 再次施加 | `dist = value` → `shift = 0` → identity → 无对象更新/无 undo |
| 幂等/撤销 | 一次事务/一步 undo；翻转后 undo 恢复几何，session 行 `flipped` 元数据不回滚（与既有 Distance 一致） |
| 保存/重开 | `tables/mates.json` 行仍为 kind `distance`、value、flipped、sub_elements 两个 face 键；重开按保存侧求解，已在目标侧则无写入 |
| 平面 + 球心（r140）/ 双球心（r141） | 仍合法且行为不变（新测试对两者做回归） |
| 平面 + 平行轴（r142） | 不变；平面 + 不平行轴仍 `assembly.mate.distance_reference` 拒绝 |
| 面–面 / 轴–轴 / 边–边 Distance | 未改（旧测试回归） |
| 无值/负值/NaN/∞ | 既有 `assembly.mate.invalid_value`（`MATE DISTANCE` 值校验先于子元素检查） |
| 三元素选择 | 既有 `assembly.mate.needs_two_components` |
| schema / minor / 命令 / 前端 | 无变化；`tables/mates.json` 行结构不变（`sub_elements` 仍是两个既有键） |

## 5. 测试（`crates/cad-app/tests/assembly_distance_line_center.rs`，839 行）

最小 fixture：cylinder 100（face 0 圆柱轴 `+Z` 过原点，半径 3）；sphere 101 中心 `(6, 0, 2)`
（到轴垂直距离 6 沿 `+X`，到边 200 距离 2 沿 `+Z`）；sphere 102 中心 `(0, 0, 5)`（在轴上）；
plane 103（`z = 0`，法向 `+Z`）；sphere 104 中心 `(6, 0, 0)`（在边 200 线上）；mesh edge 200
（`mesh:edge-vertices:0:1`，从 `(0,0,0)` 到 `(10,0,0)`，anchor `(5,0,0)`，方向 `+X`）。
所有 B-rep face 0 键为 `brep:face:0/0`；fixture/helper 与 `assembly_distance_axis.rs`、
`assembly_distance_point.rs`、`assembly_distance_edge.rs`、`assembly_tangent_sphere_axis.rs` 同构。

1. `center_then_axis_distance_moves_the_axis_line`：选择 `(101 FACE, 100 CYL)`（中心先、轴后）；
   `MATE DISTANCE 4` → 轴锚点 `(0,0,0) → (2,0,0)`（`radial*(6−4)`），轴方向 `+Z` 不变，
   球心/球体放置不变，仅轴组件平移（矩阵/scale 不变），`|(C−anchor') 垂直分量| = 4`，
   `dot(C−anchor', +X) = +4`；一步 undo；稳态无写；`MATEFLIP` → `flipped=true`、轴锚点
   `x = 10`、`dot(C−anchor', +X) = −4`、距离仍 4；稳态保持 `x = 10`；翻回 → `flipped=false`、
   `x = 2`；第三次翻转 `x = 10` 后 `UNDO` 恢复 `x = 2` 且 session 行 `flipped` 保持 true。
2. `axis_then_center_distance_moves_the_sphere_center`：选择 `(100 CYL, 101 FACE)`（轴先、中心后）；
   `MATE DISTANCE 4` → 球心 `(4,0,2)`（`radial*(4−6)`），轴锚点/方向/放置不变，球体仅平移；
   稳态无写；`MATEFLIP` → 球心 `x = −4`（`radial*(−4−4)`，另一侧同距离），
   `dot(C−anchor', +X) = −4`；稳态保持 `x = −4`；翻回 → 球心 `(4,0,2)`、`flipped=false`。
3. `edge_center_distance_moves_either_component`：边 200 + 球 101，两顺序：
   - `(200 EDGE, 101 FACE)` → 球心组件移动，球心 `(6,0,3)`（`+1Z`），边不变、仅平移；
   - `(101 FACE, 200 EDGE)` → 边组件移动，边锚点 `(5,0,−1)`（`−1Z`），球心不变 `(6,0,2)`，
     仅边组件平移；两种情形 `|垂直分量| = 3` 且 `dot(C−anchor, +Z) = +3`。
4. `zero_distance_puts_the_center_on_the_line_and_refuses_mateflip`：
   - `(101 FACE, 100 CYL)` `MATE DISTANCE 0` → 轴锚点 `(6,0,0)`，球心到轴距离 0，球体不动；
     `MATEFLIP` 拒绝（`mateflip.unsupported_reference: the last distance mate has no flipped
     solution`）、`flipped` 保持 false、undo 深度不变、轴仍在 `x=6`；稳态 0 距离无写。
   - `(101 FACE, 200 EDGE)` `MATE DISTANCE 0` → 边锚点 `(5,0,2)`，球心在边线上；`MATEFLIP`
     同上拒绝、零写入。
5. `a_center_on_the_line_uses_the_deterministic_perpendicular`：
   - `(100 CYL, 102 FACE)`（轴先、球心 102 在轴上）`MATE DISTANCE 3` → 球心 `(0,3,5)`
     （确定性 `perpendicular_to(+Z) = +Y`），`dot = +3`，轴放置不变；
   - `(102 FACE, 100 CYL)` → 轴锚点 `(0,−3,0)`，球心仍在 `(0,0,5)`，`dot = +3`；
   - `(200 EDGE, 104 FACE)`（球 104 在边线上）`MATE DISTANCE 3` → 球心 `(6,0,3)`
     （确定性 `perpendicular_to(+X) = +Z`），`dot = +3`。
6. `a_line_center_distance_survives_reopen_on_the_saved_side`：`(100 CYL, 101 FACE)` `MATE
   DISTANCE 4` + `MATEFLIP`（球心 `(−4,0,2)`）；`snapshot_document` 后 mates 表行
   `kind = "distance"`、`value = 4.0`、`flipped = true`、`sub_elements =
   ["brep:face:0/0", "brep:face:0/0"]`、`components = [100, 101]`；`install_snapshot` 重开后
   行与翻转态保留、球心 `(−4,0,2)`、轴锚点/方向保持、距离 4；重新选择并求解 `MATE
   DISTANCE 4` → `objects` 空、undo 深度不变、仍在 `x = −4`。
7. `line_center_keeps_the_other_distance_combinations_and_rejections`：
   - 球心+球心（101 + 102）`MATE DISTANCE 5` 仍合法（`assembly.mate.applied`）；
   - 平面+球心（103 + 101）`MATE DISTANCE 4` 仍合法，球心 `z = 4`；
   - 平面 + 不平行轴（100 CYL 轴 `+Z` + 103 平面法向 `+Z`）→ `assembly.mate.distance_reference`
     拒绝（消息含新子串 `a cylindrical/conical axis or a linear edge reference and a spherical
     centre reference`）、无 mate 行、undo 深度不变、两组件放置不变；
   - 合法线/球选择下 `MATE DISTANCE` 的 None/−5/NaN/∞ → `assembly.mate.invalid_value` 零写入；
     三元素 → `assembly.mate.needs_two_components` 零写入；放置不变。

## 6. 旧拒绝组同步（grep 核对）

- `grep -rn "distance_reference" crates/cad-app/tests`：命中 `assembly_distance_face_axis.rs`、
  `assembly_distance_center.rs`、`assembly_distance_face.rs`、`assembly_distance_edge.rs`、
  `assembly_distance_point.rs`、`assembly_distance_axis.rs`、`assembly_mate_flip_more.rs`。
  - `assembly_distance_point.rs`：拒绝组仅剩球心+轴双向、球心+边双向 4 组，现均合法 → 删除
    整个拒绝函数与未用 `EDGE` 常量；模块注释改为指向 `assembly_distance_line_center.rs`。
  - `assembly_distance_axis.rs`：拒绝组中 `axis then sphere`/`sphere then axis`（body 100 + 球
    109）现合法 → 删 2 项（5 → 3），body 集合去掉 109/110，函数改名
    `distance_refuses_degenerate_axes_without_writing`；剩余 3 组重合/共线平行轴保持拒绝
    （轴–轴重合/共线仍 `line_pair_distance_delta` 返回 `None` 的既有行为）。
  - `assembly_distance_center.rs`：4 组拒绝全为球心+轴双向、球心+边双向 → 现均合法；删除
    拒绝循环、未用 `EDGE`/`cylinder_body`/`unit`/`cross`/`refusal_database`；函数改名
    `distance_refuses_bad_values_without_writing`，保留球心/球心坏值拒绝。
  - `assembly_distance_edge.rs`：删除 `edge-sphere`/`sphere-edge` 2 项（10 → 8），body 集合去掉
    212；剩余 edge-face/face-edge/edge-axis/axis-edge 与共线/重合边保持拒绝；函数改名
    `distance_refuses_edge_face_edge_axis_and_degenerate_edges_without_writing`。
  - `assembly_distance_face_axis.rs`：删除 `axis+centre`/`centre+axis` 2 项（4 → 2），函数改名
    `distance_refuses_a_non_parallel_axis_without_writing`；保留平面 + 不平行轴双向拒绝与
    平面/球心、双球心回归。
  - `assembly_distance_face.rs`：`axis-face`/`face-axis` 用例为 cylinder 轴 `+Z` 与平面法向
    `+Z`（`dot = 1`，不平行）→ 仍拒绝；`face-edge`/`edge-axis` 仍组合非法；无需改。
  - `assembly_mate_flip_more.rs`：不可解析的子元素键仍无翻转解 → 无需改。
- `grep -rn "distance_reference" crates/cad-app/src`：仅 `app_assembly.rs` 的新消息（已更新）。
- `assembly_distance_line_center.rs` 覆盖现合法的四顺序组合、确定性垂直、零距离与翻转拒绝。

## 7. 边界与风险点

- **直线参考是无限支持线**：轴线用 `anchor`/`direction`，网格边用中点 anchor 与顶点差单位方向；
  线段端点/轴范围不约束距离；中心/线的沿轴滑动自由。
- **仅平移、无旋转**：两种方向都只构造 `Transform3::translation`（径向 shift）；线方向、球体
  形状/半径不变；只移动用户选择的第二组件。
- **确定性垂直方向**：`|d.x| < 0.9` 用 `cross(d, X)`，否则 `cross(d, Y)`；对 `+Z` 为 `+Y`、对
  `+X` 为 `+Z`（测试锁定）。该规则与 `mate_tangent.rs` 的私有 `perpendicular_to` 相同，
  但本 helper 在自己的模块中复写（未改 1000 行的 `mate_tangent.rs`）；后续若该规则调整需两处同步。
- **`value = 0`**：中心落线；`MATEFLIP` 对零距离按既有 `value > 0` 过滤拒绝、零写入。
- **中心在线时 `MATEFLIP`**：`flipped=true` 目标 `−value` 沿当前确定性 radial，可移到另一侧；
  稳态求解仍 `flipped=false`，不会写回（与其它 Distance 一致）。
- **旧消息文本**：`assembly.mate.distance_reference` 长消息已增长；仓库内现有测试只断言码或
  `two spherical centre references` 子串（保留）。若隐藏测试按旧完整消息精确断言需同步。
- **i18n hint**：`draw.kind.mateflip.hint` 未列直线–球心距离对（任务允许跳过）；本轮无
  TS/TSX/i18n 改动，无新增中文文案。
- **行数**：`mate_distance.rs` 330、`assembly_mate.rs` 996、`app_assembly.rs` **1000**、
  `mate_flip.rs` 133、`transform_is_noop.rs` 422、`cad-domain/src/assembly.rs` 715、新测试
  839、`assembly_distance_point.rs` 882、`assembly_distance_axis.rs` 994、
  `assembly_distance_center.rs` 678、`assembly_distance_edge.rs` 925、
  `assembly_distance_face_axis.rs` 905，均 ≤1000。`app_assembly.rs` 紧贴 1000 上限，后续
  再加行需先压缩既有内容。
- **rustfmt 注意**：`app_assembly.rs` 的 `face_center` 二元链被 rustfmt 固定为 4 行；本 lane
  为保持总行数删除了 Axis-Axis Angle/Perpendicular 分支的既有冗余注释（空分支语义不变）。
- **未改**：依赖/patch、Cargo.lock、命令/语法/payload、`.ymodel` schema/minor、前端、其它
  机械域模块；`assembly_mate_tests.rs` 未改。

## 8. 主控验证命令（本 lane 全部 NOT RUN）

```text
cargo fmt --all -- --check
cargo check -p cad-app -p cad-domain --all-targets --locked
cargo test -p cad-app --test assembly_distance_line_center --locked
cargo test -p cad-app --test assembly_distance_point --locked
cargo test -p cad-app --test assembly_distance_axis --locked
cargo test -p cad-app --test assembly_distance_center --locked
cargo test -p cad-app --test assembly_distance_edge --locked
cargo test -p cad-app --test assembly_distance_face_axis --locked
cargo test -p cad-app --test assembly_distance_face --locked
cargo test -p cad-app --test assembly_tangent_sphere_axis --locked
cargo test -p cad-app --lib assembly --locked
cargo clippy -p cad-app -p cad-domain --all-targets --locked -- -D warnings
python3 scripts/check-file-size.py
```

预期（NOT VERIFIED）：`assembly_distance_line_center` 7 passed；`assembly_distance_point`
7 → 6 passed（删除 1 个空拒绝测试函数，其余测试数不变）；`assembly_distance_axis` 8 passed
（拒绝组 5 → 3，测试数不变）；`assembly_distance_center` 5 passed（拒绝组函数改名）；
`assembly_distance_edge` 6 passed（拒绝组 10 → 8，测试数不变）；`assembly_distance_face_axis`
8 passed（拒绝组 4 → 2，测试数不变）；`assembly_distance_face` 7 passed、
`assembly_tangent_sphere_axis` 既有数量不变；`assembly` lib 既有数量不变（新 helper 为
`pub(crate)`，无新增 lib 单测）。全量测试/前端/构建/其它平台均未运行。

## 9. 证据边界

本 lane 只做源码、测试、注释与文档编辑，并用 `rustfmt --edition 2021` 格式化了改动文件
（格式工具，不是验证）。**所有测试/编译/检查/门禁为 NOT RUN，NOT VERIFIED**；通过与否以主控
在 Linux 主开发宿主的实际执行为准。本轮无布局/命令/前端/截图探针。
