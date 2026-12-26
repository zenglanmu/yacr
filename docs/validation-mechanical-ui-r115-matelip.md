# 机械设计域能力复刻第 115 轮 lane `matelip` 验证文档（2026-12-26）

范围：`MATEFLIP` 支持 2 子元素/整组件 `ANGLE`、2 子元素/整组件 `PERPENDICULAR` 与整组件
`DISTANCE` 的“另一侧”翻转；`DISTANCE` 2 子元素（本就不支持创建）保持明确拒绝。
分支 `solidworks/r115-matelip`（基于 `e1f5693a7`），主控验证合并前为 **NOT RUN**（子智能体禁止
运行任何构建/测试/截图命令）。

## 1. 改动文件

| 文件 | 内容 |
|---|---|
| `crates/cad-app/src/assembly/mate_flip.rs`（新） | `angle_side_delta`（2 子元素 angle/perpendicular 翻转解）、`distance_flip_delta`（整组件距离另一侧偏移）、`flipped_mate_delta`（`MATEFLIP` 预校验/一次性 delta 入口） |
| `crates/cad-app/src/assembly/assembly_mate.rs` | `sub_element_delta` 的 `Angle|Perpendicular` 分支委托 `mate_flip::angle_side_delta`（不再因 `flipped` 直接 `None`）；`AssemblyMate.flipped` 注释；单元测试改为断言翻转镜像（原 `angle_and_perpendicular_do_not_invent_a_flipped_delta` 已替换） |
| `crates/cad-app/src/assembly/assembly_mate_tests.rs`（新） | 原 `assembly_mate.rs` 内 `#[cfg(test)] mod tests` 整块移出（保持 ≤1000 行；测试内容仅按新行为更新一条） |
| `crates/cad-app/src/assembly/transform_is_noop.rs` | 新增 `origin_angle_flip_delta`（整组件 angle/perpendicular 翻转 delta）；`solved_mate_entities` 的 2 子元素分支对 angle/perpendicular 与 plane/cylinder tangent 一样按“一次性侧移”处理（见 §3） |
| `crates/cad-app/src/assembly.rs` | 声明 `mate_flip`、`#[cfg(test)] assembly_mate_tests`；导出 `direction_at_angle`、`flipped_mate_delta`、`origin_angle_flip_delta` |
| `crates/cad-app/src/app_assembly.rs` | `flip_last_mate`：`flippable` 增加 `Angle`/`Perpendicular`/`Distance`；翻转前预校验真实翻转解（`mateflip.unsupported_reference`，零写入）；预移第二组件后再稳态求解（一事务/一步 undo）；文档注释更新 |
| `crates/cad-app/tests/assembly_roundtrip/assembly_roundtrip_mate_flip_and_lock_rotation.rs` | 旧“拒绝 Angle/Perpendicular/Distance”列表只保留仍拒绝的 Coincident/Lock/LockRotation |
| `crates/cad-app/tests/assembly_mate_flip_more.rs`（新） | 9 个集成测试（见 §6） |
| `crates/cad-domain/src/assembly.rs`（仅注释） | `MateKind::Angle`/`Perpendicular` 与 `MateRow.flipped` 注释补 MATEFLIP 语义 |
| `crates/cad-ui-core/i18n/zh-CN.json`、`en.json` | `draw.kind.mateflip.hint` 增补 angle/perpendicular/distance 翻转说明（两目录成对） |

未改：绘图/命令表/`command_payload`/参数/前端组件/依赖/patch；`.ymodel` minor 不变（未新增表）。

## 2. 语义与不变量

设第一参考方向（平面法向/边方向/组件局部 X）为 `a`，第二参考当前方向为 `b`。
`direction_at_angle(a, b, θ)` 在 `span(a, b)` 平面内取与 `a` 成 `θ` 的方向，其“侧”由 `b` 相对
`a` 的垂直分量符号决定：`b = a cosφ + p sinφ`（`p` 为单位垂直方向）时无向目标方向为
`a cosθ + sign(sinφ) p sinθ`。因此未翻转解保持 `b` 当前所在侧（既有行为逐字不变）。

