# 机械设计域 UI 复刻第 8 轮：CommandManager 显示状态提升到共享会话 store

本轮把机械域 CommandManager 的“页签显示/隐藏”与“使用大按钮带文字”两个选择从
`DomainRibbonBand` 组件本地 `useState` 移到 chrome-local 会话 store。机械域切换或
组件重挂载后，本轮会话内仍保留选择；不写 `localStorage`/`sessionStorage`/文档，
应用重启回默认。没有新增命令名、IPC、Rust 改动或 i18n 文案。

## 1. 实现

### 1.1 新 store `apps/desktop-ui/src/domains/ui/ribbon-display-store.ts`

- 快照 `RibbonDisplaySnapshot`：`hiddenIds: ReadonlySet<string>` 与
  `largeButtonsWithText: boolean`；默认无隐藏页签、大按钮带文字为 `true`。
- `ribbonDisplaySnapshot()` 返回引用稳定的冻结快照；
  `subscribeRibbonDisplay(listener)` 返回退订函数；`setHiddenIds(next)` 复制输入并
  发布新快照；`toggleLargeButtons()` 翻转模式并保留隐藏集合；
  `resetRibbonDisplayState()` 仅作测试/复位，恢复默认并通知订阅者。
- 发布不可变：旧快照及其隐藏集合不被后续写入修改；不引用 storage、DOM、IPC、
  React 或命令。
- 纯可见性 helper `ribbon-tab-visibility.ts` 保持不变。

### 1.2 `apps/desktop-ui/src/domains/ui/DomainRibbonBand.tsx`

- 改用 `useSyncExternalStore(subscribeRibbonDisplay, ribbonDisplaySnapshot,
  ribbonDisplaySnapshot)` 读取共享快照；移除 `hiddenIds` 与
  `largeButtonsWithText` 的本地 `useState`。
- `visibleTabs`、右键菜单两段（页签可见性 + 大按钮开关）与紧凑 class 全部从该
  快照派生；可见性 toggle 写 `setHiddenIds`，大按钮 toggle 写
  `toggleLargeButtons()`。
- 只有 `tabsPosition === 'below'`（机械域 CommandManager）采用 store 的隐藏集合和
  紧凑模式；above 的 BIM/其它域 ribbon 忽略机械域的隐藏集合（`EMPTY_HIDDEN`），
  不渲染该菜单。
- 保留既有 Ctrl+PageUp/PageDown、active 回落、右键不改 active、共享
  `ContextMenu`、键盘/焦点、hover/compact CSS 与两 section 顺序。

### 1.3 测试

- 新增 `apps/desktop-ui/test/ribbon-display-store.test.ts`：默认快照、订阅/退订后
  静默、不可变发布、输入复制、隐藏集合经 visibility helper 往返、大按钮翻转、
  reset、无 storage/DOM/IPC/command/React 源码契约。
- 更新 `mechanical-cm-buttons.test.ts`、`domain-ribbon-tab-visibility.test.ts`、
  `domain-ribbon-keys.test.ts`：本地 state 断言改为 store 源码断言；新增直接写
  store 后重读 snapshot 的“组件重挂载”契约；保留 below-only、可见性、紧凑模式、
  快捷键、无 storage/command/IPC 断言；测试用例间用 `resetRibbonDisplayState()`
  隔离模块级共享状态。
- 未放宽既有断言，未新增 i18n key。

## 2. 主控最小验证命令（本 lane 未运行）

```text
(cd apps/desktop-ui && node --test test/ribbon-display-store.test.ts test/mechanical-cm-buttons.test.ts test/domain-ribbon-tab-visibility.test.ts test/domain-ribbon-keys.test.ts)
(cd apps/desktop-ui && npx tsc --noEmit)
```

可选扩展：`(cd apps/desktop-ui && npm test)`（tsc + 全部前端测试）。

## 3. 证据边界

- 本 lane 按分工**未运行**任何测试或构建命令；上述命令的输出待主控补录，当前为
  **NOT RUN**。
- 未做真实宿主/GUI/浏览器或截图验证；未验证真实键盘、DPI/缩放、GPU、其它平台
  运行时。
- 状态是模块级内存；应用重启回默认（无持久化），跨窗口/跨 WebView 实例也不共享；
  这是本轮明确边界。
- 未改 Rust、TaskPane/Tree/Pointer/Corner/PropertyManager 或其它域组件。
