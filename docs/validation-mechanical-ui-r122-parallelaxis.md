# 机械设计域能力复刻第 122 轮 lane `parallelaxis` 验证文档（2026-12-26）

范围：`MATE PARALLEL` 支持**圆柱/圆锥轴线**（两个 `brep:face:` 子元素解析为
`MateRef::Axis`），`MATEFLIP` 把第二条轴翻到反平行方向；只旋转、不平移。分支
`solidworks/r122-parallelaxis`（基于 main `f0cbb9aac`，含第 121 轮全部工作）。

本 lane 是并行子智能体：**未运行任何 `cargo test`/`cargo build`/`cargo check`/`npm`/
截图命令**；仅对本轮改动 Rust 文件运行了 `rustfmt --edition 2021` 做格式化（不是构建/
测试/门禁）。以下所有验证项均为 **NOT RUN**，由主控合并后执行（见 §9）。

## 1. 改动文件

| 文件 | 内容 |
|---|---|
| `crates/cad-app/src/assembly/assembly_mate.rs` | `sub_element_delta` 的 `Axis/Axis` 分支：在既有 `Concentric` 检查**之前**新增 `MateKind::Parallel` 分支（仅旋转）；`Concentric` 分支逐字未改；函数注释补 `parallel` |
| `crates/cad-app/src/assembly/mate_parallel.rs`（新） | `require_parallel_pair(first, second)`：只接受 Face+Face、Edge+Edge、Axis+Axis；其它组合返回 `assembly.mate.parallel_reference`（CadError::InvalidInput） |
| `crates/cad-app/src/assembly.rs` | 声明/导出 `mate_parallel` 与新 helper；模块注释补子元素平行轴 |
| `crates/cad-app/src/app_assembly.rs` | `apply_mate` 子元素校验链在 `Tangent` 后、通用 `else` 前增加 `Parallel` 分支：`require_parallel_pair(...)?`。仅 +2 行（996 行 ≤ 1000）；整组件 `Parallel` 分支未改；`MATEFLIP` 代码未改（白名单原已含 `(Parallel, _)`） |
| `crates/cad-app/src/assembly/transform_is_noop.rs` | 仅注释：`one_shot` 说明补“平行轴对按 flag 取 ±target，是纯函数/不动点”；整组件 `Parallel` 分支注释说明子元素轴对在上方处理 |
| `crates/cad-domain/src/assembly.rs` | 仅 `MateKind::Parallel` 文档注释；无字段/serde/行结构/schema/minor 变化 |
| `crates/cad-app/src/assembly/assembly_mate_tests.rs` | 旧 `sub_element_delta(Parallel, axis, axis) is_none` 改为 `axis + face`（仍拒绝）；新增 `parallel_axis_mate_rotates_only_and_flips_to_the_antiparallel_target` 单元测试 |
| `crates/cad-app/tests/assembly_concentric_mate.rs` | 旧“圆柱面只被同心接受、Parallel 拒绝”的断言改为同一选择上的 `Coincident` 拒绝（保持轴-面拒绝覆盖） |
| `crates/cad-app/tests/assembly_cone_concentric.rs` | 圆锥轴“非轴类配合拒绝”循环移除 `Parallel`（两个圆锥轴现由 Parallel 接受；新测试覆盖）；保留 `Coincident`/`Perpendicular` 拒绝 |
| `crates/cad-app/tests/assembly_sphere_concentric.rs` | 球心双面 `Parallel` 现按 `assembly.mate.parallel_reference` 断言（`Coincident`/`Perpendicular` 仍按 `assembly.mate.concentric_reference`）；顶部注释同步。文件 1000 行（恰好上限） |
| `crates/cad-app/tests/assembly_parallel_axis.rs`（新，998 行） | 6 个集成测试（见 §8） |
| `crates/cad-ui-core/i18n/en.json` / `zh-CN.json` | 成对更新 `draw.kind.mateflip.hint`：补“轴线平行配合反向轴线 / an axis parallel mate reverses the axis direction”。无 `draw.kind.mate.hint` 键；仓库内无对 hint 精确文本的断言测试；`check-i18n.py` 未运行（NOT RUN） |
| `docs/validation-mechanical-ui-r122-parallelaxis.md`（新） | 本文件 |

