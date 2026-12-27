# 机械设计域 UI / 能力复刻第 231 轮（lane `revolvebase`）验证记录（NOT RUN）

本 lane 只编辑文件，**未运行** cargo test/build/check、npm test/build/tsc、任何截图或门禁；全部验证由主控执行。

## 1. 范围

把 `REVOLVE` 基体接入 `rebuild_feature_chain`（此前只认 `Extrude` 基体，其他基体在
`FEATUREEDIT`/抑制/删除/重排/回滚时报 `feature.rebuild_missing_base` 或 Unsupported）：

- `crates/cad-app/src/app_revolve.rs`：抽出共享 helper
  `Application::revolve_setup(document, refs, world_axis_code) -> CadResult<RevolveSetup>`
  （profile + 构造轴线/世界轴选择 + 轴平面检查）和
  `revolve_brep(modeler, stamp, &setup, angle_deg) -> CadResult<(BrepData, Vec<Diagnostic>)>`；
  `REVOLVE` 命令路径改为调用同一 helper，行为/诊断/历史记录不变（`inputs` 仍为全部
  selection refs 的实体 id，`value` 仍为角度）。新增 `DEFAULT_REVOLVE_AXIS_CODE = 0.0`（X）。
- `crates/cad-app/src/feature_rebuild.rs`：基体行匹配 `Extrude | Revolve`；`Revolve` 基体校验角度
  `(0,360]`（`validate_revolve_angle`，`revolve.angle_invalid`）、拒绝 `symmetric=true`
  （`feature.rebuild_value`）、用 `revolve_setup(..., DEFAULT_REVOLVE_AXIS_CODE)` +
  `revolve_brep` 重建（记录 inputs 里的构造轴线仍被识别为轴，构造线不进入 profile）；后续
  第二个 `Extrude`/`Revolve` 行统一拒绝为非唯一基体。下游 `BooleanSubtract`/`Shell` 逻辑不变。
- `feature_edit`（`app_extrude/body_display_bounds.rs`）：`Revolve` 行编辑值走
  `validate_revolve_angle`（与命令一致，`revolve.angle_invalid`）。
- `feature_suppress.rs`：base 识别含 `Revolve`（旋转基体抑制沿用 Extrude 基体的
  display-only 回退；下游 cut/shell 抑制按前缀重建旋转基体）。
- `app_feature_delete.rs`：删除 `Revolve` 基体行同 Extrude 基体（删除 body 与全部行）。
- `app_feature_reorder.rs`：`Revolve` 基体行不可重排（`feature.reorder_base`）。
- `app_feature_rollback.rs`：每个 target 的 base 定位含 `Revolve`（marker 早于旋转基体时
  正确报 `feature.rollback_before_base`）。
- `AGENTS.md` feature-history 句更新。
- 测试：新 `crates/cad-app/src/tests/drawing/revolve_base_rebuild.rs`（fake modeler，10 项）、
  `crates/cad-app/src/tests/drawing/mod.rs` 注册；新 `crates/cad-cli-tools/tests/solid_revolve_rebuild.rs`
  （真实 solidcore，7 项：旋转角编辑 150π→75π→37.5π、无效角拒绝、undo、下游 through-all cut
  抑制/解除 135π↔150π、rollback/rollforward、下游 cut 编辑(盲深 12)/重排/删除 135π、snapshot
  重开后再编辑 37.5π、删除旋转基体+undo、构造轴线旋转 72π→36π）。

## 2. 错误文案变更（无新增错误码，仅改既有 detail）

| 位置 | 旧 | 新 |
|---|---|---|
| `feature.rebuild_missing_base` detail | `body N has no applied extrude base` | `body N has no applied extrude or revolve base` |
| `feature.rebuild_unsupported`（base 之前行） | `rows before the base extrude cannot be rebuilt` | `rows before the base extrude or revolve cannot be rebuilt` |
| `feature.rebuild_unsupported`（第二个基体） | `a target with more than one base extrude is not modelled` | `a target with more than one base feature is not modelled` |
| `feature.reorder_base` detail | `the base extrude row is the chain anchor and cannot be reordered` | `the base extrude or revolve row is the chain anchor and cannot be reordered` |

旧测试同步：仓库内未发现断言上述 detail 文本的测试（`feature.reorder_base` 测试只断言错误码
`contains("feature.reorder_base")`）；`FeatureHistoryRow` 字面量/字段、schema、`.ymodel` minor、
命令 ID、i18n、前端、插件均未改动。

