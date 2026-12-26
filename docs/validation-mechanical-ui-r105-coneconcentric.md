# 第 105 轮机械设计域：`MATE CONCENTRIC` 支持圆锥 B-Rep 面

分支：`solidworks/r105-coneconcentric`（工作树
`/home/zenglanmu/sources/rust/yacr-worktrees/r105-coneconcentric`，基于 main
`aa2130555`，含第 104 轮全部工作）。

**本 lane 的测试/编译/构建/tsc/截图与其余门禁脚本全部 NOT RUN**：只编辑了源码、
测试与文档，所有验证由主控统一运行。唯一实际运行过的检查是只读的
`python3 scripts/check-file-size.py`（PASS：`file-size OK: 7121 code file(s),
limit 1000 lines`）；它不是编译或测试证据。

## 范围与证据边界

- `MATE CONCENTRIC` 的轴引用从“只接受圆柱面”扩展为“圆柱面或圆锥面”：圆锥面
  （`BrepSurface::Cone`）按轴对齐/共线求解，轴向滑动自由度保留，`flipped` 翻转轴
  方向，`MATEFLIP` 仍可翻转圆锥的同轴心配合。
- 无 schema / `.ymodel` minor / 持久化字段 / `MateKind` / `CommandId` /
  `CommandPayload` 变更；不加新表、不加新列。圆锥同轴心配合仍写 `kind:
  "concentric"` 行、两个 `brep:face:` 子元素键，沿用 minor 78 档位（带 `flipped`
  时沿用既有对齐档位，不新增档位）。
- 不新增依赖、不改 Cargo patch；不改前端逻辑（仅同步一处源码注释）；无 i18n
  文案改动（现有 i18n 的 `assembly.mate.concentric` 只是“同轴心/Concentric”，
  不存在“两个圆柱面”式说明；`assembly.mates.pending` 描述的是相切，仍为圆柱面
  + 平面，保持不动）。
- 契约测试是合成的 `DrawingDatabaseBuilder` 夹具（无真实 GPU / 渲染 / 真机 /
  WebView 交互证据）；运行事实全部 NOT VERIFIED，等待主控运行。

## 轴引用模型（`crates/cad-app/src/assembly/assembly_mate.rs`）

`MateRef::Axis` 的 `radius` 由 `f64` 改为 `Option<f64>`：

```rust
Axis {
    anchor: Point3,
    direction: Point3,
    radius: Option<f64>, // Some(世界半径) = 圆柱面；None = 圆锥面
}
```

- 圆柱面（`BrepSurface::Cylinder`）：`anchor = placement.apply(origin)`，
  `direction = normalize(placement.apply_direction(axis))`，
  `radius = Some(|radius| * |placement.scale|)` —— 与第 98/99 轮数值逐字一致。
- 圆锥面（`BrepSurface::Cone`）：`anchor = placement.apply(origin)`（圆锥参考截面
  的圆心，在轴上），`direction = normalize(placement.apply_direction(axis))`，
  `radius = None`。圆锥没有等半径，且相切尚不支持圆锥，因此用 `None` 表达，
  不猜一个半径。
- `placement` 的缩放只影响圆柱半径；轴方向用 `apply_direction` 归一化（与圆柱
  相同），圆锥不需要缩放半径。`face.reversed` 对轴方向不翻转（与圆柱面的既有
  行为一致）；`flipped` 在求解时把目标轴取反。
- 该方案让 `Concentric` 的“任意 Axis”判定保持一处，`Tangent` 的“必须有半径”
  成为显式前置条件，避免新增并列枚举变体后各处 match 漏改。

## Concentric 求解规则（不变）

`sub_element_delta` 的轴分支逻辑未改：把第二个轴的方向转到第一个轴方向
（`flipped` → `-d1`），绕第二 anchor 旋转，再平移到第一轴的最近点；沿轴方向的
滑动分量被保留。`first`/`second` 可以是：

| 组合 | 结果 |
|---|---|
| 圆柱 + 圆柱 | 既有行为不变 |
| 圆锥 + 圆锥 | 轴共线、方向对齐、轴向滑动保留 |
| 圆锥 + 圆柱 | 轴共线、方向对齐、轴向滑动保留 |
| 圆柱 + 圆锥 | 同上 |

两侧 `radius` 均不参与 Concentric 计算，故圆锥的 `None` 不会 panic。

## Tangent 规则

