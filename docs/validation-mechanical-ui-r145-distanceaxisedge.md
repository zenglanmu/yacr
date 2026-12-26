# 机械设计域能力复刻第 145 轮 lane `distanceaxisedge` 验证文档

范围：`MATE DISTANCE <value>` 支持**圆柱/圆锥面轴（`MateRef::Axis`）与直线网格边
（`MateRef::Edge`）**的距离——两条支撑直线的异面公垂线距离（平行时取垂直分离距离）= value；
仅平移、无旋转；用户选定参考的顺序决定移动哪个组件（第一参考不动，**第二参考所在组件**
平移）；`MATEFLIP` 把第二组件移到另一侧同距离。第 120 轮面–面、第 138 轮轴–轴、第 139 轮
边–边、第 140 轮平面–球心、第 141 轮双球心、第 142 轮平面–平行轴、第 143 轮直线–球心、
第 144 轮平面–平行边 Distance 行为不变；轴–边以外的混合组合（面–不平行轴/边、轴–球心、
边–球心、球心–球心等）按现状。

本 lane 是并行子智能体（分支 `solidworks/r145-distanceaxisedge`，工作树
`/home/zenglanmu/sources/rust/yacr-worktrees/r145-distanceaxisedge`，基于 main `165136fdc`，
含第 144 轮全部工作）。**未运行** `cargo test`/`cargo build`/`cargo check`/`cargo clippy`/
`npm`/截图/门禁脚本；仅对改动文件运行 `rustfmt --edition 2021` 格式化并以
`rustfmt --edition 2021 --check` 复核（退出码 0）。以下所有构建/测试验证项均为 **NOT RUN**，
运行结论全部 NOT VERIFIED；由主控验证。主仓库 `/home/zenglanmu/sources/rust/yacr` 未改。

## 1. 改动文件

