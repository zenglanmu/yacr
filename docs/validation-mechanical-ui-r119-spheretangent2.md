# 机械设计域能力复刻第 119 轮 lane `spheretangent2` 验证文档（2026-12-26）

范围：`MATE TANGENT` 支持**球面–球面**（外切；`MATEFLIP` 内切 `|r1 − r2|`）。两个球面各贡献
放置后的球心与缩放半径；第二组件沿当前球心连线纯平移，不旋转。球–圆柱/球–圆锥/球–边继续保持
`assembly.mate.tangent_reference` 拒绝；既有平面–圆柱、两圆柱、平面–球行为不变。

分支 `solidworks/r119-spheretangent2`（基于 main `88ea9560d`，含第 118 轮全部工作）。
本 lane 是并行子智能体，禁止运行任何 `cargo`/`npm`/截图命令；**本文件所有验证均为 NOT RUN**，
由主控合并后执行（见 §9）。

## 1. 改动文件

| 文件 | 内容 |
|---|---|
| `crates/cad-app/src/assembly/mate_tangent.rs` | 新增 `tangent_delta` 的 `(Center, Center)` 分支；`tangent_pair_supported` 增加球–球（任一顺序）；模块/函数/`tangent_is_plane_cylinder` 文档同步；单测新增球–球外切/内切、重合 `+X` 回退、等半径内切拒绝、坏半径（0/NaN/∞）拒绝，并同步原“Center–Center 拒绝”断言 |
| `crates/cad-app/src/assembly/transform_is_noop.rs` | 仅注释：one-shot 仅平面–圆柱/平面–球；两圆柱与两球的外切/内切都是 `mate.flipped` 的稳态纯函数 |
| `crates/cad-app/src/app_assembly.rs` | `assembly.mate.tangent_reference` 文案补“two spherical face references”（3 处）；非 Tangent 类型遇球心的 `assembly.mate.concentric_reference` 文案补“against a plane or another spherical face”；`flip_last_mate` 文档与 `mateflip.tangent_unsupported` 文案补“two spheres of different radii”；预校验与白名单不变（最小改动，971 行 ≤1000） |
| `crates/cad-app/src/assembly/assembly_mate.rs` | 仅 `MateRef::Center` 与 `resolve_mate_ref` 的 Sphere 注释补球–球相切语义；无代码/公式变化 |
| `crates/cad-domain/src/assembly.rs` | 仅 `MateKind::Tangent` 与 `MateRow.sub_elements` 注释：补球–球外切/内切、等半径拒绝、合法组合；无字段/serde/行结构/minor 变化 |
| `crates/cad-app/tests/assembly_tangent_sphere.rs` | 同步旧断言：从“球–球拒绝”列表移除球–球（保留球–圆柱、球–圆锥、球–边），从手工 tangent 行的翻转拒绝列表移除球–球（不同半径现在允许翻转）；模块注释指向新测试文件 |
| `crates/cad-app/tests/assembly_tangent_sphere_pair.rs`（新） | 6 个集成测试（见 §8），736 行 |
| `crates/cad-ui-core/i18n/en.json`、`zh-CN.json` | 成对更新 `draw.kind.mateflip.hint`：两球面 tangent 在外切/内切之间切换；key 集不变，无其它文案 |
| `docs/validation-mechanical-ui-r119-spheretangent2.md`（新） | 本文件 |

未改：依赖/`Cargo.lock`/patch；命令名/命令表/catalog/`command_payload`/语法；前端 TS/TSX；
hole/detail/绘图/约束/状态投影文件；`.ymodel` 行结构/`FORMAT_MINOR`；`MateRef` 持久化键
（仍为两个 `brep:face:<shell>/<face>` 球面键，半径由当前 B-Rep 解析得到，不落盘）。

## 2. `tangent_delta` 的球–球公式

记 `first = Center { anchor: c1, radius: r1 }`、`second = Center { anchor: c2, radius: r2 }`。

1. `r1 = |radius1|`、`r2 = |radius2|`；`r1`/`r2` 非有限或 `<= 0` → `None`（防御；已有
   `resolve_mate_ref` 解析出的半径已为 `|radius| * |placement.scale|`）。
2. 目标距离：
   - `flipped=false`：`target = r1 + r2`（外切）；
   - `flipped=true`：`target = |r1 − r2|`；若 `|r1 − r2| <= 1e-12`（等半径）→ `None`
     （内切退化为同球心，无有效内切）。
3. 当前中心距 `dist = |c2 − c1|`（`hypot` 求长度；非有限 → `None`）；
   `dir = unit(c2 − c1)`。
4. **中心重合回退**：`dist <= 1e-12` 时瞬时方向未定，取确定回退方向 **`+X`**，使首次外切
   （或翻转后的内切）可解；后续求解沿用移动后的实际连线方向。选择回退而不是拒绝，不做额外
   几何猜测。
