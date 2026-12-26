# 机械设计域第 131 轮 lane `tangentcones`：`MATE TANGENT` 圆锥–球（NOT RUN）

本 lane 只编辑源码、测试、文档；**未运行** 任何 `cargo test`/`cargo build`/`cargo check`/
`cargo fmt`/clippy/前端命令/截图命令。下列“主控验证命令”全部为 **NOT RUN**，由主控执行。

## 1. 结论

- `MATE TANGENT` 新增 **圆锥面 + 球面**（两选择顺序；第二参组件移动，全部为纯平移，无旋转）。
  - 球面为第二参（`Center` 第二）：球组件移动。
  - 圆锥为第二参（`Axis` 第二）：圆锥组件移动。
- 现有 `MateRef` 结构不变（`Center { anchor, radius }`；圆锥 `Axis { radius: None,
  half_angle: Some, apex: Some }`），`resolve_mate_ref` 不变；无 `.ymodel`
  schema/minor、无新命令/前端、无持久化变化。
- 圆柱–球（`Axis { radius: Some }`）既有分支不被抢占用：新分支仅在
  `radius: None` 且 `half_angle: Some(_)` 时匹配。
- `MATEFLIP` 在“球在锥外相切”（`side=+1`，`f=+r_s`）与“球在锥内相切”（`side=-1`，
  `f=-r_s`）两族之间切换；稳态求解器保持当前族（one-shot，解后幂等）。
- i18n hint（`draw.kind.mateflip.hint` 等）**未改**（可选；避免 i18n 键数/digest 与
  前端快照联动；本能力仅 Rust 几何与错误消息，边界在此记录）。

## 2. 几何推导（实现于 `crates/cad-app/src/assembly/mate_tangent_cone.rs`）

记号：圆锥轴单位向量 `d`、世界顶点 `A`、半角 `theta`（`sin>0`、`cos>=0`、`theta in (0°, 90°]`）；
球心 `C`、半径 `r_s > 0`（取 `abs`，非有限或 `<=0` 拒绝；`cone_axis` 同既有校验）。

1. 相对坐标：`u_c = dot(C - A, d)`；`v = (C - A) - u_c d`；`rho_c = |v|`；
   径向单位 `e = v / rho_c`；当 `rho_c <= 1e-12`（球心在轴上）时 `e = perpendicular_to(d)`
   （确定性：轴 `+Z` 得 `+Y`）。
2. 圆锥侧面到球心的有符号距离（外部为正）：`f = rho_c cos(theta) - u_c sin(theta)`。
3. 梯度：`g = cos(theta) e - sin(theta) d`，`|g| = 1`（`e` 垂直 `d`，`cos^2+sin^2=1`）。
   沿 `g` 平移球心 `t`：`rho_c` 增加 `t cos(theta)`、`u_c` 减少 `t sin(theta)`，
   所以 `Delta f = t(cos^2(theta) + sin^2(theta)) = t`。
4. 模型选择：`side_base = +1` 当 `f >= -1e-12`，否则 `-1`；`side = side_target(side_base, flipped)`
   （`flipped` 取反）。相切目标为 `target = side * r_s`。
5. 球后（`Center` 第二，移动球）：`t = side r_s - f`；
   `delta = Transform3::translation(t g)`；新球心 `C' = C + t g`，`f' = f + t = side r_s` ✓。
6. 圆锥后（`Axis` 第二，移动圆锥）：取 `tau = g (f - side r_s) = -t g`；
   `delta = Transform3::translation(tau)`。`A' = A + tau` 使 `C - A` 变为 `C - A - tau`，
   `f` 变化 `-g·tau = side r_s - f`，故 `f' = side r_s` ✓；轴向与半角不变。
7. 切点在锥面（正 nappe）约束：球上切点 `T = C - side r_s g`（`side=+1` 时 `T = C - r_s g`，
   `side=-1` 时 `T = C + r_s g`）。用最终几何的顶点 `A_final` 与轴 `d`：
   `u_T = dot(T - A_final, d) = u_c_final + side r_s sin(theta)`（因为 `dot(g, d) = -sin(theta)`）。
   要求 `u_T >= -1e-12`（数值容差内非负；`u_T=0` 即切点正好在锥顶，允许），否则返回 `None`。
   例：`A=(0,0,6-4√3)`、`C=(0,0,A.z-3)`、`r_s=2`、`theta=30°`：
   `f=+1.5`（`side=+1`）、`t=0.5`、`u_c'=-3.25`、`u_T=-3.25+1=-2.25<0` → 拒绝。