| 文件 | 内容 |
|---|---|
| `crates/cad-app/src/assembly/mate_distance.rs`（370 → **414** 行） | 新增 `axis_edge_distance_delta(first, second, value, flipped) -> Option<Transform3>`：只匹配 `(Axis, Edge)` / `(Edge, Axis)`，取第一参考 anchor/direction 与第二参考 anchor/direction，调用 `assembly_mate::line_pair_distance_delta`（**不新写公式**，与轴–轴/边–边同一 helper）；模块文档补说明；导入 `line_pair_distance_delta`；既有函数逐字未改 |
| `crates/cad-app/src/assembly/assembly_mate.rs`（998 → **998** 行，零增长） | `sub_element_delta` 的 Axis 块 `MateKind::Distance` 分支：把 r142/r143 的两个 `if let Some` 改为数组 `[face_axis_distance_delta, line_center_pair_distance_delta, axis_edge_distance_delta]`，`deltas.into_iter().flatten().next()` 命中即返回；`(Axis, Edge)`/`(Edge, Axis)` 之前两者返回 `None`，现由 `axis_edge_distance_delta` 返回 Some（不再落入 `(Axis, Axis)` 解构失败）；其它组合与其它 kind 逐字不变；更新该分支注释，压缩 1 行与新增 1 行抵消保持 998 行 |
| `crates/cad-app/src/app_assembly.rs`（1000 → **1000** 行，零增长） | Distance 子元素布尔：`axis_pair` 与 `edge_pair` 在 `Distance` 分支内合并为 `line_pair = (first_axis || first_edge) && (second_axis || second_edge)`（涵盖轴–轴、边–边、轴–边两顺序；`face_face`/`edge_pair`/`face_center`/`face_line` 其它用途不变）；`degenerate` 预检改为 `(line_pair || face_line) && sub_element_delta(...).is_none()`（轴–边共线/重合 → None → 拒绝）；`valid = face_face || line_pair || face_center || face_line`；更新 `assembly.mate.distance_reference` 消息（新增 `or a cylindrical/conical axis reference and a linear edge reference (two cylindrical/conical axis or linear edge references in either order)`，保留旧子串 `two cylindrical/conical axis face references, two linear edge references`、`a planar face reference and an axis parallel to it`、`a planar face reference and a linear edge reference parallel to it`、`a cylindrical/conical axis or a linear edge reference and a spherical centre reference`、`two spherical centre references`）；无 schema/minor/命令变化 |
| `crates/cad-app/src/assembly/mate_flip.rs`（133 → **135** 行） | **仅注释**：`flipped_mate_delta` 文档与 Distance 2 子元素注释补 axis/edge；逻辑未改（`value > 0` 过滤 → `sub_element_delta(..., true)`；零距离仍无翻转解） |
| `crates/cad-app/src/assembly/transform_is_noop.rs`（423 → **424** 行） | **仅注释**：one-shot 列表补 axis/edge；逻辑未改（`MateKind::Distance` 仍在 `one_shot`，稳态强制 `flipped = false`） |
| `crates/cad-domain/src/assembly.rs`（715 → **718** 行） | **仅注释**：`MateKind::Distance` 文档补轴–边语义（同一最短支撑线公式、仅平移）；`MateRow.flipped` 文档补 axis/edge `distance`；无字段/serde/schema/minor 变化 |
| `crates/cad-app/tests/assembly_distance_axis_edge.rs`（**新**，999 行） | 8 个集成测试 + 最小 fixture/helper（见 §5） |
| `crates/cad-app/tests/assembly_distance_edge.rs`（925 → **891** 行） | 同步旧拒绝组：fixture 的 body 211 是圆柱面（`brep:face:0/0` → Axis），edge 200（沿 +X）与 211 的两项 `edge-axis`/`axis-edge` 现合法，从拒绝组删除（6 → 4 组），函数改名 `distance_refuses_degenerate_edges_without_writing`；`bodies` 去掉 211；删除不再使用的 211 fixture、`cylinder_body` helper 与 `FACE` 常量；fixture 注释更新；模块注释指向 `assembly_distance_axis_edge.rs`；剩余共线/重合边 4 项断言与零写入断言不变 |
| `crates/cad-app/tests/assembly_distance_face.rs`（803 → **802** 行） | 同步旧拒绝组：其 fixture 的 body 101 mesh 边 `0:1`（沿 +Y）与 body 102 圆柱轴（`brep:face:0/0` → Axis，沿 +Z）是轴–边组合，现合法，从拒绝组删除（3 → 2 组），函数改名 `distance_refuses_axis_face_sub_elements_without_writing`；删除不再使用的 `let edge`；剩余 `axis-face`/`face-axis`（面法向 +Z vs 轴 +Z 不平行）2 项拒绝断言不变；模块注释更新 |
| `crates/cad-app/tests/assembly_distance_axis.rs`（994 → **996** 行） | **仅注释**：模块文档补轴+线性边覆盖指向 `assembly_distance_axis_edge.rs`；测试逻辑未改 |
| `docs/validation-mechanical-ui-r145-distanceaxisedge.md`（**新**） | 本文件 |

未改：依赖/`Cargo.lock`/patch；命令名/命令表/语法/`CommandPayload`；前端 TS/TSX 与 i18n
（`draw.kind.mateflip.hint` 未改，可选 hint 跳过，见 §7）；`assembly_mate_tests.rs`；`.ymodel`
行结构/`FORMAT_MINOR`；hole/约束/BOM/loft/导出/状态/前端组件/其它命令；主仓库。

## 2. 公式（复用 `assembly_mate.rs::line_pair_distance_delta`）

输入第一/第二参考（`MateRef::Axis { anchor, direction, .. }` 或 `MateRef::Edge { anchor,
direction }`；轴锚点是放置映射后的 B-rep 原点，边锚点是网格边中点、方向是
`unit(end − start)`），以及 `value: Option<f64>`、`flipped: bool`。
`axis_edge_distance_delta` 仅做 `(Axis, Edge)` / `(Edge, Axis)` 模式匹配并取
`(first_anchor, first_direction, second_anchor, second_direction)` 后原样调用 helper：

1. `value = value.filter(|v| v.is_finite() && *v >= 0.0)?`（缺失/负/NaN/∞ → `None`；另有
   `MATE` 命令层的 `assembly.mate.invalid_value` 先拒绝）。
