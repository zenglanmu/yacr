# 验证记录：机械 UI 第 155 轮 — 下游特征重建保留盲切深度（`blindrebuild`）

分支：`solidworks/r155-blindrebuild`（基于 main `49bc5ddeb`，含第 154 轮全部工作）
范围：`cad-app` Rust 侧最小改动（特征重建 + 共享盲切范围 helper + 历史行 value 语义对齐 + 测试）；
**不改**依赖/patch/schema/minor/命令 ID/前端/i18n/插件/assembly/hole/drawing/loft。

所有验证由主控执行；本 lane **未运行** 任何 `cargo test` / `cargo build` / `cargo check` /
`npm test` / `npm run build` / `npx tsc` / 截图命令。下方验证命令全部为 **NOT RUN**。

## 1. 现状核对与关键发现

### 1.1 `BooleanSubtract` 历史行写方核对（改动前）

全仓 `grep BooleanSubtract`（排除测试）只有：

- `crates/cad-db/src/feature.rs`：`FeatureOperation` 枚举/持久化 token（`boolean_subtract`），
  无 `value` 语义文档；本轮不改。
- `crates/cad-app/src/app_extrude/extrude_cut_selected.rs`：**唯一** 写
  `BooleanSubtract` 历史行的命令（`EXTRUDECUT`，两个 `record` / `record_symmetric` 分支）。
  r153/r154 现状（读源码 + `tests/extrude_cut_depth.rs` 断言确认）：
  - 盲切 `EXTRUDECUT <depth>`：`value = Some(depth)`、`symmetric = false`；
  - **裸全部贯通 `EXTRUDECUT`**：`value = Some(computed_distance)`（显示包围盒 reach +
    margin `max(extent*0.25, 1.0)`，如测试目标 `[0,10]` 得 `12.5`）、`symmetric = false`；
  - 对称全部贯通（`extrudeSymmetric=1` 且无参）：`value = Some(total)`、
    `symmetric = true`（`total = 2*(reach+margin)`）。
- `crates/cad-app/src/app_feature_delete.rs` / `app_feature_reorder.rs` /
  `app_feature_rollback.rs`：只删除、交换 order、截断/恢复，并调用
  `rebuild_feature_chain`；delete/reorder 会把 `RebuildOutcome::values` 写回行，但**不写入
  自造的含义值**；rollback/rollforward 不回写值。
- `crates/cad-app/src/feature_rebuild.rs`：唯一重建 `BooleanSubtract` 分支（改动前不读
  `row.value`，除 `FEATUREEDIT` 编辑该行时用 `edited` 外一律按当前体重算全部贯通）。
- 其它 crate（`cad-host`、`cad-db` 快照、测试 fixture）只构造/投影/往返 `FeatureHistoryRow`，
  不写 `BooleanSubtract.value`。

**结论**：`BooleanSubtract.value` 在 r153 之后并非盲切专属：裸全部贯通同样写
`Some(computed_distance)`（`symmetric=false`），与盲切行（`Some(depth)`、`symmetric=false`）
在持久化字段上**不可区分**。若重建把任意 `Some` 都当盲切而不动写方，则裸贯通行在基础拉伸
编辑后会停在旧的 `reach+margin`，不再随新体重算——反而破坏既有“全部贯通”行为。

### 1.2 设计决议（不新增字段 / 不升 schema minor）

把既有可选 `value` 的行语义对齐为重建已经需要的契约（`value` 缺失/`None` 是
`feature_history.from_json` 早已接受的形状，写出时只是省略该键，`tables/feature-history.json`
结构不变，**不升 minor**）：

| 行 | `value` | `symmetric` | 重建行为 |
|---|---|---|---|
| 盲切 `EXTRUDECUT <depth>` | `Some(depth)` | `false` | 保持 depth 盲切，方向按当前重建体 |
| 裸全部贯通 `EXTRUDECUT` | **`None`（本轮写方对齐）** | `false` | 全部贯通，按当前体重算 reach |
| 对称全部贯通 | `Some(total)` | `true` | 既有对称 mid-plane 行为 |

