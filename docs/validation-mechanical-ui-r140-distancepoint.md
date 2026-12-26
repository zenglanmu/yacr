# 机械设计域能力复刻第 140 轮 lane `distancepoint` 验证文档

范围：`MATE DISTANCE <value>` 支持**平面面 + 球心（点）**（`MateRef::Face` 的平面锚点/法向 +
`MateRef::Center` 的球心 `{anchor, radius}`，两个顺序）：把移动组件**仅平移**，使球心到平面
的**有符号距离** = value（保持球心当前所在的一侧；`MATEFLIP` 移到另一侧同距离处）。公式与
第 110/111 轮平面–球 `MATE TANGENT` 同构，但目标距离用 `value` 而不是 `radius`。第 120 轮
面–面、第 138 轮轴–轴、第 139 轮边–边 Distance 行为**逐字不变**；其它球心组合（Axis/Edge/
Center）仍拒绝。分支 `solidworks/r140-distancepoint`（工作树
`/home/zenglanmu/sources/rust/yacr-worktrees/r140-distancepoint`，基于 main `f1142dd39`，
含第 139 轮全部工作）。

本 lane 是并行子智能体：未运行 `cargo test`/`cargo build`/`cargo check`/`cargo clippy`/`npm`/
截图/门禁脚本；仅对改动文件运行了 `rustfmt --edition 2021`（格式）与 `--check`。以下所有
验证项均为 **NOT RUN**，运行结论全部 NOT VERIFIED。

## 1. 改动文件

| 文件 | 内容 |
|---|---|
| `crates/cad-app/src/assembly/assembly_mate.rs`（**999** 行） | `sub_element_delta` 在 Axis 块之后、Face/Edge 通用解构之前新增 `if kind == MateKind::Distance` 的 Face/Center 两顺序分支（公式见 §2）；压缩同文件既有注释以保持 ≤1000 行（面/面、轴/轴、Parallel/Perpendicular/Angle 轴分支、Concentric 球心注释；语义不变）；`sub_element_delta` 文档注释补 planar-face/sphere-centre distance；其它 kind 分支逐字未变 |
| `crates/cad-app/src/app_assembly.rs`（**997** 行） | `apply_mate` 子元素校验新增 `face_center = (first_center && second is Face) \|\| (second_center && first is Face)`；`MateKind::Distance` 合法条件变为 `(!face_face && !axis_pair && !edge_pair && !face_center) \|\| degenerate` 才拒绝；`degenerate` 预检仍只对 `axis_pair \|\| edge_pair`（中心对无退化方向）；`assembly.mate.distance_reference` 消息更新为含 “or a planar face reference and a spherical centre reference”；其余分支（Symmetric/Concentric/Tangent/Parallel/通用 else）逐字未变 |
| `crates/cad-app/src/assembly/mate_flip.rs`（127 行） | **仅注释**：`flipped_mate_delta` 文档与 Distance 2 子元素分支注释补 “a planar face and a spherical face centre”；逻辑未改（既有 `Distance if sub_elements.len() == 2` 分支支持该对） |
| `crates/cad-app/src/assembly/transform_is_noop.rs`（418 行） | **仅注释**：one-shot 说明补 face/sphere-centre distance；求解逻辑未改（2 子元素 Distance 既有 one-shot，稳态强制 `flipped=false` 保持当前侧） |
| `crates/cad-domain/src/assembly.rs`（699 行） | **仅注释**：`MateKind::Distance` 文档补平面面+球心保持有符号中心–面距离/仅平移/无旋转；`MateRow.sub_elements` 文档补球面可作 concentric、tangent 及对平面面的 distance；`flipped` 文档补 planar-face/sphere-centre distance；无字段/serde/schema/minor 变化 |
| `crates/cad-app/tests/assembly_distance_point.rs`（新，940 行） | 7 个集成测试（见 §7） |
| `docs/validation-mechanical-ui-r140-distancepoint.md`（新） | 本文件 |

