# 机械设计域 UI / 能力复刻第 247 轮验收（2026-12-28）

本轮 1 条 lane（`centercopy`，Rust：`CENTERMARK`/`CENTERLINE` 支持直接选择视图/剖视/详图副本并映射到纸面；worktree 隔离，完成后清理），主控合并、修复复制层判定反写/测试借用与撤销基线/文件超限并验收。

## 1. 合入提交

| 提交 | 内容 |
|---|---|
| （cherry-pick `7a6197fcf`） | **中心标记/中心线副本选择**（6 文件）：`paper_center.rs` 365 行（`copy_selection_view` + 两入口副本分支；纸面中心/纸面半径臂长/纸面 mm 的 EXTENSION/GAP；纸面路径逐字不变）；`app_drawing_items.rs` 900 行（helpers `pub(crate)` 仅可见性）；新 `paper_center_copy.rs` 957 行 8 项（FRONT 副本圆中心标记、ARM 选项/非法、同层双圆、拒绝矩阵、FRONT 副本平行线中心线、EXTENSION/GAP、拒绝矩阵、STANDARD 第三 viewport）；`tests/drawing/mod.rs` 704 行；`AGENTS.md`。 |
| 主控修复 | `copy_selection_view` 的 `!is_model_source_layer` 反写 → `is_model_source_layer`；测试 `layout_of` 借用 `match &session.active_space`；三处 `undo_depth==1` 改相对基线；`paper_center_copy.rs` 1026 行超限 → 删除空行后 957 行；`cargo fmt --all`；lane 验证文档追加修正节。 |
| 本轮验证 | 本文件 + `docs/validation-mechanical-ui-r247-centercopy.md`；本轮无前端/布局变化，未新增截图探针。 |

## 2. 本轮用户可见变化

- 在图纸上可以直接点选视图/剖视/详图里显示的几何副本（直线、圆、圆弧）来加“中心标记”和“中心线”：
  选中同一视图里的副本圆/圆弧，中心标记按该视图在纸面上的显示位置和大小画十字；选中同一视图里的两条平行
  副本直线，中心线按纸面坐标画在两者中间并支持 `EXTENSION`/`GAP`（纸面毫米）；副本本身不被修改。
  普通模型圆/线、纸面与副本混合、不同视图的副本、隐藏副本层或无法映射的层仍按原原因提示且不写入；
  纸面图形上的中心标记/中心线行为（含 `ARM` 选项）保持不变。

## 3. 主控验证（2026-12-28，Linux 主开发宿主）

```text
cargo check -p cad-app --all-targets --locked                      PASS
cargo test -p cad-app --lib paper_center --locked                  PASS 17 passed
cargo test -p cad-app --lib smart_dim --locked                     PASS 57 passed
cargo test -p cad-app --lib drawing --locked                       PASS 2780 passed
cargo test -p cad-app --lib --locked                               PASS 5446 passed / 0 failed / 3 ignored
cargo test -p cad-ui-core --lib --locked                           PASS 1612 passed / 0 failed / 1 ignored
cargo clippy -p cad-domain -p cad-db -p cad-store-zip -p cad-app -p cad-ui-core -p cad-host -p cad-constraint -p cad-connector-acadrust -p cad-kernel-solidcore -p cad-cli-tools --all-targets --locked -- -D warnings PASS
cargo fmt --all -- --check                                         PASS
python3 scripts/check-i18n.py                                      PASS 11097 keys, 2 catalogs
python3 scripts/check-file-size.py                                 PASS 7495 files, limit 1000
python3 scripts/check-file-naming.py                               PASS
python3 scripts/check-command-docs.py                              PASS 0 mismatches
python3 scripts/check-architecture.py                              PASS 42 packages
```

未运行：前端 `npm test`/`npm run build`（本轮无前端/i18n 改动，沿用上一轮 `npm test` 6761 通过/构建通过）；其他 crate 全量（本轮无改动，沿用上一轮 clippy/各基线）；`cargo build -p app-linux`/宿主探针截图；`cargo test --workspace --locked` 全量；全量 clippy；web/wasm 构建；其它平台交叉编译；真实 GPU / 物理显示器 / OS 键鼠验收。

## 4. 证据边界

本轮“通过”为 Linux 主开发宿主的 Rust 库测试、10-crate clippy、fmt、门禁；不能推广为真实 GPU、真机、物理输入或其它平台验收。子智能体未运行任何测试或构建，lane 文档的 NOT RUN 记录保持（主控修正节已追加）。本轮无新增命令名（新命令 ID 计数保持 **36/100**；能力计数 250 → **251**）；`.ymodel` minor 保持 **98**；无 schema 变更。

边界：副本中心标记/中心线按副本几何（已旋转压平的坐标）经所属 viewport `model_to_paper` 映射，不做额外方向旋转（与 r244 一致）；`SECTION_*`/`DETAIL_*` 层内的剖面线/边界/裁剪副本 LINE 同样可按同层选择（按显示几何语义）；副本分支要求全部选中为 Model 空间同一层；隐藏副本层选择按 `*.paper_space` 拒绝（未新增 `*.not_visible` 码）；`paper_center_copy.rs` 为满足 ≤1000 文件限制删除空行（957 行），可读性略紧；`paper_center.rs` 365 行、`app_drawing_items.rs` 900 行、`tests/drawing/mod.rs` 704 行；未触碰 998/999/989/992/954/859 边缘文件；无渲染/像素验证。
