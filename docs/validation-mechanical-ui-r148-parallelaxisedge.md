# 机械设计域能力复刻第 148 轮 lane `parallelaxisedge` 验证文档

范围：`MATE PARALLEL`（`MateKind::Parallel`，2 个子元素）在既有**面–面**、**边–边**、
**轴–轴**之外，新增支持任意两个线性参考的平行：**轴–边**、**边–轴**（`MateRef::Axis`
与线性网格边 `MateRef::Edge` 任意顺序混合；圆柱轴 `radius: Some` 与圆锥轴
`radius: None` 均可）。第二参考所在组件绕**第二参考锚点**旋转，使第二方向对齐第一方向
（`MATEFLIP` 取反），仅旋转、无平移、位置自由；第一组件不动；一次事务/一步撤销；
稳态（含 flipped）无写入；保存/重开保留 flipped 行。平面 + 轴、平面 + 边、球心相关组合
仍按 `assembly.mate.parallel_reference` 拒绝且零写入。无 schema/minor/命令/前端语法变化。

本 lane 是并行子智能体（分支 `solidworks/r148-parallelaxisedge`，工作树
`/home/zenglanmu/sources/rust/yacr-worktrees/r148-parallelaxisedge`，基于 main
`99f8e1103`，含第 147 轮全部工作）。**未运行** `cargo test`/`cargo build`/`cargo check`/
`cargo clippy`/`npm`/任何截图命令/门禁脚本；仅对改动文件运行
`rustfmt --edition 2021` 与 `rustfmt --edition 2021 --check`（退出码 0）。以下所有构建/
测试验证项均为 **NOT RUN**，运行结论全部 **NOT VERIFIED**；由主控验证。主仓库
`/home/zenglanmu/sources/rust/yacr` 未改。

## 1. 改动文件

| 文件 | 行数 | 内容 |
|---|---|---|
| `crates/cad-app/src/assembly/mate_line.rs` | 52 → **78** | 新增 `pub(crate) fn line_parallel_delta(first_direction, second_anchor, second_direction, flipped) -> Option<Transform3>`：与 r122 `(Axis,Axis)` Parallel 逐字同一几何（normalized、`target = ±d1`、`rotation_between(d2, target)`、`rotated_about(second_anchor)`）；仅旋转无平移；方向对齐第二参考锚点不动 |
| `crates/cad-app/src/assembly/assembly_mate.rs` | 1000 → **1000**（零增长） | 新增私有 `fn linear_reference(MateRef) -> Option<(Point3, Point3)>`（Axis/Edge 取 `(anchor, direction)`，其它 `None`）；Axis 块内 `Coincident` 分支的局部闭包复用该 helper（逐字等价）；Axis 块内 `(Axis,Axis)` 解构**前**新增 `kind == Parallel` 分支，取两线性参考调 `line_parallel_delta`，覆盖 Axis–Axis/Axis–Edge/Edge–Axis；原 `(Axis,Axis)` 内联 Parallel 分支删除（由同一 helper 接管，行为不变）；注释同步；其它 kind/组合不变（Distance/Coincident/Perpendicular/Angle/Concentric 轴对、Center 特例、Edge–Edge/Face–Face/Face–Edge normal 路径逐字未改） |
| `crates/cad-app/src/assembly/mate_parallel.rs` | 25 → **30** | `require_parallel_pair`：合法 = `(Face,Face)` 或任意两个线性参考（`Edge/Edge`、`Axis/Axis`、`Axis/Edge`、`Edge/Axis`，`Axis` 含圆柱/圆锥）；其它（Center、Face+Axis、Face+Edge 等）仍拒绝。消息更新为 `assembly.mate.parallel_reference: a parallel mate needs two planar face references, two linear edge references, or two cylindrical/conical axis or linear edge references`（保留 "two planar face references"） |
| `crates/cad-app/src/assembly.rs` | 45（仅注释） | 模块文档：平行子元素包含两个线性参考（轴或边），仅绕第二参考锚点旋转 |
| `crates/cad-app/src/assembly/mate_flip.rs` | 142（仅注释） | 稳态方向配合（不在一次性表内）补充 face/face 或线性 `PARALLEL`（axis/axis、axis/edge、edge/axis）随 `flipped` flag 作为纯函数旋转/反向；逻辑未改 |
| `crates/cad-app/src/assembly/transform_is_noop.rs` | 431（仅注释） | solver 注释把 parallel 目标说明更新为 parallel linear pair (axis/axis, axis/edge, edge/axis)；whole-component 注释同步；逻辑未改 |
| `crates/cad-domain/src/assembly.rs` | 730 → **731**（仅注释） | `MateKind::Parallel` 文档补充：任意两个线性参考（两边/两轴/轴+边任意顺序）变平行，绕第二参考锚点仅旋转，位置自由 |
| `crates/cad-app/src/assembly/assembly_mate_tests.rs` | 878 → **880** | 单测改名 `concentric_axis_mate_rejects_planar_and_face_mixed_references`；新增 `Parallel(Axis,Edge)` 与 `Parallel(Edge,Axis) flipped` 为 `Some`；`Parallel(Axis,Face)` 仍 `None` |
| `crates/cad-app/tests/assembly_parallel_axis.rs` | 998 → **997** | 旧拒绝组同步：移除 `[(100 axis face0), (101 mesh edge)]` 一条（Axis+Edge Parallel 现合法）；数组 8 → 7；测试改名 `parallel_refuses_sphere_centre_and_planar_face_mixed_references_without_writing`；模块文档同步；其余 7 组断言逐字保留 |
| `crates/cad-app/tests/assembly_parallel_axis_edge.rs` | **新**，909 | 7 个集成测试 + 最小 fixture/helper（见 §5） |
| `docs/validation-mechanical-ui-r148-parallelaxisedge.md` | **新** | 本文件 |