2. `d1 = normalized(first_direction)?`、`d2 = normalized(second_direction)?`（零/非有限 → `None`）。
3. `offset = second_anchor − first_anchor`。
4. `n = normalized(cross(d1, d2))`（异面直线：公垂线方向）；若 cross 退化（平行/反平行：
   `normalized` 返回 `None`），则 `along = dot(offset, d1)`，
   `n = normalized(offset − d1 * along)?`（锚点的垂直分离方向）；若垂直分量为零（共线/
   重合轴–边）→ `None` → `apply_mate` 预检拒绝。
5. `signed = dot(offset, n)`；`side = if signed < −1e-12 { −1.0 } else { 1.0 }`；
   `target_signed = if flipped { −side * value } else { side * value }`；
   `shift = target_signed − signed`。
6. `delta = Transform3::translation(n * shift)` —— **纯平移、无旋转**，作用于**第二个参考
   所在组件**（`solved_mate_entities` 对 `components[1]` 应用 delta；两参考顺序统一按
   first/second 参数顺序，helper 的 `shift` 就是移动第二参考）：
   - 第一参考 Axis、第二参考 Edge → 平移边组件，轴组件不动；
   - 第一参考 Edge、第二参考 Axis → 平移轴组件，边组件不动。
7. 解后 `signed' = signed + shift = target_signed`（`|signed'| = value`）；异面时最短距离
   `|(a2' − a1)·(d1×d2)| / |d1×d2|` = value；平行时垂直分离 = value。
8. 稳态：`solved_mate_entities` 对 Distance 2 子元素强制 `flipped = false`；当前 `signed =
   side * value` 时 `shift = 0` → identity → `transform_is_noop` 跳过 → 无对象更新、无事务、
   无 undo、mate 行不变。
9. `flipped`（MATEFLIP）：`flipped_mate_delta` 先过滤 `value > 0`（零距离无另一侧），再经
   `sub_element_delta(Distance, Some(value), refs, true)` 进入 `axis_edge_distance_delta` →
   `line_pair_distance_delta(..., true)`：当前 `signed = ±value`，`side` 取当前符号，`target_signed
   = −side * value`，`shift = −2 * side * value` → 沿 n 移到另一侧同距离；`value = 0` 在预校验
   返回 `None` → `mateflip.unsupported_reference: the last distance mate has no flipped solution`，
   零写入。
10. 边界：两参考是**无限支撑直线**（轴：直线；边：网格边支撑线），线段端点不限制距离；共线/
    重合（无唯一分离方向）返回 `None`；`value = 0` 允许（相交/重合，见 §4）。

## 3. `apply_mate` 校验与 `sub_element_delta` 分发

- `app_assembly.rs`（1000 行）子元素路径：
  - `line_pair = (first_axis || first_edge) && (second_axis || second_edge)`（原 `axis_pair ||
    edge_pair` 加轴–边两顺序；`edge_pair` 仍用于其它 kind 的 `same_kind`）。
  - `MateKind::Distance`：`valid = face_face || line_pair || face_center || face_line`；
    `degenerate = (line_pair || face_line) && first_ref.zip(second_ref).is_some_and(|(f, s)|
    sub_element_delta(kind, value, f, s, false).is_none())`。
  - 轴–边共线/重合 → `sub_element_delta` 返回 `None` → `degenerate` →
    `assembly.mate.distance_reference` 拒绝、零写入；有唯一方向且 value 合法 → 记录 mate 行。
  - 消息新增“cylindrical/conical axis reference and a linear edge reference (two
    cylindrical/conical axis or linear edge references in either order)”，保留既有全部旧子串
    （`assembly_distance_face.rs`/`face_axis.rs`/`face_edge.rs`/`line_center.rs`/`center.rs` 等的
    既有断言仍匹配）。
  - 轴–轴、边–边、面–面、面–平行轴/边、面–球心、双球心、直线–球心均仍合法；面+不平行轴/
    边、球心+轴/边按现状（`degenerate` 预检对 `face_line` 仍在）；其它混合仍因 `!valid` 拒绝。
