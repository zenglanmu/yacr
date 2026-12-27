# 验证记录：机械设计域第 171 轮 — 真实 solidcore 内核 `EXTRUDE` → 盲切 `EXTRUDECUT <depth>` → `FEATUREEDIT` 重建（lane `extrudecutrebuildrealkernel`）

分支：`solidworks/r171-extrudecutrebuildrealkernel`（工作树
`/home/zenglanmu/sources/rust/yacr-worktrees/r171-extrudecutrebuildrealkernel`，基于 main `6485687df`，
含第 170 轮全部工作）。

**本 lane 的 `cargo test`、`cargo check`、`cargo build`、`cargo clippy`、`cargo fmt --all -- --check`、
`npm test`、`npm run build`、`npx tsc`、门禁脚本与截图全部 NOT RUN**：只编辑了测试与本文档，所有验证由主控
统一运行。运行事实全部 **NOT VERIFIED**。本 lane 未修改任何 `crates/*/src`、未改依赖/patch、
未改 schema/minor/命令 ID/i18n/前端/插件；无用户文案变化。

## 1. 本 lane 文件

| 文件 | 内容 |
|---|---|
| `crates/cad-cli-tools/tests/solid_blind_cut_rebuild.rs`（新增，727 行） | 真实 `SolidCoreModeler`/`SolidCoreTessellator` 注入的 `EXTRUDE` → 盲切 → `FEATUREEDIT` 端到端几何/体积/历史契约（5 个 `#[test]`） |
| `docs/validation-mechanical-ui-r171-extrudecutrebuildrealkernel.md`（新增） | 本记录 |

集成测试自动发现新文件，无需模块注册。未改 `crates/cad-app/tests/extrude_cut_rebuild.rs`（fake modeler
命令层契约，r155）、`crates/cad-cli-tools/tests/solid_extrude_cut_blind.rs`（r168）、
`crates/cad-cli-tools/tests/solid_kernel_record_lift.rs`（r169）。

## 2. 测试 fixture 与期望（真实内核）

**Fixture**：`HostController::with_blank_document([800,600])`；用 `DrawingDatabaseBuilder` 放入
40 × 30 闭合矩形 4 条 z=0 LINE（实体 id 1..4，layer 0）；注入 `Arc<dyn SolidModeler>` =
`SolidCoreModeler::new()` 与 `SolidCoreTessellator::new()`；`session.selection.replace(profile refs)` 与
`ToolParameter::ExtrudeDistance = Number(20)` 后执行 `ExtendedCommandId::Extrude` +
`CommandPayload::ProfileRefs`（与 r169 测试 C 相同）得到基体（新实体 id 由 `outcome.objects[0]` 取得）。
圆轮廓用 `CreateCircle` `CommandPayload::Points([(20,15,0),(25,15,0)])`（r=5，位于矩形内部、z=0）。

**测量**：真实内核 `CommandId::MassProp`（只选目标 body），断言无 `massprop.body_*` 拒绝行并解析
`massprop.object` 的 `volume=`；体积容差**相对 1e-6**（消息以 `{:.6}` 打印，对 2e4–5e4 量级绝对 5e-7
对应相对约 1e-11，仍在容差内）。另外直接检查存储 B-rep 的 `kernel_record.is_some()`。

