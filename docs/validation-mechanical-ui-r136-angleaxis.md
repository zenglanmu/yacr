# 机械设计域能力复刻第 136 轮 lane `angleaxis` 验证文档

范围：`MATE ANGLE <deg>` 支持**两个圆柱/圆锥 B-Rep 面轴线**（两个 `brep:face:`
子元素解析为 `MateRef::Axis`），只旋转第二组件使其轴线与第一轴线成指定角度（保持第二轴
当前所在的一侧），`MATEFLIP` 把第二轴镜像到第一轴另一侧的同角解。分支
`solidworks/r136-angleaxis`（工作树
`/home/zenglanmu/sources/rust/yacr-worktrees/r136-angleaxis`，基于 main
`f0411aa6f`，含第 135 轮全部工作）。

本 lane 是并行子智能体：**未运行任何 `cargo test`/`cargo build`/`cargo check`/
`cargo clippy`/`cargo fmt`/`npm`/截图/门禁脚本命令**；只编辑源码、测试、i18n 与文档，
所有验证由主控统一运行。以下所有验证项均为 **NOT RUN**，运行结论全部 NOT VERIFIED。

## 1. 改动文件

| 文件 | 内容 |
|---|---|
| `crates/cad-app/src/assembly/assembly_mate.rs` | `sub_element_delta` 的 `Axis/Axis` 分支：在 `Perpendicular` 分支之后、`if kind != MateKind::Concentric { return None; }` 之前新增 `MateKind::Angle` 分支，直接调用既有 `super::mate_flip::angle_side_delta(kind, value, first_direction, second_direction, second_anchor, flipped)`；`Parallel`/`Perpendicular`/`Concentric` 分支逐字未改；`resolve_mate_ref` 注释与 `sub_element_delta` 文档注释补 Angle |
| `crates/cad-app/src/app_assembly.rs` | `apply_mate` 子元素校验链：原 r135 的 `else if kind == MateKind::Perpendicular && first_axis && second_axis` 改为 `else if matches!(kind, MateKind::Angle \| MateKind::Perpendicular) && first_axis && second_axis` 合法分支（空块保留注释）；通用 `else` 的 `concentric_reference` 消息改为 “by an angle, parallel or perpendicular mate when both references are axes”；`flip_last_mate` 文档注释补 axis-pair ANGLE 并压缩数行，文件 999 → **998 行**（≤1000） |
| `crates/cad-app/src/assembly/transform_is_noop.rs` | **仅注释**：`one_shot` 说明补两轴 Angle 的稳态语义（`angle_side_delta` 从当前第二轴方向取 ⟂ 侧，未翻转稳态保留 MATEFLIP 后所在侧并幂等）；求解逻辑未改（`one_shot = matches!(mate.kind, MateKind::Angle \| MateKind::Perpendicular)` 既有） |
| `crates/cad-domain/src/assembly.rs` | **仅注释**：`MateKind::Angle` 文档补两轴线对参考形状、目标方向、只旋转/不平移与 flipped 镜像；`MateRow.sub_elements` 注释补圆柱/圆锥面被 angle/parallel/perpendicular 接受；`MateRow.flipped` 注释补 axis-pair `angle`；无字段/serde/schema/minor 变化 |
| `crates/cad-app/src/assembly/assembly_mate_tests.rs` | 新增单元测试 `an_axis_angle_mate_rotates_about_the_anchor_and_mirrors_when_flipped`（见 §7） |
| `crates/cad-app/tests/assembly_angle_axis.rs`（新，910 行） | 7 个集成测试（见 §7） |
| `crates/cad-ui-core/i18n/zh-CN.json` / `en.json` | 成对更新 `draw.kind.mateflip.hint` 的角度配合一句：补“含两轴线对 / faces/edges or two axes”。键集未变；`check-i18n.py` **NOT RUN** |
| `docs/validation-mechanical-ui-r136-angleaxis.md`（新） | 本文件 |

未改：依赖/`Cargo.lock`/patch；命令名/命令表/语法/`CommandPayload`；前端 TS/TSX；
hole/约束/BOM/loft/导出/状态/前端组件/其它命令；`.ymodel` 行结构/`FORMAT_MINOR`；
`mate_flip.rs`（复用既有 `angle_side_delta`，未改）；`MateRef` 持久化键；主仓库
`/home/zenglanmu/sources/rust/yacr` 未改。

