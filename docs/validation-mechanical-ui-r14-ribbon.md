# 机械设计域 UI 复刻第 14 轮：CommandManager 页签顺序自定义（2026-12-25）

本轮为机械 CommandManager 的页签右键菜单增加会话级顺序自定义：右键任一页签
后可“向左移动页签”/“向右移动页签”，点击只改写共享 `ribbon-display-store`
中的顺序列表，页签条、右键可见性列表和 `Ctrl+PageUp/PageDown` 循环都按该
顺序工作；当前活动页签、隐藏集合和大按钮带文字模式保持不变。不新增命令、
IPC、存储或文档属性，顺序仅存于模块级内存，关闭应用即恢复注册顺序。

## 1. 实现

- 新增 `apps/desktop-ui/src/domains/ui/ribbon-tab-order.ts`（纯 helper，无
  React/DOM/IPC/存储）：
  - `orderedRibbonTabs(tabs, order)`：按 `order` 中已知的真实 tab id 排序，
    忽略未知与重复 id；未列入的真实 tabs 按注册顺序追加；`order` 为
    `null`/`undefined`/空数组时原样返回注册顺序。不修改输入。
  - `moveRibbonTabOrder(tabs, order, id, direction: 'left' | 'right')`：返回
    新的**完整真实 id 顺序**（包含全部真实 tabs，便于 store 直接保存）；
    未知 id、首项左移、末项右移返回 `null`；不修改输入。
  - `ribbonTabOrderItems(tabs, order, id)`：返回
    `ribbon-tab-order-left` / `ribbon-tab-order-right` 两行，label key 为
    `ribbon.move_tab_left` / `ribbon.move_tab_right`，`command: null`，
    `enabled` 由 `moveRibbonTabOrder` 是否返回非 `null` 决定；动作行不带
    `checked`。
  - `ribbonTabOrderDirection(itemId)`：把菜单行 id 映射回 `left`/`right` 或
    `null`。
  - 可见性模块 `ribbon-tab-visibility.ts` 的 hidden set、last-visible 守卫与
    show-all 行未改动。
- `apps/desktop-ui/src/domains/ui/ribbon-display-store.ts`
  - `RibbonDisplaySnapshot` 新增 `order: readonly string[]`，默认冻结的空
    数组（即注册顺序）。
  - 新增 `setTabOrder(next)`：复制并冻结输入后发布新快照，保留 hidden 集合与
    `largeButtonsWithText`；`setHiddenIds`/`toggleLargeButtons` 也通过展开
    保留 `order`。
  - `resetRibbonDisplayState()` 恢复默认空顺序；发布仍为冻结快照。
  - 仍无 storage、DOM、IPC、React 或命令。
- `apps/desktop-ui/src/domains/ui/DomainRibbonBand.tsx`
  - 读取 `ribbonDisplay.order`；仅 below 放置的机械 CommandManager 应用它
    （above 放置使用冻结空顺序，与 hidden set 的处理一致）。
  - 用 `orderedRibbonTabs(tabs, tabOrder)` 生成 `realTabs`；`visibleTabs`、
    上下文页签搜索、页签条渲染、active 回退、右键可见性行、可见性切换、
    `Ctrl+Page` 循环全部基于 `realTabs`/`visibleTabs`。
  - 右键打开的 `tabMenu` 记录被右键页签的 `tabId`；菜单新增
    `ribbon-tab-order` 分区，位于 `ribbon-tab-visibility` 与
    `ribbon-button-display` 之间，两个既有分区保留；show-all 行保持在可见性
    分区末尾。
  - `onRun` 先处理两个移动行：用 `moveRibbonTabOrder` 计算新顺序，非 `null`
    时 `setTabOrder(next)`，随后关闭菜单并返回；不触碰 hidden set、大按钮
    模式或 active。
- i18n：`crates/cad-ui-core/i18n/zh-CN.json`、`en.json` 各新增
  `ribbon.move_tab_left`（“向左移动页签”/“Move Tab Left”）与
  `ribbon.move_tab_right`（“向右移动页签”/“Move Tab Right”）；未改其它文案
  或 key。

## 2. 测试契约（已编写，未在本分支运行）

- 新增 `apps/desktop-ui/test/ribbon-tab-order.test.ts`
  - `orderedRibbonTabs`：空/null/undefined 返回注册顺序；按已知顺序排序、
    忽略未知与重复、未列入项按注册顺序追加；不修改输入。
  - `moveRibbonTabOrder`：左/右移动、返回完整顺序、首项左移/末项右移/未知
    id/单页签/空列表返回 `null`；部分顺序先解析为完整顺序；输入不变。
  - `ribbonTabOrderItems`：两行稳定 id/key、`command: null`、无 `checked`；
    首/中/末/未知页签的 enabled 状态；方向映射。
  - store：默认空顺序并冻结；`setTabOrder` 复制/冻结/通知；移动不改 hidden
    与大按钮模式；可见性/显示模式切换保留 order；reset 清空。
  - 组件源码契约：`realTabs` 单一来源；渲染/可见性/循环均使用它；菜单三个
    分区顺序为 visibility → order → button display；移动分支写 store、关
    菜单、不改 hidden/大按钮/active；右键记录 tabId。
  - 行为契约：移动后 active 仍在、隐藏集合仍按新顺序过滤、`Ctrl+Page` 按
    新顺序循环；重挂载后顺序从 store 恢复。
  - 无命令/IPC/存储 token；两目录文案；文件 ≤1000 行。
- 更新既有测试：
  - `ribbon-display-store.test.ts`：默认顺序、冻结、reset、`setTabOrder` 导出。
  - `domain-ribbon-tab-visibility.test.ts`：菜单 section 数 2 → 3、顺序断言、
    `tabMenu` 类型与 tabId、可见性 rows/切换使用 `realTabs`；新增移动 key 与
    文案断言；last-visible 守卫断言未放宽。
  - `mechanical-cm-buttons.test.ts`：section 数 2 → 3、可见性 rows 使用
    `realTabs`、大按钮分支与 only-below/紧凑 class 断言保持。
  - `domain-ribbon-keys.test.ts`：未放宽现有可见性/快捷键断言（循环仍基于
    共享 store 派生的 `visibleTabs`；新顺序作为其上游来源由新套件覆盖）。

## 3. 主控最小验证命令（NOT RUN，本轮明确不运行测试/构建）

```bash
(cd apps/desktop-ui && node --test test/ribbon-tab-order.test.ts test/domain-ribbon-tab-visibility.test.ts test/mechanical-cm-buttons.test.ts test/domain-ribbon-keys.test.ts test/ribbon-display-store.test.ts)
(cd apps/desktop-ui && npx tsc --noEmit)
python3 scripts/check-i18n.py
python3 scripts/check-file-size.py
```

## 4. 未验证点

- **NOT RUN**：以上前端测试、TypeScript 类型检查、i18n/文件大小门禁以及任何
  构建或视觉验收均未在本轮运行（遵循本轮“不运行测试/构建、不用系统截图”的
  约束）。以上结论仅来自源码与静态契约测试编写，不是运行验收证据。
- 右键菜单在真实机械宿主中的布局、点击与键盘焦点操作 **NOT VERIFIED**。
- 顺序只在会话内有效，关闭/重载应用后恢复注册顺序（按需求设计，不落盘）。
- 其它载体、真实 GPU、性能与跨平台运行 **NOT VERIFIED**。
- 未改 Rust、Task Pane、MenuIcons、Copy6 或 Corner。
