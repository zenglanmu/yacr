# 机械设计域能力复刻第 144 轮 lane `distancefaceedge` 验证文档

范围：`MATE DISTANCE <value>` 支持**平面面 + 平行直线边**距离——一个 `MateRef::Face`（平面面）
与一个 `MateRef::Edge`（线性网格边）在边方向与平面法向垂直（边平行于平面）时，边到平面的距离 =
value；用户选定参考的顺序决定移动哪个组件（面先 → 移动边组件；边先 → 移动平面组件），仅平移、
无旋转。边与平面不平行时没有单一的边到平面距离，按 `assembly.mate.distance_reference` 拒绝且
零写入。第 120 轮面–面、第 138 轮轴–轴、第 139 轮边–边、第 140 轮平面面–球心、第 141 轮双球心、
第 142 轮平面面–平行轴、第 143 轮直线–球心 Distance 行为不变；轴+边、球+轴等其它混合组合仍拒绝。

本 lane 是并行子智能体（分支 `solidworks/r144-distancefaceedge`，工作树
`/home/zenglanmu/sources/rust/yacr-worktrees/r144-distancefaceedge`，基于 main `e79f703ad`，
含第 143 轮全部工作）。**未运行** `cargo test`/`cargo build`/`cargo check`/`cargo clippy`/
`npm`/截图/门禁脚本；仅对改动文件运行了 `rustfmt --edition 2021 --check`（格式检查，退出码 0）。
以下所有验证项均为 **NOT RUN**，运行结论全部 NOT VERIFIED；由主控验证。主仓库
`/home/zenglanmu/sources/rust/yacr` 未改。

## 1. 改动文件

| 文件 | 内容 |
|---|---|
| `crates/cad-app/src/assembly/mate_distance.rs`（330 → **370** 行） | 新增 `face_edge_distance_delta(first, second, value, flipped) -> Option<Transform3>`（`(Face, Edge)` → `dir = +1`、`(Edge, Face)` → `dir = −1`）；把 r142 私有 `face_axis_delta` 泛化为私有 `face_line_distance_delta`（轴与边共用，r142 行为逐字不变）；模块文档补 planar-face/linear-reference 对语义 |
| `crates/cad-app/src/assembly/assembly_mate.rs`（996 → **998** 行） | `sub_element_delta` 的 normal 分支 `MateKind::Distance` 块最前新增调用 `mate_distance::face_edge_distance_delta`，返回 `Some` 即返回；Face/Edge 不平行时继续落到 `face_or_center_distance_delta`/`line_center_pair_distance_delta`，最终 `(Face, Edge)`/`(Edge, Face)` 的既有解构不匹配返回 `None`（由 `apply_mate` 预检拒绝）；Edge/Edge 仍走 `line_pair_distance_delta`，Face/Face 面–面逻辑逐字不变；更新 `sub_element_delta` 文档注释 |
| `crates/cad-app/src/app_assembly.rs`（1000 → **1000** 行，零增长） | Distance 子元素布尔：r142 的 `face_axis` 泛化为 `face_line = (first_face && (second_axis || second_edge)) \|\| ((first_axis \|\| first_edge) && second_face)`（等价于原 face/axis 加 face/edge）；`degenerate` 预检扩展为 `(axis_pair \|\| edge_pair \|\| face_line) && sub_element_delta(...).is_none()`（不平行边 → `None` → 拒绝）；`valid = face_face \|\| axis_pair \|\| edge_pair \|\| face_center \|\| face_line`；更新 `assembly.mate.distance_reference` 消息（保留旧子串 `a planar face reference and an axis parallel to it`、`two spherical centre references`，新增 `or a planar face reference and a linear edge reference parallel to it`）；`MATEFLIP` 文档注释补 planar-face/parallel-edge `DISTANCE`；压缩两行文档注释保持 1000 行；无 schema/minor/命令变化 |
| `crates/cad-app/src/assembly/mate_flip.rs`（133 → **133** 行） | **仅注释**：`flipped_mate_delta` 文档与 2 子元素 Distance 分支注释补 planar face + parallel linear edge；逻辑未改（`value > 0` 过滤后调 `sub_element_delta(..., true)`，零距离仍无翻转解） |
| `crates/cad-app/src/assembly/transform_is_noop.rs`（422 → **423** 行） | **仅注释**：one-shot 列表补 `face/parallel-edge`；逻辑未改（`MateKind::Distance` 仍在 `one_shot` 中，稳态强制 `flipped = false`） |
| `crates/cad-domain/src/assembly.rs`（715 → **715** 行） | **仅注释**：`MateKind::Distance` 文档补平面面 + 平行线性边（边锚点沿平面法向的有符号距离；不平行边拒绝）；`MateRow.flipped` 文档补 planar-face/parallel-edge `distance`；无字段/serde/schema/minor 变化 |
| `crates/cad-app/tests/assembly_distance_face_edge.rs`（**新**，727 行） | 7 个集成测试 + 最小 fixture/helper（见 §5） |
| `crates/cad-app/tests/assembly_distance_face.rs`（802 → **803** 行） | 同步旧拒绝组：其 fixture 的 body 101 是平面体（`plane_body(101, [0,0,10], [0,0,1])`，mesh 边 `0:1` 沿 `+Y`），与 body 100 平面法向 `+Z` 满足 `dot = 0`（**平行**）→ `(face 100, edge 101)` 现合法，从拒绝组删除（4 → 3 组），函数改名 `distance_refuses_mixed_edge_axis_sub_elements_without_writing`；其余 `edge-axis`/`axis-face`/`face-axis` 保持拒绝；模块注释指向新测试 |
| `crates/cad-app/tests/assembly_distance_edge.rs`（925 → **926** 行） | 同步旧拒绝组：该 fixture 的 edge 200（沿 `+X`，`z = 0`）与 plane 210（法向 `+Z`）满足 `dot = 0`（**平行**）→ `edge-face`/`face-edge` 两项现合法，从拒绝组删除（8 → 6 组），函数改名 `distance_refuses_edge_axis_and_degenerate_edges_without_writing`；`bodies` 列表去掉不再断言的 210；`edge-axis`/`axis-edge`/共线/重合 6 项保持拒绝；fixture 注释更新 |
| `docs/validation-mechanical-ui-r144-distancefaceedge.md`（**新**） | 本文件 |

