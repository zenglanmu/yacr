# 机械设计域能力复刻第 117 轮 lane `sphereconcentric` 验证文档（2026-12-26）

范围：`MATE CONCENTRIC` 支持**球面 B-Rep 面**（球–球同心；球–圆柱/圆锥：球心落在轴上，
两种选择顺序）；`MATEFLIP` 对含球面（`Center`）的 concentric 按名拒绝且零写入；球面 ref 随既有
`sub_elements` 键持久化、重开后再解析并继续求解。

分支 `solidworks/r117-sphereconcentric`（基于 main `e7845407c`）。本 lane 是并行子智能体，禁止运行
任何构建/测试/截图命令；**本文件所有验证均为 NOT RUN**，由主控合并后执行（见 §12）。

## 1. 改动文件

| 文件 | 内容 |
|---|---|
| `crates/cad-app/src/assembly/assembly_mate.rs` | `MateRef` 新增 `Center { anchor: Point3 }`；`resolve_mate_ref` 新增 `BrepSurface::Sphere { center, .. }` → `Center { anchor: placement.apply(center) }`；新增私有 helper `point_to_line`（点到直线的垂直分量/最近点平移）；`sub_element_delta` 的 `Concentric` 新增 Center–Center / Center–Axis / Axis–Center 三个纯平移分支（`flipped` 忽略） |
| `crates/cad-app/src/assembly/assembly_mate_tests.rs` | `ref_direction` 补 `Center` 穷尽臂；新增 helper `center`/`is_pure_translation`/`same_transform`/`line_distance`；新增 2 个单元测试（3 种 Center 组合的公式、幂等、flipped 同解、拒绝面/边/它类） |
| `crates/cad-app/src/assembly/mate_symmetric.rs` | 测试 `symmetric_delta_refuses_flip_and_non_planar_references` 增加 3 个 `Center` 拒绝断言（实现不变，let-else 自然落到 `None`） |
| `crates/cad-app/src/assembly/mate_tangent.rs` | 未改：`tangent_delta` 末尾 `_ => None` 已覆盖 `Center`；`tangent_is_plane_cylinder` 只认 Face+Axis |
| `crates/cad-app/src/assembly/transform_is_noop.rs` | 仅注释：2 子元素 concentric 现接受轴面或球心面；求解循环逻辑不变（已把 `mate.flipped` 传入 `sub_element_delta`，Center 平移幂等） |
| `crates/cad-app/src/app_assembly.rs` | `apply_mate`：`first_center`/`second_center`；Concentric 合法性改为两边均为 Axis 或 Center；非 Concentric/Tangent/Symmetric 子元素配合遇轴或球心均按 `assembly.mate.concentric_reference` 拒绝；相关拒绝文案加入 spherical。`flip_last_mate`：在 toggle 前预校验最后一条 Concentric 的任一 ref 是否解析为 `Center`，是则 `mateflip.unsupported_reference: the last concentric mate has no flipped solution` 零写入；文档注释更新 |
| `crates/cad-domain/src/assembly.rs` | 仅注释：`MateKind::Concentric` 与 `MateRow.sub_elements` 说明球面/球心；无字段、无 serde、无行结构、无 minor 变化 |
| `crates/cad-app/tests/assembly_sphere_concentric.rs`（新） | 8 个集成测试（见 §10） |
| `docs/validation-mechanical-ui-r117-sphereconcentric.md`（新） | 本文件 |

未改：命令名/命令表/catalog/`command_payload`/参数/前端/`i18n`/依赖/`Cargo.lock`/patch/
hole/sheet_format/detail/绘图文件；`.ymodel` 格式与 `FORMAT_MINOR` 不变。

## 2. `MateRef::Center` 与解析规则

```rust
pub(crate) enum MateRef {
    Face { anchor, normal },
    Edge { anchor, direction },
    Axis { anchor, direction, radius: Option<f64> },
    Center { anchor: Point3 },   // 新：球面 B-Rep 面的球心，无方向
}
```

`resolve_mate_ref(entity, "brep:face:<shell>/<face>")` 读 `Body3d.exact` 的 `BrepData`，与既有
平面/圆柱/圆锥面**同一来源**：先取 `brep.placement`（缺省 `BrepPlacement::identity`），再把面
几何字段映射到世界坐标。

