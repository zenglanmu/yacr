# 机械设计域能力复刻第 130 轮 lane `tangentcone` 验证文档（2026-12-27）

范围：`MATE TANGENT` 支持**圆锥面 + 平面**（任意选择顺序）：平面沿圆锥的一条母线相切；
`MATEFLIP` 切到镜像的另一族相切面。分支 `solidworks/r130-tangentcone`（基于 main
`747efe386`，含第 129 轮全部工作）。

本 lane 是并行子智能体：**未运行任何 `cargo test`/`cargo build`/`cargo check`/
`npm test`/`npm run build`/`npx tsc`/截图命令**；只对本次改动的 Rust 文件运行了
`rustfmt --edition 2021` 做格式检查/格式化（不是构建、测试或门禁）。以下所有验证项均为
**NOT RUN**，由主控合并后执行（见 §10）。

## 1. 改动文件

| 文件 | 内容 |
|---|---|
| `crates/cad-app/src/assembly/mate_tangent_cone.rs`（新，492 行） | 圆锥–平面 tangent 几何：`cone_axis` 校验、`cone_side` 两族选择、`plane_cone_delta`（移动圆锥）、`cone_plane_delta`（移动平面）、`tangent_pair_supported_cone`、`tangent_delta_cone` 分发器；含 4 个模块单测 |
| `crates/cad-app/src/assembly/mate_tangent.rs`（998 行） | `tangent_delta` 开头调用 `mate_tangent_cone::tangent_delta_cone`；`tangent_pair_supported` 委托 `tangent_pair_supported_cone`；既有 `Axis` 解构补 `..`；模块/函数注释；单测 helper 的 `Axis` 构造补 `half_angle: None, apex: None` 并更新“无半角圆锥轴被拒”说明 |
| `crates/cad-app/src/assembly/assembly_mate.rs`（862 行） | `MateRef::Axis` 新增 `half_angle: Option<f64>`、`apex: Option<Point3>`；Cylinder 分支补 `None`；Cone 分支计算 `half_angle = atan2(sin_half_angle, cos_half_angle)`（仅当 `sin > 0`、`cos >= 0`、均有限）与 `apex = placement.apply(origin - axis * (radius * cos / sin))`（有限性校验）；轴线解构补 `..`；`Axis` 文档更新 |
| `crates/cad-app/src/assembly.rs`（43 行） | 注册 `mod mate_tangent_cone;` |
| `crates/cad-app/src/app_assembly.rs`（996 行，行数不变） | 仅消息/注释：`assembly.mate.tangent_reference` 消息（3 处）补 “a conical face reference and a planar face reference”；`assembly.mate.unsupported_reference` 补 “cones”；`assembly.mate.concentric_reference` 补 “a conical face”；`mateflip.tangent_unsupported` 两处补圆锥；`flip_last_mate` 文档补 plane/cone |
| `crates/cad-domain/src/assembly.rs`（663 行） | 仅注释：`MateKind::Tangent` 文档补圆锥–平面相切条件与翻转两族；无字段/serde/minor 变化 |
| `crates/cad-app/src/assembly/assembly_mate_tests.rs` | 3 处 `MateRef::Axis { .. }` 构造补 `half_angle: None, apex: None` |
| `crates/cad-app/src/assembly/mate_symmetric.rs` | 1 处单测 `MateRef::Axis { .. }` 构造补 `half_angle: None, apex: None` |
| `crates/cad-app/tests/assembly_cone_concentric.rs` | 旧 “圆锥 tangent 一律拒绝” 改为 `tangent_refuses_cone_pairs_without_a_plane_by_name`：移除 cone+plane / plane+cone 两组（现为合法），保留 cone+cone、cylinder+cone、cone+cylinder 三组拒绝并断言空 mate 行；头部注释同步 |
| `crates/cad-app/tests/assembly_tangent_flip.rs` | 拒绝用例移除 cone+box plane 两顺序（现为合法），改为 cone+cone、cone+cylinder、cylinder+cone 三组拒绝；夹具补第二圆锥 103 并断言 103 放置不变；头部注释同步 |
| `crates/cad-app/tests/assembly_tangent_cone.rs`（新，829 行） | 5 个集成测试（见 §8） |
| `docs/validation-mechanical-ui-r130-tangentcone.md`（新） | 本文件 |