未改：`crates/cad-app/src/app_assembly.rs`（**1000 行**，零增长：Parallel 调用
`require_parallel_pair` 已按 refs 分派，无需改）、`crates/cad-app/tests/assembly_sphere_concentric.rs`
（`sphere parallel` 仍拒绝，消息仍含 `assembly.mate.parallel_reference`）、`assembly_face_mate.rs`/
`assembly_cone_concentric.rs`/`assembly_coincident_line.rs`/其余 `assembly_*.rs`；`mate_flip.rs` 逻辑；
依赖/`Cargo.lock`/patch；命令名/命令表/语法/`CommandPayload`；前端 TS/TSX 与 i18n；
`.ymodel` 表结构/`FORMAT_MINOR`；hole/约束/BOM/loft/导出/状态/前端组件/其它命令；主仓库。

## 2. 公式（`mate_line::line_parallel_delta`）

输入：第一方向 `first_direction`、第二锚点 `second_anchor`、第二方向 `second_direction`、
`flipped`（来自 `sub_element_delta` 的 `flipped` 实参；稳态 solver 对非 one-shot 的
Parallel 传 `mate.flipped`，`MATEFLIP` 切换该 flag 后重解）。

1. `d1 = normalized(first_direction)?`、`d2 = normalized(second_direction)?`
   （退化/零方向返回 `None`；`resolve_mate_ref` 给出的方向已是单位向量）；
2. `target = if flipped { −d1 } else { d1 }`；
3. `rotation = rotation_between(d2, target)?`（同向 → identity；一般角 → 最短轴旋转；
   180° 用确定性垂直轴）；
4. 返回 `rotated_about(second_anchor, &rotation)`（`T(anchor) * R * T(−anchor)`）。

这正是 r122 `sub_element_delta` 中 `(Axis, Axis)` Parallel 的内联公式（逐项对应），
因此既有轴–轴 Parallel 结果不变。结果：`d2' = target` 与 `d1` 平行（`dot = +1`，flipped
为 `−1`）；`second_anchor' = second_anchor`（绕锚点旋转，锚点世界坐标不变；第二组件
placement 的平移项可能变化，但参考锚点不动）；无平移，所以两线偏移、轴向滑动都自由。
稳态再解：`rotation = identity` → `rotated_about(anchor, identity) = identity` →
`transform_is_noop` 跳过，不产生更新/事务/撤销（含 flipped=true 的稳态：`d2 = target`）。
`flipped=true` 时第二方向反向（`dot = −1`），再次 MATEFLIP 翻回。

