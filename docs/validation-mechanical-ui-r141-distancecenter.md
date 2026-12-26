# 机械设计域能力复刻第 141 轮 lane `distancecenter` 验证文档

范围：`MATE DISTANCE <value>` 支持**两球心（Center + Center）距离**——两个球面 B-rep 面的
世界中心 `anchor` 之间距离 = value；仅平移第二组件（沿当前两中心连线），无旋转；点–点距离
方向唯一，**没有另一侧**，所以 `MATEFLIP` 拒绝且零写入。公式与第 110 轮球–球 `MATE TANGENT`
的中心对分支同构（`separation = second_anchor − first_anchor`、`distance = |separation|`、
重合中心确定性 `+X`、`translation(direction * (target − distance))`），只是目标用 `value`
而不是半径和/差。第 140 轮平面面–球心、第 120 轮面–面、第 138 轮轴–轴、第 139 轮边–边
Distance 行为**逐字不变**；球心+轴/球心+边等混合组合仍拒绝。分支
`solidworks/r141-distancecenter`（工作树
`/home/zenglanmu/sources/rust/yacr-worktrees/r141-distancecenter`，基于 main `95120c329`，
含第 140 轮全部工作）。

本 lane 是并行子智能体：**未运行** `cargo test`/`cargo build`/`cargo check`/`cargo clippy`/
`npm`/截图/门禁脚本；仅对改动文件运行了 `rustfmt --edition 2021`（格式）。以下所有验证项
均为 **NOT RUN**，运行结论全部 NOT VERIFIED；由主控验证。

## 1. 改动文件

| 文件 | 内容 |
|---|---|
| `crates/cad-app/src/assembly/mate_distance.rs`（**新**，128 行） | 抽出的 Distance 子元素共享公式：`face_or_center_distance_delta`（分发）+ `face_center_distance_delta`（r140 平面面–球心两顺序，公式逐字搬移）+ `center_pair_distance_delta`（本轮两球心）；`assembly.rs` 注册 `mod mate_distance;` |
| `crates/cad-app/src/assembly/assembly_mate.rs`（**971** 行，原 999） | `sub_element_delta` 的 Distance 块把原 Face/Center 两顺序实现替换为对 `mate_distance::face_or_center_distance_delta` 的调用（返回 `Some` 即返回；`None` 继续落到轴/面/边公式，结果仍为 `None`）；球面参考的 `resolve_mate_ref` 注释补 `Distance`；`sub_element_delta` 文档补 `sphere-centre/sphere-centre`；其它 kind 分支逐字未变 |
| `crates/cad-app/src/app_assembly.rs`（**998** 行，原 997） | `apply_mate` 子元素校验：`face_center` 表达式追加 `\|\| (first_center && second_center)`（一行），`MateKind::Distance` 合法条件仍为 `(!face_face && !axis_pair && !edge_pair && !face_center) \|\| degenerate`；`degenerate` 预检仍只对 `axis_pair \|\| edge_pair`（中心对无需预检）；`assembly.mate.distance_reference` 消息更新为 “... a planar face reference and a spherical centre reference or two spherical centre references with a unique separation direction ...” |
| `crates/cad-app/src/assembly/mate_flip.rs`（130 行） | **仅注释**：`flipped_mate_delta` 文档与 2 子元素 Distance 分支注释补两球心无另一侧（`None`）；逻辑未改 |
| `crates/cad-app/src/assembly/transform_is_noop.rs`（421 行） | **仅注释**：one-shot 列表补 `sphere-centre/sphere-centre distance`，并说明球心对只取未翻转 delta（当前中心连线 / 重合 `+X`），稳态无写入；逻辑未改 |
| `crates/cad-app/src/assembly.rs`（44 行） | 仅新增 `mod mate_distance;` 注册 |
| `crates/cad-domain/src/assembly.rs`（705 行） | **仅注释**：`MateKind::Distance` 文档补两球心（沿当前中心连线平移第二中心至 value、仅平移无旋转、重合中心沿 `+X`、无另一侧故翻转拒绝）；`MateRow.sub_elements` 文档补球面可作两球心 distance；`flipped` 文档补两球心无另一侧；无字段/serde/schema/minor 变化 |
| `crates/cad-app/tests/assembly_distance_center.rs`（**新**，786 行） | 5 个集成测试（见 §6）；最小球面组件 fixture（`BrepSurface::Sphere`）、球心/放置/距离 helper、`MATE DISTANCE`/`MATEFLIP`/`UNDO`/保存重开 helper |
| `crates/cad-app/tests/assembly_distance_point.rs` | 同步拒绝组：删除 “sphere then sphere”/“sphere then sphere reversed” 两项，数组长度 8→6；函数改名 `distance_refuses_axis_center_edge_center_without_writing`；模块注释说明两球心现在是 center/center distance（指向新测试） |
| `crates/cad-app/tests/assembly_distance_axis.rs` | 同步拒绝组：删除 “sphere then sphere” 一项，数组长度 8→7；函数改名 `distance_refuses_face_axis_axis_center_and_degenerate_axes_without_writing`；模块注释去掉 sphere/sphere 拒绝字样 |
| `docs/validation-mechanical-ui-r141-distancecenter.md`（新） | 本文件 |

