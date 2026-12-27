# 验证记录：机械设计域第 177 轮 — `FEATUREEDIT` 切除行上界校验与真实 solidcore 内核编辑切除行（lane `featureeditcutrealkernel`）

分支：`solidworks/r177-featureeditcutrealkernel`（工作树
`/home/zenglanmu/sources/rust/yacr-worktrees/r177-featureeditcutrealkernel`，基于 main `4f7755e16`，
含第 176 轮全部工作）。

**本 lane 的 `cargo test`、`cargo check`、`cargo build`、`cargo clippy`、`cargo fmt --all -- --check`、
`npm test`、`npm run build`、门禁脚本与截图全部 NOT RUN**：只编辑了源码、测试与本文档，所有验证由主控
统一运行。运行事实全部 **NOT VERIFIED**。本 lane 未改依赖/patch、schema/minor、命令 ID/i18n/前端/
插件；无用户文案变化（新增/调整的是英文内部诊断文案）。

## 1. 本 lane 文件

| 文件 | 内容 |
|---|---|
| `crates/cad-app/src/app_extrude/body_display_bounds.rs` | 新增 `validate_cut_edit_value`：`FEATUREEDIT` 对 `BooleanSubtract` 行的值校验补上界 `≤ MAX_EXTRUDE_DISTANCE`（=1e6，复用 `cad_kernel_adapter` 常量）；`Shell` 分支拆出、保持原正值/有限校验；错误码沿用 `feature.edit_value`；文案更新为含上界与“blind depth / symmetric width”语义；校验在读取 drawing、内核与任何写入之前 |
| `crates/cad-app/src/feature_rebuild.rs` | `cut_brep` 的记录值校验从“仅非对称盲切”扩到“任意 `requested = Some(depth/width)`”（盲切深度与对称 mid-plane 宽度同一 `finite / >0 / ≤1e6` 规则，错误码 `extrudecut.depth_invalid`），与 `FEATUREEDIT` 编辑值校验一致 |
| `crates/cad-app/src/app_extrude/extrude_cut_selected.rs` | 仅文档/文案：`validate_extrude_cut_depth` 注释改为 cut-value 规则（服务 `EXTRUDECUT <depth>` 与重建记录值）；诊断文案去掉 “blind” 以覆盖对称宽度，错误码不变（`extrudecut.depth_invalid`） |
| `crates/cad-app/src/app_extrude/extrude_cut_scope.rs` | 模块文档同步（重建的 `extrudecut.depth_invalid` 覆盖盲切深度与对称宽度） |
| `crates/cad-app/src/feature_edit.rs` | 模块文档补充三种行的值校验规则与上界 |
| `crates/cad-app/tests/extrude_cut_rebuild.rs`（676 → 731 行） | 新增 fake modeler 测试 `editing_a_cut_row_validates_the_depth_before_the_kernel`：0/−1/NaN/+∞/1_000_000.1 由 `feature.edit_value` 在内核前拒绝且零调用零写入；`1_000_000.0` 上界接受（cutter 距离 1e6、行 `Some(1e6)`） |
| `crates/cad-cli-tools/tests/solid_feature_edit_cut.rs`（新增，759 行，5 个 `#[test]`） | 真实 `SolidCoreModeler`/`SolidCoreTessellator` 下编辑已存在盲切行/对称切行、非法值、undo、快照重开（见 §2） |
| `docs/validation-mechanical-ui-r177-featureeditcutrealkernel.md`（新增） | 本记录 |

集成测试自动发现新文件，无需模块注册。未改 `crates/cad-cli-tools/tests/solid_blind_cut_rebuild.rs`（r171）。
`AGENTS.md` 没有描述 `FEATUREEDIT` 值校验上界，无需同步；前端未改。`docs/compatibility.md` 的
`FEATUREEDIT` 段落文字（“贯穿距离从当前 body 重算”）是更早轮次的旧表述，本 lane 未改，留待主控决定。

## 2. 真实内核测试 fixture 与期望

**Fixture**（复制 r171）：`HostController::with_blank_document([800,600])`；`DrawingDatabaseBuilder`
放入 40 × 30 闭合矩形 4 条 z=0 LINE（id 1..4）；注入真实 `SolidCoreModeler` / `SolidCoreTessellator`；
`ToolParameter::ExtrudeDistance = 20` 后 `EXTRUDE`（`ProfileRefs`）得到基体（体积 24000）；
`CreateCircle` r=5 @ (20,15,0)；选 `[body, circle]` 后 `EXTRUDECUT` `ExtrudeCutDepth(8.0)`（体积
24000 − 200π ≈ 23371.681；历史 order 1 `BooleanSubtract` `Some(8)` `symmetric=false`）。
测量用 `CommandId::MassProp` 解析 `massprop.object` 的 `volume=`，相对容差 1e-6。