- `Tangent` 仍只在圆柱面之间或圆柱面与平面之间求解；两个 Axis 都必须是
  `radius: Some(_)`。任一 Axis 为 `radius: None`（圆锥）在 `apply_mate` 校验阶段
  以既有码 `assembly.mate.tangent_reference` 拒绝，先于任何写入/事务/undo。
  覆盖：圆锥+平面、平面+圆锥、圆锥+圆锥、圆柱+圆锥、圆锥+圆柱。
- `mate_tangent.rs` 的三个 Axis 分支在 `radius?.abs()`（或轴-轴分支的
  `first_radius?` / `second_radius?`）处返回 `None`，无 `unwrap`，不会 panic。
  圆柱面/平面、圆柱面/圆柱面的旋转与平移数值逻辑逐字未改，并有既有单元测试
  继续覆盖。
- `MATEFLIP`：`Concentric`（含圆锥）仍可翻转；`Tangent` 仍按
  `mateflip.unsupported_kind: tangent` 拒绝（既有测试不变）。

## 拒绝码（无新码）

| 码 | 条件 |
|---|---|
| `assembly.mate.concentric_reference` | 整组件、整实体、平面/平面、边/边、圆锥/平面、面/边、圆锥面配合非 Concentric 的子元素配合（如 Coincident/Parallel/Perpendicular）；文案已更新为 “two cylindrical or conical face references” / “a cylindrical or conical face reference is only accepted by a concentric or tangent mate” |
| `assembly.mate.tangent_reference` | 任一侧 Axis 为圆锥（`radius: None`）或其它非圆柱/非平面参考；文案保持既有 “two cylindrical face references or one cylindrical face reference and one planar face reference” |
| `assembly.mate.symmetric_reference` | 圆锥轴面不能充当对称配合的平面面（既有码，行为随 Axis 解析扩展） |
| `assembly.mate.unsupported_reference` | 仍用于球面/环面/NURBS 等未解析子元素；文案提到圆柱或圆锥面（`concentric`；`tangent` 只接受圆柱） |
| `assembly.mate.value` / `PermissionDenied` | 与既有 Concentric 相同（标量拒绝、Viewer 拒绝） |

由于 `resolve_mate_ref` 现在把圆锥面解析为 `Axis`，`canonical_sub_element`
也接受 `brep:face:*` 圆锥键：圆锥面可以进入配合选择，随后由具体配合种类按上表
拒绝或求解；`retain_valid_mates` 在重开时保留圆锥 axis 引用，不会再把它当作
无效子元素丢弃。

## 测试（`crates/cad-app/tests/assembly_cone_concentric.rs`，新增）

夹具：`cone_body`（face 0 = `BrepSurface::Cone { origin, axis, ref_dir, radius: 3,
sin_half_angle: 0.6, cos_half_angle: 0.8 }`，face 1 = 平面，单三角显示网格）、
`cylinder_body`（face 0 = 半径 3 圆柱，face 1 = 平面）、`component_database`
（整组件 INSERT 夹具）。数据库：圆锥 A `(0,0,0)` 轴 Z、圆锥 B `(10,5,7)` 轴 X、
圆柱 C `(20,8,4)` 轴 Y。

1. `two_conical_faces_are_concentric_and_resolve_idempotently`：两圆锥面同心 →
   轴对齐、共线、轴向滑动保留（z=7）；二次求解 `objects` 为空、配合不重复。
2. `a_flipped_conical_concentric_mate_reverses_the_axis_and_survives_reopen`：
   `MATEFLIP` 后轴反转、滑动保留；快照 mates 行为 `concentric`、
   `sub_elements = ["brep:face:0/0","brep:face:0/0"]`、无 `value`、
   `flipped = true`；重开 `install_snapshot` 后保留并二次求解，移出轴线后拉回且
   `flipped` 方向保持、滑动保留。
3. `a_conical_face_and_a_cylindrical_face_are_concentric_in_either_order`：
   圆锥+圆柱与圆柱+圆锥两个选择顺序均共线并保留滑动（期望滑动 4 与 −8）。
4. `a_concentric_cone_mate_is_one_undo_record`：一次配合只增加一个 undo 深度、
   对象被移动；UNDO 恢复原 anchor/axis，会话 mate 行保留（与既有 mate 语义一致）。
5. `tangent_refuses_conical_faces_by_name`：五种含圆锥组合全部以
   `assembly.mate.tangent_reference` 拒绝且不落 mate 行。
6. `concentric_refuses_non_axis_references_and_cone_faces_need_concentric_or_tangent`：
   整组件、整实体、平面/平面、圆锥/平面、边/边、圆锥/边仍按
   `assembly.mate.concentric_reference` 拒绝；Coincident/Parallel/Perpendicular
   拒绝圆锥轴面；Symmetry 拒绝圆锥面；Viewer 模式 `PermissionDenied`。

