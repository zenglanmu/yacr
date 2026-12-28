# Round 286 — SWEEP base in the applied feature-history rebuild chain (`.ymodel` minor 101)

状态：**NOT RUN**。本轮只在源码层完成实现、测试与文档编辑；没有运行
`cargo test`/`cargo check`/`cargo build`、npm、截图或任何门禁脚本。下面所有
“应通过/覆盖”均为主控待验证项，不是已运行证据。

## 目标

让应用特征历史（`tables/feature-history.json`）记录并重建 `SWEEP` 基体：

- 记录会话 `sweepTwist`（度）与 `sweepTwistLaw`（`0` 线性 / `1` 每段等分 /
  `2` 缓入缓出）到行键 `sweep_twist`、`sweep_twist_law`。
- `FEATURESUPPRESS`/`UNSUPPRESS`、`FEATUREDELETE`、`FEATUREREORDER`、
  `ROLLBACK`/`ROLLFORWARD` 按记录的顺序输入（整实体闭合 profile、路径、可选
  第二条开放链引导线）和扭转设置重放 SWEEP 基体及下游 cut/shell。
- `FEATUREEDIT` 对 Sweep 行明确拒绝（无 distance/angle 可编辑）。
- 新 Sweep 行写 `.ymodel` minor **101**；旧档缺键仍可打开，但重建按
  `feature.sweep_settings_missing` 显式拒绝，不猜默认。
- 旧 Extrude/Revolve/Loft/Shell/cut 行为与旧测试保持。

## 设计

### 共享命令/重建几何

- 新 `crates/cad-app/src/app_sweep_geom.rs`（328 行）：
  - `place(drawing, document, refs, twist_degrees, law_number) -> PlacedSweep`：
    调 `app_sweep_guide::plan` 分类选择，按命令原顺序执行 profile 简单/共面、
    path 校验、截面环放置、扭转范围校验（`sweep.twist_range`）与扭转规律解析
    （`sweep.twist_law`），与原命令逐字相同的错误码/文案。
  - `PlacedSweep::is_multi`、`single_brep`（内核 `ExtrudeProfile`，原错误文案
    `sweep.unexpected_mass`/`solid.kernel_failed` 不变）、`multi_brep`
    （`app_sweep_guide::{stations,rings}` + 原 `brep_from_rings`/`plane_face`）。
  - 原 `app_sweep.rs` 中的几何与 `brep_from_rings`/`plane_face` 原样迁入；命令
    的地形、诊断码/文案/顺序/对象数不变。
- `app_sweep.rs`（482→261 行）：单段与多段两个提交路径都由 `place` 产出几何；
  两处提交成功后都调用 `feature_history::record_sweep(..., twist_deg,
  law_number)`。`value` 保留旧语义（单段 = 路径长度；多段 = 路径首尾弦长）。
  单段路径本身不消费 twist/law，但仍记录会话值（缺省 0/0），重建时共享
  `place` 自会得到同一几何。

### 命令与历史的输入边界

- 命令仍支持平面 B-rep 面作为 profile 子元素（`brep:face:...`）；历史行只持久化
  整实体 `EntityId`（`inputs` 按选择顺序、去重）。
- 历史重建用 `refs_for(document, &inputs)`（无 sub_element/instance/default
  document）调用同一 `place`，因此：
  - 整实体 profile / 路径 / 引导线可原样还原；
  - 面/边子元素 profile 无法从 `EntityId` 还原：其父 body 实体进入
    `app_sweep_guide::plan` 的 `sweep.unsupported_entity` 分支（或缺失时
    `sweep.selection_changed`），按稳定 `sweep.*` 错误零写入拒绝，**不近似重建**
    不同几何；
  - 缺失实体、无闭合 profile、路径/引导非法等同样由共享 plan 的稳定
    `sweep.*` 错误拒绝。
- 命令对子元素的既有行为与历史记录方式不变。

### 历史字段与严格解码

`FeatureHistoryRow` 新增：

- `sweep_twist: Option<f64>`（度）；
- `sweep_twist_law: Option<f64>`（0/1/2）。

`feature_history.rs`（608 行；原内嵌测试迁到 `feature_history/tests.rs` 485 行）：

- `record_sweep(rows, target, inputs, value, twist_degrees, law_number)` 写入
  `Some(...)` 两键并保留 `value`。
- `to_json` 只对 `operation == Sweep` 且 `Some` 的行写 `sweep_twist` /
  `sweep_twist_law`，不写 `None`；非 Sweep 不写。
- `from_json` 接受两键并限定仅 Sweep 行；数字必须有限；非 Sweep 带键报
  `feature_history.sweep_twist:` / `feature_history.sweep_twist_law:`；非数字
  报同一前缀；缺键为 `None`。