写方只在 `extrude_cut_selected.rs`：`recorded_value = if symmetric || blind_depth.is_some() {
Some(distance) } else { None }`。几何/内核请求/诊断/事务/撤销与 r153/r154 **逐字不变**；唯一
可观察差异是裸全部贯通历史行不再把计算出的 reach 写进 `value`（存 JSON 时省略该键）。对应旧
断言同步：`tests/extrude_cut_depth.rs`（`Some(12.5)` → `None`）、
`src/tests/drawing/extrude_profile/exact_target.rs`（`Some(2.0)` → `None`）。

**遗留兼容边界（无 schema 无法消除）**：本轮之前保存的、非对称 `symmetric=false` 的裸全部贯通
行仍带 `value = Some(旧 reach+margin)`；重开后重建会把它们当成“盲切该旧距离”。对未编辑的基础
拉伸几何上仍等效于贯通（旧值本来就盖过整段），但基础拉伸变厚后不会再重算 reach，可能只切到旧
深度。新写入的贯通行为 `None`，不受影响。旧对称贯通行 `symmetric=true` 走既有对称分支，不受
此歧义影响。**不新增字段/不升 minor** 是本轮的硬约束，因此按上述语义显式记录该边界，不静默。

## 2. 代码改动

### 2.1 共享范围 helper（新增）

`crates/cad-app/src/app_extrude/extrude_cut_scope.rs`（80 行，纯算术无 I/O）：

- `struct CutScope { distance: f64, direction_z: f64, centered: bool }`。
- `resolve_cut_scope(profile_z, min_z, max_z, requested: Option<f64>, symmetric) -> CutScope`：
  - `requested = Some(distance)` 且 `symmetric = false`（盲切）：`distance` 原样；方向
    `center_z - profile_z >= -1e-12 → +Z`，否则 `-Z`（`center_z=(min_z+max_z)/2`）；`centered=false`。
  - `requested = Some(total)` 且 `symmetric = true`：总宽 `total`、`+Z`、`centered=true`。
  - `requested = None`（贯通）：`up = profile_z <= center_z`；单侧 `distance = reach + margin`，
    `reach = |max_z-profile_z|`（up）或 `|profile_z-min_z|`（下）；对称时
    `reach = max(|max_z-profile_z|,|profile_z-min_z|)`、`distance = 2*(reach+margin)`、
    `+Z`、`centered=true`。`margin = max(|max_z-min_z|*0.25, 1.0)`。
- 校验留在调用方以保持两类调用的错误码/顺序：`EXTRUDECUT` 继续在 payload 解析处先
  `validate_extrude_cut_depth`（有限正数、≤`MAX_EXTRUDE_DISTANCE`），再对贯通/对称结果做
  `extrudecut.distance_invalid` 检查；重建对 `Some` 盲切深度调用同一
  `validate_extrude_cut_depth`（错误码 `extrudecut.depth_invalid`），对贯通结果保留既有
  positive+finite 检查（`feature.rebuild_cut`）。
- `app_extrude.rs` 注册 `mod extrude_cut_scope;` 并重导出 `resolve_cut_scope`、
  `validate_extrude_cut_depth`。

### 2.2 `EXTRUDECUT` 重构为调用 helper

`crates/cad-app/src/app_extrude/extrude_cut_selected.rs`（485 行）：

- 删除旧内联 range 计算，改为 `resolve_cut_scope(profile_z, min.z, max.z, blind_depth, symmetric)`；
  方向 `scope.direction_z`；仅 `scope.centered`（对称）时 `translate_curves_z(-distance/2)`，
  盲切/贯通不移动轮廓。诊断里的 `+Z/-Z` 仍来自 `scope.direction_z > 0.0`，消息文本不变。
