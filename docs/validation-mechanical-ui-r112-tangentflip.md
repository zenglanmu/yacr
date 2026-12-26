# 第 112 轮机械设计域：`MATEFLIP` 支持 `TANGENT`（圆柱–平面换侧；圆柱–圆柱外切↔内切）

分支：`solidworks/r112-tangentflip`（工作树
`/home/zenglanmu/sources/rust/yacr-worktrees/r112-tangentflip`，基于 main
`ac48d9674`，含第 111 轮全部工作）。

**本 lane 的测试、编译、clippy、fmt、前端测试/构建/tsc、截图与其余门禁脚本全部
NOT RUN**：只编辑了源码、测试与文档，所有验证由主控统一运行。

## 范围与证据边界

- `MATEFLIP` 现在可翻转最后一条 `TANGENT` 配合：圆柱–平面（任一选择顺序）移
  到平面另一侧；圆柱–圆柱在外切与内切之间切换。圆锥（轴无半径）、等半径两圆柱
  的内切退化、无法解析的引用仍被拒绝且零写入。
- 无 schema / `.ymodel` minor / 持久化字段 / `MateKind` / `CommandId` /
  `CommandPayload` 变更：`MateRow.flipped`（第 96 轮已有，false 省略、true 往返）
  直接复用；`cad-domain/src/assembly.rs` 只更新了 `Tangent` 与 `flipped` 的文档
  注释，未改行结构或持久化校验。
- 不新增依赖、不改 Cargo patch；不新增命令/语法/前端逻辑。i18n 只同步
  `draw.kind.mateflip.hint` 的 en / zh-CN 两个值（原文本仍写着只支持 parallel 与
  面/边 coincident，本轮更新为也包含 concentric 与 tangent）；键集、标签计数与
  摘要不变。
- 契约测试是合成的 `DrawingDatabaseBuilder` B-Rep 夹具（圆柱/圆锥/平面面），
  无真实 GPU / 渲染 / 真机 / GUI 交互证据；运行事实全部 NOT VERIFIED，等待主控
  运行。

## 语义

### 圆柱–平面（`MateRef::Face` + `MateRef::Axis`，两种顺序）

`signed = dot(axis_anchor - plane_anchor, plane_normal)`（Axis+Face 顺序用旋转后
的平面法向 `target`），`target_distance(signed, r) = signed < -1e-12 ? -r : r`。

| `flipped` | 目标侧 | 结果 |
|---|---|---|
| `false` | 当前侧（既有行为） | `wanted = target_distance(signed, r)` |
| `true` | 另一侧 | `wanted = -target_distance(signed, r)` |

- 轴方向仍转到与平面平行（`projected_perpendicular` + `rotation_between`，
  含确定性回退）；沿平面内滑动与轴向滑动保留（只改带符号距离目标）。
- 两种顺序都移动**第二个**引用所在组件：Face+Axis 移动圆柱，Axis+Face 移动
  平面（平移 `normal * (wanted - signed)` 或 `target * (signed - wanted)`，与既有
  符号约定一致）。

### 圆柱–圆柱（`MateRef::Axis` + `MateRef::Axis`，两侧 `radius: Some`）

两轴先平行对齐（第二轴绕自身 anchor 转到第一轴方向）；径向方向取当前两轴
anchor 连线的垂直分量（退化时用确定性 `perpendicular_to` 回退），轴向位置保留。

| `flipped` | 轴距目标 | 结果 |
|---|---|---|
| `false` | `r1 + r2` | 外切（既有行为） |
| `true` | `|r1 - r2|` | 内切（小圆柱轴心到大圆柱轴心距离差），径向方向与当前一致 |

- 等半径（`|r1 - r2| <= 1e-12`）的内切退化为同轴（两圆柱实体重合），选择
  **返回 `None`（不可解）**，不提供“同轴内切”别名；`MATEFLIP` 在切换标志前以
  `mateflip.tangent_unsupported` 拒绝（零写入）。
- 圆锥轴 `radius: None` 在 `radius?` 处返回 `None`，不会 panic。

### `MATEFLIP` 流程（`crates/cad-app/src/app_assembly.rs::flip_last_mate`）

