# 验证记录：机械设计域第 205 轮 — 真实功能抑制（`FEATURESUPPRESS`/`FEATUREUNSUPPRESS` 重建目标体几何，lane `truesuppression`）

分支：`solidworks/r205-truesuppression`（工作树
`/home/zenglanmu/sources/rust/yacr-worktrees/r205-truesuppression`，基于 main `2046ffed2`，
含第 204 轮全部工作）。

**本 lane 的 `cargo test`、`cargo check`、`cargo build`、`cargo clippy`、`cargo fmt --all -- --check`、
`npm test`、`npm run build`、门禁脚本与截图全部 NOT RUN**：只编辑了源码、测试与本文档，所有验证由主控
统一运行。运行事实全部 **NOT VERIFIED**。本 lane 未改依赖/patch、schema/minor、命令 ID/i18n/前端/插件；
无新增诊断码（复用 `feature.suppressed`/`feature.unsuppressed`、`feature.rebuild_*` 与
`unsupported-runtime: solid-modeler`）。

## 1. 本 lane 文件

| 文件 | 内容 |
|---|---|
| `crates/cad-app/src/feature_suppress.rs`（136 → 约 300 行） | 真几何重建：计算 `rows_after`、`base_order`、`first_suppressed`，按前缀调用 `rebuild_feature_chain`，经 `solid_body` 生成新 `Body3d` 并替换目标体 geometry；同时保留 display state 写入与 `DrawingPatch`（before/after entity + before/after state）；无 modeler 时非 base 抑制按既有 `CadError::Unsupported("unsupported-runtime: solid-modeler")` 拒绝；base 行/target 无 Extrude base 走旧显示-only 回退；模块文档重写 |
| `crates/cad-app/src/command_id/ids.rs`（仅 2 行文档注释） | `FeatureSuppress`/`FeatureUnsuppress` 注释更新为“抑制/重建并隐藏、解除抑制并重建” |
| `crates/cad-cli-tools/tests/solid_feature_ops.rs`（r192，764 → 约 770 行） | 3 个测试的断言/文档按新事实同步（§3）；ROLLBACK/FEATUREDELETE/REORDER/非法 order 测试不变 |
| `crates/cad-cli-tools/tests/solid_feature_suppress_geometry.rs`（新增，671 行，7 个 `#[test]`） | 真实内核 `FEATURESUPPRESS`/`FEATUREUNSUPPRESS` 几何：base+cut、base+shell+cut、undo/redo、快照重开、双 cut 前缀、base 行显示-only、无 modeler 零写入；复用 `tests/common/solid_feature_ops_helpers.rs` |
| `crates/cad-app/src/tests/drawing/extrude_profile/feature_suppress.rs`（102 → 338 行，2 个旧测试 + 3 个新测试） | 旧 base-only 显示路径测试保留；新增 fake modeler 下游 cut 抑制/解除/undo 调用序列与无 modeler 零写入 + base 回退测试 |
| `AGENTS.md`（第 252 行一处句子） | `FEATURESUPPRESS/UNSUPPRESS` 描述更新为按首个被抑制行前缀重建几何并隐藏、base 行显示-only 回退、无 modeler 非 base 抑制按既有 Unsupported 拒绝 |
| `docs/validation-mechanical-ui-r205-truesuppression.md`（新增） | 本记录 |

## 2. 实现（只读源码核对后编辑）

### 2.1 算法（`crates/cad-app/src/feature_suppress.rs`）

1. 与旧实现相同的前置：校验 payload（`FeatureToggle { order, suppressed }` 与命令一致）、找历史行
   （`feature.suppress_missing`）、找目标实体（必须 `Body3d`，`feature.suppress_not_body`）、
   `row.suppressed == suppress` → `feature.suppress_unchanged` no-op（无 revision/undo）。
2. 构造 `rows_after = session.feature_history.clone()`，仅把 `order == 输入 order` 的行
   `suppressed = suppress`（**其它行标志不变**；不把 `rows_after` 写回 session 的其它行）。
3. `base_order` = 该 target 的 `FeatureOperation::Extrude` 行最小 order；
   `first_suppressed` = 该 target 上 `suppressed == true` 行的最小 order（`rows_after` 视图）。
