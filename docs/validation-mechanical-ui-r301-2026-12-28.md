# 机械设计域 UI / 能力复刻第 301 轮验收（2026-12-28）

本轮 1 条后端 lane：`hiddenrotate`（`DRAWVIEW <正交方向> ... HIDDEN` 支持 `ROTATE <deg>`：可见+隐藏两层绕合并包围盒中心同角度旋转、旋转后两层合并 bbox 重新 fit 请求 viewport、旋转记录以可见层键保存使 DRAWMODELITEMS 选中任一层/两层多选按记录投影；旧无 HIDDEN 旋转路径逐字不变）；主控修复旧测试期望/导入/clippy 并完成全量验收。

## 1. 合入提交

| 提交 | 内容 |
|---|---|
| `5a75e9275`（cherry-pick） | **HIDDEN ROTATE**（10 文件）：新 `app_drawing_view_hlr_rotation.rs` **46**；`app_drawing_view_hlr.rs` 897→**914**；`app_drawing_view.rs` 947→**962**；新 host `hidden_view_rotation.rs` **997**（11 项）、`hidden_view_rotation_records.rs` **379**（3 项）；`view_hidden.rs` **736**（旧拒绝测试改成功）；`tests/drawing/mod.rs` **812**；`AGENTS.md`。 |
| 主控修复 | 测试 glob 导入歧义（显式导入 `revision`/`viewport_transform`）；`view_hidden.rs` ROTATE 0/90 记录断言；快照重开比较忽略运行时 `draw_order`（快照解码恒 0）并 clone `SpaceId`；ui-core `command_normalization` 旧 HIDDEN+ROTATE 拒绝用例改为接受；clippy 未使用变量；`cargo fmt --all`。 |
| 本轮验证 | 本文件 + lane 验证文档；Rust 定向/全量、10-crate clippy、fmt、门禁全部通过；无前端/i18n 改动；无截图。 |

## 2. 本轮用户可见变化

- `DRAWVIEW FRONT|RIGHT|LEFT|BACK|BOTTOM ... HIDDEN ROTATE <deg>` 现在可用：同一 HIDDEN 视图的可见线层与隐藏线层绕两层合并投影包围盒中心一起旋转同一角度，旋转后该侧视口按两层合并包围盒重新适配；`VIEW_TOP` 与其他视图不变；DRAWMODELITEMS 选中可见层、隐藏层或两层多选时按同一旋转记录投影。`ROTATE 0` 与省略等价且不写记录。`STANDARD/ISO/DIMETRIC/TRIMETRIC + HIDDEN` 仍拒绝；`STANDARD` 仍不接受 ROTATE。

## 3. 主控验证（2026-12-28，Linux 主开发宿主）

```text
cargo check -p cad-app --all-targets --locked                                   PASS
cargo test -p cad-app --lib hidden_view_rotation --locked                       PASS 14 passed
cargo test -p cad-app --lib view_hidden --locked                                PASS 8 passed
cargo test -p cad-app --lib drawview --locked                                   PASS 84 passed
cargo test -p cad-app --lib hidden_view_selection --locked                      PASS 9 passed
cargo test -p cad-app --lib --locked                                            PASS 5738 passed / 0 failed / 3 ignored
cargo test -p cad-ui-core --lib --locked                                        PASS 1667 passed / 0 failed / 1 ignored
cargo clippy -p cad-domain -p cad-db -p cad-store-zip -p cad-app -p cad-ui-core -p cad-host -p cad-constraint -p cad-connector-acadrust -p cad-kernel-solidcore -p cad-cli-tools --all-targets --locked -- -D warnings PASS
cargo fmt --all -- --check                                                      PASS
python3 scripts/check-i18n.py                                                   PASS 11127 keys, 2 catalogs
python3 scripts/check-file-size.py                                              PASS 7610 files, limit 1000
python3 scripts/check-file-naming.py                                            PASS
python3 scripts/check-command-docs.py                                           PASS 0 mismatches
python3 scripts/check-architecture.py                                           PASS 42 packages
```

未运行：前端 `npm test`/`npm run build`（本轮无前端/i18n 改动，沿用 r298 的 6853 / build OK 基线）；其他 crate 全量；`cargo test --workspace --locked`；web/wasm 构建；其它平台交叉编译；host 重建/截图；真实 GPU、物理显示器、OS 键鼠验收 NOT RUN。

## 4. 证据边界

本轮“通过”为 Linux 主开发宿主的 Rust 库/集成测试、10-crate clippy、fmt、门禁；不能推广为真实 GPU、真机、物理输入或其它平台验收。子智能体未运行任何测试或构建，lane 文档的 NOT RUN 记录保持（主控验证节已追加）。本轮无新增命令名（新命令 ID 计数保持 **36/100**；能力计数 307 → **308**：DRAWVIEW HIDDEN ROTATE）；`.ymodel` minor 保持 **101**；无 schema/i18n 变更（11127）。

边界：旋转中心为旋转前 visible+hidden 两层全部复制行的合并包围盒中心；两层所有 LINE 副本经同一纸面旋转矩阵精确变换，保持 layer/space/id/draw_order/type_key，隐藏层 DASHED 引用/线型行不变；首个 HIDDEN 仍写 `VIEW_TOP` 精确路径不旋转、仅新侧视图旋转并 fit；旋转记录键为可见层 `VIEW_<dir>`（`CopyLayers.visible`），`DRAWMODELITEMS` 选 visible/hidden/两层多选均按记录投影；`DRAWSMARTDIM`/`CENTERMARK`/`CENTERLINE` 副本路径只经 viewport 映射已旋转显示几何不依赖 rotation map；`ROTATE 0` 与省略等价且不写记录，`STANDARD` 清理三键；旋转记录随 `tables/drawing-view-rotations.json`（minor 99）保存/重开；快照解码的 `draw_order` 恒 0（运行时值，不是持久化字段），测试比较忽略该字段；层 id 单调、undo 不回收 id，重画清除的是新 visible 键，旧层 id 记录按既有 ordinary ROTATE 语义保留；`hidden_view_rotation.rs` 997 行接近上限；`app_drawing_view_hlr.rs` 914、`app_drawing_view.rs` 962；本轮无截图。
