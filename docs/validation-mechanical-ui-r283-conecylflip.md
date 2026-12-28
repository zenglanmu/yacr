# 机械设计域能力复刻第 283 轮：`MATE TANGENT` 圆锥–圆柱 `flipped` 仅 cylinder-first 支持（lane `conecylflip`，2026-12-29）

**验证状态：NOT RUN。** 本 lane 只编辑文件，未运行任何 `cargo test` / `cargo build` /
`cargo check` / `cargo clippy` / `cargo fmt --check`、`npm test` / `npm run build` / `tsc`
或截图；仅用 `rustfmt --edition 2021` 对编辑后的 Rust 文件做了格式化（非构建/测试）。
下列测试与门禁结果由主控在合并后运行并记录。

分支：`solidworks/r283-conecylflip`；基线：`main` `fca605cc8`。

> 修正记录：首版曾尝试 cone-first `flipped` 取 `v'=-v`。数学上
> `n'(s) = -n(-s)`，作为无向平面两族是**同一对平面**，非并列构型下与 unflipped 平移
> delta 完全相同；对已收敛的非并列 mate，`MATEFLIP` 会 `applied` 但 delta 恒等（假翻转）。
> 主控审查驳回该设计，最终版本**只保留 cylinder-first 的真实第二族**，cone-first `flipped`
> 恢复拒绝且不写入。

## 1. 改动文件

| 文件 | 变化 |
|---|---|
| `crates/cad-app/src/assembly/mate_tangent_cone_cylinder.rs` | 761→**850 行**：`cylinder_cone_plane`/`cylinder_then_cone_delta` 增加 `flipped: bool`；cylinder-first flipped 用 `perpendicular_to(e)`；cone-first `flipped` 仍在 `tangent_delta_cone_cylinder` 返回 `Some(None)`；模块文档改写；`cylinder_first_cone_flipped_is_refused` 改为成功/几何/幂等/矩阵重复测试；cone-first 拒绝测试恢复。 |
| `crates/cad-app/src/assembly/mate_tangent_cone.rs` | 990→**994 行**（仅文档）：模块头与 `tangent_delta_cone` 返回边界写明 cone/cylinder 仅 cylinder-first 支持 `flipped`、cone-first 拒绝及原因；委托调用未改。 |
| `crates/cad-app/src/assembly/mate_tangent_cone_pair_tests.rs` | 580→**582 行**：旧回归测试 `old_plane_cone_sphere_cone_and_cone_cylinder_rules_are_unchanged` 中，cone-first (cone, cylinder) flipped 保持 `Some(None)`/`None`，cylinder-first (cylinder, cone) flipped 由 `Some(None)`/`None` 改为 `Some(Some)`/`Some`，注释同步。 |
| `crates/cad-app/src/app_assembly.rs` | 997→**997 行**（不增行）：`MATEFLIP` 文档把 “a cylinder and a cone (cylinder first)” 加入可翻转列表，把 “a cone first and a cylinder second” 加入无解列表；`mateflip.tangent_unsupported` 消息仍含 “a cone and a cylinder”（cone-first 仍可拒绝）；one-shot 注释写 cylinder-first cone/cylinder 走稳态 flag。 |
| `crates/cad-domain/src/assembly.rs` | 737→**737 行**（仅文档）：`MateKind::Tangent` 文档写求解 `flipped` 族（cone/cylinder 仅 cylinder-first），sphere/cylinder 保持拒绝。 |
| `crates/cad-app/tests/assembly_tangent_flip.rs` | 949→**990 行**：文件头与夹具注释同步；旧 `cone_against_a_cylinder_reference_refuses_the_flip_without_writing`（两例拒绝）拆为：cone+cylinder（cone first）仍拒绝且零写入（精确断言同旧的第一例）；新 `cylinder_against_a_cone_reference_flips_to_the_fixed_perpendicular_plane`（cylinder+cone 翻转成功、几何/法向/幂等/不变实体断言）。旧 cone–cone 翻转测试未改。 |
| `AGENTS.md` | MATE 装配句更新 cone–cylinder：仅 cylinder-first 支持 `flipped`（固定 `perpendicular_to(e)` 法向 + `+R` 平面，幂等/退化同解）；cone-first unflipped 公式不变，cone-first `flipped` 明确拒绝（`v'=-v` 只反 s 标号、两无向切平面族相同、无独立翻转解）；`MATEFLIP` 仅 cylinder-first 成功写入。 |
| `docs/validation-mechanical-ui-r283-conecylflip.md` | 本文件（NOT RUN）。 |

