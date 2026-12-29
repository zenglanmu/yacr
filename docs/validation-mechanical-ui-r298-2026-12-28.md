# 机械设计域 UI / 能力复刻第 298 轮验收（2026-12-28）

本轮 1 条后端+语法 lane：`viewhlr`（`DRAWVIEW <正交方向> ... HIDDEN` 复用 MAKE2D 隐藏线消除生成可见线层 + 隐藏线层视图；仅五个正交方向、无 ROTATE、静态、有界预算；旧 DRAWVIEW 逐字不变）；主控修复测试阴影/ clippy 并完成全量验收。

## 1. 合入提交

| 提交 | 内容 |
|---|---|
| `0a2e0f07f`（cherry-pick） | **DRAWVIEW HIDDEN**（45 文件）：新 `app_drawing_view_hlr.rs` **855**（HLR 数据流/层/覆盖/预算/诊断）；`app_make2d/geom.rs` 增 `collect_filtered`（`collect` 不变）；`app_drawing_view_more.rs` 支持可见+隐藏配对层；`DrawingViewInput.hidden`（旧 32 处补 false）；ui-core `drawview_argument` + 前端 `argument-bom-grammar.ts` 接受 HIDDEN；新 host `view_hidden.rs` **583**（8 项）；`AGENTS.md`。 |
| 主控修复 | `view_hidden.rs` 测试局部变量 `sheet` 遮蔽 `sheet()` 函数（改 `layout`）；clippy `&entity.geometry`→`entity.geometry`；`cargo fmt --all` 4 文件（无行为改动）。 |
| 本轮验证 | 本文件 + lane 验证文档；Rust 定向/全量、10-crate clippy、fmt、前端测试/构建、门禁全部通过；无截图。 |

## 2. 本轮用户可见变化

- 工程图命令行现在可对 FRONT/RIGHT/LEFT/BACK/BOTTOM 投影视图使用 `DRAWVIEW <dir> ... HIDDEN`：内部以 MAKE2D 隐藏线消除将可见线写到 `VIEW_<dir>`、隐藏线写到 `VIEW_HIDDEN_<dir>`（新 viewport 同时显示两层、其它视图不显示隐藏层），并沿用现有分带布局、缩放和 4 侧视图上限；静态、无关联更新；不支持 ROTATE，STANDARD/ISO/DIMETRIC/TRIMETRIC 不支持 HIDDEN；大输入按具名预算拒绝零写入。
- 旧 `DRAWVIEW`（无 HIDDEN）的精确投影、层、视口覆盖、诊断、ROTATE、STANDARD/ISO/DIMETRIC/TRIMETRIC 路径逐字不变。

## 3. 主控验证（2026-12-28，Linux 主开发宿主）

```text
cargo check -p cad-app --all-targets --locked                                   PASS
cargo test -p cad-app --lib view_hidden --locked                                PASS 8 passed
cargo test -p cad-app --lib drawview --locked                                   PASS 83 passed
cargo test -p cad-app --lib make2d --locked                                     PASS 9 passed
cargo test -p cad-ui-core --lib drawview --locked                               PASS 4 passed
cargo test -p cad-app --lib --locked                                            PASS 5709 passed / 0 failed / 3 ignored
cargo test -p cad-ui-core --lib --locked                                        PASS 1667 passed / 0 failed / 1 ignored
cargo clippy -p cad-domain -p cad-db -p cad-store-zip -p cad-app -p cad-ui-core -p cad-host -p cad-constraint -p cad-connector-acadrust -p cad-kernel-solidcore -p cad-cli-tools --all-targets --locked -- -D warnings PASS
cargo fmt --all -- --check                                                      PASS
(cd apps/desktop-ui && npm test)                                                PASS 6853 passed / 0 failed（含 tsc）
(cd apps/desktop-ui && npm run build)                                           PASS
python3 scripts/check-i18n.py                                                   PASS 11127 keys, 2 catalogs
python3 scripts/check-file-size.py                                              PASS 7602 files, limit 1000
python3 scripts/check-file-naming.py                                            PASS
python3 scripts/check-command-docs.py                                           PASS 0 mismatches
python3 scripts/check-architecture.py                                           PASS 42 packages
```

未运行：其他 crate 全量；`cargo test --workspace --locked`；web/wasm 构建；其它平台交叉编译；host 重建/截图；真实 GPU、物理显示器、OS 键鼠验收 NOT RUN。

## 4. 证据边界

本轮“通过”为 Linux 主开发宿主的 Rust 库/集成测试、10-crate clippy、fmt、前端测试/构建、门禁；不能推广为真实 GPU、真机、物理输入或其它平台验收。子智能体未运行任何测试或构建，lane 文档的 NOT RUN 记录保持（主控验证节已追加）。本轮无新增命令名（新命令 ID 计数保持 **36/100**；能力计数 304 → **305**：DRAWVIEW HIDDEN 正交隐藏线视图）；`.ymodel` minor 保持 **101**；无 schema 变更；i18n 保持 11127。

边界：HIDDEN 仅 `FRONT|RIGHT|LEFT|BACK|BOTTOM`（无 TOP 独立方向；STANDARD/ISO/DIMETRIC/TRIMETRIC + HIDDEN 与 HIDDEN + ROTATE（含 0）按 `drawing.view_hidden` 拒绝零写入）；HLR 是显示三角化采样（MAKE2D 精度、MAX_SAMPLES=1024），可见/隐藏 runs 为模型空间 LINE z=0、可见层 draw_order 1000+i、隐藏层 900+i、端点规范化排序；首个 HIDDEN 的 `VIEW_TOP` 仍走旧精确路径、body 诊断照旧；HIDDEN viewport 让两层未冻结、其它 viewport 冻结隐藏层；`layer_overrides` 旧单层 helper 支持配对两层，旧的“唯一未冻结复制层”选择路径（DRAWMODELITEMS/CENTERMARK/CENTERLINE 副本/DRAWSMARTDIM 等）遇 HIDDEN 两层按旧规则不可映射（本 lane 未扩展）；同步预算 2000 边/4000 三角/1e6 对/5000 段，超限 `drawing.view_hlr_budget` 零写入不截断，无进度通道；空投影 `drawing.view_empty`；成功 `drawing.view_hidden_created`；隐藏层线型仅在图纸已有 `DASHED` 线型行时引用，否则默认 Continuous（不伪造线型行）；无关联更新；不写旋转记录；`collect` 本体不变，`collect_filtered` 只过滤顶层模型源；旧 32 处 `DrawingViewInput` literal 仅补 `hidden:false`；`app_drawing_view_hlr.rs` 855、`view_hidden.rs` 583；本轮无截图。
