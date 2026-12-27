# 验证记录：机械设计域第 204 轮 — 真实 solidcore 内核 `SHELLBOX` + `FEATUREEDIT` 壳行端到端（lane `featureshellrealkernel`）

分支：`solidworks/r204-featureshellrealkernel`（工作树
`/home/zenglanmu/sources/rust/yacr-worktrees/r204-featureshellrealkernel`，基于 main `86f92da3d`，
含第 203 轮全部工作）。

**本 lane 的 `cargo test`、`cargo check`、`cargo build`、`cargo clippy`、`cargo fmt --all -- --check`、
`npm test`、`npm run build`、门禁脚本与截图全部 NOT RUN**：只编辑了测试与本文档，所有验证由主控
统一运行。运行事实全部 **NOT VERIFIED**。本 lane 未改 `src`、未改依赖/patch、schema/minor、命令 ID/
i18n/前端/插件；无用户文案变化（新增的是英文内部测试断言）。

## 1. 本 lane 文件

| 文件 | 内容 |
|---|---|
| `crates/cad-cli-tools/tests/solid_feature_edit_shell.rs`（新增，约 960 行，7 个 `#[test]`） | 真实 `SolidCoreModeler`/`SolidCoreTessellator` 下 `EXTRUDE` 基体 → `SHELLBOX` 记录壳行 → `FEATUREEDIT` 编辑壳壁厚 2→3/3→4、非法与过厚壁厚零写入、undo/redo、快照重开、下游 cut 重放、两 target 独立；复用 `tests/common/solid_feature_ops_helpers.rs`（`mod common;`）的 `execute`/`base_controller`/`reopen_snapshot`/`assert_base_row`/`assert_cut_row`/`assert_volume`/`assert_history_step`/`refusal`/`stored_brep`，未改既有 helper 断言 |
| `docs/validation-mechanical-ui-r204-featureshellrealkernel.md`（新增） | 本记录 |

未改 `tests/common/mod.rs`（复用已注册的 `solid_feature_ops_helpers`，无需新 helper 文件）；集成测试
自动发现新文件，无需模块注册；未改 `src`（真实内核行为与既有 fake 期望一致，见 §3）。`AGENTS.md`
已描述 `FEATUREEDIT` 重跑下游 shell/cut 链，无需同步。

## 2. 真实内核测试 fixture 与闭式期望

**Fixture**（沿用 r177/r192）：`HostController::with_blank_document([800,600])`；`DrawingDatabaseBuilder`
放入 40 × 30 闭合矩形 4 条 z=0 LINE（id 1..4）；注入真实 `SolidCoreModeler` / `SolidCoreTessellator`；
`ToolParameter::ExtrudeDistance = 20` 后 `EXTRUDE`（`ProfileRefs`）得到基体（体积 24000，历史
order 0 `Extrude`、`inputs=[1..4]`、`Some(20)`、非对称）。测量用 `CommandId::MassProp` 解析
`massprop.object` 的 `volume=`，相对容差 1e-6（helper `assert_volume`）。

**`SHELLBOX` 语义（只读源码核对）**：

- 命令 token `SHELLBOX` → `ExtendedCommandId::Shell`，payload `CommandPayload::None`；选择只需整个
  body（也可带一个侧面子元素作为开口面）。
- `crates/cad-app/src/app_shell/shell_wall_ratio.rs`：壁厚 = `SHELL_WALL_RATIO`（0.1）× 盒体最小
  边长；未选开口面时 `DEFAULT_OPENING = FaceAxis { axis: 2, positive: true }`（**+Z 顶面开口**）；
  诊断 `shell.applied`，消息含 `with a {wall} wall ... and removed its {label} face`；成功后
  `feature_history::record(..., FeatureOperation::Shell, target, Vec::new(), Some(wall))`（order 单调
  全局递增，shell 行 `inputs` 为空、`value = Some(wall)`、`symmetric = false`）。
