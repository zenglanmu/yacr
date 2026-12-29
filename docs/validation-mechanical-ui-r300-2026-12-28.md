# 机械设计域 UI / 能力复刻第 300 轮验收（2026-12-28）

本轮 1 条后端 lane：`hiddenfollowups`（r298/r299 `DRAWVIEW HIDDEN` 两项收尾：隐藏线层确保/复用 DASHED 线型行并在同事务创建；DRAWMODELITEMS 选中同一 HIDDEN 配对两层的多实体多选使用配对 viewport；旧跨视图回退与单层行为不变）；主控修复测试导入并完成全量验收。

## 1. 合入提交

| 提交 | 内容 |
|---|---|
| `a5b66cc71`（cherry-pick） | **HIDDEN 收尾**（8 文件）：`app_drawing_view_hlr.rs` 855→**897**（DASHED 查找/创建/同事务 undo）；`app_drawing_items_model.rs` 857→**868**（selected_view_viewport 配对多选）；`view_hidden.rs` 583→**722**（旧 Continuous 断言按新事实更新+新断言）；新 `hidden_view_linetype.rs` **298**（4 项）、`hidden_view_pair_model_items.rs` **259**（2 项）；`tests/drawing/mod.rs` 805；`AGENTS.md`；lane 验证文档。 |
| 主控修复 | `hidden_view_pair_model_items.rs` glob 导入歧义（显式导入 `revision`/`viewport_transform`）；`cargo fmt --all`。 |
| 本轮验证 | 本文件 + lane 验证文档；Rust 定向/全量、10-crate clippy、fmt、门禁全部通过；无前端/i18n 改动；无截图。 |

## 2. 本轮用户可见变化

- `DRAWVIEW ... HIDDEN` 生成的隐藏线层现在总是指向图纸内 `DASHED` 线型：已有 `DASHED`（大小写不敏感）行原样复用，不覆盖其 pattern；没有时在同一事务创建确定性 `DASHED`（dash 0.5 / gap 0.25，cycle 0.75），撤销/重做/保存重开一并保留，普通 DRAWVIEW 不创建。
- `DRAWMODELITEMS` 选中同一 HIDDEN 视图的可见层 `VIEW_<dir>` 与隐藏层 `VIEW_HIDDEN_<dir>` 的多个几何副本时，按配对 viewport 投影/裁剪生成模型项目尺寸；跨配对/普通视图/模型混合仍保持旧的第一受支持视图回退行为。

## 3. 主控验证（2026-12-28，Linux 主开发宿主）

```text
cargo check -p cad-app --all-targets --locked                                   PASS
cargo test -p cad-app --lib hidden_view_linetype --locked                       PASS 4 passed
cargo test -p cad-app --lib hidden_view_pair_model_items --locked               PASS 2 passed
cargo test -p cad-app --lib view_hidden --locked                                PASS 8 passed
cargo test -p cad-app --lib hidden_view_selection --locked                      PASS 9 passed
cargo test -p cad-app --lib model_items --locked                                PASS 66 passed
cargo test -p cad-app --lib drawview --locked                                   PASS 84 passed
cargo test -p cad-app --lib --locked                                            PASS 5724 passed / 0 failed / 3 ignored
cargo test -p cad-ui-core --lib --locked                                        PASS 1667 passed / 0 failed / 1 ignored
cargo clippy -p cad-domain -p cad-db -p cad-store-zip -p cad-app -p cad-ui-core -p cad-host -p cad-constraint -p cad-connector-acadrust -p cad-kernel-solidcore -p cad-cli-tools --all-targets --locked -- -D warnings PASS
cargo fmt --all -- --check                                                      PASS
python3 scripts/check-i18n.py                                                   PASS 11127 keys, 2 catalogs
python3 scripts/check-file-size.py                                              PASS 7607 files, limit 1000
python3 scripts/check-file-naming.py                                            PASS
python3 scripts/check-command-docs.py                                           PASS 0 mismatches
python3 scripts/check-architecture.py                                           PASS 42 packages
```

未运行：前端 `npm test`/`npm run build`（本轮无前端/i18n 改动，沿用 r298 的 6853 / build OK 基线）；其他 crate 全量；`cargo test --workspace --locked`；web/wasm 构建；其它平台交叉编译；host 重建/截图；真实 GPU、物理显示器、OS 键鼠验收 NOT RUN。

## 4. 证据边界

本轮“通过”为 Linux 主开发宿主的 Rust 库/集成测试、10-crate clippy、fmt、门禁；不能推广为真实 GPU、真机、物理输入或其它平台验收。子智能体未运行任何测试或构建，lane 文档的 NOT RUN 记录保持（主控验证节已追加）。本轮无新增命令名（新命令 ID 计数保持 **36/100**；能力计数 306 → **307**：HIDDEN DASHED 线型 + 配对多选）；`.ymodel` minor 保持 **101**；无 schema/i18n 变更（11127）。

边界：DASHED 行查找按 `name.eq_ignore_ascii_case("DASHED")`，命中复用实际名称/不覆盖 pattern/cycle/complex；未命中创建 `LineType { name:"DASHED", pattern: from_elements([0.5,-0.25])（cycle 0.75, complex:false） }`，与图层/实体/layout 同一次 apply/同事务/revision+1/同一步 undo；失败在 candidate clone 上阻止发布（零写入，不回退 Continuous）；多个 HIDDEN 视图只建一次，后续 undo 不删更早行；保存重开随既有线型表；普通 DRAWVIEW 不创建/引用；若图纸原无 DASHED 行但已有实体 render attribute 显式引用 `DASHED`（dangling explicit name），undo 删除新行会被 `linetype.in_use` 拒绝（正常命令路径不产生该状态，本轮未处理）；`DRAWMODELITEMS` 选中层集合去重后每层必须解析为同一 `CopyLayers`（单层或同一 HIDDEN 配对），否则旧 first_supported_view 回退；旋转 lookup 用 `CopyLayers.visible`；跨配对/配对+plain/两 plain/配对+模型/SECTION/DETAIL 混合/命名不匹配保持旧回退；旧测试同步仅 `view_hidden.rs` 的 Continuous 断言改新 DASHED 行/层引用并追加断言（其余旧断言未改）；`app_drawing_view_hlr.rs` 897、`app_drawing_items_model.rs` 868、`hidden_view_linetype.rs` 298、`hidden_view_pair_model_items.rs` 259、`tests/drawing/mod.rs` 805；本轮无截图。