未改：依赖/`Cargo.lock`/patch；命令名/命令表/语法/`command_payload`；前端 TS/TSX；
i18n（见 §7）；hole/约束/BOM/loft/导出/状态/前端组件/其它命令；`.ymodel` 行结构/
`FORMAT_MINOR`；`MateRef` 持久化键（仍是 `brep:face:<shell>/<face>`）。主仓库
`/home/zenglanmu/sources/rust/yacr` 未改。

## 2. 几何条件与推导

记平面参考 `Face { anchor: p, normal: n }`（`n` 单位法向），圆锥参考
`Axis { anchor, direction: d, radius: None, half_angle: Some(theta), apex: Some(A) }`
（`d` 单位轴向，`A` 世界顶点，`theta` 半角，`0 < theta <= 90°`，`sinθ > 0`、
`cosθ >= 0`）。

1. 圆锥 B-rep：`radius` 是 `origin` 处截圆半径，截圆半径随轴向距离按
   `slope = sin_half_angle / cos_half_angle` 增长；顶点在局部
   `origin - axis * (radius * cos / sin)`（与 `crates/cad-kernel-adapter/src/brep/cone.rs`
   的 `apex_level = -ref_radius / slope` 一致），世界顶点
   `A = placement.apply(局部顶点)`。
2. 圆锥的母线方向集合为 `d cosθ + e sinθ`（`e ⊥ d` 单位向量）。平面过顶点 `A` 且
   法向 `n` 沿某条母线相切 ⇔ `n · (d cosθ + e sinθ) = 0` 且该母线在平面内，化简为
   `n · d = side * sinθ`（`side ∈ {+1, -1}`）。因此切触条件为两个：
   - `dot(n, A - p) = 0`（平面过圆锥顶点）；
   - `dot(n, d) = side * sinθ`（法向与轴向夹角对应两族镜像相切面之一）。
   `theta = 90°` 时 `cosθ = 0`，圆锥退化为垂直于轴的平面；上述条件仍给出
   `dot(n, d) = ±1` 且平面过顶点。
3. `side` 选择：`cone_side` 由当前 `dot(n, d)` 的符号取 `+1`（`dot >= -1e-12`，
   含零/数值极小的 `dot`）或 `-1`；`flipped = true` 取反（`MATEFLIP` 切另一族）。
4. 解的旋转/平移只利用 `n`、`d`、`A`、`p`：
   - 平面先（移动圆锥）：`d_perp = d - dot(n,d) n`；`u = normalized(d_perp)`，若
     `|d_perp|` 近似 0（`normalized` 阈值 1e-12）用
     `perpendicular_to(n)`（`cross(n, X)` 或 `cross(n, Y)`，按 `|n.x| < 0.9` 选
     helper）；`d_target = normalized(side·sinθ·n + cosθ·u)`；`R = rotation_between(d, d_target)`；
     绕 `A` 旋转（顶点保持不动），再沿 `n` 平移 `t = -dot(n, A - p) · n`：
     `x ↦ R(x - A) + A + t`。结果 `R d = d_target` 满足 `dot(n, d') = side·sinθ`；
     新顶点 `A + t` 在平面上。
   - 圆锥先（移动平面）：`n_perp = n - dot(n,d) d`；`u = normalized(n_perp)`，退化时
     用 `perpendicular_to(d)`；`n_target = normalized(side·sinθ·d + cosθ·u)`；
     `R = rotation_between(n, n_target)`；绕平面锚点 `p` 旋转，再沿新法向平移
     `t = dot(n_target, A - p) · n_target`：`x ↦ R(x - p) + p + t`。新平面法向
     `n' = n_target` 满足 `n' · d = side·sinθ`；平面过 `A`：
     `dot(n', A - (p + t)) = 0`。
   - 两个顺序都用 `Transform3` 既有约定组合：
     `translation.matrix_mul(&rotated_about(pivot, &rotation))`，即先绕 `pivot`
     旋转再平移；`rotated_about` 是 `T(pivot) * R * T(-pivot)`。`rotation_between`
     使用既有 helper（包含同向 identity 与反向 180° 的确定性轴回退）。