未改：依赖/`Cargo.lock`/patch；命令名/命令表/语法/`command_payload`；前端 TS/TSX；
hole/约束/状态投影文件；`.ymodel` 行结构/`FORMAT_MINOR`；`MateRef` 持久化键
（仍是 `brep:face:<shell>/<face>`）。主仓库 `/home/zenglanmu/sources/rust/yacr` 未改。

## 2. 平行轴公式（`sub_element_delta` 的 Axis/Axis 分支）

记 `first = MateRef::Axis { anchor: a1, direction: d1, radius: r1 }`、
`second = MateRef::Axis { anchor: a2, direction: d2, radius: r2 }`；`d1`/`d2` 已由
`resolve_mate_ref` 归一化为世界单位方向。圆柱给 `radius = Some(r)`，圆锥给
`radius = None`；平行公式**不使用 radius**，两者都接受，选择顺序任意（先选者为 first）。

1. 形状守卫：只有 `Some(Axis), Some(Axis)` 进入；`Axis` 与 Face/Edge/Center 混搭
   在 `apply_mate` 已被拒绝，`sub_element_delta` 防御性返回 `None`（保持原有 `_ =>` 路径）。
2. 目标方向：
   `target = if flipped { −d1 } else { d1 }`（`flipped` 即会话行的 `flipped` 标志）。
3. 旋转：`rotation = rotation_between(d2, target)?`。既有 helper 规则：
   - `dot(d2, target) > 1 − 1e-12`（已同向）：identity（幂等）；
   - `dot < −1 + 1e-12`（恰反平行）：取 `cross(d2, helper)` 的确定性垂直轴做 180° 旋转
     （`helper = X` 若 `|d2.x| < 0.9`，否则 `Y`）；
   - 其它：`axis = normalize(cross(d2, target))`，`angle = acos(clamp(dot, -1, 1))`，
     Rodrigues 矩阵。
4. delta：`delta = rotated_about(a2, rotation) = T(a2) · R · T(−a2)`。
   它把 `a2` 固定（第二组件的轴锚点不动），只改变方向；**没有平移分量**，因此两轴可以
   保持原有偏移（不要求同轴/相交），沿轴位置与径向偏移都保持自由。
5. 反向：`flipped=true` 时 target 为 `−d1`，旋转后 `dot(d2', d1) ≈ −1`。

`Concentric` 的 Axis/Axis 分支（同轴对齐、直线平移、轴向滑动保持）逐字未改，只是在
其 `if kind != MateKind::Concentric { return None; }` 检查之前插入了 Parallel 的提前返回。

## 3. 稳态求解与不动点（`solved_mate_entities` / `transform_is_noop`）

- `one_shot` 划分未改：`Parallel` 不在 `Angle/Perpendicular/Distance` 或
  `Tangent && plane-cylinder` 的 one-shot 集合里，因此两子元素 Parallel 稳态直接使用
  `mate.flipped`。
- 不变量：求解后第二轴方向 = target（`d1` 或 `−d1`）。下一遍
  `rotation_between(target, target)` 命中 `cos > 1 − 1e-12` 返回 identity →
  `transform_is_noop` 跳过。两种 flipped 状态都是不动点，不需要 one-shot 特判。
- 链式配合仍由既有 8 遍有界不动点循环处理；每遍只移动第二组件，更新后重新解析子元素。
- 已修好的行重复调用 `MATE PARALLEL`：`has_mate` 按 kind/value/组件集合/`sub_elements`
  去重，solver 无更新 → `CommandOutcome::none()`（`objects` 为空、无事务/undo）。

## 4. `MATE PARALLEL` 合法组合与诊断码（`apply_mate`）

`sub_mode`（两个子元素）时 `require_parallel_pair` 判定：

| 组合 | 结果 |
|---|---|
| Face + Face（两平面） | 接受（既有行为） |
| Edge + Edge（两网格边/可解析边） | 接受（既有行为） |
| Axis + Axis（圆柱/圆锥任意组合，`radius` Some/None 均可，任意选择顺序） | **新增接受** |
| Center + Center、Center + Axis、Center + Face、Axis + Face、Edge + Axis、Face + Edge 等 | 拒绝 `assembly.mate.parallel_reference: a parallel mate needs two planar face references, two linear edge references, or two cylindrical/conical axis face references` |