未改：依赖/`Cargo.lock`/patch；命令名/命令表/语法/`CommandPayload`；前端 TS/TSX 与 i18n
（`draw.kind.mateflip.hint` 未改，见 §8/§12）；`assembly_mate_tests.rs`；`assembly.rs`
（模块注册）；`.ymodel` 行结构/`FORMAT_MINOR`；hole/约束/BOM/loft/导出/状态/前端组件/其它
命令；`assembly_distance_face.rs`/`assembly_distance_axis.rs`/`assembly_distance_edge.rs`
既有断言（grep 确认 `distance_reference` 断言均为子串匹配，未按旧完整消息断言）；主仓库
`/home/zenglanmu/sources/rust/yacr` 未改。

## 2. 公式（`sub_element_delta` 的 Face/Center 两顺序分支）

输入 `first`/`second` 为 `MateRef`；`MateRef::Face { anchor, normal }`（平面锚点/单位法向），
`MateRef::Center { anchor, radius }`（球心世界坐标/半径；本公式**不使用 radius**）。

1. `pair = match (first, second)`：
   - `(Face { anchor: pa, normal: pn }, Center { anchor: ca, .. })` → `Some((pa, pn, ca, +1.0))`
     （Face 先、Center 后：**移动球/点组件**，即第二个参考的组件）；
   - `(Center { anchor: ca, .. }, Face { anchor: pa, normal: pn })` → `Some((pa, pn, ca, −1.0))`
     （Center 先、Face 后：**移动平面组件**，即第二个参考的组件）；
   - 其它（Face/Face、Edge/Edge、Center/Axis 等）→ `None`，**不返回**，继续落到既有
     Face/Edge 解构与 Distance 分支（其它 Center 组合因解构不匹配而返回 `None`）。
2. `n = normalized(pn)?`；`v = value.filter(|v| v.is_finite() && *v >= 0.0)?`。
3. `s = dot(ca − pa, n)` —— 球心到平面的有符号距离（沿法向）。
4. `side = if s < −1e-12 { −1.0 } else { 1.0 }`；
   `target = if flipped { −side * v } else { side * v }`。
5. `k = dir * (target − s)`；delta = `Transform3::translation(n * k)` —— **纯平移，无旋转**。
   - Face 先（`dir = +1`，移动球心）：`k = target − s` → 新球心 `ca' = ca + n*(target − s)`，
     `dot(ca' − pa, n) = s + (target − s) = target` ✓。
   - Center 先（`dir = −1`，移动平面锚点）：`k = s − target` →
     新锚点 `pa' = pa + n*(s − target)`，`dot(ca − pa', n) = s − (s − target) = target` ✓。
6. 选择顺序决定哪个组件不动（first 固定，second 的组件平移）；第一组件不动。
7. 与平面–球 `MATE TANGENT`（`mate_tangent.rs` `tangent_delta` 的 Face/Center 两分支）逐项
   同构：`signed`/`side`/`wanted` 公式相同，只是 `wanted` 的 target 从
   `target_distance(signed, radius)`（半径）换成 `value`；两分支的平移方向
   （球 `n*(wanted − signed)` / 平面 `n*(signed − wanted)`）与这里 `n*k` 的符号一致：
   - Face 先：`k = target − s`（同球分支 `wanted − signed`）；
   - Center 先：`k = s − target`（同平面分支 `signed − wanted`）。

## 3. 稳态求解、幂等与翻转（`solved_mate_entities` / `transform_is_noop` / `mate_flip`）

- `transform_is_noop` 的 `one_shot` 已包含 `mate.kind == MateKind::Distance`（未改）：
  两个子元素的 Distance（面–面、轴–轴、边–边或面–球心）在稳态求解中强制
  `flipped = false`，保持当前几何所在的一侧；`MATEFLIP` 命令自己施加一次性翻转 delta。
- **幂等**：未翻转稳态下已解到 `signed = side*value` 时，`target = side*value = s` →
  `k = 0` → identity（`transform_is_noop` 1e-9 容差）→ 无更新、无事务、`objects` 空、
  undo 深度不变、mate 行不变（`has_mate` 去重）。`value = 0` 且已在平面（`s = 0`）时
  `side = +1`、`target = 0 = s`，`k = 0`，同样是 no-op。
- 翻转后稳态：`MATEFLIP` 把 second 移到另一侧（`signed` 符号翻转），下一遍稳态求解取
  当前几何的 `side`，`target` 等于当前 `signed` → identity，**不会翻回去**；`flipped`
  只记录一次性侧移。