未改：依赖/`Cargo.lock`/patch；命令名/命令表/语法/`CommandPayload`；前端 TS/TSX 与 i18n
（`draw.kind.mateflip.hint` 未改，见 §7）；`assembly_mate_tests.rs`；`.ymodel` 行结构/
`FORMAT_MINOR`；hole/约束/BOM/loft/导出/状态/前端组件/其它命令；主仓库。

## 2. 公式（`mate_distance.rs` 的 `face_edge_distance_delta` / `face_line_distance_delta`）

输入 `MateRef::Face { anchor: plane_anchor, normal: plane_normal }`（`resolve_mate_ref` 已按
`face.reversed` 翻转法向并归一）与 `MateRef::Edge { anchor: edge_anchor, direction }`（锚点是
边的中点，方向是 `unit(end − start)`），以及 `value: Option<f64>`、`flipped: bool`。

1. 方向分发：`(Face, Edge)` → `dir = +1`；`(Edge, Face)` → `dir = −1`；其它组合 → `None`。
2. `n = normalized(plane_normal)?`；`d = normalized(direction)?`（任一零/非有限 → `None`）。
3. **平行条件**：`if dot(d, n).abs() > 1e-9 { return None; }` —— 边所在直线与平面平行才存在确定
   的边到平面距离。`|dot| ≤ 1e-9` 通过；否则 `None` → `apply_mate` 预检拒绝（见 §3）。
4. `v = value.filter(|v| v.is_finite() && *v >= 0.0)?`。
5. `signed = dot(edge_anchor − plane_anchor, n)`（边锚点在平面法向上的有符号偏移；边平行于
   平面时边上任意点的有符号距离相同，故使用边锚点即可）。
6. `side = if signed < −1e-12 { −1.0 } else { 1.0 }`；`target = if flipped { −side * v } else
   { side * v }`；`shift = target − signed`。
7. `k = dir * (target − signed)`；`delta = Transform3::translation(n * k)` —— **纯平移、无旋转**。
   - **Face 先、Edge 后**（`dir = +1`，移动边组件）：`k = shift = target − signed`；平移边锚点
     沿 `n` 使有符号距离 = target；边方向不变，仍平行于平面。
   - **Edge 先、Face 后**（`dir = −1`，移动平面组件）：`k = −shift = signed − target`；平面锚点
     沿 `n` 平移 `−shift` 使边到平面有符号距离 = target；平面法向不变。
