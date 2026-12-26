# 机械设计域能力复刻第 146 轮 lane `symmetrylinear` 验证文档

范围：`MATE SYMMETRIC`（`MateKind::Symmetric`，3 个子元素 `[first, second, symmetry_plane]`）
在既有**两个平面面 + 一个对称平面面**之外，新增支持**两个线性参考（网格边 `MateRef::Edge` /
圆柱或圆锥面轴 `MateRef::Axis`，任意组合）关于一个平面面对称**：把**第二参考所在组件**
旋转并平移，使第二线性参考落到第一线性参考关于对称平面镜像出的直线上（方向 ±平行、
锚点在线上）；沿直线的位置自由。对称平面必须是 `MateRef::Face`，`flipped = true` 仍返回
`None`（`MATEFLIP` 拒绝 `Symmetric`，`mateflip.unsupported_kind`）；`Center` 不参与。

本 lane 是并行子智能体（分支 `solidworks/r146-symmetrylinear`，工作树
`/home/zenglanmu/sources/rust/yacr-worktrees/r146-symmetrylinear`，基于 main `279f83377`，
含第 145 轮全部工作）。**未运行** `cargo test`/`cargo build`/`cargo check`/`cargo clippy`/
`npm`/截图/门禁脚本；仅对改动文件运行 `rustfmt --edition 2021` 格式化并以
`rustfmt --edition 2021 --check` 复核（退出码 0）。以下所有构建/测试验证项均为 **NOT RUN**，
运行结论全部 NOT VERIFIED；由主控验证。主仓库 `/home/zenglanmu/sources/rust/yacr` 未改。

## 1. 改动文件

| 文件 | 内容 |
|---|---|
| `crates/cad-app/src/assembly/mate_symmetric.rs`（224 → **337** 行） | 新增 `line_reference(MateRef) -> Option<(Point3, Point3)>`（取 Edge/Axis 的 anchor+direction）；新增 `pub(crate) fn symmetric_line_delta(first, second, plane) -> Option<Transform3>`（两线性参考关于平面面的镜像 delta，见 §2）；`symmetric_delta` 在 `flipped` 拒绝后：两参均为 Edge/Axis 时转 `symmetric_line_delta`，否则落到既有 (Face,Face,Face) 解构（**逐字不变**）；模块/函数文档更新；新增单元测试 `two_linear_references_mirror_across_the_plane`（模块内 `tests`） |
| `crates/cad-app/src/app_assembly.rs`（1000 → **1000** 行，零增长） | `kind == MateKind::Symmetric` 的子元素校验改为：`line_pair = (first_axis || first_edge) && (second_axis || second_edge)`；`valid = matches!(third_ref, Some(MateRef::Face { .. })) && (face_face || line_pair)` —— 合法即 `(Face,Face,Face)` 或 `(Edge/Axis, Edge/Axis, Face)`；消息更新为 `assembly.mate.symmetric_reference: a symmetric mate needs two planar faces, or two linear edge/axis references, and one planar symmetry face`；其余 3 处 Symmetric 相关消息改为“sub-element references … two planar faces or two linear edge/axis references”措辞（前缀与既有断言子串不变）；为保持行数，把 `let key` 的 match 改为 `reference.sub_element.as_ref().map(...)`（rustfmt 后 4 行）抵消新增 1 行；`selected[2].0.id == selected[1].0.id`（对称平面不能属于第二组件）保持不变；arity 3、`components = selected 全部`、`has_mate` 去重、既有校验流程不变 |
| `crates/cad-domain/src/assembly.rs`（718 → **723** 行） | **仅注释**：`MateKind::Symmetric` 文档改为“两个平面面或两个线性引用（边/圆柱或圆锥轴任意组合）+ 一个平面面对称面”；`MateRow.sub_elements` 注释同步；无字段/serde/schema/minor 变化 |
| `crates/cad-app/tests/assembly_symmetric_linear.rs`（**新**，994 行） | 6 个集成测试 + 最小 fixture/helper（见 §5） |
| `crates/cad-app/tests/assembly_symmetric_mate.rs`（873 → **875** 行） | **仅模块注释**：把“refuses … non-planar (cylindrical axis/edge) references”改为“mixed face/linear … references”，并指向新测试文件；测试与断言逐字未改 |
| `docs/validation-mechanical-ui-r146-symmetrylinear.md`（**新**） | 本文件 |