- **MATEFLIP**：`flip_last_mate` 白名单既有 `(MateKind::Distance, _)` 未改；
  `flipped_mate_delta` 的 `Distance if sub_elements.len() == 2` 分支对两个引用调用
  `sub_element_delta(Distance, Some(value), first_ref, second_ref, true)`：Face/Center
  两顺序进入新分支（`flipped=true` → `target = −side*v`），得到反向侧平移；`value > 0`
  过滤（0 距离无另一侧，见 §4）；`!transform_is_noop(&delta)` 过滤无效翻转。命令在切换
  session flag 前预校验该 delta；成功后把 delta 应用到工作图，再以切换后的 relations 跑
  `solved_mate_entities`（稳态 `flipped=false` 保持新侧）。每次翻转一事务/一步 undo；
  undo 恢复翻转前几何，但 `session.assembly_mates` 的 `flipped` 标志保留（mate 元数据
  不进 undo 记录）。不可解析引用：`flipped_mate_delta` 返回 `None` →
  `mateflip.unsupported_reference: the last distance mate has no flipped solution`，零写入。
- 保存/重开：`snapshot_document` → `mates_to_table`（既有 `MateTable` 允许 Distance +
  两子元素键 + value ≥ 0 + flipped）→ `install_snapshot` → `mates_from_table` →
  `retain_valid_mates`（平面 face 键解析回 Face，球面 face 键解析回 Center；既有
  `resolve_mate_ref(BrepSurface::Sphere)` 给出 `Center { anchor, radius }`，未改）→
  `apply_mates_to_database` → `solved_mate_entities`（one-shot 用 `flipped=false`，
  保持保存侧）；重开后保持有符号距离、翻转侧、平面锚点/法向，无写入。

## 4. value = 0

- 面 + 球心 Distance 0：`side*0 = 0`；未翻转时 `target = 0`，`k = −s`（Face 先）或
  `k = s`（Center 先）→ 球心移到平面上 / 平面移到过球心处（两侧重合，`signed = 0`）。
- `flipped=true` 对 value=0：`flipped_mate_delta` 以
  `value.filter(|v| v.is_finite() && *v > 0.0)?` 先过滤，`MATEFLIP` 预校验返回 `None`
  → `mateflip.unsupported_reference: the last distance mate has no flipped solution`，零
  写入（与面–面、轴–轴、边–边 Distance 对 value=0 的行为一致）。直接调用
  `sub_element_delta(..., true)` 对 value=0 仍返回 `target = 0` 的平移（两侧重合的
  退化情况），但 `MATEFLIP` 不会走到那里（前置过滤）。
- 球心已在平面上（`s = 0`）时 `MATE DISTANCE 0` 是稳态 no-op；从平面两侧（`s > 0` 或
  `s < 0`）都会移到 `s = 0`。

## 5. `apply_mate` 合法组合与诊断码

值校验（既有、未改）：`(MateKind::Distance, Some(value)) if value.is_finite() &&
value >= 0.0`；无值/负值/NaN/∞ → `assembly.mate.invalid_value: a distance mate needs a
finite, non-negative value`，零写入。

`sub_mode`（两个子元素）校验链顺序：**`Distance`（首位）→ `Symmetric` → `Concentric` →
`Tangent` → `Parallel` → `Angle|Perpendicular && axis && axis` → 通用 `else`**：

| 组合 | 结果 |
|---|---|
| Face + Face（两平面） | 接受（既有面–面 Distance 路径逐字未改） |
| Axis + Axis（圆柱/圆锥任意组合/顺序） | 接受（r138 既有；退化预检同前） |
| Edge + Edge（线性网格边） | 接受（r139 既有；退化预检同前） |
| **Face + Center（平面面 + 球心）** | **新增接受**：`face_center` 为 true；无退化预检（中心对没有“无唯一方向”）；`sub_element_delta(Distance, value, refs, false)` 返回平移 delta |
| **Center + Face（球心 + 平面面）** | **新增接受**：`face_center` 为 true（第二组件为平面组件，平移它） |
| 平面 + 轴 / 轴 + 平面 | 拒绝 `assembly.mate.distance_reference` |
| 球心 + 轴 / 轴 + 球心 | 拒绝 `assembly.mate.distance_reference` |
| 球心 + 球心 | 拒绝 `assembly.mate.distance_reference` |
| 球心 + 边 / 边 + 球心 | 拒绝 `assembly.mate.distance_reference` |
| 边 + 面 / 面 + 边 / 边 + 轴 / 轴 + 边 | 拒绝 `assembly.mate.distance_reference`（既有） |
| 两条边支撑直线共线/重合（平行且垂直分离 ≈0） | 拒绝 `assembly.mate.distance_reference`（r139 退化预检） |
| 两轴线共线/重合（平行且垂直分离 ≈0，非异面） | 拒绝 `assembly.mate.distance_reference`（r138 退化预检） |