- `crates/cad-app/src/app_shell/opening_face.rs`：`cavity_box` 在非开口轴内缩 `wall`，开口轴
  `high[axis] = max + wall`（空腔穿出顶面一个壁厚）；`extent <= 2·wall` 时拒绝
  `shell.wall_too_large`。40 × 30 × 20 基体、默认 +Z 开口、wall 2：空腔盒 x∈[2,38]、y∈[2,28]、
  z∈[2,22]，与基体交叠 36 × 26 × 18 = 16848 → **体积 7152**（若全封闭空腔 36×26×16 则为 9024；
  7152 钉住顶面开口语义）；壳体单壳、腔体加入内面（面数 > 6）、保留 `kernel_record`。
- `crates/cad-app/src/feature_rebuild.rs`（319-340 行）：`Shell` 行 `wall = edited.or(row.value)`，
  `rebuild_shell_brep(modeler, stamp, &brep, wall)`（`opening_face.rs`：再次 `axis_aligned_box` →
  `cavity_box(..., DEFAULT_OPENING)` → 真实 kernel 盒 primitive + boolean subtract；重建不存开口
  面，回退默认 +Z）。

**编辑壳壁厚 2 → 3**：空腔交叠 34 × 24 × 17 = 13872，剩余 **10128**（全封闭 12576；顶面开口仍生效）。
3 → 4（重开后）：32 × 22 × 16 = 11264，剩余 **12736**。

**下游 cut**：`CreateCircle` r=5 @ (20,15,0) 后选 `[body, circle]` 执行 `EXTRUDECUT`
`ExtrudeCutDepth(8.0)`，历史 order 2 `BooleanSubtract` `inputs=[profile]` `Some(8.0)` `symmetric=false`。
圆完全位于空腔足迹内（wall 2：空腔 x∈[2,38]、y∈[2,28]；wall 3：x∈[3,37]、y∈[3,27]；圆 x∈[15,25]、
y∈[10,20]），切削只移除底板（高度 = wall < 8）：wall 2 → **7152 − 50π**；wall 3 →
**10128 − 75π**（编辑后下游 cut 以记录的 8 深度重放）。

**两 target**：第二矩形 20 × 10（x∈[100,120]、y∈[0,10]，id 5..8）`EXTRUDE 5` → 基体 B 体积 **1000**；
历史全局 order：A base 0、B base 1、A shell 2。`FEATUREEDIT` order 2 只重建 target A（按 target
过滤行，B 的 base 行不参与 A 的链），B 的精确 B-rep 逐字段不变。

