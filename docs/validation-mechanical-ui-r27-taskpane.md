# 机械设计域 UI 复刻第 27 轮：Task Pane 页签自定义（2026-12-25）

按参考 `docs/solidworks-2026-ui-reference.md` §8.4（`t_customize_task_pane_tab.htm`）实现
Task Pane 页签右键 `Customize…`：显示/隐藏八个真实入口。**本轮明确为 session 级**，
不持久化（官方跨重启保留，此处记录为差异）；拖动重排与 `Default` 默认页签不在本轮范围，
未实现，不伪造按钮。不新增 CAD 命令、IPC、文档属性或浏览器存储。

## 实现

- 新增 `apps/desktop-ui/src/domains/mechanical/taskpane-tabs-store.ts`：
  - `TaskPaneTabsSnapshot { hiddenIds }`，默认空集（八个真实入口全部可见），快照冻结、
    每次发布新建 hidden set，旧快照不变。
  - 导出 `taskPaneTabsSnapshot` / `subscribeTaskPaneTabs` / `taskPaneTabVisible(id)` /
    `setTaskPaneTabVisible(id, visible)` / `toggleTaskPaneTabVisible(id)` /
    `resetTaskPaneTabsState()`。
  - 隐藏最后一个可见项返回 `false` 且不发布（未知 id、重复状态同样 no-op）；隐藏当前打开
    的内容页签时调用既有 `taskPaneUiStore` 的 `setOpenContent(null)` 关闭抽屉。
  - 无 storage / DOM / IPC / React / 新命令。
- `MechanicalTaskPane.tsx`：
  - 订阅 `taskpane-tabs-store`，页签栏只渲染 `taskPaneTabVisible` 的入口；打开的 drawer
    也只在对应入口可见时渲染。
  - 右键任一页签按钮或内容抽屉标题（`.sw-taskpane__drawer-head`，标题在其内）打开共享
    `ContextMenu`，只有一项 `mechanical.taskpane.customize`（icon `settings`，`command: null`）；
    选中后关闭菜单并打开对话框。打开菜单会关闭对话框，反之亦然；组件被门控隐藏时两者都清除。
  - 保留折叠/展开、26px rail、350px drawer、content 切换、`aria-pressed`/`aria-expanded`、
    View 菜单开关、关闭按钮与点击外部消失行为。
- 新增 `apps/desktop-ui/src/domains/mechanical/TaskPaneTabsDialog.tsx`：
  - `role="dialog"` / `aria-modal="true"` / `aria-labelledby`，标题
    `mechanical.taskpane.customize_tabs`，关闭按钮复用 `layers.close`。
  - 为 `MECHANICAL_TASKPANE_ENTRIES` 全部 8 个真实入口各渲染一个复选框（含 `options`
    action，如实列出），标签复用 `entry.labelKey`；勾选=显示，改动即时发布并刷新 rail。
  - 最后一个可见项的复选框禁用（同时 store 本身也拒绝隐藏）；Escape（捕获阶段）、backdrop、
    关闭按钮均可关闭；打开时焦点进入对话框、卸载时尽量还给 opener；portal 到
    `document.body`。不写文档、不持久化、不发命令/IPC。
- i18n：仅新增 `mechanical.taskpane.customize`（zh-CN “自定义…” / en “Customize…”）与
  `mechanical.taskpane.customize_tabs`（zh-CN “自定义任务窗格选项卡” /
  en “Customize Task Pane Tabs”），两份目录一致；其它 prefix 未改。
- 新增 `mechanical-taskpane-customize.css`：全部规则限定在
  `:root[data-domain="mechanical"]` 且只命中 `.sw-taskpane-customize*`（dialog/checkbox/
  disabled/focus-visible）；未改已验收的 `mechanical-taskpane.css` rail/drawer 几何。
- 测试：新增 `apps/desktop-ui/test/mechanical-taskpane-customize.test.ts`（默认全可见/
  过滤、最后一项保护、隐藏打开内容关闭抽屉、reset、无可变泄漏、ContextMenu/Customize 项、
  Dialog 8 项/禁用/aria/关闭/焦点、CSS 作用域、i18n、≤1000 行）；更新
  `mechanical-taskpane.test.ts`（局部 state 仅限菜单/对话框 overlay，rail 仍映射可见入口，
  i18n 新增两键）与 `mechanical-taskpane-toggle.test.ts`（View 菜单折叠/展开与隐藏集互不影响）。

## 与官方参考的差异

- 官方 `Customize` 设置跨重启保留，本轮按任务要求只做 session 级，不写 storage/文档。
- 官方支持拖动页签标题重排、`Default` 下点击按钮设默认页签；本轮未实现。
- 对话框为勾选/取消勾选即时生效（无 Apply/OK 语义）；官方点击图形区关闭对话框，
  本轮用 backdrop 点击关闭（等价“点外部关闭”）。

## 证据边界

按本轮指令**不运行任何测试/构建命令**，以下全部 **NOT RUN**：

- `node --test test/mechanical-taskpane-customize.test.ts`
- `node --test test/mechanical-taskpane.test.ts`
- `node --test test/mechanical-taskpane-toggle.test.ts`
- `npm test` / `npm run build`（含 `tsc --noEmit`）
- `python3 scripts/check-i18n.py`
- `python3 scripts/check-file-size.py`
- `python3 scripts/check-file-naming.py`

仅做静态核对：逐行检查 `git diff` 与新增文件，确认选择器作用域、i18n 键存在、测试断言
与实现文本一致。未验证：真实桌面宿主中右键菜单/对话框的焦点与关闭行为、rail 即时刷新、
窄窗口下对话框尺寸、键盘 Tab 顺序与像素、真实 GPU/真机截图。

## 主控最小验证命令

```bash
cd apps/desktop-ui
node --test test/mechanical-taskpane-customize.test.ts
node --test test/mechanical-taskpane.test.ts
node --test test/mechanical-taskpane-toggle.test.ts
npm test
npm run build
cd ../..
python3 scripts/check-i18n.py
python3 scripts/check-file-size.py
python3 scripts/check-file-naming.py
```