8. 解后 `signed' = signed + k = target`（`|signed'| = v`）；`value = 0` → 边锚点 signed = 0
   （边落在平面上；面先时边锚点落到平面高度，边先时平面移到边锚点高度）。
9. 稳态：`solved_mate_entities` 对 Distance 2 子元素强制 `flipped = false`；当前 `signed =
   side * v = target` 时 `shift = 0` → identity → `transform_is_noop` 跳过 → 无对象更新、无事务、
   无 undo、mate 行不变。
10. `flipped`（MATEFLIP）：`flipped_mate_delta` 先过滤 `value > 0`（零距离无另一侧），再经
    `sub_element_delta(Distance, Some(value), refs, true)` 进入本 helper；当前 `signed = ±v`
    → `side` 取当前符号，`target = −side * v` → 移到另一侧同距离；零距离在预校验即返回 `None`
    → `mateflip.unsupported_reference: the last distance mate has no flipped solution`，零写入。
11. 边是**无限支撑直线**：只使用边中点锚点与 `unit(end − start)`，线段端点不限制距离；边方向
    沿边滑动不改变有符号距离。

## 3. `apply_mate` 校验与 `sub_element_delta` 分发

- `app_assembly.rs`（1000 行）子元素路径：
  - `face_line = (first_face && (second_axis || second_edge)) ||
    ((first_axis || first_edge) && second_face)`（既有 `face_axis` 的泛化：face/axis 与
    face/edge 两方向都包含）。
  - `MateKind::Distance`：`valid = face_face || axis_pair || edge_pair || face_center ||
    face_line`；`degenerate = (axis_pair || edge_pair || face_line) &&
    first_ref.zip(second_ref).is_some_and(|(f, s)| sub_element_delta(kind, value, f, s,
    false).is_none())`。
  - 不平行边的 `(Face, Edge)`/`(Edge, Face)` 在 `sub_element_delta` 返回 `None` → `degenerate`
    → `assembly.mate.distance_reference` 拒绝、零写入；平行边且 `sub_element_delta` 返回 `Some`
    则记录 mate 行。
  - 消息更新为：
    `assembly.mate.distance_reference: a distance mate needs two planar face references, two
    cylindrical/conical axis face references, two linear edge references, a planar face
    reference and an axis parallel to it or a planar face reference and a linear edge
    reference parallel to it, a cylindrical/conical axis or a linear edge reference and a
    spherical centre reference, a planar face reference and a spherical centre reference or
    two spherical centre references with a unique separation direction when applied to
    sub-elements`
    （保留旧子串 `a planar face reference and an axis parallel to it` 与
    `two spherical centre references`；`assembly_distance_face_axis.rs`/`center.rs` 的既有断言
    仍匹配）。
  - 轴+边仍拒（不满足 `face_line`/`face_center`）；球心+球心、平面+球心、轴或边+球心仍合法
    （既有 `face_center` 保留）；面–面/轴–轴/边–边/面–轴不变。
- `assembly_mate.rs::sub_element_delta`（998 行）：
  - normal 分支的 `MateKind::Distance` 块开头先处理
    `if let Some(delta) = mate_distance::face_edge_distance_delta(first, second, value, flipped)
    { return Some(delta); }`。
  - 其后依次为原 `face_or_center_distance_delta` 与 `line_center_pair_distance_delta`；
    Face/Edge 不平行时两者均返回 `None`，再落入原 `(first, second)` 解构（只匹配 Face/Face 或
    Edge/Edge）→ `_ => return None`；Edge/Edge 在 `!is_face` 分支走 `line_pair_distance_delta`
    （r139 行为不变）；Face/Face 面–面逻辑逐字不变。
  - `flag`：`Tangent` 早退；`Concentric` 的 Center+Axis/Axis+Center 分支不受影响；Axis 块
    （r142/r143）不受影响。
  - functions 文档注释更新（face/edge/axis 与 Distance 列表加 planar-face/parallel-edge）。

## 4. 语义边界