未改：命令 ID、schema、`.ymodel` minor、i18n、前端、插件、依赖；历史记录
`docs/validation-mechanical-ui-r279-tangentcyl.md` 不改；`docs/compatibility.md`、
`docs/mechanical-command-target.md` 由主控写。`mate_tangent.rs`（477 行）无改动（委托路径不变）；
`tangent_is_plane_cylinder` 仍对 cone/cylinder 两顺序返回 false（不走 one-shot 侧移，走稳态 flag）。

## 2. cone–cylinder flipped 几何与边界

共同切平面约束与 unflipped 相同：平面 P 过圆锥 apex A，单位法向 n 满足
`n·d = s·sinθ`（s=±1，圆锥在 `n·(x−A)` 符号为 s 的一侧），`n·e = 0`，圆柱轴到 P 的有符号距离
`n·(C_axis−A) = −s·R`（锥/柱分居两侧，外切）。

### 2.1 cone first / cylinder second（第二圆柱平移，`flipped` 拒绝）

- unflipped 逐字保持：`u = normalize(d−(d·e)e)`，`h=|d−(d·e)e|`，`v = normalize(e×u)`，
  `n(s) = (s·sinθ/h)u + (sqrt(h²−sin²θ)/h)v`；按两 s 族残差
  `|n(s)·(C−A)+sR|` 选最近，并列取 `+1`；目标距离 `−sR`；纯平移
  `δ = n·(−sR − n·(C−A))`；`h<=1e-12` 或 `sinθ > h+1e-12` 拒绝。
- `flipped = true`：`tangent_delta_cone_cylinder` 对该配对直接返回 `Some(None)`，
  `tangent_delta(..., true)` 返回 `None`；`MATEFLIP` 预校验失败，返回
  `mateflip.tangent_unsupported`，不切换 flag、不写入、不产生 undo。
- 拒绝原因：cone-first 平面法向必须满足 `n·e=0`、`n·d=s·sinθ` 且 n 单位，在 e 的垂面内对每个
  s 只有 `±` 两个 `v` 方向；`v'=-v` 给出 `n'(s)=-n(-s)`，即同一对无向切平面仅法向反向，
  不存在独立第二族（否则 `MATEFLIP` 只会产生恒等/依赖并列 tie-break 的假翻转）。

### 2.2 cylinder first / cone second（第二圆锥旋转+平移，`flipped` 支持）

- unflipped 逐字保持：`n = radial/rho`（radial=`(A−C)−((A−C)·e)e`，`rho>1e-12` 否则
  `perpendicular_to(e)`），平面 `n·(x−C)=+R`，`u = normalize(d−(d·n)n)`（失败用
  `perpendicular_to(n)`），`d' = sinθ·n + cosθ·u`，绕 apex 旋转，apex 平移到
  `n·(A'−C)=R`；组合 `translation · rotated_about(apex, rotation_between(d,d'))`。
- flipped：`n = perpendicular_to(e)`（现有 helper：`|e.x|<0.9` 取 `normalize(e×X)`，否则
  `normalize(e×Y)`；与 apex 位置无关），平面 `n·(x−C)=+R`；圆锥仍 `d'=sinθ·n+cosθ·u`、
  apex 移到 `n·(A'−C)=R`；锥/柱仍分居两侧。因 n 不随 apex 移动而变，再解 flipped 为恒等，
  重复 solve 矩阵逐位相同。
- 与 unflipped 的差异：题设 C(0,0,0)、e(0,0,1)、R=1、A(2,0,0)、d(0,1,0)、θ=20° 时，
  unflipped `n=(1,0,0)`；flipped `n=perpendicular_to(e)=(0,1,0)`（与 d 平行 → `u=(0,0,−1)`），
  `d'=(0,sin20°,−cos20°)`，apex 移到 (2,1,0)，与 unflipped delta 不同。
- 退化：apex 在圆柱轴上（radial=0）时 unflipped fallback 已经是 `perpendicular_to(e)`，与 flipped
  同解；单测用 A(0,0,2) 断言两拼写矩阵逐位相等，不特殊处理。

### 2.3 拒绝/退化与 supported / MATEFLIP

- 圆锥引用无效（radius 非 None、half_angle 缺失/非有限/≤0/>π/2、apex 缺失或非有限、方向不可
  归一化）、圆柱引用无效（radius 非 Some/非有限/≤0、带 half_angle 或 apex、anchor 非有限、
  方向不可归一化）、cone-first 的 `h<=1e-12` 或 `sinθ>h+1e-12` 仍返回 `Some(None)`；
  非 cone/cylinder 引用对返回 `None`。
- `flipped`：cone-first `Some(None)`/`tangent_delta` None；cylinder-first 合法引用正常求解
  `Some(Some(delta))`。`tangent_pair_supported_cone_cylinder` 仍按 unflipped 评估。