未改：依赖/`Cargo.lock`/patch；命令名/命令表/语法/`CommandPayload`；前端 TS/TSX 与 i18n
（`draw.kind.mateflip.hint` 未改，见 §9）；`assembly_mate_tests.rs`；`.ymodel` 行结构/
`FORMAT_MINOR`；hole/约束/BOM/loft/导出/状态/前端组件/其它命令；主仓库
`/home/zenglanmu/sources/rust/yacr` 未改。

## 2. 公式（`mate_distance.rs` 的 `center_pair_distance_delta`）

输入 `MateRef::Center { anchor, radius }` 的 `anchor`（placement-mapped 世界球心；**不使用
radius**）、`value: Option<f64>`、`flipped: bool`。

1. `flipped == true` → 立即返回 `None`（点–点距离无另一侧）。调用方：
   - 稳态求解 `solved_mate_entities` 对 2 子元素 Distance 既有 one-shot 逻辑强制
     `flipped = false`（见 §3）；
   - `MATEFLIP` 预校验 `flipped_mate_delta` 调用
     `sub_element_delta(Distance, Some(value), first, second, true)` → 返回 `None` →
     `flip_last_mate` 在切换 flag 前返回
     `mateflip.unsupported_reference: the last distance mate has no flipped solution`
     （`flipped_mate_delta` 的 `value > 0` 过滤也会让 0 距离在此前返回 `None`）。
2. `value = value.filter(|v| v.is_finite() && *v >= 0.0)?`。
3. `separation = second_anchor − first_anchor`；
   `distance = sqrt(separation.x² + separation.y² + separation.z²)`（`f64::hypot` 链）；
   非有限 → `None`。
4. `direction`：
   - `distance <= 1e-12` → `(1, 0, 0)`（重合中心确定性 `+X`，与球–球 `MATE TANGENT`
     `mate_tangent.rs` 相同）；
   - 否则 `separation / distance`（从第一中心指向第二中心的单位向量）。
5. `delta = Transform3::translation(direction * (value − distance))` —— **纯平移、无旋转**，
   移动第二组件（`first` 所在组件不动）。
6. 新第二中心 `c2' = c2 + direction * (value − distance)`；`|c2' − c1| = |value| = value`
   （value ≥ 0）。value 0 且 `distance` 0 → 零平移（identity）；已满足 `distance == value`
   → 零平移（幂等）。
7. 只匹配 `(Center, Center)`；其它组合返回 `None`，由 `apply_mate` 的
   `assembly.mate.distance_reference` 拒绝。

## 3. 稳态、幂等、零值、重合中心（`transform_is_noop.rs` / `mate_flip.rs`）

- `solved_mate_entities` 的 `one_shot` 已包含 `MateKind::Distance`（未改）：2 子元素
  Distance 稳态求解强制 `flipped = false`。球心对方向来自**当前**中心偏移，因此：
  - 已解到 `distance == value` → `shift = 0` → identity → `transform_is_noop`（1e-9）跳过 →
    无对象更新、无事务、无 undo、`objects` 空、mate 行不变；
  - 重合中心（`c1 == c2`）首次求解用 `+X`；解后方向就是 `+X`，后续求解保持，幂等；
  - 翻转被拒绝（无另一侧），不会产生反方向。