4. `rebuild_rows` 决策（`Option<Vec<FeatureHistoryRow>>`，`None` = 旧显示-only 回退）：
   - `base_order == None`（revolve/sweep/loft 等无 Extrude base 的 target）→ `None`（显示-only）。
   - `Some(base), Some(first)` 且 `first <= base`（base 行自身或 base 之前的行被抑制）→ `None`
     （无 base 可重建；base 行抑制保持显示-only）。
   - `Some(_), Some(first)`（下游行是最早被抑制行）→ 取 `rows_after` 中同 target 且 `order < first`
     的行（即“首个被抑制行 order 之前”的前缀），调用
     `self.rebuild_feature_chain(document_id, row.target, &prefix, None, None, session.generation)`。
   - `Some(_), None`（toggle 后无任何被抑制行；只可能是解除抑制）：
     - 若该 target 只有 base 行（`has_downstream_rows == false`）→ `None`（显示恢复；单行链的几何
       不可能是被下游抑制改过的）；
     - 否则（链上有下游行）取该 target 全部行（全链）重建。这样解除 base 行时不会沿用此前
       下游抑制留下的旧几何（序列“抑制 cut → 抑制 base → 解除 cut → 解除 base”会正确重放全链）；
       代价是 base-only 抑制只对单行链免 kernel。
5. 重建成功后：`solid_body(outcome.brep, self.solid_tessellator.as_deref())?` 生成新 `Body3d`（与
   `FEATUREEDIT`/`FEATUREDELETE`/`FEATUREREORDER`/`ROLLBACK` 同一 helper，
   `crates/cad-app/src/app_drawing/solids/solid_body.rs`：精确 `BodyExact::Exact(brep)` +
   tessellator/中性路径 display mesh/edges/tolerance/precision/completeness，kernel_record 随
   `BrepData` 保留）；`after.geometry = SemanticGeometry::Body3d(Box::new(body))`，`after` 的其它
   字段（id / object.type_key / layer / space / draw_order 等）从 `before` clone 保持不变。
6. 任何重建错误（无 modeler → `CadError::Unsupported("unsupported-runtime: solid-modeler")`；
   `rebuild_feature_chain` 的 `feature.rebuild_*` / `shell.*` / `solid.kernel_failed` /
   `feature.rebuild_kernel_busy`；`solid_body` 的 `solid.tessellation_failed`）在事务/发布之前以 `?`
   传播，**零写入**（无 revision、无 undo、无 history 标志变化、无显示变化）。
7. 显示状态：`after_state = before_state.clone()`，`transparency = if first_suppressed.is_some() {
   EntityTransparency::Explicit(0.0) } else { EntityTransparency::ByLayer }`（任意被抑制行 → 隐藏；
   无被抑制行 → ByLayer）。即使显示-only 回退也应用此规则。
8. 单事务（`next_transaction_id`）：有几何重建时 `staged.update_entity(after.clone())?`；总是
   `staged.update_entity_display_state(row.target, &after_state)?`；`commit()`。
9. `DrawingPatch { id: row.target, before: Some(before), after: Some(after), before_state: Some(before_state),
   after_state: Some(after_state) }`；`publish_candidate(..., DrawingUndoRecord::entity_only(transaction,
   label, vec![patch]))`。
10. 发布成功后：按 `outcome.values` 更新该 target 对应 order 行的 `value`（与 `FEATUREEDIT` 相同），
    再把输入 order 行的 `suppressed = suppress`。
11. 诊断 code 不变（`feature.suppressed` / `feature.unsuppressed`），message 末尾按实际给
    “the body geometry was rebuilt through the rows before the first suppressed feature” /
    “the body geometry was rebuilt through the full applied chain” / “downstream rows on the same target
    are filtered from the tree” 之一（旧测试只断言 code，不断言 message）。

### 2.2 显示/undo/redo 与 `reconcile_suppression`（既有机制保持）

- undo/redo 应用 `DrawingPatch`：undo 恢复 `before` 实体（旧几何）与 `before_state`（旧透明度），
  redo 恢复 `after` 实体（重建几何）与 `after_state`，**一个撤销步**同时还原几何与显示。
