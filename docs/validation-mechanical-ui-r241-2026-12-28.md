# 机械设计域 UI / 能力复刻第 241 轮验收（2026-12-28）

本轮 1 条 lane（`modelitemsafterview`，Rust：修复添加投影视图后 `DRAWMODELITEMS`/`DRAWSMARTDIM` 误判模型几何不可见；worktree 隔离，完成后清理），主控合并、修复测试类型推断并验收。

## 1. 合入提交

| 提交 | 内容 |
|---|---|
| （cherry-pick `72ae560a6`） | **修复模型项/智能尺寸可见性**（11 文件）：`app_drawing_items.rs` 756 行、`app_drawing_items_model.rs` 559 行移除 viewport frozen 对模型源可见性的误用（仅层可见性 + `is_model_source_layer`）；`DRAWSMARTDIM` 补复制层过滤；新 `model_items_after_view.rs` 375 行 2 项回归（DRAWVIEW FRONT 后 DRAWMODELITEMS + DRAWSMARTDIM line/circle/arc/两线角度；隐藏层/复制层仍拒绝）；6 个既有测试冻结半段同步；`AGENTS.md`。 |
| 主控修复 | 新测试 `select()` `.collect()` 类型推断 → `.collect::<Vec<_>>()`；`cargo fmt --all`；lane 验证文档追加修正节。 |
| 本轮验证 | 本文件 + `docs/validation-mechanical-ui-r241-modelitemsafterview.md`；本轮无前端/布局变化，未新增截图探针。 |

## 2. 本轮用户可见变化

- 在已有投影视图（如添加了前视图/等轴测视图）的图纸上，“模型项目”和“智能尺寸”现在仍能正常为
  模型几何（可见模型图层上的直线/圆/圆弧/椭圆）写尺寸——此前图纸加入第二个视图后，模型图层在顶部
  视图的纸面显示被冻结，这两条命令会误把模型几何当作不可见，模型项目无输出、智能尺寸提示“不可见”。
  隐藏模型图层、以及图纸复制层上的副本仍被排除（与之前一致）；视图本身在纸面上的显示隔离不变。

## 3. 主控验证（2026-12-28，Linux 主开发宿主）

```text
cargo check -p cad-app --all-targets --locked                      PASS
cargo test -p cad-app --lib model_items --locked                   PASS 23 passed
cargo test -p cad-app --lib smart_dim --locked                     PASS 42 passed
cargo test -p cad-app --lib drawing --locked                       PASS 2744 passed
cargo test -p cad-app --lib --locked                               PASS 5410 passed / 0 failed / 3 ignored
cargo test -p cad-ui-core --lib --locked                           PASS 1612 passed / 0 failed / 1 ignored
cargo clippy -p cad-domain -p cad-db -p cad-store-zip -p cad-app -p cad-ui-core -p cad-host -p cad-constraint -p cad-connector-acadrust -p cad-kernel-solidcore -p cad-cli-tools --all-targets --locked -- -D warnings PASS
cargo fmt --all -- --check                                         PASS
(cd apps/desktop-ui && npm test)                                   PASS 6761 passed / 0 failed（含 tsc）
python3 scripts/check-i18n.py                                      PASS 11097 keys, 2 catalogs
python3 scripts/check-file-size.py                                 PASS 7489 files, limit 1000
python3 scripts/check-file-naming.py                               PASS
python3 scripts/check-command-docs.py                              PASS 0 mismatches
python3 scripts/check-architecture.py                              PASS 42 packages
```

未运行：其他 crate 全量（本轮无改动，沿用上一轮 10-crate clippy/各基线）；`npm run build`（本轮无前端运行时代码改动，上一轮已构建）；`cargo build -p app-linux`/宿主探针截图；`cargo test --workspace --locked` 全量；全量 clippy；web/wasm 构建；其它平台交叉编译；真实 GPU / 物理显示器 / OS 键鼠验收。

## 4. 证据边界

本轮“通过”为 Linux 主开发宿主的 Rust 库测试、10-crate clippy、fmt、门禁与前端测试（含 tsc）；不能推广为真实 GPU、真机、物理输入或其它平台验收。子智能体未运行任何测试或构建，lane 文档的 NOT RUN 记录保持（主控修正节已追加）。本轮无新增命令名（新命令 ID 计数保持 **36/100**；能力计数 245 → **246**）；`.ymodel` minor 保持 **98**；无 schema 变更。

边界：只改 `DRAWMODELITEMS`/`DRAWSMARTDIM` 的模型源可见性判定（不再用纸面 viewport 的复制层冻结表；隐藏层与复制层仍排除；`DRAWSMARTDIM` 新增复制层过滤为契约要求）；`DRAWVIEW` 纸面显示/冻结行为不变；`first_supported_view` 签名未变；仍只按活动图纸第一个受支持视图投影（多视图选择不在本轮范围）；`app_drawing_items.rs` 756 行、`app_drawing_items_model.rs` 559 行、`model_items_after_view.rs` 375 行、`model_items_curves.rs` 859 行、`smart_dim.rs` 802 行、`smart_dim_ellipse.rs` 578 行、`smart_dim_parallel.rs` 651 行、`smart_dim_angle.rs` 761 行；未触碰 998/999/989/992/954 边缘文件；无渲染/像素验证。
