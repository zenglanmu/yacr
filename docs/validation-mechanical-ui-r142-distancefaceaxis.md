# 机械设计域能力复刻第 142 轮 lane `distancefaceaxis` 验证文档

范围：`MATE DISTANCE <value>` 支持**平面面 + 平行轴线**距离——一个 `MateRef::Face`（平面面）
与一个 `MateRef::Axis`（圆柱/圆锥面轴线，`radius: Some/None` 均接受），轴与平面平行时
轴到平面的距离 = value；用户选定参考的顺序决定移动哪个组件（面先 → 移动轴组件；轴先 → 移动
平面组件），仅平移、无旋转。轴与平面不平行时没有单一的轴到平面距离，按
`assembly.mate.distance_reference` 拒绝且零写入。第 120 轮面–面、第 138 轮轴–轴、第 139 轮
边–边、第 140 轮平面面–球心、第 141 轮双球心 Distance 行为不变；轴+球心等其它混合组合仍拒绝。

本 lane 是并行子智能体（分支 `solidworks/r142-distancefaceaxis`，工作树
`/home/zenglanmu/sources/rust/yacr-worktrees/r142-distancefaceaxis`，基于 main `1d25cb8f1`，
含第 141 轮全部工作）。**未运行** `cargo test`/`cargo build`/`cargo check`/`cargo clippy`/
`npm`/截图/门禁脚本；仅对改动文件运行了 `rustfmt --edition 2021`（格式，`--check` 退出码 0）。
以下所有验证项均为 **NOT RUN**，运行结论全部 NOT VERIFIED；由主控验证。主仓库
`/home/zenglanmu/sources/rust/yacr` 未改。

## 1. 改动文件

| 文件 | 内容 |
|---|---|
| `crates/cad-app/src/assembly/mate_distance.rs`（128 → **201** 行） | 新增 `face_axis_distance_delta(first, second, value, flipped) -> Option<Transform3>`（两方向分发）与私有 `face_axis_delta(pa, pn, aa, direction, dir, value, flipped)`；模块文档补充 face/axis 对语义；既有 `face_or_center_distance_delta` / `face_center_distance_delta` / `center_pair_distance_delta` 逻辑未改 |
| `crates/cad-app/src/assembly/assembly_mate.rs`（971 → **984** 行） | `sub_element_delta` 的 Axis 块在解包 `(Axis, Axis)` **之前**新增 `MateKind::Distance` 分支：调用 `mate_distance::face_axis_distance_delta`，返回 `Some` 即返回；返回 `None` 继续落到原 `(Axis, Axis)` 解包（Face+Axis 不平行/轴+球心/轴+边 → 解包失败仍返回 `None`）。其它 kind、`(Axis, Axis)` 及 Face/Center Distance 分支不变；更新 `MateRef::Axis` 与 `sub_element_delta` 文档注释 |
| `crates/cad-app/src/app_assembly.rs`（998 → **999** 行） | 子元素校验：抽出 `first_face`/`second_face`（`face_face = first_face && second_face`，`face_center` 改用同两个布尔值），新增 `face_axis = (first_face && second_axis) \|\| (first_axis && second_face)`；Distance 合法 = `face_face \|\| axis_pair \|\| edge_pair \|\| face_center \|\| face_axis`（单行 `valid` 保持行数上限）；`degenerate` 预检扩展为 `(axis_pair \|\| edge_pair \|\| face_axis) && sub_element_delta(Distance, value, refs, false).is_none()`；更新 `assembly.mate.distance_reference` 消息；`MATEFLIP` 文档注释补 planar-face/parallel-axis `DISTANCE`；无 schema/minor/命令变化 |
| `crates/cad-app/src/assembly/mate_flip.rs`（130 → **132** 行） | **仅注释**：`flipped_mate_delta` 文档与 2 子元素 Distance 分支注释补 planar face + parallel axis；逻辑未改（`Distance if sub_elements.len()==2` 仍 `value > 0` 过滤后调 `sub_element_delta(..., true)`） |
| `crates/cad-app/src/assembly/transform_is_noop.rs`（421 → **422** 行） | **仅注释**：one-shot 列表补 `face/parallel-axis`；逻辑未改（`MateKind::Distance` 仍在 `one_shot` 中，稳态强制 `flipped = false`） |
| `crates/cad-domain/src/assembly.rs`（705 → **710** 行） | **仅注释**：`MateKind::Distance` 文档补平面面 + 平行圆柱/圆锥轴线（轴锚点沿平面法向的有符号距离；不平行轴拒绝）；`MateRow.flipped` 文档补 planar-face/parallel-axis `distance`；无字段/serde/schema/minor 变化 |
| `crates/cad-app/tests/assembly_distance_face_axis.rs`（**新**，906 行） | 8 个集成测试 + 最小 fixture/helper（见 §5） |
| `crates/cad-app/tests/assembly_distance_point.rs`（933 → 932 行） | 同步旧拒绝组：其 fixture 的圆柱轴（body 103，轴 `+Y`）与平面 (body 100，法向 `+Z`) **平行**，因此删除 “plane then axis”/“axis then plane” 两项（6 → 4 组拒绝），函数改名 `distance_refuses_center_axis_and_center_edge_without_writing`；模块注释指向新测试；其余 4 组（球心+轴双向、球心+边双向）保持拒绝 |
| `crates/cad-app/tests/assembly_distance_axis.rs`（998 → 996 行） | 同步旧拒绝组：其 fixture 的 cylinder 100 face 1 平面（法向 `+Y`）与 cylinder 101 轴（`+Z`）**平行**，因此删除 “plane then axis”/“axis then plane” 两项（7 → 5 组拒绝），函数改名 `distance_refuses_axis_center_and_degenerate_axes_without_writing`；删除不再使用的 `PLANE` 常量；模块注释指向新测试；其余 5 组（轴+球心双向、重合/共线平行轴）保持拒绝 |
| `docs/validation-mechanical-ui-r142-distancefaceaxis.md`（**新**） | 本文件 |

