# 机械设计域 UI 复刻第 33 轮：Task Pane 固定/取消固定与自动折叠（2026-12-25）

本轮按官方 Task Pane“固定时不折叠、未固定点击图形区折叠”的语义，实现 pin/unpin
子集：rail 顶部折叠 toggle 旁新增真实 pin 按钮；session pinned 默认 true（保持既有
不自动折叠行为），未固定且展开时，捕获阶段 `pointerdown` 只有落在真正
`.workspace__canvas` 背景/画布（排除交互覆盖与表单控件）才通过既有
`setCollapsed(true)` 折叠。浮动与拖动标题栏不在本轮范围。

**状态存储（`taskpane-pin-store.ts`，chrome-local session）**：

- `pinned` 默认 `true`（冻结快照 `{ pinned: true }`）；`snapshot`/`subscribe`/
  `setPinned`/`togglePinned`/`resetTaskPanePinState`
- 不可变发布：每次真实变化发布新的冻结快照，旧快照不变；重复值/同值 set 是 no-op，
  不通知订阅者；`togglePinned` 与 `setPinned` 返回是否变化
- 无 storage、DOM、IPC、命令或 React 引用；不持久化，重启恢复 pinned=true；
  `resetTaskPanePinState` 仅测试/reset 入口

**自动折叠（`taskpane-autocollapse.ts` + 组件 effect）**：

- 仅当 `visible && !collapsed && !pinned`（`shouldAttachTaskPaneAutoCollapse`）时，
  effect 通过 `attachTaskPaneAutoCollapse(window, () => setCollapsed(true))` 在
  `window` 上监听 capture 阶段 `pointerdown`
- 目标必须在 `.workspace__canvas` 内，且不能落在忽略列表：`.sw-taskpane-dock`、
  `.sw-headsup`、`.sw-confirmation-corner`、`[role="dialog"]`、`.context-menu`、
  `.navdock`、`.sw-viewcube`/`.viewcube`/`.viewball-layer`、`.palette-layer`、
  面包屑/选择循环/UCS，输入/下拉/可编辑/按钮/链接/菜单/列表/复选框/提示等交互覆盖
- 非主键（`button !== 0`，例如右键菜单）不折叠；不阻止事件继续传给 CAD
- 首次折叠按压后监听器立即自移除；重复事件被忽略；返回清理函数幂等处理卸载、隐藏、
  折叠或重新固定；组件唯一一处直接 `setCollapsed(true)` 就是该自动折叠路径
- 折叠后 rail toggle 仍走既有 `toggleCollapsed()` 展开；pinned 状态在折叠/展开间保留；
  pinned=true 时完全不会挂载自动折叠监听（保持既有行为）
- 不新增命令、shell action、IPC、storage key 或文档属性

**组件（`MechanicalTaskPane.tsx`）**：

- `useSyncExternalStore(subscribeTaskPanePin, taskPanePinSnapshot, ...)` 读取
  `{ pinned }`，hook 在 early-return gate 之前
- pin 按钮紧随折叠 toggle、位于折叠条件块之外（折叠时仍渲染可用），class
  `sw-taskpane__button sw-taskpane__pin`（pinned 时加 `is-active`），
  `aria-pressed={pinned}`，`title` 与 `aria-label` 使用
  `t(pinned ? 'mechanical.taskpane.unpin' : 'mechanical.taskpane.pin')`，
  `onClick={onTogglePinned}`，`<Icon name="pin" size={18} />`
- 保留 collapsed/entries/drawer/Default/顺序/拖拽/自定义/宽度/ARIA/关闭等既有行为与
  26px rail 几何

**CSS（`mechanical-taskpane.css`）**：

- 全部规则保持 `:root[data-domain="mechanical"]` 作用域且只指向 Task Pane
- `.sw-taskpane__button.sw-taskpane__pin` 基础色；`[aria-pressed="true"]` 使用
  `var(--mech-pressed)` 背景、`var(--mech-hover-edge)` 边框、`var(--mech-ink)` 前景，
  不依赖颜色单一表达状态；沿用既有 24px 按钮 pitch/26px rail，不引入
  `position: absolute/fixed` 或 `z-index`