| 面类型 | 解析结果 |
|---|---|
| `BrepSurface::Plane { origin, normal, .. }` | `Face { anchor: placement.apply(origin), normal: placement.apply_direction(±normal) }`（逐字不变） |
| `BrepSurface::Cylinder { origin, axis, radius, .. }` | `Axis { anchor: placement.apply(origin), direction: normalize(placement.apply_direction(axis)), radius: Some(|radius|·|scale|) }`（不变） |
| `BrepSurface::Cone { origin, axis, .. }` | `Axis { anchor: placement.apply(origin), direction: normalize(...), radius: None }`（不变） |
| `BrepSurface::Sphere { center, .. }` | `Center { anchor: placement.apply(center) }`（新；仅用 center，`radius`/`u_dir`/`pole` 不参与） |
| `Torus` / `Nurbs` / `Unsupported` 等 | `None`（保持拒绝；`canonical_sub_element` 返回 `None` → `assembly.mate.unsupported_reference`） |

`canonical_sub_element` 对 `brep:face:` 前缀只要求 `resolve_mate_ref` 返回 `Some`，因此球面键
自动可被选择、规范化并随既有 `sub_elements` 原样持久化；网格边路径不变。

## 3. `sub_element_delta` 的 concentric 公式

记第一/第二参考为 `first`/`second`，第二组件被移动；所有 Center 组合返回**纯平移**
（旋转部分 = 单位矩阵），不旋转组件。

- **Center–Center**（球–球）：
  `translation = C1 − C2`，`C1`/`C2` 为第一/第二球面世界球心。结果：第二球心落在第一球心，
  两组件相对旋转完全保留。
- **Center–Axis**（第一为球、第二为轴：球–圆柱/球–圆锥）：
  `off = C1 − A2`；`along = dot(off, d2)`；`translation = off − d2·along`
  （即 `C1` 到过 `A2` 沿 `d2` 直线的垂直分量；等价于把第二轴平移到经过固定球心 `C1`，
  最近点即 `C1` 本身）。沿轴位置保留：`dot(translation, d2) = 0`，第二轴原点的轴向坐标不变。
- **Axis–Center**（第一为轴、第二为球）：
  `off = C2 − A1`；`along = dot(off, d1)`；`closest = A1 + d1·along`；
  `translation = closest − C2`。结果：第二球心移到第一轴上的最近点；移动垂直于轴
  （`dot(translation, d1) = 0`），球心相对轴原点的轴向坐标保留。
- **Axis–Axis**（圆柱/圆锥任意组合，第一/第二任意顺序）：既有分支**逐字不变**——
  `flipped=false` 目标方向 `d1`，`flipped=true` 目标方向 `−d1`；`rotation_between` 绕第二
  anchor 旋转、平移到第一轴最近点，保留轴向滑动（既有测试 `assembly_cone_concentric`/
  `assembly_concentric_mate` 覆盖）。

`flipped` 语义：Center 没有方向，`flipped` 对 Center–Center / Center–Axis / Axis–Center
**无意义**，`sub_element_delta` 直接忽略它并返回同一平移（单元测试断言 `flipped=true` 与
`false` 矩阵相同）。命令层 `MATEFLIP` 对含 `Center` 的 concentric 在 toggle 前拒绝（§5），
所以正常路径不会产生 `flipped=true` 的球面 concentric 行；若手工构造的快照里出现
`flipped=true`，稳态求解同样得到同一平移（幂等、不振荡）。

其它组合：Center + Face、Center + Edge、Face/Edge 的 Concentric、Center 参与非 Concentric
均返回 `None`（保持既有拒绝）。

幂等性：每遍求解后球心/轴之间的垂直偏差为 0，再算 delta 为零平移
（`transform_is_noop` 为真，`solved_mate_entities` 跳过），8 遍不动点循环收敛且不写回。

## 4. `MATE CONCENTRIC` 命令校验（`apply_mate`）

- 逐元素解析：面键必须能 `canonical_sub_element`（球面/圆柱/圆锥/平面/网格边键均通过解析层）；
  不支持的曲面（圆环/NURBS 等）→ `assembly.mate.unsupported_reference`。
- 恰好 2 个子元素（2 个 B-Rep 面键）；混合整组件/子元素 → `assembly.mate.reference_mix`
  （既有）；整组件（`!sub_mode`）→ `assembly.mate.concentric_reference`；整实体无子元素
  （Body3d + None）→ 同码。
- Concentric 子元素组合合法性：两边都必须解析为 `Axis` 或 `Center`。因此允许：
  Axis–Axis（圆柱/圆锥 × 圆柱/圆锥）、Axis–Center、Center–Axis、Center–Center；
  拒绝：球+平面、平面+平面、球+边、轴+平面、轴+边、边+边、球+边等 →
  `assembly.mate.concentric_reference`（既有码；文案改为
  `a concentric mate needs two cylindrical, conical or spherical face references`）。
