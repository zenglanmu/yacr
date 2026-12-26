# 机械设计域能力复刻第 123 轮 lane `tangentsaxis` 验证文档（2026-12-26）

范围：`MATE TANGENT` 支持**球面 + 圆柱面**（`MateRef::Center` 与带半径的
`MateRef::Axis`，任意选择顺序）：球与圆柱外切，即球心到圆柱轴的距离等于
`r_sphere + r_cylinder`；`MATEFLIP` 对球–圆柱没有另一侧解，按
`mateflip.tangent_unsupported` 拒绝且零写入。分支 `solidworks/r123-tangentsaxis`
（基于 main `dc49335f6`，含第 122 轮全部工作）。

本 lane 是并行子智能体：**未运行任何 `cargo test`/`cargo build`/`cargo check`/
`npm test`/`npm run build`/`npx tsc`/截图命令**；仅对本轮改动 Rust 文件运行了
`rustfmt --edition 2021` 做格式化（不是构建/测试/门禁）。以下所有验证项均为
**NOT RUN**，由主控合并后执行（见 §10）。

## 1. 改动文件

| 文件 | 内容 |
|---|---|
| `crates/cad-app/src/assembly/mate_tangent.rs` | 新增 `sphere_axis_geometry` helper；`tangent_delta` 新增 `(Center, Axis)` 与 `(Axis, Center)` 两个分支（`flipped=true` → `None`；半径/方向校验）；`tangent_pair_supported` 增加 Center+Axis(radius Some) 与 Axis(radius Some)+Center；`tangent_is_plane_cylinder` 不含球–圆柱（仅注释说明）；模块/函数文档；单测同步旧 `center+axis is_none` 断言并新增 `sphere_axis_tangent_moves_to_the_radius_sum_on_the_current_side` |
| `crates/cad-app/src/assembly/transform_is_noop.rs` | 仅注释：`one_shot` 说明补球–圆柱“当前径向侧稳态、无翻转解（伪造 flipped 行不动作）” |
| `crates/cad-app/src/assembly/assembly_mate.rs` | 仅 `MateRef::Center` 文档注释：补球心–圆柱轴外切与 `MATEFLIP` 拒绝 |
| `crates/cad-app/src/app_assembly.rs` | `apply_mate` 的 `assembly.mate.tangent_reference` 消息（3 处）补 “a spherical face reference and a cylindrical face reference”；`assembly.mate.concentric_reference` 通用拒绝消息补 “or a cylindrical face”；`MATEFLIP` 的 `mateflip.tangent_unsupported` 消息补 “(a sphere and a cylinder has no other side)”；`flip_last_mate` 文档注释补球–圆柱无翻转解。行数 996 不变 |
| `crates/cad-domain/src/assembly.rs` | 仅注释：`MateKind::Tangent` 文档补球–圆柱外切/不翻转；`MateRow::flipped` 文档补可翻转 tangent 组合；无字段/serde/行结构/schema/minor 变化 |
| `crates/cad-app/tests/assembly_tangent_sphere.rs` | 旧 “球–圆柱被拒” 用例移除（现为合法）；保留 sphere–cone / sphere–edge 拒绝且零写入；`MATEFLIP` 伪造行用例的 sphere–cylinder 改为 sphere–cone；顶部注释同步指向新测试 |
| `crates/cad-app/tests/assembly_tangent_sphere_pair.rs` | 旧拒绝用例移除 sphere–cylinder / cylinder–sphere 两组（现为合法）；保留 sphere–cone / cone–sphere / sphere–edge 三组拒绝且零写入；顶部/夹具注释同步 |
| `crates/cad-app/tests/assembly_sphere_concentric.rs` | `sphere_faces_are_refused_by_other_mate_kinds_by_name` 中 tangent 拒绝选择由 sphere+cylinder 改为 sphere+cone（`assembly.mate.tangent_reference`）；仅替换一行选择与一行注释，文件保持 1000 行 |
| `crates/cad-app/tests/assembly_tangent_sphere_axis.rs`（新，929 行） | 7 个集成测试（见 §8） |
| `docs/validation-mechanical-ui-r123-tangentsaxis.md`（新） | 本文件 |