1. 无 payload；取 `session.assembly_mates` 最后一条；空表仍 `mateflip.no_mate`。
2. 可翻转白名单增加 `(MateKind::Tangent, 2)`；`SYMMETRIC`、`DISTANCE`、`ANGLE`、
   `PERPENDICULAR`、`LOCK`、`LOCKROTATION` 与整组件（`sub_elements` 为空）的
   `COINCIDENT` 仍按 kind token 报 `mateflip.unsupported_kind: <token>`。
   `PARALLEL` / 面或边 `COINCIDENT` / `CONCENTRIC` 的路径逐字不变。
3. 先校验 `TANGENT`：解析两个 `brep:face:` 引用并调用
   `tangent_delta(first, second, true)`；解析失败、圆锥轴（无半径）、等半径圆柱
   或非相切参考组合 → 立即 `mateflip.tangent_unsupported`（在切换标志与任何
   事务之前，几何与会话 mate 表均不变）。
4. 切换 `relations[last].flipped`（会话元数据，不进 undo）。
5. 求解并一次事务写回：
   - **圆柱–平面**：`MATEFLIP` 在命令内对第二个组件施加一次
     `tangent_delta(..., true)`（当前侧的反侧），随后 `solved_mate_entities`
     按“保持当前侧”稳定求解全部配合。原因：平面–圆柱的 `flipped` 目标是
     “当前侧的反面”，这个规则在求解器的 8 遍不动点循环里没有不动点（会每遍
     来回振荡）；命令内的一次性移动让几何落在另一侧，稳态求解与重开再求解
     （保持当前侧）则稳定在该侧。
   - **圆柱–圆柱**：不使用一次性预移动；`solved_mate_entities` 用
     `mate.flipped = true` 调用 `tangent_delta`，目标轴距 `|r1 - r2|`，本身幂等
     （外→内→外均稳定）。
   - 求解器唯一特判（`crates/cad-app/src/assembly/transform_is_noop.rs`）：
     `MateKind::Tangent` 且引用对为 Face+Axis / Axis+Face 时，传
     `flipped = false`（保持当前侧）；其余（两 Axis）照传 `mate.flipped`。
6. 诊断 `mateflip.applied` 消息格式不变，含 `kind.token()`（`tangent`）、
   `flipped=true|false`、组件 id 与会话 mate 数。
7. undo：`DrawingUndoRecord::entity_only` 只恢复几何；`session.assembly_mates`
   的 `flipped` 标志保持切换后的值（与既有 MATEFLIP/MATE 语义一致）。

### 持久化 / 重开

- `tables/mates.json` 的 `tangent` 行沿用既有 `flipped` 字段（false 省略、
  true 写入）；无新字段、无新 kind、无新 minor。
- 重开（`retain_valid_mates` + `apply_mates_to_database`）：
  - 圆柱–圆柱 `flipped=true` 行按内切 `|r1 - r2|` 再求解，径向方向与轴向
    位置保留；移出内切位置后重开会被拉回。
  - 圆柱–平面 `flipped=true` 行按“保持当前侧”（保存时的另一侧）稳定，重开不
    再换侧；`flipped=false` 行为与既有完全相同。
- 拒绝时零写入：不切换会话标志、不产生撤销深度、几何不变。

## 单元测试（`crates/cad-app/src/assembly/mate_tangent.rs`）

新增/同步：

- `flipped_plane_axis_tangent_targets_the_opposite_side`：Face+Axis 的
  `flipped=true` 落到 `-target` 一侧；Axis+Face 反向顺序移动平面并得到相反的
  带符号距离（`-3`）。
- `flipped_cylinder_cylinder_tangent_uses_the_radius_difference`：`r=3` 与
  `r=1` 的 flipped 目标轴距 2、轴向滑动保留、内切再求解为恒等；unflipped 仍为 4。
- `flipped_equal_radius_cylinders_have_no_internal_tangent`：等半径 flipped
  返回 `None`，unflipped 仍为 `Some`。
- `tangent_delta_rejects_other_reference_pairs`：去掉旧“flipped 一律 None”断言；
  圆锥组合在 false/true 下均为 `None`；平面/平面、边/边、边/轴等仍 `None`。