5. 返回第二组件的纯平移 `T(dir * (target − dist))`（无旋转）：
   `c2' = c1 + dir * target`。
6. 幂等：第二遍 `dist == target`（在 1e-9 容差内）→ `delta` 近似零，`transform_is_noop`
   跳过，不写事务/undo。`dist < target` 时沿当前连线外推、`dist > target` 时内收，方向不变。

两球（球心 `(0,0,0)` 半径 3 与 `(10,0,0)` 半径 2）：外切 `target=5` → 第二球心
`(5,0,0)`；翻转内切 `target=1` → 第二球心 `(1,0,0)`；中心重合（3/2）→ 外切第二球心
`(5,0,0)`（`+X` 回退）。

## 3. `MATE TANGENT` 合法组合（`tangent_pair_supported` / `apply_mate`）

合法（任一顺序）：

| first | second |
|---|---|
| `Face` | `Axis { radius: Some(_) }` |
| `Axis { radius: Some(_) }` | `Face` |
| `Axis { radius: Some(_) }` | `Axis { radius: Some(_) }` |
| `Face` | `Center` |
| `Center` | `Face` |
| `Center` | `Center`（新：球–球） |

拒绝（行为不变）：`Center`+`Axis` / `Axis`+`Center`（球–圆柱、球–圆锥）、`Center`+`Edge` /
`Edge`+`Center`（球–边）、`Edge`+任意、`Face`+`Face`、圆锥 `Axis { radius: None }` 参与、
整组件/整 body/混选 → `assembly.mate.tangent_reference`（或既有整组件/混选码），零写入。
`apply_mate` 的 Tangent 校验经 `tangent_pair_supported` 自动接受球–球；错误码不变，仅按 §1
补文案。

## 4. 稳态求解与 one-shot 划分（`solved_mate_entities`）

- `tangent_is_plane_cylinder` 语义仍是“平面 + 圆柱/球（任一顺序）”；**球–球本来就不在该
  函数内**，本轮无需从代码上排除（只补注释写清），因此球–球走 `one_shot=false`。
- 2 子元素 tangent 的 `one_shot` 仅 `tangent_is_plane_cylinder(...)` 为真时成立：
  平面–圆柱、平面–球（`flipped` 语义是“平面另一侧”，无不动点，稳态保持当前侧；翻侧由
  `MATEFLIP` 命令层一次性预移完成）。
- 两圆柱与**两球**的 `one_shot=false`：`flipped` 直接用于 `sub_element_delta`，外切
  `r1 + r2` / 内切 `|r1 − r2|` 是 `mate.flipped` 的稳态纯函数；重启/重开不会来回振荡。
- 求解只移动第二组件；球–球分支为纯平移（无旋转）；`insert_placement_differs` 1e-9 容差，
  到位后不产生更新/undo。

## 5. `MATEFLIP` 与 `flip_last_mate`

- `flippable` 白名单 `(Tangent, 2)` 不变；球–球行有两个子元素，进入预校验。
- 预校验解析两条 `sub_elements` 键并调用 `tangent_delta(first_ref, second_ref, true)`：
  - 球–球不同半径 → `Some` → 通过；
  - 球–球等半径 → `None` → `mateflip.tangent_unsupported`，在 toggle 前返回，**零写入**
    （不改 session flag、不动几何、不开事务、不产生 undo）；
  - 两圆柱等半径、圆锥/无半径轴、球–轴、球–边、不可解析引用 → 保持原有拒绝行为。
  - 平面–球/平面–圆柱 → 保持原有 `Some` 与一次性翻侧。
- 通过后 toggle `relations[last].flipped`：
  - 球–球：`tangent_is_plane_cylinder` 为假，命令层不做预移；`solved_mate_entities`
    用新的 `mate.flipped` 求解，外切/内切实时切换；
  - 平面–圆柱/平面–球：仍走命令层一次性 `tangent_delta(..., true)` 预移 + 稳态保持当前侧；
  - 两圆柱：仍由稳态求解按 `mate.flipped` 切换。
- 球–球翻转→外切/内切切换，再翻转回原状态；一次翻转一事务/一步 undo；undo 恢复翻转前
  几何但保留 session 中的 `flipped`（与既有 tangent flip 语义一致）。诊断
  `mateflip.applied` 照旧（消息含 `tangent` 与 `flipped=true/false`）。
- `mateflip.tangent_unsupported` 第二条文案补“two spheres of different radii”；错误码不变。

## 6. 持久化 / 重开

- `tables/mates.json` 行结构不变：`kind: "tangent"`、`components: [idA, idB]`（两个 Body3d）、
  无 `value`、`sub_elements: ["brep:face:0/0", "brep:face:0/0"]`（球面 face 键既有）、
  `flipped`（true 才写）。无新字段、无 schema 版本、`FORMAT_MINOR` 不变。
