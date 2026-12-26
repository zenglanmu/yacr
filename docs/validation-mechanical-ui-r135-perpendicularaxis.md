# 机械设计域能力复刻第 135 轮 lane `perpendicularaxis` 验证文档

范围：`MATE PERPENDICULAR` 支持**两个圆柱/圆锥 B-Rep 面轴线**（两个 `brep:face:`
子元素解析为 `MateRef::Axis`），只旋转第二组件使其轴线与第一轴线垂直；`MATEFLIP`
把第二条轴翻到相反的垂直方向（仍保持垂直）。分支
`solidworks/r135-perpendicularaxis`（工作树
`/home/zenglanmu/sources/rust/yacr-worktrees/r135-perpendicularaxis`，基于 main
`af0521ba9`，含第 134 轮全部工作）。

本 lane 是并行子智能体：**未运行任何 `cargo test`/`cargo build`/`cargo check`/
`cargo clippy`/`cargo fmt`/`npm`/截图/门禁脚本命令**；只编辑源码、测试、i18n 与文档，
所有验证由主控统一运行。以下所有验证项均为 **NOT RUN**，运行结论全部 NOT VERIFIED。

## 1. 改动文件

| 文件 | 内容 |
|---|---|
| `crates/cad-app/src/assembly/assembly_mate.rs` | `sub_element_delta` 的 `Axis/Axis` 分支：在既有 `Parallel` 分支之后、`if kind != MateKind::Concentric { return None; }` 之前新增 `Perpendicular` 分支（只旋转，无平移）；`Parallel`/`Concentric` 分支逐字未改；函数与 `MateRef::Axis`/`resolve_mate_ref` 注释补 Perpendicular |
| `crates/cad-app/src/app_assembly.rs` | `apply_mate` 子元素校验链在 `Parallel` 后、通用 `else` 前增加 `else if kind == MateKind::Perpendicular && first_axis && second_axis { ... }` 合法分支（空块 + 注释）；通用 `else` 的 `concentric_reference` 消息补 “or perpendicular mate when both references are axes”；MATEFLIP 文档注释补 axis-pair。仅 +3 行（999 行 ≤ 1000） |
| `crates/cad-app/src/assembly/transform_is_noop.rs` | **仅注释**：`one_shot` 说明补 angle/perpendicular（含两圆柱/圆锥轴线对）为 one-shot，稳态强制 `flipped=false`；求解逻辑未改 |
| `crates/cad-domain/src/assembly.rs` | **仅注释**：`MateKind::Perpendicular` 文档注释补两轴线参考形状、目标方向、只旋转/不平移与 flipped 反向；无字段/serde/schema/minor 变化 |
| `crates/cad-app/src/assembly/assembly_mate_tests.rs` | 新增单元测试 `perpendicular_axis_mate_rotates_only_and_flips_to_the_opposite_perpendicular`（见 §7） |
| `crates/cad-app/tests/assembly_cone_concentric.rs` | 旧“圆锥轴被非轴类配合拒绝”循环移除 `Perpendicular`（两圆锥轴现由 Perpendicular 接受，由新测试覆盖）；保留 `Coincident` 拒绝与 `concentric_reference` 断言 |
| `crates/cad-app/tests/assembly_perpendicular_axis.rs`（新，763 行） | 5 个集成测试（见 §7） |
| `crates/cad-ui-core/i18n/en.json` / `zh-CN.json` | 成对更新 `draw.kind.mateflip.hint`：补“轴线垂直配合反向第二轴线并保持垂直 / an axis perpendicular mate reverses the second axis while staying perpendicular”。键集未变。`check-i18n.py` **NOT RUN** |
| `docs/validation-mechanical-ui-r135-perpendicularaxis.md`（新） | 本文件 |

未改：依赖/`Cargo.lock`/patch；命令名/命令表/语法/`CommandPayload`；前端 TS/TSX；
hole/约束/BOM/loft/导出/状态/前端组件/其它命令；`.ymodel` 行结构/`FORMAT_MINOR`；
`MateRef` 持久化键（仍是 `brep:face:<shell>/<face>`）；主仓库
`/home/zenglanmu/sources/rust/yacr` 未改。未新建 `mate_perpendicular.rs`/未改
`mate_parallel.rs`/未改 `assembly.rs` 模块导出。

