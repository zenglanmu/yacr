# 机械设计域 UI / 能力复刻第 200 轮验收（2026-12-27）

本轮 1 条 lane（`detailbodyedges`，Rust 图纸：`DETAILVIEW` 源展开实体体（Body3d）的精确 B-rep 边；worktree 隔离，完成后清理），主控合并、修复并验收。

## 1. 合入提交

| 提交 | 内容 |
|---|---|
| （cherry-pick `482f8d92b`） | **DETAILVIEW 展开实体体精确 B-rep 边**（lane `detailbodyedges`，6 文件）：`app_drawing_detail_curves.rs`（992 行）新增 `add_model_sources`（过滤 model/源层→`expand_source`→`copies.add`）与 `body_edge_geometry`（体 Circle ±Z 保留；体 Arc +Z 原样、−Z 换到 +Z 帧 `normal=(0,0,1), start'=π−start, sweep'=−sweep`；非 ±Z 跳过；LINE XY 投影）；`Copies::add_segment` 首部退化守卫（≤1e-9 零长度跳过——原 `clip_to_disc`/`clip_to_rect` 对 `a==b` 在界内返回 `(0,1)` 会写出零长度 LINE 致 `validate_geometry` 拒绝整条 DETAILVIEW；旧 2D 源不变）；`app_drawing_detail.rs` 999→**995 行**（原 10 行源循环换 1 行 helper 调用）；非 Body3d 源原样克隆；`detail_empty`/`detail_approx` 文案未改；无 schema/minor/命令 ID/i18n/前端/插件/新诊断码；`AGENTS.md` DETAILVIEW 句补 Body3d 精确 B-rep 去重边（展开/±Z/−Z 换帧/非 XY 跳过/LINE XY/竖直零长）；未改 r199 helper；新 `detail_body_edges.rs` 647 行 9 项（盒体 RECT：8 水平体边（z=0/20 各两份）+4 边界=12 LINE、无 approx、objects=18、message `detail view (13 rows)`、revision+1、一步 Undo 去 DETAIL_ 层；仅精确体模型 DETAILVIEW CIRCLE 成功（旧 detail_empty）8 LINE+边界 CIRCLE、objects=12、`(10 rows)`；圆柱顶 +Z/底 −Z 圆+竖直 seam：2 精确 CIRCLE（原 normal 保留）+边界 CIRCLE、无 LINE/approx、objects=6；非 XY 体（normal (0,1,0) 圆 + (1,0,0) 弧）→ detail_empty 零写入、viewports 仍 1；穿边界 XY 体圆→64 弦裁剪 LINE+detail_approx 文案逐字 `copied 1 CIRCLE/ARC/ELLIPSE/SPLINE curve(s)...`、无精确 CIRCLE；Unavailable 体（带 display.edges）与全 Unsupported → detail_empty 零写入（无 display 回退）；体+普通 LINE/CIRCLE 混合 diagnostics `[detail_created, detail_approx]`、前两条 LINE 顺序体线/普通线、approx 只计 1 个穿边界体圆、objects=lines+6；保存/重开圆柱 2 精确圆+边界圆持久化；−Z 法向体弧→精确 AcDbArc normal (0,0,1)/start π/sweep −π/2/端点 (15,15)→(20,20)）；旧测试未改（旧夹具 2D 源或 Unavailable 体）。 |
| （fix 提交） | 主控修复：`cargo fmt --all`（`app_drawing_detail_curves.rs` 条件换行等）。 |
| 本轮验证 | 本文件 + `docs/validation-mechanical-ui-r200-detailbodyedges.md`；本轮无布局/命令 ID 变化，未新增截图探针。 |

## 2. 本轮用户可见变化

- 局部放大视图（`DETAILVIEW`）现在也能显示**实体体**的精确外形边：从体 B-rep 提取去重边（与模型
  视图同一展开：直线/圆/圆弧，含 placement 世界变换），再按现有边界裁剪/精确复制/采样近似规则
  写入 `DETAIL_*` 图层；仅含实体体的模型也可生成局部视图（以前 `detail_empty`）；XY 平面圆完整
  在边界内保留精确圆，穿边界按 64 弦近似并计 `drawing.detail_approx`；竖直边等 XY 退化为零长的
  边不写（不再整命令失败）；非 XY 平面圆/弧跳过；无精确 B-rep 的体（仅显示网格）与 Unsupported
  边不复制（保持 `drawing.detail_empty` 拒绝）；保存/重开保持。

