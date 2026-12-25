# 机械设计域 UI 复刻第 26 轮：视图开关勾选状态（2026-12-25）

本轮给两类真实视图开关补上勾选状态（`checked`），不新增命令、IPC、存储、i18n 或 React 状态：

- **机械 View 菜单**：`Grid`（命令 `GRID`）读宿主状态 `cad_status.gridEnabled`；
  `Show/Hide Tray`（`SHELL_ACTIONS.domainTray`）读现有 domain store 的 `trayHidden()`，
  `checked = !trayHidden()`。Task Pane / CommandManager 的既有逻辑不变，其它行保持
  `undefined`。
- **机械 Heads-up 视图设置菜单**：`GRID` 与 `UCSICON TOGGLE` 两行分别读
  `status.gridEnabled` 与 `ucsIconVisible(status)`；`enabled`/命令/图标/`canCommand`
  准入保持不变，未知事实不写 `checked`，共享 `ContextMenu` 仍按 `checked` 渲染
  `menuitemcheckbox`/`aria-checked`。

## 1. 本轮改动

| 文件 | 内容 |
|---|---|
| `apps/desktop-ui/src/domains/mechanical/menu-state.ts` | `mechanicalMenuChecked(item, status?)`：新增 `MechanicalMenuStatus { gridEnabled?: unknown }`；`mechanical.menu.grid` 用 `typeof status?.gridEnabled === 'boolean' ? status.gridEnabled : undefined`；`mechanical.menu.tray` 用 `!trayHidden()`（从 `../store.ts` 只读引入）；保留 Task Pane / CommandManager 分支，其它 `undefined`。 |
| `apps/desktop-ui/src/domains/ui/DomainMenuBar.tsx` | 新增 `mechanicalChecked = domain === 'mechanical' ? (item: RibbonItem) => mechanicalMenuChecked(item, shell.status) : undefined`，`RibbonMenuBar` 的 `menuChecked` 改用 `mechanicalChecked`；concept resolver 与其它 props 不变；未新增 hook（现有 domain store 订阅继续负责 tray 重渲染）。 |
| `apps/desktop-ui/src/domains/mechanical/headsup-view-settings.ts` | `headsupViewSettingsMenu(availability, status?)`：可选 `status?: Partial<CadStatus> \| null`；`headsup.grid` 读 `status.gridEnabled`；`headsup.ucsicon` 调用既有 `ucsIconVisible(status)`，`null` 映射为 `undefined`；已知 `false` 写入 `checked: false`，未知/缺失时不写 `checked`；保留 id/key/command/enabled/icon 与 `headsupViewSettingsEnabled`。 |
| `apps/desktop-ui/src/domains/mechanical/HeadsUpToolbar.tsx` | 视图设置菜单调用改为 `headsupViewSettingsMenu(command => shell.canCommand(command), shell.status)`；按钮/菜单交互与其它 12 项不变。 |
| `apps/desktop-ui/test/mechanical-menu-checked.test.ts` | 新增 Grid true/false/缺失/null/{}、非布尔值、Tray `trayHidden`/`toggleTray` 订阅通知；锁定其它行（含 `mechanical.menu.window_tray`）仍 `undefined`；更新 DomainMenuBar 传 `shell.status` 与既有 domain store 订阅的断言；保留 Task Pane、CommandManager、concept、共享渲染器、无新命令/IPC/存储与行数断言。 |
| `apps/desktop-ui/test/mechanical-headsup-view-settings.test.ts` | 新增 status 全 true/false/混合、缺失 status/字段、非布尔值、disabled 时 command/icon/checked 保持；更新工具栏传 `shell.status` 与模型复用 `ucsIconVisible(status)` 的断言；保留原有 12 项/可用性/无新命令 IPC 存储/i18n/行数断言。 |
| `apps/desktop-ui/test/mechanical-headsup.test.ts` | 仅把视图设置菜单调用的源码断言同步为带 `shell.status` 的新调用。 |
| `apps/desktop-ui/test/concept-menu-shortcuts.test.ts`、`concept-tray-label.test.ts`、`concept-view-menu-checks.test.ts`、`concept-tray-submenu.test.ts` | 仅同步 `DomainMenuBar` 的 `menuChecked` 机械 resolver 断言为 `mechanicalChecked`（`concept-view-menu-checks.test.ts` 另加机械 resolver 接收 `shell.status` 的断言）；concept resolver 断言不变。 |

**未改动**：Rust、HelpHints、Corner、共享 `ContextMenu` 渲染器、命令目录、IPC 层、
i18n 目录、其它菜单/托盘结构。

## 2. 行为说明

- **View > Display > Grid**：`status` 缺失、`gridEnabled` 缺失/非布尔 → `undefined`
  （共享渲染器按普通 `menuitem` 渲染）；`true`/`false` → 真实勾选/未勾选。
- **View > Display > Show/Hide Tray**：只读 `domains/store.ts` 的 `trayHidden()`；
  `DomainMenuBar` 已订阅 domain store，托盘切换后菜单重渲染。
- **Heads-up 视图设置**：`GRID` 与 `UCSICON TOGGLE` 的 `checked` 与 `enabled` 相互独立；
  禁用行仍保留命令与图标，`checked` 已知时仍给出；未知事实不伪造。
- **其它所有行**：`mechanicalMenuChecked` 返回 `undefined`，共享渲染器不输出
  `aria-checked`。

## 3. 证据边界（实现子智能体未运行测试/构建）

按本轮分工要求，实现子智能体**没有运行任何测试或构建命令**，也没有使用系统截图工具。
本文件仅为源码/契约层实现说明；类型检查、测试、构建、真实宿主 DOM 与交互均为
**NOT RUN / NOT VERIFIED**。

主控最小验证命令：

```bash
cd apps/desktop-ui
node --test test/mechanical-menu-checked.test.ts \
  test/mechanical-headsup-view-settings.test.ts \
  test/mechanical-headsup.test.ts \
  test/mechanical-domain.test.ts \
  test/mechanical-entrypoints.test.ts \
  test/mechanical-taskpane-toggle.test.ts \
  test/concept-menu-shortcuts.test.ts \
  test/concept-tray-label.test.ts \
  test/concept-view-menu-checks.test.ts \
  test/concept-tray-submenu.test.ts
npm test
cd ../..
python3 scripts/check-file-size.py
```

## 4. 未验证点

- 未运行 `tsc --noEmit` / `npm test` / `npm run build`，TypeScript 类型与打包结果 **NOT RUN**。
- 未在真实宿主中打开机械 View 菜单核对 GRID/Tray 勾选随 `cad_status` 与托盘切换刷新；
  仅纯模型与源码断言。
- 未在真实宿主中打开 Heads-up 视图设置菜单核对两行 `menuitemcheckbox`/`aria-checked`
  的 DOM 渲染与禁用状态下的勾选显示；仅纯模型与源码断言。
- 未运行截图/像素/键盘导航验证；Windows/macOS/Android/Web 运行时 **NOT VERIFIED**。