## 3. `sub_element_delta` 分发（`assembly_mate.rs`）

Axis 块（`matches!(first, Axis) || matches!(second, Axis)`）内：

0. `Tangent` 仍最先走 `mate_tangent::tangent_delta`；`Concentric` 的 `Center`/`Axis` 特例
   仍最先处理（逐字未改）。
1. `Distance`：既有 `face_axis_distance_delta` / `line_center_pair_distance_delta` /
   `axis_edge_distance_delta`（r142/143/145）不变。
2. `Coincident`：`linear_reference` helper 取 `Axis`/`Edge` 的 `(anchor, direction)`，
   任一为 `Face`/`Center` 则 `None`；调 `line_coincident_delta`（r147 行为不变）。
3. **新增** `kind == MateKind::Parallel`：`linear_reference` 取两参；第一个为
   `(_, first_direction)`，第二个为 `(second_anchor, second_direction)`；调
   `line_parallel_delta`。因此覆盖 `(Axis, Axis)`、`(Axis, Edge)`、`(Edge, Axis)`；
   `(Edge, Edge)` 不含 Axis，不进入该块，仍走下面 normal 分支既有边–边逻辑；
   `(Axis, Face)`/`(Axis, Center)` 的 Parallel 在第一或第二个 `linear_reference` 处
   返回 `None`（与先前一致）。
4. `(Axis, Axis)` 解构（其它混合组合解构失败返回 `None`）：`Distance` 仍走
   `line_pair_distance_delta`；`Perpendicular`/`Angle` 不变；`Concentric` 仍走
   `line_coincident_delta`；其它 kind → `None`。
5. 非 Axis 块：`Distance`、normal 分支的 `Coincident`/`Parallel`/`Perpendicular`/`Angle`
   不变（`(Face,Face)` 与 `(Edge,Edge)` Parallel 仍为 `target = first_normal`（翻转取反）、
   `rotation_between`、`rotated_about(second_anchor)`、仅旋转无平移）。

## 4. `apply_mate` 校验（`mate_parallel.rs`，`app_assembly.rs` 调用处不改）

`require_parallel_pair(first_ref, second_ref)`：

- 合法（Parallel）：
  - `(Face, Face)`（两面均为平面面 `MateRef::Face`）；
  - 任意两个线性参考：`(Edge, Edge)`、`(Axis, Axis)`、`(Axis, Edge)`、`(Edge, Axis)`；
    Axis 含圆柱（`radius: Some`）与圆锥（`radius: None`），Edge 为线性网格边。
- 仍拒绝（Parallel，零写入）：`(Center, Center)`、`(Center, Axis)`、`(Axis, Center)`、
  `(Center, Edge)`、`(Edge, Center)`、`(Center, Face)`、`(Face, Center)`、
  `(Face, Axis)`、`(Axis, Face)`、`(Face, Edge)`、`(Edge, Face)` → 均返回
  `assembly.mate.parallel_reference: a parallel mate needs two planar face references,
  two linear edge references, or two cylindrical/conical axis or linear edge references`。
- 其它 kind 校验（Distance/Symmetric/Concentric/Tangent/Angle/Perpendicular/Coincident）
  不变；`app_assembly.rs`（1000 行）未改。

## 5. 新测试 `crates/cad-app/tests/assembly_parallel_axis_edge.rs`（909 行，7 项）

fixture（最小 B-rep + mesh；`FACE0 = brep:face:0/0`、`EDGE = mesh:edge-vertices:0:1`）：

- 100：圆柱轴 Z 过原点（face 1 平面法向 +Y）；101：圆柱轴 X 过 (10,5,7)（face 1 平面法向 +Z）；
- 103：圆锥轴 Z 过 (8,0,0)（`MateRef::Axis.radius = None`）；
- 200：网格边沿 +X 过 (0,4,8)，锚点 (5,4,8)；201：网格边沿 +Z 过 (5,0,0)，锚点 (5,0,5)；
  202：网格边沿 +Z 过原点，锚点 (0,0,5)（与轴 100 初始已平行）；