未改：依赖/`Cargo.lock`/patch；命令名/命令表/语法/`CommandPayload`；前端 TS/TSX 与 i18n
（`draw.kind.mateflip.hint` 未改，见 §7）；`assembly_mate_tests.rs`；`.ymodel` 行结构/
`FORMAT_MINOR`；hole/约束/BOM/loft/导出/状态/前端组件/其它命令；主仓库。

## 2. 公式（`mate_distance.rs` 的 `face_axis_distance_delta` / `face_axis_delta`）

输入 `MateRef::Face { anchor: plane_anchor, normal: plane_normal }`（`resolve_mate_ref` 已按
`face.reversed` 翻转法向并归一）与 `MateRef::Axis { anchor: axis_anchor, direction, radius,
half_angle, apex }`（圆柱 `radius: Some`、圆锥 `radius: None` 均接受；只使用 `anchor`/
`direction`），以及 `value: Option<f64>`、`flipped: bool`。

1. 方向分发：`(Face, Axis)` → `dir = +1`；`(Axis, Face)` → `dir = −1`；其它组合 → `None`
   （由 `apply_mate` 的 `assembly.mate.distance_reference` 拒绝）。
2. `n = normalized(plane_normal)?`；`d = normalized(direction)?`（任一零/非有限 → `None`）。
3. **平行条件**：`if dot(d, n).abs() > 1e-9 { return None; }` —— 轴线与平面平行才存在确定的
   轴到平面距离。`|dot| ≤ 1e-9` 通过；否则 `None` → `apply_mate` 预检拒绝（见 §3）。
4. `v = value.filter(|v| v.is_finite() && *v >= 0.0)?`。
5. `signed = dot(axis_anchor − plane_anchor, n)`（轴锚点在平面法向上的有符号偏移；轴平行于
   平面时轴上任意点的有符号距离相同，故使用轴锚点即可）。
6. `side = if signed < −1e-12 { −1.0 } else { 1.0 }`；`target = if flipped { −side * v } else
   { side * v }`；`shift = target − signed`。
7. `k = dir * (target − signed)`；`delta = Transform3::translation(n * k)` —— **纯平移、无旋转**。
   - **Face 先、Axis 后**（`dir = +1`，移动轴组件）：`k = shift = target − signed`；平移轴锚点
     沿 `n` 使有符号距离 = target；轴向不变，仍平行于平面。
   - **Axis 先、Face 后**（`dir = −1`，移动平面组件）：`k = −shift = signed − target`；平面锚点
     沿 `n` 平移 `−shift` 使轴到平面有符号距离 = target；平面法向不变。