- **2 子元素 ANGLE（面–面/边–边）**：`flipped=true` → `direction_at_angle(a, b, -θ)`。不变量：
  - 无向夹角仍为 `value`（`0..=180`）：`dot(a, b') = cos θ`；
  - 解在另一侧：`dot(a, b')` 相同但垂直分量符号相反（对同一 `span(a,b)` 平面），即 `b' = a cosθ - sign(sinφ) p sinθ`；
  - `θ=0°`/`θ=180°`：镜像方向与未翻转目标相同，**无另一侧** → `angle_side_delta` 返回 `None`，
    `MATEFLIP` 预校验拒绝（`mateflip.unsupported_reference`），不 toggle、不写几何；
  - `flipped=false`：`direction_at_angle(a, b, +θ)`，与旧实现逐字一致。
- **2 子元素 PERPENDICULAR**：`θ=90°`，`flipped=true` → `direction_at_angle(a, b, -π/2)`；
  不变量 `dot(a, b') = 0`（仍严格垂直），且为另一侧 90° 解。`flipped=false` 不变。
- **整组件 ANGLE/PERPENDICULAR**（绕世界 Z 的组件局部 X，`local_x_angle_delta`）：
  - 未翻转：`local_x_angle_delta(first, second, +radians)`（既有；按当前符号取最近解）；
  - 翻转：`local_x_angle_delta(first, second, -radians)`（角度配合 `radians = value.to_radians()`，
    垂直配合 `radians = π/2`）；不变量：局部 X 与第一组件局部 X 的无向夹角仍为 `value`/90°，
    但位于另一侧（目标带符号角取相反号），绕第二组件插入点旋转（插入点不动）。
  - `value=0°`/`180°` 无另一侧 → `None` → 预校验拒绝。
- **DISTANCE（整组件，唯一可创建形式）**：`distance_translation` 保持原方向 `d = normalize(B−A)`
  （重合时取 A 的局部 X），把第二组件放到 `A + d·value`。翻转目标为另一侧
  `A − d·value`，即 `distance_flip_delta` 施加 `−2·value·d` 平移；不变量：两插入点距离仍为
  `value`，方向相反（在 `A` 的另一侧）。`value=0` 无另一侧 → 拒绝。
  **2 子元素 DISTANCE**：`apply_mate` 以 `assembly.mate.distance_origin_only` 拒绝创建
  （既有）；若快照/会话里存在 2 子元素 distance 行，`MATEFLIP` 预校验返回
  `mateflip.unsupported_reference: the last distance mate has no flipped solution`（零写入）。
- `flipped` 标志 toggle、诊断 `mateflip.applied`（含 `kind.token()` 与 `flipped=...`）文案不变；
  一事务/一步 undo；undo 只恢复几何，mate 表与 `flipped` 保留在 session（既有语义）。

## 3. 关键设计决定：为何“另一侧”是一次性侧移而不是稳态纯函数约束

忽略 2 子元素中参考方向被当前几何更新的事实，直接按字面把 `mate.flipped` 逐遍传给
`sub_element_delta(kind, value, first, second, mate.flipped)` **会在稳态不动点循环里振荡**：

- 未翻转解 `U(b)` 是幂等的（`U` 把 `b` 投到“当前侧 +θ”，而结果已在 +θ，第二遍 delta 为恒等）；
- 翻转镜像 `G(b) = direction_at_angle(a, b, -θ)` 是**对合、无不动点**（对任意非退化 θ 与
  `sinφ ≠ 0`）：`G` 把 +θ 侧投到 −θ 侧，再对 −θ 侧施加 `G` 又回到 +θ 侧（垂直分量符号反转）。
  `solved_mate_entities` 每遍迭代都移动 → 8 遍（偶数）后回到原侧；翻转结果不收敛。

因此实现采用与既有 `TANGENT` 平面–圆柱完全相同的模式（`mate_tangent.rs` 及
`transform_is_noop.rs` 原注释即写明该规则“没有不动点”）：

1. `MATEFLIP` 在命令内用 `flipped_mate_delta` 解析一次真实翻转 delta（对当前几何取“另一侧”），
   预校验通过后**一次性**施加到第二组件（`working` 克隆中的预移动）；
