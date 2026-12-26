# Round 116 — TANGENT 约束持久化 side（`.ymodel` minor 90）

范围：2D 草图 `TANGENT` 约束（LINE 与 CIRCLE/ARC 相切）把侧别
（`+1.0` / `-1.0`）持久化到既有 `tables/constraints.json` 行的 `value` 字段；
`.ymodel` 顶层 minor 从 89 升到 90。无新命令、无新语法、无 UI 变化、无 schema 表变化。

## 1. side 定义（与旧求解器一致）

坐标约定（与 `Constraint::Tangent` 及 `signed_line_distance` 相同）：

- LINE `a -> b`，`u = (b - a) / |b - a|`；
- CIRCLE/ARC 圆心 `c`，半径 `r`；
- 有符号距离 `signed = cross(u, c - a) = u.x * (c.y - a.y) - u.y * (c.x - a.x)`；
  圆心在 `a -> b` 左侧为正、右侧为负。
- 侧别 `side = if signed < 0 { -1 } else { +1 }`（`signed == 0` 视为 `+1`；
  退化线沿用 `signed_line_distance` 的 `+1` 默认，随后求解器报
  `SolveError::Degenerate`）。

创建 `GEOMCONSTRAINT TANGENT` 时由应用层从**当前几何**按上述公式计算 side，
写入 `ConstraintRelation.value = Some(side)` 与 `ConstraintRow.value = Some(side)`。

## 2. 行 value 契约（`cad-domain`）

`ConstraintRow { kind, entities, value, fixed }` 行形状不变。

- `TANGENT`：`value` 可为 `None`（旧行/无 side，兼容）或 `Some(±1.0)`
  （有限且严格等于 `1.0` 或 `-1.0`）。`0.0`、`±2.0`、`NaN`、`Infinity` 等由
  `ConstraintTable::validate` 以 `constraint.value: TANGENT row {index} stores
  the side as +1 or -1, got {value}` 拒绝。
- 其它无值 kind（`concentric`/`midpoint`/`symmetric`/`pierce` 等）仍不得带
  `value`（`constraint.value: row ... is not dimensional`）；有值 kind 规则不变。
- `fixed` 规则不变（仅 `fix` 行可带 `fixed`）。
- JSON 往返：`value ±1` 正常写出/读回；`None` 行省略 `value` 键（旧 JSON 不变）。

## 3. 求解器（`cad-constraint`）

`Constraint::Tangent.side` 由 `f64` 改为 `Option<f64>`：

- `Some(s)`：校验 `s` 有限且为 `±1`（否则 `SolveError::InvalidTangentSide`），
  残差仍为 `signed - s * radius`（与原先带 side 的公式逐字一致，单位不变）。
  零残差要求 `signed = s * r`：当几何在存储侧时收敛到该侧相切；当几何当前在
  相反侧时求解把几何拉回存储侧（半径受约束时 `signed ≈ s * r`）。
- `None`（旧行）：每次按当前几何推导 `side = if signed < 0 { -1 } else { +1 }`，
  残差 `signed - side * radius`——即旧应用层“每次求解从当前几何重算 side”的
  行为，保持当前侧。
- 退化线/半径变量缺失等错误路径沿用既有 `Degenerate` / `RadiusIndexOutOfRange`。

> 说明：求解器的半径变量无正号约束（既有契约：非正半径是残差而不是求解错误，
> 由应用层写回时拒绝）。因此新求解器测试用 `Constraint::Radius` 钉住 `r = 2`
> 来断言 `signed ≈ ±2`；无半径驱动的自由半径相切仍可调整半径，这是第 115
> 轮之前的既有行为，本轮未改变。

## 4. 应用层（`cad-app/src/constraint/*`）

- `apply_tangent_constraint`：`selection_tangent_entities` 选出 LINE 与
  CIRCLE/ARC 后，按当前几何计算 side，关系规范化为 line-first，`value = Some(side)`。
