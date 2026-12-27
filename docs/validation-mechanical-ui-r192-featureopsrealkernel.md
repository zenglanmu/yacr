# 验证记录：机械设计域第 192 轮 — 特征历史操作的真实 solidcore 内核测试（lane `featureopsrealkernel`）

分支：`solidworks/r192-featureopsrealkernel`（工作树
`/home/zenglanmu/sources/rust/yacr-worktrees/r192-featureopsrealkernel`，基于 main `f2eddb2e4`，
含第 191 轮全部工作）。

**本 lane 的 `cargo test`、`cargo check`、`cargo build`、`cargo clippy`、`cargo fmt --all -- --check`、
`npm`、门禁脚本与截图全部 NOT RUN**：只编辑了测试与本文档（用 `rustfmt --edition 2024` 对新测试文件
做了同版格式化），所有验证由主控统一运行。运行事实全部 **NOT VERIFIED**。

无 `src` 改动、无新命令 ID/诊断码/schema/minor/依赖/patch、无 i18n/前端/插件改动。
所有断言按既有 `feature_suppress.rs` / `app_feature_delete.rs` / `app_feature_reorder.rs` /
`app_feature_rollback.rs` / `feature_history.rs` 的实际语义编写；未放宽体积容差（仍为 MassProp 的
`1e-6` 相对精度）。

## 1. 本 lane 文件

| 文件 | 内容 |
|---|---|
| `crates/cad-cli-tools/tests/solid_feature_ops.rs`（新增，764 行，8 个 `#[test]`） | 真实 `SolidCoreModeler`/`SolidCoreTessellator` 下的特征历史操作端到端测试（见 §2/§3） |
| `crates/cad-cli-tools/tests/common/solid_feature_ops_helpers.rs`（新增，619 行） | 复制 r177/r171 的 fixture/helper（40×30×20 基体、两圆盲切、`MASSPROP` 体积解析、snapshot 重开、特征操作封装、`assert_history_step`/`assert_volume` 等）；`#![allow(dead_code)]`，只供集成测试 `mod common;` 使用 |
| `crates/cad-cli-tools/tests/common/mod.rs`（+1 行） | 注册 `pub(crate) mod solid_feature_ops_helpers;` |
| `docs/validation-mechanical-ui-r192-featureopsrealkernel.md`（新增） | 本记录 |

文件均 ≤1000 行（764 / 619 / 4）；无 `enum`/`namespace`/参数属性；无 `part<数字>` 命名；
新 Rust 诊断/注释为英文。`src` 未改。

## 2. Fixture（真实内核）

- `HostController::with_blank_document([800,600])`；`DrawingDatabaseBuilder` 建 40 × 30 闭合矩形
  4 条 z=0 LINE（id 1..4）；注入真实 `SolidCoreModeler`/`SolidCoreTessellator`。
- 基体：`ToolParameter::ExtrudeDistance = 20` + `EXTRUDE`（`ProfileRefs`）→ 体积 **24000**，
  历史 order 0 `Extrude` `value = Some(20)` `symmetric = false` `inputs = [1,2,3,4]`。
- 第一刀：`CreateCircle` r=5 @ (20,15,0) → 选 `[body, circle]` → `EXTRUDECUT`
  `ExtrudeCutDepth(8.0)` → 体积 **24000 − 200π ≈ 23371.681**；历史 order 1 `BooleanSubtract`
  `inputs=[circle]` `Some(8)` `symmetric=false`。
- 第二刀：`CreateCircle` r=4 @ (10,10,0) → `EXTRUDECUT 5` → 历史 order 2；
  两圆不相交（圆心距 √125 ≈ 11.18 > 9），体积 **24000 − 280π ≈ 23120.354**。
- 体积一律经 `CommandId::MassProp` 解析 `massprop.object` 的 `volume=`，相对容差 `1e-6`；
  测试同时断言 `MASSPROP` 不返回任何 `massprop.body_*` 拒绝且报告对象是所选 body。
- Snapshot 重开走 `snapshot_document()` → 新 `HostController::install_snapshot`（断言
  `has_kernel_record()` 为 true）→ 重注入真实 modeler/tessellator。

## 3. 真实内核语义与断言（与主控 brief 的两处差异）

### 3.1 `FEATURESUPPRESS` / `FEATUREUNSUPPRESS`（测试 1、2、7）

**实际语义（`feature_suppress.rs` 模块文档与实现）**：抑制只把目标 body 的 display transparency
置为 `Explicit(0.0)`（隐藏）、把行 `suppressed = true`，`live_feature_history` 保留被抑制行并过滤同一
target 的后续行；**不重算几何**。`reconcile_suppression` 在 undo/redo 后按恢复后的透明度回写标志。
解除抑制把透明度恢复为 `ByLayer`。因此：

