# 机械设计域 UI / 能力复刻第 276 轮验收（2026-12-28）

本轮 2 条并行 lane：`balloonsize`（`BALLOON SIZE TIGHT|<mm>` + SymbolsPanel/前端/解析）与 `payloadsplit`（`command_payload.rs` 1000 行拆为 33 行 + `command_payload_types.rs` 642 行，纯重构）；worktree 隔离、分别提交，主控合并、修复测试 fixture/clippy/fmt 并验收。

## 1. 合入提交

| 提交 | 内容 |
|---|---|
| `7c02272cb` | **BALLOON SIZE**（38 文件）：`symbols_argument.rs` 337 行解析 SIZE；`app_drawing_symbols_balloon.rs` 532 行统一半径（Fixed mm/2、Tight 按 item 位数、默认 5.0）；`app_drawing_symbols.rs` 976 行；`symbols.ts` 269 行第 7 参；`SymbolsPanel.tsx` 347 行新增“气泡大小”输入；`argument-extras-grammar.ts` 520 行；i18n +1 → **11123**；新测试 host 624 + ui-core 169 + 前端 131 行；旧测试补 `size: None`/12 个总计 11123；`AGENTS.md`。 |
| `5f0abaf3b` | **CommandPayload 拆分**（3 文件）：`command_payload.rs` 1000→**33 行**；新 `command_payload/command_payload_types.rs` **642 行**（enum 整体迁移，`pub use` 保持路径/字段/顺序/行为；428 条非文档行逐字相等）。 |
| 主控修复 | `balloon_size.rs` fixture 补 4 条模型 LINE（MAKEDRAWING 需 drawable geometry）；删除未用 `LEADER_ORDER`（clippy dead_code）；`cargo fmt --all` 格式化 `app_drawing_symbols_balloon.rs`/`lib.rs`/`balloon_size.rs`/`tests_commands.rs`；lane 文档追加主控验证节。 |
| 本轮验证 | 本文件 + 两条 lane 验证文档；本轮无截图（SymbolsPanel 新输入为文本级验证）。 |

## 2. 本轮用户可见变化

- 气泡（`BALLOON`）新增可选尺寸：`SIZE 12.5` 使用 12.5 mm 外形直径（半径 6.25），`SIZE TIGHT` 按编号位数自动适配
  （1 位 2.5 mm、2 位 3.1 mm、3 位 4.15 mm、4 位 5.2 mm 半径）；默认仍 5 mm（`SIZE 10` 与不写等效）。
  所有轮廓形状与引线落点随新半径缩放；无边框（None）/下划线（Underline）接受校验但不改变文本几何。
  符号面板新增“气泡大小（TIGHT 或 mm，可选）”输入。

## 3. 主控验证（2026-12-28，Linux 主开发宿主）

```text
cargo check -p cad-app -p cad-ui-core --all-targets --locked       PASS
cargo test -p cad-app --lib balloon --locked                       PASS 51 passed
cargo test -p cad-ui-core --lib balloon --locked                   PASS 6 passed
cargo test -p cad-app --lib --locked                               PASS 5590 passed / 0 failed / 3 ignored
cargo test -p cad-ui-core --lib --locked                           PASS 1657 passed / 0 failed / 1 ignored
cargo clippy -p cad-domain -p cad-db -p cad-store-zip -p cad-app -p cad-ui-core -p cad-host -p cad-constraint -p cad-connector-acadrust -p cad-kernel-solidcore -p cad-cli-tools --all-targets --locked -- -D warnings PASS
cargo fmt --all -- --check                                         PASS
(cd apps/desktop-ui && npm test)                                   PASS 6832 passed / 0 failed（含 tsc）
(cd apps/desktop-ui && npm run build)                              PASS（含插件 bundle）
python3 scripts/check-i18n.py                                      PASS 11123 keys, 2 catalogs
python3 scripts/check-file-size.py                                 PASS 7558 files, limit 1000
python3 scripts/check-file-naming.py                               PASS
python3 scripts/check-command-docs.py                              PASS 0 mismatches
python3 scripts/check-architecture.py                              PASS 42 packages
```

未运行：其他 crate 全量（沿用上一轮 clippy/各基线）；`cargo test --workspace --locked`；web/wasm 构建；其它平台交叉编译；`cargo build -p app-linux`/宿主探针截图；真实 GPU、物理显示器、OS 键鼠验收 NOT RUN。

## 4. 证据边界

本轮“通过”为 Linux 主开发宿主的 Rust 库测试、10-crate clippy、fmt、前端测试/构建与门禁；不能推广为真实 GPU、真机、物理输入或其它平台验收。子智能体未运行任何测试或构建，lane 文档的 NOT RUN 记录保持（主控验证节已追加）。本轮无新增命令名（新命令 ID 计数保持 **36/100**；能力计数 283 → **284**：BALLOON SIZE；payload 拆分是结构整理）；`.ymodel` minor 保持 **99**；无 schema 变更；i18n 11122 → **11123**。

边界：`SIZE` 关键字大小写不敏感、与 LEADER/SHAPE 任意顺序、各至多一次；值 `TIGHT`（大小写不敏感）或有限数 `0<size<=1000`（mm=外形直径）；非法值 `drawing.balloon_size`，缺值/重复/未知 token 沿用 `drawing.balloon_argument` 旧文案（不含 `[SIZE ...]`）；无 SIZE 与 `SIZE 10` 几何/诊断逐字旧；`TIGHT` 半径按 item 十进制位数（1/2/3/4+ 位 = 2.5/3.1/4.15/5.2，文本高度固定 3.0 mm，超 4 位按位数继续增长）；固定尺寸=直径/2；所有轮廓形状与 leader rim 随 R 缩放，顶点/对象顺序/draw_order 不变；NONE/UNDERLINE 接受并校验 SIZE 但几何/诊断/rim 不变；有 SIZE 的轮廓诊断写实际 R（1e-9 取整），无 SIZE 圆消息逐字不变；`balloonCommand` 第 7 位置可选参数（空省略，tight→`SIZE TIGHT`，有限数→`SIZE <number>`，非法/hex→null）；SymbolsPanel 输入默认空；`command_payload.rs` 1000→33 + `command_payload_types.rs` 642（enum 整体迁移、doc 注释软换行，428 条非文档行逐字相等）；`app_drawing_symbols.rs` **976 行**（逼近 1000）、`app_drawing_symbols_balloon.rs` 532、`symbols_argument.rs` 337、`command_payload/symbols.rs` 231、`symbols.ts` 269、`SymbolsPanel.tsx` 347、`argument-extras-grammar.ts` 520；`balloon_size.rs` 624、`balloon_size_arguments.rs` 169、`mechanical-balloon-size.test.ts` 131；未做 DOM/像素截图验证（SymbolsPanel 新输入无真实截图）。