## 2. 两轴角度公式（`sub_element_delta` 的 Axis/Axis 分支）

记 `first = MateRef::Axis { anchor: a1, direction: d1 }`、
`second = MateRef::Axis { anchor: a2, direction: d2 }`；`d1`/`d2` 已由
`resolve_mate_ref` 归一化为世界单位方向。圆柱给 `radius = Some(r)`，圆锥给
`radius = None`；角度公式**不使用 radius**，两者都接受，选择顺序任意（先选者为 first）。

1. 入口：`matches!(first, Axis) || matches!(second, Axis)` 后解构 `(Axis, Axis)`，
   非双轴返回 `None`（`apply_mate` 已先按 `concentric_reference` 拒绝混搭）。
   `Parallel`、`Perpendicular` 既有分支保持在前；`Angle` 分支位于 `Perpendicular`
   之后、`if kind != MateKind::Concentric { return None; }` 之前；其它 kind 仍返回
   `None`。
2. 值校验（复用 `mate_flip.rs::angle_side_delta`）：
   `radians = value.filter(|v| v.is_finite() && (0.0..=180.0).contains(v))?.to_radians()`；
   非有限/缺值/越界返回 `None`。`MATE ANGLE` 命令层另有既有校验（见 §4）。
3. 扫描角：
   `sweep = if flipped { if radians.sin().abs() < 1e-12 { return None; } -radians } else { radians }`；
   即 `flipped=true`（一次性 `MATEFLIP`）时 0°/180° 无另一侧，返回 `None`。
4. 目标方向：
   `target = direction_at_angle(d1, d2, sweep)?`
   `= cos(sweep)·d1 + sin(sweep)·normalize(d2 - dot(d2,d1)·d1)`。
   即目标位于 `d1` 与 `d2` 张成的平面内，与 `d1` 的夹角为 `sweep`；
   ⟂ 方向的符号取自**当前** `d2` 在 ⟂`d1` 平面上的投影（保留当前侧）；若 `d2` 与 `d1`
   共线（投影为零），取确定性垂直方向 `normalize(cross(d1, helper))`，
   `helper = X` 若 `|d1.x| < 0.9`，否则 `Y`（对 `d1 = +Z` 得 `+Y`）。
   因此 `dot(d1, d2') = cos(radians)`，`acos(clamp(dot,-1,1)) = radians`（0..180）。
5. 旋转：`rotation = rotation_between(d2, target)?`。既有 helper 规则：同向 identity；
   恰反向取确定性垂直轴做 180° 旋转；其它用 `normalize(cross(d2, target))` 与
   `acos(clamp(dot,-1,1))` 构造最短旋转的 Rodrigues 矩阵。
6. delta：`delta = rotated_about(a2, rotation) = T(a2)·R·T(-a2)`。固定 `a2`
   （第二组件轴锚点不动），只改变方向；**没有平移分量**，两轴可以保持原有偏移，
   不要求同轴/相交/共面，沿轴位置与径向偏移保持自由；第一组件不动。

与面/边 Angle 完全一致：`sub_element_delta` 的 Face/Edge 分支对
`MateKind::Angle | MateKind::Perpendicular` 同样调用
`angle_side_delta(kind, value, first_normal, second_normal, second_anchor, flipped)`。

## 3. 稳态求解、幂等与 one-shot（`solved_mate_entities` / `transform_is_noop`）

- `transform_is_noop` 的 `one_shot` 划分**未改**：
  `matches!(mate.kind, MateKind::Angle | MateKind::Perpendicular) || Distance ||
  (Tangent && plane-cylinder)`。两子元素 `Angle`（含轴–轴）在稳态求解中把
  `flipped` 强制为 `false`（一次性翻转由 `MATEFLIP` 执行；稳态只保持当前几何所在的一侧）。
