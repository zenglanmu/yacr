# 机械设计域 UI 复刻第 5 轮：Task Pane 图标栏（2026-12-25）

本轮在机械域图形区右侧增加一个窄的 Task Pane 图标栏。它只提供本仓库已有
的真实入口，不伪造未实现的资源、设计库或任务窗格页签：

| 顺序 | 入口 | 标签 key | 图标 | 真实动作 |
|---|---|---|---|---|
| 1 | 视图调色板 | `drawing.panel.view_palette` | `drawing` | `setMechanicalManager('__drawing')` + `focusTrayPanel('drawing.view_palette')` |
| 2 | 外观 | `mechanical.manager.appearance` | `palette` | `setMechanicalManager('mechanical.appearance')` + `setTrayHidden(false)` |
| 3 | 属性 | `properties.panel` | `properties` | `setMechanicalManager('mechanical.properties')` + `setTrayHidden(false)` |
| 4 | 文件信息 | `fileinfo.title` | `info` | `shell.runAction(SHELL_ACTIONS.fileinfo)` |

实现：

- `apps/desktop-ui/src/domains/mechanical/taskpane.ts`：纯数据与动作模型
  `MECHANICAL_TASKPANE_ENTRIES`、`activeTaskPaneEntry`、`runTaskPaneEntry`。
  活动态只从共享 manager store 的 `active` 派生（`__drawing` → 视图调色板，
  `mechanical.appearance` → 外观，`mechanical.properties` → 属性）；文件信息没有
  manager 映射，不会出现活动态。三个管理器入口走共享 store 转移，文件信息走
  `SHELL_ACTIONS.fileinfo` 的共享 shell action；不调用 `cad_command`，不新增命令、
  IPC、存储或资源。
- `apps/desktop-ui/src/domains/mechanical/MechanicalTaskPane.tsx`：无条件
  `useSyncExternalStore(subscribeMechanicalManager, mechanicalManagerSnapshot, ...)`，
  然后按 `renderedDomain(shell.status) === 'mechanical'`、`!shell.mobile`、
  `!shell.viewerMode`、`shell.documentVisible` 门控；无文档/其它域/移动端/viewer
  不渲染。四个按钮均为真实 `<button>`，`title`/`aria-label` 取已有 key，
  manager 入口带 `aria-pressed`，文件信息不带按压态，全部有 `:focus-visible`。
- `apps/desktop-ui/src/domains/mechanical/mechanical-taskpane.css`：所有规则限定
  `:root[data-domain="mechanical"]`；绝对覆盖层 `top: 56px; right: 0; z-index: 7`，
  宽 `30px`，`pointer-events: none` 且仅按钮 `pointer-events: auto`，`max-height`
  与 `overflow: hidden` 防止超出画布；不占布局宽高、不改 `.native-input` 尺寸、
  不覆盖浮动调色板（palette 层 z-index 10）。无品牌、URL 或外部资源。
- `apps/desktop-ui/src/components/Workspace.tsx`：在 `.workspace__canvas` 内、
  `.palette-layer` 之前挂载一次 `<MechanicalTaskPane />`；只加必要 import 与 JSX。
- i18n：仅新增 `mechanical.taskpane.label`（zh-CN “任务窗格” / en “Task pane”）；
  其余四个标签复用既有 key，两份目录一致。
- `apps/desktop-ui/test/mechanical-taskpane.test.ts`：覆盖四入口与标签 key、活动态
  映射、真实动作（manager store / `focusTrayPanel` / `setTrayHidden` /
  `shell.runAction(fileinfo)`）、无命令/IPC 词表、门控、Workspace 唯一挂载、CSS
  作用域/定位/指针策略/无品牌、i18n 双目录与最小新增 key、文件行数上限。

## 证据边界

- 本轮明确不运行任何测试或构建命令，以下全部 **NOT RUN**：
  - `node --test test/mechanical-taskpane.test.ts`
  - `npm test` / `npm run build`（含 `tsc --noEmit`）
  - `python3 scripts/check-i18n.py`
  - `python3 scripts/check-file-size.py`
  - `python3 scripts/check-file-naming.py`
- 仅做静态核对：测试文件经 `node --check` 语法检查通过，两份 i18n JSON 解析通过，
  `git diff --check` 无空白问题。
- 未验证：真实桌面宿主中四个按钮的点击效果与托盘表现、不同窗口尺寸下图标栏与
  域切换 chip / ViewCube / 左侧管理器的视觉间距、键盘 Tab 顺序与焦点环像素、
  真实 GPU/真机截图。官方参考页
  `https://help.solidworks.com/2026/english/SolidWorks/acadhelp/r_task_pane_2D_to_3D.htm`
  本环境访问返回 HTTP 403，本轮按任务给定的布局约定实现，未做官方页面像素比对。
- 未改 Rust、Topbar/StatusBar/CommandManager/Tree/Rollback/Corner、DomainTray、
  manager-store、Ribbon/Menu；未新增除 `mechanical.taskpane.label` 外的 i18n key。

## 主控最小验证命令

```bash
cd apps/desktop-ui
node --test test/mechanical-taskpane.test.ts
npm test
npm run build
cd ../..
python3 scripts/check-i18n.py
python3 scripts/check-file-size.py
python3 scripts/check-file-naming.py
```