| 测试 | 场景 | 断言 |
|---|---|---|
| `feature_edit_of_the_cut_row_changes_the_real_blind_depth` | 盲切链 → `FEATUREEDIT` **cut 行（order 1）** 值 8 → 12 | `outcome.objects=[body]`；revision +1；undo_depth +1；历史 len=2，base order 0 `Extrude` `inputs=[1..4]` `Some(20)` 非对称，cut order 1 `BooleanSubtract` `inputs=[profile]` `Some(12)` `symmetric=false`；存储 B-rep 单壳（`shells.len()==1`）且 `kernel_record.is_some()`；`MassProp` 无 body 拒绝；体积 ≈ **24000 − π·5²·12 = 24000 − 300π ≈ 23057.522**（与 20 厚贯通闭式 `24000 − 500π ≈ 22429.204` 相差 > 100） |
| `editing_the_cut_row_refuses_invalid_depths_without_writing` | 对盲切链分别尝试 `FEATUREEDIT` cut 行值 **0 / −1 / NaN / +∞ / 1_000_000.1** | 返回错误且文本以 **`feature.edit_value:`** 开头、**不**以 `extrudecut.depth_invalid:` 开头（证明由 `FEATUREEDIT` 自身校验在内核/重建之前拒绝，而不是下游重建）；revision、undo_depth、存储 B-rep、整个 `feature_history`（含 inputs）均不变 |
| `undo_after_editing_the_cut_row_restores_the_geometry_and_keeps_the_row_value` | 编辑 cut 行 8→12 后一步 `Undo` | 存储 B-rep 与编辑前**逐字段相等**；体积恢复 **24000 − 200π ≈ 23371.681**；base 行由 `reconcile_extrude_values` 从恢复体 z 跨度重推 `Some(20.0)`；**cut 行保持会话侧最后请求值 `Some(12.0)`、`symmetric=false`、inputs 不变**（`Undo` 只重推 `Extrude` 行，不回滚非 extrude 行；几何仍是 8 深切）；revision 相对编辑前 +2；undo_depth 回编辑前 |
| `a_reopened_edited_cut_chain_keeps_the_depth_and_rebuilds_again` | 编辑 cut 行到 12 → `snapshot_document`（`has_kernel_record()==true`）→ 新 `HostController::install_snapshot`（重注入真实 modeler/tessellator） | 重开历史 len=2：base `Some(20)`/非对称，cut `Some(12)`/`symmetric=false`/inputs `[profile]`；存储体 `kernel_record.is_some()`；体积 ≈ **24000 − 300π ≈ 23057.522**；再 `FEATUREEDIT` cut 行到 5（真实内核）→ 历史 cut `Some(5)`、base `Some(20)`；体积 ≈ **24000 − π·5²·5 = 24000 − 125π ≈ 23607.301** |
| `editing_a_symmetric_cut_row_sets_a_centered_mid_plane_width` | 构造对称行：`ToolParameter::ExtrudeSymmetric = 1` + 裸 `EXTRUDECUT`（`CommandPayload::None`，through-all 对称）→ 记录 `symmetric=true`、`Some(50)`（20 厚盒：reach 20、margin 5、总宽 2·(20+5)=50）→ 重置 flag 为 0 → `FEATUREEDIT` cut 行值 10 | 对称行编辑值 10 按 mid-plane 总宽居中于 z=0：cutter 跨 z∈[−5,+5]，与盒 z∈[0,20] 重叠高度仅 5，体积 ≈ **24000 − π·5²·5 = 24000 − 125π ≈ 23607.301**（与单向深度 10 的 `24000−250π≈21643.806` 相差 >100）；历史 cut `Some(10)`、`symmetric=true`，base `Some(20)`/非对称；revision +1、undo +1 |

**关于 `1_000_000` 边界**：`EXTRUDECUT` 的深度规则是 `> MAX_EXTRUDE_DISTANCE` 才拒绝（`MAX_EXTRUDE_DISTANCE =
1e6`，见 `crates/cad-kernel-adapter`），因此 `1_000_000.0` 被接受、`1_000_000.1` 被拒绝。本 lane 在
fake modeler 层（`extrude_cut_rebuild.rs`）精确断言上界接受与越界拒绝；**真实内核未测 1e6 深切削**
（1e6 长度的挤出/布尔远超夹具尺度，真实内核耗时/容差不可靠，且本 lane 不可运行验证），只测真实内核
下 `1_000_000.1` 被 `feature.edit_value` 拒绝与合法 12 成功。

## 3. 语义依据（只读源码核对）

- `crates/cad-app/src/app_extrude/body_display_bounds.rs`：`FeatureEditInput { order, value }`；
  `FEATUREEDIT` 先按 `row.operation` 校验 `value`（`Extrude` → `validate_extrude_distance`；修复前
  `BooleanSubtract | Shell` 共用“有限正数”，无上界 → 修复后 `BooleanSubtract` →
  `validate_cut_edit_value` ≤1e6、`Shell` 保持正有限），然后才读取 drawing、调用
  `rebuild_feature_chain`、内核、事务与 `publish_candidate`；诊断 `feature.edited`。
