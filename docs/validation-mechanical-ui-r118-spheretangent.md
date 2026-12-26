# 机械设计域能力复刻第 118 轮 lane `spheretangent` 验证文档（2026-12-26）

范围：`MATE TANGENT` 支持**球面 + 平面**（球–平面相切；球心到平面的有符号距离 = 球半径，
保持当前侧；第二种选择顺序移动平面组件；`MATEFLIP` 一次性移到平面另一侧）；`MateRef::Center`
增加放置缩放后的半径字段；稳态求解对平面–球与平面–圆柱一样保持当前侧（避免不动点振荡）；
球–球、球–圆柱、球–圆锥、球–边等组合继续按名拒绝。

分支 `solidworks/r118-spheretangent`（基于 main `1821d6f8e`，含第 117 轮全部工作）。本 lane 是
并行子智能体，禁止运行任何构建/测试/截图命令；**本文件所有验证均为 NOT RUN**，由主控合并后
执行（见 §11）。

## 1. 改动文件

| 文件 | 内容 |
|---|---|
| `crates/cad-app/src/assembly/assembly_mate.rs` | `MateRef::Center { anchor, radius: f64 }`（第 117 轮为无半径的 `Center { anchor }`）；`resolve_mate_ref` 的 `BrepSurface::Sphere { center, radius, .. }` → `Center { anchor: placement.apply(center), radius: \|radius\| * \|placement.scale\| }`；`sub_element_delta` 的 Concentric Center 模式补 `..` 忽略半径（公式不变）；`Center` 文档注释更新（Concentric 忽略半径；Tangent 对平面用半径） |
| `crates/cad-app/src/assembly/mate_tangent.rs` | 模块/函数文档更新；新增 `tangent_delta` 的 `(Face, Center)` 与 `(Center, Face)` 纯平移分支（保持当前侧，`flipped` 取反侧）；`tangent_is_plane_cylinder` 判定扩展为平面–圆柱**或**平面–球（任意顺序，名字不变）；新增 `tangent_pair_supported(Option<MateRef>, Option<MateRef>)` 作为 `MATE TANGENT` 合法组合的唯一判定（两圆柱 / 平面+圆柱 / 平面+球，任意顺序）；单测新增 `center` helper、拒绝/接受组合断言及 2 个球–平面公式测试 |
| `crates/cad-app/src/assembly/assembly_mate_tests.rs` | `center(anchor)` helper 构造 `MateRef::Center { anchor, radius: 1.0 }`（Concentric 忽略半径）；既有 Center 单元测试预期不变 |
| `crates/cad-app/src/assembly/mate_symmetric.rs` | 测试里手工构造的 `MateRef::Center` 补 `radius: 3.0`（对称仍拒绝 Center，行为不变） |
| `crates/cad-app/src/assembly/transform_is_noop.rs` | 仅注释更新：2 子元素 `one_shot` 对平面–球与平面–圆柱同样成立（`tangent_is_plane_cylinder` 已覆盖），稳态用 `flipped=false` 保持当前侧；两轴仍用 `mate.flipped` 内切 |
| `crates/cad-app/src/assembly.rs` | 导出新 helper `tangent_pair_supported` |
| `crates/cad-app/src/app_assembly.rs` | `apply_mate` 的 Tangent 组合校验改调 `tangent_pair_supported(first_ref, second_ref)`（25 行 `matches!` 抽到 `mate_tangent.rs`，文件由 991 行降到 968 行，仍 ≤1000）；`assembly.mate.tangent_reference` / `assembly.mate.unsupported_reference` / 其他配合类型遇球心时的 `assembly.mate.concentric_reference` 文案补 sphere+plane；`flip_last_mate` 的文档注释、`mateflip.tangent_unsupported` 两条消息补 sphere/plane；预校验 `tangent_delta(..., true).is_none()` 与白名单 `(Tangent, 2)` 不变；一次性预移判定沿用扩展后的 `tangent_is_plane_cylinder` |
| `crates/cad-domain/src/assembly.rs` | 仅 `MateKind::Tangent` 文档注释：补球面–平面语义、半径不旋转、拒绝组合；无字段/serde/行结构/minor 变化 |
| `crates/cad-ui-core/i18n/en.json`、`zh-CN.json` | 成对更新 `draw.kind.mateflip.hint`：补“球面与平面的相切配合把球面移到平面另一侧 / a sphere/plane tangent mate moves the sphere to the other side of the plane”；无其它 key、无 key 集变化 |
| `crates/cad-app/tests/assembly_tangent_sphere.rs`（新） | 6 个集成测试（见 §9） |
| `docs/validation-mechanical-ui-r118-spheretangent.md`（新） | 本文件 |