拒绝消息（更新）：
`assembly.mate.distance_reference: a distance mate needs two planar face references, two
cylindrical/conical axis face references, two linear edge references or a planar face
reference and a spherical centre reference with a unique separation direction when
applied to sub-elements`。

被接受的面–球心 Distance 建立新行：`kind = distance`、`value = Some(value)`、
`sub_elements = [brep:face:<shell>/<face>, brep:face:<shell>/<face>]`（平面面键与球面键，
可相同或不同）、`flipped = false`；随后 `solved_mate_entities` 只平移第二组件，一个
事务/一步 undo。整组件 Distance（无子元素，两个 INSERT）**不变**（`distance_translation`）；
Face/Edge Coincident/Parallel/Angle/Perpendicular、Concentric、Tangent、Symmetric 与
平面–球 Tangent 的校验与求解分支逐字未变。

## 6. 持久化、schema 与 minor

- `tables/mates.json` 行结构不变：`kind: "distance"`（已有）、`components`、
  `value`（既有距离数值）、`sub_elements: [face 键, sphere face 键]`、`flipped: true`
  （true 才按既有序列化写出）。
- 无新字段、无 schema 版本变化、**无 `FORMAT_MINOR` 提升**（球面 `Center` 引用与
  `brep:face:` 键、concentric/tangent 已有，未改行结构）、无命令名/语法变化、无新
  `CommandPayload`、无前端/TS/TSX 改动。
- 保存/重开见 §3 末条；新测试断言重开后 `kind`/`value`/`flipped`/球心/平面锚点/法向
  保持，且重开稳态再执行 `MATE DISTANCE 5` 无操作（`objects` 空、undo 深度不变、行数 1、
  `flipped` 仍为 true）。

## 7. 测试（全部 **NOT RUN**）

### 新集成测试 `crates/cad-app/tests/assembly_distance_point.rs`（7 项，940 行）

夹具（复制 `assembly_tangent_sphere.rs`/`assembly_distance_axis.rs` 的 fixture/控制/保存
重开 helper；每个组件是 `Body3d`，`BodyExact::Exact(BrepData)` 一个 shell/face 0/face 1，
显示网格为一个三角形以便 `mesh:edge-vertices:0:1` 存在）：
- 100：平面面 `z = 0`，法向 `+Z`（仅 face 0；顶点 `o`、`o+u`、`o+n`）
- 101：球面组件，球心 `(2, 3, 8)`，半径 3（face 0 为 `BrepSurface::Sphere`，face 1 为过
  球心的平面）；有符号距离 `s = 8`（正侧）
- 102：球面组件，球心 `(0, 0, -4)`，半径 2（负侧，`s = -4`）
- 103：圆柱组件，轴线沿 `+Y` 过 `(20, 8, 4)`（face 0 为 `BrepSurface::Cylinder`，供
  Axis 拒绝用例）
- 104：球面组件，球心 `(6, 0, 2)`，半径 1.5（供球心+球心拒绝用例）
- 常量 `FACE = "brep:face:0/0"`（平面/球面/圆柱 face 0 键）、
  `EDGE = "mesh:edge-vertices:0:1"`（供球心+边拒绝用例）
helper：`select`、`mate`/`distance`、`mateflip`、`execute`（Undo）、`undo_depth`、
`has_diagnostic`、`applied_message`、`sphere_face`（读当前球心与半径）、`plane_face`
（读平面锚点与法向）、`body_placement`（exact brep placement）、
`assert_same_placement`、`assert_same_matrix`、`signed_center_distance`（
`dot(center − plane_anchor, normal)`）、`assert_center_distance`、`approx`/`approx_point`。

