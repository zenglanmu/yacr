# 机械设计域能力复刻第 280 轮：`MATE TANGENT` 新增圆锥侧面–圆锥侧面（lane `tangentconecone`，2026-12-29）

**验证状态：NOT RUN。** 本 lane 只编辑文件，未运行任何 `cargo test` / `cargo build` /
`cargo check` / `cargo clippy` / `cargo fmt --check`、`npm test` / `npm run build` / `tsc`
或截图；仅用 `rustfmt --edition 2021` 对编辑后的 Rust 文件做了格式化（非构建/测试）。
下列测试与门禁结果由主控在合并后运行并记录。

分支：`solidworks/r280-tangentconecone`；基线：`main` `4ed8298de`。

## 1. 改动文件

| 文件 | 变化 |
|---|---|
| `crates/cad-app/src/assembly/mate_tangent_cone_pair.rs` | 新增，**217 行**：圆锥/圆锥共同切平面与共同接触母线几何、两顺序 delta、`flipped` 两个切平面族、拒绝条件、supported 判定。 |
| `crates/cad-app/src/assembly/mate_tangent_cone_pair_tests.rs` | 新增，**580 行**：7 个单元测试（几何两族、反序、正/零/负投影、拒绝矩阵、旧配对回归、supported/flags）。 |
| `crates/cad-app/src/assembly/mate_tangent_cone.rs` | 960→**990 行**：supported 与 delta 各加一处 cone/cone 模块委托（约 +9 行）、模块/函数文档补 cone/cone；旧 cone/cone 拒绝断言按新事实更新（见 §4）。 |
| `crates/cad-app/src/assembly/mate_tangent_cone_cylinder.rs` | 758→**761 行**：仅更新末尾回归测试的 cone/cone 断言与注释（cone/cone 仍不被本模块处理，但已被 cone/cone 模块求解；见 §4）；模块文档与实现逐字未改。 |
| `crates/cad-app/src/assembly/mate_tangent.rs` | **1000 行不变**：仅原地改文档注释（模块头、`tangent_pair_supported` 句、`tangent_delta` 句），无代码改动；`tangent_is_plane_cylinder` 保持不含 cone/cone（两族是稳态 flag 选择，不是 one-shot）。 |
| `crates/cad-app/src/assembly.rs` | 46→**49 行**：注册 `mod mate_tangent_cone_pair;` 与 `#[cfg(test)] mod mate_tangent_cone_pair_tests;`。 |
| `crates/cad-app/src/app_assembly.rs` | 997 行不变：3 处 `assembly.mate.tangent_reference` 文案补“two conical face references”；`mateflip.tangent_unsupported` 文案补“two cones”。 |
| `crates/cad-domain/src/assembly.rs` | 735→**737 行**：`MateKind::Tangent` 枚举文档补 cone/cone（`MATEFLIP` 切另一族）、cone/cylinder 无 flipped 侧，以及两圆锥引用与 cone/cylinder 组合；无代码/Schema 改动。 |
| `crates/cad-app/tests/assembly_tangent_flip.rs` | 894→**949 行**：旧 cone+cone flipped 拒绝断言按新事实改为翻转成功测试（`cone_against_a_cone_reference_flips_to_the_other_tangent_plane_family`）；拒绝测试改名并只保留 cone+cylinder、cylinder+cone 两例（见 §4）。 |
| `crates/cad-app/tests/assembly_tangent_cone.rs` | 822→**965 行**：旧集成测试 `tangent_refuses_cone_pairs_without_a_valid_plane_pair_without_writing` 的 cone–cone 拒绝用例按新事实移除（6→5 例，其余五例断言不变）；新增 `cone_against_cone_tangent_creates_a_mate_in_either_order`（两顺序的 `MATE TANGENT` 创建、几何断言、重复求解零写入、undo；见 §4/§5）。模块头文案同步。 |
| `crates/cad-app/tests/assembly_tangent_cone_sphere.rs` | 976→**975 行**：旧集成测试 `tangent_still_refuses_cone_cone_and_cone_edge_pairs` 改名为 `tangent_still_refuses_cone_edge_pairs`，移除 cone–cone 拒绝用例（3→2 例，cone-edge/edge-cone 断言不变）；模块头改为“cone/edge 仍拒绝；两圆锥由 `mate_tangent_cone_pair.rs` 求解”。 |
| `AGENTS.md` | 596 行不变：MATE/装配句补 cone–cone 两顺序、几何公式、两族 `flipped`、拒绝条件与 cone–cone 的 `θ=90°` 规则。 |
| `docs/validation-mechanical-ui-r280-tangentconecone.md` | 本文件（NOT RUN）。 |