未改：`transform_is_noop.rs`（既有 `mate.kind == Symmetric && sub_elements.len() == 3` 路径
把解析后的 `first_ref/second_ref/plane_ref` 原样传给 `symmetric_delta`；Edge/Axis 的
`mesh:edge-vertices:*`/`brep:face:*` 键经 `resolve_mate_ref` 分别解析成 `Edge`/`Axis`/`Face`，
无需改动——稳态镜像后第二直线与镜像第一直线共线，下一轮 delta 为 identity，`transform_is_noop`
跳过、无写入，新测试确认）；`mate_flip.rs`（`flippable` 白名单仍不含 `Symmetric`，注释与逻辑
不变）；`assembly_mate.rs`（无需分发/常量改动）；`assembly_mate_tests.rs`；其它旧
assembly 测试逐字未改（`assembly_symmetric_mate.rs` 仅模块注释同步，拒绝组无“两线性 + 平面”旧用例，见 §6）；依赖/
`Cargo.lock`/patch；命令名/命令表/语法/`CommandPayload`；前端 TS/TSX 与 i18n；`.ymodel`
行结构/`FORMAT_MINOR`；hole/约束/BOM/loft/导出/状态/前端组件/其它命令；主仓库。

## 2. 公式（`symmetric_delta` / `symmetric_line_delta`）

对称平面：`MateRef::Face { anchor: p, normal: n }`，`n = normalized(n)?`。
对单位法向 `n`、平面上一点 `p` 的反射：

- 方向：`reflect_dir(d) = d − n * (2 * dot(d, n))`（对单位 `d` 保持单位长度；实现里先
  `normalized(d)?`，反射后再 `normalized` 一次防舍入）；
- 点：`reflect_point(a) = a − n * (2 * dot(a − p, n))`。

`line_reference(MateRef)` 对 `Edge { anchor, direction }` 与
`Axis { anchor, direction, .. }` 取 `(anchor, direction)`；`Face`/`Center` 返回 `None`。

`symmetric_line_delta(first, second, plane)`：

1. `let (a1, d1) = line_reference(first)?; let (a2, d2) = line_reference(second)?;`；
2. `plane` 必须是 `MateRef::Face { anchor: p, normal: n }`，否则 `None`；
3. `n = normalized(n)?; d1 = normalized(d1)?; d2 = normalized(d2)?;`；
4. 镜像第一直线：`a1' = reflect_point(a1, p, n)`、`d1' = normalized(reflect_dir(d1, n))?`；
5. 最近方向对齐：`target = if dot(d2, d1') >= 0.0 { d1' } else { -d1' }`（线性参考方向
   无向，取当前方向最近的一侧；稳态幂等）；
6. `rotation = rotation_between(d2, target)?`（d2 与 target 同向时 `rotation_between` 返回
   identity；反向时 180° 确定性回退）；
7. `rotated = rotated_about(a2, &rotation)`（`T(a2) * R * T(−a2)`，绕第二锚点，锚点不动）；
8. 平移把旋转后的第二锚点放到镜像直线上：`v = a2 − a1'`、
   `along = dot(v, d1') * d1'`、`perp = v − along`、`t = −perp`；
   `translation = T(t)`；
9. 返回 `translation.matrix_mul(&rotated)`（先旋转后平移，与既有 `(Face,Face,Face)` 路径
   一致）。

结果：`d2' = target` 与 `d1'` 共线（±一致）；`a2' = a2 + t` 在过 `a1'` 沿 `d1'` 的直线上
（`a2' − a1' = along` 与 `d1'` 平行）；沿直线位置自由（`along` 分量不约束）。稳态再解：
`dot(d2', d1') >= 0` 时 `target = d1'`、`dot(d2', d1') < 0` 时 `target = −d1' = d2'`，
`rotation = identity`；`v` 平行 `d1'` → `perp = 0` → `t = 0` → delta identity。

`symmetric_delta(first, second, plane, flipped)`：

- `flipped == true` → `None`（Symmetric 不可翻转，`MATEFLIP` 白名单不含它）；
- `line_reference(first).is_some() && line_reference(second).is_some()` →
  `symmetric_line_delta(first, second, plane)`（plane 非 Face 时返回 `None`）；
- 否则走既有 `(Face, Face, Face)` 三解构：`anchor' = reflect_point(first.anchor, …)`、
  `normal' = normalize(reflect_dir(first.normal, …))`、
  `rotation_between(second.normal, normal')`、`rotated_about(second.anchor, …)`、
  `T(anchor' − second.anchor) * rotated`（**逐字未改**）；
- 所有其它组合（Face+Edge、Edge+Face、Center 参与、非 Face 对称面等）返回 `None`。

## 3. `apply_mate` 校验（`app_assembly.rs`）与合法组合

