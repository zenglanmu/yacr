# 机械设计域 UI / 能力复刻第 286 轮验收（2026-12-28）

本轮 1 条后端 lane：`sweeprebuild`（SWEEP 基体进入应用特征历史重建链：记录扭转角/规律、`sweep_twist`/`sweep_twist_law` 行键与 `.ymodel` minor 101 gate、抑制/删除/重排/回滚/下游 cut/shell 重放、FEATUREEDIT 对 Sweep 明确拒绝）；主控合并、编译/测试/旧测试同步/clippy/fmt/门禁验收。

## 1. 合入提交

| 提交 | 内容 |
|---|---|
| `4fad97e46` | **SWEEP 历史重建**（50 文件）：新 `app_sweep_geom.rs` **328**（共享 place/PlacedSweep/single/multi brep）；`app_sweep.rs` 482→**261**（命令共用 place + record_sweep）；`feature_history.rs` **608**（sweep 字段/record_sweep/to_json/from_json；测试迁 `feature_history/tests.rs` **485** + 4 单元）；`feature_rebuild.rs` 509→**593**（Sweep base/缺设置拒绝/旧 Extrude/Revolve/Loft 回归）；`body_display_bounds.rs` FEATUREEDIT Sweep 拒绝；delete/reorder/rollback/suppress base 识别同步；`cad-domain` `FORMAT_MINOR=101`；store-zip minor 101 gate + `feature_history_sweep_settings_gate.rs` + `has_feature_history_sweep_settings()` + `minor.rs` 文档/测试；新 host `feature_sweep_rebuild.rs` **912**（12 项）、store-zip `sweep_history_minor.rs` **221**（6 项）、roundtrip/单元；旧测试 minor pin 100→101、Sweep base 拒绝用例改 `sweep_settings_missing`、13+ 文件行字面量补字段；`AGENTS.md`；lane 验证文档。 |
| 主控修复 | `feature_sweep_rebuild.rs` 单段模型调用期望改累计日志（抑制 base Extrude 5 + 解除 base Extrude 5 + cut Extrude 2 + Subtract）；去 3 处未用 `mut session`（clippy）；`cargo fmt --all` 格式化 9 文件；lane 文档追加主控验证节。 |
| 本轮验证 | 本文件；本轮无截图（历史重建为 Rust 单元/集成 + 归档 minor gate 验证）。 |

## 2. 本轮用户可见变化

- 特征历史现在能重建 **SWEEP（扫掠）基体**：按记录的整实体轮廓/路径/可选引导线输入顺序与 `sweep_twist`（度）、`sweep_twist_law`（线性/每段等分/缓入缓出）重放扫掠；`FEATURESUPPRESS`/`FEATUREUNSUPPRESS`/`FEATUREDELETE`/`FEATUREREORDER`/`ROLLBACK`/`ROLLFORWARD` 会重放 Sweep 基体并继续下游 cut/shell；`FEATUREEDIT` 对 Sweep 行明确提示无距离/角度可编辑（零写入）。
- 含 Sweep 行的新文档写 `.ymodel` minor **101**；旧档缺 `sweep_twist`/`sweep_twist_law` 仍可打开，但重建按 `feature.sweep_settings_missing` 明确拒绝（不猜默认）。单段直路径无扭转无引导重建仍走内核 `ExtrudeProfile`（需要 modeler）；多段/采样路径/扭转/引导线解析构建不需 modeler，下游 cut/shell 仍需要 modeler。Loft 重建与其它旧行为保持不变。

## 3. 主控验证（2026-12-28，Linux 主开发宿主）

```text
cargo check -p cad-app -p cad-store-zip -p cad-db --all-targets --locked        PASS
cargo test -p cad-app --lib sweep --locked                                      PASS 81 passed
cargo test -p cad-app --lib feature --locked                                    PASS 77 passed
cargo test -p cad-app --lib loft --locked                                       PASS 31 passed
cargo test -p cad-app --lib tangent --locked                                    PASS 77 passed / 1 ignored
cargo test -p cad-app --lib revolve --locked                                    PASS 21 passed
cargo test -p cad-store-zip --locked                                            PASS（全部 lib/integration tests 通过）
cargo test -p cad-app --lib --locked                                            PASS 5640 passed / 0 failed / 3 ignored
cargo test -p cad-ui-core --lib --locked                                        PASS 1657 passed / 0 failed / 1 ignored
cargo test -p cad-host --lib mechanical --locked                                PASS 17 passed
cargo clippy -p cad-domain -p cad-db -p cad-store-zip -p cad-app -p cad-ui-core -p cad-host -p cad-constraint -p cad-connector-acadrust -p cad-kernel-solidcore -p cad-cli-tools --all-targets --locked -- -D warnings PASS
cargo fmt --all -- --check                                                      PASS
python3 scripts/check-i18n.py                                                   PASS 11123 keys, 2 catalogs
python3 scripts/check-file-size.py                                              PASS 7581 files, limit 1000
python3 scripts/check-file-naming.py                                            PASS
python3 scripts/check-command-docs.py                                           PASS 0 mismatches
python3 scripts/check-architecture.py                                           PASS 42 packages
```

未运行：前端 `npm test`/`npm run build`（本轮无前端/i18n 改动，沿用 r284 的 6840 / build OK 基线）；其他 crate 全量；`cargo test --workspace --locked`；web/wasm 构建；其它平台交叉编译；host 重建/截图；真实 GPU、物理显示器、OS 键鼠验收 NOT RUN。

## 4. 证据边界

本轮“通过”为 Linux 主开发宿主的 Rust 库/集成测试、10-crate clippy、fmt、门禁；不能推广为真实 GPU、真机、物理输入或其它平台验收。子智能体未运行任何测试或构建，lane 文档的 NOT RUN 记录保持（主控验证节已追加）。本轮无新增命令名（新命令 ID 计数保持 **36/100**；能力计数 292 → **293**：SWEEP 特征历史基体重建）；`.ymodel` minor **100 → 101**；无 schema 其它变更/i18n 变更（11123）。

边界：Sweep 历史 inputs 只有整实体 EntityId，按记录顺序还原 profile/path/可选引导；面/边子元素 profile 无法从 EntityId 还原，重建按共享解析的 `sweep.unsupported_entity` / `sweep.selection_changed` 明确拒绝（不近似重建）；命令子元素行为不变；`sweep_twist`（度）/`sweep_twist_law`（0 线性、1 每段等分、2 缓入缓出）仅 Sweep 行可带；新 Sweep 行（单段默认 0/0 亦写键）写 `.ymodel` minor 101；旧 Sweep 行缺键可打开但重建 `feature.sweep_settings_missing` 零写入；`FEATUREEDIT` Sweep 行 `feature.edit_unsupported: sweep has no editable distance or angle` 零写入；单段直路径无扭转无引导重建需 modeler，多段/采样/扭转/引导无需 modeler（下游 cut/shell 需 modeler，无 modeler `unsupported-runtime: solid-modeler`）；Sweep base values 为空不覆盖 row.value（单段 value=路径长度、多段=首尾弦长）；`FEATUREEDIT` 对 Loft/Sweep 均拒绝；`FORMAT_MINOR=101`，`FORMAT_MINOR_FEATURE_HISTORY_SWEEP_SETTINGS=101`，Loft=100，DrawingViewRotations=99；`app_sweep.rs` 261、`app_sweep_geom.rs` 328、`feature_history.rs` 608、`feature_history/tests.rs` 485、`feature_rebuild.rs` 593、`format_minor_plain.rs` 969、`feature_sweep_rebuild.rs` 912、`sweep_history_minor.rs` 221；本轮无截图。
