# 机械设计域 UI / 能力复刻第 235 轮验收（2026-12-28）

本轮 1 条 lane（`balloonshape2`，Rust + 前端 + i18n：`BALLOON` 增加 `DIAMOND`/`FLAG` 形状；worktree 隔离，完成后清理），主控合并、fmt、修复 clippy 并验收。

## 1. 合入提交

| 提交 | 内容 |
|---|---|
| （cherry-pick `ff9848250`） | **BALLOON DIAMOND/FLAG**（20 文件）：`BalloonShape` + Diamond/Flag；`outline_vertices` 菱形 4 顶点/旗形 5 顶点燕尾；`polygon_ray_rim` 通用射线-多边形 rim（既有形状公式保留）；对象数 Diamond 5/8、Flag 6/9；诊断 `paper diamond/flag outline`；语法/前端 `BALLOON_SHAPES` 6 项与 SymbolsPanel 选项；i18n +2 键（11091→11093）；测试 `balloon_shape.rs` 582 行 10 项、cad-ui-core 语法矩阵、前端 panel/domain/键数同步；`AGENTS.md` 更新。 |
| 主控修复 | `cargo fmt --all`（`app_drawing_symbols_balloon.rs`/`balloon_shape.rs`）；clippy `-D warnings` 发现 `polygon_ray_rim` 的 `collapsible_if` 与 `manual_range_contains`，改为单条件 `(-EPSILON..=1.0 + EPSILON).contains(&s)` 后通过。 |
| 本轮验证 | 本文件 + `docs/validation-mechanical-ui-r235-balloonshape2.md`；本轮无截图探针（几何/消息由测试钉住）。 |

## 2. 本轮用户可见变化

- 工程图“符号”面板的气泡标注形状下拉新增“菱形”“旗形”（共 6 种：圆形/方形/三角形/六边形/菱形/旗形）；
  命令行 `BALLOON ... SHAPE DIAMOND|FLAG` 可用：菱形为半径 5mm 的四顶点轮廓（上下左右四尖点），旗形为
  5 条线组成的右侧燕尾凹口旗面（顶点 `(x−R,y−R)→(x+R,y−R)→(x+0.55R,y)→(x+R,y+R)→(x−R,y+R)`）；文字仍居中；
  引线起点精确落在轮廓边（旗形含内凹处最近交点）；仍为静态标注，不关联 BOM、无符号库。

## 3. 主控验证（2026-12-28，Linux 主开发宿主）

```text
cargo check -p cad-app -p cad-ui-core --all-targets --locked        PASS
cargo test -p cad-ui-core --lib balloon --locked                    PASS 2 passed
cargo test -p cad-app --lib balloon --locked                        PASS 15 passed
cargo test -p cad-app --lib symbol --locked                         PASS 22 passed
cargo test -p cad-app --lib --locked                                PASS 5385 passed / 0 failed / 3 ignored
cargo test -p cad-ui-core --lib --locked                            PASS 1611 passed / 0 failed / 1 ignored
cargo clippy -p cad-domain -p cad-db -p cad-store-zip -p cad-app -p cad-ui-core -p cad-host -p cad-constraint -p cad-connector-acadrust -p cad-kernel-solidcore -p cad-cli-tools --all-targets --locked -- -D warnings PASS
cargo fmt --all -- --check                                          PASS
(cd apps/desktop-ui && npm test)                                    PASS 6758 passed / 0 failed（含 tsc）
(cd apps/desktop-ui && npm run build)                               PASS
python3 scripts/check-i18n.py                                       PASS 11093 keys, 2 catalogs
python3 scripts/check-file-size.py                                  PASS 7482 files, limit 1000
python3 scripts/check-file-naming.py                                PASS
python3 scripts/check-command-docs.py                               PASS 0 mismatches
python3 scripts/check-architecture.py                               PASS 42 packages
```

未运行：Rust 其他 crate 全量（本轮无改动，沿用上一轮 403/608/72/712/744 等基线）；`cargo build -p app-linux`/宿主探针截图（前端已构建，未重建宿主，UI 观感 NOT VERIFIED）；`cargo test --workspace --locked` 全量；全量 clippy；web/wasm 构建；其它平台交叉编译；真实 GPU / 物理显示器 / OS 键鼠验收。

## 4. 证据边界

本轮“通过”为 Linux 主开发宿主的 Rust 库测试、10-crate clippy、fmt、门禁与前端测试/构建；不能推广为真实 GPU、真机、物理输入或其它平台验收。子智能体未运行任何测试或构建，lane 文档的 NOT RUN 记录保持。本轮无新增命令名（新命令 ID 计数保持 **36/100**；能力计数 240 → **241**）；`.ymodel` minor 保持 **98**；无 schema 变更。

边界：菱形/旗形为静态纸张轮廓（不关联 BOM/无符号库/不关联更新）；旗形凹点在 `(x+0.55R,y)`，外角在 `(±R,±R)` 非圆内接；`polygon_ray_rim` 用绝对容差 1e-12，过顶点时相邻边同 t 取最小正 t；Circle 及 Square/Triangle/Hexagon 几何/rim/消息/对象数逐字不变；`SYMBOLS` 面板为可剥离 TS 常量数组；`app_drawing_symbols_balloon.rs` 259 行、`command_payload/symbols.rs` 150 行、`app_drawing_symbols.rs` 954 行、`balloon_shape.rs` 582 行、`symbols_argument.rs` 305 行、`drawing_symbol_arguments.rs` 384 行、`argument-extras-grammar.ts` 493 行、`symbols.ts` 253 行、`SymbolsPanel.tsx` 330 行、`drawing-symbols-panel.test.ts` 736 行、`drawing-domain.test.ts` 379 行；`app_drawing_detail.rs` 998 行、`argument-commands.ts` 999 行、`mechanical-help-center.test.ts` 989 行、`mechanical-hole.test.ts` 992 行未动；无渲染/像素验证。