2. `solved_mate_entities` 对 `Angle`/`Perpendicular`（2 子元素）以及整组件 `Angle`/`Perpendicular`
   都不把 `flipped` 当作强制目标（2 子元素分支 `one_shot` → 传 `false` 给 `sub_element_delta`；
   整组件分支原本就忽略 `flipped`；`Distance` 分支原本就忽略 `flipped`），即稳态求解保持
   几何当前所在侧；
3. 预移动后第一遍稳态求解目标就是当前几何（`transform_is_noop`）→ no-op；重开快照时存盘几何
   已位于另一侧，`apply_mates_to_database`/`solved_mate_entities` 同样保持该侧 → 幂等。
   **不变量**：翻转后的几何满足 `|angle(a,b)| = value`（或 90°、distance = value）；第二次
   `MATEFLIP` 从当前几何再取另一侧，回到原侧（命令级对合，测试钉住）。

因此 `flipped` 语义是：**持久化的一次性侧别记录 + 会话元数据**，非稳态约束；保存→重开→求解保持
翻转侧（测试 `flipping_a_face_angle_mate_mirrors_the_second_normal_and_survives_reopen`）。

## 4. 预校验与拒绝码

`flip_last_mate` 在 toggle 之前调用 `flipped_mate_delta(mate, first, second)`，要求解析
引用成功、delta 存在且**不是恒等变换**（`!transform_is_noop(&delta)`，拒绝静默无效果）：

| 情形 | 错误码（`CadError::InvalidInput`） | 写入 |
|---|---|---|
| Angle/Perp 2 子元素引用不可解析 / 子元素数非 0 或 2 | `mateflip.unsupported_reference: the last {token} mate has no flipped solution` | 无（不 toggle、不动几何、无事务） |
| Angle 0°/180°（面/边或整组件） | 同上（token `angle`） | 无 |
| Distance 0 或 2 子元素 distance 行 | 同上（token `distance`） | 无 |
| 整组件 Coincident、Lock、LockRotation、Symmetric | 保持 `mateflip.unsupported_kind: {token} has no flip alignment` | 无 |
| Tangent 无翻转解 | 保持既有 `mateflip.tangent_unsupported` | 无 |
| Parallel/Coincident(2)/Concentric(2)/Tangent(2) | 行为逐字不变 | 既有 |

成功：`relations[last].flipped` toggle；`working` 预移第二组件；`solved_mate_entities(&working,
&relations)` 稳定其它配合；合并预移与求解结果；差异集合写一条事务/一步 undo；诊断保持
`mateflip.applied`（消息含 kind token 与 `flipped=true/false`）。

## 5. 持久化与重开

`MateRow.flipped` 既有字段（`tables/mates.json`，无格式变更）；快照重开经
`install_snapshot` → `mates_from_table` → `retain_valid_mates` → `apply_mates_to_database` →
`solved_mate_entities`。因 §3 的稳态求解对 angle/perpendicular/distance 保持当前侧，重开后
几何保持在翻转侧且不抖动；测试断言快照行 `flipped=true`、重开后 `session.assembly_mates[0].
flipped` 仍为 true 且第二组件法向仍在另一侧。

## 6. 测试（新增 `crates/cad-app/tests/assembly_mate_flip_more.rs`，共 10 个）

辅助 fixture：`body_database`（两个原点处 10×10 立方体，face `brep:face:0/3` 为 +X 平面）、
`insert_database`（A/B 两个 INSERT，B 位于 (5,2)，局部 X 均为世界 X）。

1. `flipping_a_face_angle_mate_mirrors_the_second_normal_and_survives_reopen`：MATE ANGLE 60
   → 第二法向 (0.5,0,√3/2)；MATEFLIP → (0.5,0,−√3/2)，`dot=cos60`、锚点不变、flipped=true、
   undo_depth+1、诊断含 `angle`+`flipped=true`；再翻回 +侧；再翻 + 快照：mates 行 `flipped=true`，
   install_snapshot 后 flipped 保留且法向仍在 −侧。
2. `mateflip_undo_restores_an_angle_flip_geometry_but_keeps_the_flag`：翻转后 UNDO 恢复 +侧几何，
   session `flipped` 仍 true。