- `live_rows` 复制两字段。

### 重建链

`feature_rebuild.rs`（509→593 行）：

- base 识别扩为 `Extrude | Revolve | Loft | Sweep`；base 之前行与“多个 base”
  拒绝文案同步为 `extrude, revolve, loft or sweep`。
- Sweep base 先校验 `sweep_twist`/`sweep_twist_law` 均存在，否则
  `feature.sweep_settings_missing`（写入前、不猜默认）；`symmetric` 拒绝
  `feature.rebuild_value`；编辑 base 拒绝
  `feature.edit_unsupported: sweep has no editable distance or angle`。
- 通过共享 `app_sweep_geom::place` 还原并构建：多段/采样路径/非零扭转/引导线
  解析构建，不需要 modeler；单段无扭转无引导路径走内核 `ExtrudeProfile`，需要
  modeler，无 modeler 时在提交前按既有 `unsupported-runtime: solid-modeler`
  拒绝。下游 cut/shell 仍需 modeler（旧行为）。
- Sweep base 的 `values` 为空，重建不覆盖行 `value`（保留命令记录的路径长度/弦长）。
- `symmetric`/`value` 对 Sweep base 的旧风格拒绝保留；非法扭转值由共享
  `place` 报 `sweep.twist_range`，非法 law 报 `sweep.twist_law`。
- 旧 Extrude/Revolve/Loft 行为保持；Loft 仍不需要 modeler。

其他链命令：

- `feature_suppress.rs`：`base_order` 识别加入 Sweep；base 行抑制保持显示-only
  回退，非 base 抑制按前缀重建（Sweep 基体不再 display-only）；释放逻辑不变。
- `app_feature_delete.rs`：删除 base 识别加入 Sweep。
- `app_feature_reorder.rs`：base 锚点识别加入 Sweep；`feature.reorder_base`
  文案改为 `the base extrude, revolve, loft or sweep row is the chain anchor and
  cannot be reordered`。
- `app_feature_rollback.rs`：base 识别加入 Sweep。
- `app_extrude/body_display_bounds.rs`：`FEATUREEDIT` 对 Sweep 行返回
  `feature.edit_unsupported: sweep has no editable distance or angle`，零写入。
- `feature_edit.rs` 文档补充 Sweep。

### 格式 minor 101 与读门

- `cad-domain/src/ymodel/mod.rs`：`FORMAT_MINOR = 101`，文档新增 101 说明。
- `cad-store-zip/src/minor/format_minor_plain.rs`：
  `FORMAT_MINOR_FEATURE_HISTORY_SWEEP_SETTINGS = 101`；编译断言
  `LOFT_CLOSED + 1 == SWEEP_SETTINGS`；`document_minor` 最高优先检测
  `has_feature_history_sweep_settings()`（任一 Sweep 行有
  `sweep_twist` 或 `sweep_twist_law` 键即 101）。
- `cad-db/src/snapshot/has_bom_rollup.rs`：新增
  `has_feature_history_sweep_settings()`（任一行存在任一键）。
- 新读门
  `cad-store-zip/src/read/feature_history_sweep_settings_gate.rs`，在 `read.rs`
  注册并在 `max_entry_bytes_gate.rs` 的 loft gate 之后调用：minor < 101 且
  snapshot 带任一键 → `unsupported_minor`，消息含 `sweep_twist`、
  `sweep_twist_law`、`101`。
- `minor.rs` 文档表新增 101 行；top-tier 测试改为
  `SWEEP_SETTINGS == FORMAT_MINOR`、`LOFT_CLOSED == SWEEP_SETTINGS - 1`、
  `DRAWING_VIEW_ROTATIONS == LOFT_CLOSED - 1`。
- 旧档缺键的 Sweep 行不抬升 minor，仍可打开；重建按
  `feature.sweep_settings_missing` 拒绝。

## 旧测试同步（逐个旧→新）

1. `crates/cad-app/src/tests/drawing/revolve_base_rebuild.rs`
   - 旧 `a_sweep_base_chain_refuses_by_name`（Sweep base 报
     `feature.rebuild_missing_base`）→ 拆为两个用例（函数改名
     `a_chain_without_a_base_or_a_sweep_base_without_settings_refuses_by_name`）：
     Sweep base 缺设置报 `feature.sweep_settings_missing`；无 base 的 cut 链仍报
     `feature.rebuild_missing_base`，detail 旧
     `"no applied extrude or revolve base"`（Loft 轮已改
     `"no applied extrude, revolve or loft base"`）→ 新
     `"no applied extrude, revolve, loft or sweep base"`。
   - `feature.reorder_base` 文案断言
     `"base extrude, revolve or loft row"` → `"base extrude, revolve, loft or sweep row"`。
   - 两处 `FeatureHistoryRow` 字面量补 `sweep_twist: None, sweep_twist_law: None`。
