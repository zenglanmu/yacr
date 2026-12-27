# 机械设计域能力复刻第 150 轮 lane `symmetrypoint` 验证文档

范围：`MATE SYMMETRIC`（`MateKind::Symmetric`，3 个子元素 `[first, second, symmetry_plane]`）
在既有**两个平面面 + 一个对称平面面**与**两个线性参考（边/轴）+ 一个对称平面面**之外，
新增支持**两球心（`MateRef::Center` + `MateRef::Center`）+ 一个平面面对称面**：把**第二参考
所在组件**平移，使第二球心落到第一球心关于对称平面的镜像点（球面组件只平移、不旋转）。

本 lane 是并行子智能体（分支 `solidworks/r150-symmetrypoint`，工作树
`/home/zenglanmu/sources/rust/yacr-worktrees/r150-symmetrypoint`，基于 main `906dc91c4`，
含第 149 轮全部工作）。**未运行** `cargo test`/`cargo build`/`cargo check`/`cargo clippy`/
`npm`/截图/门禁脚本；仅对改动文件运行 `rustfmt --edition 2021` 并以 `git diff` 复核（退出码 0）。
以下所有构建/测试验证项均为 **NOT RUN**，运行结论全部 NOT VERIFIED；由主控验证。主仓库
`/home/zenglanmu/sources/rust/yacr` 未改。

## 1. 改动文件

| 文件 | 内容 |
|---|---|
| `crates/cad-app/src/assembly/mate_symmetric.rs`（337 → **427** 行） | 新增 `pub(crate) fn symmetric_point_delta(first_anchor, second_anchor, plane_anchor, plane_normal) -> Option<Transform3>`：`n = normalized(plane_normal)?`、`target = reflect_point(first_anchor, plane_anchor, n)`（`a − n·2·dot(a−p,n)`）、`Transform3::translation(target − second_anchor)`（纯平移无旋转；差 ≈ 0 时为 identity 平移，由求解器 no-op 判定跳过）；`symmetric_delta` 在 `flipped` 拒绝与线性分支之后新增 `(Center, Center, Face)` 模式分支 → 调 `symmetric_point_delta`；`(Edge/Axis, Edge/Axis, Face)` 线性路径与 `(Face, Face, Face)` 路径逐字不变；其它组合（Center+Edge/Axis、Center+Face 等）仍 `None`；模块/函数文档更新；模块单测新增 `two_spherical_centres_mirror_across_the_plane` 并在拒绝单测补 `Center+Edge/Face`、`Center+Center+Edge/Axis/Center/Face(flipped)` 断言 |
| `crates/cad-app/src/app_assembly.rs`（997 → **997** 行，零增长） | `kind == MateKind::Symmetric` 的子元素校验：`valid = matches!(third_ref, Some(MateRef::Face { .. })) && (face_face || line_pair || (first_center && second_center))` —— 合法即 `(Face,Face,Face)`、`(Edge/Axis, Edge/Axis, Face)` 或 `(Center, Center, Face)`；消息更新为 `assembly.mate.symmetric_reference: a symmetric mate needs two planar faces, two linear edge/axis references, or two spherical centre references, and one planar symmetry face`；其余 2 处 Symmetric 消息（whole body / exactly three references）同步加入 “or two spherical centre references” 措辞（前缀与既有断言子串保留）；`selected[2].0.id == selected[1].0.id`（对称平面不能属第二组件）保持；arity 3、`components = selected 全部`、`has_mate` 去重、值校验（Symmetric 带标量 → `assembly.mate.value`）保持；无新增行 |
| `crates/cad-domain/src/assembly.rs`（732 → **735** 行） | **仅注释**：`MateKind::Symmetric` 文档加入“两个球面 B-rep 面心（第二中心平移到第一中心的镜像点，不旋转组件）”与“mixed face/linear/centre 拒绝”；`MateRow.sub_elements` 注释同步；无字段/serde/schema/minor 变化 |
| `crates/cad-app/tests/assembly_symmetric_center.rs`（**新**，877 行，6 项测试） | Center–Center–Plane、斜平面、初始已在镜像、保存/重开、拒绝、标量/viewer（见 §5） |
| `crates/cad-app/tests/assembly_symmetric_mate.rs`（875 → 876 行） | **仅模块注释**：补“两球心关于对称平面由 `assembly_symmetric_center.rs` 覆盖”；测试与断言逐字未改 |
| `docs/validation-mechanical-ui-r150-symmetrypoint.md`（**新**） | 本文件 |

