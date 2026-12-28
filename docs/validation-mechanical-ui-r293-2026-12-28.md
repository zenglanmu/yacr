# 机械设计域 UI / 能力复刻第 293 轮验收（2026-12-28）

本轮 1 条前端 lane：`drawingannotate2`（Drawing 页签注释面板补齐基准要素、几何公差、表面粗糙度、孔标注、焊接符号五个真实工具按钮，分别打开 Symbols 面板对应工具区；复用既有 action token）；主控修复 Help fallback 可见 hint 行列表并验证前端/构建/门禁。

## 1. 合入提交

| 提交 | 内容 |
|---|---|
| `7240a09dd` | **Drawing 注释符号按钮**（5 文件）：`ribbon.ts` 595→**603**（DRAWING_ANNOTATE 13→**18** 行，8 action/10 command，5 行位于 drawing_balloon 后、drawing_symbols 前）；`mechanical-drawing-annotate-buttons.test.ts` 210→**330**；`mechanical-markup-layout-tabs.test.ts` **656** 仅 Help 首见 5 条 id/category 同步（Markup→Drawing）；`AGENTS.md`；新 lane 验证文档。 |
| 主控修复 | `mechanical-help-center-fallback.test.ts` 精确可见 hint 行列表同步（`action:drawingWeldSymbol` 移到 `command:DRAWMODELITEMS` 后）；`cargo` 无改动。 |
| 本轮验证 | 本文件 + lane 验证文档；前端测试/构建/门禁全通过。 |

## 2. 本轮用户可见变化

- Drawing 页签的注释面板现含八个独立工具按钮（图纸注释、零件序号、基准要素、几何公差、表面粗糙度、孔标注、焊接符号、工程图符号总入口）；五个新按钮点击即打开 Symbols 面板对应工具区，与 Markup 页签入口一致，补全官方 Drawing 注释工具的快捷入口。

## 3. 主控验证（2026-12-28，Linux 主开发宿主）

```text
(cd apps/desktop-ui && npm test)                                   PASS 6853 passed / 0 failed（含 tsc；fallback 列表修复后）
(cd apps/desktop-ui && npm run build)                              PASS（含插件 bundle）
python3 scripts/check-i18n.py                                      PASS 11127 keys, 2 catalogs
python3 scripts/check-file-size.py                                 PASS 7594 files, limit 1000
python3 scripts/check-file-naming.py                               PASS
python3 scripts/check-command-docs.py                              PASS 0 mismatches
python3 scripts/check-architecture.py                              PASS 42 packages
```

未运行：Rust 测试/clippy/fmt/check（本轮无 Rust 改动，沿用 r291 的 cad-app 5671 / cad-ui-core 1662 / clippy 基线）；其他 crate 全量；`cargo test --workspace --locked`；web/wasm 构建；其它平台交叉编译；真实 GPU、物理显示器、OS 键鼠验收 NOT RUN。

## 4. 证据边界

本轮“通过”为 Linux 主开发宿主的前端测试/构建（含 tsc）与门禁；不能推广为真实 GPU、真机、物理输入或其它平台验收。子智能体未运行任何测试或构建，lane 文档的 NOT RUN 记录保持（主控验证节已追加）。本轮无新增命令名（新命令 ID 计数保持 **36/100**；能力计数 299 → **300**：Drawing 注释五符号按钮）；`.ymodel` minor 保持 **101**；无 schema/i18n 变更（11127）。

边界：五按钮复用既有 shell action token，只设置 drawingSymbolTool 并 focus `drawing.symbols`，面板自身参数/命令派发不变；weld 行保留 hintKey `drawing.item.weld_symbol.hint`，其余四行无 hintKey（对应 .hint 目录不存在）；无新 command/action/i18n；Help 首见 token 从 Markup 移到 Drawing（Drawing 先遍历），首见 id 分别为 mechanical.drawing_datum_feature/drawing_geom_tol/drawing_surface_finish/drawing_hole_callout/drawing_weld_symbol，category 均 mechanical.tab.drawing；Help 计数不变：entries 180、explicit 38、candidates 142、backed 10、visible 48、hidden 132；fallback 测试可见 hint 行精确列表把 `action:drawingWeldSymbol` 移到 `command:DRAWMODELITEMS` 后（Drawing 顺序；Markup 行仍同 token 不重复）；`ribbon.ts` 603、`mechanical-drawing-annotate-buttons.test.ts` 330、`mechanical-markup-layout-tabs.test.ts` 656；本轮无截图。
