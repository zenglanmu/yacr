# 机械设计域能力复刻第 138 轮 lane `distanceaxis` 验证文档

范围：`MATE DISTANCE <value>` 支持**两个圆柱/圆锥 B-Rep 面轴线**（两个 `brep:face:`
子元素解析为 `MateRef::Axis`）：把第二组件**仅平移**到两轴线最短距离 = value 的位置
（保持第二轴当前所在的一侧，异面轴沿公垂线、平行轴沿垂直分离方向），两轴方向不变；
`MATEFLIP` 把第二组件移到第一轴另一侧同距离处。分支
`solidworks/r138-distanceaxis`（工作树
`/home/zenglanmu/sources/rust/yacr-worktrees/r138-distanceaxis`，基于 main
`b17e64e8a`，含第 137 轮全部工作）。

本 lane 是并行子智能体：未运行 `cargo test`/`cargo build`/`cargo check`/`cargo clippy`/
`npm`/截图/门禁脚本；仅对改动文件运行了 `rustfmt --edition 2021 --check`（仅格式，
不构建）。以下所有验证项均为 **NOT RUN**，运行结论全部 NOT VERIFIED。

## 1. 改动文件

| 文件 | 内容 |
|---|---|
| `crates/cad-app/src/assembly/assembly_mate.rs`（950 行） | `sub_element_delta` 的 Axis/Axis 分支新增 `MateKind::Distance`（位于 `Parallel` 分支之前，因此也先于 `if kind != MateKind::Concentric { return None; }`）：仅沿公垂线平移第二组件；`Parallel`/`Perpendicular`/`Angle`/`Concentric` 分支逐字未改；`MateRef::Axis` 注释、`resolve_mate_ref` 注释、`sub_element_delta` 文档注释与 Face/Edge Distance 注释同步 |
| `crates/cad-app/src/app_assembly.rs`（1000 行，恰好 ≤1000） | `apply_mate` 子元素校验：把 `first_axis`/`second_axis`/`first_center`/`second_center` 四个 `matches!` 定义移到 Distance 校验之前；`MateKind::Distance` 合法 = `(face && face) \|\| (first_axis && second_axis)`，且双轴对先试算 `sub_element_delta(..., false)`，返回 `None`（平行轴线共用一条直线、无唯一分离方向）同样按 `assembly.mate.distance_reference` 拒绝；Distance 分支改为校验链的第一个 `if`（`else if Symmetric …` 顺延），双轴对不再落入后续通用 `else` 的轴拒绝；消息更新为 `assembly.mate.distance_reference: a distance mate needs two planar face references or two cylindrical/conical axis face references with a unique separation direction when applied to sub-elements`；import 加 `sub_element_delta` |
| `crates/cad-app/src/assembly/transform_is_noop.rs`（416 行） | **仅注释**：`one_shot` 说明补 `axis/axis` distance（2 子元素 `Distance` 属 one-shot，稳态强制 `flipped=false`，保持当前侧）；求解逻辑未改 |
| `crates/cad-domain/src/assembly.rs`（691 行） | **仅注释**：`MateKind::Distance` 文档补两轴线对参考形状、当前侧与仅平移；无字段/serde/schema/minor 变化 |
| `crates/cad-app/tests/assembly_distance_axis.rs`（新，997 行） | 8 个集成测试（见 §7） |
| `docs/validation-mechanical-ui-r138-distanceaxis.md`（新） | 本文件 |

未改：依赖/`Cargo.lock`/patch；命令名/命令表/语法/`CommandPayload`；前端 TS/TSX 与
i18n（`draw.kind.mateflip.hint` 未改；现有 hint 为通用 distance 描述，风险见 §12）；
`mate_flip.rs`（复用既有 `Distance if sub_elements.len() == 2` 分支，未改；其文档注释
仍写 “two planar B-rep faces”，属已知文档陈旧，见 §12）；`assembly_mate_tests.rs`；
`.ymodel` 行结构/`FORMAT_MINOR`；hole/约束/BOM/loft/导出/状态/前端组件/其它命令；
主仓库 `/home/zenglanmu/sources/rust/yacr` 未改。