- 标量：Concentric 带 `value` 仍走既有 `assembly.mate.value`；Viewer 模式仍
  `PermissionDenied` 零写入；不同文档、空间、缺失实体等既有校验不变。
- 其它配合类型对球面的处理：Coincident/Parallel/Perpendicular（以及其它走 `else` 的 2 子元素
  类型）遇 `Center` → `assembly.mate.concentric_reference`（与既有 Axis 一致）；Tangent 的
  面/轴组合校验不接受 `Center` → `assembly.mate.tangent_reference`；Symmetric 三面要求
  不接受 `Center` → `assembly.mate.symmetric_reference`。
- `canonical_sub_element` 失败文案补 spherical：
  `the sub-element is not a planar face, a cylindrical, conical or spherical face (...)`。
- 组件唯一性由 `MateTable::validate` 既有规则约束（两组件 id 不同；本测试均用不同 Body3d）。

## 5. `MATEFLIP`

`flip_last_mate` 的 `flippable` 白名单不变（Concentric 2 子元素仍可进入）。在 toggle
`relations[last].flipped` **之前**新增预校验：

- 解析最后一条 Concentric 的两个 `sub_elements` 键（`resolve_mate_ref`）；若任一解析结果为
  `MateRef::Center` → 返回
  `CadError::InvalidInput("mateflip.unsupported_reference: the last concentric mate has no flipped solution")`。
- 拒绝路径**零写入**：不 toggle session `flipped`、不动几何、不开事务、不产生 undo 记录、
  不写 snapshot。
- 只含 `Axis` 的 concentric（圆柱/圆锥/混合）保持既有翻转行为（目标方向取反，轴向滑动保留）；
  现有 `assembly_concentric_mate.rs` / `assembly_cone_concentric.rs` 的翻转测试断言不变。
- 其它 kind 的预校验/白名单/消息不变（Angle/Perpendicular/Distance/Tangent 等）。

## 6. 求解与 `transform_is_noop`

- `solved_mate_entities` 的 2 子元素分支已把 `mate.flipped` 传给 `sub_element_delta`；
  Center 组合的 delta 为纯平移 → 第一遍求解后第二组件到位，下一遍 delta 为零平移被跳过；
  8 遍循环幂等、无振荡。
- `one_shot` 判定不变（仅 2 子元素 Angle/Perpendicular 与 plane–cylinder Tangent）；Center
  组合即使 `flipped=true` 也得到同一平移，不需要一次性预移。
- 求解仍只移动**第二**组件；第一组件不动；`outcome.objects` 为被移动组件 id（与既有
  `apply_mate` 相同：`DrawingUndoRecord::entity_only` 一条事务/一步 undo）。
- 诊断：`assembly.mate.applied` 照旧（kind token 为 `concentric`）；`mateflip.applied` 照旧，
  但含球面 concentric 的翻转在预校验就返回 `InvalidInput`，不产生该诊断。
- `has_mate` 去重：相同 kind/value/components/sub_elements 去重，球面键相同字符串，重复
  `MATE CONCENTRIC` 不新增行、settled 时 `objects` 为空。

## 7. 持久化与重开

- `tables/mates.json` 行格式**不变**：`kind: "concentric"`、`components: [idA, idB]`（2 个
  B-Rep Body3d id）、无 `value`、`sub_elements: ["brep:face:<shell>/<face>", ...]`、`flipped`
  缺省 false 时不序列化。无新字段、无 schema 版本、无 `FORMAT_MINOR` 变化（无第 117 轮
  minor；沿用 concentric 行既有的 minor 78 判定）。
- 保存：`snapshot_document` → `mates_to_table` → `MateTable::validate`（子元素键非空 ≤256，
  两组件不同）；重开：`install_snapshot` → `mates_from_table` → `retain_valid_mates`
  （Body3d 逐键 `resolve_mate_ref`，球面返回 `Center` → 行保留）→ `apply_mates_to_database`
  → `solved_mate_entities`；几何已在同心位置则无写回；第二组件偏离时重解拉回。
- 集成测试 `a_sphere_concentric_mate_survives_reopen_and_resolves_again` 断言快照行的
  kind / sub_elements / 无 value / 无 flipped，重开后 mate 保留、球心仍重合，平移第二组件
  再发 `MATE CONCENTRIC` 后重新重合且仍只有 1 行。

## 8. 前端 / i18n / 文档影响

- 前端配合面板与 Quick Mates 选择子元素时只发送 `source_key`（球面键与圆柱/圆锥一样是
  `brep:face:<shell>/<face>`）给宿主，**不按曲面类型做校验**，也没有“同轴心仅圆柱/圆锥”
  的用户可见提示/守卫文本（已 grep `apps/desktop-ui/src`、`apps/desktop-ui/test`、
  `crates/cad-ui-core/i18n`）。因此本 lane 不改前端、不改 i18n、不改命令名/catalog。