未改：命令 ID、schema、`.ymodel` minor、i18n、前端、插件、依赖、`max_entry_bytes.rs`（998 行）、
`app_drawing_symbols.rs`（976 行）、`docs/compatibility.md`、`docs/mechanical-command-target.md`
（主控写）；旧的 plane/cone、sphere/cone、sphere/cylinder、cone/cylinder 实现与测试断言除 §4
所列 cone/cone 相关行外逐字未改。

## 2. 几何约定与两顺序

圆锥 `C(A, d, θ)`：`MateRef::Axis { radius: None, half_angle: Some(θ), apex: Some(A) }`，
d 单位轴指向正 nappe。固定第一圆锥 `C1(A1, d1, θ1)`，选择
`s = -1`（`flipped = true`）或 `s = +1`（`flipped = false`），`w1 = perpendicular_to(d1)`（确定性：

`d1.x.abs() < 0.9` 取 `cross(d1, X)`，否则 `cross(d1, Y)`，归一化）。令：

- `n = s·sinθ1·d1 + cosθ1·w1`（单位，`n·d1 = s·sinθ1`）；
- `P: n·(x − A1) = 0`（过 A1）；
- `r1 = normalize(d1 − (d1·n)·n)`（`n·r1 = 0`，`d1·r1 = cosθ1 > 0`，沿正 nappe 的接触母线）；
- 第二圆锥目标轴 `d2' = −s·sinθ2·n + cosθ2·r1`（单位，`n·d2' = −s·sinθ2`）；
- `t = (A2 − A1)·r1`，若 `t > 1e-9` 保留，否则取 `t = 1.0`；
- `A2' = A1 + t·r1`。

几何结果：`P` 与 `C1` 相切于母线 `A1 + λr1`（锥 1 在 `n·(x−A1)` 符号为 `s` 的一侧），与 `C2`
相切于母线 `A2' + λr1`（锥 2 在相反一侧，`n·d2' = −s·sinθ2`）；两条母线是同一直线，`t > 0` 使
`A2'` 位于 `C1` 正 nappe 上，接触线段为从 `A2'` 沿 `r1` 向前的射线（两锥共享）。`d2'` 在 `P` 内
的投影沿 `r1`（`d2'·r1 = cosθ2 > 0`）；`A2' − A1 = t·r1` 在 `P` 内（`n·(A2'−A1) = 0`）。

移动：`delta = translation(A2' − A2) · rotated_about(A2, rotation_between(d2, d2'))`
（`Transform3` 的 `translation.matrix_mul(&rotated)` 约定：先绕第二圆锥 apex 旋转 `d2 → d2'`，
再平移 `A2 → A2'`）；**second** 参考的组件移动。`rotation_between` 已处理平行（identity）与
反向（确定性垂直轴 180°），因此 `d2` 与 `d2'` 同向、反向或任意夹角均可一步求解。

- **Cone first / Cone second**：上述构造直接给出解。
- **Cone second / Cone first（反序）**：交换 `first`/`second` 后按同一公式以新的第一圆锥
  （即原 C2）构造 `n`/`r1`/`d2'`/`A2'`，移动第二个参考（原 C1）。两顺序都是合法、确定、幂等的
  解，通常是不同的 canonical 放置（谁固定谁不同），但满足相同的相切条件。

### flipped 两族