- 204：平面体（face 0 法向 +Z，z=5）；104：球心 (3,0,0) 半径 2；107：球心 (10,5,7)。

控制 helper 复制自 `assembly_parallel_axis.rs` / `assembly_distance_axis_edge.rs` /
`assembly_coincident_line.rs`：`controller_with`、`select`、`execute`、`parallel`、`mateflip`、
`undo_depth`、`has_diagnostic`、`body_axis`（读取精确 B-rep 圆柱/圆锥 face 0 的 world
anchor+direction）、`body_edge`（读取显示网格 `0:1` 边中点+方向）、`plane_normal`（精确
B-rep 平面 face 的 world 法向）、`body_placement`、`assert_same_placement`。

1. `axis_first_edge_second_parallel_moves_the_edge_and_flips`（100 轴先，200 边后）：
   `MATE PARALLEL` → 行 kind Parallel、value `None`、`!flipped`、sub_elements `[FACE0, EDGE]`；
   轴 100 placement/轴锚点/轴方向不变；边 200 方向 +Z（`dot(edge_dir, Z) ≈ +1`、
   `cross ≈ 0`）、边锚点仍 (5,4,8)（绕第二锚点旋转）；undo +1；重复 `MATE PARALLEL` →
   objects 空、行数 1、undo 不变；`MATEFLIP` → `mateflip.applied`、flag true、边方向 −Z、
   锚点不变、undo +1；稳态（flipped）重复 MATE 无写入；再 `MATEFLIP` 翻回 +Z、flag false；
   再 `MATEFLIP`（−Z、flag true）后 `UNDO` → 几何回 +Z、flag 保留 true；轴 100 全程不变。
2. `edge_first_axis_second_parallel_moves_the_axis_and_flips`（200 边先，100 轴后）：
   初始不平行；`MATE PARALLEL` → sub_elements `[EDGE, FACE0]`；边 200 placement/锚点/方向
   不变；轴 100 方向 +X（`dot(axis_dir, X) ≈ +1`、`cross ≈ 0`）、轴锚点 (0,0,0) 不变；
   undo +1；重复无写入；`MATEFLIP` → 轴方向 −X、锚点不变、flag true、undo +1；`UNDO` →
   几何回 +X、flag 保留 true；边 200 不变。
3. `cone_axis_and_edge_parallel_succeeds_in_both_orders`：圆锥 103（`radius: None`）与边 200
   两顺序：圆锥先 → 仅边变 +Z、锚点 (5,4,8)、圆锥 placement 不变；边先 → 仅圆锥轴变 +X、
   锚点 (8,0,0)、边不变；`MATEFLIP` → 圆锥轴 −X、锚点不变。
4. `already_parallel_axis_edge_pair_writes_nothing`：（100 轴 Z，202 边 Z）初始已平行 →
   `assembly.mate.applied` 诊断、objects 空、undo 不变、行数 1、两 placement 不变。
5. `parallel_axis_edge_row_and_flip_survive_reopen`：（100,200）应用 + `MATEFLIP` 后
   snapshot：行 kind `"parallel"`、sub_elements
   `["brep:face:0/0","mesh:edge-vertices:0:1"]`、无 `value`、`flipped=true`；
   `install_snapshot` 重开 → session 行 Parallel + flipped true；边方向 −Z、锚点 (5,4,8)、
   轴 100 仍 +Z；重开稳态再 MATE → objects 空、undo 不变、行数 1。
6. `parallel_refuses_planes_centres_and_face_mixed_pairs_without_writing`：11 组拒绝
   （平面+轴、轴+平面、平面+边、边+平面、球+球、球+轴、轴+球、边+球、球+边、
   轴体平面+边、轴+轴体平面）→ 均 `assembly.mate.parallel_reference` 且消息含
   `two planar face references`；零 mate 行、undo 不变、所有 fixture body placement 不变。
7. `parallel_face_edge_axis_regressions_still_align`：面–面（100 face1 法向 +Y vs 101 face1
   法向 +Z）→ 第二法向 +Y、第一体不变；边–边（200 +X vs 201 +Z）→ 第二边 +X、锚点
   (5,0,5) 不变、第一边体不变；轴–轴（100 +Z vs 101 +X）→ 第二轴 +Z、锚点 (10,5,7)
   不变、第一轴体不变。