- `FEATURESUPPRESS 1` 后：`outcome.objects = [body]`；revision +1、undo +1；历史 len=2 且行保留，
  `feature_history[1].suppressed = true`、`[0].suppressed = false`；body 透明度 `Explicit(0.0)`；
  **存储 B-rep 与抑制前逐字段相等**；**体积仍为 24000 − 200π ≈ 23371.681**（不是 24000）；
  `live_feature_history` 仍 2 行且末行 `suppressed = true`。
- `Undo` 后：行 `suppressed = false`（由恢复的 display state 回写）、透明度 `ByLayer`、B-rep 不变、
  体积仍 24000 − 200π；revision 相对抑制前 +2，undo_depth 回到抑制前。
- `FEATUREUNSUPPRESS 1` 后：`outcome.objects = [body]`；revision +1、undo +1；行 `suppressed = false`；
  透明度 `ByLayer`；体积仍 24000 − 200π。对已活动行再次 `FEATUREUNSUPPRESS` 是命名 no-op
  （`feature.suppress_unchanged`），不写 revision/undo。
- 快照重开（测试 7）：历史 len=2、`feature_history[1].suppressed = true`、body 仍隐藏、体积
  24000 − 200π；重开后 `FEATUREUNSUPPRESS 1` 成功（revision/undo 各 +1），body 恢复 `ByLayer`，
  体积保持 24000 − 200π。

**与 brief 的差异（如实记录，不改期望迁就）**：brief 预期“抑制 cut 行 → 体积 = 24000（切被抑制，
基体恢复）”。实际实现是**显示/树操作**，不重建到该行之前的链；真实内核下体积保持
**24000 − 200π**，B-rep 不变。测试按上述实际语义断言并在文件头注释说明。若产品期望“抑制特征 =
回退几何”，需要 `src` 语义变更（超出本 lane 只加测试的范围），请主控决定。

### 3.2 `ROLLBACK` / `ROLLFORWARD`（测试 3、8）

**实际语义（`app_feature_rollback.rs`）**：marker 必须是 live 历史中存在的 order，且在每 target 的
base 之后、**严格小于最后一条已应用行**（`marker >= last` 拒绝 `feature.rollback_tail`）；对每个
target 只重建 `order <= marker` 的行，行本身保留，session 存 per-target marker；`ROLLFORWARD`
清除全部 marker 并重建完整链。每次一个 revision、一个 undo 步。

- `ROLLBACK 1`（order 1 是最后一行）→ 拒绝 **`feature.rollback_tail`**：revision/undo/历史/marker
  均不变。
- `ROLLBACK 0` → 诊断 `feature.rolled_back`，`objects=[body]`，revision +1、undo +1；marker =
  `[{target: body, order: 0}]`；历史 len=2（行保留、无 suppressed）；体积 **24000**（仅基体）。
- `ROLLFORWARD` → 诊断 `feature.rolled_forward`，`objects=[body]`，revision +1、undo +1；
  marker 清空；历史 len=2；体积 **24000 − 200π ≈ 23371.681**。
- 快照重开（测试 8）：历史 len=2、marker `[{body, 0}]` 保留、体积 **24000**；重开后 `ROLLFORWARD`
  成功，revision/undo 各 +1、marker 清空、体积 **24000 − 200π**。

**与 brief 的差异**：brief 写“`ROLLBACK 1` 截断到 order 1 之前/之后”，实际 `ROLLBACK 1` 在
base+cut 链上是 tail 拒绝；要仅保留基体须用 **`ROLLBACK 0`**。测试同时断言 `ROLLBACK 1` 的
tail 拒绝与 `ROLLBACK 0` 的成功路径。

### 3.3 `FEATUREDELETE`（测试 4）

- `FEATUREDELETE 1`（删 cut 行）：诊断 `feature.deleted`，`objects=[body]`，revision +1、undo +1；
  历史 len=1（仅 base order 0）；体积 **24000**。
- `Undo`：存储 B-rep 与删除前逐字段相等、体积恢复 **24000 − 200π**；但被删行**不会**恢复
  （历史 len 仍 1，仅 base；历史是 session 元数据）；revision 相对删除前 +2，undo_depth 回到删除前。

### 3.4 `FEATUREREORDER`（测试 5、6）

- 两独立盲切链（order 1 = r5/depth8，order 2 = r4/depth5）：
  `FEATUREREORDER 2 1` → 诊断 `feature.reordered`，`objects=[body]`，revision +1、undo +1；
  历史 len=3；`feature_history[1].order = 2` 且 `inputs=[first_circle]` `value=Some(8)`；
  `feature_history[2].order = 1` 且 `inputs=[second_circle]` `value=Some(5)`；单壳、`kernel_record`
  保留；体积 **24000 − 280π ≈ 23120.354**（两不相交切除交换顺序体积不变，文档写明）。