未改：依赖/`Cargo.lock`/patch；命令名/命令表/catalog/`command_payload`/参数；前端 TS/TSX；
hole/detail/绘图/约束文件；`.ymodel` 行结构/`FORMAT_MINOR`；`MateRef::Center` 的持久化键
（仍只用 `brep:face:<shell>/<face>`，半径由当前 B-Rep 解析得到，不落盘）。

## 2. `MateRef::Center` 与解析

```rust
pub(crate) enum MateRef {
    Face { anchor, normal },
    Edge { anchor, direction },
    Axis { anchor, direction, radius: Option<f64> },
    Center { anchor: Point3, radius: f64 },   // r118：球心 + 放置缩放后的半径
}
```

`resolve_mate_ref` 对 `brep:face:<shell>/<face>`：

| 面类型 | 解析结果 |
|---|---|
| `Plane` / `Cylinder` / `Cone` | 与 r117 逐字一致（Face / Axis{Some}/Axis{None}） |
| `Sphere { center, radius, .. }` | `Center { anchor: placement.apply(center), radius: (\|radius\|) * \|placement.scale\| }`（新：半径与圆柱一致按 placement 缩放取绝对值） |
| Torus / NURBS 等 | `None`（保持拒绝） |

`sub_element_delta` 的 Concentric 分支只读 `anchor`（模式 `Center { anchor, .. }`），`radius`
被忽略；`flipped` 仍无意义。Symmetric 仍拒绝 Center。持久化/重开仍是既有 `sub_elements` face
键，无 schema/minor 变化。

## 3. `tangent_delta` 的球–平面公式

记平面 `Face { anchor: P, normal: n }`（`|n| = 1` 由 `normalized` 保证），球
`Center { anchor: C, radius: r }`（`r = |radius|`），
`signed = dot(C − P, n)`，`target = target_distance(signed, r)`
（`signed < −1e-12` → `−r`，否则 `+r`，即保持当前侧），
`wanted = side_target(target, flipped)`（`flipped=true` 时取 `−target`，翻到另一侧）。
第二参考的组件移动：

- **Face–Center**（平面第一、球第二：球组件移动）：
  `delta = Transform3::translation(n * (wanted − signed))`。新 signed = wanted = ±r。
  无旋转；球在平面内的滑动（切点侧倾/平移）保持自由。
- **Center–Face**（球第一、平面第二：平面组件移动）：
  `delta = Transform3::translation(n * (signed − wanted))`。平面 anchor 沿法向移动后
  新 signed = `dot(C − (P + n*(signed−wanted)), n) = wanted`。无旋转。
  与既有 Axis–Face 的“移动第二（平面）组件”符号约定一致（Axis–Face 在归一/旋转后的目标
  法向上也是 `scale(target, signed − wanted)`）。
- `flipped=true` 只对这两个分支取反侧：`tangent_delta(..., true)` 对任意初始侧都返回 `Some`
  （球–平面对称）；`flipped=false` 保持当前侧。
- 其它组合仍 `None`：Center–Center（球–球）、Center–Axis / Axis–Center（球–圆柱/圆锥）、
  Center–Edge（球–边）、Face–Face、Edge–Edge、Axis+Axis（半径 None 圆锥等）。
- 既有平面–圆柱（两顺序，含旋转校正）与两圆柱（外切 `r1 + r2` / flipped 内切 `|r1 − r2|`，
  等半径 flipped 为 `None`）分支**逐字不变**；新分支插入在 `match` 首位，与既有模式互斥。

幂等性：到达 `signed = ±r` 后，`target_distance(±r, r)` 返回同号 `±r`，稳态 `flipped=false`
时 `wanted = signed`，delta = 零平移（`transform_is_noop` 为真被跳过）；`flipped=true` 的
一次性目标由命令层预移实现。