## 3. `MateRef::Axis` 扩展与顶点公式（placement scale）

`MateRef::Axis { anchor, direction, radius, half_angle, apex }`（`Debug, Clone, Copy,
PartialEq` 均满足）：

- `radius`：Cylinder 为 `Some(|radius| * |placement.scale|)`（既有），Cone 为 `None`。
- `half_angle`：Cone 记录合法（`sin_half_angle > 0`、`cos_half_angle >= 0`、二者有限）
  时存 `Some(atan2(sin_half_angle, cos_half_angle))`；非法/退化存 `None`（Concentric/
  Parallel 仍可用其轴线，但 Tangent 拒绝该对）。Cylinder 为 `None`。
- `apex`：Cone 合法且半径有限时，局部顶点
  `local = origin - axis * (radius * cos_half_angle / sin_half_angle)`，
  经 `placement.apply(local)` 映射为世界点并校验每个分量有限；否则 `None`。
  `placement.apply(p) = scale·(p·M) + t`，因此该式同时承担 placement 的缩放与平移
  （与 Cylinder 分支用 `scale.abs()` 取世界半径的方向一致；若 placement 为反射
  `scale < 0`，轴方向由 `apply_direction` 归一化、顶点公式按 `apply` 处理，这是沿用
  既有 Cylinder/Sphere 的 placement 约定，本轮不以反射 placement 作为几何断言）。
- `anchor`/`direction` 保持既有：`placement.apply(origin)` 与
  `normalized(placement.apply_direction(axis))`。
- 所有 `MateRef::Axis` 构造点（源码与测试 helper）已补新字段；既有无 `..` 的解构
  已补 `..`。

## 4. 合法/拒绝组合与诊断（`apply_mate` / `tangent_pair_supported`）

| 组合 | 结果 |
|---|---|
| Face + Axis(radius Some) / 反向 | 接受（既有平面–圆柱） |
| Axis(radius Some) + Axis(radius Some) | 接受（既有两圆柱） |
| Face + Center / 反向 | 接受（既有平面–球） |
| Center + Center | 接受（既有两球） |
| Center + Axis(radius Some) / 反向 | 接受（既有球–圆柱，外切，无翻转） |
| **Face + Axis(radius None, half_angle Some, apex Some) / 反向** | **新增接受**（平面–圆锥） |
| Face + Axis(radius None, half_angle None, apex None) / 反向 | 拒绝 `assembly.mate.tangent_reference`（未知/退化圆锥） |
| Axis(radius None, half_angle Some, apex Some) + Axis(radius None, ...) | 拒绝（圆锥–圆锥） |
| Center + Axis(radius None, ...) / 反向 | 拒绝（球–圆锥） |
| Face/Edge 与圆锥组合、Face+Face、两平面、整组件混合等 | 拒绝 `assembly.mate.tangent_reference`（既有语义） |

- `tangent_pair_supported` 先在 `tangent_pair_supported_cone` 中处理圆锥–平面（要求
  `radius: None`、`half_angle: Some(_)`、`apex: Some(_)`），其余维持既有匹配。
- `apply_mate` 的消息已列出圆锥–平面；拒绝发生在 solver、事务和任何几何写入之前：
  `session.assembly_mates` 不变、undo 深度不变、实体放置不变。
