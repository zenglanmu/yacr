# 机械设计域 UI / 能力复刻第 256 轮验收（2026-12-28）

本轮 1 条 lane（`notepanelangle`，前端 + i18n：Drawing Note 面板增加“旋转角度（度，可选）”输入；worktree 隔离，完成后清理），主控合并、修复 en hint 触发旧词扫描并验收。

## 1. 合入提交

| 提交 | 内容 |
|---|---|
| （cherry-pick `0275f941f`） | **Note 面板旋转输入**（13 文件）：`note.ts` 52 行 `drawNoteCommand` 第 8 参 angle（空/0 省略、有限规范化、HEIGHT 后文本前）；`NotePanel.tsx` 95 行新增 angle state/输入/第 8 参；i18n +1 键 `drawing.note_panel.angle`（11104→11105），hint/invalid 文案更新；`drawing-note.test.ts` 311 行、`drawing-domain.test.ts` 436 行；5 总计测试同步；`AGENTS.md`。 |
| 主控修复 | 前端测试 `id-join-layiso-catalog.test.ts` 旧词扫描因新 en hint `only the note text (the command line` 假阳性 → en hint 改 `rotates the note text (...); the border and leader stay unrotated.`；`npm test` 6763 passed、`npm run build` OK；lane 验证文档追加修正节。 |
| 本轮验证 | 本文件 + `docs/validation-mechanical-ui-r256-notepanelangle.md`；本轮无布局 CSS 变化，未新增截图探针。 |

## 2. 本轮用户可见变化

- Drawing 托盘的“注释”（Note）面板在“文字高度”下方新增“旋转角度（度，可选）”输入：留空或 0 不旋转；
  填任意有限角度（如 30、-45）后点“添加”会把旋转角度随 `DRAWNOTE ... ANGLE <deg>` 写入，注释文字按
  该角度旋转（边框、引线保持轴对齐）。非法角度由面板通用错误提示且不派发；命令行 `ANGLE` 选项同步保留。

## 3. 主控验证（2026-12-28，Linux 主开发宿主）

```text
(cd apps/desktop-ui && npm test)                     PASS 6763 passed / 0 failed（含 tsc）
(cd apps/desktop-ui && npm run build)                PASS（含插件 bundle）
python3 scripts/check-i18n.py                        PASS 11105 keys, 2 catalogs
python3 scripts/check-file-size.py                   PASS 7499 files, limit 1000
python3 scripts/check-file-naming.py                 PASS
python3 scripts/check-command-docs.py                PASS 0 mismatches
python3 scripts/check-architecture.py                PASS 42 packages
```

未运行：Rust `cargo check/test/clippy/fmt`（本轮无 Rust 改动，沿用上一轮 `cad-app --lib` 5477 / `cad-ui-core --lib` 1614 等基线）；`cargo build -p app-linux`/宿主探针截图（前端已构建，未重建宿主；UI 观感 NOT VERIFIED）；`cargo test --workspace --locked` 全量；web/wasm 构建；其它平台交叉编译。

## 4. 证据边界

本轮“通过”为 Linux 主开发宿主的前端测试（含 tsc）、桌面 UI 构建与门禁；不能推广为真实 GPU、真机、物理输入或其它平台验收。子智能体未运行任何测试或构建，lane 文档的 NOT RUN 记录保持（主控修正节已追加）。本轮无新增命令名（新命令 ID 计数保持 **36/100**；能力计数 259 → **260**）；`.ymodel` minor 保持 **98**；无 schema 变更。

边界：angle 输入只影响命令行组合，非法角度提示为通用 `drawing.note_panel.invalid`（无 per-field aria-invalid，与 height 一致）；`String(Number(...))` 规范化（极大数可能以指数形式输出，宿主 f64 可解析；`-0`→`0`；数值 0 输出 `ANGLE 0` 宿主等同未给）；面板未新增独立角度错误键；`note.ts` 52 行、`NotePanel.tsx` 95 行、`drawing-note.test.ts` 311 行、`drawing-domain.test.ts` 436 行；无渲染/像素验证。