- 写历史行：`recorded_value = if symmetric || blind_depth.is_some() { Some(distance) } else { None }`
  （见 §1.2）。
- 盲切仍忽略 `extrudeSymmetric`（`blind_depth.is_some()` 时 `symmetric` 被强制为 `false`，
  方向按盲切规则）；裸 `EXTRUDECUT` 仍全部贯通。
- 其余选择拆分、内核调用顺序、诊断码 `extrudecut.applied`、一次事务/一步撤销均未改。

### 2.3 重建分支（`feature_rebuild.rs`，361 行）

`BooleanSubtract` 分支：

- `requested`：`row.symmetric` 行只接受 `FEATUREEDIT` 的 `edited` 作为总宽（无编辑时仍按当前体
  重算对称总宽，**既有多平面用法不变**）；非对称行为 `edited.or(row.value)`——即历史 `Some`
  是盲切深度，`FEATUREEDIT` 编辑 cut 行可覆盖它（覆盖后该行按新深度盲切，`stored = Some(distance)`）。
- `cut_brep`：在当前重建 `brep` 上取 `brep_z_bounds`（B-rep 边 z 范围），profile 平面 z 来自
  `profile_z(profile)`；`Some` 盲切先 `validate_extrude_cut_depth`（非法历史值拒绝：
  `extrudecut.depth_invalid`，不写 revision/undo、不改历史行；注意基础拉伸的内核调用可能已
  发生，重建在事务前失败）；然后与 `EXTRUDECUT` 共用 `resolve_cut_scope`。非对称 `Some` 走
  盲切规则（depth 保持、方向按当前重建体中心 z：`center_z - profile_z >= -1e-12 → +Z else -Z`、
  不居中轮廓）；非对称 `None` 走既有全部贯通公式（按当前体重算 reach+margin，`profile_z <=
  center_z` 方向规则）；对称行走既有 mid-plane 规则。范围校验保留 `feature.rebuild_cut`。
- 行值回写（`RebuildOutcome::values`）：`None` 贯通行继续写回 `None`（避免第一次重建把重算
  reach 写回后被下一次误当盲切）；盲切/对称行写回 `Some(distance)`（盲切即原 depth 不变）。
  不新增行、不改 order/target/inputs。
- 重建统一入口 `rebuild_feature_chain` 同时服务 `FEATUREEDIT`、`FEATUREDELETE`（删下游行后重放
  剩余链）、`FEATUREREORDER`、`ROLLBACK`、`ROLLFORWARD`；删除/重排会应用 `values`（贯通保持
  `None`），回滚/恢复不回写行值。因此编辑基础拉伸后，下游盲切在全部这些路径都按记录深度重放。

边界说明：重建时方向使用**当前重建后的 B-rep** 的 z 范围（`brep_z_bounds`，边端点/圆 ±半径），
不是原始目标实体的显示网格；对当前 build 支持的轴对齐盒体两者一致。命令 `EXTRUDECUT` 仍按其
显示网格包围盒计（`body_display_bounds`）。基础拉伸新厚度小于盲切深度时按几何实际切除（可能
切空/部分切），不额外报错。

### 2.4 无 schema / 命令 / 前端变化

- 无新持久化字段、无 `.ymodel` minor 升位（`value` 缺失早已由 `from_json` 接受；写出仅省略键）。
- 无命令 ID/语法/前端/i18n/插件改动；未改 `cad-db`、`cad-ui-core`、`cad-host`、前端。

## 3. 测试

### 3.1 新增 `crates/cad-app/tests/extrude_cut_rebuild.rs`（676 行，fake modeler）

fixture：`rectangle(z)` 四条 LINE + 目标盒体（display 顶点 + exact B-rep）；fake modeler 记录
每次 `ExtrudeProfile { direction, distance, profile }` / `Boolean`，返回 `box_brep(|distance|)`，
因此基础拉伸重建后的“当前体” z 范围 == 新基础厚度（可驱动方向/贯通重算断言）。