- `assembly_mate.rs::sub_element_delta`（998 行）：
  - Axis 块（`if matches!(first, Axis) || matches!(second, Axis)`）的 Distance 分支按序尝试
    `face_axis_distance_delta`（r142）、`line_center_pair_distance_delta`（r143）、
    `axis_edge_distance_delta`（本轮）；`(Axis, Edge)`/`(Edge, Axis)` 命中第三个返回 Some；
    `(Axis, Axis)` 三个均 None 后落到既有的 `(Axis, Axis)` 解构 + `line_pair_distance_delta`
    （行为逐字不变）。
  - 非 Distance kind（Parallel/Perpendicular/Angle/Concentric/Tangent 等）逐字不变；
    `(Axis, Edge)` 在其它 kind 下仍于 `(Axis, Axis)` 解构失败返回 `None`（维持拒绝）。
  - normal 分支（Face/Edge 对）不变：`face_edge_distance_delta`（r144）、
    `face_or_center_distance_delta`（r140/r141）、`line_center_pair_distance_delta`（r143）、
    Edge/Edge `line_pair_distance_delta`（r139）、Face/Face（r120）。
- `mate_flip.rs`/`transform_is_noop.rs`/`cad-domain/src/assembly.rs`：仅注释；Distance 2 子元素
  既有 one-shot/flip 路径已通用（`sub_element_delta(..., true)`），无需逻辑改动。

## 4. 语义边界

| 情形 | 行为 |
|---|---|
| 轴 + 边，异面（`cross(d1,d2)` 非零），`value ≥ 0` 有限 | 记录 Distance mate；第二组件沿公垂线 `n` 平移 `shift = side*value − signed`（flipped 时 `−side*value − signed`）；仅平移、无旋转；第一组件不动；解后最短距离 = value |
| 轴 + 边，平行/反平行（`cross` 退化），锚点有垂直分离 | `n` = 锚点垂直分离方向；沿 n 平移第二组件使垂直分离 = value；仅平移、无旋转 |
| 轴 + 边，共线/重合（垂直分量为零） | `line_pair_distance_delta` 返回 `None` → 预检 `assembly.mate.distance_reference` 拒绝，零写入（任意 value 包括 0） |
| 两参考顺序 | 第一参考不动，第二参考所在组件平移（轴先→边组件动；边先→轴组件动）；`components`/`sub_elements` 按用户选择顺序保存 |
| `value = 0` | 两直线相交/重合（异面轴–边落到 y=0 与轴相交；平行落到重合）；允许，MATEFLIP 因 `value > 0` 过滤被拒，零写入 |
| `MATEFLIP`（`value > 0`） | 第二组件移到另一侧同距离（signed 符号翻转）；`value` 不变；稳态求解保持新侧、不写回 |
| 稳态 `MATE DISTANCE <v>` 再次施加 | `signed = target` → `shift = 0` → identity → 无对象更新/无 undo |
| 幂等/撤销 | 一次事务/一步 undo；翻转后 undo 恢复几何，session 行 `flipped` 元数据不回滚（与既有 Distance 一致） |
| 圆锥轴（`radius: None`） | 与圆柱轴同一 Axis 路径（`resolve_mate_ref` 对 Cone 产出 `radius: None` 的 Axis）；轴–边 Distance 只用 anchor/direction，与边同理成功；两顺序均可 |
| 保存/重开 | `tables/mates.json` 行仍为 kind `distance`、value、flipped、sub_elements（如 `brep:face:0/0` 与 `mesh:edge-vertices:0:1`）；重开按保存侧求解，已在目标侧则无写入 |
| 面 + 不平行轴/边 | 仍 `assembly.mate.distance_reference` 拒绝（`face_axis`/`face_edge` 返回 None → `face_line` 预检拒绝） |
| 轴/边 + 球心（r143）、面–球心（r140）、双球心（r141） | 仍合法且行为不变（既有测试回归） |
| 轴–轴（r138）/ 边–边（r139）/ 面–面（r120）/ 面–平行轴（r142）/ 面–平行边（r144） | 未改（旧测试回归） |
| 无值/负值/NaN/∞ | 既有 `assembly.mate.invalid_value`（`MATE DISTANCE` 值校验先于子元素检查） |

