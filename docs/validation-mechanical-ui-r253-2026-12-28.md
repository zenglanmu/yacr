# 机械设计域 UI / 能力复刻第 253 轮验收（2026-12-28）

本轮 1 条 lane（`balloonsplitsquare`，Rust + 前端 + i18n：`BALLOON` 新增官方 `Square Split Line` 方形分线气球；worktree 隔离，完成后清理），主控合并、fmt 并验收。

## 1. 合入提交

| 提交 | 内容 |
|---|---|
| （cherry-pick `23a2e2848`） | **BALLOON 方形分线**（21 文件）：`BalloonShape::SquareSplitLine`（token square_split_line/SQUARE_SPLIT_LINE）；轴对齐方形轮廓（half=R/√2）+ 水平中心分割线 + 居中文字（6 对象，有 leader 9 对象）；leader rim 同方形正多边形；`app_drawing_symbols.rs` 995 行；Rust/前端语法与 Symbols 面板 11 项；i18n +1 键（11101→11102）；新 `balloon_square_split.rs` 308 行 4 项（轮廓/6 方向 rim/token/拒绝矩阵）；语法接受/拒绝矩阵更新；前端 panel/domain 测试更新；`AGENTS.md`。 |
| 主控修复 | `cargo fmt --all` 格式化 `app_drawing_symbols_balloon.rs`；lane 验证文档追加主控验证节。 |
| 本轮验证 | 本文件 + `docs/validation-mechanical-ui-r253-balloonsplitsquare.md`；本轮无布局 CSS 变化，未新增截图探针。 |

## 2. 本轮用户可见变化

- 工程图符号托盘的气泡形状下拉新增“方形分线”（Square Split Line）：写出的气球是与方形同尺寸的轴对齐
  方形轮廓，中间加一条水平分割线，编号文字居中；引线起点落在方形轮廓的精确交点上。命令行
  `BALLOON <item> <x> <y> [LEADER <tx> <ty>] [SHAPE SQUARE_SPLIT_LINE]` 同样支持（大小写不敏感，
  LEADER/SHAPE 任意顺序）。默认圆形与其它 10 种形状保持不变；共 11 种形状可选。

## 3. 主控验证（2026-12-28，Linux 主开发宿主）

```text
cargo check -p cad-app -p cad-ui-core --all-targets --locked       PASS
cargo test -p cad-app --lib balloon --locked                       PASS 26 passed
cargo test -p cad-ui-core --lib balloon_argument --locked          PASS 2 passed
cargo test -p cad-app --lib --locked                               PASS 5461 passed / 0 failed / 3 ignored
cargo test -p cad-ui-core --lib --locked                           PASS 1612 passed / 0 failed / 1 ignored
cargo clippy -p cad-domain -p cad-db -p cad-store-zip -p cad-app -p cad-ui-core -p cad-host -p cad-constraint -p cad-connector-acadrust -p cad-kernel-solidcore -p cad-cli-tools --all-targets --locked -- -D warnings PASS
cargo fmt --all -- --check                                         PASS
(cd apps/desktop-ui && npm test)                                   PASS 6761 passed / 0 failed（含 tsc）
(cd apps/desktop-ui && npm run build)                              PASS（含插件 bundle）
python3 scripts/check-i18n.py                                      PASS 11102 keys, 2 catalogs
python3 scripts/check-file-size.py                                 PASS 7497 files, limit 1000
python3 scripts/check-file-naming.py                               PASS
python3 scripts/check-command-docs.py                              PASS 0 mismatches
python3 scripts/check-architecture.py                              PASS 42 packages
```

未运行：其他 crate 全量（本轮无改动，沿用上一轮 clippy/各基线）；`cargo build -p app-linux`/宿主探针截图；`cargo test --workspace --locked` 全量；全量 clippy；web/wasm 构建；其它平台交叉编译；真实 GPU / 物理显示器 / OS 键鼠验收。

## 4. 证据边界

本轮“通过”为 Linux 主开发宿主的 Rust 库测试、10-crate clippy、fmt、门禁与前端测试/构建；不能推广为真实 GPU、真机、物理输入或其它平台验收。子智能体未运行任何测试或构建，lane 文档的 NOT RUN 记录保持（主控验证节已追加）。本轮无新增命令名（新命令 ID 计数保持 **36/100**；能力计数 256 → **257**）；`.ymodel` minor 保持 **98**；无 schema 变更。

边界：方形分线按 `swBS_SplitSquare` 名称做确定性几何（方形 half=R/√2 + 水平中心分割线 + 居中文字），分割线穿过文字中心（未做上下分区文字），未逐像素比对官方截图；形状仅轮廓线+居中文字（无填充、无关联 BOM/符号库）；官方其它形状（Underline、None、Square Circle Inspection、DoubleArrow、FixedSym、ArcBracket 等）仍未实现；`app_drawing_symbols.rs` **995 行（仅余 5 行）**、`app_drawing_symbols_balloon.rs` 346 行、`balloon_shape.rs` 968 行、`balloon_square_split.rs` 308 行、`symbols_argument.rs` 305 行、`argument-extras-grammar.ts` 505 行、`SymbolsPanel.tsx` 335 行；无渲染/像素验证。
