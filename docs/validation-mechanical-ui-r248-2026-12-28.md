# 机械设计域 UI / 能力复刻第 248 轮验收（2026-12-28）

本轮 1 条 lane（`modelitemscopyviews`，Rust：`DRAWMODELITEMS` 选中 `DETAIL_*`/`SECTION_*` 副本时按该视图 viewport 的裁剪区/变换投影模型源；worktree 隔离，完成后清理），主控合并、fmt 并验收。

## 1. 合入提交

| 提交 | 内容 |
|---|---|
| （cherry-pick `8e59faa9a`） | **模型项目详图/剖视副本选择**（5 文件）：`app_drawing_items_model.rs` 674 行（`view_layer_rotation` 识别 SECTION_/DETAIL_→identity；`selected_view_viewport` 用 `is_dimension_copy_layer`+`copy_layer_viewport`）；新 `model_items_copy_views.rs` 693 行 4 项（rotation 映射、DETAIL 16 vs baseline 36、SECTION 16 vs baseline 20、回退/混合）；`tests/drawing/mod.rs` 707 行；`AGENTS.md`。 |
| 主控 fmt | `cargo fmt --all` 格式化新测试；lane 验证文档追加主控验证节。 |
| 本轮验证 | 本文件 + `docs/validation-mechanical-ui-r248-modelitemscopyviews.md`；本轮无前端/布局变化，未新增截图探针。 |

## 2. 本轮用户可见变化

- “模型项目”现在也支持在详图/剖视图上使用：在图纸上选中详图或剖视图里的对象（`DETAIL_*`/`SECTION_*` 副本层）
  后运行模型项目，会把模型尺寸按该详图/剖视图的显示区域（裁剪区）写出——只有落在该详图/剖视显示范围内的
  模型几何生成尺寸，位置按该视图的纸面变换放置。选中投影视图（前视/等轴测等）仍按对应方向投影；
  未选择、选模型对象、混合选择或无法映射时仍使用第一个受支持视图（与之前一致）。

## 3. 主控验证（2026-12-28，Linux 主开发宿主）

```text
cargo check -p cad-app --all-targets --locked                      PASS
cargo test -p cad-app --lib model_items --locked                   PASS 40 passed
cargo test -p cad-app --lib drawing --locked                       PASS 2784 passed
cargo test -p cad-app --lib --locked                               PASS 5450 passed / 0 failed / 3 ignored
cargo test -p cad-ui-core --lib --locked                           PASS 1612 passed / 0 failed / 1 ignored
cargo clippy -p cad-domain -p cad-db -p cad-store-zip -p cad-app -p cad-ui-core -p cad-host -p cad-constraint -p cad-connector-acadrust -p cad-kernel-solidcore -p cad-cli-tools --all-targets --locked -- -D warnings PASS
cargo fmt --all -- --check                                         PASS
python3 scripts/check-i18n.py                                      PASS 11097 keys, 2 catalogs
python3 scripts/check-file-size.py                                 PASS 7496 files, limit 1000
python3 scripts/check-file-naming.py                               PASS
python3 scripts/check-command-docs.py                              PASS 0 mismatches
python3 scripts/check-architecture.py                              PASS 42 packages
```

未运行：前端 `npm test`/`npm run build`（本轮无前端/i18n 改动，沿用上一轮 `npm test` 6761 通过/构建通过）；其他 crate 全量（本轮无改动，沿用上一轮 clippy/各基线）；`cargo build -p app-linux`/宿主探针截图；`cargo test --workspace --locked` 全量；全量 clippy；web/wasm 构建；其它平台交叉编译；真实 GPU / 物理显示器 / OS 键鼠验收。

## 4. 证据边界

本轮“通过”为 Linux 主开发宿主的 Rust 库测试、10-crate clippy、fmt、门禁；不能推广为真实 GPU、真机、物理输入或其它平台验收。子智能体未运行任何测试或构建，lane 文档的 NOT RUN 记录保持（主控验证节已追加）。本轮无新增命令名（新命令 ID 计数保持 **36/100**；能力计数 251 → **252**）；`.ymodel` minor 保持 **98**；无 schema 变更。

边界：DETAIL/SECTION 选择按模型 XY 顶视（identity rotation）投影顶层模型源，`inside` 用该 viewport.paper_bounds 裁剪；`SECTION_*` 层内剖面表示 LINE 不是模型投影副本，但选中该层任意整实体仍映射到 section viewport（DRAWMODELITEMS 仍只投影顶层模型源，不把剖面线当模型源）；投影视图 `VIEW_*` 的方向旋转/模型真实测量不变；未选/模型/混合/无匹配回退第一受支持视图；`app_drawing_items_model.rs` 674 行、`model_items_copy_views.rs` 693 行、`tests/drawing/mod.rs` 707 行；未触碰 998/999/989/992/954/957/900/859 边缘文件；无渲染/像素验证。