1. `a_plane_sphere_distance_moves_the_second_sphere_and_flips_and_undos`：
   `MATE DISTANCE 5`（平面 100 先、球 101 后）→ `assembly.mate.applied`、行
   `kind=distance, value=Some(5.0), flipped=false, components=[100,101],
   sub_elements=[FACE,FACE]`；球心 `(2,3,8)` → `(2,3,5)`、有符号距离 = 5、平面锚点/法向/
   placement 不变、球 placement 矩阵不变（无旋转）且平移增量 `(0,0,-3)`、scale 不变；
   一事务/一步 undo；重复 `MATE DISTANCE 5` `objects` 空、行数 1、undo 深度不变；
   `MATEFLIP` → 球心 `(2,3,-5)`、有符号距离 = −5、诊断含 `flipped=true`、`flipped=true`；
   稳态再求解保持 −5 无写入；再翻回 → `(2,3,5)`、`flipped=false`；第三次翻 → `(2,3,-5)`；
   undo → 几何回 `(2,3,5)` 而 `flipped` 保留 true；平面全程不变。
2. `a_sphere_plane_distance_moves_the_second_plane_and_flips`：球 101 先、平面 100 后 →
   `MATE DISTANCE 5`：平面沿 `+Z` 从 z=0 移到 z=3（球心 z=8 → 有符号距离 5）、球心不动、
   球 placement 不变、平面 matrix 不变、平移增量 `(0,0,3)`、一事务/一步 undo；稳态再求解
   无写入；`MATEFLIP` → 平面锚点 z=13（有符号距离 −5）、球不动、稳态保持 z=13；
   再翻回 → 平面 z=3、有符号距离 +5。
3. `a_plane_sphere_distance_on_the_negative_side_keeps_that_side_and_flips`：球 102 中心
   z=−4（`s = −4`）→ `MATE DISTANCE 5` 保持负侧 → 中心 z=−5、有符号距离 −5、平面不动、
   球 matrix 不变、平移增量 `(0,0,-1)`；`MATEFLIP` → 中心 z=+5（有符号距离 +5）；
   `MATEFLIP` 再翻 → 回 z=−5。
4. `a_zero_plane_sphere_distance_puts_the_centre_on_the_plane_and_refuses_mateflip`：对球
   101（s=8）与球 102（s=−4）分别 `MATE DISTANCE 0` → 球心落到平面（z=0，signed=0），
   平面不动；`MATEFLIP` → `mateflip.unsupported_reference: the last distance mate has
   no flipped solution`、`flipped` 仍 false、undo 深度不变、球 placement 不变；
   再执行 `MATE DISTANCE 0` 为稳态无操作（`objects` 空）。
5. `distance_refuses_axis_center_edge_center_and_center_center_without_writing`：8 组拒绝
   ——平面+轴、轴+平面、球心+轴、轴+球心、球心+球心（两顺序）、球心+边、边+球心；均
   `assembly.mate.distance_reference`、mate 行空、undo 深度不变、5 个实体放置逐项不变。
6. `distance_keeps_the_value_and_element_rejections`：`MATE DISTANCE` 无值/负值/NaN/∞ →
   `assembly.mate.invalid_value`，零写入；3 个子元素 → `assembly.mate.needs_two_components`，
   零写入。
7. `a_flipped_plane_sphere_distance_survives_reopen_on_the_saved_side`：
   `MATE DISTANCE 5` + `MATEFLIP`（球心 `(2,3,-5)`、`flipped=true`）→ 快照行
   `kind="distance"`、`value=5.0`、`flipped=true`、`sub_elements=["brep:face:0/0",
   "brep:face:0/0"]`、`components=[100,101]`；重开后行/value/flag/球心/平面锚点/法向
   保持；重新选择后 `MATE DISTANCE 5` 为稳态无操作（`objects` 空、undo 深度不变、
   行数 1、仍 z=−5、flag true）。

### 既有测试/断言同步

