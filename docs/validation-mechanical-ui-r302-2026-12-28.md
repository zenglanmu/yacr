# 机械设计域 UI / 能力复刻第 302 轮验收（2026-12-28）

本轮 1 条后端+前端语法 lane：`hiddenaxonometric`（`DRAWVIEW ... HIDDEN` 扩展到 ISO/DIMETRIC/TRIMETRIC 三轴测方向：ViewAxes 支持任意正交帧；正交五方向与普通轴测路径保持；STANDARD + HIDDEN 仍拒绝；配对层选择/旋转/DASHED/预算/快照全部复用）；主控修复测试断言/导入/clippy 并完成全量验收。

## 1. 合入提交

| 提交 | 内容 |
|---|---|
| `24d593588`（cherry-pick） | **轴测 HIDDEN**（17 文件）：`app_make2d/geom.rs` **555**（ViewAxes direction/from_view_rotation/from_rows）；`app_make2d/tests.rs` **147**；`app_drawing_view_hlr.rs` 914→**932**（HIDDEN_DIRECTIONS 五正交+三轴测、hidden_axes）；新 host `hidden_axonometric.rs` **905**（10 项）；`hidden_view_selection_helpers.rs` **655**；`view_hidden.rs` **754**；`hidden_view_rotation.rs` **996**；ui-core 命令规范化测试；前端 `argument-bom.test.ts` **586**；`AGENTS.md`。 |
| 主控修复 | `parallel_pair` helper 增加沿共同方向投影重叠检查（CENTERLINE 需要重叠投影）；快照重开 viewport[0] 的 VIEW_ISO 冻结断言纠正；clippy 未使用变量；`cargo fmt --all`。 |
| 本轮验证 | 本文件 + lane 验证文档；Rust 定向/全量、10-crate clippy、fmt、前端测试/构建、门禁全部通过；无截图。 |

## 2. 本轮用户可见变化

- `DRAWVIEW ISO|DIMETRIC|TRIMETRIC ... HIDDEN` 现在可用：按该轴测方向的投影帧（`projection_rotation` 的 u/v/depth 行）生成可见线层 `VIEW_<dir>` + 隐藏线层 `VIEW_HIDDEN_<dir>`（DASHED 线型、配对覆盖、旋转、分带、4 侧上限、DRAWMODELITEMS/DRAWSMARTDIM/CENTERLINE 配对选择、快照/撤销全部与正交 HIDDEN 一致）；`STANDARD + HIDDEN` 仍明确拒绝；普通无 HIDDEN 的 ISO/DIMETRIC/TRIMETRIC 路径逐字不变。

## 3. 主控验证（2026-12-28，Linux 主开发宿主）

```text
cargo check -p cad-app --all-targets --locked                                   PASS
cargo test -p cad-app --lib hidden_axonometric --locked                        PASS 10 passed
cargo test -p cad-app --lib view_hidden --locked                                PASS 8 passed
cargo test -p cad-app --lib hidden_view_rotation --locked                       PASS 14 passed
cargo test -p cad-app --lib drawview --locked                                   PASS 85 passed
cargo test -p cad-app --lib make2d --locked                                     PASS 10 passed
cargo test -p cad-ui-core --lib command_normalization --locked                  PASS 17 passed
cargo test -p cad-app --lib --locked                                            PASS 5749 passed / 0 failed / 3 ignored
cargo test -p cad-ui-core --lib --locked                                        PASS 1667 passed / 0 failed / 1 ignored
cargo clippy -p cad-domain -p cad-db -p cad-store-zip -p cad-app -p cad-ui-core -p cad-host -p cad-constraint -p cad-connector-acadrust -p cad-kernel-solidcore -p cad-cli-tools --all-targets --locked -- -D warnings PASS
cargo fmt --all -- --check                                                      PASS
(cd apps/desktop-ui && npm test)                                                PASS 6853 passed / 0 failed（含 tsc）
(cd apps/desktop-ui && npm run build)                                           PASS
python3 scripts/check-i18n.py                                                   PASS 11127 keys, 2 catalogs
python3 scripts/check-file-size.py                                              PASS 7611 files, limit 1000
python3 scripts/check-file-naming.py                                            PASS
python3 scripts/check-command-docs.py                                           PASS 0 mismatches
python3 scripts/check-architecture.py                                           PASS 42 packages
```

未运行：其他 crate 全量；`cargo test --workspace --locked`；web/wasm 构建；其它平台交叉编译；host 重建/截图；真实 GPU、物理显示器、OS 键鼠验收 NOT RUN。

## 4. 证据边界

本轮“通过”为 Linux 主开发宿主的 Rust 库/集成测试、10-crate clippy、fmt、前端测试/构建、门禁；不能推广为真实 GPU、真机、物理输入或其它平台验收。子智能体未运行任何测试或构建，lane 文档的 NOT RUN 记录保持（主控验证节已追加）。本轮无新增命令名（新命令 ID 计数保持 **36/100**；能力计数 308 → **309**：轴测 DRAWVIEW HIDDEN）；`.ymodel` minor 保持 **101**；无 schema/i18n 变更（11127）。

边界：`ViewAxes` 新增 `direction`；`from_view_rotation` 对 ISO/DIMETRIC/TRIMETRIC 取 `projection_rotation` 的 `u=row0`、`v=row1`、`direction=row2`；轴测帧 `axis/viewer` 为占位，仅 HLR 使用，`coordinate`/`cut_depth`/`world_point` 仍只服务旧轴对齐 MAKE2D section 路径；`from_rows` 不校验正交/单位性；HLR 仍为显示三角化采样（MAX_SAMPLES=1024），轴测简单线/盒体精确到端点、复杂曲线受采样精度限制；支持方向 FRONT/RIGHT/LEFT/BACK/BOTTOM/ISO/DIMETRIC/TRIMETRIC，`STANDARD + HIDDEN` 仍 `drawing.view_hidden`；普通无 HIDDEN 轴测路径未改；预算/空/退化/配对选择/旋转记录/DASHED/快照随既有 HIDDEN 流程；`app_make2d/geom.rs` 555、`app_drawing_view_hlr.rs` 932、`hidden_axonometric.rs` 905、`hidden_view_rotation.rs` 996、`hidden_view_selection_helpers.rs` 655；本轮无截图。