- `Undo`：B-rep 与交换前逐字段相等、体积不变；交换后的 order 值保留（session 元数据）。
- 再 `FEATUREREORDER 1 2`：order 与 inputs 映射恢复为 [1]=first、[2]=second，体积不变。
- 测试 6：非法 order 拒绝且零写入（revision/undo/历史/B-rep/marker 全不变）：
  - `FEATURESUPPRESS 99`、`FEATUREUNSUPPRESS 99` → `feature.suppress_missing`；
  - `FEATUREDELETE 99` → `feature.delete_missing`；
  - `FEATUREREORDER 0 1` → `feature.reorder_base`；`FEATUREREORDER 1 9` → `feature.reorder_missing`；
  - `ROLLBACK 9` → `feature.rollback_missing`；`ROLLBACK 1` → `feature.rollback_tail`；
  - 无 marker 时 `ROLLFORWARD` → `feature.rollback_not_rolled`；
  - `FEATUREREORDER 1 1` → **成功**且诊断 `feature.reorder_unchanged`、不写 revision/undo。
    （brief 把 `1 1` 列为非法 target/order 候选项；实际是命名 no-op，测试据此断言。）

## 4. 测试清单（8 × `#[test]`）

| 测试 | 覆盖 |
|---|---|
| `suppressing_the_cut_row_hides_the_target_and_undo_restores_the_display_state` | 抑制后隐藏 body/行标志/live 历史；体积不变 24000−200π；undo 恢复 display 与标志，体积不变 |
| `unsuppressing_the_cut_row_revives_the_display_and_keeps_the_real_cut` | 解除抑制恢复 ByLayer，体积不变；重复解除抑制为 unchanged no-op |
| `rollback_zero_rebuilds_the_base_and_rollforward_restores_the_real_cut` | `ROLLBACK 1` tail 拒绝零写入；`ROLLBACK 0` → 24000、marker、行保留；`ROLLFORWARD` → 24000−200π |
| `deleting_the_cut_row_rebuilds_the_base_and_undo_restores_only_the_geometry` | 删 cut → 24000、历史仅 base；undo 恢复 24000−200π 几何但不恢复行 |
| `reordering_two_independent_cut_rows_swaps_the_history_and_keeps_the_volume` | 交换两 cut 的 order/inputs、体积 24000−280π、单壳/kernel_record；undo 恢复 B-rep 保留交换；再换回 |
| `invalid_feature_operations_refuse_without_writing` | 8 种非法操作按名拒绝且零写入；self-reorder 为 named no-op |
| `a_suppressed_cut_chain_roundtrips_through_a_snapshot_reopen` | 抑制 flag/隐藏/体积跨快照；重开后解除抑制可执行 |
| `a_rolled_back_chain_roundtrips_through_a_snapshot_and_rolls_forward` | rollback 标记/基体体积跨快照；重开后 rollforward 恢复 cut |

## 5. 主控验证命令（本 lane 全部 NOT RUN，**NOT VERIFIED**）

```bash
cd /home/zenglanmu/sources/rust/yacr-worktrees/r192-featureopsrealkernel
cargo test -p cad-cli-tools --test solid_feature_ops --locked
cargo test -p cad-cli-tools --test solid_feature_edit_cut --test solid_blind_cut_rebuild --locked
cargo check -p cad-cli-tools --all-targets --locked
cargo clippy -p cad-domain -p cad-db -p cad-store-zip -p cad-app -p cad-ui-core -p cad-host -p cad-constraint -p cad-connector-acadrust -p cad-kernel-solidcore -p cad-cli-tools --all-targets --locked -- -D warnings
cargo fmt --all -- --check
python3 scripts/check-file-size.py
python3 scripts/check-file-naming.py
```

## 6. 风险点

- 本 lane 未编译/未运行任何测试；`solid_feature_ops.rs` 的编译与运行全部待主控验证。所有期望值
  来自对 `feature_suppress.rs`/`app_feature_delete.rs`/`app_feature_reorder.rs`/
  `app_feature_rollback.rs`/`feature_history.rs`/`app_feature_edit.rs` 等源码与既有 fake 测试的
  只读核对及 r177/r171 的真实内核实证先例。
- **语义偏差（最需要注意）**：`FEATURESUPPRESS` 不重建几何，因此“抑制 cut 后体积恢复 24000”
  不成立（实际 24000−200π，body 仅隐藏）；`ROLLBACK 1` 是 tail 拒绝，需 `ROLLBACK 0` 才能仅留基体；
  `FEATUREREORDER 1 1` 是 no-op 不是错误。若主控要求产品语义改为“抑制即几何回退”，需另开 `src`
  改动（本 lane 未改）。
- 新增 `tests/common/solid_feature_ops_helpers.rs` 被所有 `mod common;` 集成测试编译（`#![allow(dead_code)]`
  防警告）；`tests/common/mod.rs` 仅加一行模块声明。
- 若真实 `solidcore` 在交换两独立切除后返回的 B-rep 面顺序不同，测试只在 **undo 后**与交换前 B-rep
  逐字段比较（undo patch 精确恢复），交换后只断言体积、单壳与 kernel_record，不断言面顺序。
- 快照保存 `suppressed`/rollback marker 的持久化已由既有 `feature_history_roundtrip`/
  `validation-feature-rollback-multi` 覆盖；本 lane 在真实内核体上重验体积与后续操作。