- grep 全仓 `distance_reference`：断言均为子串 `assembly.mate.distance_reference`，
  无精确全消息断言，无需同步既有测试。
- `assembly_distance_face.rs`（面–面 Distance）、`assembly_distance_axis.rs`（轴–轴，
  8 项含 plane+axis / axis+sphere 等拒绝）、`assembly_distance_edge.rs`（边–边，含
  edge+sphere / sphere+edge 拒绝）预期全过；本 lane 未改这些文件（新分支仅拦截
  `(Face, Center)`/`(Center, Face)` 的 Distance，其它组合仍落到既有路径/返回 None）。
- 平面–球 Tangent（`assembly_tangent_sphere.rs`、`assembly_tangent_flip.rs` 等）：
  `tangent_delta` 未改，预期全过；球心/轴/球心/球心 Concentric 未改。
- 其它既有回归：`assembly_mate_tests.rs`（单元测试，未改）、
  `assembly_mate_flip_more.rs`、`assembly_mateflip_index.rs`、`assembly_roundtrip*.rs`、
  `assembly_face_mate.rs`、`assembly_parallel_axis.rs`、`assembly_perpendicular_axis.rs`、
  `assembly_angle_axis.rs`、`assembly_concentric_mate.rs`、`assembly_sphere_concentric.rs`、
  整组件 Distance 用例；均 **NOT RUN**。
- 未新增/修改 `assembly_mate_tests.rs` 单元测试（本 lane 由集成测试覆盖公式与 UI/
  持久化全链）。

## 8. i18n / 前端 / 文档

- 无新命令名/命令表/语法/前端按钮/选择过滤；未改任何 TS/TSX，无新增中文硬编码。
- i18n 未改：`draw.kind.mateflip.hint` 现有文案为通用距离翻侧描述，未列距离轴对/边对/
  点对；本 lane 跳过以降低风险（如主控要求可后续补一句“平面与球心”）。`scripts/
  check-i18n.py` **NOT RUN**。
- 本文档是本轮唯一文档改动（未改 `docs/compatibility.md`/release notes/handoff 等）。

## 9. 边界（明确未实现 / 未承诺）

- 只约束**平面面**与**球心（点）**的有符号距离 = value；`MateRef::Center` 是球面中心点，
  **不使用 `radius`**（不是平面–球相切，不保证球面与平面相切）。
- 只平移第二个参考的组件（Face 先 → 移动球/点组件；Center 先 → 移动平面组件），
  **无旋转**；第一组件不动；沿平面法向移动，平面内滑动不约束。
- 选择顺序决定哪个组件不动；“侧”以球心当前在平面法向的哪一侧定义（`s < -1e-12` 为负侧，
  `[-1e-12, ...)` 计为正侧）；`MATEFLIP` 把球心移到另一侧同距离处（signed 符号翻转）。
- `value = 0`：球心落在平面上（两侧重合）；`MATEFLIP` 无另一侧，按既有 `value > 0`
  过滤拒绝、零写入。
- 其它 Center 组合仍拒绝 `assembly.mate.distance_reference`：球心+轴、轴+球心、球心+边、
  边+球心、球心+球心；平面+轴、轴+平面亦拒绝；面–面、轴–轴、边–边 Distance 行为保持
  既有；平面–球 Tangent 保持半径语义（`radius`）不变。
- 中心对无退化方向：`apply_mate` 的 `degenerate` 预检仍只对 `axis_pair || edge_pair`，
  面–球心在任意值下均有解（即使球心已在平面上，`MATE DISTANCE v` 也可把球移离平面）。
- 球心组件是 `Body3d` 精确 B-Rep 的球面 face；网格边键/平面键沿用既有
  `brep:face:`/`mesh:edge-vertices:` 持久化拼写；球面重拓扑改变 face id 会使键失效，
  沿用既有 `retain_valid_mates`/解析失败跳过语义。
- 无 UI 按钮/选择过滤/面板 hint 改动；命令行走既有 `MATE DISTANCE <value>` 语法。

## 10. 主控验证命令（全部 **NOT RUN**）