## 契约测试

新增 `crates/cad-app/tests/assembly_tangent_flip.rs`（6 项）：

1. `a_plane_cylinder_tangent_flip_switches_sides_keeps_undo_geometry_and_the_flag`：
   平面–圆柱初态 `signed = -r` → `MATEFLIP` 后 `signed = +r`（轴距 = 半径且
   符号相反、轴保持平行、方向不变），诊断含 `tangent` + `flipped=true`，undo
   深度 +1；再 flip 回 `-r`（诊断 `flipped=false`）；第三次 flip 后 UNDO 恢复
   翻转前几何而会话 `flipped` 仍为 true。
2. `a_plane_cylinder_tangent_flip_switches_sides_in_either_order`：平面+圆柱与
   圆柱+平面两个选择顺序；初态 |signed| = r，翻转后落在符号相反的一侧且轴仍与
   平面平行，再 flip 回原侧（同时覆盖正、负初态两侧）。
3. `two_cylinders_flip_between_external_and_internal_and_reopen_keeps_internal`：
   `r1=3, r2=1`：外切轴距 4 → `MATEFLIP` → 内切轴距 2（径向方向一致、轴向
   位置保留、轴向平行），undo 深度 +1；快照 `flipped=true` 重开后仍为内切
   （几何逐值一致），移出 3 个单位后再次重开被拉回内切；原控制器再 flip 回
   外切；第三次 flip 后 UNDO 恢复外切几何而标志保持 true。
4. `the_cylinder_flip_uses_the_radius_difference_in_the_reverse_order`：反向选择
   （先 `r=1` 后 `r=3`）flip 同样得到轴距 2 并保持径向侧；再 flip 回 4。
5. `equal_radius_cylinders_refuse_the_internal_flip_without_writing`：等半径
   两圆柱由 MATE 建立外切（轴距 6）后 `MATEFLIP` 被
   `mateflip.tangent_unsupported` 拒绝；`flipped=false`、mate 行数 1、undo 深度
   不变、两圆柱的 anchor/方向逐值不变。
6. `conical_and_non_tangent_references_refuse_the_flip_without_writing`：直接
   构造的 tangent 行（圆锥+平面、圆锥+圆柱、平面+平面）全部按
   `mateflip.tangent_unsupported` 拒绝；标志、mate 行、undo 深度与三件几何不变。

既有测试同步：

- `crates/cad-app/tests/assembly_tangent_mate.rs`：
  `mateflip_refuses_a_tangent_mate_by_token` →
  `mateflip_moves_a_plane_cylinder_tangent_to_the_other_side_and_back`（平面+
  圆柱 flip 换侧、诊断、再 flip 回原侧）；模块文档同步。
- `crates/cad-app/tests/assembly_tangent_cylinder.rs`：
  `mateflip_refuses_a_cylinder_tangent_mate_by_token` →
  `mateflip_switches_two_cylinders_between_external_and_internal_tangency`
  （`r=3,5` 外切轴距 8 → 内切 2，径向方向一致，再 flip 回 8）；模块文档同步。
- `crates/cad-app/tests/assembly_roundtrip/assembly_roundtrip_mate_flip_and_lock_rotation.rs`
  与 `crates/cad-app/tests/assembly_roundtrip.rs`：
  `mateflip_refuses_a_tangent_mate_by_token` →
  `mateflip_refuses_an_unresolvable_tangent_mate_without_writing`（整 INSERT
  没有 B-Rep 面可解析，仍按 `mateflip.tangent_unsupported` 拒绝，零写入、
  `flipped` 不变）。
- 非 tangent 的 MATEFLIP 既有测试（parallel / coincident / concentric 翻转，
  symmetric/lock/distance/angle/perp unsupported，无 mate / 带 payload / Viewer）
  未改动，断言保持。

## 拒绝码