2. `crates/cad-app/src/tests/drawing/feature_loft_rebuild.rs`
   - `feature.reorder_base` 文案断言同上 → `"base extrude, revolve, loft or sweep row"`。
   - 注释“SWEEP base remains unsupported with the existing generic refusal” →
     明确说明 Sweep 行也无 distance/angle，显式拒绝并命名 sweep；断言仍为前缀
     `feature.edit_unsupported:` + 包含 `sweep`（现命中显式话术
     `feature.edit_unsupported: sweep has no editable distance or angle`）。
   - 3 处行字面量补两字段。
3. 测试夹具 `FeatureHistoryRow` 补 `sweep_twist: None, sweep_twist_law: None`：
   - `crates/cad-app/src/feature_history/tests.rs`（3 处：an_undone、shell_row、
     loft_row；sweep_row 自带）
   - `crates/cad-app/src/tests/drawing/extrude_profile/{feature_delete,feature_reorder,feature_suppress,midplane,rebuild_chain,rollback}.rs`（共 12 处）
   - `crates/cad-app/tests/extrude_cut_rebuild.rs`（4 处）
   - `crates/cad-app/tests/feature_history_roundtrip.rs`（history()，1 处）
   - `crates/cad-app/tests/feature_rollback_marker.rs`（2 处）
   - `crates/cad-host/src/tests/mechanical/a_suppressed_feature_hides_its_body_and_filters.rs`（6 处）
   - `crates/cad-host/src/tests/mechanical/body_entity.rs`（3 处）
4. `crates/cad-store-zip/tests/*_minor.rs` 12 个文件：
   `assert_eq!(cad_domain::ymodel::FORMAT_MINOR, 100)` → `101`：
   `pierce_ellipse_minor.rs`、`pierce_arc_minor.rs`、`tangent_constraint_minor.rs`、
   `symmetric_lines_minor.rs`、`midpoint_arc_minor.rs`、`fix_constraint_minor.rs`、
   `pierce_ellipse_arc_minor.rs`、`tangent_side_minor.rs`、`constraint_more_minor.rs`、
   `tangent_ellipse_minor.rs`、`pierce_constraint_minor.rs`、`symmetric_radials_minor.rs`。
5. `crates/cad-store-zip/tests/archive/archive_two_writes_of_one_snapshot_are_byte_identical.rs`：
   `FORMAT_MINOR, 100` → `101`；描述串末尾
   `loft_closed flag to 100` → 追加
   `; the applied feature-history sweep sweep_twist/sweep_twist_law settings to 101`。
6. `crates/cad-store-zip/src/minor.rs` top-tier 断言旧
   `LOFT_CLOSED == FORMAT_MINOR` / `DRAWING_VIEW_ROTATIONS == LOFT_CLOSED - 1`
   → `SWEEP_SETTINGS == FORMAT_MINOR` / `LOFT_CLOSED == SWEEP_SETTINGS - 1` /
   `DRAWING_VIEW_ROTATIONS == LOFT_CLOSED - 1`。

## 新测试矩阵

- `crates/cad-app/src/feature_history/tests.rs` 追加 4 项：
  `record_sweep_stores_the_twist_settings_and_value`、
  `sweep_keys_are_written_only_for_a_sweep_row_that_carries_them`、
  `from_json_rejects_non_sweep_or_non_number_sweep_settings`、
  `an_old_sweep_row_without_twist_settings_decodes_as_none`。
- `crates/cad-app/src/tests/drawing/feature_sweep_rebuild.rs`（912 行）12 项：
  1. `sweep_commands_record_the_twist_settings_and_old_value_semantics`：单段默认
     0/0 与 value 5.0；多段 90°/law 2 与首尾弦长；引导线 inputs 顺序与解析构建。
  2. `a_twisted_guided_multi_sweep_base_replays_through_suppress_and_unsuppress`：
     扭转+引导+多段基体与下游 cut 的抑制/解除，几何与直接命令一致。
  3. `a_single_segment_sweep_base_replays_through_the_modeler_and_refuses_without_one`：
     单段基体重建走内核（ExtrudeProfile curves=4 distance=5.0）；无 modeler 时
     `unsupported-runtime: solid-modeler` 零写入。
  4. `a_multi_sweep_base_replays_without_a_modeler_until_a_downstream_operation_needs_one`。
  5. `deleting_a_sweep_base_or_a_downstream_cut_rebuilds_from_the_recorded_inputs`。
  6. `reordering_downstream_rows_on_a_sweep_chain_replays_the_chain`：
     base 锚点 `feature.reorder_base` 新文案；下游 cut/shell 交换重放。
  7. `rollback_and_rollforward_replay_the_sweep_base_chain`。
  8. `feature_edit_refuses_a_sweep_row_with_zero_writes`。
  9. `a_legacy_sweep_row_missing_twist_settings_refuses_rebuild_with_zero_writes`：
     分别缺 twist / 缺 law / 两者缺，经 suppress/delete/rollback 同码零写入。
  10. `invalid_sweep_twist_values_refuse_rebuild_with_zero_writes`：
      NaN → `sweep.twist_range:`；law 3.0 → `sweep.twist_law:`。
  11. `a_sweep_base_with_unrestorable_inputs_refuses_rebuild_with_zero_writes`：
      缺 profile → `sweep.profile_missing:`；面 profile 仅父 body id →
      `sweep.unsupported_entity:`；缺失输入 → `sweep.selection_changed:`。
  12. `a_sweep_base_suppress_keeps_the_display_only_fallback`：base 行抑制不变。