## 5. 新测试 `crates/cad-app/tests/assembly_distance_axis_edge.rs`（999 行，8 项）

fixture（最小 B-rep + mesh）：100 = 圆柱轴 Z 过原点；103 = 圆锥轴 Z 过 (8,0,0)（`radius: None`）；
200 = 网格边 `0:1` 沿 +X 过 (0,4,8)（锚点 (5,4,8)，与轴 100 异面距离 4 沿 +Y）；
201 = 网格边 `0:1` 沿 +Z 过 (5,0,0)（锚点 (5,0,5)，与轴 100 平行、分离 5 沿 +X）；
202 = 网格边 `0:1` 沿 +Z 过原点（锚点 (0,0,5)，与轴 100 共线）；
204 = 平面（法向 +Z，z=5）用于面+不平行轴/边拒绝；键 `brep:face:0/0`（轴面/平面）与
`mesh:edge-vertices:0:1`（网格边）。

1. `skew_axis_edge_distance_moves_the_second_edge_and_flips`：轴–边异面（100 先、200 后）
   `MATE DISTANCE 2` → 行 kind/value/!flipped/sub_elements；边锚点 (5,2,8)；支撑线距离 2；轴
   组件 placement 不变；边组件 matrix 不变、translation delta (0,−2,0)；undo +1；稳态无对象；
   `MATEFLIP` → flipped=true、边 y=−2、距离仍 2；翻回 → y=2；第三次 flip + undo 恢复 y=2 且
   session `flipped` 保持 true。
2. `reverse_order_axis_edge_distance_moves_the_axis_component`：边先、轴后（200,100）
   `MATE DISTANCE 2` → components/sub_elements 顺序保留；轴锚点 (0,2,0)；距离 2；边 placement
   不变；轴 matrix 不变、translation delta (0,2,0)；undo +1；`MATEFLIP` → 轴锚点 (0,6,0)、
   距离仍 2；翻回 → (0,2,0)。
3. `parallel_axis_edge_distance_moves_along_the_separation`：轴–边平行（100,201），初始分离 5 →
   `MATE DISTANCE 3`：边锚点 (3,0,5)；垂直距离 3；轴组件不变；边 matrix 不变、delta (−2,0,0)；
   undo +1；稳态无对象；`MATEFLIP` → 边锚点 (−3,0,5)、距离 3；翻回 → (3,0,5)。
4. `zero_axis_edge_distance_intersects_and_refuses_mateflip`：轴–边 `MATE DISTANCE 0` → 边锚点
   (5,0,8)、两支撑线距离 0、仅轴组件不动、undo +1、再次 0 稳态无对象；`MATEFLIP` →
   `mateflip.unsupported_reference: the last distance mate has no flipped solution`，flipped 不变、
   无 undo、无几何变化。
5. `cone_axis_edge_distance_works_in_both_orders`：圆锥 103（radius None）–边 200 两顺序：
   边先 → 圆锥轴锚点 (8,1,0)、距离 3、仅圆锥组件平移 (0,1,0)、边组件不变；`MATEFLIP` → 圆锥
   轴锚点 (8,7,0)、距离 3；圆锥轴先 → 边锚点 (5,3,8)、距离 3、仅边组件平移 (0,−1,0)。
6. `axis_edge_distance_survives_reopen_and_is_a_no_op`：`MATE DISTANCE 2` + `MATEFLIP`（边 y=−2）
   → snapshot mates 表检查 kind/value/flipped/sub_elements/components → `install_snapshot` 重开
   后行/翻转态/边锚点/距离 2 保留 → 再次 `MATE DISTANCE 2` 无对象更新、无 undo、保持 y=−2。
7. `axis_edge_distance_refuses_degenerate_and_non_parallel_pairs_without_writing`：8 组拒绝
   （共线轴–边两顺序在 value 5 与 value 0 共 4 组；面+不平行边两顺序；面+不平行轴两顺序）→
   均 `assembly.mate.distance_reference`、无 mate 行、无 undo、全部 body placement 不变。
