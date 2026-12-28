# 机械设计域 UI / 能力复刻第 281 轮验收（2026-12-28）

本轮 1 条前端 lane（`markuppanel`：Markup 页签“图纸注释/零件序号/基准要素/几何公差/表面粗糙度/孔标注/焊接符号”按钮改为打开已有真实 Note / Symbols 托盘面板，新增 `drawingNote` shell action）+ 主控真实宿主 Note 面板截图证据。

## 1. 合入提交

| 提交 | 内容 |
|---|---|
| `07b5ab886` | **Markup 面板路由**（10 文件）：`ribbon/actions.ts` 新增 `drawingNote`；`panel-actions.ts` 新增 `PANEL_ACTIONS.drawingNote`；`ribbon.ts` 580 行 Markup 14 行改造（command 13→6、action 1→8；note→drawingNote；six symbols→drawingSymbols；weld 保留 hint；其余六命令保留）；`mechanical-markup-layout-tabs.test.ts` 592 行（action 行/Help 条目/面板调用新测试）；Help 测试同步 177→172、candidates 140→135、hidden 130→125；`AGENTS.md`；lane 验证文档。 |
| 主控证据 | 重建 debug host（嵌入 r281 dist）→ `scripts/capture-full.sh --no-build` + Weston headless，probe 点 Markup → 图纸注释，读回 `noteButton=true`、`notePanel=true`、`borderChecked=true`、`justifyValue=center`、`paddingValue=2.5`、`shapeValue=circle`、error=no error；截图 1600×931 / 161828 bytes。 |
| 本轮验证 | 本文件 + lane 验证文档；无 Rust/i18n 键数改动；前端测试/构建/门禁全通过。 |

## 2. 本轮用户可见变化

- Markup（标记）页签中，“图纸注释”现在打开 **注释面板**（X/Y、引线目标、文本、字高、旋转角度、文本对齐、内边距、边框、边框样式），由面板派发真实 `DRAWNOTE`；
  “零件序号/基准要素/几何公差/表面粗糙度/孔标注/焊接符号”按钮打开已有的 **Symbols 面板**（面板内提供各工具的坐标/文本/类型并派发真实命令）；
  修订云/修订云特性/智能尺寸/模型项目/中心标记/中心线仍直接派发真实命令。此前这些按钮派发缺参数的裸命令会失败，本轮按官方“工具打开属性面板”的逻辑修正。

## 3. 主控验证（2026-12-28，Linux 主开发宿主）

```text
(cd apps/desktop-ui && npm test)                                   PASS 6834 passed / 0 failed（含 tsc）
(cd apps/desktop-ui && npm run build)                              PASS（含插件 bundle）
python3 scripts/check-i18n.py                                      PASS 11123 keys, 2 catalogs
python3 scripts/check-file-size.py                                 PASS 7564 files, limit 1000
python3 scripts/check-file-naming.py                               PASS
python3 scripts/check-command-docs.py                              PASS 0 mismatches
python3 scripts/check-architecture.py                              PASS 42 packages
# 真实宿主截图证据（项目工具，Weston headless 1600×1000，CPU adapter）
scripts/capture-full.sh --dwg docs/evidence/mechanical-ui-r96-2026-12-26/drawing-mechanical.ymodel \
  --out docs/evidence/mechanical-ui-r281-2026-12-29/r281-note-panel.png --at 24 --timeout 900 --no-build
PASS  r281-note-panel.png 1600×931 / 161828 bytes（日志 noteButton/notePanel/borderChecked=true、justify=center、padding=2.5、shape=circle、error=no error）
```

未运行：Rust 测试/clippy/fmt/check（本轮无 Rust 改动，沿用 r280 的 cad-app 5611 / cad-ui-core 1657 / clippy 基线）；其他 crate 全量；`cargo test --workspace --locked`；web/wasm 构建；其它平台交叉编译；真实 GPU、物理显示器、OS 键鼠验收 NOT RUN。

## 4. 证据边界

本轮“通过”为 Linux 主开发宿主的前端测试/构建（含 tsc）、门禁与项目截图基础设施采集的真实宿主截图（Weston headless + CPU adapter，WebView 真实 IPC/DOM 读回）；不能推广为真实 GPU、真机、物理输入或其它平台验收。子智能体未运行任何测试或构建，lane 文档的 NOT RUN 记录保持（主控验证节已追加）。截图仅证明 Markup → 图纸注释打开 Note 面板、可见字段及联动读回（经模型查看确认），边框样式在可见区下方由读回值确认；不作逐像素/性能结论。本轮无新增命令名（新命令 ID 计数保持 **36/100**；能力计数 288 → **289**：Markup 注释放面板路由）；`.ymodel` minor 保持 **99**；无 schema/i18n 变更（11123）。

边界：`drawingNote` 是新 shell action token，已注册 `SHELL_ACTIONS` 与 `PANEL_ACTIONS`（focus `drawing.note_panel`），不是 Router 命令；六个符号工具共用 Symbols 面板（与 Drawing 页签既有行为一致，用户需在面板选对应工具），命令语法未变；`DRAWNOTE`/`BALLOON` 等仍在 catalog 与 mechanical 所有权表，命令行照常；Markup 行仍 14，command 行仅 REVCLOUD/REVCLOUDPROPERTIES/DRAWSMARTDIM/DRAWMODELITEMS/CENTERMARK/CENTERLINE，action 行 8；Help Center 条目 177→172（移除 BALLOON/DATUMFEATURE/GEOMTOL/SURFACEFINISH/HOLECALLOUT 5 个 command + DRAWNOTE command→drawingNote action 净 0 + WELDSYMBOL 仍由 Drawing 行产生）；candidates 140→135、hidden 130→125、explicit 37/backed 10/visible 47 不变；`mechanical-markup-layout-tabs.test.ts` 592、`ribbon.ts` 580、`actions.ts` 397、`panel-actions.ts` 142；本轮无 Rust 改动；截图仅覆盖 Markup → Note 面板；符号面板面板截图已有 r277。