- `tangent_delta_cone` 返回 `Option<Option<Transform3>>`：外层 `None` 表示不是
  平面–圆锥对（交回既有分支）；`Some(None)` 表示是该对但圆锥退化/非法（内部拒绝）；
  `Some(Some(delta))` 为解。`tangent_delta` 在进入既有 match 前先调用它，避免圆锥
  轴被既有 `radius?` 分支误判/接管；Cylinder 的 `half_angle: None` 仍交给既有分支。

## 5. `MATEFLIP`、one-shot 与幂等

- `tangent_is_plane_cylinder`（函数名保持不变）继续匹配
  `Face+Axis{..}`/`Axis{..}+Face`/`Face+Center{..}`/`Center{..}+Face`；`Axis{..}`
  现在同时覆盖圆柱与圆锥，故平面–圆锥是 one-shot：稳态求解器对这类 tangent 强制
  `flipped = false`，按当前 `dot(n,d)` 符号保持当前族。
- 建行后：`dot(n,d) = side·sinθ`（符号与初始 `dot` 一致），顶点在平面；下一遍
  `dot` 符号不变 → `side` 不变，且顶点到平面 signed 距离为 0、`rotation_between`
  为 identity，delta 为 identity（`transform_is_noop` 跳过），重复 `MATE TANGENT`
  去重且无事务/undo，幂等。
- `MATEFLIP` 预校验：`flip_last_mate` 解析两参考后调用
  `tangent_delta(first_ref, second_ref, true)`；平面–圆锥两顺序均返回 `Some(delta)`
  → 通过预校验。随后 `tangent_is_plane_cylinder` 为真，预先把第二组件按 `flipped=true`
  的 delta 移到另一族（`dot` 翻号，顶点仍在平面），再以强制 `flipped=false` 的稳态
  求解器重新求解（已满足，identity）；`flipped` 标志保存在 session mate 行。
  再 flip 回原族同理。undo 只恢复几何，不恢复 mate 列表/标志（既有语义）。
- 非法圆锥（`half_angle: None` 或 `apex: None`）与圆锥+非平面：`tangent_delta(..., true)`
  返回 `None`，`MATEFLIP` 报 `mateflip.tangent_unsupported` 且零写入。

## 6. 持久化、无 schema/minor 变化

- `tables/mates.json` 行结构不变：`kind: "tangent"`（已有）、`components`、`value`
  缺省、`sub_elements` 仍是既有 `brep:face:<shell>/<face>` 键、`flipped` 按需写入。
- 无新字段、无 schema 版本变化、**无 `FORMAT_MINOR` 提升**、无命令名/语法变化、
  无新 `CommandPayload`。
- 保存/重开：`snapshot_document` → `mates_to_table` → `install_snapshot` →
  `mates_from_table` → `retain_valid_mates`（面键解析回 Face / Axis(圆锥含
  half_angle+apex)）→ `apply_mates_to_database` → `solved_mate_entities`。由于
  one-shot 强制 `flipped=false`，重开后按保存几何当前的 `dot(n,d)` 符号保持相切族，
  不会把已翻转的几何再翻一次；增量测试断言重开后几何保持、条件仍成立、重复
  `MATE TANGENT` 无操作。
- 拓扑编辑改变面号会使子元素键失效，沿用既有 `retain_valid_mates`/解析失败跳过语义。

## 7. i18n / 前端 / 文档

- 无新命令名/前端按钮/选择过滤；未改任何 TS/TSX 或前端测试。
- **未改 i18n**（可选范围）：`draw.kind.mateflip.hint` 目前只列圆柱–平面、球–平面、
  两圆柱、两球的可翻转组合，未提圆锥–平面；这是文案不完整而非错误，且修改需两语言
  成对并同步相关断言测试，风险大于收益；`crates/cad-ui-core/i18n/{zh-CN,en}.json`
  未动。`draw.kind.mate.hint` 键不存在。若主控希望补文案，可按
  `draw.kind.mateflip.hint` 补 “圆锥与平面” 并同步断言。
