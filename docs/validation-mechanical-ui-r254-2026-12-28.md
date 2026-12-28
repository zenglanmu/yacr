# 机械设计域 UI / 能力复刻第 254 轮验收（2026-12-28）

本轮 1 条 lane（`balloonnoneunderline`，Rust + 前端 + i18n：`BALLOON` 新增官方 `None`/`Underline` 两种样式并抽出形状写入 helper；worktree 隔离，完成后清理），主控合并、fmt 并验收。

## 1. 合入提交

| 提交 | 内容 |
|---|---|
| （cherry-pick `1d4f2b7fb`） | **BALLOON 无边框/下划线 + 重构**（21 文件）：`BalloonShape::{None, Underline}`；NONE 仅居中 TEXT（1/4 对象）、UNDERLINE 下划线 LINE→TEXT（2/5 对象）；文本框 rim 公式与多位数宽度；`write_balloon_shape` 从 `draw_balloon` 移到 balloon 模块（`app_drawing_symbols.rs` 995→948）；`balloon_rim`/`balloon_leader_rim` 加 `item`；Rust/前端语法与 Symbols 面板 13 项；i18n +2 键（11102→11104）；新 `balloon_none_underline.rs` 601 行 10 项；语法接受/拒绝矩阵更新；前端 panel/domain 测试更新；`AGENTS.md`。 |
| 主控修复 | `cargo fmt --all` 格式化 `app_drawing_symbols.rs`/`app_drawing_symbols_balloon.rs`/`balloon_none_underline.rs`；lane 验证文档追加主控验证节。 |
| 本轮验证 | 本文件 + `docs/validation-mechanical-ui-r254-balloonnoneunderline.md`；本轮无布局 CSS 变化，未新增截图探针。 |

## 2. 本轮用户可见变化

- 工程图符号托盘的气泡形状下拉新增“无”（None）与“下划线”（Underline）：None 只写编号文字
  （没有边框）；Underline 在编号文字下方加一条与其文字宽度匹配的水平下划线。两者都支持引线
  `LEADER`，引线起点按文字外接框（按编号位数留 padding）精确求交；命令行
  `BALLOON <item> <x> <y> [LEADER <tx> <ty>] [SHAPE NONE|UNDERLINE]` 同样支持。默认圆形与其它
  11 种形状保持不变；共 13 种形状可选。同时重构了气泡形状写入代码（既有 11 种形状几何/对象顺序/
  消息逐字不变）。

## 3. 主控验证（2026-12-28，Linux 主开发宿主）

```text
cargo check -p cad-app -p cad-ui-core --all-targets --locked       PASS
cargo test -p cad-app --lib balloon --locked                       PASS 36 passed
cargo test -p cad-ui-core --lib balloon_argument --locked          PASS 2 passed
cargo test -p cad-app --lib --locked                               PASS 5471 passed / 0 failed / 3 ignored
cargo test -p cad-ui-core --lib --locked                           PASS 1612 passed / 0 failed / 1 ignored
cargo clippy -p cad-domain -p cad-db -p cad-store-zip -p cad-app -p cad-ui-core -p cad-host -p cad-constraint -p cad-connector-acadrust -p cad-kernel-solidcore -p cad-cli-tools --all-targets --locked -- -D warnings PASS
cargo fmt --all -- --check                                         PASS
(cd apps/desktop-ui && npm test)                                   PASS 6761 passed / 0 failed（含 tsc）
(cd apps/desktop-ui && npm run build)                              PASS（含插件 bundle）
python3 scripts/check-i18n.py                                      PASS 11104 keys, 2 catalogs
python3 scripts/check-file-size.py                                 PASS 7498 files, limit 1000
python3 scripts/check-file-naming.py                               PASS
python3 scripts/check-command-docs.py                              PASS 0 mismatches
python3 scripts/check-architecture.py                              PASS 42 packages
```

未运行：其他 crate 全量（本轮无改动，沿用上一轮 clippy/各基线）；`cargo build -p app-linux`/宿主探针截图；`cargo test --workspace --locked` 全量；全量 clippy；web/wasm 构建；其它平台交叉编译；真实 GPU / 物理显示器 / OS 键鼠验收。

## 4. 证据边界

本轮“通过”为 Linux 主开发宿主的 Rust 库测试、10-crate clippy、fmt、门禁与前端测试/构建；不能推广为真实 GPU、真机、物理输入或其它平台验收。子智能体未运行任何测试或构建，lane 文档的 NOT RUN 记录保持（主控验证节已追加）。本轮无新增命令名（新命令 ID 计数保持 **36/100**；能力计数 257 → **258**）；`.ymodel` minor 保持 **98**；无 schema 变更。

边界：None/Underline 按官方 None / Underline 名称做确定性几何；文本框为 `half_w=max(1.0, digits×3.0×0.7/2+1.0)`、`half_h=2.5` 的不可见矩形，引线 rim 取该框边（不是文字真实字形轮廓），未逐像素比对官方截图；Underline 下划线宽=文本框宽（按位数估算，不依赖真实字体度量）；形状仅文本/线（无填充、无关联 BOM/符号库）；官方其它形状（Square Circle Inspection、DoubleArrow、FixedSym、ArcBracket 等）仍未实现；`app_drawing_symbols.rs` **948 行**（重构后余量恢复）、`app_drawing_symbols_balloon.rs` 486 行、`balloon_shape.rs` 968 行、`balloon_none_underline.rs` 601 行、`balloon_square_split.rs` 308 行、`symbols_argument.rs` 305 行、`argument-extras-grammar.ts` 507 行、`SymbolsPanel.tsx` 337 行；无渲染/像素验证。
