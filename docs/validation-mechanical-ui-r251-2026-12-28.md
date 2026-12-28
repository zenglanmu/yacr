# 机械设计域 UI / 能力复刻第 251 轮验收（2026-12-28）

本轮 1 条 lane（`balloonsplitcircle`，Rust + 前端 + i18n：`BALLOON` 新增官方 `Circular Split Line` 圆形分线气球；worktree 隔离，完成后清理），主控合并、fmt 并验收。

## 1. 合入提交

| 提交 | 内容 |
|---|---|
| （cherry-pick `a55d3c8be`） | **BALLOON 圆形分线**（20 文件）：`BalloonShape::CircularSplitLine`（token circular_split_line/CIRCULAR_SPLIT_LINE）；R=5 circle + 水平直径线 `(x−R,y)→(x+R,y)` + 居中文字，均 layer 0/Paper/810；leader rim=半径 5 圆；无 leader 3 对象（circle→line→text）、有 leader 6 对象；Rust/前端语法与 Symbols 面板 9 项；i18n +1 键（11099→11100）；`balloon_shape.rs` 876 行 15 项（圆形分线轮廓/4 方向 rim/拒绝矩阵）；语法接受/拒绝矩阵更新；前端 panel/domain 测试更新；`AGENTS.md`。 |
| 主控修复 | `cargo fmt --all` 格式化 `balloon_shape.rs`；lane 验证文档追加主控验证节。 |
| 本轮验证 | 本文件 + `docs/validation-mechanical-ui-r251-balloonsplitcircle.md`；本轮无布局 CSS 变化，未新增截图探针。 |

## 2. 本轮用户可见变化

- 工程图符号托盘的气泡形状下拉新增“圆形分线”（Circular Split Line）：写出的气球是半径 5 mm 的圆形加一条
  穿过圆心的水平直径分割线，编号文字居中；引线起点落在圆周上。命令行
  `BALLOON <item> <x> <y> [LEADER <tx> <ty>] [SHAPE CIRCULAR_SPLIT_LINE]` 同样支持（大小写不敏感，
  LEADER/SHAPE 任意顺序）。默认圆形与其它 8 种形状保持不变；共 9 种形状可选。

## 3. 主控验证（2026-12-28，Linux 主开发宿主）

```text
cargo check -p cad-app -p cad-ui-core --all-targets --locked       PASS
cargo test -p cad-app --lib balloon --locked                       PASS 20 passed
cargo test -p cad-ui-core --lib balloon_argument --locked          PASS 2 passed
cargo test -p cad-app --lib --locked                               PASS 5455 passed / 0 failed / 3 ignored
cargo test -p cad-ui-core --lib --locked                           PASS 1612 passed / 0 failed / 1 ignored
cargo clippy -p cad-domain -p cad-db -p cad-store-zip -p cad-app -p cad-ui-core -p cad-host -p cad-constraint -p cad-connector-acadrust -p cad-kernel-solidcore -p cad-cli-tools --all-targets --locked -- -D warnings PASS
cargo fmt --all -- --check                                         PASS
(cd apps/desktop-ui && npm test)                                   PASS 6761 passed / 0 failed（含 tsc）
(cd apps/desktop-ui && npm run build)                              PASS（含插件 bundle）
python3 scripts/check-i18n.py                                      PASS 11100 keys, 2 catalogs
python3 scripts/check-file-size.py                                 PASS 7496 files, limit 1000
python3 scripts/check-file-naming.py                               PASS
python3 scripts/check-command-docs.py                              PASS 0 mismatches
python3 scripts/check-architecture.py                              PASS 42 packages
```

未运行：其他 crate 全量（本轮无改动，沿用上一轮 clippy/各基线）；`cargo build -p app-linux`/宿主探针截图；`cargo test --workspace --locked` 全量；全量 clippy；web/wasm 构建；其它平台交叉编译；真实 GPU / 物理显示器 / OS 键鼠验收。

## 4. 证据边界

本轮“通过”为 Linux 主开发宿主的 Rust 库测试、10-crate clippy、fmt、门禁与前端测试/构建；不能推广为真实 GPU、真机、物理输入或其它平台验收。子智能体未运行任何测试或构建，lane 文档的 NOT RUN 记录保持（主控验证节已追加）。本轮无新增命令名（新命令 ID 计数保持 **36/100**；能力计数 254 → **255**）；`.ymodel` minor 保持 **98**；无 schema 变更。

边界：圆形分线按官方 Circular Split Line 名称做确定性几何（半径 5 mm 圆 + 水平直径线 + 居中文字），分割线穿过文字中心（未按官方文字/分割线布局逐像素比对），未从官方帮助截图逐像素比对轮廓；未做两半文字分区；形状仅轮廓线+居中文字（无填充、无关联 BOM/符号库）；官方其它形状（Underline、None、Square Circle Inspection、Box、DoubleArrow、FixedSym、ArcBracket 等）仍未实现；`BalloonShape` 无 serde/持久化派生；`app_drawing_symbols.rs` **975 行**（后续再加形状分支需抽出 helper）、`balloon_shape.rs` 876 行、`symbols_argument.rs` 305 行、`argument-extras-grammar.ts` 503 行、`SymbolsPanel.tsx` 333 行；无渲染/像素验证。