- `crates/cad-store-zip/tests/sweep_history_minor.rs`（221 行）6 项：
  两键写 minor 101 且回读；任一单键也 101；缺键旧 Sweep 行保持 38；普通文档 4；
  minor 100 带任一键 `unsupported_minor`（消息含 sweep_twist / sweep_twist_law / 101）；
  minor 100 无键仍可打开。
- `crates/cad-app/tests/feature_history_roundtrip.rs` 追加
  `sweep_twist_settings_save_and_reload_and_legacy_rows_omit_them`：host 快照
  持久化/回读、缺键旧行、非 Sweep 带键严格拒绝。

## 主控验证命令（待运行）

```bash
cargo test -p cad-app --lib feature
cargo test -p cad-app --lib sweep
cargo test -p cad-app --lib loft
cargo test -p cad-app --lib tangent
cargo test -p cad-app --lib revolve
cargo test -p cad-store-zip --locked
cargo test -p cad-app --lib --locked
cargo test -p cad-host --lib mechanical
cargo check -p cad-app -p cad-store-zip -p cad-db --all-targets --locked
cargo clippy -p cad-app -p cad-store-zip -p cad-db -p cad-domain -p cad-host --all-targets --locked -- -D warnings
cargo fmt --all -- --check
python3 scripts/check-file-size.py
python3 scripts/check-file-naming.py
python3 scripts/check-command-docs.py
python3 scripts/check-architecture.py
python3 scripts/check-i18n.py
```

（clippy 的 10-crate 范围以主控既有清单为准；以上命令均**未运行**。）

## 风险点

- 未编译验证：`feature_history/tests.rs` 由原 `mod tests` 拆出为目录子模块，
  需确认 `mod tests;` 解析与私有项可见性；`app_sweep_geom` 新增导入/借用按
  Rust 语义推演，未过编译。
- `feature_sweep_rebuild.rs` 的 fake modeler 调用序列（尤其 shell 下游
  `Primitive`/`Subtract`）沿用 Loft 轮同型夹具，需主控运行确认与 shell 重建实际
  调用一致。
- 单段 SWEEP 历史重建依赖 modeler 而多段/扭转/引导解析构建不依赖，modeler
  存在性分支由几何决定；测试覆盖两条路径。
- 面/边子元素 profile 的历史重建边界以共享 `sweep.unsupported_entity` /
  `sweep.selection_changed` 稳定码拒绝，不新增专用码。
- `format_minor_plain.rs` 969 行、`feature_sweep_rebuild.rs` 912 行，距 1000
  行门禁余量较小，后续修改需注意。
- 只写验证文档（NOT RUN）；`docs/compatibility.md` 与
  `docs/mechanical-command-target.md` 由主控更新。

## 主控验证修正（2026-12-29）

- 主控修复：`feature_sweep_rebuild.rs` 单段 Sweep modeler 调用期望改为累计日志（抑制时 base Extrude 5 + 解除时 base Extrude 5 + cut Extrude 2 + Subtract，四条）；去掉 3 处未使用 `mut session`（clippy）；`cargo fmt --all` 格式化 9 个文件。
- 主控验证：`cad-app --lib sweep` 81 passed、`--lib feature` 77、`--lib loft` 31、`--lib tangent` 77/1 ignored、`--lib revolve` 21、`cad-app --lib` 5640 / 3 ignored、`cad-ui-core --lib` 1657 / 1 ignored、`cad-host --lib mechanical` 17、`cad-store-zip` 全部通过、10-crate clippy、fmt、门禁（i18n 11123、file-size 7581、architecture 42、file-naming、command-docs 0 mismatches）通过。本轮无截图。