8. 轴上的内切奇异构型（实现补充，写清）：若 `rho_c <= 1e-12` 且梯度步会跨越轴线
   （即 `rho_c + t cos(theta) < -1e-12`：内切族 `side=-1`、`t<0`），直接沿 `g` 位移会使
   径向方向翻号（新 `rho = -(rho + t cos)`），`f'` 不再等于 `f+t`，一次求解不闭合、幂等性
   失败。此时选正 nappe 上最近的可行相切球心：相对球心落在轴上
   `u* = r_s / sin(theta)`（`f = -r_s`），相对位移为
   `-rho_c e + (u* - u_c) d`。例 `C=(0,0,A.z+3)`：`f=-1.5`、`side=-1`、`t=-0.5` →
   相对位移 `(0,0,1)`，最终 `rho'=0`、`u'=4`、`f'=-2`、`u_T=4-2*0.5=3>=0`；球移动时
   球心上移 1，圆锥移动时圆锥顶点下移 1。外切族（`side=+1`）若足迹越过轴线则直接拒绝
   （其切点必在锥顶以下/反向 nappe）。
9. 切点公式验收：`u_T = u_c_final + side r_s sin(theta)` 与按 `T = C - side r_s g` 直接计算
   的 `dot(T - A_final, d)` 在测试中双向断言（单位测试与集成测试均有）。

## 3. side / flipped / one-shot / 幂等

- `tangent_is_plane_cylinder`（实际为 one-shot 判定函数，名保持不变）新增两顺序
  `(Center, Axis { radius: None, half_angle: Some(_), .. })` 与反向。
  稳态求解器（`transform_is_noop.rs`）对 one-shot 对强制 `flipped=false`：解后
  `f = side r_s`，下一遍 `side` 相同、`t=0`、`delta` 恒等 → 幂等。
- `MATEFLIP` 预校验 `tangent_delta(..., true).is_some()`：外切族解后翻到 `f=-r_s`，
  再翻回 `f=+r_s`；每次翻转是一次事务/一步 undo；`flipped` 标志写入 session mate 行，
  保存（`tables/mates.json`）后重开按保存族重解。undo 只恢复几何，不改 mate 行/标志
  （与既有 flip 测试一致）。
- 翻转对称性：翻转后的最终 `u_T` 与翻转前当前相切点一致，因此已解的外/内切构型双向翻转
  都保持正 nappe（几何上外切解 `u_T=u_c+r_s sin>=0`；内切解 `u_T=u_c-r_s sin>=0`）。
- 切换示例（夹具 `A=(0,0,6-4√3)`、`C=(10,0,2)`、`r_s=2`、`theta=30°`）：
  `f=3√3+2`，`t=-3√3`，`g=(√3/2,0,-1/2)`：
  球先/锥后时圆锥平移 `-t g=(9/2,0,-3√3/2)`；锥先/球后时球平移 `t g=(-9/2,0,3√3/2)`；
  两种顺序最终 `f'=+2`。`MATEFLIP` 后 `f'=-2`（球相对位移 `(-2√3,0,2)`、圆锥反向），
  再翻恢复原放置。

## 4. pair 支持与拒绝组

- `tangent_pair_supported_cone` 新增 `Center + Axis{radius None, half_angle Some, apex}`
  两顺序；除圆锥合法性外还要求：球半径 `abs` 后有限且 `>0`；存在正 nappe 的相切解
  （即调用 `sphere_cone_delta(..., flipped=false, ...)` 为 `Some`）。因此切点在锥顶以下
  （`u_T<0`）的配对在 `MATE TANGENT` 的 `tangent_pair_supported` 检查处即被拒绝：
  `assembly.mate.tangent_reference`，零 mate 行、零 undo、零几何写入。
- 既有拒绝不变：圆锥+圆锥、圆锥+圆柱、圆锥+边（`tangent_reference`）；两平面、边、整实体
  仍拒绝；圆柱（`radius: Some`）球–圆柱分支不受影响；平面–圆锥/平面–圆柱/平面–球/
  圆柱–圆柱/球–球既有行为不变。
- 消息与注释：
  - `app_assembly.rs`（996 行，行数不变）：三处 `assembly.mate.tangent_reference` 文案与
    `mateflip.tangent_unsupported` 文案补“a conical face reference and a spherical face
    reference / a cone and a sphere”；`MATEFLIP` 文档注释补 cone/sphere、`f` 符号与
    切点正 nappe。
  - `mate_tangent.rs`（992 行）：只改分派判定（one-shot 两 arm）、注释与既有文档；
    `tangent_delta_cone` 先于 `tangent_delta` 的 match 分发（圆锥–球由 cone 模块处理）。
  - `mate_tangent_cone.rs`（911 行）：几何、pair 判断、delta 分发与新单测。
  - `crates/cad-domain/src/assembly.rs`（仅 `Tangent` 变体注释）。