- `tangent_is_plane_cylinder` 未改，cone/cylinder 两顺序仍 false：cylinder-first 的 `MATEFLIP`
  翻转 session flag 后由 `solved_mate_entities` 以 `mate.flipped=true` 调 `tangent_delta`；
  校验 `tangent_delta(first, second, true).is_some()` 通过，切 flag 并写一条事务/undo；
  cone-first 的校验失败，写前拒绝。

## 3. 旧测试同步（旧→新，逐个）

1. `crates/cad-app/src/assembly/mate_tangent_cone_cylinder.rs::cone_first_cylinder_flipped_is_refused`
   - 相对基线（`fca605cc8`）**保持不变**：`tangent_delta_cone(..., true)` = `Some(None)`、
     `tangent_delta(..., true)` = `None`、unflipped `Some`、supported true、
     `!tangent_is_plane_cylinder`。首版中间状态曾改为成功测试，最终恢复为基线断言。
2. `crates/cad-app/src/assembly/mate_tangent_cone_cylinder.rs::cylinder_first_cone_flipped_is_refused`
   → `cylinder_first_cone_flipped_uses_the_fixed_perpendicular_normal`
   - 旧：flipped 两调用 `Some(None)`/`None`、unflipped `Some`、`!tangent_is_plane_cylinder`。
   - 新：flipped `Some(Some(delta))`、`tangent_delta(..., true)` = `Some`；同题设 delta 非纯平移
     且非恒等；`cylinder_cone_plane(...,true)` 的 n=(0,1,0) 单位、`n·e=0`、s=+1；
     apex→(2,1,0)、dir→(0,sin20°,−cos20°)、`n·(A'−C)=R`、`n·d'=sin20°`、单位长、异侧；
     再解 flipped 恒等；重复矩阵逐位相等；unflipped radial n=(1,0,0) 且 unflipped delta 不同；
     apex 在轴上退化两拼写矩阵逐位相等；`!tangent_is_plane_cylinder` 保留。
3. `crates/cad-app/src/assembly/mate_tangent_cone_pair_tests.rs::old_plane_cone_sphere_cone_and_cone_cylinder_rules_are_unchanged`
   - 旧基线：cone/cylinder 两顺序 flipped 全部 `Some(None)`/`None`（4 断言）。
   - 新：cone-first (cone, cylinder) flipped 保持 `Some(None)`（`tangent_delta_cone`）与
     `None`（`tangent_delta`）；cylinder-first (cylinder, cone) flipped 改为 `Some(Some)`
     （`tangent_delta_cone`）与 `Some`（`tangent_delta`）；注释改为 “cylinder first … solved
     flipped … cone first … refuses the flip”。unflipped 两顺序 `Some` 断言不变。
4. `crates/cad-app/tests/assembly_tangent_flip.rs`
   - 旧基线测试 `cone_against_a_cylinder_reference_refuses_the_flip_without_writing`：包含
     cone+cylinder、cylinder+cone 两例，均期望 `mateflip.tangent_unsupported`、flag 保持 false、
     undo depth 不变、四实体放置逐位不变。
   - 新：该测试名保留，只保留 **cone+cylinder（cone first）** 一例，断言逐字保留旧的第一例
     （`mateflip.tangent_unsupported`、flag=false、undo 不变、cone 100/cone 103/box 101/
     cylinder 102 全不变）。
   - 新测试 `cylinder_against_a_cone_reference_flips_to_the_fixed_perpendicular_plane`：
     **cylinder+cone（cylinder first）** 期望 `mateflip` 成功并含 `mateflip.applied`、
     mate 表长度 1、flag=true、undo depth+1；cylinder 102/cone 103/box 101 不变；
     cone 100 face origin→(0,−3.2,−1.4)、axis→(0,−0.8,−0.6)；固定法向 n=(0,0,−1)、
     平面 `n·(A'−C)=3`、`n·d'=0.6`、锥/柱异侧。
   - 文件头原“cone against a cylinder reference … refused”改为列出“a cone first against a
     cylinder second”仍拒绝与“cylinder/cone (cylinder first)”翻转；`cone_database` 注释同步。
   - 旧 cone–cone 翻转测试断言未改。
5. 文档同步（无断言）：`mate_tangent_cone.rs` 模块头/`tangent_delta_cone` 文档；
   `app_assembly.rs` `MATEFLIP` 文档/消息/one-shot 注释；`cad-domain/src/assembly.rs`
   `MateKind::Tangent` 文档；`AGENTS.md` cone–cylinder 句。
   旧 unflipped cone–cylinder 单测断言与常量未改（`cone_cylinder_plane` 保持无 `flipped` 参数）。

## 4. 新测试矩阵