- 本文档是本轮唯一文档改动（未改 `docs/compatibility.md`、
  `docs/mechanical-command-target.md`、release notes 等）。

## 8. 测试

### 8.1 模块单测 `mate_tangent_cone.rs`（全部 **NOT RUN**）

1. `plane_then_cone_rotates_about_the_apex_onto_the_plane`：`n = +Z`、`d = +Z`、
   顶点 `(2,3,4)`、半角 30° → 轴旋转到 `dot(n,d)=0.5`（确定性 `+Y` 回退，轴为
   `(0, sqrt(3)/2, 0.5)`），顶点落在 `z=0` 且平面内 x/y 不变；重解 identity；flipped
   得到 `dot=-0.5` 且顶点仍在平面。
2. `cone_then_plane_rotates_the_normal_and_moves_the_plane_through_the_apex`：移动平面
   `n'` 满足 `n'·d=0.5`、平面过顶点；重解 identity；flipped `n'·d=-0.5` 且平面过
   顶点。
3. `an_axis_in_the_plane_uses_the_positive_side_and_moves_the_apex_onto_it`：初态
   `dot(n,d)=0` 取 `+1` 族，顶点移到平面 `z=5`。
4. `degenerate_or_invalid_cone_axes_are_refused`：`half_angle=None`、`0`、`NaN`、
   `>90°`、`apex=None`、`radius=Some` 均 `Some(None)`/不支持；Face+Face、圆锥+圆锥、
   平面+Center、平面+Edge 为“非本分支”；合法平面–圆锥两顺序 supported。

### 8.2 新集成测试 `crates/cad-app/tests/assembly_tangent_cone.rs`（全部 **NOT RUN**）

夹具（参考 `assembly_tangent_sphere.rs` 的最小版本）：`Body3d` + B-rep
`BrepSurface::{Plane,Cone,Sphere}` + 一个三角形显示网格（供 mesh edge 键）。
- 100 圆锥面：`origin=(2,3,6)`、轴 `+Z`、`radius=4`、`sin=0.5`、`cos=sqrt(3)/2`
  （30°），局部顶点 `z = 6 - 4√3 ≈ -0.928`；
- 101 平面面：`origin=(0,0,0)`、法向 `+Z`（face 0）；
- 102 球面（供拒绝）、103 第二圆锥（供拒绝）；
- 104 退化圆锥（`sin=0, cos=1`）、105 钝角圆锥（`sin=0.6, cos=-0.8`）供拒绝。
helper：`select`、`execute`、`tangent`、`mateflip`、`undo_depth`、`body_placement`、
`assert_same_placement`、`plane_face`、`cone_face`（按 §3 顶点公式与 placement 读取）、
`signed_apex_distance`。

1. `plane_then_cone_tangent_rotates_the_cone_and_puts_its_apex_on_the_plane`：先平面
   后圆锥 → `assembly.mate.applied`、行 `kind=Tangent, value=None, flipped=false`、
   `sub_elements=[face,face]`；`|dot(n,d)-sin| < 1e-9`、顶点到平面 signed 距离
   `< 1e-9`、轴确实旋转（与初始轴差 > 1e-3）、平面放置不变、圆锥放置改变；一步
   undo；重复命令 `objects` 为空且 undo 深度不变；undo 恢复初始顶点与轴，mate 行保留。
2. `cone_then_plane_tangent_moves_the_plane_to_pass_through_the_apex`：先圆锥后平面
   → 平面法向 `dot(n',d)=sin`、平面过顶点；圆锥放置不变、平面放置改变；重复命令
   无操作；undo 恢复平面 `origin=(0,0,0)`、`normal=+Z` 与完整放置。
3. `mateflip_moves_a_plane_cone_tangent_to_the_other_family_and_back`：两选择顺序循环
   —— `MATEFLIP` 后 `flipped=true`、诊断 `mateflip.applied` 含 tangent 与
   `flipped=true`、`dot(n,d)=-sin`、顶点仍在平面、undo 深度 +1；再 flip 后
   `flipped=false`、`dot(n,d)=+sin`、顶点仍在平面，且原族的方向/法向恢复（先平面时
   轴恢复，先圆锥时法向恢复）。