既有测试同步：

- `crates/cad-app/src/assembly/mate_tangent.rs`：测试 `MateRef::Axis` 构造改用
  `radius: Some(3.0)`；新增 `cone_axis` 辅助与“圆锥/平面、平面/圆锥、圆锥/圆锥、
  圆锥/圆柱（两顺序）均 `None`”断言。
- `crates/cad-app/src/assembly/assembly_mate.rs` 与
  `crates/cad-app/src/assembly/mate_symmetric.rs`：测试 `Axis` 构造改用
  `radius: Some(3.0)`，断言未放宽。
- `crates/cad-app/tests/assembly_concentric_mate.rs`、
  `assembly_tangent_mate.rs`、`assembly_tangent_cylinder.rs` 无需改动（圆柱/
  平面行为不变，既有断言继续成立）。
- 未改 `crates/cad-store-zip/tests/mate_concentric_minor.rs`：本轮无新 kind/
  field，`concentric` 行继续落在 minor 78 档位。

## 文件清单

- `crates/cad-app/src/assembly/assembly_mate.rs`（`Axis.radius: Option<f64>`、
  Cone 分支；996 行）
- `crates/cad-app/src/assembly/mate_tangent.rs`（`radius?` 守卫与单测）
- `crates/cad-app/src/assembly/mate_symmetric.rs`（单测构造）
- `crates/cad-app/src/assembly/transform_is_noop.rs`（注释）
- `crates/cad-app/src/app_assembly.rs`（Tangent 只接受 `radius: Some` 的轴；
  Concentric/unsupported 文案）
- `crates/cad-domain/src/assembly.rs`（`MateKind` 文档；无 serde/布局变更）
- `crates/cad-domain/src/ymodel/mod.rs`（minor 78 文档注释，无行为变更）
- `crates/cad-store-zip/src/minor/format_minor_plain.rs`（minor 78 文档注释，无
  档位/门禁变更）
- `crates/cad-app/tests/assembly_cone_concentric.rs`（新增，704 行）
- `apps/desktop-ui/src/domains/assembly/mate-types.ts`（仅注释）
- `docs/validation-mechanical-ui-r105-coneconcentric.md`（本文件）

## 主控验证命令（本 lane 全部 NOT RUN）

```bash
# 新契约测试
cargo test -p cad-app --test assembly_cone_concentric --locked

# 既有装配配合契约（回归）
cargo test -p cad-app --test assembly_concentric_mate --locked
cargo test -p cad-app --test assembly_tangent_mate --locked
cargo test -p cad-app --test assembly_tangent_cylinder --locked
cargo test -p cad-app --test assembly_face_mate --locked

# 单元测试（Radius Option / cone tangent 拒绝）
cargo test -p cad-app assembly::mate_tangent --locked
cargo test -p cad-app assembly::assembly_mate --locked
cargo test -p cad-app assembly::mate_symmetric --locked

# 既有 minor 档位回归（无需新档位，确认未意外抬高）
cargo test -p cad-store-zip --test mate_concentric_minor --locked

# 格式化/静态检查（本 lane 未运行；行数检查已单独运行并通过）
cargo fmt --all -- --check
cargo check -p cad-app --all-targets --locked
```

以上命令全部 NOT RUN；`python3 scripts/check-file-size.py` 已在 lane 内运行并通过
（仅行数检查，见文首）。运行结果与证据边界由主控补充。

## 风险点

1. **无新 minor 档位**：圆锥配合复用 `concentric` 行，无新字段；旧 reader
   按 78 档读取后仍能解析（圆锥面键对旧构建是 `brep:face:` 键，重解时若旧构建
   不认识 `BrepSurface::Cone` 会解析失败并静默跳过该 mate —— 这与既有未知表面
   的保留语义一致，但跨版本行为由主控按现有兼容策略确认）。
2. **圆锥面的几何语义**：本轮只使用圆锥的轴（参考截面圆心 + 轴方向），不约束
   母线、半顶角或参考截面半径；两圆锥同轴后轴向滑动仍自由。
3. **`radius: Option<f64>` 的判别**：`None` 仅代表“非圆柱轴（圆锥）”，当前没有
   其它轴类表面；若未来加入其它轴类表面，需重新审视该 Option 语义并新增判别。
4. **`assembly.mate.*` 文案变化**：Concentric/unsupported_reference 英文文案加入
   conical 字样；现有测试只断言稳定码前缀，未改任何码值。