| 测试 | 场景 | 断言 |
|---|---|---|
| `a_real_extrude_base_and_blind_cut_record_their_depth` | `EXTRUDE 20` → 盲切 `EXTRUDECUT 8` | 基体体积 = 40·30·20 = **24000**；历史 len=1、order 0、`Extrude`、`target=body`、`inputs=[1,2,3,4]`、`value=Some(20.0)`、`symmetric=false`；`CIRCLE` 不追加历史；盲切 `extrudecut.applied`、`outcome.objects=[body]`、历史 len=2，行 order 1、`BooleanSubtract`、`target=body`、`inputs=[profile]`、`value=Some(8.0)`、`symmetric=false`；体积 ≈ **24000 − π·5²·8 = 24000 − 200π ≈ 23371.681**；存储体 `kernel_record.is_some()` |
| `feature_edit_of_the_base_replays_the_real_blind_cut_at_its_depth` | 同上后 `FEATUREEDIT` order 0，值 20 → 30 | `outcome.objects=[body]`；revision +1、undo_depth +1（一事务一 undo）；历史 len=2，基行 order 0/`Extrude`/`inputs=[1..4]`/`value=Some(30.0)`，切行 order 1/`BooleanSubtract`/`inputs=[profile]`/`value=Some(8.0)` 且 `symmetric=false`（**未改成贯通**）；重建体 `kernel_record.is_some()`；体积 ≈ **40·30·30 − 200π = 36000 − 200π ≈ 35371.681**（不是贯通 `36000 − 750π ≈ 33643.805`） |
| `a_blind_cut_and_a_through_all_cut_differ_after_the_same_base_edit` | 对照组：同基体 20 厚 + **裸 `EXTRUDECUT`**（`CommandPayload::None`，全部贯通，历史 `value=None`）→ `FEATUREEDIT` 30；与盲切组比较 | 裸切历史行 `value=None`、`symmetric=false`；重建后贯通切行仍 `value=None`；基行 `Some(30.0)`；贯通体积 ≈ **36000 − π·5²·30 = 36000 − 750π ≈ 33643.805**；盲切体积 ≈ **36000 − 200π ≈ 35371.681**；两者实测不等且闭式差 > 100（实际差 550π ≈ 1727.876） |
| `undo_after_feature_edit_restores_the_blind_cut_geometry_and_history` | 盲切链 `FEATUREEDIT` 后执行 `Undo` | 一步 undo 后存储 B-rep 与 FEATUREEDIT 前**逐字段相等**；历史基行 `value=Some(20.0)`（`Undo` 的 `reconcile_extrude_values` 从恢复后的显示网格 z 跨度 20 重新推导），切行 `value=Some(8.0)`；revision 相对编辑前 +2（FEATUREEDIT 与 UNDO 各 +1）；undo_depth 回到编辑前（编辑 +1 后被 UNDO 弹出）；体积恢复 ≈ **24000 − 200π ≈ 23371.681** |
| `a_reopened_extrude_blind_cut_chain_rebuilds_blind` | FEATUREEDIT 30 后 `snapshot_document` → 新 `HostController::install_snapshot`（重新注入真实 modeler/tessellator） | 快照 `has_kernel_record()==true`；重开后历史 len=2，基行 order 0/`Extrude`/`value=Some(30.0)`/`symmetric=false`，切行 order 1/`BooleanSubtract`/`inputs=[profile]`/`value=Some(8.0)`/`symmetric=false`；重开存储体 `kernel_record.is_some()`；重开体积 ≈ **36000 − 200π ≈ 35371.681**；再对重开文档执行 `FEATUREEDIT` base 40（真实内核）：基行 `Some(40.0)`、切行仍 `Some(8.0)`、体积 ≈ **40·30·40 − 200π = 48000 − 200π ≈ 47371.681**（盲切未退化为贯通） |

## 3. 语义依据（只读源码核对）

- `crates/cad-app/src/app_extrude/edge.rs`：`EXTRUDE` 从 `ProfileRefs` 建轮廓、`ToolParameter::ExtrudeDistance`
  取距离，记录 `FeatureOperation::Extrude`、`value=Some(distance)`（非对称 `symmetric=false`），
  `order` 由 `feature_history::record` 取当前最大值 +1（空历史从 0 开始）。
- `crates/cad-app/src/app_extrude/extrude_cut_selected.rs`：`ExtrudeCutDepth(depth)` 校验有限/正/≤1e6 后
  记录 `BooleanSubtract` 行 `value=Some(depth)`、`symmetric=false`；裸 `EXTRUDECUT` 记录 `value=None`。
- `crates/cad-app/src/app_extrude/extrude_cut_scope.rs`：盲切 `Some(depth)` 非对称时，起点固定轮廓平面、
  长度固定 `depth`、方向由目标重心相对轮廓平面决定（重心在平面上方 `+Z`）；`None` 非对称贯通时按当前体
  `reach + margin` 重算（本测试 20/30 厚基体、z=0 轮廓对应 `distance = 20+5 = 25` / `30+7.5 = 37.5`，
  布尔只切除重叠的 20/30 高度）。