`kind == MateKind::Symmetric` 的 3 个已选子元素在 `sub_mode` 校验块内（现有变量
`first_ref/second_ref/third_ref`、`first_axis/second_axis/first_edge/second_edge`、
`face_face` 复用）：

- `line_pair = (first_axis || first_edge) && (second_axis || second_edge)`；
- `valid = matches!(third_ref, Some(MateRef::Face { .. })) && (face_face || line_pair)`；
- 合法：
  - `(Face, Face, Face)`（回归，既有）；
  - `(Edge, Edge, Face)`、`(Axis, Axis, Face)`、`(Edge, Axis, Face)`、`(Axis, Edge, Face)`；
- 拒绝（`assembly.mate.symmetric_reference: a symmetric mate needs two planar faces, or two
  linear edge/axis references, and one planar symmetry face`、零写入）：
  - 混合面/线性：`(Face, Edge, Face)`、`(Edge, Face, Face)`、`(Face, Axis, Face)`、
    `(Axis, Face, Face)`；
  - 第三参非 Face：Edge/Axis 作为对称面、`Center` 作为对称面；
  - `Center` 作为第一或第二参；
  - 任意 `None`（解析失败）或 whole-component；
  - 其它 3 处 Symmetric 消息（arity 3、`selected.iter().any(key.is_none())`、whole-body
    在循环内）与既有相同顺序与触发条件，仅措辞补充线性引用（`assembly.mate.symmetric_reference`
    前缀与既有子串 `not a whole body`/`not whole components`/`exactly three references` 保留）。
- `selected[2].0.id == selected[1].0.id`（`the symmetry plane must not belong to the moved
  second component`）保持；arity 3 保持；`components = selected 全部 3 个` 与
  `sub_elements = selected 全部 key` 保持；`has_mate` 去重保持；第一/第二/平面注册与保存
  重开路径不变（`MateTable::validate` 只校验 3 个 id/3 个非空 key、对称面 owner ≠ 第二组件、
  无 value/flipped，**不**约束引用类型，无 schema/minor 变化）。
- 消息同步：旧测试只断言前缀 `assembly.mate.symmetric_reference` 与
  `moved second component`（grep 确认），当前改动不破坏；新消息保留旧前缀。

## 4. 语义边界

| 情形 | 行为 |
|---|---|
| 两个线性参考（Edge/Edge、Axis/Axis、Edge/Axis、Axis/Edge）+ Face 对称面 | 合法；第二参考组件绕自身锚点旋转到镜像第一方向最近一侧，再垂直于镜像直线平移使锚点落线；第一组件与对称平面组件不动 |
| 方向已同向/反向 | `rotation_between` 返回 identity（同向）或 180° 回退（反向）；`target` 取与当前 `d2` 点积 ≥ 0 的一侧 |
| 稳态再解（`MATE SYMMETRIC` 重复，或保存重开） | 第二方向 ±`d1'` → `rotation` identity；锚点在线上 → `perp = 0` → translation identity；`transform_is_noop` 跳过 → 无对象更新/无事务/无 undo；行去重（`has_mate`） |
| 沿镜像直线的位置 | 自由（`along` 分量不约束）；两次求解之间沿方向滑动不被拉回 |
| 关于任意倾斜平面（非轴向法向） | 点/方向均按一般反射公式镜像；测试用 `x + z = 0` 平面验证 Axis–Axis 与 Edge–Edge |
| `flipped = true` / `MATEFLIP` | `symmetric_delta` 返回 `None`；`flip_last_mate` 的白名单不含 `Symmetric` → `mateflip.unsupported_kind: symmetric`，零写入，`flipped` 保持 false |
| 第一/第二组件与对称平面归属 | 对称平面不得属于第二组件（既有校验 + `MateTable::validate`）；可在第一或第三组件上；无“第一≠第二”之外的改动 |
| Center（球面心） | 不参与 Symmetric：作为第一/第二/第三参均按 `assembly.mate.symmetric_reference` 拒绝 |
| 与既有 Face–Face–Face 路径 | 完全保留（相同输入、相同公式、相同稳态行为）；新测试未覆盖面路径（由旧 `assembly_symmetric_mate.rs` 回归） |
| 圆锥轴 | `resolve_mate_ref` 对 Cone 产出 `Axis { radius: None, .. }`，仅用 anchor/direction，与 Edge/圆柱轴同路径可作第一或第二参考 |
| 保存/重开 | `tables/mates.json` 行仍 kind `symmetric`、components 3 个、sub_elements 3 个（如 `mesh:edge-vertices:0:1`、`brep:face:0/0`），无 value/flipped；`install_snapshot` 后重解到镜像直线，再施加无写入 |
| 撤销 | 一次 `MATE SYMMETRIC` 应用（第二组件移动）一条事务/一步 undo；稳态与拒绝无 undo 变化 |
| 无 schema/minor/命令/前端语法变化 | mates 行既有；`MATEFLIP`/`MATE` 命令与 `CommandPayload` 不变 |