未改：依赖/`Cargo.lock`/patch；命令名/命令表/语法/`command_payload`；前端
TS/TSX；i18n（见 §7）；hole/约束/状态/导出/`DesignTable`/argument 表；`.ymodel`
行结构/`FORMAT_MINOR`；`MateRef` 持久化键（仍是
`brep:face:<shell>/<face>`）。主仓库 `/home/zenglanmu/sources/rust/yacr` 未改。

## 2. 球–圆柱公式（`tangent_delta` 新增分支）

记 `Center { anchor: c, radius: rs }`（球面 B-Rep 面的世界球心与放置缩放后的
世界半径）与 `Axis { anchor: a, direction: d, radius: Some(rc) }`（圆柱面的世界
轴锚点、单位轴方向与放置缩放后的半径）。`resolve_mate_ref` 已把 `d` 归一化，
新 helper 仍防御性调用 `normalized(d)?`。

1. 输入校验（`sphere_axis_geometry`）：`rs = |rs|`、`rc = |rc|`（取绝对值后），
   任一非有限或 ≤ 0 → `None`；`radius: None`（圆锥轴）→ `None`；
   `normalized(d)` 失败 → `None`。
2. `q = a + d · dot(c − a, d)`（球心在轴上的最近点）；`v = c − q`；
   `dist = |v|`；`target = rs + rc`。
3. `radial = if dist > 1e-12 { v / dist } else { perpendicular_to(d)? }`：
   `perpendicular_to(d)` 为 `normalized(cross(d, helper))`，`helper = X` 若
   `|d.x| < 0.9` 否则 `Y`。对 `d = +Z` 返回 `+Y`（确定性回退）。
4. 平移（不旋转，返回 `Transform3::translation(t)`）：
   - **第一参 Center、第二参 Axis（圆柱组件移动）**：
     `t = radial · (dist − target)`。新轴锚点 `a' = a + t`；`t ⊥ d`，故新
     `v' = v − t = radial · target`，`|v'| = target`，径向侧保持 `radial`。
   - **第一参 Axis、第二参 Center（球组件移动）**：
     `t = radial · (target − dist)`。新球心 `c' = c + t`，新
     `v' = v + t = radial · target`，`|v'| = target`，径向侧保持 `radial`。
   - 轴向位置（`d` 方向）不强制，绕轴/沿轴自由度保持；轴方向不变（纯平移）。
5. **`flipped = true` → `return None`**（两顺序均如此）：球–圆柱没有“另一侧”
   解。`MATEFLIP` 预校验调用 `tangent_delta(..., true).is_none()` → 报
   `mateflip.tangent_unsupported`，在任何 flag 切换或几何事务之前返回。

对夹具 `c = (10,0,5)`、`rs = 2`、`a = (0,0,0)`、`d = +Z`、`rc = 3`：
`v = (10,0,0)`、`dist = 10`、`radial = +X`、`target = 5`；
Center-first 时圆柱轴移到 `(5,0,0)`（新距离 5）；Axis-first 时球心移到
`(5,0,5)`（轴向 z 保持 5）。

## 3. 稳态求解与不动点（`solved_mate_entities` / `transform_is_noop`）

- `tangent_is_plane_cylinder` 只匹配 Face+Axis / Axis+Face / Face+Center /
  Center+Face（不含 Center+Axis），故 `one_shot` 对球–圆柱为 false；
  `solved_mate_entities` 对子元素 tangent 传 `flipped = mate.flipped`。
- `MATE TANGENT` 新建行与 `MATEFLIP` 被拒后 `mate.flipped` 恒为 false；求解器按
  当前径向侧函数求 `t = radial · (dist − target)`。收敛后 `dist = target` →
  `t = 0` → `transform_is_noop` 跳过（容差 1e-9），下一遍 identity，链式配合仍由
  既有 8 遍有界不动点循环处理。