3. `flipping_a_face_perpendicular_mate_takes_the_other_ninety_degree_side`：MATE PERPENDICULAR →
   法向 +Z；翻转 → −Z（`dot≈0` 仍成立、锚点不变、flipped、诊断含 `perpendicular`）；翻回 +Z；
   再翻 −Z 后 UNDO 恢复 +Z 且 flag 保留。
4. `flipping_an_origin_angle_mate_mirrors_the_local_x_axis`：整组件 MATE ANGLE 45 → 局部 X +45°；
   翻转 → −45°（插入点不动、undo+1、诊断）；翻回 +45°。
5. `flipping_an_origin_perpendicular_mate_mirrors_the_local_x_axis`：整组件 MATE PERPENDICULAR →
   局部 X +90°；翻转 → −90°；翻回；再翻后 UNDO 恢复 +90°、flag 保留。
6. `flipping_an_origin_distance_mate_moves_the_component_to_the_opposite_side`：MATE DISTANCE 5 →
   B=(25/√29,10/√29)；翻转 → 相反侧 (−25/√29,−10/√29)（距离仍 5、undo+1、诊断含 `distance`）；
   翻回；再翻后 UNDO 恢复。
7. `mateflip_refuses_degenerate_face_angle_flips_without_writing`：0°/180° 面角配合 →
   `mateflip.unsupported_reference: the last angle mate has no flipped solution`，flipped 不 toggle、
   行数不变、undo_depth 不变、法向/锚点不变。
8. `mateflip_refuses_degenerate_origin_angles_and_zero_distance_without_writing`：整组件 Angle 0°/
   180°、Distance 0 → 对应 token 的 `unsupported_reference`，零写入（插入点与局部 X 不变）。
9. `mateflip_refuses_unresolvable_angle_and_sub_element_distance_references`：伪造不可解析面键的
   Angle 行与 2 子元素 Distance 行 → `unsupported_reference`，零写入。
10. `lock_lock_rotation_origin_coincident_and_symmetric_still_refuse_a_flip_by_kind`：Lock/
    LockRotation/整组件 Coincident/Symmetric 仍 `mateflip.unsupported_kind: {token}`。
单元测试：`crates/cad-app/src/assembly/assembly_mate_tests.rs` 的
`flipping_an_angle_or_perpendicular_mirrors_the_second_direction`（45° 角与 90° 垂直的镜像解存在、
角度保持、两侧方向不同；Angle 0°/180° 翻转返回 `None`）；既有 Angle/Perp 未翻转与 Concentric/
Coincident/Parallel 等测试不变。旧测试
`assembly_roundtrip_mate_flip_and_lock_rotation.rs::mateflip_refuses_every_kind_without_a_flipped_alignment_by_token`
已按新事实收窄为 Coincident/Lock/LockRotation。

## 7. i18n

`draw.kind.mateflip.hint`（zh-CN/en）在原有 Parallel/Coincident/Concentric/Tangent 说明后追加：
角度配合镜像到另一侧同角解（0°/180° 拒绝）；垂直配合取另一侧 90° 解（面/边与整组件局部 X）；
距离配合移到另一侧且距离不变。无其它键变化，两目录成对。

## 8. 主控验证命令（待运行）

```bash
cargo check -p cad-app -p cad-domain --all-targets --locked
cargo test -p cad-app --lib assembly::assembly_mate_tests --locked
cargo test -p cad-app --test assembly_mate_flip_more --locked
cargo test -p cad-app --test assembly_roundtrip --locked
cargo test -p cad-app --test assembly_tangent_flip --locked
cargo test -p cad-app --test assembly_tangent_mate --locked
cargo test -p cad-app --test assembly_symmetric_mate --locked
cargo test -p cad-domain --lib --locked
cargo clippy -p cad-app -p cad-domain --all-targets --locked -- -D warnings
cargo fmt --all -- --check
python3 scripts/check-i18n.py
python3 scripts/check-file-size.py
python3 scripts/check-file-naming.py
```

**全部 NOT RUN**（本 lane 不运行任何构建/测试/fmt/门禁/截图命令；由主控在合并后执行并记录）。