4. `a_flipped_plane_cone_tangent_survives_reopen_on_the_saved_family`：建行 + flip →
   快照行 `kind="tangent"`、`flipped=true`、`sub_elements=[face,face]`；重开后行数/flag
   保持、`dot(n,d)=-sin`、顶点在平面、几何与快照前一致；重开后再 `MATE TANGENT`
   `objects` 为空。
5. `tangent_refuses_cone_pairs_without_a_valid_plane_pair_without_writing`：8 组拒绝
   —— cone+cone、cone+sphere、sphere+cone、cone+edge、edge+cone、plane+退化圆锥、
   退化圆锥+plane、plane+钝角圆锥；均报 `assembly.mate.tangent_reference`、mate 行
   为空、undo 深度不变、6 个实体放置逐项不变。

### 8.3 修改的既有测试（全部 **NOT RUN**）

- `mate_tangent.rs` 单测：`tangent_delta_rejects_other_reference_pairs` 中
  `cone_axis`（`half_angle: None, apex: None`）的拒绝断言保持；注释改为“未知/无半角
  圆锥轴被拒，合法半角+顶点由 `mate_tangent_cone` 求解”。helper `axis` 委托
  `axis_with_radius`，`Axis` 构造补字段。
- `assembly_cone_concentric.rs`：移除 cone+plane / plane+cone 拒绝（现为合法），保留
  cone+cone、cylinder+cone、cone+cylinder 拒绝并断言空 mate 行。
- `assembly_tangent_flip.rs`：夹具 `cone_database` 追加第二圆锥 103；拒绝用例改为
  cone+cone、cone+cylinder、cylinder+cone，并断言 100/101/102/103 四体放置不变。
- `assembly_mate_tests.rs`、`mate_symmetric.rs`：所有 `MateRef::Axis` 构造补
  `half_angle: None, apex: None`。
- 既有平面–圆柱、圆柱–圆柱、平面–球、球–球、球–圆柱 tangent 测试未改行为，预期
  保持通过（均 **NOT RUN**）。

## 9. 边界（明确未实现 / 未承诺）

- 仅支持**平面–圆锥**相切；不约束切点位置（沿母线滑动自由）、不约束圆锥绕轴自转；
  只按 §2 两条件构造解，不解析整个 B-rep 面的边界环/截断锥台（使用无限圆锥的几何）。
- 半角要求 `0 < theta <= 90°`；`sin_half_angle <= 0`、`cos_half_angle < 0`、非有限、
  半径非有限（apex 计算不成立）时该圆锥轴不带半角/顶点，Tangent 拒绝但
  Concentric/Parallel 仍可按轴线工作。
- 圆锥+圆锥、圆锥+球、圆锥+边（任意顺序）仍拒绝；不改变两圆柱、两球、球–圆柱、
  平面–圆柱、平面–球的既有语义。
- `MATEFLIP` 仅在两族间切换（所有合法平面–圆锥都有两族）；圆锥+非平面仍
  `mateflip.tangent_unsupported`。
- placement 尺寸缩放按 `placement.apply` 处理顶点；负 scale（反射）沿用既有
  Cylinder/Sphere placement 约定，不作为本轮几何断言对象。
- 拓扑编辑导致面键失效时沿用既有跳过语义；无 UI 按钮/选择过滤/面板 hint 改动；
  命令语法仍为既有 `MATE TANGENT` / `MATEFLIP`。
- 无 `FORMAT_MINOR`/schema 变化，无新诊断码；所有验证结论仅限合成夹具，未经真实
  GPU/UI/宿主运行。

## 10. 主控验证命令（全部 **NOT RUN**）

