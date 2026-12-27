# 机械设计域 UI / 能力复刻第 222 轮验收（2026-12-28）

本轮 1 条 lane（`viewbodydiag`，Rust cad-app：`DRAWVIEW`/`DRAWVIEW STANDARD`/`DETAILVIEW` 对未投影的 `BodyExact::Unavailable` 体与 Unsupported/退化精确边追加明确诊断，保持不回退 display mesh/edges；worktree 隔离，完成后清理），主控合并、验收。

## 1. 合入提交

| 提交 | 内容 |
|---|---|
| （cherry-pick `d59f527ac`） | **视图跳过体/边诊断**（9 文件）：`app_drawing_view_body.rs`（421→505 行）：`SourceExpansionStats` + `expand_source_with_stats`/`view_source_entities_with_stats`；`app_drawing_view.rs`（895→901 行）DRAWVIEW/STANDARD 使用带统计源收集（STANDARD 三视图共享一次统计，告警每命令一次）；`app_drawing_detail_body.rs`（212→218 行）`add_model_sources` 返回 stats；`app_drawing_detail.rs`（995→998 行）追加诊断；`app_drawing_detail_curves.rs` 仅注释；新诊断 `drawing.view_body_unavailable` / `drawing.view_body_edges_skipped`（仅计数 >0，固定顺序，`{command}:` 前缀 `DRAWVIEW`/`DRAWVIEW STANDARD`/`DETAILVIEW`）；无 schema/minor/命令 ID/i18n/前端/插件/依赖；`AGENTS.md` DRAWVIEW/DETAILVIEW 句更新；新 `view_body_diagnostics.rs` 441 行 10 项；旧测试无需改（未断言诊断全等）。 |
| 本轮验证 | 本文件 + `docs/validation-mechanical-ui-r222-viewbodydiag.md`；本轮无布局/命令 ID 变化，未新增截图探针。 |

## 2. 本轮用户可见变化

- 工程图投影视图/标准三视图/局部视图在遇到“没有精确 B-rep 边的模型体”或“精确边被跳过（无支持曲线
  类型或放置后退化）”时，不再静默省略：诊断区会出现英文提示（体数/边数，`DRAWVIEW`/`DRAWVIEW STANDARD`/
  `DETAILVIEW` 前缀），并明确说明不回退显示网格几何；无跳过时诊断与以前完全一致；仅含不可用体时仍以
  `drawing.view_empty`/`drawing.detail_empty` 拒绝零写入。标准三视图每命令只提示一次（不按视图重复）。

## 3. 主控验证（2026-12-28，Linux 主开发宿主）

```text
cargo check -p cad-app --all-targets --locked                       PASS
cargo test -p cad-app --lib view_body --locked                      PASS 18 passed
cargo test -p cad-app --lib detail_body --locked                    PASS 9 passed
cargo test -p cad-app --lib drawing --locked                        PASS 2663 passed
cargo test -p cad-app --lib --locked                                PASS 5323 passed / 0 failed / 3 ignored
cargo test -p cad-ui-core --lib --locked                            PASS 1595 passed / 0 failed / 1 ignored
cargo clippy -p cad-domain -p cad-db -p cad-store-zip -p cad-app -p cad-ui-core -p cad-host -p cad-constraint -p cad-connector-acadrust -p cad-kernel-solidcore -p cad-cli-tools --all-targets --locked -- -D warnings PASS
cargo fmt --all -- --check                                          PASS
python3 scripts/check-i18n.py                                       PASS 11081 keys, 2 catalogs
python3 scripts/check-file-size.py                                  PASS 7464 files, limit 1000
python3 scripts/check-file-naming.py                                PASS
python3 scripts/check-command-docs.py                               PASS 0 mismatches
python3 scripts/check-architecture.py                               PASS 42 packages
```

未运行：Rust 其他 crate 全量（本轮无改动，沿用上一轮 403/608/72/712/744 基线）；`npm test`/`npm run build`（本轮无前端改动）；`cargo build -p app-linux`/宿主探针截图；`cargo test --workspace --locked` 全量；全量 clippy；web/wasm 构建；其它平台交叉编译；真实 GPU / 物理显示器 / OS 键鼠验收。

## 4. 证据边界

本轮“通过”为 Linux 主开发宿主的 Rust 库测试、10-crate clippy、fmt 与门禁；不能推广为真实 GPU、真机、物理输入或其它平台验收。子智能体未运行任何测试或构建，lane 文档的 NOT RUN 记录保持。本轮无新增命令名（新命令 ID 计数保持 **35/100**；能力计数 227 → **228**）；`.ymodel` minor 保持 **97**；无 schema 变更。

边界：诊断为每命令汇总计数（不列具体体/边）；DETAILVIEW 的 `skipped_edges` 只统计 `convert_edge == None`（边界外/被裁剪的已转换边不计）；`BodyExact` 只有 Exact/Unavailable（所有非 Exact 归入 unavailable，每体 +1）；非 `Body3d` 不可复制几何不统计；无跳过路径诊断/文案/顺序完全不变；错误路径不加诊断；全 cad-app 无不含等待列表的诊断全等断言（旧 Unavailable 成功用例现在多出告警但未断言列表）；`app_drawing_detail.rs` 998 行（仅余 2 行）、`app_drawing_view.rs` 901 行、`app_drawing_view_body.rs` 505 行、`view_body_diagnostics.rs` 441 行；`argument-commands.ts` 999 行；无渲染/像素验证。`plugins/ai-agent` 本地提交（`7972997`/`b8de27e`/`948b5d3`/`1d2056c`/`fdbfe9b`/`fba61ff`/`084d1c7`/`b70ad82`）仍未推送，推送前必须先在 `yacr-ai-agent` 远端发布。
