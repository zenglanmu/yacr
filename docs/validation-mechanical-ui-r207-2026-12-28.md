# 机械设计域 UI / 能力复刻第 207 轮验收（2026-12-28）

本轮 1 条 lane（`modelitemscleanup`，Rust 图纸：`DRAWMODELITEMS` 排除图纸复制层并对越出图纸的曲线尺寸整项跳过；worktree 隔离，完成后清理），主控合并、验收。

## 1. 合入提交

| 提交 | 内容 |
|---|---|
| （cherry-pick `75ef61dd2`） | **DRAWMODELITEMS 收尾**（lane `modelitemscleanup`，5 文件）：`app_drawing_items_model.rs`（559 行）：源过滤加 `is_model_source_layer`（space/visible 后、frozen 前；match/saw_curve 前；小写前缀与用户前缀层同样排除），去重/cap/顺序不变；`generated_on_sheet` 覆盖 Line 端点、Text 插入点、Circle/Arc center±radius、Ellipse 保守包围盒，未知几何保守 false；曲线生成后越界整项跳过（不 push_rebased、不增 written）；全空结果走既有 `drawitem.nothing`（纯 LINE 文案 `no visible model line could be placed on the sheet` 保持；曲线 `no visible model geometry could be placed on the sheet`），零写入无 revision/undo；`AGENTS.md` DRAWMODELITEMS 句补两项；无 schema/minor/命令 ID/i18n/前端/插件/依赖/新诊断码；新 `model_items_filter.rs` 473 行 8 项（顶层 LINE + 6 复制前缀层 LINE（含小写 view_lower）→ 仅 20.00/4 实体，复制层仍在模型；仅 VIEW_TOP LINE + SECTION_1 CIRCLE → nothing 纯 LINE 文案零写入；顶层 LINE + VIEW_TOP CIRCLE → 纯 LINE 成功文案逐字相等；MY_NOTES 圆 → Ø10.00 2 实体；VIEW_CUSTOM 用户层圆排除；圆心 (100,205) r5 文本锚点 y=212.54 越界 → nothing 零写入；ARC/ELLIPSE 锚点 y=211 越界 → nothing 零写入；正常+越界圆 → 只写正常项 2 实体）；旧测试未改仍过。 |
| 本轮验证 | 本文件 + `docs/validation-mechanical-ui-r207-modelitemscleanup.md`；本轮无布局/命令 ID 变化，未新增截图探针。 |

## 2. 本轮用户可见变化

- 图纸“模型项目”（`DRAWMODELITEMS`）不再把图纸复制层上的投影副本（`VIEW_`/`SECTION_`/`DETAIL_`/
  `DETAILMARK_`/`CUTMARK_` 前缀层）当作模型源来重复标注，只标注顶层模型几何；圆/弧/椭圆的尺寸若
  引线或文本会落到图纸边界外会整项跳过（不写出半截尺寸），全部项越界时按“无可标注可见模型几何”
  拒绝且不改文档；正常尺寸与纯直线模型行为不变。

## 3. 主控验证（2026-12-28，Linux 主开发宿主）

```text
cargo check -p cad-app --all-targets --locked                      PASS
cargo test -p cad-app --lib model_items --locked                  PASS 21 passed
cargo test -p cad-app --lib model_items_filter --locked           PASS 8 passed
cargo test -p cad-app --lib sheet_view_region --locked            PASS 7 passed
cargo test -p cad-cli-tools --test drawing_model_items --locked   PASS 1 passed
cargo test -p cad-app --lib --locked                              PASS 5298 passed / 0 failed / 3 ignored
cargo test -p cad-ui-core --lib --locked                          PASS 1580 passed / 0 failed / 1 ignored
cargo test -p cad-domain --lib --locked                           PASS 403 passed
cargo test -p cad-db --lib --locked                               PASS 608 passed
cargo test -p cad-constraint --lib --locked                       PASS 72 passed
cargo test -p cad-connector-acadrust --lib --locked               PASS 712 passed / 1 ignored
cargo test -p cad-host --lib --locked -- --test-threads=1         PASS 744 passed
cargo clippy -p cad-domain -p cad-db -p cad-store-zip -p cad-app -p cad-ui-core -p cad-host -p cad-constraint -p cad-connector-acadrust -p cad-kernel-solidcore -p cad-cli-tools --all-targets --locked -- -D warnings PASS
cargo fmt --all -- --check                                        PASS
python3 scripts/check-i18n.py                                     PASS 11036 keys, 2 catalogs
python3 scripts/check-file-size.py                                PASS 7437 files, limit 1000
python3 scripts/check-file-naming.py                              PASS
python3 scripts/check-command-docs.py                             PASS 0 mismatches
python3 scripts/check-architecture.py                             PASS 42 packages
```

未运行：前端 `npm test`/`npm run build`/`cargo build -p app-linux`（本轮无前端/i18n 变化）；`cargo test --workspace --locked` 全量；全量 clippy；web/wasm 构建；其它平台交叉编译；真实 GPU / 物理显示器 / OS 键鼠验收。

## 4. 证据边界

本轮“通过”为 Linux 主开发宿主的 Rust 库/集成测试、10-crate clippy、fmt 与门禁；不能推广为真实 GPU、真机、物理输入或其它平台验收。子智能体未运行任何测试或构建，lane 文档的 NOT RUN 记录保持。本轮无新增命令名（新命令 ID 计数保持 **33/100**；能力计数 214 → **215**）；`.ymodel` minor 保持 **97**。

边界：越界跳过项已消耗 candidate 实体 id（零写入路径丢弃无影响；混合成功路径 id 有空洞、单调不回退，draw_order 仍连续）；Text 仅判插入点；Circle/Arc/Ellipse 用保守包围盒（当前 helper 只产 LINE/TEXT）；`MAKEDRAWING` 视图本就冻结复制前缀层，新过滤主要作用于未冻结复制层的视图/手工布局；用户层前缀命中按复制层处理（沿用 `is_view_copy_layer` 既有语义）；曲线 leader 仍为固定位置（不处理重叠）；`app_drawing_items_model.rs` 559 行、`model_items_filter.rs` 473 行；`command_payload.rs` 999 行、`command_id/extended.rs` 1000 行、`command_id/ids.rs` 999 行、`app_drawing_detail.rs` 995 行、`mechanical-hole.test.ts` 996 行；无渲染/像素验证。`plugins/ai-agent` 本地提交（`7972997`/`b8de27e`/`948b5d3`/`1d2056c`/`fdbfe9b`/`fba61ff`/`084d1c7`/`b70ad82`）仍未推送，推送前必须先在 `yacr-ai-agent` 远端发布。