- `value = 0`：`distance` 0 → identity → 行仍由 `apply_mate` 记录（`assembly.mate.applied`），
  但 `updated` 空 → 无几何事务、无 undo、对象为空；`MATEFLIP` 拒绝且不改 flag。
- 保存重开：`retain_valid_mates` 只校验 2 个 `Body3d` 组件 + 可解析子元素键（不校验 kind
  对组合），球心对行保留；打开时 `solved_mate_entities` 在已保存距离上求值得到 identity，
  无写入。
- 状态标志：`flipped` 恒为 `false`（拒绝翻转）；`MateRow` 无新字段，`tables/mates.json`
  行结构不变。

## 4. apply 合法组合与消息（`app_assembly.rs`）

子元素 Distance 合法条件（未变结构）：
`face_face || axis_pair || edge_pair || face_center`，其中本轮
`face_center = (first_center && second is Face) || (second_center && first is Face) ||
(first_center && second_center)`；`degenerate` 只对 `axis_pair || edge_pair` 预检
（复用 `sub_element_delta`，中心对不进预检）。

- 合法：面–面、轴–轴、边–边、平面–球心（两顺序）、球心–球心（两顺序）。
- 仍拒绝（`assembly.mate.distance_reference`，零写入）：球心+轴、轴+球心、球心+边、边+球心、
  平面+轴、轴+平面等混合组合。
- 消息（英文，单行常量）：
  `assembly.mate.distance_reference: a distance mate needs two planar face references, two cylindrical/conical axis face references, two linear edge references, a planar face reference and a spherical centre reference or two spherical centre references with a unique separation direction when applied to sub-elements`
- 值校验（未改，先于子元素校验）：`assembly.mate.invalid_value: a distance mate needs a finite, non-negative value`。

## 5. schema / minor / 其它

- 无字段/serde/`.ymodel`/`FORMAT_MINOR`/命令/语法/前端变化；`AssemblyMateSpec`/
  `CommandPayload` 未改。
- `AssemblyMate`/`MateRow` 行结构不变，`tables/mates.json` 已有表（minor 37）。
- i18n：`draw.kind.mateflip.hint` 未改（可选跳过）。现有中文/英文提示为通用句 “distance
  mate moves the second component to the other side of the first at the same separation”；
  两球心无另一侧时 `MATEFLIP` 实际拒绝并返回稳定错误码，文案未逐类型列尽，本轮不动以免
  扩大 i18n 契约面；留待后续统一补。

## 6. 测试（`crates/cad-app/tests/assembly_distance_center.rs`）

全部使用 `HostController` + 两个球面组件（`BrepSurface::Sphere { center, radius }`，面键
`brep:face:0/0`），通过 `CommandPayload::Mate(AssemblyMateSpec { kind: Distance, value })`
发 `MATE DISTANCE <value>`，与现有 `assembly_distance_point.rs` 同一路径。

1. `two_sphere_centres_become_the_requested_distance_and_refuse_mateflip_and_undo`：
   球 A `(0,0,0)` r3、球 B `(0,0,8)` r2 → `MATE DISTANCE 5`：行 `Distance/Some(5)/flipped
   false/components [100,101]/子元素两键`，`assembly.mate.applied`；B 中心 → `(0,0,5)`，
   `|c2−c1| = 5`；A 放置不变；B 旋转矩阵不变、placement 平移 `(0,0,-3)`、scale 不变；undo
   深度 +1；重复求解 `objects` 空且行/undo 不变；`MATEFLIP` 报
   `mateflip.unsupported_reference: the last distance mate has no flipped solution`，flag 仍
   false、undo/放置不变；`UNDO` 恢复 B 到 `(0,0,8)` 而 session mate 行保留。
2. `a_centre_distance_along_an_arbitrary_direction_keeps_the_line`：球 B `(6,0,8)`（距 10）、
   `MATE DISTANCE 4` → B `(2.4,0,3.2)`（方向 `(0.6,0,0.8)` 保持）、偏移 `(-3.6,0,-4.8)`、
   仅平移无旋转、A 不动、稳态无操作。
3. `coincident_centres_separate_along_plus_x_and_zero_distance_is_a_no_op`：两球均在原点，
   `MATE DISTANCE 3` → B 沿 `+X` 到 `(3,0,0)`、A 不动、仅平移、稳态无操作；另起控制器
   两球重合 + `MATE DISTANCE 0` → 行记录（value 0）但 `objects` 空、无 undo、两球不变；
   `MATEFLIP` 同错误码、flag false、无写入。