8. 解后 `signed' = signed + k = target`（`|signed'| = v`）；`value = 0` → 轴锚点 signed = 0
   （轴落在平面上；平面先时轴锚点落到平面高度，轴先时平面移到轴锚点高度）。
9. 稳态：`solved_mate_entities` 对 Distance 2 子元素强制 `flipped = false`；当前 `signed =
   side * v = target` 时 `shift = 0` → identity → `transform_is_noop` 跳过 → 无对象更新、无事务、
   无 undo、mate 行不变。
10. `flipped`（MATEFLIP）：`flipped_mate_delta` 先过滤 `value > 0`（零距离无另一侧），再经
    `sub_element_delta(Distance, Some(value), refs, true)` 进入本 helper；当前 `signed = ±v`
    → `side` 取当前符号，`target = −side * v` → 移到另一侧同距离；零距离在预校验即返回 `None`
    → `mateflip.unsupported_reference: the last distance mate has no flipped solution`，零写入。

## 3. `apply_mate` 校验与 `sub_element_delta` 分发

- `app_assembly.rs`（999 行）子元素路径：
  - `first_face`/`second_face` 抽出后，`face_face = first_face && second_face`；
    `face_center = (first_center && second_face) || (second_center && first_face) ||
    (first_center && second_center)`（与 r141 等价）。
  - `face_axis = (first_face && second_axis) || (first_axis && second_face)`。
  - `MateKind::Distance`：`valid = face_face || axis_pair || edge_pair || face_center ||
    face_axis`；`degenerate = (axis_pair || edge_pair || face_axis) &&
    first_ref.zip(second_ref).is_some_and(|(f, s)| sub_element_delta(kind, value, f, s,
    false).is_none())`。
  - 不平行轴的 `(Face, Axis)`/`(Axis, Face)` 在 `sub_element_delta` 返回 `None` → `degenerate`
    → `assembly.mate.distance_reference` 拒绝、零写入；平行轴且 `sub_element_delta` 返回 `Some`
    则记录 mate 行。
  - 消息更新为：
    `assembly.mate.distance_reference: a distance mate needs two planar face references, two
    cylindrical/conical axis face references, two linear edge references, a planar face
    reference and an axis parallel to it, a planar face reference and a spherical centre
    reference or two spherical centre references with a unique separation direction when
    applied to sub-elements`
    （保留旧子串 `two spherical centre references`，`assembly_distance_center.rs` 的断言仍匹配）。
  - 轴+球心仍拒（不满足 `face_axis`/`face_center`）；球心+球心与平面+球心仍合法（既有
    `face_center` 保留）；面–面/轴–轴/边–边不变。
- `assembly_mate.rs::sub_element_delta`（984 行）：
  - Axis 块（`if matches!(first, Axis{..}) || matches!(second, Axis{..})`）开头先处理
    `kind == MateKind::Distance`：`if let Some(delta) =
    mate_distance::face_axis_distance_delta(first, second, value, flipped) { return
    Some(delta); }`。
  - 原 `(Axis, Axis)` 解包 `else { return None; }` 保留在其后：因此 `(Axis, Axis)` Distance
    仍走 `line_pair_distance_delta`（r138 行为不变）；`(Face, Axis)` 平行走新 helper；不平行
    或 `Axis+Center`/`Axis+Edge` 解包失败仍 `None`；其它 kind（Parallel/Perpendicular/Angle/
    Concentric）与 Axis+Face 组合仍 `None`（与既有行为一致，无其它 kind 接受轴+面）。
  - `flag`：`Tangent` 早退；`Concentric` 的 Center+Axis/Axis+Center 分支不受影响。
  - functions 文档注释更新（`face/edge/axis` 与 Distance 列表加 planar-face/parallel-axis）。

## 4. 语义边界