- `application_session_dispatch.rs` 在 Undo/Redo 后调用 `reconcile_extrude_values` 与
  `reconcile_suppression`（未改）：`reconcile_suppression` 对每个 Body3d target 按透明度把**该 target
  的所有行**置 `suppressed = opacity <= 0.001`。因此：
  - undo 抑制 → 恢复 ByLayer → 该 target 所有行标志清 `false`；
  - redo 抑制 → 恢复 Explicit(0) → 该 target 所有行（含 base 行）标志变 `true`。这是既有整 target
    同步语义，本轮按实际接受并在新测试断言/文档记录。
- 快照打开（`install_snapshot.rs`）按 `tables/feature-history.json` 原样装载行标志，不调用
  `reconcile_suppression`；抑制后几何（已重建）+ 隐藏状态 + 标志一起随 `.ymodel` 往返。

### 2.3 base-only / 无 modeler 行为

- 抑制 base 行（`first_suppressed == base_order`）：不调用重建、不改几何，仅显式 0 透明 + 标志；
  目标仍有 `Body3d` 几何且可见性隐藏。
- 解除 base 行且该 target 只有 base 行：不重建，仅透明度回 `ByLayer` + 标志清 false（旧测试
  `feature_suppress.rs` 的 base 路径即此，单行链）。
- 解除 base 行但该 target 有下游行（或解除非 base 行后仍有/已无被抑制行）：按前缀/全链重建。
- 无 modeler 抑制非 base 行（需要重建）：`CadError::Unsupported("unsupported-runtime: solid-modeler")`，
  在事务之前拒绝，零写入；无 modeler 抑制 base 行仍走显示-only 成功（新测试覆盖）。

## 3. 旧测试同步（逐项旧 → 新）

### 3.1 `crates/cad-cli-tools/tests/solid_feature_ops.rs`（r192，真实内核）

| 测试 | 旧断言 | 新断言 |
|---|---|---|
| `suppressing_the_cut_row_hides_the_target_and_undo_restores_the_display_state` | 抑制 cut 后 `stored_brep == before_brep`、体积仍 24000 − 200π；undo 后 brep 不变 | 抑制 cut 后 `stored_brep != before_brep`、体积 **24000**（base 重建，cut 被跳过）；undo 后 brep 逐字段恢复 `before_brep`、体积回 **24000 − 200π**、ByLayer、标志清 |
| `unsuppressing_the_cut_row_revives_the_display_and_keeps_the_real_cut` | 抑制后未断言体积；解除后体积 24000 − 200π | 抑制后新增断言体积 **24000**；解除后仍 **24000 − 200π**、ByLayer、cut 行 `Some(8)`。其余断言不变 |
| `a_suppressed_cut_chain_roundtrips_through_a_snapshot_reopen` | 快照重开后抑制体体积 **24000 − 200π**；解除后体积 **24000 − 200π** | 重开后抑制体体积 **24000**（已重建的 base）；解除后重建全链 → **24000 − 200π**。行/标志/隐藏/`feature.unsuppressed` 断言不变 |
| `rollback_zero_rebuilds_the_base_and_rollforward_restores_the_real_cut` | 不变 | 不变（ROLLBACK/ROLLFORWARD 仍按全链忽略 suppression 行标志；本测试无抑制行） |
| `deleting_the_cut_row_rebuilds_the_base_and_undo_restores_only_the_geometry` | 不变 | 不变 |
| `reordering_two_independent_cut_rows_swaps_the_history_and_keeps_the_volume` | 不变 | 不变 |
| `invalid_feature_operations_refuse_without_writing` | 不变 | 不变（`feature.suppress_missing` 等拒绝仍在任何写入前） |

模块文档（顶部）同步改写“display/tree operations → real chain edit”语义。

### 3.2 `crates/cad-app/src/tests/drawing/extrude_profile/feature_suppress.rs`

- 两个旧测试（`suppressing_an_extrude_hides_its_body_and_undo_restores_it`、
  `unsuppress_restores_the_display_state_and_rejects_unknown_orders`）**断言未改**：均只抑制/解除 base
  order 0，走显示-only 回退，不触发重建（`with_modeler` 的 `FakeExtrudeModeler` 调用计数不变）。