- `crates/cad-app/src/feature_rebuild.rs`：`rebuild_feature_chain` 重建期对非对称 `BooleanSubtract`
  取 `edited.or(row.value)`：盲切保留历史 depth，贯通（`None`）保留 `None` 并重算 reach；重建值重新写回
  行（基行 `Some(new_distance)`、盲切/对称行 `Some(distance)`、贯通保持 `None`）。
- `crates/cad-app/src/app_extrude/body_display_bounds.rs`：`FEATUREEDIT` 一事务/一次 revision/一条
  undo 记录（`publish_candidate` + `DrawingUndoRecord`），成功后回写 `rebuilt.values`。
- `crates/cad-app/src/application_session_dispatch.rs`：`CommandId::Undo` 调 `self.undo` 后执行
  `reconcile_extrude_values`（按恢复后基体显示网格 z 跨度重推 `Extrude` 行 value）与
  `reconcile_suppression`；`BooleanSubtract` 行 value 不被 undo 改写，因此盲切 depth 保留。
- `crates/cad-app/src/feature_history.rs`：历史行字段 `order/operation/target/inputs/value/suppressed/symmetric`；
  保存写 `order/operation/target/inputs/value`（`value=None` 不写）、`symmetric` 仅在 true 时写；打开严格解码。
- `crates/cad-kernel-solidcore`（r169 `keep_record`）：单壳无 placement 的布尔/挤出结果保留
  `brep.kernel_record`，快照按 minor 57 sidecar 往返；`MASSPROP` 走内核 `MassProperties`。

## 4. 主控验证命令（本 lane 全部 NOT RUN，**NOT VERIFIED**）

```bash
cargo test -p cad-cli-tools --test solid_blind_cut_rebuild --locked
cargo test -p cad-cli-tools --test solid_extrude_cut_blind --test solid_kernel_record_lift --locked
cargo check -p cad-cli-tools --all-targets --locked
cargo clippy -p cad-domain -p cad-db -p cad-store-zip -p cad-app -p cad-ui-core -p cad-host -p cad-constraint -p cad-connector-acadrust -p cad-kernel-solidcore -p cad-cli-tools --all-targets --locked -- -D warnings
cargo fmt --all -- --check
python3 scripts/check-file-size.py
python3 scripts/check-file-naming.py
python3 scripts/check-command-docs.py
python3 scripts/check-i18n.py
# 本 lane 未改 cad-app 源码；如需回归命令层重建契约：
cargo test -p cad-app --test extrude_cut_rebuild --locked
```

## 5. 风险点（如实记录，主控运行如失败请按本文件闭式数值定位，不要放宽）

1. **真实内核重建未运行**：所有期望来自源码静态核对与闭式体积。若真实 solidcore 对
   「由 4 线轮廓 `EXTRUDE` 出的基体」做圆孔布尔、或重建路径的 `Boolean`/`ExtrudeProfile` 与既有
   `BOX` 路径不同（方向、共面、kernel_record、质量属性失败），测试会按闭式体积/断言如实失败；本 lane
   未改任何 src，不迁就期望。
2. **盲切 vs 贯通判据**：本轮断言的是**重建后**两者体积分别符合
   `36000−200π`（盲切重放 8 深）与 `36000−750π`（贯通重算 30 高），以及实测不等。若重建错误地把盲切
   当贯通（或反之），第三个测试和第二个测试都会明确失败。
3. **Undo 历史语义**：`Undo` 只恢复 drawing 几何并执行 `reconcile_extrude_values`，不会回滚
   `session.feature_history` 的切行 value；本测试按实际语义断言「undo 后基行 20 / 切行 8」，若主控发现
   undo 行为改动（例如未来引入历史回滚），需以实际实现重新评估，而不是放宽闭式体积。
4. **快照证据边界**：`snapshot_document` / `install_snapshot` 是同进程快照重开，不是跨进程 `.ymodel`
   文件往返，也不是载体/UI/GPU 证据。
5. **MASSPROP 文本精度**：volume 从 `massprop.object` 消息 `{:.6}` 解析；对当前体积量级在 1e-6 相对容差内，
   但这是内核请求精度下的估计值，不是解析界。若后续消息格式改为科学计数或不同小数位，`parse_volume`
   需同步。
6. **平台边界**：Linux x86-64 同进程真实 solidcore 契约（无 GPU、无窗口、无载体）；其它平台 modeler
   接线不在本测试范围。