模块内单元测试（`assembly_mate_tests.rs`）：
`concentric_axis_mate_rejects_planar_and_face_mixed_references` 新增
`Parallel(Axis, Edge)` 与 `Parallel(Edge, Axis)`（flipped）→ `Some`；`Parallel(Axis, Face)` →
`None` 保持；同测试的 Concentric/Coincident 断言不变。

## 6. 旧拒绝组同步（grep 核对）

- `grep -rn "parallel_reference" crates/cad-app/src crates/cad-app/tests`：
  - `crates/cad-app/tests/assembly_parallel_axis.rs` 原拒绝数组 8 组中第 7 组
    `[(100, Some("brep:face:0/0")), (101, Some(edge_b))]`（Axis + Edge）现合法 →
    **已移除**；数组 8 → 7，函数改名
    `parallel_refuses_sphere_centre_and_planar_face_mixed_references_without_writing`，
    模块文档同步；其余 7 组（球+轴、轴+球、轴+平面、平面+轴、球+球、球+平面、平面+边）
    及断言（`assembly.mate.parallel_reference`、零 mate、undo 不变、所有 body placement
    不变）逐字保留；新测试 §5.1/§5.2 覆盖 Axis+Edge 接受性。
  - `crates/cad-app/tests/assembly_sphere_concentric.rs`：`sphere parallel`（球 100 与
    球 101 两个 `Center`）仍拒绝 `assembly.mate.parallel_reference`，未动（Sphere 不在
    线性参考集合内）。
  - `crates/cad-app/src/assembly/assembly_mate_tests.rs`：`Parallel(Axis, Face)` 仍 `None`
    断言未动；新增 Axis/Edge `Some` 两行。
- 其它测试文件（`assembly_face_mate.rs`/`assembly_cone_concentric.rs`/
  `assembly_coincident_line.rs`/`assembly_distance_*.rs`/`assembly_mateflip_index.rs`/
  `assembly_roundtrip*`）grep `parallel_reference` 无命中；`MateKind::Parallel` 仅用于
  整组件（无 sub_elements）或 `assembly_parallel_axis.rs` / `assembly_sphere_concentric.rs`。
- 断言未放宽：移除的仅为“新合法组合原本必须失败”的一条旧拒绝用例；其余既有断言保留；
  旧 `Parallel(Axis, Axis)`/`Face+Face`/`Edge+Edge` 自定义消息断言均无（仅前缀）。

## 7. 语义边界

| 情形 | 行为 |
|---|---|
| 轴–轴 Parallel（圆柱/圆锥） | 合法；第二轴绕自身锚点旋转到第一轴方向（翻转反向），仅旋转无平移；与 r122 行为一致 |
| 轴–边 / 边–轴 Parallel | 合法（任意顺序）；第二参考组件绕第二参考锚点旋转到第一方向（翻转反向），仅旋转；边/轴锚点世界坐标不变；偏移自由、轴向滑动自由 |
| 圆锥轴（`radius: None`）– 边 | 合法；仅用 anchor+direction，不要求半径/半角/apex |
| 面–面 Parallel | 合法且行为不变（normal 分支，法向对齐，翻转反向） |
| 边–边 Parallel | 合法且行为不变（normal 分支，边方向对齐，翻转反向） |
| 初始已平行（轴 Z + 边 Z） | delta identity → `transform_is_noop` 跳过，无对象/事务/undo；mate 行仍记录（去重）；重开稳态同 |
| 稳态（含 flipped=true） | 第二方向已 = target → identity，无写入 |
| `MATEFLIP` | `(Parallel, _)` 已在 flip 白名单；翻转 flag → solver 内 `target = −first_dir` → 第二轴/边反向、仍平行、锚点不变；再翻回；稳态幂等 |
| 第一/第二组件 | 始终只移动/旋转第二组件；第一组件 placement 不变（测试断言） |
| 撤销 | 一次 MATE 求解一条事务/一步 undo；undo 恢复几何，mate 行/flipped 不进 undo（既有语义）；稳态/拒绝无 undo 变化 |
| 保存/重开 | `tables/mates.json` 行既有结构（kind `parallel`、2 个 components、2 个 sub_elements，如 `brep:face:0/0` + `mesh:edge-vertices:0:1`、无 value、可选 flipped）；重开后 placement 与 flipped 保留，重解稳态无写入 |
| 平面 + 轴 / 平面 + 边 | 仍拒 `assembly.mate.parallel_reference`（Face 不与线性参考混合），零写入 |
| 球心组合（球+球、球+轴、边+球等） | 仍拒 `assembly.mate.parallel_reference`，零写入 |
| 无 schema/minor/命令/前端变化 | mates 行既有；`MATE`/`MATEFLIP` 命令、`CommandPayload`、前端 TS/TSX、i18n 未改；新 Rust 诊断英文 |