## 2. 两轴距离公式（`sub_element_delta` 的 Axis/Axis 分支）

记 `first = MateRef::Axis { anchor: a1, direction: d1raw }`、
`second = MateRef::Axis { anchor: a2, direction: d2raw }`；解析自圆柱/圆锥面时
`resolve_mate_ref` 已给出世界单位方向，分支内仍再次归一化：

1. `value = value.filter(|v| v.is_finite() && *v >= 0.0)?`（与面–面 Distance 相同）；
   `d1 = normalized(d1raw)?`、`d2 = normalized(d2raw)?`。
2. 方向 `n`：
   - 非平行轴线（`|cross(d1,d2)| > 1e-12`）：
     `n = normalized(cross(d1, d2))` —— 两异面直线公垂线方向；
   - 平行/反平行轴线（`normalized(cross(d1,d2)) == None`）：
     `offset = a2 − a1`、`along = dot(offset, d1)`、
     `n = normalized(offset − d1·along)?` —— 两平行轴线的垂直分离方向；
   - 若平行且 `offset − d1·along ≈ 0`（两轴线重合：例如锚点相同，或锚点在同一轴线
     的延长线上）→ `normalized(...)` 返回 `None` → 本函数返回 `None`；`apply_mate`
     预校验按 `assembly.mate.distance_reference` 拒绝、零写入（见 §5）。
3. `signed = dot(a2 − a1, n)`。异面时 `|signed| = |(a2−a1)·n| = 两轴线最短距离`；
   平行时 `n` 取当前分离方向，故 `signed = +|垂直分离|`（`side` 恒为 +1，n 的符号
   跟随分离方向；翻转后 n 反向，`signed` 仍为正值）。
4. `side = if signed < -1e-12 { -1.0 } else { 1.0 }`；
   `target_signed = if flipped { −side * value } else { side * value }`；
   `shift = target_signed − signed`。
5. delta：`Transform3::translation(n * shift)`，**只有平移、没有旋转**；两轴方向保持
   不变（`d1`/`d2` 不变），因此异面轴平移后仍异面、平行轴平移后仍平行。
   解后 `dot(a2' − a1, n) = target_signed`，`|a2' − a1|` 沿 n 的分量绝对值 = value：
   - 异面：`|(a2'−a1)·(d1×d2)| / |d1×d2| = |target_signed| = value` ✓
   - 平行：第二轴到第一轴线的垂直距离 `= |target_signed| = value` ✓
6. 不旋转意味着第二组件的轴向位置（沿轴滑动）不约束、第一组件不动；选择顺序决定
   哪条轴保持不动（first 固定，second 平移）。

与面–面 Distance 逐字同构（同样的 value 校验、`signed`/`side`/`target_signed`/
`shift` 公式与 `flipped` 语义），差别只在 n 取公垂线/垂直分离方向且不旋转。

## 3. 稳态求解、幂等与翻转（`solved_mate_entities` / `transform_is_noop` / `mate_flip`）

- `transform_is_noop` 的 `one_shot` 已包含 `mate.kind == MateKind::Distance`（未改）：
  两个子元素的 Distance（面–面或轴–轴）在稳态求解中强制 `flipped = false`，保持当前
  几何所在的一侧。`MATEFLIP` 命令自己施加一次性翻转 delta。
- **幂等**：
  - 未翻转稳态：当前已解到 `|signed| = value` 时，`target_signed = side*value` 与当前
    `signed` 同值（异面时 `side = sign(signed)`；平行时 `signed = +|sep|`、`side=+1`），
    `shift = 0` → identity（`transform_is_noop` 容差 1e-9）→ 无更新、无事务、`objects`
    为空、undo 深度不变、mate 行去重（`has_mate`）。
  - 翻转后稳态：`MATEFLIP` 把 second 移到另一侧（异面 `signed = −side*value`，平行
    锚点跨到第一轴另一侧），下一遍稳态求解取当前几何的 `side`，`target_signed` 等于
    当前 `signed` → identity，**不会翻回去**；`flipped` 只记录一次性侧移。
