# 机械设计域 UI / 能力复刻第 183 轮验收（2026-12-27）

本轮 1 条 lane（`shellboundcss`，Rust 校验一致性 + 前端 CSS：`FEATUREEDIT` Shell 壁厚 ≤1e6 上界、DetailPanel 椭圆 fieldset 样式；worktree 隔离，完成后清理），主控合并、验收。

## 1. 合入提交

| 提交 | 内容 |
|---|---|
| `99f5849ea` | **Shell 编辑上界 + 椭圆 fieldset CSS**（lane `shellboundcss`，6 文件）：`app_extrude/body_display_bounds.rs` 新增 `validate_shell_edit_value`（有限、>0、≤ `MAX_EXTRUDE_DISTANCE`=1e6；错误码 `feature.edit_value`，文案 `the shell wall must be finite, positive and at most 1000000, got {value}`；校验在读取 drawing/内核调用/事务/写入之前）；`feature_edit.rs` 文档/注释同步；`extrude_cut_rebuild.rs` 新增 `editing_a_shell_row_validates_the_wall_before_the_kernel`（0/−1/NaN/+∞/1_000_000.1 → `feature.edit_value` 且 fake 模型器零调用、状态不变；1_000_000.0 通过校验后因 fake 盒体容不下以 `shell.wall_too_large` 拒绝且非 `feature.edit_value`）；`style.css` 新增 `:root[data-domain="mechanical"] .drawing-detail__ellipse` 与 `> legend` 规则（与 rect/poly 一致）；`detail-ellipse-panel.test.ts` 加 CSS 源扫描断言；无 i18n/schema/minor/命令 ID/插件/依赖/新诊断码。 |
| 本轮验证 | 本文件 + `docs/validation-mechanical-ui-r183-shellboundcss.md`；本轮无布局/命令 ID 变化，未新增截图探针；`npm test`/`npm run build` 通过。 |

## 2. 本轮用户可见变化

- 特征编辑修改抽壳特征壁厚时与新建/编辑拉伸切除一致：壁厚必须为有限正数且不超过 1,000,000；非法值
  在校验阶段拒绝（`feature.edit_value`，不改模型/历史/撤销、不调用内核）。
- 局部放大视图面板的“椭圆局部视图”一组现在与矩形/多边形组一致的边框、间距、标题样式（纯视觉）。

## 3. 主控验证（2026-12-27，Linux 主开发宿主）

```text
cargo check -p cad-app --all-targets --locked                    PASS
cargo test -p cad-app --test extrude_cut_rebuild --locked        PASS 8 passed
cargo test -p cad-app --lib feature --locked                     PASS 36 passed
cargo test -p cad-app --lib --locked                             PASS 5155 passed / 0 failed / 3 ignored
cargo test -p cad-ui-core --lib --locked                         PASS 1576 passed / 0 failed / 1 ignored
cargo test -p cad-domain --lib --locked                          PASS 403 passed
cargo test -p cad-db --lib --locked                              PASS 608 passed
cargo test -p cad-constraint --lib --locked                      PASS 72 passed
cargo test -p cad-connector-acadrust --lib --locked              PASS 712 passed / 1 ignored
cargo test -p cad-host --lib --locked -- --test-threads=1        PASS 744 passed
cargo clippy -p cad-domain -p cad-db -p cad-store-zip -p cad-app -p cad-ui-core -p cad-host -p cad-constraint -p cad-connector-acadrust -p cad-kernel-solidcore -p cad-cli-tools --all-targets --locked -- -D warnings PASS
cargo fmt --all -- --check                                       PASS
(cd apps/desktop-ui && npm test)                                 PASS 6605 passed / 0 failed（含 tsc）
(cd apps/desktop-ui && npm run build)                            PASS（vite 构建成功）
python3 scripts/check-i18n.py                                    PASS 11024 keys, 2 catalogs
python3 scripts/check-file-size.py                               PASS 7404 files, limit 1000
python3 scripts/check-file-naming.py                             PASS
python3 scripts/check-command-docs.py                            PASS 0 mismatches
python3 scripts/check-architecture.py                            PASS 42 packages
```

未运行：`cargo build -p app-linux`/宿主探针截图（前端已构建，未重建宿主、未做真实界面探针，UI 像素/面板观感 NOT VERIFIED）；`cargo test --workspace --locked` 全量；全量 clippy；web/wasm 构建；其它平台交叉编译；真实 GPU / 物理显示器 / OS 键鼠验收；真实内核 1e6 壁厚抽壳请求。

## 4. 证据边界

本轮“通过”为 Linux 主开发宿主的前端测试（含 tsc）、桌面 UI 构建、Rust 10-crate clippy/fmt、库测试与门禁；不能推广为真实 GPU、真机、物理输入或其它平台验收。子智能体未运行任何测试或构建，lane 文档的 NOT RUN 记录保持。本轮无新增命令名（新命令 ID 计数保持 **33/100**；能力计数保持 **192**，本轮为一致性修复+样式）；`.ymodel` minor 保持 **97**。

边界：1e6 边界仅证明校验接受并进入重建（fake 随后 `shell.wall_too_large`，未覆盖真实内核 1e6 壁厚）；`feature_rebuild.rs`/`rebuild_shell_brep` 仍仅有限正校验（重建阶段另有既有拒绝）；CSS 未做浏览器/截图视觉验证；无 i18n 变化。`plugins/ai-agent` 本地提交（`7972997`/`b8de27e`/`948b5d3`/`1d2056c`/`fdbfe9b`/`fba61ff`/`084d1c7`/`b70ad82`）仍未推送，推送前必须先在 `yacr-ai-agent` 远端发布。