## 4. `MATE TANGENT` 合法组合（`apply_mate`）

`tangent_pair_supported(first_ref, second_ref)` 接受（任意顺序）：

| first | second |
|---|---|
| `Face` | `Axis { radius: Some(_) }` |
| `Axis { radius: Some(_) }` | `Face` |
| `Axis { radius: Some(_) }` | `Axis { radius: Some(_) }` |
| `Face` | `Center` |
| `Center` | `Face` |

拒绝：`Center`+`Center`、`Center`+`Axis`、`Axis`+`Center`、`Center`+`Edge`、`Edge`+任意、
`Face`+`Face`、圆锥 `Axis { radius: None }` 参与、整组件/整 body/混合子元素 → 保持
`assembly.mate.tangent_reference`（或整组件/混选既有码 `assembly.mate.reference_mix` /
`needs_two_components`），零写入。错误码不变；`assembly.mate.tangent_reference` 文案更新为
“两圆柱面、圆柱面+平面或球面+平面”；`assembly.mate.unsupported_reference` 的 tangent 说明与
非 Tangent 类型遇 Center 的 `assembly.mate.concentric_reference` 文案同步补 sphere。既有测试
均只断言错误码子串，不放宽任何断言。

## 5. `MATEFLIP` 与 `flip_last_mate`

- `flippable` 白名单 `(Tangent, 2)` 不变；球–平面 tangent 行有 2 个子元素，进入预校验。
- 预校验阶段解析两条 `sub_elements` 键并调用 `tangent_delta(first_ref, second_ref, true)`：
  - 平面–球（任意顺序）→ `Some` → 通过；
  - 圆锥/无半径轴、球–球、球–轴、球–边、等半径两圆柱、不可解析引用 → `None` →
    `mateflip.tangent_unsupported`，在 toggle 前返回，**零写入**（不 toggle session flag、不动
    几何、不开事务、不产生 undo、不写 snapshot）。
- 通过后 toggle `relations[last].flipped`；对 `tangent_is_plane_cylinder`（现覆盖平面–圆柱与
  平面–球）为真的一次性预移在 `working` 副本上应用 `tangent_delta(..., true)` 到第二组件，
  然后 `solved_mate_entities` 用 `flipped=false` 稳态保持当前侧；两圆柱仍由稳态求解按
  `mate.flipped` 在 `r1+r2` / `|r1−r2|` 间切换。
- 球–平面翻两次回到原侧；undo 恢复翻转前几何但保留 session 中的 `flipped`（与既有 tangent
  一致）；诊断 `mateflip.applied`，消息含 `tangent` 与 `flipped=true/false`。
- `mateflip.tangent_unsupported` 两条文案补 `cylinder/sphere/plane` 与
  `a cylinder or a sphere and a plane`（错误码不变）。

## 6. 稳态求解（`solved_mate_entities`）

- `one_shot` 判定：`Angle | Perpendicular`，或 `Tangent && tangent_is_plane_cylinder(first, second)`，
  后者现在同时识别 `(Face, Center)` / `(Center, Face)`。因此平面–球 tangent 在整个求解器
  （保存/重开、其它 mate 联解）中始终以当前侧 `flipped=false` 计算，不会因保存的
  `flipped=true` 在两侧间振荡；一次性翻侧只由 `MATEFLIP` 命令预移完成。
- 两轴 tangent 仍传 `mate.flipped`（外切/内切）；Concentric 等其它 kind 不变。
- 求解只移动第二组件；新分支为纯平移，无旋转；`insert_placement_differs` 以 1e-9 容差比较
  placement，已到位时不产生更新/undo。

## 7. 持久化与重开

- `tables/mates.json` 行结构不变：`kind: "tangent"`、`components: [idA, idB]`（两个 Body3d）、
  无 `value`、`sub_elements: ["brep:face:<shell>/<face>", ...]`、`flipped`（true 才写）。
  无新字段、无 schema 版本、`FORMAT_MINOR` 不变（沿用既有 mates 37 行级判定）。
- 保存：`snapshot_document` → `mates_to_table` → `MateTable::validate`（子元素键非空 ≤256；
  两组件不同）。
