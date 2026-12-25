# 机械设计域 Manager Pane 页签拖动重排与顺序持久化（第 35 轮）

本轮为机械左侧 Manager Pane 的四个真实 primary 管理器页签增加拖动重排，并把顺序与
显隐一起持久化到原有唯一键。拖动接线、store 转换与持久化形态对齐既有 Task Pane
rail 拖动实现（`moveTaskPaneTab` / versioned key / HTML5 drag / 尾随 click 抑制），
作为额外一致性功能，不改 Task Pane、Corner、Rust 宿主、IPC、命令路由器、文档或 i18n key。

## 1. 存储键与形状

- **唯一 localStorage 键**：`yacr.mechanical.managerPaneTabs`
  （`MANAGER_PANE_TABS_STORAGE_KEY`），无新增 key。
- **版本化 JSON（v2）**：`{"version":2,"hidden":[...],"order":[...]}`，
  `MANAGER_PANE_TABS_STORAGE_VERSION = 2`。
- **`hidden` 语义不变**：只包含真实 primary id，按注册顺序写出；`active` 不写入
  本键，仍由 `manager-store.ts` 的 `yacr.mechanical.managerActive` 单独保存。
- **`order`**：始终包含四个真实 primary id（`mechanical.tree`、
  `mechanical.properties`、`mechanical.configurations`、`mechanical.display`）各一次，
  hidden 项也保留其顺序位置。
- **v1 兼容**：`{"version":1,"hidden":[...]}` 仍可 hydrate，hidden 保留，order 使用
  注册默认顺序；读入 v1 不会写回，也不清 key。
- **order 容错**：数组中的未知 id、secondary id、非字符串项和重复项被过滤；缺失的
  真实 primary 按注册顺序补齐；非数组/坏 order 回退默认顺序。修复 order 不会丢弃
  合法 hidden 集。`hidden` 缺失/非数组/隐藏全部四项仍按原有语义整体回退默认。
- **损坏存储安全**：属性访问、`getItem`、`setItem`、`removeItem` 抛错全部 try/catch；
  内存态仍可移动/显隐/重置。

## 2. 语义与边界

- **拖动来源**：仅四个 primary 页签按钮带 `draggable` 与
  `data-manager-id`；secondary（active mates/drawing）、More、Instructor、关闭按钮、
  分隔条均不参与拖动。拖动不触发右键菜单（`onContextMenu` 仍只有 primary 页签一处），
  也不打开 More。
- **dataTransfer**：`dragstart` 写入真实 primary id（`text/plain`），
  `drop` 读取并在空传输时回退到组件 state，再用 `isPrimaryManagerTab` 校验。
- **落位规则**：以目标按钮垂直中线（`clientY` 上下半区）决定 before；下半区解析为
  当前完整 order 中的下一项，末项为 `null`（末尾）。drop 调用 `moveManagerTab`。
- **不切 active**：拖动事件自身不调用 `setMechanicalManager`；`dragend` 后 150ms
  内以及拖动期间的尾随 click 被 `managerSuppressClickUntil` 抑制，不会激活页签。
- **move 语义**：未知 id、未知 `beforeId`、`beforeId === id`、无变化的移动均返回
  `false`，不发布、不写存储；真实变化发布新的冻结快照并写一次存储。hidden 集与
  active manager 均不变。隐藏项保留完整 order 槽位。
- **hidden 语义**：至少一个 primary 可见（隐藏最后一个仍拒绝）；隐藏 active primary
  时切到**当前 order 中第一个可见 primary**（不是注册顺序）；active secondary 不被抢占。
- **reset**：`resetManagerTabs()` 清除该键并恢复默认（全可见 + 注册顺序）；只有显隐
  或顺序真正变化时才通知监听者。默认态 reset 仍清残留 key 但不通知。
- **弹窗**：`ManagerPaneTabsDialog` 按 `snapshot.order` 显示四行（勾选/最后可见禁用
  保持）；本弹窗不新增拖拽（拖拽只在 Manager Pane 条带）。
- **DomainTray 渲染**：仍先按 `visibleManagerTabs(hidden)` 过滤 hidden，再把列表按
  `managerTabsSnapshot().order` 排序；既有 active fallback 改为取排序后的首项
  （默认顺序下行为不变）。宽度、`right-click Customize`、More/secondary、Instructor、
  drawer/panel 逻辑均未改。
- **无新命令/IPC/其他 key/i18n**：未新增 CAD 命令、IPC、`@tauri-apps`、sessionStorage、
  indexedDB、其它 `yacr.*` key 或 i18n key。

## 3. 改动文件

- `apps/desktop-ui/src/domains/mechanical/manager-tabs-store.ts`：schema v2
  `{hidden,order}`、v1 兼容、order 过滤/补齐/回退、不可变快照、`managerTabOrderSnapshot`、
  `moveManagerTab`、隐藏 active 按当前 order 回退、reset 覆盖顺序、持久化顺序、
  try/catch、测试 seam。
