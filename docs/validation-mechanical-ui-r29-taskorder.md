# 机械设计域 UI 复刻第 29 轮：Task Pane 页签拖动重排（2026-12-25）

按官方 Task Pane 手册“拖动页签标题重排”的说明，本轮为 Task Pane 的 8 个真实入口增加
真实的 HTML5 拖放重排，并把顺序与显示/隐藏选择一起写进同一个版本化 `localStorage`
偏好 `yacr.mechanical.taskPaneTabs`。不新增 CAD 命令、IPC 或宿主能力；不修改 Rust、
HeadsUp、Corner 或其它工作树。

## 1. 实现

- `apps/desktop-ui/src/domains/mechanical/taskpane-tabs-store.ts`
  - 单一 key：`yacr.mechanical.taskPaneTabs`，写入
    `{ "version": 2, "hidden": [...], "order": [...] }`（`TASK_PANE_TABS_STORAGE_VERSION = 2`）。
  - `order` 始终包含全部 8 个真实 `MECHANICAL_TASKPANE_ENTRIES` id，隐藏项也保留位置；
    `hidden` 仍只写真实 id（按入口表规范顺序）。折叠/当前打开内容仍为 session 状态。
  - 兼容读取 v1 `{ "version": 1, "hidden": [...] }`：保留 hidden，order 使用真实默认顺序。
  - 坏 JSON、未知 version、错 shape 回退默认全可见+默认顺序；v2 的 order 缺失/非数组/
    含未知 id/重复/不足或超过 8 项时回退真实默认顺序，但不丢弃有效 hidden；全隐藏回退
    默认全可见 hidden（有效 order 保留）；未知 id 被忽略，非字符串元素被忽略。
  - 新增 `taskPaneTabOrderSnapshot()` 与 `moveTaskPaneTab(id, beforeId | null)`：移动单个
    真实 id 到另一真实 id 之前或末尾；未知 id、未知 `beforeId`、`beforeId === id` 以及
    不改变顺序的移动均返回 `false`，不发布、不写 storage。隐藏项仍可移动且保持隐藏。
  - `setTaskPaneTabVisible` 保留原有最后可见项保护、隐藏当前打开内容关闭抽屉，并在写
    storage 时带上当前完整 order；`resetTaskPaneTabsState()` 清 key 并恢复默认顺序。
  - 快照不可变：hidden set 与 order 数组均复制/冻结后发布；所有 storage 访问 try/catch。
- `apps/desktop-ui/src/domains/mechanical/MechanicalTaskPane.tsx`
  - 订阅返回的 snapshot 现同时读取 `hiddenIds` 与 `orderIds`；rail 按 `orderIds`
    过滤 hidden 后渲染（`taskPaneEntry(id)`），打开的内容抽屉仍受可见性门控。
  - 折叠/展开、抽屉、关闭、`aria-pressed`、`aria-expanded`、右键 Customize 菜单、
    对话框 portal 与 gating 均保持不变。
- `apps/desktop-ui/src/domains/mechanical/TaskPaneTabsDialog.tsx`
  - 8 行按真实 `orderIds` 渲染；每行 `draggable`，实现
    `dragstart`/`dragover`/`dragleave`/`drop`/`dragend`。
  - `dragstart` 把真实 id 写入 `dataTransfer`（`text/plain`，`effectAllowed = 'move'`）；
    `dragover` 允许放置并记录目标行上/下半区；`drop` 根据上下半区决定放到目标行前或
    下一行前（最后一行之后用 `beforeId = null`），调用 `moveTaskPaneTab`。
  - 拖拽行样式：`is-dragging` 半透明 + `is-drop-before`/`is-drop-after` 放置指示；
    拖动结束后清理状态；对拖拽尾随的 click 做短暂抑制，避免标签/复选框被误切换。
  - checkbox、键盘、Escape、backdrop、关闭、焦点进入/归还、最后可见项禁用与
    `aria` 语义均保持原行为；未新增 i18n key。
- `apps/desktop-ui/src/domains/mechanical/mechanical-taskpane-customize.css`
  - 新增机械域作用域的行抓取光标（grab/grabbing）、拖拽行透明态与上/下放置指示线；
    不改既有 dialog 尺寸、backdrop、rail 26px、drawer 350px 或其它共享样式。
- 测试：
  - `apps/desktop-ui/test/mechanical-taskpane-customize.test.ts`：更新版本 2 持久化断言；
    新增默认顺序、按 order 过滤、移动前后/末尾、未知/无变化 no-op、隐藏项位置保留、
    v1 兼容、坏/缺失/重复/未知 order 回退、v2 重载、全隐藏回退保留有效 order、reset
    恢复默认顺序、会话态不写 storage、rail/dialog 顺序与拖放源接线、CSS 拖拽规则、
    i18n key 集不变；保留原自定义/持久化/View 开关相关断言未放宽。
  - `apps/desktop-ui/test/mechanical-taskpane.test.ts`：仅把 rail 顺序源断言更新为
    `railEntries`（按 `orderIds` 过滤 hidden 后用 `taskPaneEntry` 映射），其余既有断言保留。
  - `mechanical-taskpane-toggle.test.ts` 未改，store 的既有导出与 View 菜单行为保留。
- 未修改 `taskpane.ts`、`taskpane-ui-store.ts`、Rust、HeadsUp、Corner、i18n 目录。

## 2. 边界与证据

- **NOT RUN（本 lane 按分工不执行任何测试/构建/截图命令）**：
  - `node --test test/mechanical-taskpane-customize.test.ts`
  - `node --test test/mechanical-taskpane.test.ts`
  - `node --test test/mechanical-taskpane-toggle.test.ts`
  - `npm test`（含 tsc 多 tsconfig）、`npm run build`
  - `python3 scripts/check-file-size.py` / `check-i18n.py` / `check-file-naming.py`
- **NOT VERIFIED**：真实 WebKitGTK/Tauri 宿主中的 HTML5 拖放开始/放置/取消手势、
  `dataTransfer` 跨 WebKit 版本的行为、拖拽时 checkbox 不误触发的真实 DOM 事件序列、
  拖拽视觉指示、rail/dialog 重排后的像素布局、跨重启顺序恢复的真实 localStorage 证据。
  Node 测试只注入 fake `localStorage` 并做源码接线扫描，不等于真实 WebView 验收。
  Windows/macOS/Android/Web 载体未验证；未运行系统截图工具。

## 3. 主控最小验证命令

```bash
(cd apps/desktop-ui && node --test test/mechanical-taskpane-customize.test.ts)
(cd apps/desktop-ui && node --test test/mechanical-taskpane.test.ts)
(cd apps/desktop-ui && node --test test/mechanical-taskpane-toggle.test.ts)
(cd apps/desktop-ui && npx tsc --noEmit)
(cd apps/desktop-ui && npm test)
python3 scripts/check-file-size.py
python3 scripts/check-i18n.py
```