## 5. 测试清单

新文件 `crates/cad-app/tests/assembly_tangent_cone_sphere.rs`（992 行，7 项）：

1. `sphere_then_cone_moves_the_cone_onto_the_outside_family`：球先圆锥后；圆锥仅平移
   `(9/2,0,-3√3/2)`、球 placement 不变；`f'=+r_s`；切点 nappe `u_T>=0` 且
   `u_T=u_c+r_s sinθ`；重复 MATE 零写入且 mate 不重复；一步 undo 恢复圆锥放置、mate 行保留。
2. `cone_then_sphere_moves_the_sphere_by_the_gradient_shift`：圆锥先球后；球仅平移
   `t g`（`t=r_s-f`），圆锥不变；`f'=+r_s`；切点 nappe；重复 MATE 零写入；undo 恢复球放置。
3. `an_inside_sphere_on_the_axis_is_solved_in_one_step_in_either_order`：初始
   `C=(0,0,A.z+3)`（`f=-1.5<0`，内切族 `side=-1`）；两顺序分别移动球 `(0,0,+1)` / 圆锥
   `(0,0,-1)`；最终 `rho=0,u=4,f'=-2,u_T=3`；重复 MATE 零写入。
4. `mateflip_switches_cone_sphere_between_outside_and_inside_and_back`：两顺序各跑
   MATE→flip（`flipped=true`，`f=-r_s`，相对放置改变，切点 nappe）→flip 回
   （`flipped=false`，`f=+r_s`，恢复原放置）→第三次 flip→undo（几何回外切族、
   `flipped` 标志保持 true）；每步 undo 深度断言。
5. `a_cone_sphere_tangent_survives_reopen_on_the_saved_family`：`flipped in {false,true}`：
   snapshot 的 `mates` 表 kind/sub_elements/flipped 断言；`install_snapshot` 重开后保持
   原放置与原族 `f=±r_s`；再次 MATE 零写入、不重复。
6. `tangent_refuses_a_cone_sphere_pair_with_the_tangency_point_below_the_apex`：两顺序、
   `C=(0,0,A.z-3)`；报 `assembly.mate.tangent_reference`；mates 为空、undo 深度不变、
   三实体 placement 全不变。
7. `tangent_still_refuses_cone_cone_and_cone_edge_pairs`：cone+cone、cone+edge、edge+cone
   均 `assembly.mate.tangent_reference`，零写入。

`mate_tangent_cone.rs` 模块单测新增 4 项：

- `sphere_then_cone_moves_the_cone_onto_the_external_family`（含 `f'=2`、切点 `u_T` 公式、
  稳态恒等、flipped 族 `f'=-r_s`）；
- `cone_then_sphere_moves_the_sphere_to_the_gradient_shift`（`t g` 数值方向、`u_T>=0`、稳态恒等）；
- `inside_family_from_the_axis_or_off_it_is_solved_in_one_step`（轴上边界分支：球/锥各 `±d`，
  离轴内切中心 `(1,0,4)` 走通用梯度分支，`f'=-r_s`）；
- `a_sphere_behind_the_apex_and_bad_sphere_radii_are_refused`（轴后 `u_T=-2.25` 拒绝、
  `pair_supported` 两顺序 false；radius `0/NaN/inf` 拒绝、负半径取 abs；cone+cone、
  cone+edge、球+圆柱轴在 cone 模块不处理；合法球–锥两顺序支持）。

既有测试同步（未放宽断言，只删除/替换已不再成立的“球–锥 tangent 拒绝”用例）：

- `assembly_tangent_cone.rs`：拒绝组 `8→6`，移除 cone–sphere / sphere–cone 两例；模块注释同步。
- `assembly_tangent_sphere.rs`：拒绝组移除 sphere–cone；fabricated flip 拒绝组将
  sphere–cone 换成 sphere–cylinder（仍 `mateflip.tangent_unsupported`）；模块注释同步。
- `assembly_tangent_sphere_pair.rs`：拒绝组 `3→1`，移除 sphere–cone / cone–sphere；注释同步。
- `assembly_tangent_sphere_axis.rs`：拒绝测试改名 `tangent_refuses_sphere_edge_without_writing`，
  移除 sphere–cone / cone–sphere 两例；注释同步。