- 保存/重开：`snapshot_document` → `mates_to_table`；`install_snapshot` →
  `mates_from_table` → `retain_valid_mates`（两球面键重新解析为 `Center { anchor, radius }`）
  → `apply_mates_to_database` → `solved_mate_entities`。
- 因为球–球不是 one-shot，重开时 `mate.flipped` 直接参与求解：保存的 `flipped=true` 内切行
  重开后保持球心距 `|r1 − r2|`（测试中 1），几何不动，session `flipped` 保留为 true；重复
  `MATE TANGENT` 为无操作并去重。

## 7. 前端 / i18n / 文档

- 无新命令名，命令表/catalog/`command_payload` 不变；未改任何 TS/TSX（子元素键仍是
  `brep:face:<shell>/<face>`，前端不按曲面类型过滤）。
- i18n：仅成对更新 `crates/cad-ui-core/i18n/{en,zh-CN}.json` 的
  `draw.kind.mateflip.hint`，补“两球面相切配合在外切与内切之间切换 / a tangent mate between
  two spheres switches between external and internal tangency”；key 集不变；grep 确认无测试
  断言该 hint 全文（既有测试只断言命令 labelKey）。JSON 语法由本地 `json.load` 核对（非门禁）。
- `docs/compatibility.md` / handoff 历史描述不在本 lane 允许范围，未改。

## 8. 测试

新增 `crates/cad-app/tests/assembly_tangent_sphere_pair.rs`（6 个集成测试，最小复制
`assembly_tangent_sphere.rs` 的球面 B-Rep fixture 与控制器 helper）：

fixture：`sphere_pair_database` 生成两个球面 body（id 100/101，各只有 face 0 球面，mesh 三角
用于 edge 键）；`refusal_database` 生成球 100、圆柱 103、圆锥 104。所有拒绝用例断言三条 body
placement 全等。

1. `two_spheres_become_externally_tangent_along_the_centre_line`：r1=3、r2=2，中心
   `(0,0,0)`/`(10,0,0)` → `MATE TANGENT` 后第二球心 `(5,0,0)`、距离 5、第一组件不动、
   两组件旋转不变；undo_depth +1；重复命令去重且 `objects` 为空；UNDO 恢复第二球心
   `(10,0,0)`，session mate 保留。
2. `mateflip_switches_two_spheres_between_external_and_internal_tangency`：翻转后
   `flipped=true`、诊断 `mateflip.applied` 含 `tangent`/`flipped=true`、undo_depth +1、
   第二球心 `(1,0,0)`、距离 1、旋转不变；再翻转回距离 5、`flipped=false`、诊断
   `flipped=false`；第三次翻转到距离 1 后 UNDO 恢复距离 5 但 session `flipped` 保持 true。
3. `equal_radius_spheres_refuse_the_internal_flip_without_writing`：r=3/3 距离 10 →
   `MATE TANGENT` 后距离 6；`MATEFLIP` 报 `mateflip.tangent_unsupported`；mate 仍 1 行、
   `flipped` 仍 false、undo_depth 不变、中心距仍 6、两球 placement 全等。
4. `coincident_spheres_use_the_deterministic_plus_x_direction`：两球心同在 `(0,0,0)`（半径
   3/2）→ 距离 5，第二球心 `(5,0,0)`（`+X` 回退，实现定义已在 §2 写清）；重复求解无操作。
5. `a_flipped_internal_sphere_tangent_survives_reopen`：外切+翻转内切后快照行
   `kind="tangent"`、`flipped=true`、`sub_elements=["brep:face:0/0","brep:face:0/0"]`；
   `install_snapshot` 重开后距离仍 1、两球心/半径不动、`flipped` 保留；重开后再次
   `MATE TANGENT` 为无操作、mate 仍 1 行。
6. `tangent_refuses_sphere_pairs_without_a_second_sphere_without_writing`：球–圆柱（两
   顺序）、球–圆锥（两顺序）、球–边 → `assembly.mate.tangent_reference`；无 mate 行、
   undo_depth 不变、三条 body placement 全等。

同步旧测试 `crates/cad-app/tests/assembly_tangent_sphere.rs`：从拒绝数组移除球–球（现在
由新文件覆盖），保留球–圆柱/球–圆锥/球–边与“手工 tangent 行的翻转拒绝”列表的球–圆柱/
球–边用例。

单元测试（`mate_tangent.rs::tests`）：

- `two_spheres_move_along_the_centre_line_to_sum_and_difference`：外切 5、内切 1、纯平移、
  settled 恒等。