```bash
# 新集成测试（主目标）
cargo test -p cad-app --test assembly_tangent_cone --locked
# 模块单测（圆锥 delta 单测 + 既有 assembly 单测）
cargo test -p cad-app --lib assembly --locked
# 受影响的既有测试/回归
cargo test -p cad-app --test assembly_tangent_flip --locked
cargo test -p cad-app --test assembly_tangent_mate --locked
cargo test -p cad-app --test assembly_tangent_cylinder --locked
cargo test -p cad-app --test assembly_tangent_sphere --locked
cargo test -p cad-app --test assembly_tangent_sphere_pair --locked
cargo test -p cad-app --test assembly_tangent_sphere_axis --locked
cargo test -p cad-app --test assembly_cone_concentric --locked
cargo test -p cad-app --test assembly_mateflip_index --locked
cargo test -p cad-app --test assembly_roundtrip --locked
# 静态/格式/门禁
cargo fmt --all -- --check
cargo clippy -p cad-app -p cad-domain --all-targets --locked -- -D warnings
python3 scripts/check-file-size.py
python3 scripts/check-file-naming.py
git diff --check
```

以上均 **NOT RUN**；结果由主控在合并/验证阶段填入。

## 11. 风险点

1. **未编译验证**：没有运行 `cargo check`/`test`/`clippy`；新模块、`MateRef` 新字段、
   所有 `Axis` 构造/解构点、测试夹具与断言按现有类型/签名与阅读推断，主控需先跑
   `assembly_tangent_cone` 与 `--lib assembly`。
2. **行数接近上限**：`mate_tangent.rs` 998 行、`app_assembly.rs` 996 行（行数不变）、
   新 `mate_tangent_cone.rs` 492 行、新集成测试 829 行；后续追加可能触发
   `check-file-size.py`，需拆分/压缩。
3. **旧断言同步范围**：已 grep `tangent_reference` / `tangent_unsupported` /
   `MateRef::Axis` 同步 `assembly_cone_concentric.rs`、`assembly_tangent_flip.rs`、
   `assembly_mate_tests.rs`、`mate_symmetric.rs`、`mate_tangent.rs`；其余
   `tangent_reference` 测试（球–圆锥、球–边、整组件、平面–平面等）仍成立。若主控/其它
   测试以旧行为断言“平面+圆锥 tangent 必拒”，需按新事实更新。
4. **半角还原精度**：`resolve_mate_ref` 存 `atan2(sin_half_angle, cos_half_angle)`，
   `tangent_delta_cone` 用 `sin_cos()` 还原；对合法 B-rep（如 0.6/0.8、0.5/√3/2）误差
   在 1e-16 量级，测试容差 1e-9；如 record 中 sin/cos 未规范化，还原时会归一化到单位
   圆（相切条件按还原后的半角成立）。
5. **确定性回退方向**：当轴与法向平行或法向与轴平行时用 `perpendicular_to` 的
   `+Y` 回退（对 `+Z`），测试按 30°、`+Z` 夹具断言 `d'=(0,√3/2,0.5)` 等具体值；若主控
   改动 helper 选择需同步断言。
6. **反射 placement**：顶点公式用 `placement.apply`（含 scale 符号），轴向用
   `apply_direction` 归一化；负 scale 的反射几何方向约定沿用既有 Cylinder/Sphere
   约定，未额外测试。正常正 scale 夹具不受影响。
7. **i18n 未改**：`draw.kind.mateflip.hint` 未补圆锥–平面；若需补，两语言文件与断言
   测试同步，并重跑 `python3 scripts/check-i18n.py`。
8. **既有消息文本**：`app_assembly.rs` 仅扩展消息文本；既有测试只匹配
   `assembly.mate.tangent_reference` / `mateflip.tangent_unsupported` 前缀，未按整条
   消息精确比较（已 grep 确认）。若外部测试精确匹配整条消息需同步。

---

提交：分支 `solidworks/r130-tangentcone`，基于 `747efe386`；本 lane 的 commit
仅包含上表文件（显式路径暂存，未 `git add -A`）。