- **MATEFLIP**：
  - `flip_last_mate` 白名单（既有 `(MateKind::Distance, _)`）与 `side_flip` 分支
    （Angle/Perpendicular/Distance）未改；`flipped_mate_delta` 的
    `MateKind::Distance if mate.sub_elements.len() == 2` 分支已存在，对轴–轴同样
    解析两个 `brep:face:` 引用后调用 `sub_element_delta(Distance, Some(value),
    first_ref, second_ref, true)`，得到反向侧平移；`value > 0` 过滤（0 距离无另一侧，
    见 §4）；`!transform_is_noop(&delta)` 过滤无效翻转。
  - 命令在切换 session flag 前预校验该 delta；成功后把 delta 应用到工作图，再以切换
    后的 `relations` 跑 `solved_mate_entities`（稳态 `flipped=false` 保持新侧）。
    每次翻转一事务/一步 undo（`DrawingUndoRecord::entity_only`）；undo 恢复翻转前几何，
    但 `session.assembly_mates` 的 `flipped` 标志保留（mate 元数据不进 undo 记录）。
  - 退化/不可解析引用：`flipped_mate_delta` 返回 `None` → 命令在切换 flag 前返回
    `mateflip.unsupported_reference: the last distance mate has no flipped solution`，
    零写入（几何、flag、undo 深度、mate 行数不变）。
- 一条事务/一步 undo（创建时由 `apply_mate` 的 `DrawingUndoRecord::entity_only` 完成）。
- 保存/重开：`snapshot_document` → `mates_to_table`（既有 `MateTable` 允许 Distance +
  两子元素键 + value ≥0 + flipped）→ `install_snapshot` → `mates_from_table` →
  `retain_valid_mates`（两个面键解析回 Axis）→ `apply_mates_to_database` →
  `solved_mate_entities`（one-shot 用 `flipped=false`，保持保存侧）；重开后保持距离、
  翻转侧、轴方向与锚点，无写入。

## 4. value = 0

- 轴–轴 Distance 0：`side*0 = 0`；未翻转时 `target_signed = 0`，`shift = −signed`，
  第二轴平移到与第一轴相交/重合处（平行轴：`|sep| = 0` → 轴线重合；异面轴：
  `|signed| = 0` → 两轴相交）。
- `flipped=true` 对 value=0：`target_signed = −side*0 = 0`，与未翻转相同；但
  `flipped_mate_delta` 以 `value.filter(|v| v.is_finite() && *v > 0.0)?` 先过滤，
  `MATEFLIP` 预校验返回 `None` → `mateflip.unsupported_reference: the last distance
  mate has no flipped solution`，零写入。与面–面 Distance 对 value=0 的行为一致
  （测试 `assembly_distance_face.rs` 的 `zero_face_distance_mate_rejects_mateflip`）。

## 5. `apply_mate` 合法组合与诊断码

值校验（既有、未改，`app_assembly.rs` 约 116–123 行）：
`(MateKind::Distance, Some(value)) if value.is_finite() && value >= 0.0 => Some(value)`；
`(MateKind::Distance, _)`（无值/负值/NaN/∞）→ `CadError::InvalidInput`
`assembly.mate.invalid_value: a distance mate needs a finite, non-negative value`，
发生在任何写入之前。

`sub_mode`（两个子元素）校验链顺序：**`Distance`（新增首位）→ `Symmetric` →
`Concentric` → `Tangent` → `Parallel` → `Angle|Perpendicular && axis && axis` →
通用 `else`**：

