# 机械设计域 UI / 能力复刻第 304 轮验收（2026-12-28）

本轮 1 条前端 lane：`balloonstackui`（为 r303 `BALLOONSTACK` 命令补 Symbols 面板“成组序号”工具区 + Drawing 注释/Markup 页签按钮；字段 X/Y/items/方向/间距/形状/尺寸/引线目标；经唯一 cad_command 漏斗派发真实命令；无后端/命令 ID 改动）；主控验证前端测试/构建/门禁。

## 1. 合入提交

| 提交 | 内容 |
|---|---|
| `a4f269d52`（cherry-pick） | **BALLOONSTACK UI**（34 文件）：`symbols.ts` **381**（新纯函数 `balloonStackCommand`）；`symbol-tool.ts` **77**（`balloon_stack` 第七工具）；`SymbolsPanel.tsx` **498**（新 section 字段/校验/禁用/runCommand）；`ribbon.ts` **605**（Drawing annotate 19 行/Markup 15 行新增成组序号行）；`ribbon/actions.ts` **426**、`panel-actions.ts` **187**；i18n +10 键 11128→**11138**；Help entries 180→**181**、candidates 142→**143**、hidden 132→**133**；新 `mechanical-balloon-stack-ui.test.ts` **408**（10 项）；旧测试 18 文件 45 处 i18n 及 ribbon/help/symbol 计数同步；`AGENTS.md`。 |
| 本轮验证 | 本文件 + lane 验证文档；前端测试/构建/门禁全通过；无 Rust/i18n 之外后端改动；无截图。 |

## 2. 本轮用户可见变化

- Symbols 面板新增第七个工具区“成组序号 / Stacked Balloons”：可填起点 X/Y、items（空格或逗号分隔 1..64）、方向（UP/DOWN/LEFT/RIGHT，默认 UP）、间距（默认 2 mm）、形状（14 种，默认 Circle）、尺寸（留空默认/TIGHT/固定 mm）与可选逐项引线目标（每项 2 个数）；有效时点击按钮经既有命令通道派发真实 `BALLOONSTACK`，无效时显示提示并禁用。Drawing 注释面板与 Markup 页签新增“成组序号”按钮，点击打开 Symbols 面板该工具区。

## 3. 主控验证（2026-12-28，Linux 主开发宿主）

```text
(cd apps/desktop-ui && npm test)                                   PASS 6868 passed / 0 failed（含 tsc）
(cd apps/desktop-ui && npm run build)                              PASS（含插件 bundle）
python3 scripts/check-i18n.py                                      PASS 11138 keys, 2 catalogs
python3 scripts/check-file-size.py                                 PASS 7616 files, limit 1000
python3 scripts/check-file-naming.py                               PASS
python3 scripts/check-command-docs.py                              PASS 0 mismatches
python3 scripts/check-architecture.py                              PASS 42 packages
```

未运行：Rust 测试/clippy/fmt/check（本轮无 Rust 改动，沿用 r303 的 cad-app 5758 / cad-ui-core 1674 / clippy 基线）；其他 crate 全量；`cargo test --workspace --locked`；web/wasm 构建；其它平台交叉编译；host 重建/截图；真实 GPU/物理显示器/OS 键鼠验收 NOT RUN。

## 4. 证据边界

本轮“通过”为 Linux 主开发宿主的前端测试/构建（含 tsc）与门禁；不能推广为真实 GPU、真机、物理输入或其它平台验收。子智能体未运行任何测试或构建，lane 文档的 NOT RUN 记录保持（主控验证节已追加）。本轮无新增命令名（新命令 ID 计数保持 **37/100**；能力计数 310 → **311**：BALLOONSTACK 图形入口）；`.ymodel` minor 保持 **101**；无 schema 变更；i18n 键数 11128→**11138**（10 个新字段/按钮键）。

边界：`balloonStackCommand` items 支持逗号/空白文本或数组 1..64、x/y/spacing finite、spacing 0..1000、shape 14 种、size TIGHT/(0,1000]、leaders 恰 2*items 个或留空；CIRCLE/空可选字段省略关键字（与 BALLOON 默认等价）；非法返回 null 并禁用；面板 X/Y 复用顶部共享坐标（与旧六工具一致），成组节无重复 X/Y 字段；Symbols 工具 6→7，Drawing annotate 18→19 行（10 command 不变、8→9 action），Markup 14→15 行（6 command 不变、8→9 action）；Help 首个 Drawing 行新条目 `mechanical.drawing_balloon_stack`（category `mechanical.tab.drawing`、hintKey 候选 `draw.kind.balloonstack.hint` 目录无此键→隐藏），entries 180→181、candidates 142→143、hidden 132→133、explicit 38/backed 10/visible 48 不变；i18n 新增 `drawing.balloon_stack.{items,direction,direction.up/down/left/right,spacing,leader,add,invalid}`；`AGENTS.md` 七符号按钮/成组序号工具区句更新；`SymbolsPanel.tsx` 498、`symbols.ts` 381、`symbol-tool.ts` 77、`ribbon.ts` 605、`ribbon/actions.ts` 426、`panel-actions.ts` 187、`mechanical-balloon-stack-ui.test.ts` 408；本轮无截图；Symbols 成组序号区实际 UI 尚未真实宿主截图。