## 5. 新测试 `crates/cad-app/tests/assembly_symmetric_linear.rs`（994 行，6 项）

fixture（最小 B-rep + mesh；键 `CYL`/`PLANE`/`CENTER` = `brep:face:0/0`，`EDGE` =
`mesh:edge-vertices:0:1`）：

- 100：圆柱轴（face 0）沿 +X 过 (0,0,6)；101：圆柱轴沿 +X 过 (3,0,10)；
  103：圆柱轴沿 +Y 过 (3,0,10)（需旋转）；
- 102：对称平面 z = 0（法向 +Z）；104：斜对称平面 x + z = 0（法向 (1,0,1)/√2）；
- 105：平面面 z = 10（法向 +Z）；106：平面面 z = −2（法向 +Z）（混合拒绝用）；
- 200：网格边 `0:1` 沿 +X 过 (0,0,6)（锚点 (5,0,6)）；201：网格边 `0:1` 沿 −Y 过
  (3,0,10)（锚点 (3,5,10)，需旋转）；202：网格边 `0:1` 沿 +X 过 (0,0,10)（锚点 (3,0,10)）；
- 203：球心在原点（`Center` 参考）。

1. `axis_axis_symmetric_mirrors_the_second_axis_and_is_idempotent`：Axis–Axis–Plane（100,
   101, 102）→ 行 kind/value/!flipped/components/sub_elements；第二轴方向 +X、锚点
   (3,0,−6) 在镜像直线 y=0,z=−6 上；第一轴组件与平面组件不动；undo +1；
   再以倾斜第二轴 103（+Y）做第二行（100,103,102）→ 仅第二组件更新（objects 1），方向旋到
   +X、锚点 (3,0,−6)、第一行组件 101 不动、undo +2；重复 `MATE SYMMETRIC` → 无对象、行数 2、
   undo 不变；`MATEFLIP` → `mateflip.unsupported_kind: symmetric`、行/flipped/几何不变。
2. `edge_edge_symmetric_rotates_and_translates_the_second_edge`：Edge–Edge–Plane（200, 201,
   102，第二边沿 −Y 需旋转）→ 行检查；第二边旋转+平移到沿 +X、锚点 (3,0,−6) 在镜像直线
   y=0,z=−6 上（与第一边镜像共线）；第一边组件/平面组件不变；undo +1；重复无写入；`MATEFLIP`
   拒绝且几何不变。
3. `edge_axis_and_axis_edge_symmetric_pairs_both_work`：Edge–Axis（200,101,102）成功，第二轴
   与第一边镜像线共线、方向 +X；随后 Axis–Edge（100,201,102，倾斜边）成功，仅第二边组件移动
   （objects 1），第二边旋转+平移到沿 +X、锚点 (3,0,−6)；第一对组件 101 不动；undo +2；
   重复无写入、行数 2。
4. `oblique_symmetry_plane_mirrors_linear_references`：斜平面 104（x+z=0）上 Axis–Axis
   （100,101,104）：第二轴与 `mirror_line` 计算的镜像直线共线、方向 Z（±）；Edge–Edge
   （200,202,104）：第二边与镜像线共线，镜像锚点 `(5−11/√2, 0, 6−11/√2)`、镜像方向 (0,0,−1)；
   重复无写入、第二边保持。
5. `symmetric_linear_refuses_mixed_and_non_face_references_without_writing`：12 组拒绝用例
   （混合 Face+Edge/Face+Axis/Edge+Face/Axis+Face；第三参 Edge/Axis/Center；Center 作第一/
   第二/第三参；2 个与 4 个引用；whole component；3 个 whole body）均
   `assembly.mate.symmetric_reference`；第二组件拥有对称平面（200,101,101-face1）→ 消息含
   `moved second component`；全部拒绝后 mate 行空、undo 不变、fixture body 的线/面（axis/
   edge/plane）不变。
6. `symmetric_linear_mate_survives_snapshot_reopen_and_re_solves`：Edge–Edge–Plane（200,201,102）
   应用后把第二边平移 (3,4,2)（锚点 (6,4,−4)），snapshot rows 检查 kind/components/
   sub_elements（`["mesh:edge-vertices:0:1","mesh:edge-vertices:0:1","brep:face:0/0"]`）、
   无 value/flipped；`install_snapshot` 重开 → 行/字段保留、第二边重解到镜像直线（锚点
   (6,0,−6)，沿直线位置自由）；重开后再次选择并 `MATE SYMMETRIC` 无对象、undo 不变、行数 1。