| 组合 | 结果 |
|---|---|
| Face + Face（两平面） | 接受（既有面–面 Distance 路径未改） |
| Axis + Axis（圆柱/圆锥任意组合，`radius` Some/None 均可，任意选择顺序） | **新增接受**：`(first_axis && second_axis)`；再以 `sub_element_delta(..., false)` 预校验，返回 `Some(delta)` 才继续，否则同码拒绝（见下） |
| 轴 + 面 / 面 + 轴 | 拒绝 `assembly.mate.distance_reference` |
| 轴 + 球心 / 球心 + 轴 | 拒绝 `assembly.mate.distance_reference` |
| 球心 + 球心 | 拒绝 `assembly.mate.distance_reference` |
| 两条平行轴线共用一条直线（锚点相同，或锚点差沿第一轴方向、垂直分离 ≈ 0） | 拒绝 `assembly.mate.distance_reference`（无唯一分离方向；预校验 `sub_element_delta` 返回 `None`） |
| 边/面+边/边+边等 | 拒绝 `assembly.mate.distance_reference`（`is_face` 检查，消息同码） |

拒绝消息（更新）：
`assembly.mate.distance_reference: a distance mate needs two planar face references or
two cylindrical/conical axis face references with a unique separation direction when
applied to sub-elements`。

被接受的双轴 Distance 建立新行：`kind = distance`、`value = Some(value)`、
`sub_elements = [brep:face:<shell>/<face>, brep:face:<shell>/<face>]`、`flipped = false`；
随后 `solved_mate_entities` 平移第二组件，一个事务/一步 undo。
整组件 Distance（无子元素，两个 INSERT）**不变**（`distance_translation`，沿组件
插入点方向）；Face/Edge Coincident/Parallel/Angle/Perpendicular、Concentric、
Tangent、Symmetric 的校验与求解分支逐字未变。

## 6. 持久化、schema 与 minor

- `tables/mates.json` 行结构不变：`kind: "distance"`（已有）、`components`、
  `value`（既有距离数值）、`sub_elements: ["brep:face:<shell>/<face>",
  "brep:face:<shell>/<face>"]`、`flipped: true`（true 才按既有序列化写出）。
- 无新字段、无 schema 版本变化、**无 `FORMAT_MINOR` 提升**、无命令名/语法变化、
  无新 `CommandPayload`、无前端/TS/TSX 改动。
- 保存/重开见 §3 末条；新测试断言重开后 `kind`/`value`/`flipped`/锚点/轴方向保持，
  且重开稳态再执行 `MATE DISTANCE 5` 无操作（`objects` 空、undo 深度不变、行数 1、
  `flipped` 仍为 true）。

## 7. 测试（全部 **NOT RUN**）

### 新集成测试 `crates/cad-app/tests/assembly_distance_axis.rs`（8 项）

夹具（最小复制 `assembly_distance_face.rs` / `assembly_perpendicular_axis.rs`）：
`Body3d` + `BrepShell`/`BrepSurface::{Cylinder,Cone,Sphere,Plane}` + 一个三角形显示
网格；组件 100（圆柱 Z 过原点）、101（圆柱 Z 过 (8,0,0)，平行分离 8）、102（圆柱 X
过 (0,4,0)，异面距离 4 沿 +Y）、103/104/105（圆锥：Z@(8,0,0)、Z@原点、X@(0,4,0)）、
106（圆柱 Z@原点，与 100 轴线重合）、107（圆柱 Z@(0,0,6)，与 100 同线不同锚点）、
109/110（两个球面，提供 `Center` 引用）；每个圆柱/圆锥的 face 0 为轴线面、face 1
为平面面（`brep:face:0/0` / `brep:face:0/1`）。helper：`select`、`mate`/`distance`、
`mateflip`、`undo`、`body_axis`、`body_placement`、`assert_same_placement`、
`assert_same_matrix`、`line_distance`、`assert_axis_distance`、`approx`/`approx_point`。

