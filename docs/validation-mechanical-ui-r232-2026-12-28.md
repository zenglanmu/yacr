# 机械设计域 UI / 能力复刻第 232 轮验收（2026-12-28）

本轮 1 条 lane（`balloonshape`，Rust + 前端 + i18n：`BALLOON` 增加 `SHAPE` 形状选项与 SymbolsPanel 下拉；worktree 隔离，完成后清理），主控合并、fmt 并验收。

## 1. 合入提交

| 提交 | 内容 |
|---|---|
| （cherry-pick `4405342dc`） | **BALLOON SHAPE**（25 文件）：新 `app_drawing_symbols_balloon.rs` 202 行（形状顶点/rim/轮廓）；`app_drawing_symbols.rs` 964→960 行；`BalloonShape` 枚举 + `BalloonInput.shape`；`symbols_argument.rs` 语法支持任意顺序 `LEADER`/`SHAPE`；前端 `isBalloonArgument`/`balloonCommand(..., shape='CIRCLE')`/`SymbolsPanel` 下拉；i18n +5 键（11085→11090）；新测试 `balloon_shape.rs` 444 行 7 项、`cad-ui-core` 语法测试、前端 `drawing-domain`/`drawing-symbols-panel` 测试；`AGENTS.md`。 |
| 主控 fmt | `cargo fmt --all` 格式化 4 个 Rust 文件（`app_drawing_symbols.rs`、`app_drawing_symbols_balloon.rs`、`balloon_shape.rs`、`symbols_argument.rs`）。 |
| 本轮验证 | 本文件 + `docs/validation-mechanical-ui-r232-balloonshape.md`；本轮无截图探针（几何/消息由测试钉住）。 |

## 2. 本轮用户可见变化

- 工程图“符号”面板的气泡标注新增“形状”下拉：圆形（默认，与之前完全相同）、方形、三角形、六边形；
  命令行可用 `BALLOON <item> <x> <y> [LEADER <tx> <ty>] [SHAPE CIRCLE|SQUARE|TRIANGLE|HEXAGON]`
  （`LEADER`/`SHAPE` 顺序任意）；非圆形状画静态纸张轮廓（方形 4 / 三角形 3 / 六边形 6 条线，顶点在
  半径 5mm 圆上），文字居中不变；引线起点精确落在对应轮廓边（圆仍从圆周出发）；仍为静态标注，
  不关联 BOM、无符号库。

## 3. 主控验证（2026-12-28，Linux 主开发宿主）

```text
cargo check -p cad-app -p cad-ui-core --all-targets --locked        PASS
cargo test -p cad-ui-core --lib balloon --locked                    PASS 2 passed
cargo test -p cad-app --lib balloon --locked                        PASS 12 passed
cargo test -p cad-app --lib symbol --locked                         PASS 22 passed
cargo test -p cad-app --lib --locked                                PASS 5378 passed / 0 failed / 3 ignored
cargo test -p cad-ui-core --lib --locked                            PASS 1609 passed / 0 failed / 1 ignored
cargo clippy -p cad-domain -p cad-db -p cad-store-zip -p cad-app -p cad-ui-core -p cad-host -p cad-constraint -p cad-connector-acadrust -p cad-kernel-solidcore -p cad-cli-tools --all-targets --locked -- -D warnings PASS
cargo fmt --all -- --check                                          PASS
(cd apps/desktop-ui && npm test)                                    PASS 6755 passed / 0 failed（含 tsc；较上轮 +2）
(cd apps/desktop-ui && npm run build)                               PASS
python3 scripts/check-i18n.py                                       PASS 11090 keys, 2 catalogs
python3 scripts/check-file-size.py                                  PASS 7482 files, limit 1000
python3 scripts/check-file-naming.py                                PASS
python3 scripts/check-command-docs.py                               PASS 0 mismatches
python3 scripts/check-architecture.py                               PASS 42 packages
```

未运行：Rust 其他 crate 全量（本轮无改动，沿用上一轮 403/608/72/712/744 等基线）；`cargo build -p app-linux`/宿主探针截图（前端已构建，未重建宿主，UI 观感 NOT VERIFIED）；`cargo test --workspace --locked` 全量；全量 clippy；web/wasm 构建；其它平台交叉编译；真实 GPU / 物理显示器 / OS 键鼠验收。

## 4. 证据边界

本轮“通过”为 Linux 主开发宿主的 Rust 库测试、10-crate clippy、fmt、门禁与前端测试/构建；不能推广为真实 GPU、真机、物理输入或其它平台验收。子智能体未运行任何测试或构建，lane 文档的 NOT RUN 记录保持。本轮无新增命令名（新命令 ID 计数保持 **36/100**；能力计数 237 → **238**）；`.ymodel` minor 保持 **98**；无 schema 变更。

边界：`BALLOON` 形状为静态纸张轮廓（不关联 BOM/无符号库/不关联更新）；圆既有行为/消息逐字不变；多边形轮廓与 circle/text 共用 draw_order 810（未用 809）；方形/三角形/六边形的顶点朝向与 rim 交点为确定性定义；`-BALLOON` 等变体不涉及；`SymbolsPanel` 形状下拉为可剥离 TS（字符串联合/常量），i18n 键总数 11090；`app_drawing_symbols.rs` 960 行、`app_drawing_symbols_balloon.rs` 202 行、`balloon_shape.rs` 444 行、`symbols_argument.rs` 301 行、`drawing_symbol_arguments.rs` 375 行、`SymbolsPanel.tsx` 328 行、`symbols.ts` 253 行、`argument-extras-grammar.ts` 493 行、`drawing-symbols-panel.test.ts` 722 行；`app_drawing_detail.rs` 998 行、`argument-commands.ts` 999 行、`mechanical-help-center.test.ts` 989 行未动；无渲染/像素验证。`plugins/ai-agent` 本地提交（`7972997`/`b8de27e`/`948b5d3`/`1d2056c`/`fdbfe9b`/`fba61ff`/`084d1c7`/`b70ad82`）仍未推送，推送前必须先在 `yacr-ai-agent` 远端发布。