- `s = +1`（unflipped）与 `s = −1`（flipped）给出镜像的两个共同切平面 `P`：`n` 沿 `d1` 的分量
  变号（`n·d1 = ±sinθ1`），`r1` 的 `w1` 分量相应变号，`d2'`、`t`、`A2'` 随之改变。
- 两族都是**稳态选择**：求解后再次以同一 `flipped` 求解为 identity（`n`/`r1` 只依赖固定的
  `d1` 与 `s`；`d2'` 再投影归一仍是 `r1`；`A2'` 在线上 `t > 0` 保留；`t = 1.0` 后重算仍为 `1.0`）。
- `MATEFLIP` 对已支持配对调用 `tangent_delta(first, second, true)` 校验；cone–cone 合法时返回
  `Some(delta)`，随后翻转 session flag，`solved_mate_entities` 以新 flag 稳态求解到另一族；
  不切换（cone–cone 不在 `tangent_is_plane_cylinder` 的 one-shot 列表里）。
- `tangent_pair_supported_cone` 只按 unflipped 可解判定；两族对合法引用均可解，因此 supported
  结果两顺序一致。

### 拒绝/退化条件与 handled 语义

- 仅识别**两个都是圆锥轴**且 `half_angle: Some(_)` 的配对（`radius` 取值在模块内校验）；缺半角的
  未知轴（`half_angle: None`）与非 Axis 参考不属于 cone/cone 配对 → 本模块返回 `None`（不截胡），
  由旧分支决定。
- 圆锥引用校验：`radius: None`（带 `radius: Some` 拒绝）；`half_angle` 有限且严格在 `(0, π/2)`
  （`≤0`、`=π/2`、`>π/2`、NaN、负值拒绝），`cosθ > 1e-12`（接近 `π/2` 亦拒绝）；`apex` 存在且
  三坐标有限；`direction` 可归一化（零/NaN/∞ 拒绝）。
- **仅 cone–cone** 拒绝 `θ ≥ π/2`：旧 plane/cone、sphere/cone 的 `cone_axis` 仍接受 `θ = π/2`
  （`≤π/2`、`cos >= 0`），其实现与测试未改。
- 返回值：`None` = 非 cone/cone 配对；`Some(None)` = 已识别但拒绝（非法引用）；`Some(Some(delta))`
  = 可解（对合法引用两种 `flipped` 均可解）。
- `tangent_pair_supported_cone_pair` = `Some(Some(_))` 判定；`tangent_pair_supported_cone`
  对 cone/cylinder 判定后委托本模块；`tangent_pair_supported` 两顺序对合法配对 true、非法 false。
- `app_assembly.rs` 的 `MATE TANGENT` 引用校验沿用 `tangent_pair_supported`，错误文案补
  “two conical face references”；`MATEFLIP` 的无法翻转文案补 “two cones”。

## 3. 旧配对回归

- 旧 plane/cone、sphere/cone、sphere/cylinder、cone/cylinder 分支与 `plane_cone_delta`、
  `cone_plane_delta`、`sphere_cone_delta`、`valid_cone_ref` 未改；cone/cone 模块对 Face/Center/
  Edge 参考一律返回 `None`，不截胡。
- 新单元测试 `old_plane_cone_sphere_cone_and_cone_cylinder_rules_are_unchanged` 追加回归：
  - plane/cone 旧例仍使轴倾斜到 `n·d = 0.5`、apex 落在平面、flipped 得到 `−0.5`；
  - plane/cone 与 cone/plane 对 `θ = 90°` 仍可解（含 flipped）——证明仅 cone–cone 拒绝直角锥；
  - sphere/cone 外部/内部两族仍可解（cone first、sphere first、flipped）；
  - cone/cylinder 两顺序 unflipped 可解、两顺序 flipped 仍 `Some(None)`/`tangent_delta` None；
  - sphere/cylinder 旧外部径向平移不变，flipped 仍 None。
- 旧测试 `tangent_is_plane_cylinder` 对 plane/cone 仍为 true、cone/cylinder 仍为 false；cone/cone
  为 false（两族是稳态 flag 选择）。

## 4. 旧测试同步（旧→新，逐条）