- **关键语义核对**：`angle_side_delta` 未翻转时使用 `sweep = +radians`，但
  `direction_at_angle(d1, d2, radians)` 的 ⟂ 方向来自当前 `d2` 的投影，而不是固定全局
  法向。因此：
  - 若当前 `d2` 已在第一轴某一侧的 `a` 角（`d2 = cos a·d1 + sin a·u`，`u` 为任意
    ⟂`d1` 单位向量），则 `projection = cos a`、
    `normalize(d2 - projection·d1) = u`、`target = cos a·d1 + sin a·u = d2`，
    `rotation_between(d2, d2)` 命中 `cos > 1 - 1e-12` 返回 identity。
  - 翻转后 `MATEFLIP` 把第二轴镜像到另一侧 `d2' = cos a·d1 - sin a·u`；下一遍
    未翻转稳态求解用 `normalize(d2' - cos a·d1) = -u`，`target = d2'`，仍为
    identity。**不会把 −a 侧转回 +a 侧**；`flipped` 标志只记录一次性侧移，稳态不依赖它。
  - 重复求解同一轴对：`has_mate` 按 kind/value/组件集合/`sub_elements` 去重
    （不比较 `flipped`），solver 无更新 → `CommandOutcome::none()`（`objects` 为空、
    无事务、undo 深度不变）。
  - 从初始 60° 解到 30°：目标仍在当前侧的同一平面内，`rotation_between` 取
    `cross(d2, target)` 方向的最短旋转（30°），不绕远路到另一侧；任一初始方向
    （只要非共线反向退化）都按同一规则落到同侧目标。
- `MATEFLIP`：`flip_last_mate` 白名单已包含 `(MateKind::Angle, _)`（既有一行，未改）；
  `side_flip` 分支（Angle/Perpendicular/Distance）经 `flipped_mate_delta` →
  `sub_element_delta(..., true)` 预校验并取得一次性镜像 delta。`flipped_mate_delta`
  用 `!transform_is_noop(&delta)` 过滤无效翻转（两轴 Angle 的镜像旋转非 noop）。
  命令把该 delta 先应用到工作图，再以切换后的 `relations` 调
  `solved_mate_entities`；稳态 `one_shot` 传 `flipped=false`，当前镜像侧为不动点，
  结果保持翻转后方向。再翻一次：镜像回到原侧；锚点不动。每次翻转一事务/一步 undo
  （`DrawingUndoRecord::entity_only`）；undo 恢复翻转前几何，但
  `session.assembly_mates` 的 `flipped` 标志保留（mate 元数据不进 undo 记录）。
- 退化翻转：0°/180° 的 `sin(radians) ≈ 0` → `angle_side_delta(..., true) = None` →
  `flipped_mate_delta = None` → 命令在切换 flag 前返回
  `mateflip.unsupported_reference: the last angle mate has no flipped solution`，
  零写入（几何、flag、undo 深度、mate 行数不变）。不可解析引用同样由该路径拒绝。
- 轴+球心/轴+面/球心+球心等混搭：`apply_mate` 在 solver/事务/任何几何写入之前按
  `assembly.mate.concentric_reference` 拒绝；zero writes。
- 链式配合仍由既有 8 遍有界不动点循环处理；每遍只移动第二组件，更新后重新解析
  子元素。
- 保存/重开：`snapshot_document` → `mates_to_table`（`MateTable` 既有校验允许
  Angle + 两子元素键 + `value` 0..=180 + `flipped`）→ `install_snapshot` →
  `mates_from_table` → `retain_valid_mates`（两个面键解析回 Axis）→
  `apply_mates_to_database` → `solved_mate_entities`；`one_shot` 强制
  `flipped=false`，当前镜像侧为不动点，重开后保持角度、翻转侧与锚点，不漂移。

## 4. `MATE ANGLE <deg>` 合法组合与诊断码（`apply_mate`）

值校验（既有、未改；`app_assembly.rs` 约 116–134 行）：`(MateKind::Angle, Some(value))`
且 `value.is_finite() && (0.0..=180.0).contains(&value)` 才接受；`(MateKind::Angle, _)`
（缺值）与越界/非有限值返回 `CadError::InvalidInput` 消息
`assembly.mate.invalid_value: an angle mate needs a finite value in [0, 180] degrees`，
发生在选择与任何写入之前。命令层 `cad-ui-core` 的 `MATE ANGLE <degrees>` 解析也已在
`assembly.mate.invalid_value` 拒绝非数字/越界（未改）。