## 3. 主控验证（2026-12-27，Linux 主开发宿主）

```text
cargo check -p cad-app --all-targets --locked                      PASS
cargo test -p cad-app --lib detail_body_edges --locked            PASS 9 passed
cargo test -p cad-app --lib detail --locked                       PASS 97 passed
cargo test -p cad-app --test drawing_detail_view --locked         PASS 7 passed
cargo test -p cad-app --lib --locked                              PASS 5254 passed / 0 failed / 3 ignored
cargo test -p cad-ui-core --lib --locked                          PASS 1579 passed / 0 failed / 1 ignored
cargo test -p cad-domain --lib --locked                           PASS 403 passed
cargo test -p cad-db --lib --locked                               PASS 608 passed
cargo test -p cad-constraint --lib --locked                       PASS 72 passed
cargo test -p cad-connector-acadrust --lib --locked               PASS 712 passed / 1 ignored
cargo test -p cad-host --lib --locked -- --test-threads=1         PASS 744 passed
cargo clippy -p cad-domain -p cad-db -p cad-store-zip -p cad-app -p cad-ui-core -p cad-host -p cad-constraint -p cad-connector-acadrust -p cad-kernel-solidcore -p cad-cli-tools --all-targets --locked -- -D warnings PASS
cargo fmt --all -- --check                                        PASS
python3 scripts/check-i18n.py                                     PASS 11036 keys, 2 catalogs
python3 scripts/check-file-size.py                                PASS 7427 files, limit 1000
python3 scripts/check-file-naming.py                              PASS
python3 scripts/check-command-docs.py                             PASS 0 mismatches
python3 scripts/check-architecture.py                             PASS 42 packages
```

未运行：前端 `npm test`/`npm run build`/`cargo build -p app-linux`（本轮无前端/i18n 变化）；`cargo test --workspace --locked` 全量；全量 clippy；web/wasm 构建；其它平台交叉编译；真实 GPU / 物理显示器 / OS 键鼠验收。

## 4. 证据边界

本轮“通过”为 Linux 主开发宿主的 Rust 库/集成测试、10-crate clippy、fmt 与门禁；不能推广为真实 GPU、真机、物理输入或其它平台验收。子智能体未运行任何测试或构建，lane 文档的 NOT RUN 记录保持。本轮无新增命令名（新命令 ID 计数保持 **33/100**；能力计数 207 → **208**）；`.ymodel` minor 保持 **97**。

边界：体边**非 XY 平面 Circle/Arc 直接跳过**（不投影成椭圆/线段，可能少侧向圆弧，但不会出错曲线；仅 LINE 做 XY 投影）；−Z 弧换帧后精确副本的 `normal/start/sweep` 字段被规范化（XY 点集不变）；`add_segment` 退化阈值 1e-9 会过滤 ≤1e-9 极短有效 2D 线段（与既有裁剪阈值同量级）；XY 重叠的不同 B-rep 边仍各写一份（盒体 8 条中成对重叠，与 r199 一致）；体边约数/精确/近似沿用 DETAILVIEW 既有规则（Circle/Arc 边界采样保守、大 SCALE 溢出未渲染验证等）；`DETAILVIEW` 仍无隐藏线消除/关联更新；模型视图/局部视图的 B-rep 边源为**精确** B-rep（Unavailable 不回退 display edges）；`app_drawing_detail.rs` 995 行、`app_drawing_detail_curves.rs` 992 行（接近上限）；测试均为手工 B-rep 夹具；无渲染/像素验证。`plugins/ai-agent` 本地提交（`7972997`/`b8de27e`/`948b5d3`/`1d2056c`/`fdbfe9b`/`fba61ff`/`084d1c7`/`b70ad82`）仍未推送，推送前必须先在 `yacr-ai-agent` 远端发布。