| 情形 | 行为 |
|---|---|
| 平面面 + 轴线，轴与平面平行（`\|dot(d, n)\| ≤ 1e-9`），`value ≥ 0` 有限 | 记录 Distance mate；面先移动轴组件，轴先移动平面组件；仅沿平面法向平移、无旋转；轴方向/平面法向不变 |
| 平面面 + 轴线，轴与平面不平行（`\|dot(d, n)\| > 1e-9`） | 预检 `sub_element_delta` 为 `None` → `assembly.mate.distance_reference` 拒绝，零写入 |
| 圆柱轴 `radius: Some(r)` / 圆锥轴 `radius: None` | 两分支均接受；只使用轴 `anchor`/`direction`，半径/半角/顶点不参与 |
| `value = 0` | 轴落到平面上（signed = 0）；两顺序均可；`MATEFLIP` 因 `value > 0` 过滤被拒，零写入 |
| `MATEFLIP`（`value > 0`） | 移到另一侧同距离（signed 符号翻转）；后续稳态求解保持新侧、不写回 |
| 稳态 `MATE DISTANCE 5` 再次施加 | `signed = target` → `shift = 0` → identity → 无对象更新/无 undo |
| 幂等/撤销 | 一次事务/一步 undo；翻转后 undo 恢复几何，session 行 `flipped` 元数据不回滚（与既有 Distance 一致） |
| 保存/重开 | `tables/mates.json` 行仍为 kind `distance`、value、flipped、sub_elements 两个 `brep:face:0/0`；重开按保存侧求解，已在目标侧则无写入 |
| 轴 + 球心（双向） | 仍 `assembly.mate.distance_reference` 拒绝（不满足 `face_axis`/`face_center`） |
| 平面 + 球心（r140）/ 双球心（r141） | 仍合法且行为不变（新测试对两者做回归） |
| 面–面 / 轴–轴 / 边–边 Distance | 未改（旧测试回归） |
| 无值/负值/NaN/∞ | 既有 `assembly.mate.invalid_value`（`MATE DISTANCE` 值校验先于子元素检查） |
| 三元素选择 | 既有 `assembly.mate.needs_two_components` |
| schema / minor / 命令 / 前端 | 无变化；`tables/mates.json` 行结构不变（`sub_elements` 仍是两个 face 键） |

## 5. 测试（`crates/cad-app/tests/assembly_distance_face_axis.rs`，906 行）

最小 fixture：plane 100 (`z = 0`，法向 `+Z`)；cylinder 101 轴 `+X` 过 `(0, 0, 8)`；
cylinder 102 轴 `+X` 过 `(0, 0, -4)`；cone 103 轴 `+Y` 过 `(0, 0, 6)`；cylinder 104 轴 `+Z`
过 `(0, 0, 3)`（不平行）；sphere 105 中心 `(4, 0, 8)`；sphere 106 中心 `(-2, 3, 1)`。
（face 0 均为各测试所用面键 `brep:face:0/0`；fixture body 构造与 `assembly_distance_point.rs`/
`assembly_distance_axis.rs` 同构。）

1. `a_plane_axis_distance_moves_the_second_axis_and_flips_and_undos`：平面先、轴后；
   轴锚点 `z = 8 → 5`，轴方向 `+X` 不变且仍平行；仅轴组件平移 `(0,0,-3)`、矩阵/scale 不变；
   平面放置不变；`undo_depth + 1`；稳态无写；`MATEFLIP` → `flipped=true`、`z=-5`、signed −5；
   稳态保持 −5；翻回 `flipped=false`、`z=5`；第三次翻转 → `z=-5` 后 `UNDO` 恢复 `z=5` 且
   session 行 `flipped` 保持 true；mate 行 kind/value/components/sub_elements 精确断言。
2. `an_axis_plane_distance_moves_the_second_plane_and_flips`：轴先、面后；平面锚点
   `z = 0 → 3`（signed 5）；轴放置不变；仅平面平移 `(0,0,3)`；稳态无写；`MATEFLIP` → 平面
   `z = 13`（signed −5）；稳态保持 13；翻回 `z = 3`。
3. `a_plane_axis_distance_on_the_negative_side_keeps_that_side_and_flips`：轴 102 初始
   signed −4；`MATE DISTANCE 5` 保持负侧为 −5（轴锚点 `z = -5`，仅轴平移 `(0,0,-1)`，平面不动）；
   `MATEFLIP` → `z = 5`（signed +5）；翻回 −5。