- `assembly_sphere_concentric.rs`：球面与其他 mate 的拒绝测试中，tangent 拒绝配体由
  sphere–cone face 改为 sphere+自身 mesh edge（仍 `assembly.mate.tangent_reference`）；
  该文件保持 1000 行。
- `assembly_tangent_flip.rs`：模块注释与测试名由“cone against a non-plane reference”改为
  “cone against a cone or cylinder reference”（用例本来就是 cone+cone/cone+cylinder，仍拒绝）。

## 6. 主控验证命令（**全部 NOT RUN**）

```text
cargo fmt --all -- --check                                              NOT RUN
cargo check -p cad-app -p cad-domain --all-targets --locked             NOT RUN
cargo test -p cad-app --lib assembly::mate_tangent_cone --locked        NOT RUN
cargo test -p cad-app --lib assembly --locked                           NOT RUN
cargo test -p cad-app --test assembly_tangent_cone_sphere --locked      NOT RUN
cargo test -p cad-app --test assembly_tangent_cone --locked             NOT RUN
cargo test -p cad-app --test assembly_tangent_sphere --locked           NOT RUN
cargo test -p cad-app --test assembly_tangent_sphere_pair --locked      NOT RUN
cargo test -p cad-app --test assembly_tangent_sphere_axis --locked      NOT RUN
cargo test -p cad-app --test assembly_tangent_flip --locked             NOT RUN
cargo test -p cad-app --test assembly_sphere_concentric --locked        NOT RUN
cargo test -p cad-app --test assembly_cone_concentric --locked          NOT RUN
cargo test -p cad-app --test assembly_mate_flip_more --locked           NOT RUN
cargo test -p cad-app --test assembly_mateflip_index --locked           NOT RUN
cargo clippy -p cad-domain -p cad-app --all-targets --locked -- -D warnings  NOT RUN
python3 scripts/check-file-size.py                                      NOT RUN
python3 scripts/check-file-naming.py                                    NOT RUN
python3 scripts/check-i18n.py                                           NOT RUN
```

说明：本 lane 未运行 cargo/前端/截图命令，以上结果一律留待主控填写。

## 7. 边界与风险

- 只处理圆锥**正 nappe 的侧面**相切；`u_T=0`（切点在锥顶）接受，`u_T<0` 拒绝；
  无限双锥反向 nappe 不解。
- 轴上内切（`rho_c<=1e-12` 且梯度步跨轴）采用“轴上的目标站位”解（`u*=r_s/sinθ`），
  这是相切球心轨迹上的合法解但**不是**唯一解；不约束绕轴旋转或球心沿相切轨迹的其它自由度。
  若实现方希望保持纯 `t g` 公式，该构型会在一次求解后不闭合/不幂等（本 lane 用轴上站位
  分支避免，单测与集成测试均覆盖 `C=(0,0,A.z+3)`）。
- `tangent_pair_supported_cone` 对球–锥是**依赖当前几何**的判定（当前构型无正 nappe 解即不支持）；
  这使 `MATE TANGENT` 能以 `assembly.mate.tangent_reference` 零写入拒绝 u_T<0 的配对。
- `tangent_delta` 本身对 u_T<0 返回 `None`；若该行绕过 MATE（例如伪造持久化行）被求解器
  读到，稳态求解器按 `continue` 跳过（不写几何），不会报错；`MATEFLIP` 预校验会拒绝无翻转
  解的伪造行（`mateflip.tangent_unsupported`）。
- 球半径取 `abs`（与既有球分支一致），非有限/`<=0` 拒绝；圆锥半角 `(0,90°]`、`sin>0`、
  `cos>=0`、apex 有限；`Axis{radius: Some, half_angle: Some}` 不当圆锥处理（仍走圆柱分支）。
- 浮点容差：`f >= -1e-12` 选 `+1`，`u_T < -1e-12` 拒绝，几何断言容差 `1e-9`。
- 无 schema/minor 变更（`MateRef` 为运行时结构）；mate 行仍只持久化 `kind`/`components`/
  `sub_elements`/`flipped`，保存/重开复用既有 `tables/mates.json`。
- 文件行数（编辑后）：`mate_tangent_cone.rs` 911、`mate_tangent.rs` 992、
  `app_assembly.rs` 996、`assembly_sphere_concentric.rs` 1000、
  `assembly_tangent_cone_sphere.rs` 992（均 `<=1000`）。
- 证据为源码/合同测试设计；真实 GPU/宿主 UI/其它平台 NOT VERIFIED。