- 重复施加同一无序 pair：先移除已有同 pair 的 `Tangent` 关系，再推入新关系
  （单条关系）；因此**重新施加 `TANGENT` 会按当前几何刷新存储 side**，不会
  产生重复冲突行（与 `FIX`/`ANGULAR`/尺寸的替换语义一致）。
- `relation_constraints`：`SketchConstraint::Tangent` 把 `relation.value`
  映射到 `Constraint::Tangent.side`：`Some(±1)` 原样传入（其它值报
  `constraint.tangent_side`），`None` 传 `None`（求解器按当前几何推导）。
- `relations_to_table` / `relations_from_table` 复用既有 `value` 字段，无需新字段。
- `solve_relations` / `solve_imported_relations` / `loaded_constraint_residual`
  经同一 `relation_constraints` 路径使用存储 side；打开（`install_snapshot`）
  期间只做“可解性校验”（`loaded_constraint_residual`），不重写已保存几何；
  下一次求解（如应用新的约束）即使用存储 side。
- `DELCONSTRAINT`、undo 语义、report/writeback 不变；`cad_status.constraintGlyphs`
  不读取 `value`，预计无变化。

## 5. `.ymodel` minor 90 与读门禁

- `cad-db::DocumentSnapshot::has_tangent_side()`：约束表中存在
  `kind == "tangent"` 且 `value` 存在且非 null（新文件
  `crates/cad-db/src/snapshot/tangent_side_tier.rs`）。
- `cad-store-zip/src/minor/format_minor_plain.rs`：
  `FORMAT_MINOR_TANGENT_SIDE = 90`；`document_minor` **最先**判
  `has_tangent_side()` → 90，其后依次 `pierce` → 89、`fix` → 88、
  `midpoint/symmetric` → 87、`tangent`（无 side）→ 86、…；
  旧 tangent 行（无 `value`）仍为 86。
- `crates/cad-domain/src/ymodel/mod.rs`：`FORMAT_MINOR: u32 = 90`。
- 读门禁（`read/max_entry_bytes.rs`）：`manifest.format.minor < 90` 且
  `has_tangent_side()` → `unsupported_minor`，拒绝而不是静默接受/丢弃侧别。
  理由：minor-89 及更早读取端的域校验把 `value` 视为非尺寸 kind 禁止的字段
  （`constraint.value: row ... is not dimensional`），旧读取端无法表示该 side。
- minor 测试同步：`tangent_constraint_minor.rs`、`fix_constraint_minor.rs`、
  `constraint_more_minor.rs`、`pierce_constraint_minor.rs` 中
  `FORMAT_MINOR == 89` 断言改为 90；`archive_two_writes...` 的常量断言改为 90；
  `minor.rs` 顶层档位测试改为 `FORMAT_MINOR_TANGENT_SIDE == FORMAT_MINOR`。

## 6. Connector（DXF/DWG）

- 导入：`ACTANGENTCONSTRAINT` 仍只映射 entities/几何，`ConstraintRow.value = None`
  （不发明 DXF 字段；读入端按旧行兼容，求解器从当前几何推导 side）。
- 导出：`ConstraintKind::Tangent` 只按 entities/几何创建 `ACTANGENTCONSTRAINT`，
  不读取 `row.value`，不把 `±1` 当半径/距离；新增测试验证带
  `value: Some(1.0)` 的 Tangent 行可导出并重新导入后 `value` 为 `None`。
- 既有导出/导入测试的 Tangent 行原本 `value: None`，不受影响。

## 7. 本轮测试清单（静态编写，全部 NOT RUN）

- `crates/cad-domain/src/constraint.rs`：`tangent_stores_either_side_and_round_trips_through_json`、
  `tangent_rejects_a_side_other_than_plus_or_minus_one`、`tangent_needs_two_entities`、
  既有无值旧行 round-trip 测试保持。
- `crates/cad-constraint/src/tangent_side_tests.rs`（新测试模块，注册在 `lib.rs`）：
  `tangent_stored_side_drives_the_placement_from_either_starting_side`、
  `tangent_without_a_stored_side_keeps_the_current_side`；既有求解器测试的
  `side: 1.0`/-1.0 改为 `Some(...)`。