- `crates/cad-app/src/app_extrude/extrude_cut_selected.rs`：`validate_extrude_cut_depth` 规则
  `finite && >0 && <= MAX_EXTRUDE_DISTANCE`（`MAX_EXTRUDE_DISTANCE = 1e6` 来自
  `cad_kernel_adapter`）；`EXTRUDECUT <depth>` 一律单向盲切（`symmetric=false`）；
  `ExtrudeSymmetric` 标志只作用于裸 through-all 形式，记录 `Some(distance)` 且 `symmetric=true`。
- `crates/cad-app/src/app_extrude/extrude_cut_scope.rs`：非对称 `Some(depth)` 盲切按 depth 从轮廓平面
  沿目标重心方向；对称 `Some(total)` 居中于轮廓平面总宽 total；`None` 贯通按当前体 reach+margin
  （20 厚盒对称贯通总宽 = 2·(20+5)=50）。
- `crates/cad-app/src/feature_rebuild.rs`：`rebuild_feature_chain` 的 `BooleanSubtract` 分支：
  `row.symmetric` 时 `requested = edited`（总宽），否则 `requested = edited.or(row.value)`（盲切
  depth）；`cut_brep` 对任意 `Some(value)` 调 `validate_extrude_cut_depth`（审计/快照里的非法记录值
  也会拒绝），随后 `resolve_cut_scope` + 真实 `ExtrudeProfile`/`Boolean Subtract`；回写值：
  对称或 `requested.is_some()` → `Some(distance)`，仅非对称 `None` 保持 `None`。
- `crates/cad-app/src/app_extrude/body_display_bounds.rs` 成功路径：`rebuilt.values` 回写
  `session.feature_history`（编辑 cut 行后该行 `Some(12)`）。
- `crates/cad-app/src/application_session_dispatch.rs`：`Undo` 调 `self.undo` 后执行
  `reconcile_extrude_values`（只对 `Operation::Extrude` 行按恢复后显示网格 z 跨度重推 value）与
  `reconcile_suppression`；`BooleanSubtract` 行保持会话侧最后请求值，因此 undo 后 cut 行仍 `Some(12)`。
- `crates/cad-kernel-solidcore`：单壳无 placement 结果保留 `kernel_record`；`MASSPROP` 走内核
  `MassProperties`。

## 4. 主控验证命令（本 lane 全部 NOT RUN，**NOT VERIFIED**）

```bash
cargo test -p cad-cli-tools --test solid_feature_edit_cut --locked
cargo test -p cad-cli-tools --test solid_blind_cut_rebuild --locked
cargo test -p cad-app --test extrude_cut_rebuild --locked
cargo test -p cad-app --lib feature
cargo check -p cad-app -p cad-cli-tools --all-targets --locked
cargo clippy -p cad-domain -p cad-db -p cad-store-zip -p cad-app -p cad-ui-core -p cad-host -p cad-constraint -p cad-connector-acadrust -p cad-kernel-solidcore -p cad-cli-tools --all-targets --locked -- -D warnings
cargo fmt --all -- --check
python3 scripts/check-file-size.py
python3 scripts/check-file-naming.py
python3 scripts/check-command-docs.py
python3 scripts/check-i18n.py
```

## 5. 风险点（如实记录，主控运行如失败请按闭式数值定位，不要放宽）

1. **真实内核测试未运行**：所有期望来自只读源码与闭式体积。若真实 solidcore 对编辑 cut 行后的
   重建路径（base 20 + cutter 12/10 + 布尔）出现容差/共面/单壳差异，会按闭式体积/`shells.len()==1`
   如实失败。
2. **对称切行构造**：`EXTRUDECUT` 没有单独的对称盲切 payload；对称行只能由裸 through-all +
   `ExtrudeSymmetric=1` 产生（本夹具记录总宽 50）。若真实内核在对称 through-all 初始切削上失败，
   第 5 个测试会失败；该测试同时断言编辑后 cutter 居中（体积 24000−125π，而非单向 10 深的
   24000−250π）。
3. **Undo 历史语义**：`Undo` 只恢复 drawing 并重推 `Extrude` 行，不回滚 cut 行 value；本测试按实际
   断言 undo 后 cut 行仍 `Some(12)`、几何/体积为 8 深切。若未来引入历史回滚，需要以实际实现更新语义
   断言（闭式体积不放宽）。
4. **1e6 真实内核未测**：只在 fake modeler 层断言接受；真实内核 1e6 深布尔未运行，不作为证据。
5. **MASSPROP 文本精度**：volume 来自 `massprop.object` 消息 `{:.6}`；当前量级在 1e-6 相对容差内，
   若消息格式变化需同步 `parse_volume`。
6. **平台边界**：Linux x86-64 同进程真实 solidcore 契约（无 GPU、无窗口、无载体）；其它平台
   modeler 接线不在测试范围。
