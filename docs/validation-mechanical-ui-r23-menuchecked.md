# 机械设计域 UI 第 23 轮：菜单 checked 状态（2026-12-25）

本轮为机械菜单条的 View > Display “显示/隐藏任务窗格”和“显示/隐藏 CommandManager”
两个真实开关增加 checked 状态：Task Pane 展开时勾选，CommandManager 启用时勾选。
状态只读既有 chrome-local store（`taskpane-ui-store` / `ribbon-display-store`），不新增
存储、IPC、命令、React 状态或 i18n。

## 1. 改动

| 文件 | 内容 |
|---|---|
| `apps/desktop-ui/src/domains/mechanical/menu-state.ts` | 新增纯/读 store 的 `mechanicalMenuChecked(item)`：`mechanical.menu.task_pane` 返回 `!taskPaneUiSnapshot().collapsed`，`mechanical.menu.command_manager` 返回 `ribbonDisplaySnapshot().enabled`，其它 item 返回 `undefined`（不伪造 checked） |
| `apps/desktop-ui/src/domains/ui/DomainMenuBar.tsx` | 按域选择 resolver：`domain === 'mechanical' ? mechanicalMenuChecked : conceptChecked`；新增两条无条件 `useSyncExternalStore` 订阅机械 store，非机械用 noop 订阅/常量快照；保留既有 domain/tray/concept 订阅与 brand 逻辑 |
| `apps/desktop-ui/test/mechanical-menu-checked.test.ts` | 新增契约：两个 id 的 true/false、其它 undefined、store 变化后快照/解析反映、DomainMenuBar 机械接线/无条件 Hooks/非机械 noop/concept 保持、共享渲染器 role/aria-checked、无新命令 IPC storage、≤1000 |
| `apps/desktop-ui/test/concept-menu-shortcuts.test.ts`、`concept-tray-label.test.ts`、`concept-tray-submenu.test.ts`、`concept-view-menu-checks.test.ts` | 既有 `menuChecked` 源码断言同步为新的按域表达式，concept resolver 与其它断言保持不变、不放宽 |

未修改 `RibbonMenuBar.tsx` / `RibbonMenuSurface.tsx` / `ribbon-menu-views.ts`（共享渲染器已有
`menuChecked` 与 `role`/`aria-checked`），未修改 `TaskPane`/`CommandManager` 开关心智、菜单项
定义、Rust、ViewSettings、RowGate、Corner 或 i18n 目录；未新增命令/IPC/存储。

## 2. 行为边界

- Task Pane：expanded（`collapsed === false`）→ checked；collapsed → unchecked；菜单开关仍走
  既有 `SHELL_ACTIONS.taskPane` → `toggleCollapsed()`。
- CommandManager：`enabled === true` → checked；disabled → unchecked；菜单开关仍走既有
  `SHELL_ACTIONS.commandManager` → `toggleCommandManager()`。
- 其它菜单行一律 `undefined`，共享渲染器保持普通 `menuitem`。
- 打开的菜单在 store 变化时随 `DomainMenuBar` 重渲染读取最新 resolver；没有本地镜像。
- 非机械域不额外订阅机械 store（noop）；concept 的 Default Tray / GRID / UCSICON 检查保持原样。

## 3. 验证状态

本轮实现子智能体按分工**未运行**任何测试或构建命令，也**未使用**任何系统截图工具：

```text
cd apps/desktop-ui && node --test test/mechanical-menu-checked.test.ts        NOT RUN
cd apps/desktop-ui && node --test test/concept-view-menu-checks.test.ts       NOT RUN
cd apps/desktop-ui && node --test test/concept-menu-shortcuts.test.ts         NOT RUN
cd apps/desktop-ui && node --test test/concept-tray-label.test.ts             NOT RUN
cd apps/desktop-ui && node --test test/concept-tray-submenu.test.ts           NOT RUN
cd apps/desktop-ui && node --test test/mechanical-topbar.test.ts              NOT RUN
cd apps/desktop-ui && node --test test/mechanical-taskpane-toggle.test.ts     NOT RUN
cd apps/desktop-ui && node --test test/mechanical-commandmanager-toggle.test.ts NOT RUN
cd apps/desktop-ui && npm test                                                NOT RUN
cd apps/desktop-ui && npm run build                                           NOT RUN
python3 scripts/check-file-size.py                                            NOT RUN
```

主控可执行的最小验证命令：

```bash
(cd apps/desktop-ui && node --test test/mechanical-menu-checked.test.ts test/concept-view-menu-checks.test.ts test/concept-menu-shortcuts.test.ts test/concept-tray-label.test.ts test/concept-tray-submenu.test.ts test/mechanical-topbar.test.ts test/mechanical-taskpane-toggle.test.ts test/mechanical-commandmanager-toggle.test.ts)
(cd apps/desktop-ui && npm test)
(cd apps/desktop-ui && npm run build)
python3 scripts/check-file-size.py
```

## 4. 未验证点

- 新增/受影响的 Node 契约测试、`tsc --noEmit`、Vite 构建、`check-file-size.py`：**NOT RUN**
  （由主控执行）。
- 真实宿主中打开菜单后点击两个开关、菜单保持打开时 store 变化引起的重渲染与
  `aria-checked` 更新：**NOT VERIFIED**（仅源码与纯 store 契约覆盖）。
- 真实 GPU/物理显示器、真实 OS 键鼠、跨平台运行时（Windows/macOS/Android/Web）：
  **NOT VERIFIED**。