1. `editing_the_base_replays_a_downstream_blind_cut_at_its_depth`：手造行 base EXTRUDE 20 +
   下游 `BooleanSubtract value=Some(5) symmetric=false`；`FEATUREEDIT 0 30` → 3 次调用（基础 30、
   cutter 距离 **5**、方向 +Z、轮廓不移动、Subtract）；历史行 value 仍 `Some(5)`、`symmetric=false`。
2. `editing_the_base_recomputes_a_downstream_through_all_cut`：同 fixture 下游 value 改为 `None`；
   基础改 30 → cutter 距离 **37.5**（30 + max(30*0.25,1)=7.5，按当前体重算），方向 +Z；
   Subtract；历史行 value 仍 `None`。（与盲切 5 的请求距离形成对照，钉住两种语义区别。）
3. `a_blind_cut_chooses_its_direction_from_the_rebuilt_body_centroid`：轮廓平面 z=12；
   基础改 30（假体 z∈[0,30]，中心 15）→ 方向 +Z；基础改 15（z∈[0,15]，中心 7.5）→ 方向 −Z；
   两次 depth 均 5，轮廓仍在 z=12 不居中。证明方向按**当前重建体**而非记录时体。
4. `invalid_recorded_blind_depths_are_refused_without_writing`：手工行 value 分别
   `-1.0`、`0.0`、`NaN`、`INFINITY`、`1_000_000.1`（超 `MAX_EXTRUDE_DISTANCE`）→
   `FEATUREEDIT` 基础行报 `extrudecut.depth_invalid:`；revision/undo 不变、目标体几何不变、
   历史行值不变（按 bit 比较 NaN）、内核只跑了基础拉伸 1 次。
5. `an_applied_blind_cut_replays_after_feature_editing_its_base`：真实命令链 `EXTRUDE 20` →
   `EXTRUDECUT 5`（历史行 value `Some(5)`）→ `FEATUREEDIT 0 30` → 基础 30 + cutter 5 + Subtract，
   历史行保持 `Some(5)`（写方与重建端到端一致）。
6. `a_saved_blind_cut_still_rebuilds_blind_after_reopen`：上述真实链 snapshot → 新
   `HostController::install_snapshot`（历史行 value 往返 `Some(5)`）→ `FEATUREEDIT 0 30` →
   cutter 仍 5 + Subtract。

### 3.2 旧测试同步（精确断言不放宽）

- `crates/cad-app/tests/extrude_cut_depth.rs`：裸贯通行断言 `Some(12.5)` → `None`（写方对齐）；
  盲切 8 项、snapshot 等保持不变。
- `crates/cad-app/src/tests/drawing/extrude_profile/exact_target.rs`：裸贯通历史行 `Some(2.0)`
  → `None`；其余几何/距离断言不变。
- `crates/cad-app/src/tests/drawing/extrude_profile/rebuild_chain.rs`：
  - `editing_the_base_extrude_keeps_the_downstream_blind_depth`（原名 `..._recomputes_..._cut`）：
    下游行 `Some(2.0)` 现按盲切保留 2.0；断言 cutter 距离 **2.0**、方向 +Z、行值 `Some(2.0)`
    （不再只断言 `>0`）。
  - 新增 `editing_the_base_extrude_recomputes_a_through_all_downstream_cut`：行 `None` 基础改 9 →
    cutter 距离 **2.0**（unit_box z∈[0,1]：reach 1 + margin 1）、行值仍 `None`。
  - 新增 `editing_the_base_refuses_an_invalid_recorded_blind_depth`：`-1/0/NaN/INFINITY/1e6+0.1`
    → `extrudecut.depth_invalid`、revision 不变、历史行不变、仅基础拉伸 1 次内核调用。