`sub_mode`（两个子元素）时校验链顺序为 `Symmetric` → `Concentric` → `Tangent` →
`Parallel` → **新增 `Angle | Perpendicular && first_axis && second_axis` 合法分支** →
通用 `else`：

| 组合 | 结果 |
|---|---|
| Face + Face（两平面） | 落通用 `else`，经 `same_kind` 接受（既有 Angle Face/Face 路径未改） |
| Edge + Edge（两网格边） | 落通用 `else`，经 `same_kind` 接受（既有 Angle Edge/Edge 路径未改） |
| Axis + Axis（圆柱/圆锥任意组合，`radius` Some/None 均可，任意选择顺序） | **新增接受**（走 `matches!(kind, Angle \| Perpendicular)` 合法分支，跳过通用 `else` 的轴/球心拒绝与 `same_kind` 检查） |
| 轴 + 面（任一顺序） | 落通用 `else` → `first_axis \|\| second_axis` → 拒绝 `assembly.mate.concentric_reference` |
| 轴 + 球心（任一顺序） | 落通用 `else` → 拒绝 `assembly.mate.concentric_reference` |
| 球心 + 球心 | 落通用 `else` → 拒绝 `assembly.mate.concentric_reference` |

拒绝消息更新为：
`assembly.mate.concentric_reference: an axis or spherical-centre face reference is
only accepted by a concentric mate, by an angle, parallel or perpendicular mate when
both references are axes, or by a tangent mate against a plane, another spherical
face, a cylindrical face or a conical face`（原 r135 句 “by a parallel or
perpendicular mate …” 补入 angle；仓库内测试只断言
`assembly.mate.concentric_reference` 子串）。

被接受的双轴 Angle 建立新行：`kind = angle`、`value = Some(degrees)`、
`sub_elements = [brep:face:<shell>/<face>, brep:face:<shell>/<face>]`、
`flipped = false`；随后 `solved_mate_entities` 旋转第二组件，一个事务/一步 undo。
整组件 Angle（无子元素，两个 INSERT）**不变**，仍走 `solved_mate_entities` 的 origin
Angle 分支（`local_x_angle_delta(first, second, radians)`，绕世界 Z）。Perpendicular/
Parallel/Concentric 的 Axis 分支逐字未变；Face/Edge Angle 路径未变。

## 5. `MATEFLIP` 与 undo

- `flip_last_mate` 的 kind 白名单与 `side_flip` 分支原已覆盖 `(MateKind::Angle, _)`，
  未改；两轴 Angle 经 `flipped_mate_delta` → 两个子元素 → `sub_element_delta(..., true)`
  得到第一轴另一侧的同角镜像方向，只绕第二锚点旋转。
- 诊断 `mateflip.applied`：裸命令消息含 `angle` 与 `flipped=true/false`；
  `MATEFLIP <n>` 消息含 `mate n of total`。与新测试断言一致。
- undo 语义与既有 Angle/Perpendicular 翻转一致：undo 恢复几何、`flipped` 标志保留。

## 6. 持久化、schema 与 minor

- `tables/mates.json` 行结构不变：`kind: "angle"`（已有）、`components`、
  `value`（既有角度数值，degrees）、`sub_elements: ["brep:face:<shell>/<face>",
  "brep:face:<shell>/<face>"]`、`flipped: true`（true 才按既有序列化写出）。
- 无新字段、无 schema 版本变化、**无 `FORMAT_MINOR` 提升**、无命令名/语法变化、
  无新 `CommandPayload`。
- 保存/重开见 §3 末条；新测试断言重开后 `kind`/`value`/`flipped`/方向/锚点保持，
  且重开稳态再执行 `MATE ANGLE 30` 无操作（`objects` 空、undo 深度不变、行数 1、
  `flipped` 仍为 true）。

## 7. 测试

### 新集成测试 `crates/cad-app/tests/assembly_angle_axis.rs`（全部 **NOT RUN**）