1. `mate_tangent_cone.rs::degenerate_or_invalid_cone_axes_are_refused`
   - 旧：`assert!(tangent_delta_cone(cone, cone, false).is_none());`
   - 新：`assert!(tangent_delta_cone(cone, cone, false).expect("handled pair").is_some());`
     并补 `assert!(tangent_pair_supported_cone(Some(cone), Some(cone)));`
     （两合法圆锥现为已处理的 cone/cone 配对；相同输入仍产生确定 delta，第二 apex 沿母线移到
     `t = 1.0`）。
2. `mate_tangent_cone.rs::a_sphere_behind_the_apex_and_bad_sphere_radii_are_refused`
   - 旧：`assert!(tangent_delta_cone(cone, other_cone, false).is_none());`
   - 新：`assert!(tangent_delta_cone(cone, other_cone, false).expect("handled pair").is_some());`
   - 旧：`assert!(!tangent_pair_supported_cone(Some(cone), Some(other_cone)));`
   - 新：`assert!(tangent_pair_supported_cone(Some(cone), Some(other_cone)));`
     （`other_cone` 为合法圆锥 apex (7,0,0)、轴 +Z、θ=30°；cone/edge、sphere 半径等断言不变。）
3. `mate_tangent_cone_cylinder.rs::old_plane_cone_and_sphere_cylinder_pairs_are_unchanged`
   - 旧：`assert!(tangent_delta_cone(cone_ref, other_cone, false).is_none());`
   - 新：`assert!(tangent_delta_cone(cone_ref, other_cone, false).expect("handled cone/cone pair").is_some());`
   - 旧：`assert!(!tangent_pair_supported(Some(cone_ref), Some(other_cone)));`
   - 新：`assert!(tangent_pair_supported(Some(cone_ref), Some(other_cone)));`
   - 保持：`tangent_delta_cone_cylinder(cone_ref, other_cone, false).is_none()`（cone/cone 仍不是
     cone-first/cylinder-second 配对）。
4. `assembly_tangent_flip.rs::cone_against_a_cone_or_cylinder_reference_refuses_the_flip_without_writing`
   - 旧：三例（cone+cone、cone+cylinder、cylinder+cone）全部期望 `mateflip.tangent_unsupported`、
     flag 不翻、零写入。
   - 新：该测试改名 `cone_against_a_cylinder_reference_refuses_the_flip_without_writing`，只保留
     cone+cylinder、cylinder+cone 两例（断言逐字不变）；cone+cone 移入新增的
     `cone_against_a_cone_reference_flips_to_the_other_tangent_plane_family`，断言
     `mateflip` 成功、诊断 `mateflip.applied`、`flipped == true`、undo +1、第一圆锥不动、第二圆锥
     origin 移到 `(0, 4.44, -2.08)`、axis 转到 `(0, 0.96, 0.28)`（fixture：半角
     `atan2(0.6, 0.8)`，apex `(0,0,-4)`/`(5,0,-4)`，s=-1 族、`t` 由 0 回退 1）。
   - 保持：cone–cylinder、cylinder–cone 的 flipped 拒绝与零写入断言未改。
5. `mate_tangent.rs::tangent_delta_rejects_other_reference_pairs`
   - 未改：其中 cone/cone 用的是 **无半角未知轴**（`cone_axis` helper，`half_angle: None`），
     仍按旧事实 `None`（非 cone/cone 配对）；无需更新。
6. `docs/validation-mechanical-ui-r279-tangentcyl.md` 中引用的旧 flip 测试名是历史记录，未改。
7. `assembly_tangent_cone.rs::tangent_refuses_cone_pairs_without_a_valid_plane_pair_without_writing`
   - 旧：6 例，首例 `[(100, face0), (103, face0)] "cone-cone"` 期望
     `assembly.mate.tangent_reference` 拒绝、零写入。
   - 新：移除 cone–cone 用例（数组类型 `[...; 6]` → `[...; 5]`），保留 cone-edge、
     edge-cone、plane-degenerate-cone、degenerate-cone-plane、plane-obtuse-cone 五例及全部
     原断言；新增 `cone_against_cone_tangent_creates_a_mate_in_either_order`，两顺序分别
     `MATE TANGENT` 创建成功（`assembly.mate.applied`、一行 mate、undo +1、第一锥不动、
     第二锥移动、共同切平面/母线条件、重复求解零写入、undo 恢复几何且 row 保留）。
   - 模块头：“A cone against a cone or edge … are refused” 更新为只列 cone-edge 与无效半角，
     并注明两合法圆锥由 `mate_tangent_cone_pair.rs` 求解。