- 若手工伪造一个 `flipped=true` 的球–圆柱行，solver 调
  `tangent_delta(..., true)` 得 `None` → `continue`（不移动、不报错），与
  “无翻转解”一致；`MATEFLIP` 预校验不会产生这种行。
- 已修好的行重复调用 `MATE TANGENT`：`has_mate` 按
  kind/value/组件集合/`sub_elements` 去重，solver 无更新 →
  `CommandOutcome::none()`（`objects` 为空、无事务/undo）。

## 4. `MATE TANGENT` 合法组合与诊断码（`apply_mate`）

`apply_mate` 的 Tangent 校验经 `tangent_pair_supported(first_ref, second_ref)`
自动接受球–圆柱；无命令/语法/`CommandPayload` 改动。

| 组合 | 结果 |
|---|---|
| Face(平面) + Axis(radius Some)（任一顺序） | 接受（既有） |
| Axis(radius Some) + Axis(radius Some) | 接受（既有，`flipped` 外切/内切） |
| Face(平面) + Center / Center + Face(平面) | 接受（既有） |
| Center + Center | 接受（既有，`flipped` 外切/内切） |
| **Center + Axis(radius Some)** | **新增接受**（外切，无翻转解） |
| **Axis(radius Some) + Center** | **新增接受**（外切，无翻转解） |
| Center + Axis(radius None)（球–圆锥，任一顺序） | 拒绝 `assembly.mate.tangent_reference` |
| Center + Edge（球–边）、Face+Face、两 Axis 中任一 radius None、整组件混合等 | 拒绝 `assembly.mate.tangent_reference`（既有） |

拒绝在 solver/事务/任何几何写入之前返回：`session.assembly_mates` 不变、undo
深度不变、实体放置不变。

## 5. `MATEFLIP`

- `flip_last_mate` 的 kind 白名单原有 `(MateKind::Tangent, 2)`，未改。
- 对球–圆柱行，`tangent_refs` 预校验解析出 Center 与 Axis 后调用
  `tangent_delta(first_ref, second_ref, true)`；两顺序均 `None` → 返回
  `CadError::InvalidInput`，消息含 `mateflip.tangent_unsupported`（新增括号
  “(a sphere and a cylinder has no other side)”），**不切换 `flipped`、不写几何、
  不产生 undo 记录**。
- 该错误码与既有“锥轴无半径/等半径圆柱或球内切退化/不可解析引用”的翻转拒绝
  共用；`side_flip`（Angle/Perpendicular/Distance）与 `tangent_is_plane_cylinder`
  的一次性侧移分支均不涉及球–圆柱。
- 既有平面–圆柱、平面–球、两圆柱、两球翻转行为逐字未改。

## 6. 持久化、schema 与 minor

- `tables/mates.json` 行结构不变：`kind: "tangent"`（已有）、`components`、
  `value` 缺省、`sub_elements: ["brep:face:0/0","brep:face:0/0"]`、
  `flipped` 缺省（false 不写）。
- 无新字段、无 schema 版本变化、**无 `FORMAT_MINOR` 提升**、无命令名/语法变化、
  无新 `CommandPayload`。
- 保存/重开：`snapshot_document` → `mates_to_table`（既有 `MateTable` 校验允许
  tangent 两子元素键；未改）→ `install_snapshot` → `mates_from_table` →
  `retain_valid_mates`（两个面键分别解析回 Center 与 Axis）→
  `apply_mates_to_database` → `solved_mate_entities`。几何已在外切位置，求解器
  下一遍 identity，重开保持球心到轴距离 = `rs + rc`。
- 拓扑编辑改变面号会使子元素键失效，沿用既有 `retain_valid_mates`/解析失败跳过
  语义。

## 7. i18n / 前端 / 文档

