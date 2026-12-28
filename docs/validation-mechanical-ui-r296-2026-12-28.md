# 机械设计域 UI / 能力复刻第 296 轮验收（2026-12-28）

本轮 1 条后端+语法 lane：`featureeditloftsweep`（`FEATUREEDIT` 支持 Loft CLOSED/OPEN 与 Sweep TWIST/LAW 定义编辑并沿特征历史重建链重放；旧数值 FEATUREEDIT 与旧 Loft/Sweep 数值拒绝逐字不变）；主控编译/测试/前端/门禁验收。

## 1. 合入提交

| 提交 | 内容 |
|---|---|
| `c8be50786`（cherry-pick） | **FEATUREEDIT Loft/Sweep**（26 文件）：新 `feature_edit.rs` **70**（payload+mode）；`lib.rs` 625 导出；`app_extrude/body_display_bounds.rs` **358**（编辑分支/诊断）；`feature_rebuild.rs` 592（doc）；`drawtitle_argument.rs` **909**（解析）；ui-core 测试 256；前端 `argument-bom-grammar.ts` **677**、`argument-bom.test.ts` **576**；新 host `feature_edit_loft_sweep.rs` **966**（6 项）；`tests/drawing/mod.rs` 786；`AGENTS.md`；旧测试仅补 `mode: None`。 |
| 本轮验证 | 本文件 + lane 验证文档；Rust 定向/全量、10-crate clippy、fmt、前端测试/构建、门禁全部通过；无截图。 |

## 2. 本轮用户可见变化

- 特征历史编辑现在覆盖 Loft 与 Sweep 基体：`FEATUREEDIT <order> LOFT CLOSED|OPEN` 切换开/闭放样并重建下游；`FEATUREEDIT <order> SWEEP TWIST <deg> LAW <0|1|2>` 改扫掠扭转角/规律并重建下游。旧缺 `loft_closed`/`sweep_twist`/`sweep_twist_law` 的旧档行可通过编辑补全后重建；旧数值编辑（Extrude/Revolve）与旧 Loft/Sweep 数值编辑拒绝保持原样。

## 3. 主控验证（2026-12-28，Linux 主开发宿主）

```text
cargo check -p cad-app --all-targets --locked                                   PASS
cargo test -p cad-app --lib feature_edit_loft_sweep --locked                    PASS 6 passed
cargo test -p cad-app --lib feature_edit --locked                               PASS 15 passed
cargo test -p cad-app --lib feature_loft --locked                               PASS 9 passed
cargo test -p cad-app --lib feature_sweep --locked                              PASS 12 passed
cargo test -p cad-ui-core --lib feature --locked                                PASS 6 passed
cargo test -p cad-app --lib --locked                                            PASS 5693 passed / 0 failed / 3 ignored
cargo test -p cad-ui-core --lib --locked                                        PASS 1662 passed / 0 failed / 1 ignored
cargo clippy -p cad-domain -p cad-db -p cad-store-zip -p cad-app -p cad-ui-core -p cad-host -p cad-constraint -p cad-connector-acadrust -p cad-kernel-solidcore -p cad-cli-tools --all-targets --locked -- -D warnings PASS
cargo fmt --all -- --check                                                      PASS
(cd apps/desktop-ui && npm test)                                                PASS 6853 passed / 0 failed（含 tsc）
(cd apps/desktop-ui && npm run build)                                           PASS
python3 scripts/check-i18n.py                                                   PASS 11127 keys, 2 catalogs
python3 scripts/check-file-size.py                                              PASS 7599 files, limit 1000
python3 scripts/check-file-naming.py                                            PASS
python3 scripts/check-command-docs.py                                           PASS 0 mismatches
python3 scripts/check-architecture.py                                           PASS 42 packages
```

未运行：其他 crate 全量；`cargo test --workspace --locked`；web/wasm 构建；其它平台交叉编译；host 重建/截图；真实 GPU、物理显示器、OS 键鼠验收 NOT RUN。

## 4. 证据边界

本轮“通过”为 Linux 主开发宿主的 Rust 库/集成测试、10-crate clippy、fmt、前端测试/构建、门禁；不能推广为真实 GPU、真机、物理输入或其它平台验收。子智能体未运行任何测试或构建，lane 文档的 NOT RUN 记录保持（主控验证节已追加）。本轮无新增命令名（新命令 ID 计数保持 **36/100**；能力计数 302 → **303**：FEATUREEDIT Loft/Sweep 定义编辑）；`.ymodel` minor 保持 **101**；无 schema 变更；i18n 保持 11127。

边界：`FEATUREEDIT` Loft 仅 `CLOSED|OPEN`、Sweep 仅 `TWIST <deg> LAW <0|1|2>`（TWIST+LAW 必须同时给；无 LINEAR/EQUAL/EASE 别名；|twist|≤3600、law 0/1/2）；只允许 target 的对应基体行；不匹配行/非基体行 `feature.edit_unsupported` 零写入；解析非法 `feature.edit_invalid`；旧数值路径及旧 Loft/Sweep 数值拒绝逐字不变；成功复用 `feature.edited`，旧消息逐字、新模式消息 `rebuilt loft order N as CLOSED|OPEN ...` / `rebuilt sweep order N with twist X and law L ...`；重建全链但同旧 FEATUREEDIT 一样不重写 suppress/rollback marker；Undo 仅恢复几何，session 行字段不走 undo 通道；编辑后 `loft_closed`/`sweep_twist`/`sweep_twist_law` 随 to_json/from_json/live_rows 保存重开，`.ymodel` minor 保持 101；`FeatureEditMode` 新模式时忽略 payload `value`（解析器填 0.0）；`FeatureEditInput` 为公开 struct，仓外字面量需补 `mode: None`；`feature_edit.rs` 70、`body_display_bounds.rs` 358、`feature_rebuild.rs` 592、`drawtitle_argument.rs` 909、`argument-bom-grammar.ts` 677、`feature_edit_loft_sweep.rs` 966；本轮无截图。