夹具（复制 `assembly_perpendicular_axis.rs` 最小 fixture，另加 106）：`Body3d` +
`BrepShell`/`BrepSurface::{Cylinder,Cone,Sphere,Plane}` + 一个三角形显示网格；
主体 100（圆柱，轴 +Z，锚点原点）、101（圆柱，`placement_x(0.6, (10,5,7))` 斜轴，
初始 34.4°）、102/104（圆锥，X 轴旋转+平移成斜轴，初始 28.6°/45.8°）、103/105（球面，
提供 `Center` 面）、106（圆柱，`placement_x(π/3, (6,-3,2))`，初始 60°）。
helper：`select`、`angle_mate`/`angle_mate_with_value`（`MateKind::Angle` payload）、
`mateflip`、`mateflip_index`、`undo_depth`、`has_diagnostic`、`applied_message`、
`body_axis`、`body_placement`、`assert_same_placement`、`assert_same_translation`、
`unsigned_angle`。

1. `a_cylinder_axis_angle_mate_rotates_only_to_the_requested_angle_and_is_idempotent`：
   两圆柱轴初始 0.6 rad（≠30°）→ `MATE ANGLE 30`（两面）→ `assembly.mate.applied`、
   行 `kind=angle, value=Some(30.0), flipped=false, sub_elements=[face,face]`；
   第二轴 `dot(d1,d2') = cos(30°)`（`acos(dot) ≈ 30°`），目标为初始 `d2` 在
   ⟂`d1` 平面上的投影与 `d1` 按 30° 合成的同侧方向（`dot(target, expected) ≈ 1`）；
   第一组件放置不变；第二锚点与 placement 平移/缩放不变（只旋转）；一事务/一步
   undo；重复 `MATE ANGLE 30` `objects.is_empty()`、行数 1、undo 深度不变、轴保持
   目标方向；undo 恢复第二组件原放置且 mate 行保留。
2. `a_slanted_axis_angle_mate_rotates_to_the_requested_angle_on_its_current_side`：
   初始 60°（106）→ `MATE ANGLE 30`：解后 30°、仍在当前侧的目标方向
   （`dot(target, expected) ≈ 1`）、第二锚点不动（最短路径/同平面规则按实现断言）。
3. `cylinder_and_cone_axes_take_a_forty_five_degree_angle_in_either_order_and_two_cones_too`：
   圆柱→圆锥、圆锥→圆柱、圆锥→圆锥、圆锥→圆锥反向四组；每组初始角 ≠45°、
   `MATE ANGLE 45` 成功、`acos(dot) ≈ 45°`、第二锚点不动、第一锚点/放置不变、
   行 `kind=angle, value=Some(45.0)`。
4. `mateflip_mirrors_an_axis_angle_pair_to_the_other_side_and_undo_keeps_the_flag`：
   两圆柱 `MATE ANGLE 30` → 方向在 −y 侧；`MATEFLIP` → 同无符号角度 30°、
   `dir0 + dir1 = 2cos30°·d1`（跨第一轴镜像）、y 分量符号翻转（另一侧）、锚点不动、
   `flipped=true`、undo 深度 +1、诊断含 `angle` 与 `flipped=true`；`MATEFLIP 1` →
   回到原侧（方向 ≈ dir0）、`flipped=false`、诊断含 `mate 1 of 1` 与
   `flipped=false`；再 flip → 回到镜像侧；undo → 几何恢复翻转前方向而 `flipped`
   保持 true。
5. `a_flipped_axis_angle_mate_survives_reopen_and_keeps_its_angle_and_side`：
   `MATE ANGLE 30` + `MATEFLIP` → 快照行 `kind="angle"`、`value=30.0`、
   `flipped=true`、`sub_elements=["brep:face:0/0","brep:face:0/0"]`；重开后行/
   `value`/flag/镜像方向/30° 夹角/锚点保持；重新选择后 `MATE ANGLE 30` 为稳态无操作
   （`objects` 空、undo 深度不变、行数 1、flag 仍 true）。
6. `angle_axis_refuses_invalid_values_and_mixed_references_without_writing`：
   `MATE ANGLE` 无值/负值/180.5/NaN → `assembly.mate.invalid_value`，mate 行空、
   undo 深度不变；5 组混搭引用（轴+平面面、平面面+轴、轴+球心、球心+轴、球心+球心）
   → `assembly.mate.concentric_reference`，mate 行空、undo 深度不变；7 个实体放置
   逐项不变。