| 码 | 条件 |
|---|---|
| `mateflip.tangent_unsupported` | 最后一条 tangent 的引用无法解析；圆锥轴（`radius: None`）；两等半径圆柱的内切退化；平面/平面、边/边等非相切参考组合（校验发生在标志切换与任何事务之前，零写入） |
| `mateflip.unsupported_kind: tangent` | 仍用于 `sub_elements.len() != 2` 的畸形 tangent 行（正常 MATE 建出的 tangent 总有 2 个键） |
| `mateflip.unsupported_kind: <other>` | 既有：symmetry、distance、angle、perpendicular、lock、lock_rotation、整组件 coincident |
| `mateflip.no_mate` / `mateflip.takes_no_argument` / `PermissionDenied` | 既有，不变 |
| `assembly.mate.tangent_reference` | `MATE TANGENT` 创建阶段的既有拒绝（圆锥、整组件、平面/平面等），不变 |

## 主控验证命令（全部 NOT RUN）

```text
cargo test -p cad-app --test assembly_tangent_flip --locked
cargo test -p cad-app --test assembly_tangent_mate --locked
cargo test -p cad-app --test assembly_tangent_cylinder --locked
cargo test -p cad-app --test assembly_roundtrip --locked
cargo test -p cad-app --lib mate_tangent --locked
cargo test -p cad-app --lib assembly_mate --locked
cargo test -p cad-domain assembly --locked
cargo check -p cad-app -p cad-domain --all-targets --locked
cargo clippy -p cad-app -p cad-domain --all-targets --locked -- -D warnings
cargo fmt --all -- --check
(cd apps/desktop-ui && npm test)
python3 scripts/check-i18n.py
python3 scripts/check-file-size.py
python3 scripts/check-file-naming.py
```

以上命令在本 lane 全部 NOT RUN；结果以主控实际输出为准。

## 变更文件

- `crates/cad-app/src/assembly/mate_tangent.rs`
- `crates/cad-app/src/assembly/transform_is_noop.rs`
- `crates/cad-app/src/assembly.rs`（导出 `tangent_delta` /
  `tangent_is_plane_cylinder`）
- `crates/cad-app/src/app_assembly.rs`（`flip_last_mate`）
- `crates/cad-domain/src/assembly.rs`（仅 `Tangent` / `flipped` 文档注释）
- `crates/cad-app/tests/assembly_tangent_flip.rs`（新增）
- `crates/cad-app/tests/assembly_tangent_mate.rs`
- `crates/cad-app/tests/assembly_tangent_cylinder.rs`
- `crates/cad-app/tests/assembly_roundtrip.rs`
- `crates/cad-app/tests/assembly_roundtrip/assembly_roundtrip_mate_flip_and_lock_rotation.rs`
- `crates/cad-ui-core/i18n/en.json`、`crates/cad-ui-core/i18n/zh-CN.json`
  （仅 `draw.kind.mateflip.hint`）

## 风险点

1. **平面–圆柱的 flipped 侧是命令内一次性移动**：稳态求解器对 Face/Axis 对
   传 `flipped=false`（保持当前侧），因为“当前侧的反面”在 8 遍不动点循环里没有
   不动点。后果：若之后别的配合把圆柱（或平面）搬到平面另一侧，一条 flipped
   的平面–圆柱 tangent 会按当前侧重新稳定，而不是钉在原来的另一侧。重开时保持
   保存时的侧不变。圆柱–圆柱的内切是纯距离目标，没有这个问题。
2. **等半径内切拒绝**：`|r1 - r2| <= 1e-12` 返回 `None`，因此 MATEFLIP 与
   `solved_mate_entities` 都不会产生“同轴内切”。这是有意的退化拒绝，测试已钉住。
3. **畸形 tangent 行**：`sub_elements.len() != 2` 仍走
   `mateflip.unsupported_kind: tangent`，而不是
   `mateflip.tangent_unsupported`（仅正常 MATE 建出的行进入 flipped 路径）。
4. **求解器特判范围**：仅当 `MateKind::Tangent` 且引用对为 Face+Axis /
   Axis+Face 时忽略 `flipped`；两 Axis 仍按 `mate.flipped` 取外切/内切，其它
   配合种类完全未变。
5. i18n hint 文案是用户可见说明（不参与求解）；只更新了两份目录的值，未改键集/
   计数/标签摘要。