| 情形 | 行为 |
|---|---|
| 平面面 + 边，边与平面平行（`\|dot(d, n)\| ≤ 1e-9`），`value ≥ 0` 有限 | 记录 Distance mate；面先移动边组件，边先移动平面组件；仅沿平面法向平移、无旋转；边方向/平面法向不变 |
| 平面面 + 边，边与平面不平行（`\|dot(d, n)\| > 1e-9`） | 预检 `sub_element_delta` 为 `None` → `assembly.mate.distance_reference` 拒绝，零写入 |
| `value = 0` | 边落到平面上（signed = 0）；两顺序均可；`MATEFLIP` 因 `value > 0` 过滤被拒，零写入 |
| `MATEFLIP`（`value > 0`） | 移到另一侧同距离（signed 符号翻转）；后续稳态求解保持新侧、不写回 |
| 稳态 `MATE DISTANCE 5` 再次施加 | `signed = target` → `shift = 0` → identity → 无对象更新/无 undo |
| 幂等/撤销 | 一次事务/一步 undo；翻转后 undo 恢复几何，session 行 `flipped` 元数据不回滚（与既有 Distance 一致） |
| 保存/重开 | `tables/mates.json` 行仍为 kind `distance`、value、flipped、sub_elements 两个键（face 键与 `mesh:edge-vertices:0:1`）；重开按保存侧求解，已在目标侧则无写入 |
| 轴 + 边（双向） | 仍 `assembly.mate.distance_reference` 拒绝（不满足 `face_line`/`face_center`） |
| 平面 + 球心（r140）/ 双球心（r141）/ 轴–球/边–球（r142/r143） | 仍合法且行为不变（既有测试回归） |
| 面–面 / 轴–轴 / 边–边 / 面–轴 Distance | 未改（旧测试回归） |
| 无值/负值/NaN/∞ | 既有 `assembly.mate.invalid_value`（`MATE DISTANCE` 值校验先于子元素检查） |
| 三元素选择 | 既有 `assembly.mate.needs_two_components` |
| schema / minor / 命令 / 前端 | 无变化；`tables/mates.json` 行结构不变（`sub_elements` 仍是两个键） |

## 5. 测试（`crates/cad-app/tests/assembly_distance_face_edge.rs`，727 行）

最小 fixture：plane 100 (`z = 0`，法向 `+Z`)；edge 101（mesh 边 `0:1` 沿 `+X`，`z = 8`，
锚点 `(5, 0, 8)`）；edge 102（沿 `+X`，`z = -4`，锚点 `(5, 0, -4)`）；edge 103（沿 `+Z`，
`z = 3`，锚点 `(0, 0, 5.5)`，不平行）。（face 0 均为面键 `brep:face:0/0`；edge mesh 组件构造与
`assembly_distance_edge.rs` 同构，边中点/方向由网格顶点决定。）

1. `a_plane_edge_distance_moves_the_second_edge_and_flips_and_undoes`：平面先、边后；边锚点
   `z = 8 → 5`，边方向 `+X` 不变且仍平行；仅边组件平移 `(0,0,-3)`、矩阵/scale 不变；平面放置
   不变；`undo_depth + 1`；稳态无写；`MATEFLIP` → `flipped=true`、`z=-5`、signed −5；稳态保持
   −5；翻回 `flipped=false`、`z=5`；第三次翻转 → `z=-5` 后 `UNDO` 恢复 `z=5` 且 session 行
   `flipped` 保持 true；mate 行 kind/value/components/sub_elements 精确断言。
2. `an_edge_plane_distance_moves_the_second_plane_and_flips`：边先、面后；平面锚点
   `z = 0 → 3`（signed 5）；边放置不变（`z = 8`）；仅平面平移 `(0,0,3)`；稳态无写；`MATEFLIP`
   → 平面 `z = 13`（signed −5）；稳态保持 13；翻回 `z = 3`。
3. `a_plane_edge_distance_on_the_negative_side_keeps_that_side_and_flips`：边 102 初始
   signed −4；`MATE DISTANCE 5` 保持负侧为 −5（边锚点 `z = -5`，仅边平移 `(0,0,-1)`，平面不动）；
   `MATEFLIP` → `z = 5`（signed +5）；翻回 −5。