未改：`transform_is_noop.rs`（既有 `mate.kind == Symmetric && sub_elements.len() == 3` 路径把
解析后的 `first_ref/second_ref/plane_ref` 原样传给 `symmetric_delta`；球面面经
`resolve_mate_ref` 解析为 `Center`、平面面解析为 `Face`，无需改动——稳态第二中心 = 镜像第一
中心 → `target − second_anchor = 0` → `transform_is_noop` 跳过、无写入，新测试确认）；
`mate_flip.rs`（`Symmetric` 不在白名单 → `MATEFLIP` 以 `mateflip.unsupported_kind: symmetric`
拒绝，零写入，翻转标志保持 false）；`assembly_mate.rs`/`assembly_mate_tests.rs`；
`assembly_symmetric_linear.rs`/`assembly_sphere_concentric.rs`/`assembly_cone_concentric.rs`/
`assembly_mate_flip_more.rs`（旧拒绝组核对见 §6，均无需改）；依赖/`Cargo.lock`/patch；
命令名/命令表/语法/`CommandPayload`；前端 TS/TSX 与 i18n；`.ymodel` 行结构/`FORMAT_MINOR`；
hole/约束/BOM/loft/导出/状态/前端组件/其它命令；主仓库。

## 2. 公式（`symmetric_point_delta`）

对称平面：`MateRef::Face { anchor: p, normal: n }`，`n = normalized(n)?`。
对单位法向 `n`、平面上一点 `p` 的点反射：

- `reflect_point(a) = a − n * (2 * dot(a − p, n))`
  （实现沿用模块内既有 `reflect_point(point, origin, normal)`）。

`(Center, Center, Face)` 路径：

1. 取第一球心 `a1 = first.anchor`、第二球心 `a2 = second.anchor`、平面 `(p, n)`；
2. `n = normalized(n)?`（零向量 → `None`）；
3. `target = reflect_point(a1, p, n)`；
4. 返回 `Transform3::translation(target − a2)`（平移向量 `t = target − a2`，旋转部分为
   单位矩阵）→ 第二组件仅平移、不旋转；
5. 稳态：若 `a2 == target`（差 ≈ 0，`transform_is_noop` 判定 < 1e-9），delta 为 identity，
   求解器跳过写入、不产生事务/undo，`MATE SYMMETRIC` 仍记录/去重 mate 行。

`symmetric_delta(first, second, plane, flipped)` 的分发顺序：

- `flipped == true` → `None`（Symmetric 不可翻转，`MATEFLIP` 白名单不含它）；
- `line_reference(first).is_some() && line_reference(second).is_some()` →
  `symmetric_line_delta(first, second, plane)`（r146，逐字不变）；
- `(Center, Center, Face)` 模式 → `symmetric_point_delta(...)`；
- 否则走既有 `(Face, Face, Face)` 三解构（**逐字不变**）；
- 所有其它组合（Center+Edge、Center+Axis、Center+Face、Edge/Axis+Center、第三参非 Face 等）
  返回 `None`。

数值检查（新增测试使用）：

- z = 0（法向 +Z）过原点：`a1 = (0, 0, 6)` → 镜像 `target = (0, 0, −6)`；初始 `a2 = (3, 0, 10)`
  → 平移 `t = (−3, 0, −16)`；
- 斜平面 x + z = 0（法向 `(1, 0, 1)/√2`）：`a1 = (5, 0, 6)` →
  `dot = 11/√2`、`target = (5, 0, 6) − (1/√2, 0, 1/√2)·(22/√2) = (−6, 0, −5)`；
  初始 `a2 = (0, 0, 0)` → 平移 `t = (−6, 0, −5)`。

## 3. `apply_mate` 校验（`app_assembly.rs`）与合法组合

`kind == MateKind::Symmetric` 的 3 个已选子元素在 `sub_mode` 校验块内（现有变量
`first_ref/second_ref/third_ref`、`first_center/second_center`、`face_face`/`line_pair` 复用）：

- `valid = matches!(third_ref, Some(MateRef::Face { .. })) && (face_face || line_pair || (first_center && second_center))`；
- 合法：
  - `(Face, Face, Face)`（回归，既有）；
  - `(Edge/Axis, Edge/Axis, Face)` 任意线性混合（回归，r146）；
  - `(Center, Center, Face)`（本轮新增：前两参球面面心、第三参平面面对称面）；