## 8. i18n / 文档边界

- 无 schema/`FORMAT_MINOR`/命令/命令表/`CommandPayload`/前端 TS/TSX 变化；mates 行结构不变。
- i18n hint（如 `draw.kind.mateflip.hint`）**未改**：可选 hint 本轮跳过；不新增用户可见
  字符串（新 Rust 诊断均为英文），无 `check-i18n.py` 影响。既有 hint 中“轴线平行配合”
  的措辞未同步到“轴/边线性参考”，属可选的文案改进，记录为遗留。
- 第 147 轮及更早的 `docs/validation-mechanical-ui-r*.md` 与
  `docs/mechanical-command-target.md` 未改（由主控/后续汇总维护）。

## 9. 主控验证命令（全部 **NOT RUN**，NOT VERIFIED）

```bash
cd /home/zenglanmu/sources/rust/yacr-worktrees/r148-parallelaxisedge
cargo test -p cad-app --test assembly_parallel_axis_edge --locked
cargo test -p cad-app --test assembly_parallel_axis --locked
cargo test -p cad-app --test assembly_sphere_concentric --locked
cargo test -p cad-app --test assembly_coincident_line --locked
cargo test -p cad-app --test assembly_mate_flip_more --locked
cargo test -p cad-app --test assembly_roundtrip --locked
cargo test -p cad-app --lib assembly_mate_tests --locked
cargo test -p cad-app --lib assembly --locked
cargo check -p cad-app --all-targets --locked
cargo clippy -p cad-app --all-targets --locked -- -D warnings
cargo fmt --all -- --check
python3 scripts/check-file-size.py
```

以上构建/测试/门禁命令均 **NOT RUN**；本轮只执行了编辑文件后的
`rustfmt --edition 2021` 与 `rustfmt --edition 2021 --check`（退出码 0）。文件行数（`wc -l`）：
`mate_line.rs` 78、`assembly_mate.rs` **1000**（≤1000，零增长）、`mate_parallel.rs` 30、
`assembly.rs` 45、`mate_flip.rs` 142、`transform_is_noop.rs` 431、
`crates/cad-domain/src/assembly.rs` 731、`assembly_mate_tests.rs` 880、
`assembly_parallel_axis.rs` 997、`assembly_parallel_axis_edge.rs` 909、
`app_assembly.rs` **1000**（未改）。

风险点（由主控验证确认）：
- 未运行 clippy/编译：`linear_reference` helper、`require_parallel_pair` 闭包、
  `line_parallel_delta` 与 7 个集成测试的编译/借用/导入与行为未经运行验证；集成测试的
  期望几何（锚点/方向/undo/重开/拒绝）按 §2 公式手工推导。
- 未运行 `assembly_parallel_axis.rs` 回归：移除 axis+edge 拒绝用例后数组长度、函数名与
  文档同步已对齐，但该文件未运行确认。
- `assembly_mate.rs` 恰为 1000 行：后续追加内容须先压缩既有注释；本轮已压缩
  `MateRef::Axis` 文档与 `sub_element_delta` 注释腾出行数。
- `assembly_mate_tests.rs` 单测改名 `concentric_axis_mate_rejects_planar_and_face_mixed_references`；
  若有外部文档/脚本按旧函数名筛选需同步（grep 未发现测试名引用）。