- 新增 3 个测试（fake `FakeCutModeler`，`cut_app()` + 手写 base Extrude order0 `Some(5)` + cut
  BooleanSubtract order1 `Some(2)`）：
  - `suppressing_a_downstream_cut_rebuilds_the_base_and_unsuppressing_replays_the_chain`：抑制 order1
    只产生 1 次 `Extrude{curves:4,distance:5}`（base），显示 Explicit(0)；解除后顺序为 base Extrude
    (5) → cutter Extrude (2) → Subtract（累计 4 次调用），ByLayer。
  - `undo_after_a_downstream_suppression_restores_the_body_and_clears_the_flag`：undo 恢复几何与
    ByLayer、清标志、无新内核调用。
  - `a_downstream_suppression_without_a_modeler_is_refused_without_writing`：`set_solid_modeler(None)`
    后抑制 order1 报错含 `solid-modeler`，revision/undo/history/geometry/display 全不变；随后抑制
    order0 成功（显示-only，几何不变）。
  - `releasing_a_base_row_on_a_chain_with_downstream_rows_replays_the_full_chain`：base+cut 链上
    抑制 cut → 抑制 base → 解除 cut（base 仍抑制，始终保持隐藏与 1 次调用）→ 解除 base：因为链有
    下游行，重放全链（累计 4 次调用：base、base、cutter、Subtract）、ByLayer、两行标志 false。

## 4. 新真实内核测试断言与闭式体积（`solid_feature_suppress_geometry.rs`）

Fixture 同 r177/r192/r204：40 × 30 × 20 base = **24000**；cut r=5 depth 8 移除 200π（**24000 − 200π
≈ 23371.681**）；base+shell（wall 2，默认 +Z 开口）= **7152**；shell 上 cut r=5 depth 8 只移除底板
（高 2）= **7152 − 50π ≈ 6994.920**；双不相交 cut（r=5 depth 8 @(20,15) + r=4 depth 5 @(10,10)）=
**24000 − 280π ≈ 23120.354**。测量 `MASSPROP`（`massprop.object` volume），相对容差 1e-6。

| 测试 | 场景 | 断言 |
|---|---|---|
| `suppressing_the_cut_row_rebuilds_the_base_only_and_unsuppressing_restores_the_cut` | base+cut → `FEATURESUPPRESS 1` → `FEATUREUNSUPPRESS 1` | 抑制：`objects=[body]`、revision/undo +1、历史 len 2、base 行/`cut 行`、row1 suppressed、row0 活跃、Explicit(0)、B-rep 改变、体积 **24000**、`live_feature_history` len 2 且 `live[1].suppressed`；解除：revision/undo +1、row1 false、ByLayer、体积 **24000 − 200π** |
| `suppressing_rows_of_a_shell_chain_rebuilds_the_prefix_before_the_first_suppressed_row` | base+shell(2)+cut（7152 − 50π）→ 抑制 cut 2 → 解除 → 抑制 shell 1 → 解除 | 抑制 cut：体积 **7152**、隐藏、row2 suppressed；解除：**7152 − 50π**、ByLayer；抑制 shell：体积 **24000**（下游 cut 虽未抑制也被跳过）、隐藏、row1 suppressed、row2 仍活跃；解除 shell：**7152 − 50π**、ByLayer；历史 len 3、base/shell/cut 行不变 |
| `undo_and_redo_restore_the_geometry_display_and_flags` | base+cut → 抑制 cut → Undo → Redo | Undo：体积 **24000 − 200π**、ByLayer、两行标志 false、revision +1、undo_depth −1；Redo：体积 **24000**、隐藏、两行标志均 true（`reconcile_suppression` 整 target 同步）、revision +1、undo_depth 回原值 |
| `a_suppressed_shell_chain_roundtrips_through_a_snapshot_reopen` | base+shell+cut → 抑制 cut → `snapshot_document`（`has_kernel_record()`）→ `reopen_snapshot` → 解除 cut | 重开：历史 len 3、row2 suppressed、隐藏、体积 **7152**；解除：revision/undo +1、row2 false、ByLayer、体积 **7152 − 50π** |
| `suppressing_two_cut_rows_rebuilds_the_prefix_before_each_first_suppressed_row` | base+cut1(1)+cut2(2)（24000 − 280π）→ 抑制 1 → 抑制 2 → 解除 1 → 解除 2 | 抑制 1：**24000**；抑制 2：仍 **24000**；解除 1：**24000 − 200π**（前缀 base+cut1，cut2 仍 suppressed → 仍隐藏）；解除 2：**24000 − 280π**、ByLayer；各步行标志精确断言 |
| `suppressing_the_base_row_stays_display_only_and_releasing_it_replays_the_chain` | base+cut（24000 − 200π）→ 抑制 base 0 → 解除 base 0 | 抑制 base：B-rep 逐字段不变、体积 **24000 − 200π**、Explicit(0)、row0 suppressed/row1 活跃；解除 base（链有下游行）：全链重放、体积 **24000 − 200π**、ByLayer、row0 false |
| `suppressing_a_downstream_row_without_a_modeler_refuses_without_writing` | base+cut → `set_solid_modeler(None)` → 抑制 1 → 抑制 0 | 抑制 1：错误文本含 `solid-modeler`、revision/undo/history/B-rep/透明度（ByLayer）全不变；抑制 0：成功（显示-only）、Explicit(0)、B-rep 不变、体积 **24000 − 200π** |