模块内单元测试（`mate_symmetric.rs`）：`two_linear_references_mirror_across_the_plane` —
Axis–Axis 关于 z=0 镜像：第二轴锚点 (3,0,−6)、方向 +X；稳态 identity；反向 settled 方向
也 identity。

## 6. 旧拒绝组同步（grep 核对）

- `grep -rn "symmetric_reference" crates/cad-app/tests crates/cad-app/src`（排除
  `app_assembly.rs`）核对：
  - `assembly_symmetric_mate.rs`：`axis` 用例是 `(Face 100, Axis 103, Face 102)`、
    `edge` 用例是 `(Face 100, Edge 101, Face 102)` —— 均为**混合面/线性**，新规则仍拒绝；
    `moved second component` 用例不变；two/whole_body/whole components/mix 均为计数或
    whole-component 拒绝，不受影响。**无**“两线性 + 平面”旧拒绝用例需要移出或改计数。
  - `assembly_sphere_concentric.rs`（sphere face 0 → Center + Face + Face）与
    `assembly_cone_concentric.rs`（cone face 0 → Axis + Face + Face）仍为混合/面路径，
    仍拒绝；未改其断言。
  - `assembly_symmetric_mate.rs` 的 `symmetric_refuses_other_reference_shapes_by_name`
    未改（其 axis/edge 用例仍是 Face+线性+Face）。
- 旧断言未放宽：除 `assembly_symmetric_mate.rs` 的模块注释外，既有测试文件一字未改。
- `transform_is_noop.rs` 的 Symmetric 3 子元素分支对 Edge/Axis 已通用（`resolve_mate_ref`
  键前缀 `mesh:edge-*` → `Edge`、圆柱/圆锥面 → `Axis`、平面面 → `Face`）；稳态 identity
  由新测试第 1/2/3/4/6 项覆盖；无需编辑。
- `mate_flip.rs` 白名单无 `Symmetric`：新旧线性对称行同样以 `mateflip.unsupported_kind:
  symmetric` 拒绝（新测试第 1/2 项覆盖，零写入）。

## 7. i18n / 文档边界

- 无 schema/`FORMAT_MINOR`/命令/命令表/`CommandPayload`/前端 TS/TSX 变化；mates 行结构不变
  （`tables/mates.json` 已有 3 个 components/sub_elements 与 kind；无新增字段）。
- i18n hint（如 `draw.kind.mateflip.hint` / 对称配合提示）**未改**：可选 hint 本轮跳过；
  不新增用户可见中文/英文字符串（新 Rust 诊断均为英文），无 `check-i18n.py` 影响。
- 第 145 轮及更早的 `docs/validation-mechanical-ui-r*.md` 与
  `docs/mechanical-command-target.md` 未改（由主控/后续汇总维护）。

## 8. 主控验证命令（全部 **NOT RUN**，NOT VERIFIED）

```bash
cd /home/zenglanmu/sources/rust/yacr-worktrees/r146-symmetrylinear
cargo test -p cad-app --test assembly_symmetric_linear --locked
cargo test -p cad-app --test assembly_symmetric_mate --locked
cargo test -p cad-app --test assembly_sphere_concentric --locked
cargo test -p cad-app --test assembly_cone_concentric --locked
cargo test -p cad-app --test assembly_distance_axis --locked
cargo test -p cad-app --test assembly_distance_edge --locked
cargo test -p cad-app --test assembly_distance_face --locked
cargo test -p cad-app --test assembly_face_mate --locked
cargo test -p cad-app --test assembly_roundtrip --locked
cargo test -p cad-app --test assembly_distance_axis_edge --locked
cargo test -p cad-app --lib assembly_mate_tests --locked
cargo test -p cad-app --lib assembly::mate_symmetric --locked
cargo test -p cad-domain --lib assembly --locked
cargo check -p cad-app --all-targets --locked
cargo clippy -p cad-app --all-targets --locked -- -D warnings
cargo fmt --all -- --check
python3 scripts/check-file-size.py
```

以上均 **NOT RUN**；本轮只执行了编辑文件后的 `rustfmt --edition 2021` 与
`rustfmt --edition 2021 --check`（退出码 0）。文件行数（`wc -l`）：
`mate_symmetric.rs` 337、`app_assembly.rs` **1000**（≤1000，零增长）、
`crates/cad-domain/src/assembly.rs` 723、`assembly_symmetric_linear.rs` **994**（≤1000）。