```bash
# 新集成测试（主目标）
cargo test -p cad-app --test assembly_distance_point --locked
# 受影响的既有测试/回归
cargo test -p cad-app --test assembly_distance_face --locked
cargo test -p cad-app --test assembly_distance_axis --locked
cargo test -p cad-app --test assembly_distance_edge --locked
cargo test -p cad-app --test assembly_tangent_sphere --locked
cargo test -p cad-app --test assembly_tangent_sphere_axis --locked
cargo test -p cad-app --test assembly_tangent_sphere_pair --locked
cargo test -p cad-app --test assembly_tangent_flip --locked
cargo test -p cad-app --test assembly_mate_flip_more --locked
cargo test -p cad-app --test assembly_mateflip_index --locked
cargo test -p cad-app --test assembly_sphere_concentric --locked
cargo test -p cad-app --lib assembly --locked
# 静态/格式/门禁
cargo fmt --all -- --check
cargo clippy -p cad-app -p cad-domain --all-targets --locked -- -D warnings
python3 scripts/check-file-size.py
python3 scripts/check-file-naming.py
python3 scripts/check-i18n.py
python3 scripts/check-command-docs.py
git diff --check
```

以上均 **NOT RUN**；结果由主控在合并/验证阶段填入。

## 11. 已做的唯一检查

- 对 6 个改动/新增 Rust 文件运行 `rustfmt --edition 2021`（格式）并对改动文件运行
  `rustfmt --edition 2021 --check`（仅格式检查，不构建、不运行测试）：无差异（通过）。
- 行数：`crates/cad-app/src/assembly/assembly_mate.rs` **999**（≤1000）；
  `crates/cad-app/src/app_assembly.rs` **997**（≤1000）；`mate_flip.rs` 127；
  `transform_is_noop.rs` 418（仅注释，+1 行）；`cad-domain/src/assembly.rs` 699（仅注释）；
  新测试 `assembly_distance_point.rs` **940**（≤1000）。

## 12. 风险点

1. **未编译验证**：未运行 `cargo check`/`test`/`clippy`；新分支的 `match` 解构、类型
   （`Point3`/`Transform3` 已有导入）与测试夹具按现有签名推断。主控需先跑
   `assembly_distance_point` 及上述回归。
2. **行数余量**：`assembly_mate.rs` 999 行（仅 1 行余量）、`app_assembly.rs` 997 行
   （3 行余量）。后续追加前需先压缩注释（本 lane 已压缩 4 处既有注释，语义未变）。
3. **消息文本变化**：`assembly.mate.distance_reference` 长消息更新为含
   “or a planar face reference and a spherical centre reference”；仓库内断言只检查
   子串，若隐藏测试按旧完整消息断言需同步。
4. **value = 0 翻转语义**：`MATEFLIP` 在 `flipped_mate_delta` 的 `value > 0` 过滤处
   拒绝（零写入），与面–面/轴–轴/边–边 Distance 一致；直接调用 `sub_element_delta(...,
   true)` 对 value=0 仍返回 `target=0` 的平移（两侧重合），但命令层不会走到。
5. **`flipped` 预检**：`flipped_mate_delta` 的 `!transform_is_noop(&delta)` 过滤——球心
   已在平面上且 value=0 时返回的平移也为 0（no-op），但 value=0 已被前置过滤；其它值
   若当前距离恰为另一侧同值（例如 `s = -value` 且 row.flipped 与几何不一致的伪造行）
   会返回 no-op 并拒绝翻转，沿用既有面–面语义。
6. **`draw.kind.mateflip.hint`**：未列距离点对/轴对/边对；本 lane 未改 i18n。
7. **数值几何**：测试用 `approx`（1e-9）断言锚点/球心/平移增量；共线/共面判定依赖
   `side` 的 `-1e-12` 阈值与 `transform_is_noop` 的 1e-9 容差（与平面–球 Tangent /
   面–面 Distance 同一路径）。若主控发现稳态写入（非 no-op），检查该阈值。
8. **夹具**：球面组件的 face 0 为 `BrepSurface::Sphere`、face 1 为过球心的平面，网格
   为单三角形；`resolve_mate_ref` 对 `brep:face:0/0` 返回 Center（与既有
   `assembly_tangent_sphere.rs` 相同）。若 `validate_mesh`/B-Rep 校验另有约束，主控跑
   测试时可能需微调（但与既有球面夹具同构）。
