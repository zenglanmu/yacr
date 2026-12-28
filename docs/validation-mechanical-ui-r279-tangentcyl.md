# 机械设计域能力复刻第 279 轮：`MATE TANGENT` 新增圆锥侧面–圆柱侧面（lane `tangentcyl`，2026-12-29）

**验证状态：NOT RUN。** 本 lane 只编辑文件，未运行任何 `cargo test` / `cargo build` /
`cargo check` / `cargo clippy` / `cargo fmt --check`、`npm test` / `npm run build` / `tsc`
或截图；仅用 `rustfmt --edition 2021` 对编辑后的 Rust 文件做了格式化（非构建/测试）。
下列测试与门禁结果由主控在合并后运行并记录。

分支：`solidworks/r279-tangentcyl`；基线：`main` `855a6ca01`。

## 1. 改动文件

| 文件 | 变化 |
|---|---|
| `crates/cad-app/src/assembly/mate_tangent_cone_cylinder.rs` | 新增，**758 行**：圆锥/圆柱共同切平面几何、两顺序 delta、`flipped` 拒绝、supported 判定与 8 个单元测试（模块内 `#[cfg(test)]`）。 |
| `crates/cad-app/src/assembly/mate_tangent_cone.rs` | 943→**960 行**：仅加新模块委托调用（supported 与 delta 各一处，约 +8 行）与文档。 |
| `crates/cad-app/src/assembly.rs` | 45→**46 行**：注册 `mod mate_tangent_cone_cylinder;`。 |
| `crates/cad-app/src/assembly/mate_tangent.rs` | **1000 行不变**：只改文档注释（模块头、`tangent_pair_supported` 句），无代码改动；`tangent_is_plane_cylinder` 保持不含 cone/cylinder（该配对 flipped 未实现，不属于 one-shot）。 |
| `crates/cad-app/src/app_assembly.rs` | 997 行不变：3 处 `assembly.mate.tangent_reference` 文案补“圆锥面–圆柱面”组合；`MATEFLIP` 文档补“cone and cylinder 无 flipped 解”。 |
| `AGENTS.md` | 596 行不变：MATE/装配句补 cone–cylinder 两种顺序、几何公式、拒绝条件与 flipped 规则。 |
| `docs/validation-mechanical-ui-r279-tangentcyl.md` | 本文件（NOT RUN）。 |

未改：命令 ID、schema、`.ymodel` minor、i18n、前端、插件、依赖、`max_entry_bytes.rs`（998 行）、
`app_drawing_symbols.rs`（976 行）、旧测试文件、`docs/compatibility.md`、
`docs/mechanical-command-target.md`（主控写）。

## 2. 几何约定与两顺序

圆锥 C(A, d, θ)：`MateRef::Axis { radius: None, half_angle: Some(θ), apex: Some(A) }`，
θ ∈ (0, π/2]，d 单位轴指向正 nappe；圆柱 K(C, e, R)：`radius: Some(R), half_angle: None, apex: None`，
R > 0，e 单位轴，C 为轴 anchor。共同切平面 P 过 A，单位法向 n 满足：

- `n·d = s·sinθ`（s = ±1；圆锥位于 `n·(x−A)` 符号为 s 的一侧）；
- `n·e = 0`；
- 圆柱轴到 P 的有符号距离 `n·(C_axis−A) = −s·R`，使圆柱位于圆锥相反侧（外切）。

### Cone first / Cylinder second（第二个圆柱平移）

- `h = |d − (d·e)e|`，`u = normalize(d − (d·e)e)`，`v = normalize(e × u)`。
- `h ≤ 1e-12` 或 `h < sinθ` → 无共同切平面，返回 `Some(None)`（supported false；
  注意 `h` 判据带 1e-12 容差：`sinθ > h + 1e-12` 拒绝）。
- 候选法向 `n(s) = (s·sinθ/h)·u + (sqrt(h²−sin²θ)/h)·v`（单位、⊥e、n·d = s·sinθ）。
  注意：非 h=1 时不能写成 `s·sinθ·u + cosθ·v`（那不是单位向量且 n·d 变成 s·sinθ·h）；
  本实现用归一化后的 `sinθ/h` 与 `sqrt(1−(sinθ/h)²)`。
- unflipped 族选择：比较 `|n(s)·(C−A) − (−sR)|`（s=+1 与 s=−1），取较小者；
  并列取 `+1`。这样当前已解状态（任一合法族，残差为 0）再解为 identity。
- 平移 `δ = translation(n · (−s·R − n·(C−A)))`；e 不变（n⊥e），故纯平移。
- `h = sinθ` 时 `sqrt` 项为 0、法向退化为唯一 `s·u`，仍可解；`h > sinθ` 正常。

### Cylinder first / Cone second（第二个圆锥绕 apex 旋转 + 平移）

- `radial = (A−C) − ((A−C)·e)e`，`rho = |radial|`；`rho > 1e-12` 时
  `n = radial/rho`，否则（apex 在轴上）`n = perpendicular_to(e)`（确定性）。