`crates/cad-app/src/assembly/mate_tangent_cone_cylinder.rs::tests`（仍 8 个）：
1. `cone_first_cylinder_translates_to_the_unflipped_tangent_plane`（unflipped 题设不变）。
2. `cone_first_cylinder_flipped_is_refused`（恢复基线：cone-first flipped 拒绝）。
3. `cylinder_first_cone_rotates_about_its_apex_onto_the_plane`（unflipped 题设不变）。
4. `cylinder_first_cone_flipped_uses_the_fixed_perpendicular_normal`（新成功测试，含 on-axis 退化同解）。
5. `cone_first_with_h_equal_to_sin_theta_uses_the_single_normal`（不变）。
6. `cone_first_with_h_below_sin_theta_or_zero_is_refused`（不变）。
7. `invalid_cone_and_cylinder_refs_are_refused`（不变）。
8. `old_plane_cone_and_sphere_cylinder_pairs_are_unchanged`（不变）。

`crates/cad-app/tests/assembly_tangent_flip.rs`（7→**8 个**测试）：旧 cone–cone 翻转测试等 6 个
不变；新增/拆分后为 `cone_against_a_cylinder_reference_refuses_the_flip_without_writing`
（cone-first 拒绝）与 `cylinder_against_a_cone_reference_flips_to_the_fixed_perpendicular_plane`
（cylinder-first 成功）。

## 5. 主控验证命令（NOT RUN）

```text
cargo test -p cad-app --lib tangent --locked
cargo test -p cad-app --test assembly_tangent_flip --locked
cargo test -p cad-app --test assembly_tangent_cylinder --locked
cargo test -p cad-app --test assembly_tangent_cone --locked
cargo check -p cad-app --all-targets --locked
cargo clippy -p cad-domain -p cad-db -p cad-store-zip -p cad-app -p cad-ui-core -p cad-host -p cad-constraint -p cad-connector-acadrust -p cad-kernel-solidcore -p cad-cli-tools --all-targets --locked -- -D warnings
cargo fmt --all -- --check
python3 scripts/check-file-size.py
python3 scripts/check-file-naming.py
python3 scripts/check-command-docs.py
python3 scripts/check-architecture.py
```

以上全部 **NOT RUN**（本 lane 只编辑文件）。未运行全量 `cargo test --workspace --locked`、
其它平台交叉编译、web/wasm 构建、前端 npm 测试/构建、真实宿主截图；真实 GPU/显示/输入验收
NOT RUN。

## 6. 风险点

- **cone-first `flipped` 永久拒绝**：`tangent_delta_cone_cylinder(cone, cylinder, true)` 返回
  `Some(None)`、`tangent_delta` 返回 `None`、`MATEFLIP` 返回 `mateflip.tangent_unsupported`
  且零写入/不切换 flag。数学依据：`v'=-v` 时 `n'(s)=-n(-s)`，两无向平面族相同，无独立第二族。
  如后续产品要求 cone-first 翻转，需改变几何定义（例如圆柱同侧 `+sR` 内切）而非仅翻转 v。
- cylinder-first flipped 用固定 `perpendicular_to(e)`，与 radial 不同（除非 apex 恰在轴上）；
  固定 n 与圆锥轴可能平行（单测即如此），此时 `u` 走 `perpendicular_to(n)` fallback，确定性；
  fallback 与原 unflipped 相同。apex 在轴上时与 unflipped 同解，属退化，不特殊处理。
- `tangent_pair_supported_cone_cylinder` 仍按 unflipped 判定；合法 cylinder-first 配对
  unflipped 可解时 flipped 也可解（flipped 无额外条件）；cone-first flipped 的拒绝不被
  supported 反映（supported 只表示 MATE 创建可用性）。
- 未运行编译/测试：新增测试里的数值（apex→(0,0,1)、axis→(0,−0.8,−0.6)、face origin→
  (0,−3.2,−1.4)、n=(0,0,−1)、`n·d'=0.6`）由手算与公式推导，若 Rust 浮点或类型细节有误由
  主控在 §5 命令中确认/修正。

## 主控验证（2026-12-29）

- 主控验证：`cargo test -p cad-app --lib tangent` 77 passed / 1 ignored；`assembly_tangent_flip` 8、`assembly_tangent_cone` 6、`assembly_tangent_cylinder` 7；`cad-app --lib` 5611 / 3 ignored、`cad-ui-core --lib` 1657 / 1 ignored；10-crate clippy、fmt、门禁（i18n 11123、file-size 7569、architecture 42、file-naming、command-docs 0 mismatches）全部通过；`cargo fmt --all` 已格式化。
- 主控审查：首版 cone-first `v'=-v` 物理上只是 s 标号反转、两无向切平面族相同，MATEFLIP 会“applied 但恒等”，已退回并修正为仅 cylinder-first flipped 固定法向真实第二族；cone-first flipped 恢复明确拒绝且零写入（测试名/断言恢复基线）；已复核分支最终 commit `d53f36b93`。本轮无截图。