- 拒绝（`assembly.mate.symmetric_reference: a symmetric mate needs two planar faces, two
  linear edge/axis references, or two spherical centre references, and one planar symmetry face`、
  零写入）：
  - Center 与线性混合：`(Center, Edge, Face)`、`(Center, Axis, Face)`、`(Edge, Center, Face)`、
    `(Axis, Center, Face)`；
  - Center 与面混合：`(Center, Face, Face)`、`(Face, Center, Face)`；
  - 两球心但第三参非 Face：`(Center, Center, Edge)`、`(Center, Center, Axis)`、第三参球心；
  - 第三参为唯一点/轴但前两参中心等任意其它组合；
  - whole-component / 解析失败 / 2 个 / 4 个引用；
- 对称平面归属：`selected[2].0.id == selected[1].0.id` → `the symmetry plane must not belong
  to the moved second component`（对 `(Center, Center, Face-on-second)` 同样生效，新测试覆盖）；
- arity 3、`components = selected 全部 3 个` 与 `sub_elements = selected 全部 key` 保持；
  `has_mate` 去重保持；第一/第二/平面注册与保存重开路径不变（`MateTable::validate` 只校验
  3 个 id / 3 个非空 key、对称面 owner ≠ 第二组件、无 value/flipped，**不**约束引用类型，
  无 schema/`FORMAT_MINOR` 变化）；
- 消息同步：旧测试只断言前缀 `assembly.mate.symmetric_reference` 与 `moved second component`
  （grep 确认，见 §6），新消息保留旧前缀与既有子串（`not a whole body`、`not whole components`、
  `exactly three references`、`moved second component`）。

## 4. 语义边界

| 情形 | 行为 |
|---|---|
| 两球心（Center，球面 B-rep 面 0 的 placement 映射中心）+ 平面面对称面 | 合法；第二组件仅平移 `t = reflect(a1) − a2`，无旋转；第一组件与对称平面组件不动 |
| 结果 | 第二球心 = 第一球心关于对称平面的镜像点；第二球半径/缩放/朝向不变 |
| 任意斜平面（x + z = 0） | 一般点反射 `a − n·2·dot(a−p,n)`；测试验证 `(5,0,6) → (−6,0,−5)` |
| 初始第二球心已在镜像点 | delta 为 identity 平移 → `transform_is_noop` → 无对象更新、无事务、无 undo；mate 行按既有逻辑记录/去重 |
| 稳态再解（重复 `MATE SYMMETRIC` 或保存重开） | 第二中心 = 镜像第一中心 → 零平移 → 无写入；行去重（`has_mate`） |
| `flipped = true` / `MATEFLIP` | `symmetric_delta` 返回 `None`；`MATEFLIP` 白名单不含 `Symmetric` → `mateflip.unsupported_kind: symmetric`，零写入，`flipped` 保持 false |
| 对称平面归属 | 不得属于第二组件（既有校验 + `MateTable::validate`）；Center+Center+Face-on-second 拒绝 |
| Center 与线性/面混合 | 仍拒（`assembly.mate.symmetric_reference`）；`assembly_mate_tests` 的 2 元素 `sub_delta(Symmetric, sphere, sphere)` 仍 `None`（不同 helper，不变） |
| 平面面路径 / 线性路径 | 完全保留（相同输入、相同公式、相同稳态行为）；旧测试回归 |
| 第一个中心在对称面上 | `reflect(a1) = a1`，第二球心平移到 `a1`（两中心重合于面上）；无额外特殊分支 |
| 保存/重开 | `tables/mates.json` 行仍 kind `symmetric`、components 3 个、sub_elements 3 个（三键均为 `brep:face:0/0`：球面心/球面心/平面面），无 value、未翻转行省略 `flipped`；`install_snapshot` 后重解到镜像点，再施加无写入 |
| 撤销 | 一次 `MATE SYMMETRIC` 应用（第二球平移）一条事务/一步 undo；undo 恢复第二组件 placement，session mate 行不在 undo 记录中（与既有 MATE/DELMATE 一致） |
| 无 schema/minor/命令/前端语法变化 | mates 行既有；`MATEFLIP`/`MATE` 命令与 `CommandPayload` 不变；TS/TSX 未改 |

## 5. 新测试 `crates/cad-app/tests/assembly_symmetric_center.rs`（877 行，6 项）

fixture（最小 B-rep + mesh；常量 `CENTER`/`PLANE`/`CYL` = `brep:face:0/0`，`EDGE` =
`mesh:edge-vertices:0:1`）：