8. `assembly_tangent_cone_sphere.rs::tangent_still_refuses_cone_cone_and_cone_edge_pairs`
   - 旧：3 例，首例 `[(101, face0), (102, face0)] "cone-cone"`（fixture 中 101/102 为两合法
     30° 半角圆锥）期望 `assembly.mate.tangent_reference` 拒绝。
   - 新：改名 `tangent_still_refuses_cone_edge_pairs`，移除 cone–cone 用例（`[...; 3]` →
     `[...; 2]`），保留 cone-edge、edge-cone 两例及全部原断言（零写入、placement 不变）；
     模块头同步。

## 5. 新测试矩阵

### 5.1 `mate_tangent_cone_pair_tests.rs`（单元测试，7 个）

1. `cone_first_cone_second_unflipped_uses_the_common_ruling_tangent_plane`
   - 题设：`C1`: A1(0,0,0), d1=(0,0,1), θ1=30°；`C2`: A2(5,2,3), d2=(1,0,0), θ2=20°。
   - 断言：delta 非 identity、非纯平移（含旋转+平移）；`n=(0,√3/2,0.5)` 单位、`n·d1=0.5`、
     `n·r1=0`、`r1=(0,-0.5,√3/2)`、`d1·r1=cos30°`；`t=(A2−A1)·r1≈1.598>0` 保留；
     移动后 `A2'=A1+t·r1`、`d2'=-sin20°·n+cos20°·r1`；`n·d2'=-sin20°` 且两锥在 P 两侧
     （`n·d1>0`、`n·d2'<0`）；`n·(A2'−A1)=0`；`r1·d2'>0`；再解 identity；重复 solve 矩阵
     逐位相同。
2. `flipped_cone_pair_selects_the_mirror_tangent_plane_family`
   - 同题设 `flipped=true`：`n=(0,√3/2,-0.5)`、`r1=(0,0.5,√3/2)`、`d2'=+sin20°·n+cos20°·r1`、
     `t=(A2−A1)·r1≈3.598>0`；断言与 unflipped 矩阵不同、两族 apex 不同、`n·d2'=+sin20°`、
     `n·(A2'−A1)=0`、`r1·d2'>0`、再解 identity、重复 solve 逐位相同。
3. `reverse_selection_order_moves_the_other_cone_on_the_same_terms`
   - 题设反序：第一 = 原 C2(A=(5,2,3), d=(1,0,0), θ=20°)，第二 = 原 C1(A=0, d=(0,0,1), θ=30°)。
   - 断言：delta 非 identity、非纯平移；`w2=(0,0,1)`、`n=(sin20°,0,cos20°)`、
     `r2=(cos20°,0,-sin20°)`；`t=(A1−A2)·r2<0` 回退 `1.0` → 移动后 `A1'=A2+r2`；
     目标轴 `d1'=-sin30°·n+cos30°·r2`；`n·d1'=-sin30°`、`n·(A1'−A2)=0`、`r2·d1'=cos30°`；
     再解 identity；重复 solve 逐位相同。
4. `positive_projection_is_kept_and_zero_or_negative_projects_to_one_unit`
   - 正投影：A2=2·r1（t=2）已在接触母线上，delta 为绕 apex 的纯旋转（apex 不动，轴向站位保留，
     axis 转到 `d2'`），再解 identity。
   - 零/负投影：A2=A1（t=0）与 A2=-2·r1（t=-2）都回退 `t=1.0` → 移动后 apex 为
     `A1+r1`（沿母线 1 单位）、axis 为 `d2'`、再解 identity。