| 测试 | 场景 | 断言 |
|---|---|---|
| `shellbox_on_an_extruded_box_records_the_shell_row_and_volume` | 真实 `EXTRUDE 20` → 选 body → `SHELLBOX` | `outcome.objects=[body]`；诊断 `shell.applied` 含 `+Z` 与 `with a 2 wall`；revision +1、undo +1；历史 len=2，base 行不变（r192 `assert_base_row`：order 0 `Extrude` `[1..4]` `Some(20)` 非对称），shell 行 order 1 `Shell` target body `inputs=[]` `Some(2.0)`；存储 B-rep 单壳、面数 > 6、`kernel_record.is_some()`、与基体 B-rep 不等；体积 ≈ **7152** 且与封闭腔 9024 相差 > 100 |
| `feature_edit_of_the_shell_row_thickens_the_real_wall` | shell 链 → `FEATUREEDIT` order 1 值 2→3 | `outcome.objects=[body]`；诊断 `feature.edited`；revision +1、undo +1；历史 len=2，base `Some(20)` 不变，shell order 1 `Some(3.0)` `inputs=[]`；B-rep 单壳/面数 >6/`kernel_record`；体积 ≈ **10128** 且与封闭腔 12576 相差 > 100 |
| `editing_the_shell_row_refuses_invalid_walls_without_writing` | ① 对 shell 链依次 `FEATUREEDIT` order 1 值 **0 / −1 / NaN / +∞ / 1_000_000.1**；② 值 **1000** | ① 错误文本以 `feature.edit_value:` 开头、含 `shell wall`、不以 `shell.wall_too_large:` 开头；② 错误文本以 **`shell.wall_too_large:`** 开头、不以 `feature.edit_value:` 开头（1000 ≤ 1e6 通过 FEATUREEDIT 校验，由 `cavity_box` 的 `20 <= 2·1000` 在空腔内核调用前拒绝）；两组均：revision、undo_depth、存储 B-rep、整个 `feature_history` 不变 |
| `undo_after_editing_the_shell_row_restores_the_geometry_and_keeps_the_row_value` | 编辑 shell 2→3 后一步 `Undo`，再 `Redo` | undo：B-rep 与编辑前**逐字段相等**、体积恢复 **7152**；base 行由 z 跨度重推 `Some(20)`；**shell 行保持会话侧最后请求值 `Some(3.0)`**（undo 只重推 Extrude 行，不回滚非 extrude 行；几何仍是 wall 2）；revision 相对编辑前 +2、undo_depth 回原值；redo：B-rep 与编辑后**逐字段相等**、体积回 **10128**、shell 行 `Some(3.0)`、revision +3、undo_depth 原值 +1 |
| `a_reopened_edited_shell_chain_keeps_the_wall_and_rebuilds_again` | 编辑 shell 到 3 → `snapshot_document`（`has_kernel_record()==true`）→ `install_snapshot` 重注入真实 modeler/tessellator | 重开历史 len=2：base `Some(20)`、shell order 1 `Some(3.0)` `inputs=[]`；B-rep `kernel_record.is_some()`；体积 **10128**；再 `FEATUREEDIT` order 1 到 4（真实内核）→ shell `Some(4.0)`、base `Some(20)`、单壳/面数 >6/`kernel_record`、体积 **12736** |
| `feature_edit_of_a_shell_row_replays_a_downstream_cut` | base → shell(2) → circle r=5 @(20,15) → `EXTRUDECUT 8`（order 2）→ `FEATUREEDIT` shell order 1 到 3 | 初始：历史 len=3（order 2 `BooleanSubtract` `inputs=[profile]` `Some(8.0)` 非对称）、单壳 + `kernel_record`、体积 ≈ **7152 − 50π**；编辑后：`feature.edited`、revision +1/undo +1、历史 len=3（base 20、shell `Some(3.0)`、cut `Some(8.0)` `inputs=[profile]` 不变）、单壳/面数 >6/`kernel_record`、体积 ≈ **10128 − 75π**（与编辑前差 > 100）；快照重开保留三行、`kernel_record` 与体积 **10128 − 75π**；原 controller undo：B-rep 与编辑前逐字段相等、shell 仍 `Some(3.0)`、cut `Some(8.0)`、base `Some(20)`、revision +2、undo_depth 回原值、体积回 **7152 − 50π** |
| `editing_a_shell_row_leaves_another_target_body_unchanged` | 两矩形 8 条 LINE → `EXTRUDE` A(20) order0、`EXTRUDE` B(5) order1 → `SHELLBOX` A order2 → `FEATUREEDIT` order 2 到 3 | 初始：历史 len=3（A base order0 `[1..4]` `Some(20)`；B base order1 `[5..8]` `Some(5)`；A shell order2 target A `inputs=[]` `Some(2.0)`），体积 A ≈ 7152、B ≈ 1000；编辑后：`outcome.objects=[body_a]`、`feature.edited`、revision +1/undo +1、历史 len=3（B 行 inputs/order/value 不变、shell `Some(3.0)`）、A 体积 ≈ **10128**、B 体积仍 ≈ **1000**、B 的精确 B-rep 逐字段不变、A 的 B-rep 改变且保留 `kernel_record` |

**关于 1e6 上界**：`FEATUREEDIT` 的 shell wall 规则是 `finite && >0 && <= MAX_EXTRUDE_DISTANCE`（=1e6，
`crates/cad-app/src/app_extrude/body_display_bounds.rs::validate_shell_edit_value`）。既已由 fake
modeler 测试 `crates/cad-app/tests/extrude_cut_rebuild.rs`
（`editing_a_shell_row_validates_the_wall_before_the_kernel`）断言 `1_000_000.0` 被接受但由
`cavity_box` 以 `shell.wall_too_large` 拒绝、`1_000_000.1` 被 `feature.edit_value` 拒绝；本 lane 的真实
内核测试只覆盖明显拒绝值（0/−1/NaN/+∞/1_000_000.1）与 `1000` 的壳尺寸拒绝，**不**在真实内核上执行
1e6 壁厚（虽然 `cavity_box` 会先于内核拒绝，仍按主控要求避免触发大值路径）。