## 2. 垂直轴公式（`sub_element_delta` 的 Axis/Axis 分支）

记 `first = MateRef::Axis { anchor: a1, direction: d1, radius: r1 }`、
`second = MateRef::Axis { anchor: a2, direction: d2, radius: r2 }`；`d1`/`d2` 已由
`resolve_mate_ref` 归一化为世界单位方向。圆柱给 `radius = Some(r)`，圆锥给
`radius = None`；垂直公式**不使用 radius**，两者都接受，选择顺序任意（先选者为 first）。

1. 形状守卫：只有 `Some(Axis), Some(Axis)` 进入 `MateRef::Axis` 分支（与 Parallel/
   Concentric 共用同一入口）；`Axis` 与 Face/Edge/Center 混搭在 `apply_mate` 已拒绝，
   `sub_element_delta` 在 `let (Axis, Axis) = (first, second) else { return None; }`
   处防御性返回 `None`。`Perpendicular` 分支位于 `Parallel` 之后、
   `if kind != MateKind::Concentric { return None; }` 之前；其它 kind 仍返回 `None`。
2. 目标方向：
   `target = direction_at_angle(d1, d2, FRAC_PI_2)?`
   `= cos(π/2)·d1 + sin(π/2)·normalize(d2 - dot(d2,d1)·d1)`
   `= normalize(d2 - dot(d2,d1)·d1)`。
   即目标是与 `d1` 成 90°、位于 `d1` 与 `d2` 张成的平面内、并保留 `d2` 一侧的分量。
   `direction_at_angle` 既有规则：
   - 若 `d2` 与 `d1` 不共线：取 `d2` 在 ⟂`d1` 平面上的投影并单位化；
   - 若 `d2` 与 `d1` 共线（投影为零）：取确定性垂直方向
     `normalize(cross(d1, helper))`，`helper = X` 若 `|d1.x| < 0.9`，否则 `Y`
     （对 `d1 = +Z` 得 `+Y`）；
   - 两轴已垂直时：`dot(d2,d1) = 0`，投影就是 `d2` 本身，`target = d2`，
     `rotation_between(d2, d2)` 命中 `cos > 1 - 1e-12` 返回 identity。
3. 翻转：`target = if flipped { -target } else { target }`（`flipped` 即 `MATEFLIP`
   写入会话行的标志）。对已垂直的轴，翻转目标为当前方向的相反方向，仍与 `d1` 垂直。
4. 旋转：`rotation = rotation_between(d2, target)?`。既有 helper 规则：同向 identity；
   恰反向取确定性垂直轴做 180° 旋转；其它用 `normalize(cross(d2, target))` 与
   `acos(clamp(dot,-1,1))` 构造 Rodrigues 矩阵。
5. delta：`delta = rotated_about(a2, rotation) = T(a2)·R·T(-a2)`。它固定 `a2`
   （第二组件的轴锚点不动），只改变方向；**没有平移分量**，因此两轴可以保持原有偏移
   （不要求同轴/相交/共面），沿轴位置与径向偏移都保持自由。

`Parallel` 与 `Concentric` 的 Axis/Axis 分支逐字未改。

## 3. 稳态求解、幂等与 one-shot（`solved_mate_entities` / `transform_is_noop`）

- `transform_is_noop` 的 `one_shot` 划分**未改**：
  `matches!(mate.kind, MateKind::Angle | MateKind::Perpendicular) || Distance ||
  (Tangent && plane-cylinder)`。因此两子元素 `Perpendicular` 在稳态求解中把
  `flipped` 强制为 `false`（one-shot 语义：翻转方向由 `MATEFLIP` 命令执行一次，
  稳态只保持当前所在的一侧）。
- 不变量：求解后第二轴方向 = `target`（未翻转时为最近垂直方向）。下一遍
  `direction_at_angle` 返回当前 `d2` 本身 → `rotation_between` identity →
  `transform_is_noop` 跳过。重复 `MATE PERPENDICULAR` 时 `has_mate` 按
  kind/value/组件集合/`sub_elements` 去重，solver 无更新 →
  `CommandOutcome::none()`（`objects` 为空、无事务/undo 深度不变）。