4. `a_cone_axis_distance_works_in_both_orders_and_flips`：圆锥 103（`radius: None`）两顺序
   （平面先/轴先）`MATE DISTANCE 5`；signed 5、轴方向 `+Y` 不变且平行；固定组件不动；移动
   组件仅平移 `(0,0,-1)` / `(0,0,+1)`；一事务/一步 undo；`MATEFLIP` → −5；翻回 +5。
5. `a_zero_plane_axis_distance_puts_the_axis_on_the_plane_and_refuses_mateflip`：两顺序
   `MATE DISTANCE 0`；轴锚点/平面锚点重合高度（面先 = 0，轴先 = 8），signed = 0；
   `MATEFLIP` 报 `mateflip.unsupported_reference: the last distance mate has no flipped
   solution`、`flipped` 保持 false、undo 深度不变、两组件放置不变；稳态 0 距离无写。
6. `distance_refuses_a_non_parallel_axis_and_axis_center_without_writing`：
   - 拒绝组（4）：平面 + 不平行轴（104，轴 `+Z`，法向 `+Z`）、不平行轴 + 平面、轴 + 球心
     （101 + 105）、球心 + 轴；均 `assembly.mate.distance_reference`、无 mate 行、undo 深度不变、
     每个实体放置不变。
   - 回归（合法）：平面 + 球心（100 + 105）`MATE DISTANCE 5` → 球心随平移 `(0,0,-3)`（`z = 5`）；
     双球心（105 + 106）`MATE DISTANCE 5` → 第二球心沿中心线平移 `dir * (5 − √94)`，新中心距 = 5。
7. `a_face_axis_distance_keeps_the_value_and_element_rejections`：平面 + 平行轴选择下
   `MATE DISTANCE` 的 None/−5/NaN/∞ → `assembly.mate.invalid_value` 零写入；三元素 →
   `assembly.mate.needs_two_components` 零写入；两组件放置不变。
8. `a_flipped_plane_axis_distance_survives_reopen_on_the_saved_side`：平面先、轴后
   `MATE DISTANCE 5` + `MATEFLIP`（`z = -5`）；`snapshot_document` 后 mates 表行
   `kind = "distance"`、`value = 5.0`、`flipped = true`、`sub_elements =
   ["brep:face:0/0", "brep:face:0/0"]`、`components = [100, 101]`；`install_snapshot` 重开后
   行与翻转态保留、轴锚点/方向与平面锚点/法向保持、signed = −5；重新选择并求解 `MATE
   DISTANCE 5` → `objects` 空、undo 深度不变、仍在 `z = -5`。

## 6. 旧拒绝组同步（grep 核对）

- `grep -rn "distance_reference" crates/cad-app/tests`：命中 `assembly_distance_face_axis.rs`、
  `assembly_distance_center.rs`、`assembly_distance_face.rs`、`assembly_distance_edge.rs`、
  `assembly_distance_point.rs`、`assembly_distance_axis.rs`、`assembly_mate_flip_more.rs`。
  - `assembly_distance_point.rs`：其 `plane then axis`/`axis then plane` 使用 cylinder 103 轴
    `+Y` 与平面法向 `+Z`（`dot = 0`，**平行**）→ 现合法，已删 2 项（6 → 4）并改名/注释。
  - `assembly_distance_axis.rs`：其 `plane then axis`/`axis then plane` 使用 body 100 的
    face 1 平面（法向 `u = +Y`）与 cylinder 101 轴 `+Z`（`dot = 0`，**平行**）→ 现合法，已删
    2 项（7 → 5）并改名/注释、删除未用 `PLANE` 常量。
  - `assembly_distance_face.rs`：`axis-face`/`face-axis` 用例为 body 102 cylinder 轴 `+Z`
    与 body 100/101 平面法向 `+Z`（`dot = 1`，**不平行**）→ 仍被新预检拒绝，保留 4 组；其余
    `face-edge`/`edge-axis` 仍因组合非法拒绝；无需改。
  - `assembly_distance_edge.rs`：拒绝组为 edge-face/face-edge/edge-axis/axis-edge/
    edge-sphere/sphere-edge 与共线/重合边；无“平面+平行轴”对 → 无需改（10 组保持）。
  - `assembly_distance_center.rs`：拒绝组为球心+轴双向、球心+边双向，消息断言含
    `two spherical centre references`（新消息保留该子串）→ 无需改。
  - `assembly_mate_flip_more.rs`：不可解析的子元素键（INSERT 组件上的 face 键）仍无翻转解 →
    无需改。