## 3. 语义依据（只读源码核对，未改 src）

- `crates/cad-cli-tools/tests/solid_shell.rs`：真实内核 `SHELLBOX` 既有契约（`CommandPayload::None`、
  `SHELL` 记录/诊断、`shell.requires_axis_aligned_box` 拒绝 cylinder、选中侧面族开口）；
  `crates/cad-app/src/tests/drawing/shell.rs`：fake modeler 下 shell 行 `target/value>0`、cavity 盒
  `+Z` 开口尺寸 0.1 壁厚示例。
- `crates/cad-app/src/app_shell/shell_wall_ratio.rs`：`SHELL_WALL_RATIO=0.1`、
  `DEFAULT_OPENING=+Z`、`axis_aligned_box`（单壳/6 平面/placement None/法向轴向容差 1e-9）、
  `shell_selected_box`（`CommandPayload::None` 校验、`shell_target` 单 body 选择、`shell.applied`
  消息、`feature_history::record` 壳行 `inputs=[] value=Some(wall)`）。
- `crates/cad-app/src/app_shell/opening_face.rs`：`opening_face`（选中面 → 轴/符号，多面拒绝
  `shell.opening_multiple`）、`cavity_box`（`shell.wall_too_large` 在 `extent <= 2*wall`）、
  `rebuild_shell_brep`（`wall_invalid`、`axis_aligned_box` 失败 `shell.requires_axis_aligned_box`、
  真实 kernel `Primitive Box` + `Boolean Subtract`、`DEFAULT_OPENING`）。
- `crates/cad-app/src/feature_rebuild.rs`：`rebuild_feature_chain` 按 target 过滤行并按 order 排序；
  `Shell` 行 `wall = edited.or(row.value)`、非正/非有限拒绝 `feature.rebuild_shell`、重建
  `rebuild_shell_brep` 后回写 `Some(wall)`；`BooleanSubtract` 行保留记录深度（非对称盲切），编辑
  base/shell 后仍按记录 8 重放；`Extrude` 行编辑值 `validate_extrude_distance`。
- `crates/cad-app/src/app_extrude/body_display_bounds.rs`：`FEATUREEDIT` 按行操作校验值（`Shell` →
  `validate_shell_edit_value`：`feature.edit_value`，`finite && >0 && <=1e6`），校验在读取 drawing、
  内核与任何写入之前；成功后 `rebuilt.values` 回写历史行、诊断 `feature.edited`、一次 revision/undo。
- `crates/cad-app/src/app_history.rs` + `application_session_dispatch.rs`：`Undo`/`Redo` 只应用
  drawing 补丁并 `reconcile_extrude_values`（只重推 `Extrude` 行，非 extrude 行保留会话侧值），
  因此 undo 后 shell 行仍 `Some(3.0)` 而几何/体积回到 wall 2；redo 回放补丁恢复编辑后 B-rep。
- `crates/cad-app/src/feature_history.rs`：`record`/`record_symmetric` order 全局 `max+1`、`inputs`
  过滤 target 并去重；`FeatureHistoryRow` 存 `order/operation/target/inputs/value/suppressed/symmetric`。
- `crates/cad-kernel-solidcore/src/record/*`：`from_record` 输出 `placement: None`；`keep_record` 仅对
  单壳无 placement 结果写 `kernel_record`（壳体和布尔结果保留）；`axis_aligned_box` 对真实
  `EXTRUDE` 矩形得到的 6 面轴向平面盒应可读（本测试即端到端验证该假设）。
- `crates/cad-app/tests/extrude_cut_rebuild.rs`：fake modeler 壳行边界先例（`feature.edit_value` 对
  0/−1/NaN/+∞/1e6+0.1 拒绝；1e6 通过校验后由 fake box 以 `shell.wall_too_large` 拒绝；`calls.len()==1`
  证明只在基体挤出后拒绝）；本测试的 `1000 → shell.wall_too_large` 与之一致（真实基体 z 跨度 20）。

## 4. 主控验证命令（本 lane 全部 NOT RUN，**NOT VERIFIED**）