- 100：球 A（face 0 球面心 = 首参中心；face 1 平面，供“对称平面属第二组件”拒绝）；
- 101：球 B（face 0 球面心；face 1 平面，同上）；
- 102：对称平面 z = 0（法向 +Z）；104：斜对称平面 x + z = 0（法向 (1,0,1)/√2）；
  105：平面面 z = 10（法向 +Z）；
- 103：圆柱轴（face 0 圆柱）沿 +X 过 (0,0,6)（线性 `Axis` 参考）；200：网格边 `0:1` 沿 +X
  从 (0,0,6) 到 (10,0,6)（`Edge` 参考）；
- 两个 helper `controller_with(first_center, second_center)` 生成 100/101 的中心。

测试：

1. `center_center_plane_mirrors_the_second_center_and_is_idempotent`：球 A (0,0,6)、球 B
   (3,0,10)，选 `[A, B, plane102]` → 行 kind/value=None/!flipped/components
   `[100,101,102]`/sub_elements；B 中心 = 镜像 A `(0,0,−6)`、中心距 12；A 与平面组件 placement
   不变；B placement 矩阵（朝向）与缩放不变，平移增量 `(−3,0,−16)`，半径不变；undo +1；
   重复 `MATE SYMMETRIC` → objects 空、行数 1、undo 不变；`MATEFLIP` → `mateflip.unsupported_kind:
   symmetric`、零写入、!flipped；`UNDO` 恢复 B 到 (3,0,10) 与 placement，undo 深度复原，
   session 行数仍 1。
2. `oblique_symmetry_plane_mirrors_spherical_centres`：球 A (5,0,6)、球 B (0,0,0)，对称平面
   104（x+z=0）→ 镜像计算 `((5,0,6) 关于 x+z=0) = (−6,0,−5)`；B 中心落在该点；A 与斜平面
   组件不动；B 仅平移（矩阵不变，平移增量 `(−6,0,−5)`）；undo +1；重复无写入。
3. `centres_already_mirrored_write_nothing`：初始 A (0,0,6)、B (0,0,−6) 已在镜像点 → `MATE
   SYMMETRIC` objects 空、无 undo、B placement 不变、行数 1；重复仍无写入且去重。
4. `symmetric_center_mate_survives_snapshot_reopen_and_re_solves`：应用后把 B 平移 (3,4,2)（中心
   `(3,4,−4)`）再 snapshot：rows[0] kind `symmetric`、components `[100,101,102]`、sub_elements
   `["brep:face:0/0","brep:face:0/0","brep:face:0/0"]`、无 value、无 flipped；`install_snapshot`
   重开 → 行字段保留（value None、!flipped、关键子元素）；重解后 B 中心回到 `(0,0,−6)`（= 镜像
   A）；重开后再次选同一组并 `MATE SYMMETRIC` → objects 空、undo 不变、行数 1。
5. `symmetric_center_refuses_mixed_and_non_face_references_without_writing`：11 组拒绝
   （Center+Axis+Face、Center+Edge+Face、Axis+Center+Face、Edge+Center+Face、
   Center+Face+Face、Face+Center+Face、Center+Center+Edge、Center+Center+Axis、2 引用、4 引用、
   第三参 whole component）均 `assembly.mate.symmetric_reference`；对称平面属第二组件
   `(100 center, 101 center, 101 face1)` → 消息含 `symmetric_reference` 与 `moved second
   component`；拒绝后 mate 行空、undo 不变、7 个 fixture body 的 placement 全部不变。
6. `symmetric_center_refuses_a_scalar_and_viewer_mode`：带 `value: Some(5.0)` → `assembly.mate.value`、
   零写入（B 不动）；切 Viewer 模式 → `PermissionDenied`、零写入。

模块内单元测试（`mate_symmetric.rs`）：`two_spherical_centres_mirror_across_the_plane`（z=0：
(3,0,10)→(0,0,−6)、纯平移、稳态 identity；斜平面 x+z=0：(0,0,0)→(−6,0,−5)）；拒绝单测补
`Center+Edge/Face`、`Center+Center+Edge/Axis/Center` 第三参非 Face、`Center+Center+Face` flipped
均为 `None`。

## 6. 旧拒绝组同步（grep 核对）

`grep -rn "symmetric_reference" crates/cad-app/tests crates/cad-app/src`（排除 `app_assembly.rs`）核对：