1. `parallel_cylinder_axes_distance_moves_only_the_second_along_the_separation`：
   平行圆柱轴分离 8 → `MATE DISTANCE 5` → `assembly.mate.applied`、行
   `kind=distance, value=Some(5.0), flipped=false, sub_elements=[face,face]`；第二轴
   锚点 (8,0,0) → (5,0,0)、两轴垂直距离 = 5、第二轴方向不变、placement 矩阵不变且
   平移增量 (−3,0,0)、第一组件放置不变；一事务/一步 undo；重复 `MATE DISTANCE 5`
   `objects` 空、行数 1、undo 深度不变；`MATEFLIP` → 锚点 x=−5、距离仍 5、`flipped=true`、
   诊断含 `flipped=true`；稳态再求解仍 x=−5 无写入；再翻 → x=5、`flipped=false`；
   第三次翻 → x=−5；undo → 几何回 x=5 而 `flipped` 保留 true。
2. `skew_cylinder_axes_distance_moves_along_the_common_perpendicular_only`：
   轴 Z 过原点与轴 X 过 (0,4,0)（公垂线 +Y，初始 4）→ `MATE DISTANCE 2` → 仅 Y 坐标
   变（锚点 (0,2,0)）、方向不变、用公式
   `|(a2'−a1)·(d1×d2)| / |d1×d2| = 2` 断言、仍异面、placement 平移增量 (0,−2,0)、
   rotation 矩阵不变、第一组件不变；`MATEFLIP` → 沿 +Y signed = −2、锚点 y=−2、距离仍 2；
   稳态保持 y=−2；再翻回 y=2、再翻 + undo 恢复 y=2 且 flag 保留 true。
3. `cylinder_and_cone_axis_pairs_support_distance_in_either_order`：圆柱→圆锥
   (100,103)、圆锥→圆柱 (104,101)、圆锥→圆锥 (104,103) 各 `MATE DISTANCE 5`；
   第二锚点 → (5,0,0)、方向不变、轴距 5、第一锚点/放置不变、一步 undo、行 value=5。
4. `cone_axes_skew_distance_moves_along_the_common_perpendicular`：圆锥 (104) 与斜
   圆锥 (105) → `MATE DISTANCE 2`：沿公垂线 +Y signed=2、锚点 (0,2,0)、仍异面、
   第一圆锥不动。
5. `zero_axis_distance_coincides_or_intersects_and_refuses_mateflip`：平行轴分离 8 →
   `MATE DISTANCE 0` → 两轴重合（垂直距离 0、锚点相同）、第一组件不变；`MATEFLIP`
   → `mateflip.unsupported_reference: the last distance mate has no flipped solution`、
   `flipped` 仍 false、undo 深度不变、第二组件不变；异面轴距离 4 → `MATE DISTANCE 0`
   → 轴距 0（相交）且 `(a2−a1)·n = 0`。
6. `distance_refuses_face_axis_axis_center_center_center_and_degenerate_axes_without_writing`：
   8 组拒绝——平面(100 face 1)+轴(101 face 0)、轴+平面、轴+球心、球心+轴、球心+球心、
   (100,106) 平行同线重合、(100,107) 平行共线不同锚点、(106,100) 反向同线重合；
   均 `assembly.mate.distance_reference`，mate 行空、undo 深度不变、7 个实体放置逐项不变。
7. `distance_keeps_the_value_and_element_rejections`：`MATE DISTANCE` 无值/负值/NaN/∞
   → `assembly.mate.invalid_value`，零写入；3 个子元素 → `assembly.mate.needs_two_components`，
   零写入。
8. `a_flipped_axis_distance_mate_survives_reopen_on_the_saved_side`：
   `MATE DISTANCE 5` + `MATEFLIP`（锚点 x=−5、`flipped=true`）→ 快照行
   `kind="distance"`、`value=5.0`、`flipped=true`、
   `sub_elements=["brep:face:0/0","brep:face:0/0"]`、`components=[100,101]`；重开后行/
   value/flag/锚点 x=−5/轴方向保持；重新选择后 `MATE DISTANCE 5` 为稳态无操作
   （`objects` 空、undo 深度不变、行数 1、仍 x=−5、flag true）。