- `two_spheres_use_plus_x_when_their_centres_coincide`：重合中心外切 5 / 内切 1 都沿 +X。
- `two_equal_radius_spheres_have_no_internal_tangent_and_bad_radii_refuse`：等半径
  `flipped=true` 为 `None`、外切仍 `Some`；半径 0、NaN、∞，球心 NaN → `None`。
- `tangent_delta_rejects_other_reference_pairs` 更新：球–球为 `Some`（双向、重合等半径
  外切）；等半径内切为 `None`；球–轴/轴–球/球–锥/锥–球/球–边/边–球仍 `None`；既有拒绝
  断言保留。

既有测试预期保持通过：`assembly_sphere_concentric`（其 tangent 拒绝用例是球+圆柱 100+102，
仍是拒绝）、`assembly_tangent_mate`、`assembly_tangent_cylinder`、`assembly_tangent_flip`、
`assembly_cone_concentric`、`assembly_concentric_mate`、`assembly_symmetric_mate`、
`assembly_mate_flip_more`、`assembly_roundtrip*`、`mate_tangent_minor`（已 grep 确认无其它
球–球 tangent 拒绝断言；错误码/子串断言未放宽）。

## 9. 语义边界与风险

- 球–球 tangent 只约束**球心距**：`flipped=false` 为 `r1 + r2`，`flipped=true` 为
  `|r1 − r2|`。中心连线方向由当前几何决定并保持不变；切点固定在连线上的两球之间，绕球心
  的旋转自由；不计算接触点/扭矩，也不写回半径。
- **中心重合回退**：当前实现取 `+X`（而非拒绝），使首次外切可解；这是确定性选择，界面上
  没有“任意方向”选项。若后续需要拒绝重合初值，需要同步修改 `tangent_delta`、单测和 §2。
- **等半径内切拒绝**：`MATEFLIP` 预校验 `tangent_delta(..., true) == None` →
  `mateflip.tangent_unsupported`，零写入；等半径外切仍可求解。两圆柱既有等半径拒绝不变。
- 球–轴（球–圆柱/球–圆锥）与球–边仍不支持，按 `assembly.mate.tangent_reference` 拒绝；
  球面仍不能用于 Coincident/Parallel/Perpendicular/Symmetric（既有拒绝码）。
- 球–球与两圆柱共享“稳态纯函数 `mate.flipped`”语义，区别于平面–圆柱/平面–球的 one-shot；
  若历史/手工快照存在 `flipped=true` 的两球行且几何不在内切距离，重开会按该行约束求解到
  内切距离（与两圆柱一致）。
- `tangent_is_plane_cylinder` 名字保留（现覆盖平面–圆柱与平面–球）；球–球已天然不在其中，
  本轮仅用文档固定这一区分，避免后续误把 `Center`+`Center` 加入 one-shot 判定。
- `MateRef` 仍为 crate 内部类型；无公开 API/持久化结构变化。

## 10. 主控验证命令（全部 **NOT RUN**）

```bash
cargo test -p cad-app --test assembly_tangent_sphere_pair --locked
cargo test -p cad-app --test assembly_tangent_sphere --locked
cargo test -p cad-app --lib assembly::mate_tangent --locked
cargo test -p cad-app --lib assembly::assembly_mate_tests --locked
cargo test -p cad-app --test assembly_sphere_concentric --locked
cargo test -p cad-app --test assembly_tangent_mate --locked
cargo test -p cad-app --test assembly_tangent_cylinder --locked
cargo test -p cad-app --test assembly_tangent_flip --locked
cargo test -p cad-app --test assembly_cone_concentric --locked
cargo test -p cad-app --test assembly_concentric_mate --locked
cargo test -p cad-app --test assembly_symmetric_mate --locked
cargo test -p cad-app --test assembly_mate_flip_more --locked
cargo test -p cad-app --test assembly_roundtrip --locked
cargo test -p cad-store-zip --test mate_tangent_minor --locked
cargo fmt --all -- --check
cargo clippy -p cad-app -p cad-domain --all-targets --locked -- -D warnings
python3 scripts/check-file-size.py
python3 scripts/check-i18n.py
```

本 lane 已执行的仅是非构建静态检查：`rustfmt --edition 2021` 对改动 Rust 文件原位格式化并
`--check` 通过；`json.load` 确认两份 i18n 文件仍是合法 JSON；`wc -l` 确认
`mate_tangent.rs` 797、`transform_is_noop.rs` 399、`assembly_mate.rs` 744、
`app_assembly.rs` 971、`cad-domain/src/assembly.rs` 639、`assembly_tangent_sphere.rs` 901、
`assembly_tangent_sphere_pair.rs` 736，均 ≤1000；grep 确认其它测试无球–球 tangent 拒绝
断言。不涉及 GPU/渲染/前端/真实宿主，无截图或运行证据；以上 cargo/门禁命令结果 **NOT RUN**。