4. `a_zero_plane_edge_distance_puts_the_edge_on_the_plane_and_refuses_mateflip`：两顺序
   `MATE DISTANCE 0`；边锚点/平面锚点重合高度（面先 = 0，边先 = 8），signed = 0；`MATEFLIP`
   报 `mateflip.unsupported_reference: the last distance mate has no flipped solution`、
   `flipped` 保持 false、undo 深度不变、两组件放置不变；稳态 0 距离无写。
5. `distance_refuses_a_non_parallel_edge_without_writing`：拒绝组（2）：平面 + 不平行边（103，
   边 `+Z`，平面法向 `+Z`）、不平行边 + 平面；均 `assembly.mate.distance_reference`、无 mate 行、
   undo 深度不变、每个实体放置不变；随后（同 fixture）平面 + 平行边 101 `MATE DISTANCE 5` 仍
   成功，signed = 5。
6. `a_plane_edge_distance_keeps_the_value_and_element_rejections`：平面 + 平行边选择下
   `MATE DISTANCE` 的 None/−5/NaN/∞ → `assembly.mate.invalid_value` 零写入；三元素 →
   `assembly.mate.needs_two_components` 零写入；两组件放置不变。
7. `a_flipped_plane_edge_distance_survives_reopen_on_the_saved_side`：平面先、边后
   `MATE DISTANCE 5` + `MATEFLIP`（`z = -5`）；`snapshot_document` 后 mates 表行
   `kind = "distance"`、`value = 5.0`、`flipped = true`、`sub_elements =
   ["brep:face:0/0", "mesh:edge-vertices:0:1"]`、`components = [100, 101]`；`install_snapshot`
   重开后行与翻转态保留、边锚点/方向与平面锚点/法向保持、signed = −5；重新选择并求解
   `MATE DISTANCE 5` → `objects` 空、undo 深度不变、仍在 `z = -5`。

## 6. 旧拒绝组同步（grep 核对）

- `grep -rn "distance_reference" crates/cad-app/tests`：命中 `assembly_distance_axis.rs`、
  `assembly_distance_edge.rs`、`assembly_distance_face_axis.rs`、`assembly_distance_face.rs`、
  `assembly_distance_line_center.rs`、`assembly_mate_flip_more.rs`。
  - `assembly_distance_face.rs`：原 `face-edge` 用例（face 100 平面法向 `+Z`，edge 为 body 101
    的 mesh 边 `0:1` 沿 `+Y`，`dot = 0`，**平行**）→ 现合法，已删 1 项（4 → 3），函数改名并
    更新模块注释；其余 `edge-axis`（edge 101 + cylinder 102 轴 `+Z`，组合不支持）、`axis-face`、
    `face-axis`（轴 `+Z` 与平面法向 `+Z`，`dot = 1`，不平行）保持拒绝。
  - `assembly_distance_edge.rs`：原 `edge-face`/`face-edge` 用例（edge 200 沿 `+X` 于 `z = 0`，
    plane 210 法向 `+Z`，`dot = 0`，**平行**）→ 现合法，已删 2 项（8 → 6），函数改名、`bodies`
    去掉 210、fixture 注释更新；其余 `edge-axis`（211 轴 `+Z`）、`axis-edge`、共线/重合 6 项
    保持拒绝。
  - `assembly_distance_face_axis.rs`：拒绝组为不平行轴双向（104 轴 `+Z` 与平面法向 `+Z`）与
    轴+球心双向 → 不涉及 face/edge，保留 4 组。
  - `assembly_distance_line_center.rs`：拒绝组为非平行轴（100 cylinder 轴）+ 平面 103，仍被
    face/axis 不平行分支拒绝（`face_edge` 不匹配 Axis）→ 无需改。
  - `assembly_distance_axis.rs`/`assembly_distance_center.rs`/`assembly_distance_point.rs`：
    无 face/edge 拒绝用例；`center.rs` 断言 `two spherical centre references` 子串在新消息中保留
    → 无需改。
  - `assembly_mate_flip_more.rs`：不可解析的子元素键仍无翻转解 → 无需改。
- `grep -rn "distance_reference" crates/cad-app/src`：仅 `app_assembly.rs` 的新消息（已更新）。
- `assembly_distance_face_edge.rs` 新拒绝组（不平行边双向）由新测试覆盖。

## 7. 边界与风险点