### 既有测试/断言同步

- `crates/cad-app/tests/assembly_distance_face.rs` 的
  `distance_refuses_non_face_sub_elements_without_writing` 仍包含 `axis-face` 与
  `face-axis` 拒绝用例（均 2 子元素且一边为圆柱面）：新规则下仍被拒，断言只检查
  消息含 `assembly.mate.distance_reference` 子串，**无需修改**。
- grep 全仓 `distance_reference`：除上述测试外，只有 `app_assembly.rs` 消息与被本
  文档取代的旧验证文档（r120）提及；无精确全消息断言需要同步。
- `assembly_mate_flip_more.rs` 的 sub-element Distance 翻转拒绝用例（面键无法解析）
  仍走 `flipped_mate_delta` 解析失败路径，未改。
- 其它既有回归：`assembly_distance_face.rs`（面–面 Distance）、
  `assembly_parallel_axis.rs`、`assembly_perpendicular_axis.rs`、
  `assembly_angle_axis.rs`、`assembly_concentric_mate.rs`、`assembly_cone_concentric.rs`、
  `assembly_sphere_concentric.rs`、`assembly_mate_flip_more.rs`、
  `assembly_mateflip_index.rs`、`assembly_roundtrip*.rs`、整组件 Distance 用例
  （`assembly_roundtrip` 等）预期不变；均 **NOT RUN**。
- 未新增/修改 `assembly_mate_tests.rs` 单元测试（本 lane 由集成测试覆盖公式与 UI/
  持久化全链）。

## 8. i18n / 前端 / 文档

- 无新命令名/命令表/语法/前端按钮/选择过滤；未改任何 TS/TSX，无新增中文硬编码。
- i18n 未改（`draw.kind.mateflip.hint` 现有文案为通用距离翻侧描述，不含“两轴”专门
  字样；本 lane 选择不改以降低风险，见 §12）。`scripts/check-i18n.py` **NOT RUN**。
- 本文档是本轮唯一文档改动（未改 `docs/compatibility.md`/release notes/handoff 等）。

## 9. 边界（明确未实现 / 未承诺）

- 只约束两轴线的**最短距离**（异面 = 公垂线方向的距离；平行 = 垂直分离距离）；不约束
  两轴方向（保持原方向，不旋转）、不约束轴向位置（沿轴滑动自由）、不约束绕轴滚转。
- 选择顺序决定哪条轴保持不动（first 固定，second 平移）。
- 平行轴的“侧”以当前分离方向定义（`n` 随分离方向，`signed` 恒正）；`MATEFLIP` 把
  第二轴移到第一轴另一侧（锚点关于第一轴线镜像的平移，轴线垂直距离仍 = value）。
- 异面轴的 `n = normalized(cross(d1,d2))`；`flipped` 时 `signed` 符号翻转（沿固定 n）。
- 轴线重合（平行且垂直分离 ≈0）无唯一方向：`apply_mate` 预校验拒绝
  `assembly.mate.distance_reference`，零写入；直接调用 `sub_element_delta` 返回 `None`。
- 两轴相交（距离 0）是合法解：`MATE DISTANCE 0` 把锚点移到交线位置；`MATEFLIP` 对
  value=0 拒绝（与面–面 Distance 一致）。
- 轴 + 面、轴 + 球心、球心 + 球心、面 + 边、边 + 边等仍需其它配合或拒绝
  `assembly.mate.distance_reference`；面–面 Distance 保持既有行为。
- 球面 `Center` 不参与 Distance（无 `Center–Center` 距离分支）；整组件 Distance
  （两个 INSERT）保持既有 `distance_translation` 行为。
- 圆锥轴不带半径/半角约束（与 Parallel/Perpendicular/Angle/Concentric 轴一致）。
- 拓扑编辑改变面号会使子元素键失效，沿用既有 `retain_valid_mates`/解析失败跳过语义。
- 无 UI 按钮/选择过滤/面板 hint 改动；命令行走既有 `MATE DISTANCE <value>` 语法。