8. `axis_edge_distance_keeps_the_value_and_element_rejections`：轴–边合法对上 None/负/NaN/∞ →
   `assembly.mate.invalid_value` 零写入；3 个子元素 → `assembly.mate.needs_two_components`；
   两 body 不变。

## 6. 旧拒绝组同步（grep 核对）

- `grep -n "axis.*edge\|edge.*axis\|轴.*边\|边.*轴" crates/cad-app/tests/assembly_distance_*.rs`
  核对各 fixture 的引用解析（`resolve_mate_ref`：`brep:face:` 圆柱/圆锥面 → Axis，`mesh:edge-*`
  → Edge）：
  - `assembly_distance_edge.rs`：211（圆柱面）与 200（网格边）的 `edge-axis`/`axis-edge` 两项
    原为拒绝用例，现为合法轴–边距离 → 删除，拒绝组 6 → 4（collinear/coincident 两顺序），
    函数更名 `distance_refuses_degenerate_edges_without_writing`，`bodies` 去 211，删除 211
    fixture/`cylinder_body`/`FACE`；模块注释更新。
  - `assembly_distance_face.rs`：101（平面体的 mesh 边，沿 +Y）与 102（圆柱轴面，沿 +Z）的
    `edge-axis` 一项原为拒绝用例，现为合法轴–边距离 → 删除，拒绝组 3 → 2，函数更名
    `distance_refuses_axis_face_sub_elements_without_writing`，删除不再使用的 `let edge`；
    模块注释更新。
  - `assembly_distance_axis.rs`、`point.rs`、`center.rs`、`line_center.rs`、`face_axis.rs`、
    `face_edge.rs`：拒绝组为面–不平行轴、轴–球心、球心–球心、面–不平行边等，无轴–边（as
    axis+edge）拒绝用例；仅 `axis.rs` 模块注释补新测试指向。
- `assembly_mate_flip_more.rs` 的不可解子元素 Distance 用例是 face key 不解析（不涉及轴–边），
  保持不变。
- 旧断言未放宽：仅删除“现合法组合”的拒绝项并同步计数/函数名/注释；其余拒绝断言与零写入断言
  逐字保持。

## 7. i18n / 文档边界

- 无 schema/`FORMAT_MINOR`/命令/命令表/`CommandPayload`/前端 TS/TSX 变化；mates 行结构不变
  （`tables/mates.json` 已有 kind/value/sub_elements/flipped）。
- i18n hint（`draw.kind.mateflip.hint` / `assembly.mates.pending` 等）**未改**：可选 hint 本轮
  跳过；不新增用户可见中文/英文字符串，无 `check-i18n.py` 影响。
- 第 144 轮及更早的 `docs/validation-mechanical-ui-r*.md` 与 `docs/mechanical-command-target.md`
  未改（由主控/后续汇总维护）。

## 8. 主控验证命令（全部 **NOT RUN**，NOT VERIFIED）

```bash
cd /home/zenglanmu/sources/rust/yacr-worktrees/r145-distanceaxisedge
cargo test -p cad-app --test assembly_distance_axis_edge --locked
cargo test -p cad-app --test assembly_distance_edge --locked
cargo test -p cad-app --test assembly_distance_face --locked
cargo test -p cad-app --test assembly_distance_axis --locked
cargo test -p cad-app --test assembly_distance_center --locked
cargo test -p cad-app --test assembly_distance_point --locked
cargo test -p cad-app --test assembly_distance_line_center --locked
cargo test -p cad-app --test assembly_distance_face_axis --locked
cargo test -p cad-app --test assembly_distance_face_edge --locked
cargo test -p cad-app --test assembly_mate_flip_more --locked
cargo test -p cad-app --lib assembly_mate_tests --locked
cargo check -p cad-app --all-targets --locked
cargo clippy -p cad-app --all-targets --locked -- -D warnings
cargo fmt --all -- --check
python3 scripts/check-file-size.py
```

以上均 **NOT RUN**；本轮只执行了编辑文件后的 `rustfmt --edition 2021` 与
`rustfmt --edition 2021 --check`（退出码 0）。