- `MATEFLIP`：`flipped_mate_delta` 对 `Perpendicular` + 两个子元素解析引用并调用
  `sub_element_delta(kind, value, first_ref, second_ref, true)`；此时注意该函数的
  `flipped` 参数是**一次性镜像标记**（不是旧的会话标志）：它先按当前几何取最近
  90° 目标，再取反，所以已垂直的轴对得到 `target = -当前方向` → 180° 旋转，轴方向
  反向且仍垂直；锚点固定（只旋转）。命令把该 delta 先应用到工作图，再以切换后的
  `relations` 调 `solved_mate_entities`；稳态 `one_shot` 传 `flipped=false`，
  `direction_at_angle(d1, -d2, π/2)` 返回 `-d2` 本身 → identity，结果保持翻转后方向。
  再翻一次：当前方向为 `-d2`，镜像目标回到 `+d2`；锚点不动。每次翻转一事务/一步
  undo（`DrawingUndoRecord::entity_only`）；undo 恢复翻转前几何，但
  `session.assembly_mates` 的 `flipped` 标志保留（与既有 Angle/Perpendicular 翻转
  语义一致；mate 元数据不进 undo 记录）。
- 链式配合仍由既有 8 遍有界不动点循环处理；每遍只移动第二组件，更新后重新解析
  子元素。
- 保存/重开：`snapshot_document` → `mates_to_table`（既有 `MateTable` 校验已允许
  Perpendicular 两子元素键与 `flipped`）→ `install_snapshot` → `mates_from_table` →
  `retain_valid_mates`（两个面键解析回 Axis）→ `apply_mates_to_database` →
  `solved_mate_entities`；`one_shot` 强制 `flipped=false` → 当前已垂直方向为不动点，
  重开后保持垂直与翻转后的轴线方向，不再翻回。

## 4. `MATE PERPENDICULAR` 合法组合与诊断码（`apply_mate`）

`sub_mode`（两个子元素）时校验链顺序为 `Symmetric` → `Concentric` → `Tangent` →
`Parallel` → 新增 `Perpendicular && first_axis && second_axis` 合法分支 → 通用
`else`：

| 组合 | 结果 |
|---|---|
| Face + Face（两平面） | 落通用 `else`，经 `same_kind` 接受（既有行为未改） |
| Edge + Edge（两网格边） | 落通用 `else`，经 `same_kind` 接受（既有行为未改） |
| Axis + Axis（圆柱/圆锥任意组合，`radius` Some/None 均可，任意选择顺序） | **新增接受**（走新增 `else if` 合法分支，跳过通用 `else` 的轴/球心拒绝与 `same_kind` 检查） |
| 轴 + 面（AxisAlignment + Plane，任一顺序） | 落通用 `else` → `first_axis || second_axis` → 拒绝 `assembly.mate.concentric_reference` |
| 轴 + 球心（Axis + Center，任一顺序） | 落通用 `else` → 轴/球心存在 → 拒绝 `assembly.mate.concentric_reference` |
| 球心 + 球心（Center + Center） | 落通用 `else` → 拒绝 `assembly.mate.concentric_reference` |

拒绝消息更新为：
`assembly.mate.concentric_reference: an axis or spherical-centre face reference is
only accepted by a concentric mate, by a parallel or perpendicular mate when both
references are axes, or by a tangent mate against a plane, another spherical face,
a cylindrical face or a conical face`（替换原句 “by a parallel mate when both
references are axes” 为 “by a parallel or perpendicular mate when both references
are axes”；既有测试只断言 `assembly.mate.concentric_reference` 子串，未按完整消息
精确断言）。

拒绝在 solver/事务/任何几何写入之前返回；`session.assembly_mates` 不变、undo 深度
不变、实体放置不变。`assembly.mate.reference_mix` 等其它拒绝不变；整组件
`PERPENDICULAR`（无子元素，两个 INSERT）**不变**，仍走 `solved_mate_entities`
的 origin `Perpendicular` 分支（`local_x_angle_delta(first, second, FRAC_PI_2)`，
绕世界 Z 旋转）。`MATE PERPENDICULAR` 建立新行仍固定 `flipped=false`；
`sub_elements` 存两个 `brep:face:<shell>/<face>` 键。

## 5. `MATEFLIP`