4. `a_centre_distance_survives_reopen_and_is_a_no_op`：距离 5 后 `snapshot_document`：
   `tables/mates.json` 行 `kind=distance`、`value=5.0`、`flipped=false`、
   `sub_elements=["brep:face:0/0","brep:face:0/0"]`、`components=[100,101]`；新控制器
   `install_snapshot` 后行保留、两中心保持、距 5；重新选择并 `MATE DISTANCE 5` 为无操作。
5. `distance_refuses_axis_center_edge_center_and_bad_values_without_writing`：球心+轴/轴+球心/
   球心+边/边+球心（用球体面与圆柱面/其网格边）→ `assembly.mate.distance_reference` 且消息
   含 “two spherical centre references”、无 mate 行、无 undo、两组件放置不变；球心对配
   `None`/`-5`/`NaN`/`∞` → `assembly.mate.invalid_value`、零写入。

既有测试同步（不放宽断言）：

- `assembly_distance_point.rs`：拒绝组原 8 项含 “sphere then sphere”/反向两项（Center+Center
  在 r140 阶段被拒）；本轮两球心合法，**删除 2 项**（数组 8→6），函数改名
  `distance_refuses_axis_center_edge_center_without_writing`，模块注释同步；其余断言
  （含零距离、翻转、保存重开）未改。
- `assembly_distance_axis.rs`：拒绝组原 8 项含 “sphere then sphere” 一项（109/110 两球）；
  **删除 1 项**（数组 8→7），函数改名
  `distance_refuses_face_axis_axis_center_and_degenerate_axes_without_writing`，模块注释
  同步；其余断言未改。
- grep `distance_reference` 确认 `assembly_distance_face.rs`/`assembly_distance_edge.rs` 只在
  其拒绝组中以子串形式断言错误码，无 center+center 项、未改；
  `assembly_mate_flip_more.rs` 的不可解析引用对 Distance 仍走 `None`（两个面键不可解析，不
  涉及球心）；`assembly_tangent_sphere_pair.rs` 等球–球 Tangent 测试未改。
- `assembly_mate_tests.rs` 未改（Concentric 球心对测试仍在；Distance 球心对由集成测试覆盖）。

## 7. 边界

- 只做两球心（Center + Center）Distance：两球面中心距 = value；仅平移第二组件沿当前中心
  连线；方向唯一、无翻转侧。
- 球心+轴、球心+边等混合仍按 `assembly.mate.distance_reference` 拒绝；Face–Face/
  Axis–Axis/Edge–Edge/平面面–球心（r140）与其它 kind 不变。
- 重合中心确定性 `+X`；value 0 幂等；`MATEFLIP` 对球心对始终拒绝且零写入（含 value 0）。
- 不使用半径：球大小不影响 Distance 的目标距离（与 Tangent 用半径和/差不同）。
- 静态 fixture（无 GPU/DOM/前端）；仅合成测试覆盖。

## 8. 主控验证命令（全部 NOT RUN）

```bash
cargo test -p cad-app --test assembly_distance_center --locked
cargo test -p cad-app --test assembly_distance_point --locked
cargo test -p cad-app --test assembly_distance_axis --locked
cargo test -p cad-app --test assembly_distance_edge --locked
cargo test -p cad-app --test assembly_distance_face --locked
cargo test -p cad-app --test assembly_tangent_sphere_pair --locked
cargo test -p cad-app --lib assembly_mate_tests --locked
cargo test -p cad-app assembly --locked
cargo fmt --all -- --check
python3 scripts/check-file-size.py
```

以上全部 **NOT RUN**（本 lane 只编辑源码/测试/文档 + `rustfmt --edition 2021` 格式化），
运行结论 NOT VERIFIED。

## 9. i18n 说明

`crates/cad-ui-core/i18n/{zh-CN,en}.json` 的 `draw.kind.mateflip.hint` 未改：现有提示已
笼统说明 distance 翻转会移到另一侧，未逐类型列尽；球心对无另一侧时实际按稳定错误码
`mateflip.unsupported_reference` 拒绝。为避免扩大 i18n 契约面本轮跳过，后续可统一补一句
“两球心无另一侧”。
