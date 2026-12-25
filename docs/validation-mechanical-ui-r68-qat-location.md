# 机械设计域 UI 复刻第 68 轮：Quick Access Tools 位置选项（2026-12-25）

本轮落地官方 Toolbars 页 `Quick Access Tools` 的两个真实位置选项：`Show in the Menu Bar` /
`Show in the CommandManager`。同一份现有 QAT（NEW/OPEN/SAVE[/PLOT]/UNDO/REDO + 自定义菜单）
在标题/菜单行与机械 CommandManager band 之间移动，不复制命令、不新增命令、不新增 IPC/存储。

## 改动

- 新 `apps/desktop-ui/src/domains/ui/qat-location-store.ts`：session 级位置状态
  `'menuBar' | 'commandManager'`（默认 `'menuBar'`，保留既有标题行行为），提供
  `qatLocationSnapshot` / `subscribeQatLocation` / `setQatLocation` / `resetQatLocation`，
  以及纯判定 `qatShownInCommandManager` / `qatShownInTitleBar`。无 storage/DOM/IPC/React/命令。
- 新 `apps/desktop-ui/src/components/QuickAccessToolbar.tsx`：从 `TitleBar` 提取的共享 QAT 条；
  `TitleBar` 在解析位置为标题行时渲染它，否则不渲染标题 QAT。
- `apps/desktop-ui/src/domains/ui/DomainRibbonBand.tsx`：当且仅当 below 放置的机械
  CommandManager band 存在、启用、ribbon 区域可见且位置为 `commandManager` 时，在 band/tab strip 之后渲染同一
  `QuickAccessToolbar`（左对齐，位于 CommandManager 下方）。非机械 profile（drafting ribbon、
  BIM above band、concept）无 CommandManager host，位置 `commandManager` 时标题行保持 QAT；
  CommandManager 被禁用、ribbon 区域隐藏或 viewer 模式同样回退标题行，QAT 不会不可达。ribbon tabs/panels/
  tab 菜单/ARIA 与现有 band 行为不变。
- `apps/desktop-ui/src/domains/ui/CommandManagerCustomizeDialog.tsx`：Toolbars 页 QAT 分区增加
  真实 `role="radiogroup"` 的两个 radio（`ribbon.qat_in_menu_bar` /
  `ribbon.qat_in_commandmanager`），checked 来自 store，onChange 调 `setQatLocation`；保留现有
  `显示快速访问工具栏` checkbox；Reset to Defaults 同时把位置恢复为 `menuBar`（`toolbarsAtDefaults`
  纳入位置）。
- `apps/desktop-ui/src/domains/mechanical/mechanical-chrome.css`：新增机械作用域
  `.domain-ribbon--tabs-below .ribbon__qat-row`（23px、band 填充、底部 hairline，左对齐）；
  `apps/desktop-ui/src/domains/ui/commandmanager-customize.css` 补齐 radio 的 focus/disabled 样式。
- i18n：`crates/cad-ui-core/i18n/{zh-CN,en}.json` 新增 2 key
  `ribbon.qat_in_menu_bar`（在菜单栏中显示 / Show in the Menu Bar）、
  `ribbon.qat_in_commandmanager`（在 CommandManager 中显示 / Show in the CommandManager）。
- 测试：新 `apps/desktop-ui/test/qat-location.test.ts`（store 默认/set/reset/监听、位置判定与
  回退、TitleBar/band 按位置渲染、QAT 项顺序/分组/canCommand/自定义菜单、Toolbars radio
  checked/onChange、Reset、无新命令/IPC/storage/window listener、i18n、CSS 与 ≤1000 行）；
  既有 `qat-customize`、`mechanical-topbar`、`infocenter`、`chrome-interface`、
  `file-commands`、`command-suggestions`、`mechanical-commandmanager-customize` 测试改为读取
  共享 QAT 组件及新语义，未放宽断言。

## 验证状态

按本轮子任务约定：**未运行任何测试/构建命令，未使用系统截图工具，未 push**。

- 前端测试（`cd apps/desktop-ui && npm test`）：**NOT RUN**
- 前端构建（`cd apps/desktop-ui && npm run build`）：**NOT RUN**
- `python3 scripts/check-i18n.py` / `check-file-size.py` / `check-file-naming.py`：**NOT RUN**
- 真实宿主/截图/真实 GPU/物理显示器/OS 键鼠/IME/DPI/像素 diff：**NOT RUN / NOT VERIFIED**
- Windows/macOS/Android/Web 运行时：**NOT RUN / NOT VERIFIED**

## 边界

- 位置状态是 session 级展示状态，关闭应用即回到 `menuBar`，不持久化、不写文档、不经 IPC。
- 本轮只实现位置选项及其真实渲染路径；QAT 本身仍由既有命令漏斗驱动，没有新增命令或第二套
  命令定义。
- 未运行测试与构建，因此本文件只记录实现与契约变更，不构成运行/验收证据。
