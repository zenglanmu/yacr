# 机械设计域 UI 复刻第 57 轮：锁定 CommandManager 和工具栏（2026-12-25）

本轮实现官方 `Lock CommandManager and toolbars` 的浮停锁定子集：锁定后
`toggleRibbonFloat` / `setRibbonFloat` 不再改变停靠/浮动状态，CommandManager 页签
右键菜单的 Float/Dock 行变为不可用；`Toolbars` 页给出真实 checkbox，且锁定状态
可通过该 checkbox 或 reset 释放。未伪造其它工具栏行为，未新增命令、IPC、存储、
Rust 或 Corner 改动。

## 1. 实现

### 1.1 `apps/desktop-ui/src/domains/ui/ribbon-float-store.ts`

- `RibbonFloatSnapshot` 新增 `locked: boolean`（默认 `false`），保留 `floating`。
- `toggleRibbonFloat()` / `setRibbonFloat(floating)` 在 `locked === true` 时不发布、
  不改变当前 `floating`。
- 新增 `setRibbonFloatLock(locked)`：真实写入并发布冻结快照；重复值不通知。
- `resetRibbonFloat()` 回到 docked + unlocked 默认值；默认态重复 reset 不通知。
- 保持不可变发布；无 storage、DOM、IPC、React 或命令访问。

### 1.2 `apps/desktop-ui/src/domains/ui/ribbon-tab-float.ts`

- `ribbonFloatItem(floating, locked)` 的 `enabled = !locked`；禁用时仍保留
  label、icon 与 `command: null`。
- `withRibbonFloatItem(sections, floating, locked)` 透传 `locked`；其余 section 与
  已有一行顺序不变，输入列表不突变。

### 1.3 `apps/desktop-ui/src/domains/ui/DomainRibbonBand.tsx`

- 读取共享 float snapshot（含 `locked`），菜单合并调用
  `withRibbonFloatItem(..., floating, ribbonFloat.locked)`。
- 锁定后菜单行 `enabled=false`，由共享 `ContextMenu` 渲染为真实禁用态。
- `onRun` 的 float 分支仅在 `item.enabled && !ribbonFloat.locked` 时调用
  `toggleRibbonFloat()`；菜单关闭、原 floating class、六分区和其它行保持。

### 1.4 `apps/desktop-ui/src/domains/ui/CommandManagerCustomizeDialog.tsx`

- 订阅 `ribbon-float-store`；`Toolbars` 页新增与 Context Toolbar、QAT 并列的
  `CommandManager` 分区，checkbox 的 `checked` 来自 `ribbonFloat.locked`，
  `onChange` 调用 `setRibbonFloatLock(event.target.checked)`。
- checkbox 不设置虚假 `disabled`（浮动时也能通过自定义对话框解锁）；无命令、
  IPC 或 storage。
- 原 Context Toolbar / QAT / Reset to Defaults / Commands / 页签设置行为与
  Reset 仅 Context Toolbar + QAT 的语义保持不变。

### 1.5 i18n

- 仅新增 `ribbon.lock_commandmanager`：
  - `zh-CN`：`锁定 CommandManager 和工具栏`
  - `en`：`Lock CommandManager and toolbars`
- 两份目录 key 集合同步；未新增其它 key。

### 1.6 测试

- `apps/desktop-ui/test/commandmanager-float.test.ts`：基础默认 locked=false；锁定
  后 toggle/set no-op、锁定切换发布与重复静默、解锁保持 floating、docked 锁定不能
  浮动、reset 清 lock、锁定/解锁菜单行 enabled、locked 合并、band 真实守护。
- `apps/desktop-ui/test/commandmanager-commands-tab.test.ts`：Toolbars 页 lock
  checkbox 的 checked/onChange、真实 store 接线、无虚假 disabled、无命令/IPC/存储、
  Reset 不触碰 lock。
- `apps/desktop-ui/test/mechanical-commandmanager-customize.test.ts`：Toolbars 页
  lock 分区、store 接线、无虚假 disabled、reset 范围不变；保留 Context Toolbar /
  QAT / Reset / 命令断层断言。
- i18n 值、CSS 机械域范围与 ≤1000 行门禁沿用现有测试。

## 2. 主控最小验证命令（本 lane 未运行）

```text
(cd apps/desktop-ui && node --test test/commandmanager-float.test.ts test/commandmanager-commands-tab.test.ts test/mechanical-commandmanager-customize.test.ts)
(cd apps/desktop-ui && npx tsc --noEmit)
python3 scripts/check-i18n.py
python3 scripts/check-file-size.py
```

## 3. 证据边界

- 本 lane 按分工**未运行**任何测试或构建命令；以上命令结果当前全部 **NOT RUN**。
- 未做真实宿主/GUI 交互、截图或浏览器验证：未点验真实右键菜单禁用态、Toolbars
  checkbox 通过浮动状态解锁、真实键盘/焦点/宿主合并效果，均为 NOT VERIFIED。
- 仅做静态核对与 JSON 语法校验；未改 Rust、Corner 或其它工作树。