- `flip_last_mate` 的 kind 白名单原已包含 `(MateKind::Perpendicular, _)`，未改。
- `Perpendicular` 在 `side_flip` 分支（Angle/Perpendicular/Distance）经
  `flipped_mate_delta` → 两个子元素 → `sub_element_delta(..., true)`；对本轮新增的
  轴-轴 pair 得到相反垂直方向；`flipped_mate_delta` 用
  `!transform_is_noop(&delta)` 过滤无效翻转，两个已垂直轴之间的 180° 旋转非 noop，
  不会误拒。退化/不可解析引用沿用既有 `mateflip.unsupported_reference` 拒绝。
- 诊断 `mateflip.applied`：裸命令消息含 `perpendicular` 与 `flipped=true/false`；
  `MATEFLIP <n>` 消息含 `mate n of total`。与新测试断言一致。
- undo 语义与既有 Perpendicular/Angle 翻转一致：undo 恢复几何、`flipped` 标志保留。

## 6. 持久化、schema 与 minor

- `tables/mates.json` 行结构不变：`kind: "perpendicular"`（已有）、`components`、
  `value` 缺省、`sub_elements: ["brep:face:<shell>/<face>","brep:face:<shell>/<face>"]`、
  `flipped: true`（true 才按既有序列化写出）。
- 无新字段、无 schema 版本变化、**无 `FORMAT_MINOR` 提升**、无命令名/语法变化、
  无新 `CommandPayload`。
- 保存/重开见 §3 末条；新测试断言重开后 `kind`/`flipped`/方向/锚点保持，且重开稳态
  再执行 `MATE PERPENDICULAR` 无操作（`objects` 空、undo 深度不变、行数 1）。

## 7. 测试

### 新集成测试 `crates/cad-app/tests/assembly_perpendicular_axis.rs`（全部 **NOT RUN**）

夹具（从 `assembly_parallel_axis.rs` 最小复制）：`Body3d` + `BrepShell`/
`BrepSurface::{Cylinder,Cone,Sphere,Plane}` + 一个三角形显示网格；主体 100（圆柱，
轴 +Z，锚点原点）、101（圆柱，经 `placement_x(0.6, (10,5,7))` 变换成斜轴）、
102/104（圆锥，经 X 轴旋转+平移成斜轴）、103/105（球面，提供 `Center` 面）。
helper：`select`、`perpendicular`（`MATE PERPENDICULAR` payload）、`mateflip`、
`mateflip_index`、`undo_depth`、`has_diagnostic`、`applied_message`、`body_axis`、
`body_placement`、`assert_same_placement`、`assert_same_translation`。

1. `a_cylinder_axis_perpendicular_mate_rotates_only_and_undo_restores`：两圆柱轴初始
   不垂直（`|dot| > 1e-6`）→ `MATE PERPENDICULAR`（两面）→
   `assembly.mate.applied`、行 `kind=perpendicular, value=None, flipped=false,
   sub_elements=[face,face]`；第二轴 `|dot(d1,d2)| < 1e-6`，且等于初始 `d2` 在
   ⟂`d1` 平面上的归一化投影（`dot(target, in_plane) ≈ 1`）；第一组件放置不变；
   第二锚点与 placement 平移/缩放不变（只旋转）；一事务/一步 undo；重复命令
   `objects.is_empty()` 且行数仍 1、undo 深度不变；undo 恢复第二组件原放置且
   mate 行保留。
2. `cylinder_and_cone_axes_are_perpendicular_in_either_order_and_two_cones_too`：
   圆柱→圆锥、圆锥→圆柱、圆锥→圆锥三组；每组 `|dot| < 1e-6`、第二锚点不变、
   第一锚点/放置不变、行 `kind=perpendicular`。
3. `mateflip_reverses_a_perpendicular_axis_pair_and_undo_keeps_the_flag`：
   垂直后 `MATEFLIP` → 方向与翻转前 `dot ≈ -1`、仍与第一轴 `|dot| < 1e-6`、锚点
   不变、`flipped=true`、undo 深度 +1、诊断含 `perpendicular` 与 `flipped=true`；
   `MATEFLIP 1` → 回到第一垂直方向（`dot ≈ +1`）、`flipped=false`、诊断含
   `mate 1 of 1` 与 `flipped=false`；再 flip → `dot ≈ -1`；undo → 几何恢复翻转前
   方向而 `flipped` 保持 true。