- `feature_delete.rs` / `feature_reorder.rs` / `rollback.rs` / `midplane.rs`：fixture 的
  `BooleanSubtract Some(2/3)` 现走盲切；这些测试只断言调用次数/顺序/undo/revision（无“按当前体
  重算贯通”断言），盲切仍产生与贯通相同数量的 `Extrude + Subtract` 调用，预测全过；对称
  `symmetric=true` 测试（`midplane.rs`）走既有对称分支，未变。
- `feature_history_roundtrip.rs`、`feature_rollback_marker.rs`、`cad-host` 树测试：手工行值只做
  保存/投影断言，不受写方 None 变化影响。

## 4. 主控验证命令（全部 NOT RUN）

```text
cargo test -p cad-app --test extrude_cut_rebuild --locked                      NOT RUN
cargo test -p cad-app --test extrude_cut_depth --locked                        NOT RUN
cargo test -p cad-app --lib feature --locked                                   NOT RUN
cargo test -p cad-app --test feature_history_roundtrip --locked                NOT RUN
cargo test -p cad-app --test feature_rollback_marker --locked                  NOT RUN
cargo check -p cad-app --all-targets --locked                                  NOT RUN
cargo clippy -p cad-app --all-targets --locked -- -D warnings                  NOT RUN
（按主控 8 crate 列表执行 clippy 与 fmt 门禁）                                  NOT RUN
cargo fmt --all -- --check                                                     NOT RUN
python3 scripts/check-file-size.py                                             NOT RUN
python3 scripts/check-file-naming.py                                           NOT RUN
python3 scripts/check-command-docs.py                                          NOT RUN
python3 scripts/check-i18n.py                                                  NOT RUN
```

未运行任何构建/测试/截图的说明：本 lane 按要求只编辑源码、测试与文档；格式已用独立
`rustfmt --edition 2021 --config skip_children=true --check`（仅对改动文件的临时副本）核对，
不等于主控 `cargo fmt --all -- --check` 结果。

## 5. 风险点 / 边界

1. **旧档案贯通行歧义**（§1.2）：本轮之前保存的非对称裸贯通行带 `Some(旧计算距离)`，重开重建
   会按旧距离盲切；基础变厚后不再自动贯通。无 schema 无法区分，属本轮已知兼容边界。
2. **裸贯通历史行 value 变化**：新写入裸贯通行 `value=None`（此前 `Some(computed)`）；依赖该
   `value` 显示“计算贯通距离”的消费方（如 `cad-host` 树的 `parameters` 计数/值）对新的裸贯通
   行会报告无参数；既有测试均为手工行值，未覆盖真实裸贯通行的投影。
3. **盲切非法历史值**：`Some<=0`/非有限/`>1e6` 在重建时拒绝（`extrudecut.depth_invalid`），
   不静默回退贯通；`FEATUREEDIT` 已先做 positive+finite（但不含 `<=1e6`）校验，故编辑 cut 行给
   `>1e6` 时由重建阶段拒绝、无写入。
4. **方向数据源**：重建方向基于当前重建 B-rep 的 z 包围（`brep_z_bounds`），命令 `EXTRUDECUT`
   基于目标显示网格（`body_display_bounds`）；对非轴对齐/带曲线体两者可能不同，本轮未改既有
   重建范围模型。
5. **基础厚度小于盲切深度**：按几何实际切（可能切空/部分切），无额外诊断；fake modeler 测试
   只钉命令层请求，真实内核盲切几何/体积未在本文件断言。
6. **未改的既有文档**：`feature_edit.rs` 模块注释仍写“只重建 extrude、cut 被拒绝”的旧说明
   （历史上 FEATUREEDIT 已支持 cut）；`feature_history.rs` 的 `FeatureHistoryRow.value` 字段注释
   仍为通用“extrusion distance or computed wall”。二者不在本 lane 允许文件清单内，本轮未改。
