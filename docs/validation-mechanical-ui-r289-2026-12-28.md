# 机械设计域 UI / 能力复刻第 289 轮验收（2026-12-28）

本轮 1 条前端 lane：`drawviewsbuttons`（Drawing 页签新增“剖面视图”“局部视图”两个真实工具按钮，分别打开已有 Section/Detail 面板；面板派发 SECTIONVIEW/DETAILVIEW 真实命令）；主控验证前端测试/构建/门禁。

## 1. 合入提交

| 提交 | 内容 |
|---|---|
| `0ddd70763` | **Drawing 剖面/局部视图按钮**（10 文件）：`ribbon/actions.ts` 397→**423**（新增 drawingSection/drawingDetail）；`panel-actions.ts` 175→**183**（focus drawing.section_panel/drawing.detail_panel）；`ribbon.ts` 582→**588**（DRAWING_VIEWS 11→**13**，两行位于 standard_3_view 后、view_palette 前：`mechanical.section_view` labelKey draw.kind.sectionview/icon cut/action drawingSection；`mechanical.detail_view` labelKey draw.kind.detailview/icon zoomIn/action drawingDetail）；新 `mechanical-drawing-views-buttons.test.ts` **177**（5 项）；Help 测试 entries 178→**180**、candidates 140→**142**、hidden 130→**132**、explicit 38/backed 10/visible 48 不变；`AGENTS.md`。 |
| 本轮验证 | 本文件 + lane 验证文档；无 Rust/i18n 键数改动；前端测试/构建/门禁全通过。 |

## 2. 本轮用户可见变化

- Drawing 页签现在有 **剖面视图** 与 **局部视图** 两个工具按钮：点击分别打开已有的 **Section 面板**（切线坐标、角度、剖面线缩放/图案、视图比例并派发 `SECTIONVIEW`）与 **Detail 面板**（圆/矩形/多边形/椭圆边界与比例并派发 `DETAILVIEW`）；`SECTIONVIEW`/`DETAILVIEW` 命令行仍可直接使用。此前两个面板没有入口，本轮补齐后与官方“点击工具打开其属性面板”一致。

## 3. 主控验证（2026-12-28，Linux 主开发宿主）

```text
(cd apps/desktop-ui && npm test)                                   PASS 6849 passed / 0 failed（含 tsc）
(cd apps/desktop-ui && npm run build)                              PASS（含插件 bundle）
python3 scripts/check-i18n.py                                      PASS 11127 keys, 2 catalogs
python3 scripts/check-file-size.py                                 PASS 7587 files, limit 1000
python3 scripts/check-file-naming.py                               PASS
python3 scripts/check-command-docs.py                              PASS 0 mismatches
python3 scripts/check-architecture.py                              PASS 42 packages
```

未运行：Rust 测试/clippy/fmt/check（本轮无 Rust 改动，沿用 r288 的 cad-app 5656 / cad-ui-core 1662 / clippy 基线）；其他 crate 全量；`cargo test --workspace --locked`；web/wasm 构建；其它平台交叉编译；真实 GPU、物理显示器、OS 键鼠验收 NOT RUN。

## 4. 证据边界

本轮“通过”为 Linux 主开发宿主的前端测试/构建（含 tsc）与门禁；不能推广为真实 GPU、真机、物理输入或其它平台验收。子智能体未运行任何测试或构建，lane 文档的 NOT RUN 记录保持（主控验证节已追加）。本轮无新增命令名（新命令 ID 计数保持 **36/100**；能力计数 295 → **296**：Drawing 剖面/局部视图按钮）；`.ymodel` minor 保持 **101**；无 schema/i18n 变更（11127）。

边界：两按钮为 shell action（`drawingSection`/`drawingDetail`），只 `focusTrayPanel('drawing.section_panel')`/`focusTrayPanel('drawing.detail_panel')`，不派发命令；面板已有提交逻辑不变（Section 面板含剖面线图案下拉与角度/缩放/视图比例；Detail 面板含圆/矩形/多边形/椭圆/比例）；`SECTIONVIEW`/`DETAILVIEW` 仍在命令目录与命令行可用；两行位置在 standard_3_view 后、view_palette 前；Help 条目 178→180（新增 drawingSection/drawingDetail 两个 action token，各自 labelKey+hintKey 约定，hint 键在双语言 catalog 不存在→隐藏候选），candidates 140→142、hidden 130→132、explicit 38/backed 10/visible 48 不变；`ribbon.ts` 588、`actions.ts` 423、`panel-actions.ts` 183、`mechanical-drawing-views-buttons.test.ts` 177；本轮无截图；Section 面板图案下拉/Detail 面板 UI 仍无截图。