7. `mateflip_refuses_degenerate_axis_angle_flips_without_writing`：
   `MATE ANGLE 0` 与 `MATE ANGLE 180`（两圆柱轴）后 `MATEFLIP` →
   `mateflip.unsupported_reference: the last angle mate has no flipped solution`，
   `flipped` 仍 false、mate 行仍 1、undo 深度不变、轴方向与锚点不变（零写入）。

### 修改的单元测试 `crates/cad-app/src/assembly/assembly_mate_tests.rs`（**NOT RUN**）

- 新增 `an_axis_angle_mate_rotates_about_the_anchor_and_mirrors_when_flipped`：
  两轴（`first=+Z`，`second=(0,-0.6,0.8)`，锚点 `(4,5,6)`，混合 `radius`）→
  `sub_element_delta(Angle, Some(30), ..., false)` 后方向与第一轴 30°、第二锚点不动；
  已到 30° 的轴对求 delta 为 identity（稳态幂等）；`flipped=true` 得同无符号 30°、
  与未翻转目标 `dot < 0.99`（另一侧）、锚点不动；0°/180° flipped 为 `None`；180.5、
  NaN、缺值为 `None`。
- 既有 Face/Edge Angle（`a_face_angle_mate_rotates_the_second_normal_to_the_requested_angle`、
  `an_edge_angle_mate_rotates_the_second_direction_to_the_requested_angle`、
  `flipping_an_angle_or_perpendicular_mirrors_the_second_direction`）未改。

### 既有集成测试（未改，预期回归通过；**NOT RUN**）

- Face Angle、整组件 Angle：`assembly_mate_flip_more.rs`、
  `assembly_mateflip_index.rs`、`assembly_roundtrip` 的
  `assembly_roundtrip_an_angle_mate_rotates_the_second_component.rs` 与
  `assembly_roundtrip_mate_flip_and_lock_rotation.rs`。
- Perpendicular 轴：`assembly_perpendicular_axis.rs`；Parallel 轴：
  `assembly_parallel_axis.rs`；Concentric 轴：`assembly_concentric_mate.rs`/
  `assembly_cone_concentric.rs`/`assembly_sphere_concentric.rs`。
- 旧拒绝循环中无 Angle 轴对用例需要移除/同步（grep `MateKind::Angle` 与
  `assembly_cone_concentric.rs` 的拒绝循环确认）。

## 8. i18n / 前端 / 文档

- 无新命令名/前端按钮/选择过滤；未改任何 TS/TSX（TS/TSX 无新增中文硬编码）。
- i18n 成对更新 `draw.kind.mateflip.hint` 一句（zh-CN/en 对应），键集不变；
  grep 未发现按该 hint 精确文本断言的测试。`scripts/check-i18n.py` 与前端 i18n
  契约测试均 **NOT RUN**。
- 本文档是本轮唯一文档改动（未改 `docs/compatibility.md`/release notes 等）。

## 9. 边界（明确未实现 / 未承诺）

- 两轴夹角**不要求相交或共面**：不约束轴向位置、径向偏移、两轴间距；不约束绕轴
  滚转自由度。只旋转第二组件（绕其轴锚点），第一组件不动。
- 选择顺序决定哪条轴保持不动（first 固定，second 绕自身锚点旋转）。
- 角度是两轴方向之间的无符号夹角 `acos(dot)`（0..180°）；轴向量反向等价于角
  `180°-a`，求解按 `direction_at_angle` 的定向公式（`dot = cos a`）。
- 当前轴与第一轴共线时（夹角 0°/180°）⟂ 投影为零，`direction_at_angle` 使用确定性
  回退方向；此时 0°/180° 目标映射为 ±`d1` 并幂等，不唯一钉住绕轴滚转。
- 圆锥轴贡献 `radius=None`，角度不使用半径/半角；圆柱/圆锥之间无半径约束。
- 球心（`Center`）无方向：Angle 不接受球心，轴+球心、球心+球心、轴+面等混搭按
  `assembly.mate.concentric_reference` 拒绝；Face+Face / Edge+Edge 仍按既有路径接受。