- 无新命令名/前端按钮/选择过滤；未改任何 TS/TSX 或前端测试。
- **未改 i18n**：`draw.kind.mateflip.hint` 只列“有另一侧/可翻转”的配合
  （圆柱–平面、球–平面、两圆柱、两球）；球–圆柱没有翻转解，现有文案仍然准确，
  无需补条目。`draw.kind.mate.hint` 键不存在（只有 `draw.kind.mate` 标签）。
  `crates/cad-ui-core/i18n/{zh-CN,en}.json` 成对未动，故无需同步 hint 断言测试。
- 说明：既有 `assembly.mates.pending` 文案为历史遗留（此前轮次已有更广的相切
  能力而未同步），不在本 lane 允许改动的 i18n 键内，保持未动。
- 本文档是本轮唯一文档改动（未改 `docs/compatibility.md`、
  `docs/mechanical-command-target.md`、release notes 等；由主控/汇总 lane 处理）。

## 8. 测试

### 新集成测试 `crates/cad-app/tests/assembly_tangent_sphere_axis.rs`（全部 **NOT RUN**）

夹具（复制自 `assembly_tangent_sphere.rs` 的最小版本）：`Body3d` +
`BrepShell`/`BrepSurface::{Sphere,Cylinder,Cone,Plane}` + 一个三角形显示网格
（供 mesh edge 键）。主体：100 球面（球心 `(10,0,5)`，`r=2`）、101 圆柱面
（轴 `+Z` 过原点，`r=3`）、102 球面（球心 `(0,10,5)`，`r=2`）、103 球面
（球心 `(0,0,5)`，`r=2`，在 101 轴上）、104 圆锥面（供拒绝）。helper：
`select`、`tangent`、`mateflip`、`execute`、`undo_depth`、`sphere_face`、
`cylinder_axis`、`body_placement`、`assert_same_placement`、`assert_same_matrix`、
`translate_body`、`line_distance`、`radial_from_axis`。

1. `a_sphere_then_cylinder_tangent_moves_the_cylinder_axis_to_the_radius_sum`：
   先球后面 → `assembly.mate.applied`、行 `kind=Tangent, value=None,
   flipped=false`、`sub_elements=[face,face]`；圆柱轴锚点到 `(5,0,0)`、方向仍
   `+Z`、半径 3；球心 `(10,0,5)` 与球组件放置不变；中心到轴距离 5、径向侧 `+X`；
   圆柱旋转矩阵不变；一步 undo；重复 `MATE TANGENT` 无操作且行数 1；把圆柱沿轴
   平移到 z=7 后重解仍无操作（轴向自由）；undo 恢复 mate 前圆柱轴 `(0,0,0)`，行保留。
2. `a_cylinder_then_sphere_tangent_moves_the_sphere_center_to_the_radius_sum`：
   先圆柱后球 → 球心移到 `(5,0,5)`（轴向 z=5 保持）；圆柱轴 `(0,0,0)` 与方向
   `+Z` 不变；距离 5、径向侧 `+X`；圆柱放置不变、球旋转矩阵不变；一步 undo、
   重复命令无操作；undo 恢复球心 `(10,0,5)`，行保留。
3. `an_axis_then_sphere_tangent_keeps_the_plus_y_radial_side`：球心初始
   `(0,10,5)`（径向 `+Y`）、先圆柱后球 → 球心移到 `(0,5,5)`、距离 5、径向侧
   `+Y`、圆柱放置不变、重复命令无操作。
4. `a_sphere_center_on_the_axis_uses_the_deterministic_plus_y_side`：球心
   `(0,0,5)` 在轴上（`dist=0`）时 `perpendicular_to(+Z)=+Y` 回退：先球后面 →
   圆柱轴移到 `(0,-5,0)`，球心保持 `(0,0,5)`、距离 5、径向侧 `+Y`、重复无操作；
   先圆柱后球 → 球心移到 `(0,5,5)`、圆柱轴不动、径向侧 `+Y`。
5. `mateflip_refuses_a_sphere_cylinder_tangent_without_writing`：球–圆柱与
   圆柱–球两种建行顺序的 `MATEFLIP` 均报 `mateflip.tangent_unsupported`；行数
   仍 1、`flipped` 仍 false、undo 深度不变、两体放置逐项不变。