- `grep -rn "distance_reference" crates/cad-app/src`：仅 `app_assembly.rs` 的新消息（已更新）。
- `assembly_distance_face_axis.rs` 新拒绝组（不平行轴双向、轴+球心双向）由新测试覆盖。

## 7. 边界与风险点

- **平行条件**：`|dot(axis_direction, plane_normal)| ≤ 1e-9`（双方先归一）。不平行轴没有确定
  的单一轴到平面距离，统一按 `assembly.mate.distance_reference` 拒绝；边界附近（`|dot|` 接近
  1e-9）的浮点行为沿用该容差。
- **仅平移、无旋转**：两个顺序都只构造 `Transform3::translation`；轴方向/平面法向保持；只移动
  用户选择的第二组件（面先移动轴组件，轴先移动平面组件）。
- **value = 0**：轴锚点落在平面上；`MATEFLIP` 对零距离拒绝（`value > 0` 过滤），零写入。
- **轴参考是无限直线**：使用轴锚点的有符号距离（轴平行于平面时沿轴滑动不改变结果）；圆柱/
  圆锥轴只使用 `anchor`/`direction`，`radius`/`half_angle`/`apex` 不参与。
- **旧消息文本**：`assembly.mate.distance_reference` 长消息已更新；仓库内现有测试只断言码或
  `two spherical centre references` 子串。若隐藏测试按旧完整消息精确断言需同步。
- **i18n hint**：`draw.kind.mateflip.hint` 未列平面–轴距离对（任务允许跳过）；本轮无 TS/TSX/i18n
  改动。
- **行数**：`assembly_mate.rs` 984、`app_assembly.rs` 999、`mate_distance.rs` 201、
  `mate_flip.rs` 132、`transform_is_noop.rs` 422、`cad-domain/src/assembly.rs` 710、新测试
  906、`assembly_distance_point.rs` 932、`assembly_distance_axis.rs` 996，均 ≤1000。
- **未改**：依赖/patch、Cargo.lock、命令/语法/payload、`.ymodel` schema/minor、前端、其它
  机械域模块；`assembly_mate_tests.rs` 未改。

## 8. 主控验证命令（本 lane 全部 NOT RUN）

```text
cargo fmt --all -- --check
cargo check -p cad-app -p cad-domain --all-targets --locked
cargo test -p cad-app --test assembly_distance_face_axis --locked
cargo test -p cad-app --test assembly_distance_point --locked
cargo test -p cad-app --test assembly_distance_axis --locked
cargo test -p cad-app --test assembly_distance_face --locked
cargo test -p cad-app --test assembly_distance_edge --locked
cargo test -p cad-app --test assembly_distance_center --locked
cargo test -p cad-app --lib assembly --locked
cargo clippy -p cad-app -p cad-domain --all-targets --locked -- -D warnings
python3 scripts/check-file-size.py
```

预期（NOT VERIFIED）：`assembly_distance_face_axis` 8 passed；`assembly_distance_point` 7
passed（拒绝组 6 → 4，测试数不变）；`assembly_distance_axis` 8 passed（拒绝组 7 → 5，测试数
不变）；`assembly_distance_face`/`edge`/`center` 既有数量不变；`assembly` lib 既有数量不变
（新 helper 为私有，无新增 lib 单测）。全量测试/前端/构建/其它平台均未运行。

## 9. 证据边界

本 lane 只做源码、测试、注释与文档编辑，并对改动文件运行了 `rustfmt --edition 2021 --check`
（格式化，不改变行为）。**所有测试/编译/检查/门禁为 NOT RUN，NOT VERIFIED**；通过与否以主控
在 Linux 主开发宿主的实际执行为准。本轮无布局/命令/前端/截图探针。
