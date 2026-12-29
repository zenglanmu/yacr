# 机械设计域 UI / 能力复刻第 299 轮验收（2026-12-28）

本轮 1 条后端 lane：`hiddenviewselect`（r298 `DRAWVIEW ... HIDDEN` 的可见+隐藏成对复制层可被 DRAWMODELITEMS/DRAWSMARTDIM/CENTERMARK/CENTERLINE 的副本选择识别为同一视图；旧单层视图行为逐字不变）；主控修复测试导入/类型/clippy 并完成全量验收。

## 1. 合入提交

| 提交 | 内容 |
|---|---|
| `8ff2e66b1`（cherry-pick） | **HIDDEN 配对层选择**（11 文件）：新 `app_drawing_view_owner.rs` **112**（CopyLayers/copy_layer_view，旧 helper 先调用）；`app_drawing_items.rs` **945**、`app_drawing_items_model.rs` **857**、`paper_center.rs` **467** 使用新 helper；`lib.rs` 627；新测试 `hidden_view_selection.rs` **775**（9 项）+ `hidden_view_selection_helpers.rs` **484**；`tests/drawing/mod.rs` **798**；`AGENTS.md`。 |
| 主控修复 | 测试 glob 导入歧义（显式导入）；helper `active_space` 改为借用匹配、`SelectionRef` collect 加类型；clippy `get().is_none()`→`!contains_key()`；`cargo fmt --all`。 |
| 本轮验证 | 本文件 + lane 验证文档；Rust 定向/全量、10-crate clippy、fmt、门禁全部通过；无前端/i18n 改动；无截图。 |

## 2. 本轮用户可见变化

- 对 `DRAWVIEW FRONT|RIGHT|LEFT|BACK|BOTTOM ... HIDDEN` 创建的视图，现在在图纸上选中可见线层 `VIEW_<dir>` 或隐藏线层 `VIEW_HIDDEN_<dir>` 的几何副本，`DRAWMODELITEMS`、`DRAWSMARTDIM`、`CENTERMARK`、`CENTERLINE` 都会按该 HIDDEN 视图的同一个 viewport 投影/映射；`DRAWSMARTDIM` 两条线可跨可见+隐藏两层混选（同一配对视图），`CENTERLINE` 同理。旧普通单复制层视图、跨普通视图、模型+副本混合、配对+第三未冻结层、命名不匹配等仍按旧错误拒绝零写入。

## 3. 主控验证（2026-12-28，Linux 主开发宿主）

```text
cargo check -p cad-app --all-targets --locked                                   PASS
cargo test -p cad-app --lib hidden_view_selection --locked                      PASS 9 passed
cargo test -p cad-app --lib smart --locked                                      PASS 70 passed
cargo test -p cad-app --lib model_items --locked                                PASS 64 passed
cargo test -p cad-app --lib centerline --locked                                 PASS 30 passed
cargo test -p cad-app --lib centermark --locked                                 PASS 34 passed
cargo test -p cad-app --lib view_hidden --locked                                PASS 8 passed
cargo test -p cad-app --lib --locked                                            PASS 5718 passed / 0 failed / 3 ignored
cargo test -p cad-ui-core --lib --locked                                        PASS 1667 passed / 0 failed / 1 ignored
cargo clippy -p cad-domain -p cad-db -p cad-store-zip -p cad-app -p cad-ui-core -p cad-host -p cad-constraint -p cad-connector-acadrust -p cad-kernel-solidcore -p cad-cli-tools --all-targets --locked -- -D warnings PASS
cargo fmt --all -- --check                                                      PASS
python3 scripts/check-i18n.py                                                   PASS 11127 keys, 2 catalogs
python3 scripts/check-file-size.py                                              PASS 7605 files, limit 1000
python3 scripts/check-file-naming.py                                            PASS
python3 scripts/check-command-docs.py                                           PASS 0 mismatches
python3 scripts/check-architecture.py                                           PASS 42 packages
```

未运行：前端 `npm test`/`npm run build`（本轮无前端/i18n 改动，沿用 r298 的 6853 / build OK 基线）；其他 crate 全量；`cargo test --workspace --locked`；web/wasm 构建；其它平台交叉编译；host 重建/截图；真实 GPU、物理显示器、OS 键鼠验收 NOT RUN。

## 4. 证据边界

本轮“通过”为 Linux 主开发宿主的 Rust 库/集成测试、10-crate clippy、fmt、门禁；不能推广为真实 GPU、真机、物理输入或其它平台验收。子智能体未运行任何测试或构建，lane 文档的 NOT RUN 记录保持（主控验证节已追加）。本轮无新增命令名（新命令 ID 计数保持 **36/100**；能力计数 305 → **306**：HIDDEN 配对层选择）；`.ymodel` minor 保持 **101**；无 schema/i18n 变更（11127）。

边界：helper 先调用旧单层 `copy_layer_viewport`，再识别某 viewport 恰好两个未冻结复制层且为 `VIEW_<dir>`+`VIEW_HIDDEN_<dir>`（方向名大小写不敏感）的情况；选中层须未冻结且属于配对；`SECTION_*`/`DETAIL_*`、两个普通 VIEW、命名不匹配、第三未冻结层、普通模型层均拒绝；helper 与旧逻辑一致不检查层表 visible，不可见层压给调用点既有检查；`DRAWMODELITEMS` 跨配对两层多选仍按旧混合层回退第一受支持视图（未固定到配对 viewport）；`DRAWSMARTDIM` 两线允许配对可见+隐藏混选；`VIEW_HIDDEN_` 前缀的 `is_dimension_copy_layer` 本来就 true，未改 predicate；`view_layer_rotation("VIEW_HIDDEN_FRONT")=None` 保持；HIDDEN LINE 的 CENTERMARK 仍 `centermark.unsupported`，SLOT 混合 4 行进入 `centermark.slot_selection`；CENTERMARK 合成配对 CIRCLE 纸面映射覆盖（真实 HIDDEN HLR 只产 LINE）；旧单层 helper/错误文案/旧测试无修改；`app_drawing_view_owner.rs` 112、`app_drawing_items.rs` 945、`app_drawing_items_model.rs` 857、`paper_center.rs` 467、`hidden_view_selection.rs` 775、`hidden_view_selection_helpers.rs` 484、`tests/drawing/mod.rs` 798；本轮无截图。