- 平面 P 取 `n·(x−C) = +R`（s = +1；圆柱在 n 负侧，圆锥在 n 正侧）。
- `u = normalize(d − (d·n)n)`；若 d 与 n 平行（`normalize` 失败）则
  `u = perpendicular_to(n)`。目标轴 `d' = sinθ·n + cosθ·u`（单位，n·d' = sinθ）。
  旋转 `rotation_between(d, d')` 绕 **apex**（`rotated_about(apex, rotation)`），
  apex 旋转中不动。
- apex 平移：`A'` 需满足 `n·(A'−C) = R`，平移量
  `translation(n · (R − n·(A−C)))`。
- 组合 `delta = translation.matrix_mul(&rotated)`（先旋转后平移）；第二个参考（圆锥）移动。
- 再解 identity：解后在 n 侧 `n·(A'−C)=R>0`，故新径向仍为 n；`d'` 的垂直分量仍为
  `cosθ·u`（θ=90° 时 cos=0，u 无关但 d'=n），旋转为单位；平移量为 0。

### flipped 规则（两种顺序均明确拒绝）

- `flipped = true` 时 `tangent_delta_cone_cylinder` 对已识别的 cone/cylinder 配对直接返回
  `Some(None)`（外层 Some=本模块处理，内层 None=拒绝）；因此 `tangent_delta(..., true)`
  返回 `None`，`MATE TANGENT` 稳态求解（行 flipped 恒为 false，或伪造 flipped 行时）不会移动；
  `MATEFLIP` 预先调用 `tangent_delta(..., true)` 校验失败，返回
  `mateflip.tangent_unsupported`，不切换 flag、不写入、不产生 undo。
- 本 slice **仅实现外部 unflipped 族**；另一族（把圆锥移到圆柱另一侧平面）未暴露。
  旧集成测试 `assembly_tangent_flip.rs::cone_against_a_cone_or_cylinder_reference_refuses_the_flip_without_writing`
  （cone+cone、cone+cylinder、cylinder+cone 三例）因此逐字保持通过，无需修改。
- `tangent_is_plane_cylinder` 未加入 cone/cylinder：该谓词表示“当前几何侧可 one-shot flip”的
  配对，而本配对没有 flipped 解；保持原样也保证旧测试与旧配对语义不变。

### 拒绝/退化条件与 handled 语义

- 圆锥引用：pattern 要求 `radius: None`；半角缺失/非有限/≤0/>π/2 拒绝；apex 缺失或任一坐标
  非有限拒绝；方向不可归一化（零/非有限）拒绝。
- 圆柱引用：`radius: Some(R)`，R 非有限或 ≤0 拒绝；带 half_angle/apex 的 radius 轴视为无效圆柱；
  anchor 任一坐标非有限拒绝；方向不可归一化拒绝。
- cone-first：`h ≤ 1e-12` 或 `h < sinθ` 拒绝。cylinder-first：除引用无效外总可解。
- 返回值：`None` = 不是（圆锥轴, 圆柱轴）配对；`Some(None)` = 已识别但拒绝（flipped、非法引用、
  无共同切平面）；`Some(Some(delta))` = 可解。
- `tangent_pair_supported_cone_cylinder` = `Some(Some(_))` 判定；`tangent_pair_supported_cone`
  先委托本模块；`tangent_pair_supported` 因此两顺序对合法可解配对返回 true，退化/非法返回 false。
- `app_assembly.rs` 的 `MATE TANGENT` 引用校验沿用 `tangent_pair_supported`，错误文案补
  “a conical face reference and a cylindrical face reference”。

## 3. 旧配对回归

- 旧 plane/cone、sphere/cone、sphere/cylinder、cylinder/plane 等分支未改；新模块对 Face/Center/Edge
  配对一律返回 `None`（不截胡）。
- `mate_tangent_cone.rs` 只加委托；旧函数 `plane_cone_delta`、`cone_plane_delta`、
  `sphere_cone_delta`、`valid_cone_ref`、旧 match 与旧测试全部逐字保留；旧返回边界不变。
- `mate_tangent.rs` 无代码改动（仅文档），避免 1000 行上限变化。
- `assembly_tangent_flip.rs` 旧测试不改；3 例 cone/cylinder ref 的 flip 仍返回
  `mateflip.tangent_unsupported` 且零写入（因为 flipped 被拒绝）。
- 新单元测试 `old_plane_cone_and_sphere_cylinder_pairs_are_unchanged` 追加回归断言：
  - plane/cone 旧例仍使轴倾斜到 `dot(n,d)=0.5`、apex 落在平面、flipped 得到 `−0.5`；
  - sphere/cylinder 旧例仍把球心移到径向 `r_s+R=3`（cylinder first；无 flipped 侧）；
  - cone/cone 仍不被 cone–cylinder 模块处理、`tangent_delta_cone` 仍为 `None`。

## 4. 新测试矩阵（`mate_tangent_cone_cylinder.rs::tests`，8 个）