```bash
cargo test -p cad-cli-tools --test solid_feature_edit_shell --locked
cargo test -p cad-cli-tools --test solid_feature_edit_cut --test solid_feature_ops --test solid_shell --locked
cargo check -p cad-cli-tools --all-targets --locked
cargo clippy -p cad-domain -p cad-db -p cad-store-zip -p cad-app -p cad-ui-core -p cad-host -p cad-constraint -p cad-connector-acadrust -p cad-kernel-solidcore -p cad-cli-tools --all-targets --locked -- -D warnings
cargo fmt --all -- --check
python3 scripts/check-file-size.py
python3 scripts/check-file-naming.py
python3 scripts/check-command-docs.py
```

（如主控需回归壳行 fake 校验：`cargo test -p cad-app --test extrude_cut_rebuild --locked`。）

## 5. 风险点（如实记录；主控运行如失败请按闭式数值定位，**不要放宽断言**）

1. **真实内核测试未运行**：所有期望来自只读源码与闭式体积。最大未知是 **`rebuild_shell_brep` 在真实
   `EXTRUDE` 矩形基体上调用 `axis_aligned_box`**：它要求 `shells.len()==1 && face_count()==6 &&
   placement.is_none()`，且 6 个面都是 `BrepSurface::Plane`、法向轴向（其他分量 ≤1e-9）。solidcore
   的 `from_record` 输出 `placement: None`、矩形挤出应为 6 个轴向平面面，但该路径此前无真实内核测试
   （`solid_shell.rs` 只用 `Box` primitive）。若 `SHELLBOX` 本身在 `EXTRUDE` 基体上即以
   `shell.requires_axis_aligned_box` 失败，第 1 个测试会暴露；这是 kernel 输出结构/lift 的真实行为，
   不是测试夹具问题，需主控决定是否修改 `axis_aligned_box`（例如容忍 `placement: Some(identity)` 或
   允许等价平面拆分的 6 面以上盒体），本 lane 未改 `src`。
2. **真实内核布尔/质量属性对开口壳的容差**：壳体的顶面是带内环（或拆分的 4 四边形）的平面面，腔体
   开口穿出顶面，布尔结果必须是单壳且由 solidcore `MassProperties` 给出 7152/10128/12736。若内核
   需要额外分裂面或容差导致体积偏离 1e-6 相对容差，测试会如实失败（闭式值不放宽）。
3. **下游 cut 与壳体的相交**：圆完全位于空腔足迹内、切削底面与基体 z=0 面重合（与 r177 盲切相同
   的共面情形），预期只移除底板（高度 = wall）。若布尔出现共面/单壳差异（如底部圆孔导致多壳），
   第 6 个测试会如实失败。
4. **`kernel_record` 的保留**：`assert_shell_brep` 要求壳体/编辑后/重开后 `kernel_record.is_some()`。
   取决于 solidcore `keep_record` 在带内环平面面的 `to_record` 判定（仅 `LIFT_UNSUPPORTED` 结构化
   拒绝仍保留记录，`solid.pcurve_not_exact` 等则不写）。若布尔结果记录丢失，是真实内核行为，需要
   报告而非跳过断言。
5. **两 target 的 order 与重建过滤**：order 全局递增（A base 0、B base 1、A shell 2）；
   `rebuild_feature_chain` 按 target 过滤后 A 的行是 [0, 2]（`rows[base+1..]` 重放 shell），B 的基体
   行不参与。如实际实现另有顺序语义，第 7 个测试会暴露。
6. **`1000` 的拒绝路径**：前提是 `EXTRUDE` 矩形基体通过 `axis_aligned_box`（风险 1），并且
   `FEATUREEDIT` 校验（≤1e6）在 `rebuild_shell_brep` 之前。预期错误文本以 `shell.wall_too_large:`
   开头，且零写入；若内核前的 `axis_aligned_box` 先失败，错误码会是
   `shell.requires_axis_aligned_box`。
7. **未测 1e6 真实内核壁厚**：只在 fake modeler 层有 1e6 接受证据；本文件用 `1000` 触发真实
   `shell.wall_too_large`，并在文档中注明（按主控要求避免执行大值）。
8. **平台边界**：Linux x86-64 同进程真实 solidcore 契约（无 GPU、无窗口、无载体）；其它平台 modeler
   接线不在测试范围。