- `apps/desktop-ui/src/domains/mechanical/manager-tabs.ts`：新增纯 helper
  `orderedManagerTabs` / `visibleManagerTabsInOrder`；既有 `visibleManagerTabs(hidden)`、
  菜单模型与导出契约保持不变。
- `apps/desktop-ui/src/domains/ui/DomainTray.tsx`：订阅 order、按 order 排序可见
  primary、四个页签按钮的 HTML5 拖动/落位/click 抑制接线、CSS 引入。
- `apps/desktop-ui/src/domains/mechanical/mechanical-manager-drag.css`：新增机械域
  拖拽态（grab/grabbing、拖动源淡化）与 before/after 2px 指示线，仅作用于
  `.sw-tray__tabs .sw-tray__tab`。
- `apps/desktop-ui/src/domains/mechanical/ManagerPaneTabsDialog.tsx`：按
  `snapshot.order` 渲染顺序；不新增拖拽；勾选/禁用/关闭/焦点行为保持。
- `apps/desktop-ui/test/mechanical-manager-drag.test.ts`：新增。覆盖 v2/v1 兼容、
  order 过滤与补齐、隐藏保位、move 前后/末尾/未知/无变化/不切 active、active 按
  order 回退、重启 hydrate、reset 清唯一 key、坏/抛错存储、rail 排序与拖动接线源码
  契约（dataTransfer、上下半区/末项 beforeId、click 抑制、不切 active）、弹窗顺序且
  不加拖拽、CSS 机械域作用域与仅装饰、i18n 键不增、单 key/无 IPC、文件 ≤1000 行。
- `apps/desktop-ui/test/mechanical-manager-pane-tabs.test.ts`：适配 v2——版本断言升为 2、
  持久化载荷增加 `order`、坏负载列表改用 version 3、弹窗行断言改读 `orderedTabs`；
  既有显隐/active/最后可见/重置/阻塞存储/菜单/弹窗断言保留未放宽。
- 本文件。

## 4. 保留的既有断言

以下未修改或仅因 v2 持久化形状/弹窗顺序行名做了必要适配，未放宽语义：

- `mechanical-manager-pane-tabs.test.ts`：四真实 primary、Customize 菜单、显隐 store
  不可变快照、隐藏 active 切首可见、最后可见守卫、reset、存储损坏回退、弹窗结构与
  焦点、CSS 作用域与 i18n 标签、文件行数。
- `mechanical-manager-chrome.test.ts`：四 primary、More/secondary、右键菜单计数、
  tray 不直接碰 storage、active fallback 行与 Instructor/分隔条。
- `mechanical-manager-active.test.ts`：active 单独 key、隐藏 active 持久化 fallback、
  隐藏非 active 不写 active、tray/store 契约。
- `mechanical-display-manager.test.ts`：DisplayManager 页签与托盘调度断言。

## 5. 验证状态（**NOT RUN**）

按本轮分工要求，**没有运行任何测试、类型检查或构建命令**；以下全部为 **NOT RUN**，
需由主控在合入前执行：

```text
(cd apps/desktop-ui && node --test test/mechanical-manager-pane-tabs.test.ts test/mechanical-manager-drag.test.ts)
(cd apps/desktop-ui && node --test test/mechanical-manager-chrome.test.ts test/mechanical-manager-active.test.ts test/mechanical-display-manager.test.ts)
(cd apps/desktop-ui && npm test)
(cd apps/desktop-ui && npm run build)   # 仅当主控需要验收前端构建
```

主控最小测试命令：

```text
(cd apps/desktop-ui && node --test test/mechanical-manager-pane-tabs.test.ts test/mechanical-manager-drag.test.ts test/mechanical-manager-chrome.test.ts test/mechanical-manager-active.test.ts test/mechanical-display-manager.test.ts)
```

未验证点：

- 上述 Node 单测、`tsc --noEmit`、`npm test` 与 `npm run build` 全部 **NOT RUN**。
- 真实浏览器/WebView 的 HTML5 dragstart/dragover/drop/dragend 顺序、`clientY` 落位、
  尾随 click 抑制与 `localStorage` 跨重启 hydrate **NOT RUN**；单测仅注入内存 fake、
  源码级检查 TSX 接线。
- 真实宿主截图/交互证据 **NOT RUN**（本轮要求不使用系统截图工具，未跑截图基础设施）。
- 拖动指示线在当前横向页签条带上的视觉观感未做真实像素/截图验证。
- Windows/macOS/Android/Web 运行时 **NOT VERIFIED**；结论仅限源码与合成契约层。
- 未改 Rust/TaskPane/Corner/i18n key，未新增命令、IPC 或其它存储键。