## 3. 主控验证命令（待运行，全部 NOT RUN）

```bash
cargo test -p cad-app --lib feature --locked
cargo test -p cad-app --lib revolve --locked
cargo test -p cad-app --lib rebuild --locked
cargo test -p cad-app --lib drawing --locked
cargo test -p cad-cli-tools --test solid_revolve_rebuild --locked
cargo test -p cad-cli-tools --test solid_feature_edit_shell --locked
cargo test -p cad-cli-tools --test solid_revolve --locked
cargo test -p cad-cli-tools --test solid_feature_ops --locked
cargo test -p cad-cli-tools --test solid_feature_suppress_geometry --locked
cargo test -p cad-cli-tools --test solid_feature_edit_cut --locked
cargo test -p cad-cli-tools --test solid_blind_cut_rebuild --locked
cargo test -p cad-cli-tools --test solid_extrude_cut_symmetric --locked
cargo test -p cad-host --lib mechanical --locked
cargo check -p cad-app -p cad-cli-tools --all-targets --locked
cargo clippy -p cad-domain -p cad-db -p cad-store-zip -p cad-app -p cad-ui-core -p cad-host -p cad-constraint -p cad-connector-acadrust -p cad-kernel-solidcore -p cad-cli-tools --all-targets --locked -- -D warnings
cargo fmt --all -- --check
python3 scripts/check-file-size.py
python3 scripts/check-file-naming.py
python3 scripts/check-command-docs.py
python3 scripts/check-architecture.py
python3 scripts/check-i18n.py
```

## 4. 证据边界 / 风险点

- 本 lane 的所有测试均 **NOT RUN**；上述“期望值”是按几何解析计算与既有真实内核用例
  （`solid_revolve.rs` 的 16π 管体）推得的，不是已运行结果。
- 世界轴选择：旋转行持久化格式只有 `inputs`（profile 实体 + 可选构造轴线 LINE 实体）与
  `value`（角度），**没有**记录世界轴代码（`RevolveAxis` 0/1/2）。重建在 inputs 中没有构造轴线时
  使用命令默认世界轴 **X（code 0）**；因此命令当时若显式选择世界 Y/Z 轴，后续重建会按 X 轴重放
  ——这是既有持久化格式限制，无 schema/minor 变更下无法消解；构造轴线路径（轴在 inputs 中）
  可完整复现。
- 真实内核下 `SHELLBOX` 只能作用于轴对齐盒体，旋转基体（圆柱/管）上的下游 shell 重建会被既有
  `shell.requires_axis_aligned_box` 拒绝；shell 下游重放在 cad-app 用返回 unit box 的 fake modeler
  覆盖，真实内核测试只覆盖下游 `EXTRUDECUT` 链。
- 角度编辑到非 360° 时半/部分圆柱的 B-rep 边为弧段，既有 `brep_z_bounds` 对 `Arc` 只用端点 z；
  真实内核测试刻意只在**无下游 cut** 的链上编辑为 180°/90°，下游 cut 链保持 360° 基体，避免依赖
  该既有边界算法。
- 未改 `.ymodel` minor、`FeatureHistoryRow` 字段、命令 ID、i18n、前端、插件；未运行任何构建/测试/
  截图；无像素/GPU/性能结论。

## 主控验证修正（2026-12-28）

- 真实 solidcore 测试 `solid_revolve_rebuild.rs` 原计划断言 180°/90° 部分角重建体积（75π/37.5π/36π）；运行返回 `solid.lift_unsupported: a 'rational-spline' edge curve is not mapped to the neutral B-rep in P1 (only lines, circles (full or open) and exactly straight splines are)`——solidcore 部分角旋转产生 rational-spline 边，当前中性 B-rep 抬升不支持。测试改为断言显式拒绝、零写入/零修订/零 undo/体积与行角度保持 360°；整圈 360° 编辑/重开重建通过。cad-app fake modeler 10 项仍覆盖角度参数与事务路径。
- `revolve_base_rebuild.rs` 修正 rollback/rollforward 测试的 `calls` 遮蔽编译错误（第一次 clone 改名 `first`，rollforward 后再 lock 共享 Arc）。
- AGENTS feature-history 句补充部分角限制。
