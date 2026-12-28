# 机械设计域 UI / 能力复刻第 292 轮验收（2026-12-28）

本轮 1 条前端 lane：`drawingannotate`（Drawing 页签注释面板补入“图纸注释”与“零件序号”两个真实工具按钮，分别打开 Note 面板与 Symbols 面板 Balloon 工具区；复用既有 action token）；主控验证前端测试/构建/门禁。

## 1. 合入提交

| 提交 | 内容 |
|---|---|
| `a3b7f1b33` | **Drawing 注释按钮**（5 文件）：`ribbon.ts` 588→**595**（DRAWING_ANNOTATE 11→13 行，`mechanical.drawing_note` labelKey draw.kind.drawnote/icon pencil/action drawingNote；`mechanical.drawing_balloon` labelKey draw.kind.balloon/icon circle/action drawingBalloon，位于 center_line 后、drawing_symbols 前）；新 `mechanical-drawing-annotate-buttons.test.ts` **210**（4 项）；`mechanical-markup-layout-tabs.test.ts` **656** 仅同步 Help 两条首见 id/category（Markup→Drawing），counts 不变；`AGENTS.md`。 |
| 本轮验证 | 本文件 + lane 验证文档；无 Rust/i18n 键数改动；前端测试/构建/门禁全通过。 |

## 2. 本轮用户可见变化

- Drawing 页签的注释面板现在有 **图纸注释** 与 **零件序号** 两个按钮：前者打开 Note 面板（X/Y、文本、边框、对齐、内边距、样式并派发 `DRAWNOTE`），后者打开 Symbols 面板的 **Balloon 工具区**（入口从 Markup 页签也可达）；两按钮与“工程图符号”总入口一起覆盖官方 Drawing 注释工具的直接入口。

## 3. 主控验证（2026-12-28，Linux 主开发宿主）

```text
(cd apps/desktop-ui && npm test)                                   PASS 6853 passed / 0 failed（含 tsc）
(cd apps/desktop-ui && npm run build)                              PASS（含插件 bundle）
python3 scripts/check-i18n.py                                      PASS 11127 keys, 2 catalogs
python3 scripts/check-file-size.py                                 PASS 7594 files, limit 1000
python3 scripts/check-file-naming.py                               PASS
python3 scripts/check-command-docs.py                              PASS 0 mismatches
python3 scripts/check-architecture.py                              PASS 42 packages
```

未运行：Rust 测试/clippy/fmt/check（本轮无 Rust 改动，沿用 r291 的 cad-app 5671 / cad-ui-core 1662 / clippy 基线）；其他 crate 全量；`cargo test --workspace --locked`；web/wasm 构建；其它平台交叉编译；真实 GPU、物理显示器、OS 键鼠验收 NOT RUN。

## 4. 证据边界

本轮“通过”为 Linux 主开发宿主的前端测试/构建（含 tsc）与门禁；不能推广为真实 GPU、真机、物理输入或其它平台验收。子智能体未运行任何测试或构建，lane 文档的 NOT RUN 记录保持（主控验证节已追加）。本轮无新增命令名（新命令 ID 计数保持 **36/100**；能力计数 298 → **299**：Drawing 注释 Note/Balloon 按钮）；`.ymodel` minor 保持 **101**；无 schema/i18n 变更（11127）。

边界：两按钮复用既有 shell action token（`drawingNote` 打开 `drawing.note_panel`；`drawingBalloon` 打开 `drawing.symbols` 并请求 balloon 工具区）；面板自身逻辑/命令派发不变；无新 command/action/i18n 键；Help 首见 token 从 Markup 移到 Drawing（因 Drawing 先于 Markup 遍历），条目/类别之外增加？`drawingNote` 首见 id `mechanical.drawing_note`、`drawingBalloon` 首见 id `mechanical.drawing_balloon`，category 均 `mechanical.tab.drawing`；entries 仍 180、explicit 38、candidates 142、visible 48、hidden 132、backed 10；Markup 两行仍持有同 token；`ribbon.ts` 595、`mechanical-markup-layout-tabs.test.ts` 656、`mechanical-drawing-annotate-buttons.test.ts` 210；本轮无截图。