- 已到目标角的轴对重复求解为 identity/无写入；`MATEFLIP` 是一次性镜像，稳态只保持
  当前侧（不记得 flipped 标志，重开仍保持几何侧）；undo 只恢复几何不恢复 flag。
- 0°/180° 无另一侧：`MATEFLIP` 预校验按 `mateflip.unsupported_reference` 拒绝且零写入。
- 越界/非有限角度值：命令层 `assembly.mate.invalid_value`（既有）；直接 helper/持久化
  非法行由 `angle_side_delta` 返回 `None`（solver 跳过该行不写入），`MateTable` 既有
  校验也会拒绝持久化非法值。
- 拓扑编辑改变面号会使子元素键失效，沿用既有 `retain_valid_mates`/解析失败跳过语义。
- 无 UI 按钮/选择过滤/面板 hint 改动；命令行走既有 `MATE ANGLE <deg>` 语法。

## 10. 主控验证命令（全部 **NOT RUN**）

```bash
# 新集成测试（主目标）
cargo test -p cad-app --test assembly_angle_axis --locked
# 单元测试（新轴对 Angle delta 测试 + 既有 assembly 单测）
cargo test -p cad-app --lib assembly --locked
# 受影响的既有测试/回归
cargo test -p cad-app --test assembly_mate_flip_more --locked
cargo test -p cad-app --test assembly_mateflip_index --locked
cargo test -p cad-app --test assembly_roundtrip --locked
cargo test -p cad-app --test assembly_perpendicular_axis --locked
cargo test -p cad-app --test assembly_parallel_axis --locked
cargo test -p cad-app --test assembly_concentric_mate --locked
cargo test -p cad-app --test assembly_cone_concentric --locked
cargo test -p cad-app --test assembly_sphere_concentric --locked
cargo test -p cad-app --test assembly_face_mate --locked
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

## 11. 风险点

1. **未编译验证**：没有运行 `cargo check`/`test`/`clippy`/`fmt`；新分支、测试夹具与
   断言按现有类型/签名与 r135 垂直轴测试推断。主控需先跑
   `assembly_angle_axis` 与 `--lib assembly`。
2. **行数**：`crates/cad-app/src/app_assembly.rs` 998 行（≤1000）；
   `assembly_mate.rs` 909 行；新测试 `assembly_angle_axis.rs` 910 行；
   `assembly_mate_tests.rs` 876 行。后续追加需先压缩/拆分。
3. **空 `else if` 合法分支**：`app_assembly.rs` 的条件与注释沿用 r135 形式；
   若主控 clippy/rustfmt 对 `matches!` 条件换行有不同格式，需按 `cargo fmt` 结果调整
   （注意行数余量仅 2 行）。
4. **消息文本变化**：`assembly.mate.concentric_reference` 长消息新增 “an angle”；
   仓库内 grep 无完整消息精确断言（仅子串 `assembly.mate.concentric_reference`）。
   如有外部/隐藏测试按旧完整消息断言，需要同步。
5. **测试期望的几何值**：`placement_x` 以矩阵约定实现旋转；测试只断言方向 `dot`/夹角、
   镜像关系、锚点不变、placement 平移/缩放保持/恢复，不依赖具体旋转矩阵元素。
   若主控发现数值偏差，优先检查 `transform_geometry` 对 `Body3d` placement 的复合
   方向与 `direction_at_angle` 的平面符号。
6. **稳态幂等阈值**：`rotation_between` 在 `cos > 1 - 1e-12` 返回 identity；重复求解
   依赖数值误差远小于该阈值。若浮点累积使 `transform_is_noop` 判为非 noop，主控需
   检查 `angle_side_delta` 的投影归一化误差（与 r135 Perpendicular 轴稳态同一路径）。
7. **MATEFLIP 预校验**：两轴 Angle 的镜像旋转较小角度（如 0.1° 时旋转 0.2°）仍非
   noop（矩阵偏差约 3e-3 > 1e-9）；仅 0°/180° 由 `sin ≈ 0` 提前返回 `None`，
   由测试覆盖。