拒绝在 solver/事务/任何几何写入之前返回；`session.assembly_mates` 不变、undo 深度不变、
实体放置不变。

整组件 `PARALLEL`（无子元素，两个 INSERT）**不变**：仍走 `solved_mate_entities` 的
origin `Parallel` 分支，复制第一组件局部 X（绕世界 Z 旋转第二组件），`flipped` 时取
`−local_x(first)`。`MATE PARALLEL` 建立新行仍固定 `flipped=false`；`sub_elements` 存两个
`brep:face:<shell>/<face>` 键。

## 5. `MATEFLIP`

- `flip_last_mate` 的 kind 白名单原已包含 `(MateKind::Parallel, _)`，未改。
- `Parallel` 不在 `side_flip`（Angle/Perpendicular/Distance）与 `tangent_refs` 预校验
  分支内；直接 `relations[index].flipped = !...`，再用更新后的 relations 调
  `solved_mate_entities`。轴-轴平行翻转 = target `d1` ↔ `−d1`：第一次 flip 后
  `dot(d2', d1) ≈ −1`，第二次 flip 回 `+1`。
- 每次翻转一个事务/一步 undo（`DrawingUndoRecord::entity_only`）；undo 恢复翻转前几何，
  但 `session.assembly_mates` 的 `flipped` 标志保留（与既有 Parallel/Angle/Tangent 翻转
  语义一致；mate 元数据不进 undo 记录）。
- 诊断 `mateflip.applied`：裸命令消息含 `MATEFLIP set the last mate (parallel between
  components ...)` 与 `flipped=true/false`；`MATEFLIP <n>` 消息含
  `MATEFLIP set mate n of total (...)`。`MATEFLIP` 不再有 Parallel 专属拒绝；
  不可解析/退化 refs 仍沿用既有行为（solver 跳过该行，无几何变化，flag 照既有流程）。
- 球心/面-轴混搭的 Parallel 行在 `apply_mate` 阶段已被 `parallel_reference` 拒绝；
  若手工构造此类行，solver 的 Axis/Axis 守卫与 `require_parallel_pair` 语义之外的
  `sub_element_delta` 会返回 `None` 并跳过（既有防御行为）。

## 6. 持久化、schema 与 minor

- `tables/mates.json` 行结构不变：`kind: "parallel"`（已有）、`components`、`value` 缺省、
  `sub_elements: ["brep:face:0/0","brep:face:0/0"]`、`flipped: true`（true 才写）。
- 无新字段、无 schema 版本变化、**无 `FORMAT_MINOR` 提升**、无命令名/语法变化、
  无新 `CommandPayload`。
- 保存/重开：`snapshot_document` → `mates_to_table`（既有 `MateTable` 校验已允许
  Parallel 两子元素键与 `flipped`）→ `install_snapshot` → `mates_from_table` →
  `retain_valid_mates`（两个面键解析回 Axis）→ `apply_mates_to_database` →
  `solved_mate_entities`。flipped 行重开后稳态保持反平行，不再翻回。

## 7. i18n / 前端 / 文档

- 无新命令名/前端按钮/选择过滤；未改任何 TS/TSX。
- i18n 仅成对更新 `draw.kind.mateflip.hint` 一句（英文/简中对应）；未发现按该 hint
  精确文本断言的测试。`scripts/check-i18n.py` 与前端 i18n 契约测试均 **NOT RUN**。
- `draw.kind.mate.hint` 不存在（只有 `draw.kind.mate` 标签），未新增键。
- 本文档是本轮唯一文档改动（未改 `docs/compatibility.md`/release notes 等）。

## 8. 测试

### 新集成测试 `crates/cad-app/tests/assembly_parallel_axis.rs`（全部 **NOT RUN**）

