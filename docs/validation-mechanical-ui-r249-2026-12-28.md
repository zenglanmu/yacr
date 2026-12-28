# 机械设计域 UI / 能力复刻第 249 轮验收（2026-12-28）

本轮 1 条 lane（`balloonpentagon`，Rust + 前端 + i18n：`BALLOON` 新增官方 `SHAPE PENTAGON` 正五边形气球形状；worktree 隔离，完成后清理），主控合并并验收。

## 1. 合入提交

| 提交 | 内容 |
|---|---|
| （cherry-pick `01f573e56`） | **BALLOON 五边形**（20 文件）：`BalloonShape::Pentagon`（token pentagon/PENTAGON）；正五边形 R=5 顶点 90°/162°/234°/306°/18°、5 条 LINE 闭合、居中文字、精确多边形 leader rim；Rust/前端语法与 Symbols 面板 7 项；i18n +1 键（11097→11098）；`balloon_shape.rs` 615 行 11 项（五边形轮廓/leader rim 3 例/refusal 矩阵）；Rust 语法接受/拒绝矩阵更新；前端 panel/domain 测试更新；`AGENTS.md`。 |
| 本轮验证 | 本文件 + `docs/validation-mechanical-ui-r249-balloonpentagon.md`；本轮无布局 CSS 变化，未新增截图探针。 |

## 2. 本轮用户可见变化

- 工程图“焊接/符号”托盘的气泡形状下拉新增“五边形”（Pentagon）：选择后写出的气球是尖顶向上的正五边形
  （半径 5 mm 轮廓），编号文字仍居中，带/不带引线、引线起点落在五边形轮廓半径上（精确求交）；命令行
  `BALLOON <item> <x> <y> [LEADER <tx> <ty>] [SHAPE PENTAGON]` 同样支持（大小写不敏感，LEADER/SHAPE
  任意顺序）。默认圆形与其它 6 种形状保持不变；共 7 种形状可选。

## 3. 主控验证（2026-12-28，Linux 主开发宿主）

```text
cargo check -p cad-app -p cad-ui-core --all-targets --locked       PASS
cargo test -p cad-app --lib balloon --locked                       PASS 16 passed
cargo test -p cad-ui-core --lib balloon_argument --locked          PASS 2 passed
cargo test -p cad-app --lib --locked                               PASS 5451 passed / 0 failed / 3 ignored
cargo test -p cad-ui-core --lib --locked                           PASS 1612 passed / 0 failed / 1 ignored
cargo clippy -p cad-domain -p cad-db -p cad-store-zip -p cad-app -p cad-ui-core -p cad-host -p cad-constraint -p cad-connector-acadrust -p cad-kernel-solidcore -p cad-cli-tools --all-targets --locked -- -D warnings PASS
cargo fmt --all -- --check                                         PASS
(cd apps/desktop-ui && npm test)                                   PASS 6761 passed / 0 failed（含 tsc）
(cd apps/desktop-ui && npm run build)                              PASS（含插件 bundle）
python3 scripts/check-i18n.py                                      PASS 11098 keys, 2 catalogs
python3 scripts/check-file-size.py                                 PASS 7496 files, limit 1000
python3 scripts/check-file-naming.py                               PASS
python3 scripts/check-command-docs.py                              PASS 0 mismatches
python3 scripts/check-architecture.py                              PASS 42 packages
```

未运行：其他 crate 全量（本轮无改动，沿用上一轮 clippy/各基线）；`cargo build -p app-linux`/宿主探针截图；`cargo test --workspace --locked` 全量；全量 clippy；web/wasm 构建；其它平台交叉编译；真实 GPU / 物理显示器 / OS 键鼠验收。

## 4. 证据边界

本轮“通过”为 Linux 主开发宿主的 Rust 库测试、10-crate clippy、fmt、门禁与前端测试/构建；不能推广为真实 GPU、真机、物理输入或其它平台验收。子智能体未运行任何测试或构建，lane 文档的 NOT RUN 记录保持（主控验证节已追加）。本轮无新增命令名（新命令 ID 计数保持 **36/100**；能力计数 252 → **253**）；`.ymodel` minor 保持 **98**；无 schema 变更。

边界：五边形按官方 Pentagon 形状做确定性几何（R=5、尖顶向上、90° 起每 72° 一个顶点），未从官方帮助截图逐像素比对轮廓；形状仅轮廓线+居中文字（无填充、无关联 BOM/符号库）；官方其它形状（Flag-Triangle、Underline、None、Square Circle Inspection、Circular Split Line、Box 等）仍未实现；`BalloonShape` 无 serde/持久化派生（仅运行时 payload）；`app_drawing_symbols.rs` 954 行（近限）、`balloon_shape.rs` 615 行、`symbols_argument.rs` 305 行、`argument-extras-grammar.ts` 501 行、`SymbolsPanel.tsx` 331 行；无渲染/像素验证。
