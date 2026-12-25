# 机械设计域 Manager Pane 自定义弹窗行拖动重排（第 38 轮）

本轮把机械左侧 Manager Pane 的自定义弹窗（`Customize Manager Pane Tabs`）里四行
真实 primary 管理器从“只按持久化顺序展示”扩展为可拖动重排，使用与
Manager Pane 条带拖动相同的 `moveManagerTab` 转换、`text/plain` 真实 manager id、
上下半区/末尾 `beforeId` 规则和尾随 click 抑制。仍是 chrome-local 展示状态，
不改命令、IPC、存储键、i18n 或 Rust/HeadsUpDragIn/Corner。

## 1. 行为

- **行顺序**：弹窗继续按 `managerTabsSnapshot().order`（v2 完整 primary 顺序）渲染
  四行；隐藏项仍占行位，可见顺序随重排同步更新。
- **拖动接线**：每行 `draggable`，`data-manager-id` 保留真实 primary id；
  `dragstart` 写入真实 id 到 `dataTransfer`，`drop` 读取并在空传输时回退到组件
  state，再用 `isPrimaryManagerTab` 校验；`dragover` / `dragleave` / `drop` /
  `dragend` 与条带实现一致。
- **落位规则**：以目标行垂直中线（`clientY`）判断上下半区；上半区 before 为目标行，
  下半区解析为当前完整 order 中的下一项，末行为 `null`（末尾）。drop 调用
  `moveManagerTab(sourceId, beforeId)`。
- **不误切复选框**：拖动期间及 `dragend` 后 150ms 内的尾随 click 在行 `onClick`
  中 `preventDefault` + `stopPropagation` 抑制，不切换复选框；行内 checkbox 的
  `checked` / `disabled`（最后可见禁用）/ `onChange`、label、关闭、焦点与 aria
  保持。
- **不切 active**：拖动事件不调用 `setMechanicalManager`；`moveManagerTab` 本身也
  不改 active，隐藏集与 active 均由 store 保持。
- **清理**：`drop` 和 `dragend` 都调用 `clearDrag()` 清空 `draggingId` 与
  `dropTarget`；行 class 使用 `is-dragging` / `is-drop-before` / `is-drop-after`。
- **隐藏保位**：`moveManagerTab` 继续保留 hidden primary 在完整 order 中的槽位，
  仅重排顺序；持久化仍是唯一键 `yacr.mechanical.managerPaneTabs` 的
  `{version:2, hidden:[...], order:[...]}`。
- **无新增能力**：未新增命令、IPC、`@tauri-apps`、存储键、sessionStorage、
  indexedDB、i18n key 或新的 CSS 体系；CSS 仅补机械域作用域的弹窗行拖动装饰。

## 2. 改动文件

- `apps/desktop-ui/src/domains/mechanical/ManagerPaneTabsDialog.tsx`：按 order 渲染
  四行并接线 HTML5 拖动重排、drop 落位、拖动态 class、尾随 click 抑制与清理。
- `apps/desktop-ui/src/domains/mechanical/mechanical-manager-pane-tabs.css`：新增
  机械域作用域的 `.sw-manager-tabs__row` 拖动光标、拖动源淡化与 before/after
  指示线（复用既有 token，无新 token 定义）。
- `apps/desktop-ui/test/mechanical-manager-drag.test.ts`：扩展弹窗行顺序/拖动接线
  源码契约、拖放落位 store 契约（上下半区/末尾/未知/无变化、隐藏保位、不切 active、
  v2 持久化 order），保留既有 store/rail/CSS/i18n/行数断言。
- `apps/desktop-ui/test/mechanical-manager-pane-tabs.test.ts`：补弹窗拖动接线与
  拖动 CSS token 断言，保留既有显隐/active/焦点/菜单/弹窗结构/CSS/i18n 断言。
- 本文件。

## 3. 验证状态（**NOT RUN**）

按本轮分工要求，**没有运行任何测试、类型检查或构建命令**；以下全部 **NOT RUN**，
需由主控在合入前执行：

```text
(cd apps/desktop-ui && node --test test/mechanical-manager-pane-tabs.test.ts test/mechanical-manager-drag.test.ts)
(cd apps/desktop-ui && npm test)
(cd apps/desktop-ui && npm run build)
python3 scripts/check-file-size.py
```

主控最小测试命令：

```text
(cd apps/desktop-ui && node --test test/mechanical-manager-pane-tabs.test.ts test/mechanical-manager-drag.test.ts)
```

未验证点：

- 上述 Node 单测、`tsc --noEmit`、`npm test` 与 `npm run build` 全部 **NOT RUN**。
- 真实浏览器/WebView 的 HTML5 dragstart/dragover/dragleave/drop/dragend 事件顺序、
  `clientY` 上下半区落位、拖动尾随 click 对 checkbox 的抑制以及 `localStorage`
  跨重启 hydrate **NOT RUN**；现有证明仅为源码级接线与注入内存 storage 的 store 测试
  设计。
- 拖动指示线在弹窗行上的真实视觉效果未做截图/像素验证；本轮未使用系统截图工具，
  未运行截图基础设施。
- Windows/macOS/Android/Web 运行时 **NOT VERIFIED**；结论仅限源码与合成契约层。
- 未改 Rust、`HeadsUpDragIn`、Corner、Task Pane rail；未新增命令、IPC 或存储键。