夹具：`Body3d` + `BrepShell`/`BrepSurface::{Cylinder,Cone,Sphere,Plane}` + 一个三角形显示
网格（供 mesh edge 键）；主体 100（圆柱，轴 +Z，锚点原点）、101（圆柱，经
`placement_x(0.6, (10,5,7))` 变换成斜轴）、102/104（圆锥，经 X 轴旋转+平移成斜轴）、
103/105（球面，提供 `Center` 面）；组件夹具 30/31（INSERT，B 旋转 0.5 rad、位于 (5,2)）。
helper：`select`、`parallel`（现有 `MATE PARALLEL` payload）、`mateflip`、
`mateflip_index`、`undo_depth`、`body_axis`、`plane_normal`、`edge_key`、
`edge_direction`、`body_placement`、`assert_same_placement`、`transform_body`。

1. `a_cylinder_axis_parallel_mate_rotates_only_and_undo_restores`：两圆柱轴初始不平行
   → `MATE PARALLEL`（两面）→ `assembly.mate.applied`、行 `kind=parallel, value=None,
   flipped=false`、`sub_elements=[face,face]`；第二轴 `dot≈+1`（同向，由
   `rotation_between` 规则钉住）、第二锚点不变（无平移）、第一组件放置不变；一事务/
   一步 undo；重复命令 `objects.is_empty()` 且行数仍 1、undo 深度不变；undo 恢复第二
   组件原放置且 mate 行保留。
2. `cylinder_and_cone_axes_are_parallel_in_either_order_and_two_cones_too`：
   圆柱→圆锥、圆锥→圆柱、圆锥→圆锥三组；每组 `dot≈+1`、第二锚点不变、第一锚点/放置
   不变、行 `kind=parallel`。
3. `mateflip_reverses_a_parallel_axis_pair_and_undo_keeps_the_flag`：`MATEFLIP` →
   `dot≈−1`、锚点不变、`flipped=true`、undo +1、诊断含 `parallel` 与 `flipped=true`；
   `MATEFLIP 1` → 回 `dot≈+1`、`flipped=false`、诊断含 `mate 1 of 1` 与
   `flipped=false`；再 flip → `−1`；undo → 几何回 `+1` 而 `flipped` 保持 true。
4. `a_flipped_parallel_axis_mate_survives_reopen_and_keeps_the_antiparallel_target`：
   `MATE PARALLEL` + `MATEFLIP` → 快照行 `kind="parallel"`、`flipped=true`、
   `sub_elements=["brep:face:0/0","brep:face:0/0"]`；重开后行/flag/反平行方向/锚点保持；
   重新选择后 `MATE PARALLEL` 为稳态无操作（`objects` 空、undo 深度不变、行数 1）；
   再用 `transform_body` 把第二组件转离反平行后重解，仍回 `dot≈−1`、只绕当前锚点旋转、
   复用原行。
5. `parallel_refuses_sphere_centre_axis_mixed_and_face_axis_references_without_writing`：
   8 组拒绝（Center+Axis、Axis+Center、Axis+Face、Face+Axis、Center+Center、
   Center+Face、Axis+Edge、Face+Edge）全部为
   `assembly.mate.parallel_reference`；mate 行空、undo 深度不变、6 个实体放置逐项不变。
6. `parallel_face_and_edge_sub_elements_still_align`：既有 Face+Face 与 Edge+Edge
   Parallel 仍成功且方向同向。
7. `whole_component_parallel_mate_keeps_its_local_x_behaviour`：整组件 Parallel 仍把
   第二组件局部 X 转到第一组件局部 X、插入点不变、一步 undo、`sub_elements` 为空。

### 修改的既有测试（**NOT RUN**）

- `crates/cad-app/src/assembly/assembly_mate_tests.rs`：新增
  `parallel_axis_mate_rotates_only_and_flips_to_the_antiparallel_target`（轴对 delta
  仅旋转/锚点固定、稳态 identity、翻转 180°/锚点固定）；旧 `Parallel axis/axis is_none`
  同步为 `Parallel axis/face is_none`。
- `crates/cad-app/tests/assembly_concentric_mate.rs`：同心拒绝测试末尾的轴-轴 Parallel
  改为轴-轴 Coincident 仍按 `concentric_reference` 拒绝。
- `crates/cad-app/tests/assembly_cone_concentric.rs`：圆锥轴的非轴类 mate 拒绝循环去掉
  Parallel（圆锥-圆锥由本 lane 新测试覆盖）。