- 重开：`install_snapshot` → `mates_from_table` → `retain_valid_mates`（Body3d 逐键
  `resolve_mate_ref`，球面键重新解析为 `Center{anchor,radius}`，平面键为 `Face`）→
  `apply_mates_to_database` → `solved_mate_entities`。稳态以 `flipped=false` 保持当前几何侧：
  若保存时在 flipped 几何侧（signed = −r），重开后几何不动、`flipped` 行标志保留为 true。
- 重开后的 `sub_elements` 键仍是同一 face 键；`flipped` 语义仍为 tangent 一次性翻侧记录。

## 8. 前端 / i18n / 文档

- 无新命令名，命令表/catalog/`command_payload` 不变；前端选择子元素只发 `source_key`
  （球面/平面键都是 `brep:face:<shell>/<face>`），不按曲面类型过滤，无阻塞。未改任何 TS/TSX。
- i18n：仅成对更新 `crates/cad-ui-core/i18n/{en,zh-CN}.json` 的 `draw.kind.mateflip.hint`
  （球–平面相切翻侧）；grep 确认无测试断言该 hint 文案（仅 `assembly-domain.test.ts` 断言
  `MATEFLIP` 的 `labelKey`），key 集不变。`draw.kind.mate.hint` 在目录中不存在（本轮无该 key
  可改）。`mate-types.ts` / `MateList.tsx` 顶部注释仍写 cylinder/plane-only（仅注释、不在本
  lane 允许修改范围，列为后续）。
- `docs/compatibility.md` / handoff 历史描述不在本 lane 允许范围，未改。

## 9. 测试

新增 `crates/cad-app/tests/assembly_tangent_sphere.rs`（6 个集成测试；复用 r117
`assembly_sphere_concentric.rs` 的球面/平面 B-Rep fixture 与控制器 helper 形态，最小复制）：

fixture：球 A（中心 `(2,3,10)`，半径 3，face 0 球面）、平面 B（原点，法向 `+Z`，face 0 平面）、
球 C（半径 2）、圆柱 D（半径 3）、圆锥 E；所有拒绝测试断言 5 个 body placement 全等。

1. `a_plane_sphere_tangent_moves_the_second_sphere_to_the_current_side`：平面先、球后 →
   signed = +3 = 半径，球心 `(2,3,3)`（只沿法向移动）、两组件旋转矩阵不变、第一平面
   placement 不变；一次 mate = undo_depth +1；重复命令去重且 `objects` 为空；球在平面内
   平移后重解不回拉（滑动自由）；UNDO 恢复 mate 前球心 `(2,3,10)` 且 session mate 行保留。
2. `mateflip_moves_a_plane_sphere_tangent_to_the_other_side_and_undo_keeps_the_flag`：
   `MATEFLIP` → flipped=true、`mateflip.applied`（含 tangent / flipped=true）、undo_depth +1、
   signed = −3（距离仍 = 半径）、旋转不变；再 flip 回 +3；第三次 flip 到 −3 后 UNDO 恢复 +3
   几何但 session `flipped` 保持 true。
3. `a_sphere_plane_tangent_moves_the_second_plane_to_the_current_side`：球先、平面后 →
   平面 anchor 移到 `z = 7`（signed = +3），法向不变、球 placement 不变；重复命令无写回；
   平面内滑动不留痕；`MATEFLIP` 把平面移到 `z = 13`（signed = −3），再 flip 回 `z = 7`
   （signed = +3）。
4. `a_flipped_sphere_plane_tangent_survives_reopen_on_the_saved_side`：tangent + flip 后快照行
   `kind = "tangent"`、`flipped = true`、`sub_elements = ["brep:face:0/0", "brep:face:0/0"]`；
   `install_snapshot` 重开后 `flipped` 保留、signed 仍为 −3、几何未移动，重开后的键再解析
   求解为无操作、mate 仍 1 行。
5. `tangent_refuses_sphere_pairs_without_a_plane_without_writing`：球–球（100+102）、
   球–圆柱（100+103）、球–圆锥（100+104）、球–边（100 face + `mesh:edge-vertices:0:1`）→
   `assembly.mate.tangent_reference`；无 mate 行、undo_depth 不变、5 个 body placement 全等。
