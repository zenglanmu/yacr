# 机械设计域 UI / 能力复刻第 185 轮验收（2026-12-27）

本轮 1 条 lane（`viewsourcefilter`，Rust 图纸修正：`DRAWVIEW` 模型来源排除图纸复制图层；worktree 隔离，完成后清理），主控合并、验收。

## 1. 合入提交

| 提交 | 内容 |
|---|---|
| （cherry-pick `aed24b146`） | **DRAWVIEW 模型来源排除图纸复制图层**（lane `viewsourcefilter`，5 文件）：`app_drawing_view.rs`（899 行）两处源扫描（单方向约 427 行、`draw_standard_views` 约 694 行）改为 `SpaceId::Model && is_model_source_layer(&candidate, entity.layer) && copyable(..)`，复用 `app_drawing_detail_curves::is_model_source_layer`（`VIEW_`/`SECTION_`/`DETAIL_`/`DETAILMARK_`/`CUTMARK_` 前缀、ASCII 大小写不敏感；未知图层普通层）；`VIEW_TOP`/`VIEW_<dir>`/STANDARD 共用过滤后 `source`；模块文档补说明；无 schema/minor/命令 ID/i18n/前端/插件/新诊断码；新 `src/tests/drawing/view_source_filter.rs` 555 行 5 项（SECTIONVIEW 后 DRAWVIEW 与无 SECTIONVIEW 对照逐行相等、无 SECTION_/CUTMARK_ 行；DETAILVIEW 后 DRAWVIEW 与对照逐行相等、无 DETAIL_/DETAILMARK_ 行；已有投影层仍 `drawing.view_exists` 零写入；用户层正常、大小写变体复制层排除；仅 body+SECTIONVIEW → `drawing.view_empty` 零写入）；`AGENTS.md` DRAWVIEW 句补排除复制图层；旧测试无需改。 |
| 本轮验证 | 本文件 + `docs/validation-mechanical-ui-r185-viewsourcefilter.md`；本轮无布局/命令 ID 变化，未新增截图探针。 |

## 2. 本轮用户可见变化

- 工程图“模型视图”（`DRAWVIEW FRONT|RIGHT|LEFT|BACK|BOTTOM|STANDARD`）只投影真正的顶层模型几何：之前
  执行过剖面视图或局部放大视图后，这些视图的副本（`SECTION_*`/`CUTMARK_*`/`DETAIL_*`/`DETAILMARK_*`
  图层）不会再被当作模型几何投影进新视图（不再出现重复的剖面线/剖切标记/局部边框/圆）；普通图层
  （`0`/`SKETCH`/`DATUM_*` 等）照常投影；文档里只有实体与剖面副本时，模型视图会如实按
  `drawing.view_empty` 拒绝（零写入）。

## 3. 主控验证（2026-12-27，Linux 主开发宿主）

```text
cargo check -p cad-app --all-targets --locked                     PASS
cargo test -p cad-app --lib view_source_filter --locked           PASS 5 passed
cargo test -p cad-app --lib view --locked                         PASS 526 passed
cargo test -p cad-app --lib detail --locked                       PASS 70 passed
cargo test -p cad-app --test drawing_projected_view --locked      PASS 8 passed
cargo test -p cad-app --lib --locked                              PASS 5165 passed / 0 failed / 3 ignored
cargo test -p cad-ui-core --lib --locked                          PASS 1578 passed / 0 failed / 1 ignored
cargo test -p cad-domain --lib --locked                           PASS 403 passed
cargo test -p cad-db --lib --locked                               PASS 608 passed
cargo test -p cad-constraint --lib --locked                       PASS 72 passed
cargo test -p cad-connector-acadrust --lib --locked               PASS 712 passed / 1 ignored
cargo test -p cad-host --lib --locked -- --test-threads=1         PASS 744 passed
cargo clippy -p cad-domain -p cad-db -p cad-store-zip -p cad-app -p cad-ui-core -p cad-host -p cad-constraint -p cad-connector-acadrust -p cad-kernel-solidcore -p cad-cli-tools --all-targets --locked -- -D warnings PASS
cargo fmt --all -- --check                                        PASS
python3 scripts/check-i18n.py                                     PASS 11024 keys, 2 catalogs
python3 scripts/check-file-size.py                                PASS 7406 files, limit 1000
python3 scripts/check-file-naming.py                              PASS
python3 scripts/check-command-docs.py                             PASS 0 mismatches
python3 scripts/check-architecture.py                             PASS 42 packages
```

未运行：前端 `npm test`/`npm run build`/`cargo build -p app-linux`（本轮无前端/i18n 变化）；`cargo test --workspace --locked` 全量；全量 clippy；web/wasm 构建；其它平台交叉编译；真实 GPU / 物理显示器 / OS 键鼠验收。

## 4. 证据边界

本轮“通过”为 Linux 主开发宿主的源码/合同/单元测试、10-crate clippy、fmt 与门禁；不能推广为真实 GPU、真机、物理输入或其它平台验收。子智能体未运行任何测试或构建，lane 文档的 NOT RUN 记录保持。本轮无新增命令名（新命令 ID 计数保持 **33/100**；能力计数保持 **193**，本轮为正确性修复）；`.ymodel` minor 保持 **97**。

边界：过滤仅按图层名前缀（ASCII 大小写不敏感；与 r176 DETAILVIEW 一致），用户把普通实体放在这些前缀图层也会被排除（已在文档记录）；`DRAWVIEW` 源仍只含可复制几何（LINE/POLYLINE/POINT/CIRCLE/ARC；Ellipse/Spline/Body3d 不复制，r175 边界）；`SECTIONVIEW`/`DETAILVIEW` 自身源扫描未改（本轮仅 DRAWVIEW）；`VIEW_*` 已有层仍按 `drawing.view_exists` 拒绝（既有行为）；无渲染/像素验证。`plugins/ai-agent` 本地提交（`7972997`/`b8de27e`/`948b5d3`/`1d2056c`/`fdbfe9b`/`fba61ff`/`084d1c7`/`b70ad82`）仍未推送，推送前必须先在 `yacr-ai-agent` 远端发布。