6. `a_sphere_cylinder_tangent_survives_reopen_at_the_radius_sum`：快照行
   `kind="tangent"`、`flipped` 缺省、`sub_elements=[face,face]`；重开后行/flag/轴
   锚点/球心/圆柱放置保持、距离 = 5；重开后重复 `MATE TANGENT` 无操作且行数 1。
7. `tangent_refuses_sphere_cone_and_sphere_edge_without_writing`：sphere+cone、
   cone+sphere、sphere+edge 三组均报 `assembly.mate.tangent_reference`；mate 行
   空、undo 深度不变、5 个实体放置逐项不变。

### 修改的既有测试（**NOT RUN**）

- `crates/cad-app/src/assembly/mate_tangent.rs` 单测
  `tangent_delta_rejects_other_reference_pairs`：`center+axis` 两顺序由
  `is_none()` 改为 `is_some()`；补 `flipped=true` 两顺序 `is_none()`、
  `tangent_pair_supported` 两顺序 true、球半径 0/NaN 与圆柱半径 0 → `None`；
  `center+cone`、`center+edge`、锥/平面等拒绝保留。新增
  `sphere_axis_tangent_moves_to_the_radius_sum_on_the_current_side`（两顺序平移、
  纯平移、稳态 identity、轴向滑动自由、轴上回退 `+Y`）。
- `crates/cad-app/tests/assembly_tangent_sphere.rs`：拒绝用例数组 3→2（去掉
  sphere–cylinder，保留 sphere–cone、sphere–edge，仍断言零写入/放置不变）；
  `MATEFLIP` 伪造行用例的 sphere–cylinder 改为 sphere–cone；顶部注释同步。
- `crates/cad-app/tests/assembly_tangent_sphere_pair.rs`：拒绝用例数组 5→3（去掉
  sphere–cylinder、cylinder–sphere，保留 sphere–cone、cone–sphere、sphere–edge，
  仍断言零写入/放置不变）；顶部/夹具注释同步。夹具中的圆柱体保留用于“未被触碰”
  断言。
- `crates/cad-app/tests/assembly_sphere_concentric.rs`：tangent 拒绝选择由
  `(100, 102)` 改为 `(100, 103)`（球+圆锥），仍断言
  `assembly.mate.tangent_reference` 与空 mate 行；文件保持 1000 行。
- 既有平面–圆柱、圆柱–圆柱、平面–球、球–球 tangent 测试未改动，预期保持通过
  （均 **NOT RUN**）。

## 9. 边界（明确未实现 / 未承诺）

- 只支持球–圆柱**外切**：球心到轴距离 = `r_sphere + r_cylinder`；没有内切
  （球包在圆柱内/球心在轴上的内切）语义，`flipped=true` 返回 `None`，
  `MATEFLIP` 拒绝且零写入。
- 保留绕轴/沿轴自由度：轴向位置与绕轴滚转不受约束；球自身旋转不约束；只平移
  第二组件、无旋转。
- 球心恰在轴上（`dist <= 1e-12`）时用 `perpendicular_to(d)` 的确定性回退
  （对 `+Z` 为 `+Y`）；这只决定第一解落在哪条垂直方向上，不是唯一几何解。
- 圆锥轴（`radius=None`）仍被拒绝：球–圆锥、圆锥–球、圆锥–平面、圆锥–圆柱、
  圆锥–圆锥均 `None` / `assembly.mate.tangent_reference`；球–边、
  平面–平面、整组件混合仍拒绝。不改球–球 / 球–平面 / 圆柱–圆柱语义。
- 圆柱半径来自 `resolve_mate_ref` 的 `|radius| * |placement.scale|`；非有限或
  ≤ 0 的半径在 `tangent_delta` 返回 `None`（`apply_mate` 仍可能记录行但 solver
  不动作），与既有两球坏半径行为一致。