6. `mateflip_refuses_fabricated_sphere_tangent_rows_without_writing`：手工构造的 tangent 行
   （Center–Center、Center–Axis、Center–Edge）→ `MATEFLIP` 报
   `mateflip.tangent_unsupported`，flag 保持 false、undo_depth 不变、5 个 body placement 全等。

单元测试（`mate_tangent.rs::tests`）：

- `face_then_center_moves_the_sphere_to_the_current_side_without_rotation`：Face–Center
  落点、纯平移、settled 恒等、平面内滑动恒等、flipped 落点 `z = −3`。
- `center_then_face_moves_the_plane_to_the_current_side_without_rotation`：Center–Face 平面
  anchor 移到 `z = 7`、法向不变、signed = 3、纯平移、settled/滑动恒等、flipped 落点
  signed = −3。
- `tangent_delta_rejects_other_reference_pairs` 扩展：Face+Center / Center+Face（false/true）
  均为 `Some`；Center+Center、Center+Axis、Axis+Center、Center+Cone、Cone+Center、
  Center+Edge、Edge+Center 均 `None`；既有 Face/Edge/Axis/Cone 拒绝断言保留。

既有测试预期保持通过：`assembly_sphere_concentric`（8 项，`Center` 结构变化只在内部构造，
测试不直接构造 MateRef）、`assembly_mate_tests`（helper 补 radius）、
`assembly_tangent_mate`、`assembly_tangent_cylinder`、`assembly_tangent_flip`、
`assembly_cone_concentric`、`assembly_concentric_mate`、`assembly_symmetric_mate`、
`assembly_mate_flip_more`、`assembly_roundtrip*`、`mate_tangent_minor` 等（主要断言错误码与
几何，不匹配全文文案；已 grep 确认）。

## 10. 语义边界与风险

- 球–平面 tangent 只约束**球心到平面的有符号距离 = 半径**：绕球心的任意旋转自由；切点在平面
  内的位置不固定（平移滑动自由），不做球面接触点/扭矩判断；球半径取自当前 B-Rep 放置后的
  `|radius| * |scale|`，不写回半径。
- 球–球、球–圆柱/圆锥、球–边 tangent 仍不支持（`None` / `assembly.mate.tangent_reference`）；
  球面仍不能用于 Coincident/Parallel/Perpendicular/Symmetric（既有拒绝码）。
- 平面–球与平面–圆柱共享“当前侧稳态 + 命令层一次性翻侧”语义；若历史/手工快照存在
  `flipped=true` 的球–平面行且几何不在该侧，求解器会按几何当前侧收敛（不按 flag 强拉），
  命令路径不会产生此状态。
- `tangent_is_plane_cylinder` 名字保留（现同时覆盖平面–球）；`tangent_pair_supported` 为
  `apply_mate` 的组合判定入口。
- 如后续需要球–球、球–轴、球–圆锥相切或球面接触点定位，需要新增相应参考/公式；本轮明确不做。
- `MateRef::Center` 从 1 字段变 2 字段仅 crate 内部可见（`pub(crate)`），没有公开 API/持久化
  结构变化。

## 11. 主控验证命令（全部 **NOT RUN**）

```bash
cargo test -p cad-app --test assembly_tangent_sphere --locked
cargo test -p cad-app --lib assembly::assembly_mate_tests --locked
cargo test -p cad-app --lib assembly::mate_tangent --locked
cargo test -p cad-app --lib assembly::mate_symmetric --locked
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

本 lane 已执行的仅是非构建静态检查：`rustfmt --edition 2021 --check`（并在改动文件上原位
格式化，不改语义）；`wc -l` 确认 `app_assembly.rs` 968、`mate_tangent.rs` 662、
`assembly_tangent_sphere.rs` 909、`assembly_mate.rs` 741、`assembly_mate_tests.rs` 623、
`mate_symmetric.rs` 222、`transform_is_noop.rs` 400、`cad-domain/src/assembly.rs` 630，均
≤1000；改动前 `grep` 确认 `MateRef::Center` 构造点与 `draw.kind.mateflip.hint` 测试引用。
不涉及 GPU/渲染/前端/真实宿主，无截图或运行证据；以上全部 cargo/门禁命令结果 **NOT RUN**。