**i18n**：

- 仅新增 `mechanical.taskpane.pin`（zh-CN `固定任务窗格` / en `Pin Task Pane`）与
  `mechanical.taskpane.unpin`（zh-CN `取消固定任务窗格` / en `Unpin Task Pane`）
- 双目录同步；其它 prefix 未改

## 1. 本轮改动

| 文件 | 内容 |
|---|---|
| `apps/desktop-ui/src/domains/mechanical/taskpane-pin-store.ts` | 新增 session pin store：默认 pinned=true、不可变快照、set/toggle/reset、无 storage/DOM/IPC/命令/React |
| `apps/desktop-ui/src/domains/mechanical/taskpane-autocollapse.ts` | 新增点击目标分类（画布/忽略交互覆盖）与 capture `pointerdown` 监听挂载/自移除/清理 |
| `apps/desktop-ui/src/domains/mechanical/MechanicalTaskPane.tsx` | 订阅 pin；rail 顶部真实 pin 按钮（aria-pressed/title/pin 图标/折叠时可用）；`visible && !collapsed && !pinned` 自动折叠 effect |
| `apps/desktop-ui/src/domains/mechanical/mechanical-taskpane.css` | 机械域 pin 按钮与 pressed 样式；既有 26px rail/350px drawer 几何不变 |
| `crates/cad-ui-core/i18n/zh-CN.json` / `en.json` | 仅新增 `mechanical.taskpane.pin` / `mechanical.taskpane.unpin` |
| `apps/desktop-ui/test/mechanical-taskpane-pin.test.ts` | 新增 store 默认值/切换/不可变/无 storage IPC 命令、pin 按钮/ARIA/title/两 key、画布 pointerdown 折叠与监听器自移除/清理/交互覆盖忽略、pinned/折叠门控、CSS/i18n/文件大小契约 |
| `apps/desktop-ui/test/mechanical-taskpane.test.ts` | pin/unpin 加入 Task Pane i18n key 集；直接 `setCollapsed` 断言改为仅允许未固定画布自动折叠的 `setCollapsed(true)` |
| `apps/desktop-ui/test/mechanical-taskpane-toggle.test.ts` | 同步直接 `setCollapsed` 断言（仍禁止直接展开） |
| `apps/desktop-ui/test/mechanical-taskpane-default.test.ts` / `-customize` / `-rail-drag` / `-resize` | 同一 Task Pane i18n key 集加入 `pin`/`unpin`，其它断言未放宽 |

## 2. 主控最小验证命令（本 lane 未运行）

```text
(cd apps/desktop-ui && node --test test/mechanical-taskpane-pin.test.ts \
  test/mechanical-taskpane.test.ts \
  test/mechanical-taskpane-default.test.ts \
  test/mechanical-taskpane-customize.test.ts \
  test/mechanical-taskpane-toggle.test.ts \
  test/mechanical-taskpane-rail-drag.test.ts \
  test/mechanical-taskpane-resize.test.ts)
(cd apps/desktop-ui && npx tsc --noEmit)
python3 scripts/check-i18n.py
python3 scripts/check-file-size.py
```

## 3. 证据边界

- 按本轮分工要求，本 lane **没有运行任何测试、类型检查或构建命令**，也未使用
  系统截图工具；上述命令、`tsc`、打包与真实宿主渲染均为 **NOT RUN / NOT VERIFIED**。
- 未在真实宿主中实际点击 pin 按钮、画布、Heads-Up 工具栏、确认角、对话框、右键菜单、
  ViewCube、域切换 chip、输入框或下拉；自动折叠监听器在真实 WebView 中的事件顺序、
  原生 CAD 分区 `.native-input` 上的 pointerdown 捕获后 CAD 是否仍收到事件：**NOT VERIFIED**。
- 浮动 Task Pane 与拖动标题栏不在本轮范围，未实现。
- Windows、macOS、Android、Web 载体运行时：**NOT VERIFIED**。