## 10. 主控验证命令（全部 **NOT RUN**）

```bash
# 新集成测试（主目标）
cargo test -p cad-app --test assembly_distance_axis --locked
# 受影响的既有测试/回归
cargo test -p cad-app --test assembly_distance_face --locked
cargo test -p cad-app --test assembly_mate_flip_more --locked
cargo test -p cad-app --test assembly_mateflip_index --locked
cargo test -p cad-app --test assembly_parallel_axis --locked
cargo test -p cad-app --test assembly_perpendicular_axis --locked
cargo test -p cad-app --test assembly_angle_axis --locked
cargo test -p cad-app --test assembly_concentric_mate --locked
cargo test -p cad-app --test assembly_cone_concentric --locked
cargo test -p cad-app --test assembly_sphere_concentric --locked
cargo test -p cad-app --test assembly_roundtrip --locked
cargo test -p cad-app --lib assembly --locked
# 静态/格式/门禁
cargo fmt --all -- --check
cargo clippy -p cad-app -p cad-domain -p cad-ui-core --all-targets --locked -- -D warnings
python3 scripts/check-file-size.py
python3 scripts/check-file-naming.py
python3 scripts/check-i18n.py
python3 scripts/check-command-docs.py
git diff --check
```

以上均 **NOT RUN**；结果由主控在合并/验证阶段填入。

## 11. 已做的唯一检查

- 对 5 个改动/新增 Rust 文件运行 `rustfmt --edition 2021 --check`（仅格式检查，不构建、
  不运行测试）：无差异（通过）。
- 行数：`crates/cad-app/src/app_assembly.rs` **1000**（恰好 ≤1000，门禁允许等于上限）；
  `assembly_mate.rs` 950；`transform_is_noop.rs` 416；`cad-domain/src/assembly.rs` 691；
  新测试 `assembly_distance_axis.rs` 997。

## 12. 风险点

1. **未编译验证**：未运行 `cargo check`/`test`/`clippy`；新分支、测试夹具与断言按
   现有类型/签名与 r135/r136 轴测试推断。主控需先跑 `assembly_distance_axis` 与
   `assembly_distance_face`。
2. **行数余量**：`app_assembly.rs` 恰好 1000 行（上限），后续任何追加必须先压缩；
   `assembly_distance_axis.rs` 997 行。`app_assembly.rs` 的 Distance 校验块已压缩为
   17 行以守住上限。
3. **`MATEFLIP` 白名单与注释**：`mate_flip.rs` 未改，其 `flipped_mate_delta` 文档
   注释仍写 “two planar B-rep faces”（本 lane 的改动文件清单未包含 `mate_flip.rs`，
   故未改注释）；逻辑对两轴对通用。`draw.kind.mateflip.hint` 也未改。
4. **消息文本变化**：`assembly.mate.distance_reference` 长消息更新；仓库内旧测试只
   断言子串 `assembly.mate.distance_reference`。若隐藏测试按旧完整消息断言需同步。
5. **退化预校验**：`apply_mate` 在记录 mate 行前显式调用
   `sub_element_delta(Distance, value, first_ref, second_ref, false)` 检测平行同线
   退化（无唯一方向），拒绝消息复用 `assembly.mate.distance_reference`。主控可确认
   是否希望为退化情形单独分码；当前按任务说明“写清并测试”统一到该码。
6. **数值几何**：测试用 `approx`（1e-9）断言锚点/轴距/placement 平移增量；对平行轴
   翻转后的稳态依赖 `n` 重新归一化，与 face/angle one-shot 同一数值路径。若主控发现
   稳态写入（非 no-op），检查 `normalized(cross(d1,d2))` 平行判定阈值（1e-12）与
   `transform_is_noop` 的 1e-9 容差。
7. **`transform_is_noop.rs` 注释**：`one_shot` 说明仅改注释并折行；未改任何求解
   分支。若主控 `cargo fmt` 对该注释后的续行有不同折行，不影响语义。
