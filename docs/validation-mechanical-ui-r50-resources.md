# 机械设计域 UI 第 50 轮：Task Pane「资源」内容面板（2026-12-25）

本轮给机械 Task Pane 增加一个真实的「资源」内容入口和抽屉面板，复用四个既有
`SHELL_ACTIONS` 与共享 `shell.runAction` 入口。不新增 CAD 命令、IPC、存储键、
raw action token，也不伪造帮助/教程/论坛内容。

## 入口表（自上而下）

| 顺序 | 入口 | 标签 key | 图标 | 类型 | 真实行为 |
|---|---|---|---|---|---|
| 1 | 视图调色板 | `drawing.panel.view_palette` | `drawing` | content | 切换 `openContent='view_palette'` |
| 2 | 外观 | `mechanical.manager.appearance` | `palette` | content | 切换 `openContent='appearance'` |
| 3 | 属性 | `properties.panel` | `properties` | content | 切换 `openContent='properties'` |
| 4 | 参数管理器 | `parameters.open` | `properties` | content | 切换 `openContent='parameters'` |
| 5 | 文件信息 | `fileinfo.title` | `info` | content | 切换 `openContent='fileinfo'` |
| 6 | 最近文件 | `mechanical.taskpane.recent` | `open` | content | 切换 `openContent='recent'` |
| 7 | 资源 | `mechanical.taskpane.resources` | `info` | content | 切换 `openContent='resources'` |
| 8 | 选项 | `file.options` | `settings` | action | `shell.runAction(SHELL_ACTIONS.options)` |
| 9 | 动作录制器 | `recorder.title` | `record` | content | 切换 `openContent='action_recorder'` |
| 10 | 诊断 | `diagnostics.open` | `diagnostics` | content | 切换 `openContent='diagnostics'` |

总计 10 个真实入口：9 个 content + 1 个 action。简化界面允许的真实 ID 仍只有
`view_palette`、`appearance`（2 个真实 + 2 个 pending = 4 行），pending 仍为
`3dexperience`、`design_library`，不进入真实表、order/hidden/default、Customize 或存储。

## 实现

- `apps/desktop-ui/src/domains/mechanical/taskpane.ts`
  - `TaskPaneContentId` 增加 `'resources'`；`MECHANICAL_TASKPANE_ENTRIES` 在
    `recent` 之后、`options` 之前加入真实 content 入口（labelKey
    `mechanical.taskpane.resources`，icon `info`）。
  - `runTaskPaneEntry` 的 content 分支加入 `'resources'` 并直接返回，不转发任何
    shell action；`options` 仍是唯一 action 入口。
- 新增 `apps/desktop-ui/src/domains/mechanical/ResourcesBody.tsx`
  - 四个真实行：帮助中心（`SHELL_ACTIONS.helpCenter` + `mechanical.menu.help_center`）、
    搜索命令（`SHELL_ACTIONS.conceptSearch` + `infocenter.search_label`）、
    选项（`SHELL_ACTIONS.options` + `file.options`）、
    关于（`SHELL_ACTIONS.about` + `file.about`）。
  - 点击调用 `shell.runAction(row.action)`，走既有共享入口；无新 action/IPC/storage。
  - 标签全部经 `t(row.labelKey)`，无硬编码中文。
- 新增 `apps/desktop-ui/src/domains/mechanical/mechanical-taskpane-resources.css`
  - 全部选择器以 `:root[data-domain="mechanical"] .sw-taskpane__resources...` 开头，
    仅作用于机械抽屉内的资源行；复用主题 token，不触碰其它面板。
- `apps/desktop-ui/src/domains/mechanical/MechanicalTaskPane.tsx`
  - 导入并渲染 `ResourcesBody`；`openContent === 'resources'` 走该 body。
  - 抽屉、宽度、pin/float/折叠/默认页签/顺序/拖拽/自定义/View/简化/pending 语义不变。
  - 组件本身仍不直接调用 `runAction`，统一由 `taskPaneClick` / `runTaskPaneEntry` 接线。
- `apps/desktop-ui/src/domains/mechanical/TaskPaneTabsDialog.tsx`、`taskpane-tabs-store.ts`
  - 仅更新注释中的 9→10 计数；对话框仍从真实表/持久顺序派生，自动列出 10 项。
- i18n：仅在 `crates/cad-ui-core/i18n/zh-CN.json` 与 `en.json` 同步新增
  `mechanical.taskpane.resources`（zh「资源」/ en「Resources」）；其余标签复用既有 key。
- 未改 Rust、Corner 或其它工作树。

## 测试更新（未运行）

- 既有 `mechanical-taskpane*.test.ts` 更新 9→10 的真实计数、默认/自定义顺序、
  简化允许/禁止集合、拖拽顺序与 `mechanical.taskpane.*` 精确 key 集；
  原有断言未删除或放宽。
- 新增 `apps/desktop-ui/test/mechanical-taskpane-resources.test.ts`，覆盖：
  - `resources` 为第 7 个真实入口（`recent` 后、`options` 前），总数 10（9 content + 1 action）；
  - 点击只切换本地抽屉、`runTaskPaneEntry` 不转发 action；简化模式仍只有 2 个真实 ID + 2 个 pending；
  - 默认自定义顺序含 `resources`（10 项）；
  - body 列出四个真实 `SHELL_ACTIONS`、复用既有 labelKey、点击经 `shell.runAction`；
    不存在第五个 action token、命令/IPC/storage/硬编码中文；
  - `MechanicalTaskPane` 在 `openContent === 'resources'` 渲染 `ResourcesBody` 且保留抽屉路径；
  - 双目录 key 集一致、资源文案与四个复用标签存在；
  - 资源 CSS 机械作用域与样式覆盖、无外部 URL/动画/定位/CJK；
  - 相关源码与测试文件均 ≤1000 行（`mechanical-taskpane.test.ts` 现为 1000 行，
    `customize` 995 行）。
- 文档：本文件。

## 证据边界

按本轮指令**未运行任何测试/构建命令**，以下全部 **NOT RUN**：

- `node --test test/mechanical-taskpane-resources.test.ts`
- `node --test test/mechanical-taskpane.test.ts` 等既有 taskpane 测试
- `npm test` / `npm run build`（含 `tsc --noEmit`）
- `python3 scripts/check-i18n.py`
- `python3 scripts/check-file-size.py`
- `python3 scripts/check-file-naming.py`

本轮仅做了静态核对：阅读既有入口/测试、检查 `git diff` 与引用路径、校验两份 JSON
可解析且 keys 一致、核对 CSS 选择器均带机械域作用域、确认所有改动文件 ≤1000 行。

未验证：真实桌面宿主中打开资源抽屉、四个按钮分别打开帮助中心/聚焦搜索/选项/关于
对话框、Resources 在 350px 抽屉内的外观与滚动、折叠/切换/pin/float/简化模式下的
实际交互、真实 GPU/真机截图与像素比对。

## 主控最小验证命令

```bash
cd apps/desktop-ui
node --test test/mechanical-taskpane-resources.test.ts
node --test test/mechanical-taskpane.test.ts
node --test test/mechanical-taskpane-customize.test.ts test/mechanical-taskpane-default.test.ts \
  test/mechanical-taskpane-recent.test.ts test/mechanical-taskpane-rail-drag.test.ts \
  test/mechanical-taskpane-simplified.test.ts
npm test
cd ../..
python3 scripts/check-i18n.py
python3 scripts/check-file-size.py
```
