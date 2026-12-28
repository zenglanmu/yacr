# 机械设计域 UI / 能力复刻第 284 轮验收（2026-12-28）

本轮 1 条前端 lane（`symboltool`：Markup 六个符号按钮分别打开 Symbols 面板的对应工具区并只显示该工具；总“工程图符号”显示全部六类）+ 主控真实宿主“零件序号 → 仅 Balloon 区”截图证据。

## 1. 合入提交

| 提交 | 内容 |
|---|---|
| `7c9051890` | **符号工具区分发**（14 文件）：新 `domains/drawing/symbol-tool.ts` **72 行**（纯 store）；`ribbon/actions.ts` 397→**409**（六个新 action）；`chrome/panel-actions.ts` 142→**175**（六动作设置 tool+focus；总 drawingSymbols 清空过滤）；`ribbon.ts` **582**（Markup 六行 action）；`SymbolsPanel.tsx` 347→**393**（六个 `<section data-symbol-tool>` + hidden 过滤 + useSyncExternalStore）；`style.css` +5（display:contents / [hidden]）；`mechanical-markup-layout-tabs.test.ts` 592→**656**；新 `mechanical-symbol-tool.test.ts` **210 行** 6 项；Help 测试计数 172→178、explicit 37→38、candidates 135→140、visible 47→48、hidden 125→130；`AGENTS.md`。 |
| 主控证据 | 重建 debug host（嵌入 r284 dist）→ `scripts/capture-full.sh --no-build` + Weston headless，probe 点 Markup → 零件序号，读回 balloon section 可见/其余五节 hidden、可见标签仅序号项目/形状/引线/气泡大小、error=no error；截图 1600×931 / 152898 bytes。 |
| 本轮验证 | 本文件 + lane 验证文档；无 Rust/i18n 键数改动；前端测试/构建/门禁全通过。 |

## 2. 本轮用户可见变化

- Markup 页签的“零件序号/基准要素/几何公差/表面粗糙度/孔标注/焊接符号”六个按钮现在分别打开 **Symbols 面板的对应工具区**（只显示该工具字段，与官方点击工具打开其属性面板一致）；点击“工程图符号”总按钮仍显示全部六类工具。面板的提示、共享 X/Y 坐标与错误提示保持显示。

## 3. 主控验证（2026-12-28，Linux 主开发宿主）

```text
(cd apps/desktop-ui && npm test)                                   PASS 6840 passed / 0 failed（含 tsc）
(cd apps/desktop-ui && npm run build)                              PASS（含插件 bundle）
python3 scripts/check-i18n.py                                      PASS 11123 keys, 2 catalogs
python3 scripts/check-file-size.py                                 PASS 7571 files, limit 1000
python3 scripts/check-file-naming.py                               PASS
python3 scripts/check-command-docs.py                              PASS 0 mismatches
python3 scripts/check-architecture.py                              PASS 42 packages
# 真实宿主截图证据（项目工具，Weston headless 1600×1000，CPU adapter）
scripts/capture-full.sh --dwg docs/evidence/mechanical-ui-r96-2026-12-26/drawing-mechanical.ymodel \
  --out docs/evidence/mechanical-ui-r284-2026-12-29/r284-balloon-tool.png --at 22 --timeout 900 --no-build
PASS  r284-balloon-tool.png 1600×931 / 152898 bytes（balloonButton=true；sections balloon hidden=false、其余五个 hidden=true；可见 labels 仅 Balloon 字段；error=no error）
```

未运行：Rust 测试/clippy/fmt/check（本轮无 Rust 改动，沿用 r283 的 cad-app 5611 / cad-ui-core 1657 / clippy 基线）；其他 crate 全量；`cargo test --workspace --locked`；web/wasm 构建；其它平台交叉编译；真实 GPU、物理显示器、OS 键鼠验收 NOT RUN。

## 4. 证据边界

本轮“通过”为 Linux 主开发宿主的前端测试/构建（含 tsc）、门禁与项目截图基础设施采集的真实宿主截图（Weston headless + CPU adapter，WebView 真实 IPC/DOM 读回）；不能推广为真实 GPU、真机、物理输入或其它平台验收。子智能体未运行任何测试或构建，lane 文档的 NOT RUN 记录保持（主控验证节已追加）。截图仅证明 Markup → 零件序号 只显示 Balloon 工具区（经模型查看确认），不作逐像素/性能结论。本轮无新增命令名（新命令 ID 计数保持 **36/100**；能力计数 290 → **291**：Symbols 工具分区分发）；`.ymodel` minor 保持 **99**；无 schema/i18n 变更（11123）。

边界：`DrawingSymbolTool` 六个 id 与 slot；`SymbolsPanel` 用 `hidden`（CSS `display: contents`/`[hidden]{display:none}`）保留全部 DOM 仅显示当前节，隐藏节字段仍存在于 DOM（probe `hasDatumControl=true` 即此因；可见 labels 只返回 balloon 字段）；总 `drawingSymbols` 清空工具过滤并显示全部六类；从托盘直接二次进入 Symbols 时保留上次请求工具（lane 记录）；未做 DOM 像素对比；Help 条目 172→178（六个新 action token；drawingSymbols/drawingNote/command 集不变），explicit 37→38（仅 weld 显式 hint），candidates 135→140（5 个新候选），backed 10 不变，visible 47→48，hidden 125→130；`SymbolsPanel.tsx` 393、`symbol-tool.ts` 72、`actions.ts` 409、`panel-actions.ts` 175、`ribbon.ts` 582、`style.css` 6201、`mechanical-markup-layout-tabs.test.ts` 656、`mechanical-symbol-tool.test.ts` 210；本轮无 Rust 改动；截图仅覆盖 零件序号 工具区。