- `crates/cad-store-zip/tests/tangent_side_minor.rs`（新）：90 round-trip、
  legacy tangent 86、pierce 89、fix 88、midpoint/symmetric 87、普通 33/4、
  minor 89 带 side 读 `unsupported_minor`、minor 89 无 side 仍可打开、
  `FORMAT_MINOR == 90`。
- `crates/cad-app/tests/constraint_roundtrip/constraint_roundtrip_tangent_side.rs`
  （新，注册在 `constraint_roundtrip.rs`）：
  `tangent_stores_the_current_side_in_the_relation_and_the_row`、
  `tangent_side_survives_snapshot_install_and_keeps_the_side`、
  `tangent_legacy_row_without_a_side_loads_and_keeps_the_current_side`、
  `stored_side_is_used_when_the_loaded_graph_is_solved_again`（半径钉住 2，
  验证重开后应用新约束按存储 side 重新求解）、
  `conflicting_stored_side_on_pinned_geometry_refuses_the_load`（FIX 钉住几何 +
  相反 side → `constraint.conflict_on_load`，零安装/零事务）、
  `repeating_tangent_refreshes_the_stored_side_from_current_geometry`。
  既有 `constraint_roundtrip_tangent.rs` 的 `value == None` / 行无 value 断言
  同步为 `Some(±1.0)` / 行 value ±1，并补 -side、arc、重复施加断言。
- `crates/cad-connector-acadrust/src/tests_export_constraints.rs`：
  `a_tangent_side_is_not_a_dxf_field_and_imports_without_a_side`。

## 8. 主控验证命令（全部 NOT RUN）

```bash
# 域校验与 JSON 往返
cargo test -p cad-domain constraint --locked

# 求解器 side Some/None
cargo test -p cad-constraint --locked

# store minor 90 与读门禁（含更新的 86–89 旧档断言）
cargo test -p cad-store-zip --test tangent_side_minor --locked
cargo test -p cad-store-zip --test tangent_constraint_minor --locked
cargo test -p cad-store-zip --test constraint_more_minor --locked
cargo test -p cad-store-zip --test fix_constraint_minor --locked
cargo test -p cad-store-zip --test pierce_constraint_minor --locked
cargo test -p cad-store-zip minor --locked
cargo test -p cad-store-zip --test archive --locked

# 应用层约束往返
cargo test -p cad-app --test constraint_roundtrip --locked

# connector 导出/导入
cargo test -p cad-connector-acadrust constraints --locked

# 门禁
cargo fmt --all -- --check
python3 scripts/check-file-size.py
python3 scripts/check-file-naming.py
```

以上验证本轮**全部 NOT RUN**（lane 只编辑源码/测试/文档，未运行任何
`cargo test`/`cargo build`/`cargo check` 或前端/截图命令）。运行/真机/GPU 均
NOT VERIFIED；本轮为纯合成契约与单元测试层面的变更。

## 9. 风险点

1. 求解器半径变量无正号约束：自由半径的相切在“存储 side 与当前几何相反”时
   最小范数解可能通过负半径满足，应用写回会以 `constraint.radius_invalid`
   拒绝；有半径驱动（`DIMCONSTRAINT RADIUS`）或 `FIX` 时几何按存储 side 拉回。
   若主控希望无半径约束时也强制拉回几何，需要额外的半径正号/权重设计（本轮
   未扩大求解器契约）。
2. `install_snapshot` 只校验 `loaded_constraint_residual`，不把加载时的解写回
   几何（既有行为）；若存档几何位于存储 side 的相反侧但图本身可解，打开成功
   且关系保留存储 side，下一次求解才移动几何。
3. 重复 `GEOMCONSTRAINT TANGENT` 会刷新存储 side（按当前几何），不是 no-op；
   行为已在实现注释与本文件说明，并有测试钉住。
4. Connector 不持久化 side（DXF/DWG 无对应字段），导入后为 `None`（旧行为）；
   若未来需要无损 DXF 往返，需要单独的扩展数据方案。