5. `invalid_conical_references_are_refused`
   - 半角 `{0, π/2, 2.0, NaN, -0.25, -0.1}`：两顺序、flipped/unflipped 均 `Some(None)`；
     `tangent_pair_supported_cone`/`tangent_pair_supported` false。
   - 无 apex：两顺序 `Some(None)`/supported false；NaN apex、∞ apex 同。
   - `radius: Some(2.0)`（带 half_angle Some）：两顺序 `Some(None)`/supported false。
   - 零方向、NaN 方向：两顺序 `Some(None)`/supported false。
   - `half_angle: None` 的未知轴：不属于 cone/cone 配对，`tangent_delta_cone` 返回 `None`（不截胡），
     supported false（旧未知轴语义）。
6. `old_plane_cone_sphere_cone_and_cone_cylinder_rules_are_unchanged`
   - 见 §3 全部旧配对回归断言（含 plane/cone、cone/plane 的 θ=90°、sphere/cone 两族、
     cone/cylinder 两顺序+flipped、sphere/cylinder）。
7. `supported_and_flags_cover_cone_cone_pairs`
   - 合法 cone/cone 两顺序：`tangent_pair_supported_cone`/`tangent_pair_supported` true；
     `tangent_delta(..., false/true)` 两顺序均 Some；`tangent_delta_cone(..., true)` 两顺序
     `Some(Some(_))`；`tangent_is_plane_cylinder` 两顺序 false；plane/cone 仍 true、
     cone/cylinder 仍 false。

### 5.2 `assembly_tangent_flip.rs`（集成测试）

- 新增 `cone_against_a_cone_reference_flips_to_the_other_tangent_plane_family`（见 §4.4）。
- 保持/更新 `cone_against_a_cylinder_reference_refuses_the_flip_without_writing`（cone+cylinder、
  cylinder+cone 两例，flipped 仍拒绝、零写入、flag 不翻、undo 深度不变）。
- 其余 flip 测试（plane/cylinder、两 cylinder、equal radius 等）未改。

### 5.3 `assembly_tangent_cone.rs`（集成测试）

- 旧 `tangent_refuses_cone_pairs_without_a_valid_plane_pair_without_writing` 只保留五个仍应拒绝
  的配对（见 §4.7）。
- 新增 `cone_against_cone_tangent_creates_a_mate_in_either_order`：
  - 两顺序 `(100,103)` 与 `(103,100)`（fixture 两锥均 30° 半角、轴 +Z、apex
    `(2,3,6−4√3)`/`(7,8,9−4√3)`）：`MATE TANGENT` 成功，诊断 `assembly.mate.applied`，
    session 一行 Tangent、`value = None`、`flipped = false`、components 按选择顺序，undo +1；
  - 第一锥 placement 不变；第二锥 placement 变化、apex/axis 均移动；
  - `assert_cone_cone_tangent`：两锥半角 30°，第一锥轴仍 +Z，unflipped
    `n=(0,√3/2,0.5)`、`r1=(0,−0.5,√3/2)`；`n·d1=0.5`、`n·d2'=−0.5`（两侧）、
    `n·(A2'−A1)=0`、`t=(A2'−A1)·r1>1e-9`、`A2'−A1=t·r1`、`r1·d2'=cos30°`；
  - 重新选择后重复 `MATE TANGENT` 无对象写入、mate 仍 1 行、undo 深度不变、第二锥几何不变；
  - `UNDO` 恢复第二锥原 apex/axis，mate 行保留。
  - 注：顺序 `(100,103)` 的 `t = 0.0980762… > 1e-9` 保留投影；顺序 `(103,100)` 的投影为
    `−0.0980762… ≤ 1e-9` 回退 `t = 1.0`（两分支都在同一测试内覆盖）。

## 6. 主控验证命令（NOT RUN）

