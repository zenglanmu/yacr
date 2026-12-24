# 机械设计域 UI 复刻第 19 轮 View Palette 布局（2026-12-25）

本轮只改 `ViewPaletteBody` 的视觉布局与样式，不改真实命令、数据读取、IPC、存储或 i18n。
标准视图区从单列 `sw-tree` 列表改为 **2 列紧凑图标瓦片网格**，提示句改为官方
`taskpane-view-palette-content.png` 风格的黄色提示条；导入源视图区保持原有真实行与命令。

## 1. 合入提交

| 提交 | 内容 |
|---|---|
| `319dabe56` | View Palette 两列瓦片网格 + 黄色提示条：新增本地作用域样式表 `drawing-view-palette.css`，`ViewPalette.tsx` 改为 `drawing-view-palette__views`/`__view`/`__tile`/`__thumb`/`__label` 结构；hint 增加 `drawing-view-palette__hint`，黄底 `#ffff80`、21px 条；no_sheet 保留条件渲染与 `drawing-view-palette__no-sheet`；源视图区改为独立 `section` 并保留 `sw-tree` 行、`sourceViewCommand` 与空状态。新增 `drawing-view-palette.test.ts` 静态契约，`view-palette.test.ts` 增加 6 项顺序/labelKey/icon 纯模型断言。 |

## 2. 布局与行为边界

- **标准视图**：仍按 `VIEW_PALETTE_ITEMS` 原顺序渲染 6 个 `DRAWVIEW` 命令（FRONT / RIGHT /
  LEFT / BACK / BOTTOM / STANDARD），每个瓦片保留 `drawing-sheets__select`、`disabled={!canInsert}`
  与 `run(item.command)`。图标放在白色预览井内（复用既有 icon，不伪造位图缩略图），标签
  两行截断。
- **提示条**：`drawing.view_palette.hint` 复用既有 key，新增的 `__hint` 样式只在
  `.drawing-view-palette` 作用域下生效（`background: #ffff80`、`min-height: 21px`），不改
  其它面板的 `.concept-panel__hint`。
- **非图纸状态**：`no_sheet` 仍在非 paper 空间渲染，位于 hint 之前；标准视图按钮仍全部
  disabled。
- **源视图**：`sourceSurfacesOf(...).filter(kind === 'view')`、`sourceViewCommand(row)`、
  informational 行（`command === null`）、空状态 `source_empty` 与 `source_hint` 均未改；
  仅增加标题分隔与 `section` 包裹。
- **容器适配**：网格 `repeat(2, minmax(0, 1fr))`，瓦片/标签 `min-width: 0`，根节点
  `max-width: 100%`，适配左侧 250px 托盘与 Task Pane 350px 抽屉；未改 Workspace/TaskPane
  停靠。
- **未新增**：i18n key（两本目录仍只有 6 个 `drawing.view_palette.*` key）、命令、IPC、存储；
  `ViewPalette.tsx` 仍只有一次 `cad_command` invoke。

## 3. 测试契约（本轮编写、由主控运行）

新增/更新的测试均为静态源码检查或纯模型断言，不含 DOM/浏览器：

```bash
(cd apps/desktop-ui && node --test test/view-palette.test.ts test/drawing-view-palette.test.ts)
```

覆盖：6 项命令/顺序/labelKey/icon 快照；网格 class/结构；黄色提示条 class 与 CSS 颜色/高度；
`no_sheet` 条件与位置；源视图行为/空状态；无新 i18n/命令/IPC/存储；CSS 每规则以
`.drawing-view-palette` 起头、无 `!important`/外链资源、CSS 与组件均 ≤1000 行。

## 4. 主控最小门禁

```bash
(cd apps/desktop-ui && node --test test/view-palette.test.ts test/drawing-view-palette.test.ts)
(cd apps/desktop-ui && npm test)
(cd apps/desktop-ui && npm run build)
python3 scripts/check-file-size.py
python3 scripts/check-i18n.py
```

## 5. NOT RUN / 未验证

- 按本轮子任务约束**未运行任何测试/构建命令**：`npm test`、`tsc --noEmit`、`npm run build`、
  `check-file-size.py`、`check-i18n.py` 全部 **NOT RUN**；上述命令由主控执行。
- 未运行应用、未截图、未使用系统截图工具；左侧托盘与 Task Pane 抽屉中的真实渲染、
  CSS 加载顺序/级联结果、250px/350px 宽度下是否溢出均 **NOT VERIFIED**（仅静态结构推断）。
- 参考图 `taskpane-view-palette-content.png` 的缩略图位图未复刻，仅用白色预览井 + 既有图标
  近似；官方 8 个视图与本实现 6 个命令的差异保持现状。
- 未改 Rust/Customize/FeatureDelete/Corner、Workspace/TaskPane 停靠、i18n 文案。