4. `a_flipped_perpendicular_axis_mate_survives_reopen_and_keeps_the_perpendicular_target`：
   `MATE PERPENDICULAR` + `MATEFLIP` → 快照行 `kind="perpendicular"`、
   `flipped=true`、`sub_elements=["brep:face:0/0","brep:face:0/0"]`、`value` 缺省；
   重开后行/flag/翻转后的垂直方向/锚点保持；重新选择后 `MATE PERPENDICULAR` 为
   稳态无操作（`objects` 空、undo 深度不变、行数 1）。
5. `perpendicular_refuses_axis_mixed_sphere_centre_and_mixed_face_references_without_writing`：
   5 组拒绝（轴+平面面、平面面+轴、轴+球心、球心+轴、球心+球心）全部为
   `assembly.mate.concentric_reference`；mate 行空、undo 深度不变、6 个实体放置
   逐项不变。

### 修改的单元测试 `crates/cad-app/src/assembly/assembly_mate_tests.rs`（**NOT RUN**）

- 新增 `perpendicular_axis_mate_rotates_only_and_flips_to_the_opposite_perpendicular`：
  两轴（`first = +Z`，`second = (0,0.6,0.8)`，`radius=None` 混合）→ 目标为
  `(0,1,0)`（最近垂直方向）、映射后与第一轴 `dot ≈ 0`、第二锚点不动；已垂直轴对
  求 delta 为 identity；`flipped=true` 得到相反方向 `(0,-1,0)` 且仍垂直、锚点不动；
  共线轴对走确定性垂直回退且为单位垂直方向。
- 既有 `a_face_perpendicular_mate_puts_the_second_normal_at_ninety_degrees`
  （Face/Face）与 `flipping_an_angle_or_perpendicular_mirrors_the_second_direction`
  （Face）未改，覆盖既有 Face Perpendicular 路径。

### 修改的既有集成测试（**NOT RUN**）

- `crates/cad-app/tests/assembly_cone_concentric.rs`：
  `concentric_refuses_non_axis_references_and_cone_faces_need_concentric_or_tangent`
  中两圆锥轴的拒绝循环由 `[Coincident, Perpendicular]` 改为仅 `Coincident`
  （Perpendicular 两轴现合法，正向覆盖在新 `assembly_perpendicular_axis.rs`），
  保留 `concentric_reference` 断言。
- `crates/cad-app/tests/assembly_sphere_concentric.rs`：`[Coincident, Perpendicular]`
  两球面（Center/Center）仍按 `concentric_reference` 拒绝，断言无需改。
- `crates/cad-app/tests/assembly_concentric_mate.rs`：仅 Coincident 轴-轴拒绝，
  无 Perpendicular 断言，无需改。
- 既有 Face/Edge Perpendicular（`assembly_mate_flip_more.rs`）、整组件 Perpendicular
  （`assembly_roundtrip` 的 `assembly_roundtrip_perpendicular_and_lock_mates.rs`）、
  Parallel 轴（`assembly_parallel_axis.rs`）、Concentric 轴
  （`assembly_concentric_mate.rs`/`assembly_cone_concentric.rs`）未改。

## 8. i18n / 前端 / 文档

- 无新命令名/前端按钮/选择过滤；未改任何 TS/TSX（TS/TSX 不含中文硬编码的新增）。
- i18n 成对更新 `draw.kind.mateflip.hint` 一句（英文/简中对应），键集不变；
  未发现按该 hint 精确文本断言的测试。`scripts/check-i18n.py` 与前端 i18n 契约测试
  均 **NOT RUN**。
- 本文档是本轮唯一文档改动（未改 `docs/compatibility.md`/release notes 等）。

## 9. 边界（明确未实现 / 未承诺）

- 两轴垂直**不要求相交或共面**：不约束轴向位置、径向偏移、两轴间距；不约束绕轴
  滚转自由度。只旋转第二组件（绕其轴锚点），第一组件不动。
- 选择顺序决定哪条轴保持不动（first 固定，second 绕自身锚点旋转）。
- 圆锥轴贡献 `radius=None`，垂直不使用半径；圆柱/圆锥之间无半径/半角约束。
- 球心（`Center`）无方向：Perpendicular 不接受球心，轴+球心、球心+球心、轴+面等
  混搭按 `assembly.mate.concentric_reference` 拒绝；Face+Face / Edge+Edge 仍按
  既有路径接受。