- 文案遗留（本 lane 范围外，供主控决定是否同步）：
  - `draw.kind.mateflip.hint`（`zh-CN`/`en` 两目录）仍写“同轴心配合反向轴线 / a concentric
    mate reverses the axis direction”，未提含球面 concentric 的 `MATEFLIP` 会被拒绝；
  - `apps/desktop-ui/src/domains/assembly/mate-types.ts` 顶部注释仍写
    “cylindrical-or-conical-face concentric”（仅注释）；
  - `docs/compatibility.md` 第 97/105 轮历史描述仍以圆柱/圆锥/球心旧状态表述
    （本 lane 不在允许修改范围）。
- 未新增命令，无 `command_payload`/语法/参数/文档目录同步需求。

## 9. 语义边界（明确不做的事）

- 球–球同心只约束**球心重合**：绕公共球心的任意旋转保持自由；不约束半径相等，不做球面接触
  判定/扭矩。
- 球–轴同心只约束**球心落在轴线上**：组件旋转、沿轴滑动均保持自由；不匹配半径、圆锥半角、
  母线或相切。
- 球面不参与 Tangent / Symmetric / Coincident / Parallel / Angle / Perpendicular；Torus
  面仍不是任何配合的合法子元素（`assembly.mate.unsupported_reference`）。
- 不做球面特征创建/编辑（测试用合成 `BrepData` 的 `BrepSurface::Sphere`，`u_dir = +X`、
  `pole = +Z` 正交且有限）；不改变精确 B-Rep 几何，只移动组件 placement。
- `flipped` 对 Center 无方向意义；命令层拒绝翻转，稳态求解忽略该标志并保持纯平移。
- 旧 `.ymodel` 档、旧 `concentric` 行（Axis–Axis）读取/求解/翻转行为逐字不变。

## 10. 测试

新增 `crates/cad-app/tests/assembly_sphere_concentric.rs`（8 个集成测试）：fixture 含球面面 0
（中心 + 半径 + 正交 u_dir/pole）、平面 1、圆环 2 的 Body3d；球 B 预置 0.6 rad 绕 Z 旋转 +
(10,5,7) 平移的 `BrepPlacement`（验证 placement 应用与旋转保持）；圆柱、圆锥沿用既有
`BrepSurface::Cylinder`/`Cone` fixture 形态。

1. `two_sphere_faces_are_concentric_without_rotation`：球–球 → 第二球心 = 第一球心；
   `sub_elements` 两球面键；第二组件旋转矩阵/第一条组件 placement 不变、平移归零；重复命令
   去重且 `objects` 为空。
2. `a_sphere_concentric_mate_is_one_undo_record`：一次 mate = 一个事务 / undo_depth +1；
   UNDO 恢复第二组件原 placement 与球心，session mate 行保留。
3. `a_sphere_and_a_cylinder_are_concentric_in_either_order_without_rotation`：（球 first/
   圆柱 second）与（圆柱 first/球 second）：球心到轴线距离 < 1e-9；轴向方向不变；两组件旋转
   矩阵不变；移动侧位移垂直于轴/轴向坐标保留；settled 重解无写回。
4. `a_sphere_and_a_cone_are_concentric_in_either_order_without_rotation`：圆锥同 3（45°/
   轴向方向 `Cone.axis`；radius None 仍走 Axis）。
5. `a_sphere_concentric_mate_survives_reopen_and_resolves_again`：快照 mates 行断言 +
   `install_snapshot` 重开后行数/kind/球心重合；平移第二球后重发 `MATE CONCENTRIC` 拉回。
6. `concentric_refuses_sphere_plane_edge_torus_and_whole_reference_combinations`：球+平面、
   球+边、平面+平面、整 body、整组件 → `assembly.mate.concentric_reference`；球+圆环 →
   `assembly.mate.unsupported_reference`；所有拒绝零写入（4 个 body placement 全等）。
7. `sphere_faces_are_refused_by_other_mate_kinds_by_name`：球面 + Coincident/Parallel/
   Perpendicular → `assembly.mate.concentric_reference`；球+圆柱 Tangent →
   `assembly.mate.tangent_reference`；球+两面 Symmetric → `assembly.mate.symmetric_reference`；
   零写入。