1. `cone_first_cylinder_translates_to_the_unflipped_tangent_plane`
   - 题设例：A(0,0,0), d=(0,0,1), θ=30°, C(0,0,5), e=(1,0,0), R=1。
   - 断言：delta 纯平移（3×3 identity）、非 identity；n 单位、n·e=0、n·d=s·sinθ、
     残差并列取 s=+1；移动后 `n·(C'−A)=−R`；圆锥侧 s 与圆柱侧 −s 相反；
     再解 identity；同输入重复 solve 的矩阵逐位相等（确定性）。
2. `cone_first_cylinder_flipped_is_refused`
   - 同配置 `tangent_delta_cone(..., true)` = `Some(None)`，`tangent_delta(..., true)` = `None`；
     unflipped 仍 `Some`；`tangent_pair_supported_cone` true；`tangent_is_plane_cylinder` false。
3. `cylinder_first_cone_rotates_about_its_apex_onto_the_plane`
   - 题设例：C(0,0,0), e=(0,0,1), R=1, A(2,0,0), d=(0,1,0), θ=20°。
   - 断言：delta 非纯平移；n=(1,0,0)（径向）、n·e=0、s=+1；旋转后
     `d'=(sin20°, cos20°, 0)`，n·d'=sinθ，单位长，d'≠d；apex
     `A'=(1,0,0)`，n·(A'−C)=R；再解 identity；同输入重复 solve 矩阵逐位相等。
4. `cylinder_first_cone_flipped_is_refused`
   - `tangent_delta_cone(..., true)` = `Some(None)`，`tangent_delta(..., true)` = `None`；
     unflipped `Some`；`tangent_is_plane_cylinder` false。
5. `cone_first_with_h_equal_to_sin_theta_uses_the_single_normal`
   - θ=30°，d=(0.5, 0, √0.75)，e=(0,0,1) → h=sinθ=0.5，n 退化为单方向 ±u；
     断言仍平移可解、n 单位、n·d=s·sinθ、n·e=0、|n.x|=1、移动后距离=−sR、再解 identity。
6. `cone_first_with_h_below_sin_theta_or_zero_is_refused`
   - h=0.1 < sin30°=0.5 拒绝（Some(None)、supported false）；反序 cylinder-first 仍可解
     （supported true）；d∥e 时 h=0 拒绝（Some(None)/supported false）。
7. `invalid_cone_and_cylinder_refs_are_refused`
   - 合法配对两顺序 `tangent_pair_supported` true；
   - 圆锥 half_angle ∈ {0, −0.25, NaN, 2.0} 两顺序拒绝、supported false；
   - 无 apex、零方向圆锥、半径 ∈ {0, −1, NaN, +∞} 圆柱、零方向圆柱、NaN anchor、
     带 half_angle/apex 的 radius 轴（mixed cylinder）均 Some(None)/supported false。
8. `old_plane_cone_and_sphere_cylinder_pairs_are_unchanged`
   - 如上 §3 旧平面/圆锥、球/圆柱、圆锥/圆锥回归断言。

## 5. 主控验证命令（NOT RUN）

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

## 6. 风险点

- **flipped 未实现**：仅支持外部 unflipped 族，`MATEFLIP` 对 cone–cylinder 拒绝；
  旧集成测试的 flip 拒绝断言因此不变。若后续要支持另一族，需同时扩展
  `tangent_is_plane_cylinder` 语义、`MATEFLIP` 一次性侧移路径与旧集成测试用例。
- cone-first 的族选择用“到目标距离的残差最小”规则；当残差并列（含 h=sinθ 退化）时固定取
  s=+1，属有意确定性 tie-break；`h < sinθ` 或 `h ≤ 1e-12` 拒绝。
- cylinder-first 在 apex 位于圆柱轴上时用确定性 `perpendicular_to(e)`；若圆柱半径极端小
  （R ≤ 1e-12），移动后径向长度低于 `rho > 1e-12` 阈值可能触发 fallback，数值上极小半径
  可能不再是严格 identity（正常建模尺度无影响）。
- 新测试是合成几何单元测试，未新增真实 B-rep fixture 的 `MATE TANGENT` 端到端测试；
  创建路径经既有 `tangent_pair_supported` 委托，集成测试需主控按 §5 运行确认。
- 本 lane 未运行编译/测试；若 Rust 类型或格式细节有误，由主控在 §5 命令中修正/确认。

## 主控验证（2026-12-29）

- 主控验证：`cargo test -p cad-app --lib tangent` 70 passed / 1 ignored、`assembly_tangent_flip` 6、`assembly_tangent_cone` 5、`assembly_tangent_cone_sphere` 7、`assembly_tangent_cylinder` 7、`cad-app --lib` 5604 / 3 ignored、`cad-ui-core --lib` 1657 / 1 ignored、10-crate clippy、fmt、门禁（i18n 11123、file-size 7562、architecture 42、file-naming、command-docs 0 mismatches）全部通过；`cargo fmt --all` 已格式化。
- 本轮无截图（相切配合几何为 Rust 单元/集成测试级验证）。