- 已垂直轴对重复求解为 identity/无写入；`MATEFLIP` 是一次性方向反转，稳态只保持
  当前方向（不记得 flipped 标志，重开仍保持几何方向）；undo 只恢复几何不恢复 flag。
- 两轴共线时目标不是唯一垂直方向，采用 `direction_at_angle` 的确定性回退
  （对 +Z 得 +Y）；测试只断言垂直与单位长度，不钉具体回退向量以外的矩阵元素。
- 拓扑编辑改变面号会使子元素键失效，沿用既有 `retain_valid_mates`/解析失败跳过语义。
- 无 UI 按钮/选择过滤/面板 hint 改动；命令行走既有 `MATE PERPENDICULAR` 语法。

## 10. 主控验证命令（全部 **NOT RUN**）

```bash
# 新集成测试（主目标）
cargo test -p cad-app --test assembly_perpendicular_axis --locked
# 单元测试（新轴对 delta 测试 + 既有 assembly 单测）
cargo test -p cad-app --lib assembly --locked
# 受影响的既有测试/回归
cargo test -p cad-app --test assembly_cone_concentric --locked
cargo test -p cad-app --test assembly_sphere_concentric --locked
cargo test -p cad-app --test assembly_concentric_mate --locked
cargo test -p cad-app --test assembly_parallel_axis --locked
cargo test -p cad-app --test assembly_mate_flip_more --locked
cargo test -p cad-app --test assembly_roundtrip --locked
cargo test -p cad-app --test assembly_face_mate --locked
cargo test -p cad-app --test assembly_tangent_cylinder --locked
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

1. **未编译验证**：没有运行 `cargo check`/`test`/`clippy`/`fmt`；新分支、测试夹具与
   断言按现有类型/签名与并行轴测试推断。主控需先跑
   `assembly_perpendicular_axis` 与 `--lib assembly`。
2. **行数接近上限**：`crates/cad-app/src/app_assembly.rs` 999 行（≤1000）；
   `crates/cad-app/tests/assembly_sphere_concentric.rs` 998 行；
   `crates/cad-app/tests/assembly_parallel_axis.rs` 998 行。后续追加需先压缩/拆分。
3. **空 `else if` 合法分支**：`app_assembly.rs` 新增的
   `else if kind == MateKind::Perpendicular && first_axis && second_axis { /* comment */ }`
   为空块，靠注释说明；若主控 clippy 对空块有额外 lint，可改成
   `require_perpendicular_pair` helper 或把条件并入后续校验（注意会改变行数上限）。
4. **消息文本变化**：`assembly.mate.concentric_reference` 长消息新增
   “or perpendicular mate when both references are axes”；仓库内 grep 无完整消息
   精确断言（仅子串 `assembly.mate.concentric_reference`）。如有外部/隐藏测试按旧
   完整消息断言，需要同步。
5. **既有测试同步**：`assembly_cone_concentric.rs` 原先把两圆锥轴的 Perpendicular
   当拒绝用例（旧行为）；本 lane 改为只测 Coincident，正向覆盖在新文件。若有其它
   未 grep 到的隐藏测试仍断言 Perpendicular 轴对拒绝，会失败——这是本轮有意行为
   变化。
6. **测试期望的几何值**：`placement_x` 以行向量矩阵约定实现旋转；测试只断言方向
   `dot` 阈值、锚点不变、placement 平移/缩放保持/恢复，不依赖具体旋转矩阵元素；
   若主控发现数值偏差，优先检查 `transform_geometry` 对 `Body3d` placement 的复合
   方向与 `direction_at_angle` 的平面符号。
7. **MATEFLIP 预校验**：轴-轴 Perpendicular 依赖 `flipped_mate_delta` 的 180° 旋转
   非 noop；若 `rotation_between` 对反平行轴选择的确定性轴导致矩阵与 identity
   在 1e-9 内巧合，可能被 `transform_is_noop` 误过滤（理论上 180° 旋转 trace=-1，
   不会）；重开/undo 语义已按既有 one-shot 处理写测试。