（第 1 项的 `assert_ne!(stored_brep, before_brep)` 与 `MASSPROP` 体积在目标体隐藏（Explicit(0)）时读取，
验证隐藏体几何更新后仍可测量。）

## 5. 主控验证命令（本 lane 全部 NOT RUN，**NOT VERIFIED**）

```bash
cargo test -p cad-cli-tools --test solid_feature_suppress_geometry --locked
cargo test -p cad-cli-tools --test solid_feature_ops --locked
cargo test -p cad-app --lib feature_suppress --locked
cargo test -p cad-app --lib feature --locked
cargo check -p cad-app -p cad-cli-tools --all-targets --locked
cargo clippy -p cad-domain -p cad-db -p cad-store-zip -p cad-app -p cad-ui-core -p cad-host -p cad-constraint -p cad-connector-acadrust -p cad-kernel-solidcore -p cad-cli-tools --all-targets --locked -- -D warnings
cargo fmt --all -- --check
python3 scripts/check-file-size.py
python3 scripts/check-file-naming.py
python3 scripts/check-command-docs.py
python3 scripts/check-i18n.py
```

（如主控需回归 fake 重建链：`cargo test -p cad-app --test extrude_cut_rebuild --locked`。）

## 6. 风险点（如实记录；主控运行如失败请按闭式数值定位，**不要放宽断言**）

1. **未运行**：所有断言来自只读源码与闭式体积。最大未知是真实内核下 base/shell 前缀重建后 `MASSPROP`
   体积是否在 1e-6 相对容差内（r177/r192/r204 已在同一 fixture 验证过相同重建路径，风险较低）。
2. **`reconcile_suppression` 整 target 语义**：redo 抑制后 base 行也会被同步为 `suppressed = true`
   （新测试 `undo_and_redo...` 精确断言）。若主控认为 redo 后应只保留被抑制行标志，则需改
   `reconcile_suppression`（本轮按指示保持既有机制）。在此状态下继续 `FEATUREUNSUPPRESS <cut>` 会因
   `first_suppressed == base_order` 走显示-only 且仍隐藏，直到 base 行标志被清除；此时解除 base 会
   因链有下游行重放全链，几何恢复一致。
3. **`solid_body` 的 tessellator**：真实内核测试注入了 `SolidCoreTessellator`；fake cad-app 测试未注入
   tessellator，走 `tessellate_exchange_with` 中性路径（既有 exact_target 夹具同样如此）。
4. **`feature.suppress_*` 诊断 message**：本轮 message 文案按重建类型变化；既有测试只断言 code /
   `contains`，若主控另有按整句断言的测试需同步。
5. **快照 `has_kernel_record()`**：抑制后重建产物（base / base+shell）需保留 `kernel_record`
   （solidcore `remember_record` 对单壳结果写入；r192 原本抑制后保留原剪切实体，现在是重建产物）。
6. **平台边界**：Linux x86-64 同进程真实 solidcore 契约（无 GPU、无窗口、无载体）；其它平台 modeler
   接线不在测试范围。