- `crates/cad-app/tests/assembly_sphere_concentric.rs`：球面 Parallel 改为断言
  `assembly.mate.parallel_reference`；球面 Coincident/Perpendicular 保持
  `concentric_reference`。

## 9. 边界（明确未实现 / 未承诺）

- 两轴平行**不要求同轴**：不约束轴向位置、径向偏移、两轴共线；不约束绕轴滚转自由度。
  若两轴已有偏移，平行配合保持偏移量不变（只旋转第二组件）。
- 只移动第二组件；选择顺序决定哪条轴保持不动（first 固定，second 绕自身锚点旋转）。
- 圆锥轴贡献 `radius=None`，平行不使用半径；圆柱/圆锥之间无半径约束。
- 球心（`Center`）无方向：Parallel 不接受球心，中心+轴、中心+中心等均按
  `assembly.mate.parallel_reference` 拒绝；轴+面/边、面+边混搭同样拒绝。
- 反平行退化由既有 `rotation_between` 选确定性垂直轴做 180° 旋转；对平行关系本身没有
  唯一“正确”轴，测试只断言方向 `dot≈−1` 与锚点/无平移，不钉具体矩阵元素。
- 拓扑编辑改变面号会使子元素键失效，沿用既有 `retain_valid_mates`/解析失败跳过语义。
- 无 UI 按钮/选择过滤/面板 hint 改动；命令行走既有 `MATE PARALLEL` 语法。
- i18n hint 只改 `draw.kind.mateflip.hint` 的一处并列描述（两文件成对）；未运行
  `check-i18n.py`/前端测试。

## 10. 主控验证命令（全部 **NOT RUN**）

```bash
# 新集成测试（主目标）
cargo test -p cad-app --test assembly_parallel_axis --locked
# 单元测试（新轴对 delta 测试 + 既有 assembly 单测）
cargo test -p cad-app --lib assembly --locked
# 受影响的既有测试/回归
cargo test -p cad-app --test assembly_concentric_mate --locked
cargo test -p cad-app --test assembly_cone_concentric --locked
cargo test -p cad-app --test assembly_sphere_concentric --locked
cargo test -p cad-app --test assembly_tangent_cylinder --locked
cargo test -p cad-app --test assembly_face_mate --locked
cargo test -p cad-app --test assembly_mate_flip_more --locked
cargo test -p cad-app --test assembly_mateflip_index --locked
cargo test -p cad-app --test assembly_distance_face --locked
cargo test -p cad-app --test assembly_roundtrip --locked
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

## 11. 风险点

1. **未编译验证**：没有运行 `cargo check`/`test`/`clippy`；新 helper、测试夹具与
   `sub_element_delta` 分支按现有类型/签名推断，主控需先跑
   `assembly_parallel_axis` 与 `--lib assembly`。
2. **行数接近上限**：`crates/cad-app/src/app_assembly.rs` 996 行、
   `crates/cad-app/tests/assembly_parallel_axis.rs` 998 行、
   `crates/cad-app/tests/assembly_sphere_concentric.rs` 1000 行（恰限制）；
   后续任何追加行都可能触发 `check-file-size.py`，需要拆分/压缩。
3. **诊断码新增**：`assembly.mate.parallel_reference` 是本轮新码（此前轴/球心拒绝共用
   `assembly.mate.concentric_reference`）；仓库内三个既有测试的断言已同步，若有仓库外
   测试按旧码断言“Parallel 拒绝轴”，需改为新码。旧轴-面 Parallel 拒绝从
   `assembly.mate.reference_mix`/`concentric_reference` 统一为 `parallel_reference`。
4. **测试期望的几何值**：`placement_x` 以行向量矩阵约定实现旋转；测试只断言方向
   `dot≈±1`、锚点不变、放置逐项保持/恢复，不依赖具体旋转矩阵元素。若主控发现某断言
   数值偏差，优先检查 `transform_geometry` 对 `Body3d` placement 的复合方向。
5. **i18n**：仅成对文本更新、无精确文本断言；`check-i18n.py` 未跑。
6. **MATEFLIP 预校验**：Parallel 没有专属预校验；若某手工行在 axis-axis 分支下
   `resolve_mate_ref` 失败，solver 跳过该行并沿用既有“flag 切换、几何不变”行为；
   与既有不可解引用行为一致。
