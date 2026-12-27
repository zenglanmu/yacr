# 机械设计域 UI / 能力复刻第 189 轮验收（2026-12-27）

本轮 1 条 lane（`detailsplinesource`，Rust 图纸：`DETAILVIEW` 模型源支持 SPLINE 样条；worktree 隔离，完成后清理），主控合并、修复并验收。

## 1. 合入提交

| 提交 | 内容 |
|---|---|
| `b0da4f9c1` | **DETAILVIEW 模型源支持 SPLINE**（lane `detailsplinesource`，12 文件）：`app_drawing_detail_curves.rs`（951 行）Spline 分支：`control_points.len()<2` 先跳；`NurbsCurve::new(degree as usize, cp, knots, weights)` Err 即跳；仅 XY（控制点/采样点非有限或 `|z|>1e-9` 跳过）；采样 `discretize(tol, &TessellationParams{tolerance:tol, max_segments:512, min_segments:8})`，`tol=max(bbox 3D 对角线×1e-4, 1e-9)`；closed 且首尾距离>1e-9 追加闭合段；精确=全部采样点 `boundary_contains_with_margin`（1e-6）→ exact clone；近似=相邻采样点 `clip_segment`（>1e-9）、≥1 段 `curves += 1`；`exact_entity` 支持 Spline→`AcDbSpline`（字段原样）；`app_drawing_detail.rs` 999 行只改文案（`detail_empty` 加 SPLINE、`detail_approx` 改 `CIRCLE/ARC/ELLIPSE/SPLINE`）；`app_drawing_sheet/sheet_w.rs` 558→563 `model_bounds` 加 SPLINE 控制点 XY 包围；无 schema/minor/命令 ID/i18n/前端/插件/新诊断码；新 `detail_spline_source.rs` 953 行 9 项（Circle 内开口精确/非共线精确/闭合精确/穿边界线段+approx=1/全在外 detail_empty 零写入/Rect+Ellipse+Poly 内精确与穿越近似/非 XY 与非法跳过/混合 exact CIRCLE/ELLIPSE/SPLINE+近似 ARC/SPLINE+POINT approx 只计近似+保存重开）；旧 approx/empty 文案断言同步；`AGENTS.md` DETAILVIEW 句补 SPLINE。 |
| （fmt 提交） | 主控修复：`cargo fmt --all`（`app_drawing_detail_curves.rs` 换行）。 |
| 本轮验证 | 本文件 + `docs/validation-mechanical-ui-r189-detailsplinesource.md`；本轮无布局/命令 ID 变化，未新增截图探针。 |

## 2. 本轮用户可见变化

- 局部放大视图（`DETAILVIEW`）现在也复制模型里的样条曲线（SPLINE，限于 XY 平面）：整条样条完全落在
  边界内时复制为精确 SPLINE（保留阶数/节点/控制点/权重/闭合标记）；穿过边界时按样条采样为线段近似
  裁剪并计入 `drawing.detail_approx` 诊断（文案含 SPLINE）；完全在外不复制；闭合样条按闭合段处理；
  非 XY 平面或非法的样条被跳过；仅含样条在内也可正常生成局部视图；保存/重开保持；仅含样条的模型
  也可创建工程图（模型包围盒纳入样条控制点）。

## 3. 主控验证（2026-12-27，Linux 主开发宿主）

```text
cargo check -p cad-app --all-targets --locked                     PASS
cargo test -p cad-app --lib detail_spline_source --locked         PASS 9 passed
cargo test -p cad-app --lib detail --locked                       PASS 88 passed
cargo test -p cad-app --test drawing_detail_view --locked         PASS 7 passed
cargo test -p cad-app --lib --locked                              PASS 5198 passed / 0 failed / 3 ignored
cargo test -p cad-ui-core --lib --locked                          PASS 1579 passed / 0 failed / 1 ignored
cargo test -p cad-domain --lib --locked                           PASS 403 passed
cargo test -p cad-db --lib --locked                               PASS 608 passed
cargo test -p cad-constraint --lib --locked                       PASS 72 passed
cargo test -p cad-connector-acadrust --lib --locked               PASS 712 passed / 1 ignored
cargo test -p cad-host --lib --locked -- --test-threads=1         PASS 744 passed
cargo clippy -p cad-domain -p cad-db -p cad-store-zip -p cad-app -p cad-ui-core -p cad-host -p cad-constraint -p cad-connector-acadrust -p cad-kernel-solidcore -p cad-cli-tools --all-targets --locked -- -D warnings PASS
cargo fmt --all -- --check                                        PASS
python3 scripts/check-i18n.py                                     PASS 11026 keys, 2 catalogs
python3 scripts/check-file-size.py                                PASS 7411 files, limit 1000
python3 scripts/check-file-naming.py                              PASS
python3 scripts/check-command-docs.py                             PASS 0 mismatches
python3 scripts/check-architecture.py                             PASS 42 packages
```

未运行：前端 `npm test`/`npm run build`/`cargo build -p app-linux`（本轮无前端/i18n 变化）；`cargo test --workspace --locked` 全量；全量 clippy；web/wasm 构建；其它平台交叉编译；真实 GPU / 物理显示器 / OS 键鼠验收。

## 4. 证据边界

本轮“通过”为 Linux 主开发宿主的源码/合同/单元测试、10-crate clippy、fmt 与门禁；不能推广为真实 GPU、真机、物理输入或其它平台验收。子智能体未运行任何测试或构建，lane 文档的 NOT RUN 记录保持。本轮无新增命令名（新命令 ID 计数保持 **33/100**；能力计数 196 → **197**）；`.ymodel` minor 保持 **97**。

边界：采样保守性——精确判定只看采样点，点间短凸起可能漏判（与 r174/r179/r187 同级）；真实 `closed` 样条若首尾不重合，近似环会加一条首尾连线（文档化）；`sheet_w.rs::model_bounds` 扩 SPLINE 后 DRAWVIEW 的 `model_bounds.is_none()` 守卫对仅 SPLINE 模型不再拒绝，但 DRAWVIEW 本身不投影 SPLINE（`copyable` 不含 Spline）会以 `drawing.view_empty` 拒绝（未新增专门测试，行为沿用现有空源判断）；`app_drawing_detail.rs` 999 行、`app_drawing_detail_curves.rs` 951 行（接近上限）；无渲染/像素验证。`plugins/ai-agent` 本地提交（`7972997`/`b8de27e`/`948b5d3`/`1d2056c`/`fdbfe9b`/`fba61ff`/`084d1c7`/`b70ad82`）仍未推送，推送前必须先在 `yacr-ai-agent` 远端发布。