- **平行条件**：`|dot(edge_direction, plane_normal)| ≤ 1e-9`（双方先归一）。不平行边没有确定
  的单一「边所在直线到平面」距离，统一按 `assembly.mate.distance_reference` 拒绝；边界附近
  （`|dot|` 接近 1e-9）的浮点行为沿用该容差。
- **仅平移、无旋转**：两个顺序都只构造 `Transform3::translation`；边方向/平面法向保持；只移动
  用户选择的第二组件（面先移动边组件，边先移动平面组件）。
- **边=支撑线**：边以中点锚点 + 单位方向参与计算，线段端点不参与、不限制距离（与边的方向
  平行移动不改变有符号距离）；与 r139 边–边语义一致。
- **value = 0**：边锚点落在平面上；`MATEFLIP` 对零距离拒绝（`value > 0` 过滤），零写入。
- **旧消息文本**：`assembly.mate.distance_reference` 长消息已更新（追加 face/edge 子句，旧子串
  全部保留）；若隐藏测试按旧完整消息精确断言需同步。
- **`face_line` 变量合并**：`app_assembly.rs` 为保持 1000 行零增长，把 r142 的 `face_axis` 改写为
  `face_line` 并压缩两行文档注释；逻辑等价（face/axis 与 face/edge 并集），非 Distance 分支的
  `same_kind` 仍只含 `face_face || edge_pair`，未放宽其它 mate 类型的校验。
- **i18n hint**：`draw.kind.mateflip.hint` 未列平面–边距离对（任务允许跳过）；本轮无 TS/TSX/i18n
  改动。
- **行数**：`assembly_mate.rs` 998、`app_assembly.rs` 1000、`mate_distance.rs` 370、
  `mate_flip.rs` 133、`transform_is_noop.rs` 423、`cad-domain/src/assembly.rs` 715、新测试
  727、`assembly_distance_face.rs` 803、`assembly_distance_edge.rs` 926，均 ≤1000。
- **未改**：依赖/patch、Cargo.lock、命令/语法/payload、`.ymodel` schema/minor、前端、其它
  机械域模块；`assembly_mate_tests.rs` 未改。
- **需主控注意**：本 lane 无法运行编译；新测试引用的既有 API（`CommandId::MateFlip`、
  `install_snapshot`、`snapshot_document`、`cad_db::TableKind::Mates` 等）均从
  `assembly_distance_face_axis.rs` 原样复制，若类型/可见性有变需以主控编译结果为准。

## 8. 主控验证命令（本 lane 全部 NOT RUN）

```text
cargo fmt --all -- --check
cargo check -p cad-app -p cad-domain --all-targets --locked
cargo test -p cad-app --test assembly_distance_face_edge --locked
cargo test -p cad-app --test assembly_distance_face_axis --locked
cargo test -p cad-app --test assembly_distance_edge --locked
cargo test -p cad-app --test assembly_distance_face --locked
cargo test -p cad-app --test assembly_distance_point --locked
cargo test -p cad-app --test assembly_distance_center --locked
cargo test -p cad-app --test assembly_distance_line_center --locked
cargo test -p cad-app --test assembly_distance_axis --locked
cargo test -p cad-app --lib assembly --locked
cargo clippy -p cad-app -p cad-domain --all-targets --locked -- -D warnings
python3 scripts/check-file-size.py
```

预期（NOT VERIFIED）：`assembly_distance_face_edge` 7 passed（新）；`assembly_distance_face`
既有数量不变（拒绝组 4 → 3，测试数不变）；`assembly_distance_edge` 既有数量不变（拒绝组
8 → 6，测试数不变）；`assembly_distance_face_axis`/`point`/`center`/`line_center`/`axis`
既有数量不变；`assembly` lib 既有数量不变（新 helper 为 crate 内 `pub(crate)`，无新增 lib
单测）。全量测试/前端/构建/其它平台均未运行。

## 9. 证据边界

本 lane 只做源码、测试、注释与文档编辑，并对改动文件运行了 `rustfmt --edition 2021 --check`
（格式化，不改变行为）。**所有测试/编译/检查/门禁为 NOT RUN，NOT VERIFIED**；通过与否以主控
在 Linux 主开发宿主的实际执行为准。本轮无布局/命令/前端/截图探针。