- 拓扑编辑改变面号会使子元素键失效，沿用既有 `retain_valid_mates`/解析失败跳过
  语义；无 UI 按钮/选择过滤/面板 hint 改动；命令行走既有 `MATE TANGENT` 语法。
- 无 `FORMAT_MINOR`/schema 变化；无新诊断码（仍用既有
  `assembly.mate.tangent_reference` 与 `mateflip.tangent_unsupported`，仅消息
  文本补充球–圆柱）。
- 无性能/大模型路径变化：仍是一次有界求解；所有验证结论仅限合成夹具，未经
  真实 GPU/UI/宿主运行。

## 10. 主控验证命令（全部 **NOT RUN**）

```bash
# 新集成测试（主目标）
cargo test -p cad-app --test assembly_tangent_sphere_axis --locked
# 单元测试（新球/轴 delta 测试 + 既有 assembly 单测）
cargo test -p cad-app --lib assembly --locked
# 受影响的既有测试/回归
cargo test -p cad-app --test assembly_tangent_sphere --locked
cargo test -p cad-app --test assembly_tangent_sphere_pair --locked
cargo test -p cad-app --test assembly_sphere_concentric --locked
cargo test -p cad-app --test assembly_tangent_cylinder --locked
cargo test -p cad-app --test assembly_tangent_mate --locked
cargo test -p cad-app --test assembly_tangent_flip --locked
cargo test -p cad-app --test assembly_cone_concentric --locked
cargo test -p cad-app --test assembly_mateflip_index --locked
cargo test -p cad-app --test assembly_roundtrip --locked
# 静态/格式/门禁
cargo fmt --all -- --check
cargo clippy -p cad-app -p cad-domain --all-targets --locked -- -D warnings
python3 scripts/check-file-size.py
python3 scripts/check-file-naming.py
git diff --check
```

以上均 **NOT RUN**；结果由主控在合并/验证阶段填入。

## 11. 风险点

1. **未编译验证**：没有运行 `cargo check`/`test`/`clippy`；新 helper、两个 match
   分支、测试夹具与修改的断言按现有类型/签名与阅读推断，主控需先跑
   `assembly_tangent_sphere_axis` 与 `--lib assembly`。
2. **行数接近上限**：`mate_tangent.rs` 983 行、`app_assembly.rs` 996 行、
   `assembly_sphere_concentric.rs` 1000 行（恰限制）、新测试
   `assembly_tangent_sphere_axis.rs` 929 行；后续追加可能触发
   `check-file-size.py`，需拆分/压缩。
3. **旧断言同步范围**：已 grep `tangent_reference`/`tangent_unsupported` 同步
   `assembly_tangent_sphere.rs`、`assembly_tangent_sphere_pair.rs`、
   `assembly_sphere_concentric.rs` 与 `mate_tangent.rs` 单测；若仓库外/其它 test
   以旧行为断言“球+圆柱 tangent 必拒”，需按新事实更新。`assembly_tangent_sphere.rs`
   的伪造 `MATEFLIP` 用例该组改为球–圆锥后，球–圆柱的翻转拒绝由新测试
   `mateflip_refuses_a_sphere_cylinder_tangent_without_writing` 覆盖。
4. **`MATEFLIP` 预校验消息**：新增的括号文案不会破坏既有测试（既有测试只查
   `mateflip.tangent_unsupported` 子串）；若外部测试按整条消息精确匹配需同步。
5. **`+Y` 回退方向**：测试按 `perpendicular_to(+Z) = +Y` 断言具体方向与轴上解
   锚点 `(0,-5,0)` / 球心 `(0,5,5)`；若主控改动 `perpendicular_to` 的 helper
   选择，需同步这些断言。
6. **i18n 未改**：`draw.kind.mateflip.hint` 保持只列可翻转组合（球–圆柱无翻转解），
   `assembly.mates.pending` 为既有历史文案未动；`check-i18n.py` 未运行。

---

提交：分支 `solidworks/r123-tangentsaxis`，基于 `dc49335f6`；本 lane 的 commit
仅包含上表文件（显式路径暂存，未 `git add -A`）。