8. `mateflip_refuses_a_concentric_mate_that_names_a_sphere_without_writing`：球–球、球–圆柱、
   圆柱–球、球–圆锥、圆锥–球 5 种含球 concentric 下 `MATEFLIP` →
   `mateflip.unsupported_reference` 且消息含 `the last concentric mate has no flipped solution`；
   `flipped` 保持 false、两 body placement 全等、undo_depth 不变、mate 行数不变。

单元测试（`crates/cad-app/src/assembly/assembly_mate_tests.rs`）：

- `concentric_sphere_centres_coincide_and_land_on_an_axis_without_rotation`：Center–Center
  （落点、纯平移、flipped 同矩阵、settled 恒等）、Center–Axis（轴 anchor 移到 (0,8,0)、
  轴向 y=8 保留、垂直位移、flipped 同矩阵、settled 恒等）、Axis–Center（落点 (20,5,4)、
  在轴上、y=5 保留、位移垂直、flipped 同矩阵、settled 恒等）。
- `concentric_centre_mates_reject_faces_edges_and_other_kinds`：Concentric+Face/Edge →
  None；Center–Center Concentric 仍 Some；Coincident/Parallel/Tangent/Symmetric 遇 Center →
  None。

既有测试预期保持通过（新变体不改旧行为）：`assembly_cone_concentric.rs`、
`assembly_concentric_mate.rs`、`assembly_tangent_*.rs`、`assembly_symmetric_mate.rs`、
`assembly_face_mate.rs`、`assembly_mate_flip_more.rs`、`assembly_roundtrip*.rs`、
`mate_concentric_minor.rs`、`mate_symmetric_minor.rs`、`mate_tangent_minor.rs`。已 grep
`MateRef::` 全部源码引用：除 `assembly_mate_tests.rs::ref_direction`（已补 `Center` 臂）外
无其它穷尽 match；`mate_tangent.rs` 末尾 `_` 臂与 `mate_symmetric.rs` let-else 自然覆盖
`Center`；`app_assembly.rs` 仅用 `matches!` 与显式模式，无编译缺口。旧测试中不存在“球面被
拒”的断言（已 grep `Sphere`/`concentric_reference`）。

注意：`apply_mate` 对新 `Center` 的拒绝文案已更新（`cylindrical, conical or spherical`），
原测试只断言错误码子串（`assembly.mate.*`），不匹配全文；未放宽任何断言（新测试断言新增
码/消息）。

## 11. 风险点

- 球面只按点约束，求解器没有旋转分支：若后续要求球–球/球–轴同时对齐某个方向，需要另加
  方向参考（当前设计明确不做）。
- `flip_last_mate` 的球面预校验在 `solved_mate_entities` 之前、toggle 之前；若历史快照存在
  `flipped=true` 的球面 concentric 行（正常命令路径不可产生），`MATEFLIP` 会拒绝翻转，但
  稳态求解仍按 Center 平移（不抖动）。
- 文案/文档遗留：`draw.kind.mateflip.hint` 与 `docs/compatibility.md` 尚未同步球面同心
  语义（范围限制，见 §8）。
- `app_assembly.rs` 当前 991 行（≤1000 上限）；后续再加行需先拆分。

## 12. 主控验证命令（全部 **NOT RUN**）

```bash
cargo test -p cad-app --test assembly_sphere_concentric --locked
cargo test -p cad-app --lib assembly::assembly_mate_tests --locked
cargo test -p cad-app --test assembly_cone_concentric --locked
cargo test -p cad-app --test assembly_concentric_mate --locked
cargo test -p cad-app --test assembly_tangent_mate --locked
cargo test -p cad-app --test assembly_tangent_cylinder --locked
cargo test -p cad-app --test assembly_tangent_flip --locked
cargo test -p cad-app --test assembly_symmetric_mate --locked
cargo test -p cad-app --test assembly_mate_flip_more --locked
cargo test -p cad-app --test assembly_roundtrip --locked
cargo test -p cad-store-zip --test mate_concentric_minor --locked
cargo test -p cad-store-zip --test mate_symmetric_minor --locked
cargo test -p cad-store-zip --test mate_tangent_minor --locked
cargo fmt --all -- --check
cargo clippy -p cad-app -p cad-domain --all-targets --locked -- -D warnings
python3 scripts/check-file-size.py
```

本 lane 已执行的仅是非构建静态检查：`rustfmt --check --edition 2021` 于 7 个改动 Rust 文件
通过（格式化后用 `rustfmt` 原位重排，不改语义）；`wc -l` 确认 `app_assembly.rs` 991、
`assembly_sphere_concentric.rs` 995 等均 ≤1000。不涉及 GPU/渲染/前端/真实宿主，无截图或
运行证据；以上所有 cargo/门禁命令结果 NOT RUN。