```text
cargo test -p cad-app --lib tangent --locked
cargo test -p cad-app --test assembly_tangent_flip --locked
cargo test -p cad-app --test assembly_tangent_cone --locked
cargo test -p cad-app --test assembly_tangent_cone_sphere --locked
cargo test -p cad-app --test assembly_tangent_cylinder --locked
cargo check -p cad-app --all-targets --locked
cargo clippy -p cad-domain -p cad-db -p cad-store-zip -p cad-app -p cad-ui-core -p cad-host -p cad-constraint -p cad-connector-acadrust -p cad-kernel-solidcore -p cad-cli-tools --all-targets --locked -- -D warnings
cargo fmt --all -- --check
python3 scripts/check-file-size.py
python3 scripts/check-file-naming.py
python3 scripts/check-command-docs.py
python3 scripts/check-architecture.py
```

以上全部 **NOT RUN**（本 lane 只编辑文件）。未运行全量 `cargo test --workspace --locked`、
其它平台交叉编译、web/wasm 构建、前端 npm 测试/构建、真实宿主截图；真实 GPU/显示/输入
验收 NOT RUN。

## 7. 风险点

- **本轮未编译/未运行测试**：新增模块与测试的 Rust 类型/借用/格式细节只由人工检查 +
  `rustfmt --edition 2021` 格式化保证；主控需按 §6 运行并确认。
- **cone–cone `flipped` 是稳态家族 flag，不是 MATEFLIP 的一次性侧移**：`MATEFLIP` 翻转 session
  flag 后由求解器按新 flag 求解；再次 `MATEFLIP` 会在**当前**几何上求另一族（`t` 保留当前投影，
  若投影为正），因此两次翻转不保证回到最初的轴向站位（与两圆柱外部/内部切换同类语义）。旧集成
  测试已按“翻转成功、第二锥移动到另一族”更新。
- **`t` 的回退规则**：当前 `A2` 在 `r1` 上的投影 `≤ 1e-9` 时取 `t = 1.0`（确定性单位母线点），
  不保留原轴向位置；若建模依赖该自由度，需后续显式约束（本轮不做）。
- **`tangent_pair_supported_cone` 只评估 unflipped**：合法引用两族均可解，因此当前等价；若未来
  为某族引入额外退化（如数值极端），supported 可能高报，需复查。
- **带 `radius: Some` 且 `half_angle: Some` 的混合参考**：cone/cone 模块会按“已识别但拒绝”
  （`Some(None)`）处理；此前这类非真实 B-rep 参考会落到 `tangent_delta` 的双圆柱分支（忽略
  half_angle）。真实 `resolve_mate_ref` 不会产生该组合（Cylinder 的 half_angle 恒为 None），
  旧测试未覆盖该组合；本轮的拒绝语义已在单元测试固定。
- **`θ → π/2` 的数值边界**：`cosθ ≤ 1e-12` 拒绝；`θ = π/2` 在旧 plane/cone、sphere/cone 中仍接受
  （测试覆盖），只有 cone/cone 拒绝，属本轮有意分化。
- 新测试为纯几何/合成 fixture 测试；真实 B-rep `MATE TANGENT` 创建 cone/cone 由
  `assembly_tangent_cone.rs` 的新集成测试覆盖，`MATEFLIP` 翻转由 `assembly_tangent_flip.rs`
  的新集成测试覆盖，仍需主控运行确认。
- `mate_tangent.rs` 本文件已到 1000 行上限，本轮仅原地改文档注释（无新增行）；后续若要加代码需
  先拆分，不得把当前文件推到 1001 行。

## 主控验证（2026-12-29）

- 主控验证：`cargo test -p cad-app --lib tangent` 77 passed / 1 ignored；`assembly_tangent_flip` 7、`assembly_tangent_cone` 6、`assembly_tangent_cone_sphere` 7、`assembly_tangent_cylinder` 7；`cad-app --lib` 5611 / 3 ignored、`cad-ui-core --lib` 1657 / 1 ignored；10-crate clippy、fmt、门禁（i18n 11123、file-size 7564、architecture 42、file-naming、command-docs 0 mismatches）全部通过；`cargo fmt --all` 已格式化。
- 本轮无截图（相切配合几何为 Rust 单元/集成测试级验证）。