- `assembly_symmetric_linear.rs`：拒绝数组含 `(CENTER 203, EDGE 200, PLANE 102)`、
  `(EDGE 200, CENTER 203, PLANE 102)`（Center+线性+Face 混合）与 `(CYL 100, CYL 101, CENTER 203)`
  （第三参 Center）——均仍拒绝，**无** Center+Center+Face 旧拒绝项，断言未改。
- `assembly_symmetric_mate.rs`：`axis` 用例 `(Face 100, Axis 103, Face 102)`、`edge` 用例
  `(Face 100, Edge 101, Face 102)` 为混合 Face+线性+Face；`moved second component` 用例
  `(Face, Face-on-second)` 不变；均为**仍拒绝**组合。仅模块注释补一句指向新测试文件。
- `assembly_sphere_concentric.rs`（约 925–940 行）：选 `(sphere 100 face0 = Center, 100 face1 =
  Face, 101 face1 = Face)` = **Center+Face+Face**（不是 Center+Center+Face）→ 仍拒绝，断言未改。
- `assembly_cone_concentric.rs`（约 675–690 行）：选 `(cone 100 face0 = Axis, 100 face1 = Face,
  101 face1 = Face)` = **Axis+Face+Face** → 仍拒绝，断言未改。
- `assembly_mate_flip_more.rs`（约 834–880 行）：`MATEFLIP` 对 `Symmetric` 行仍
  `mateflip.unsupported_kind: symmetric`；未改，仍正确。
- `crates/cad-app/src/assembly/assembly_mate_tests.rs:879`：
  `sub_element_delta(MateKind::Symmetric, None, sphere, sphere, false).is_none()` 是 **2 元素**
  `sub_element_delta`（不是 3 元素 `symmetric_delta`），与本轮无关，仍为 `None`；未改。
- 未发现任何测试把 `(Center, Center, Face)` 作为 Symmetric 拒绝组合列出；无需移除/改计数。
- 旧断言未放宽：除 `assembly_symmetric_mate.rs` 模块注释外，既有测试文件一字未改。
- `transform_is_noop.rs` 的 Symmetric 3 子元素分支对 `Center` 已通用（球面面 → `Center`、
  平面面 → `Face`）；稳态零平移由 `transform_is_noop` 跳过，新测试第 1/2/3/4 项覆盖；无需编辑。

## 7. i18n / 文档边界

- 无 schema/`FORMAT_MINOR`/命令/命令表/`CommandPayload`/前端 TS/TSX 变化；mates 行结构不变
  （`tables/mates.json` 既有 3 个 components/sub_elements 与 kind；无新增字段）。
- i18n hint（如 `draw.kind.mateflip.hint` / 对称配合提示）**未改**：可选 hint 本轮跳过；
  不新增用户可见中文/英文字符串（新 Rust 诊断均为英文），无 `check-i18n.py` 影响。
- 第 149 轮及更早的 `docs/validation-mechanical-ui-r*.md` 与
  `docs/mechanical-command-target.md` 未改（由主控/后续汇总维护）。

## 8. 主控验证命令（全部 **NOT RUN**，NOT VERIFIED）

```bash
cd /home/zenglanmu/sources/rust/yacr-worktrees/r150-symmetrypoint
cargo test -p cad-app --test assembly_symmetric_center --locked
cargo test -p cad-app --test assembly_symmetric_linear --locked
cargo test -p cad-app --test assembly_symmetric_mate --locked
cargo test -p cad-app --test assembly_sphere_concentric --locked
cargo test -p cad-app --test assembly_cone_concentric --locked
cargo test -p cad-app --test assembly_mate_flip_more --locked
cargo test -p cad-app --lib assembly::mate_symmetric --locked
cargo test -p cad-app --lib assembly_mate_tests --locked
cargo test -p cad-domain --lib assembly --locked
cargo check -p cad-app --all-targets --locked
cargo clippy -p cad-app --all-targets --locked -- -D warnings
cargo fmt --all -- --check
python3 scripts/check-file-size.py
```

以上均 **NOT RUN**；本轮只执行了编辑文件后的 `rustfmt --edition 2021`（退出码 0）。文件行数
（`wc -l`）：`mate_symmetric.rs` 427、`app_assembly.rs` **997**（≤1000，零增长）、
`crates/cad-domain/src/assembly.rs` 735、`assembly_symmetric_center.rs` **877**（≤1000）、
`assembly_symmetric_mate.rs` 876。
