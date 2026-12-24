# 机械设计域 UI 复刻第 10 轮：Heads-up 视图定向下拉菜单（2026-12-25）

第 10 轮把机械域 Heads-up View Toolbar 的视图定向按钮
（`mechanical.headsup.isometric`）从“点击直接切等轴测”改为打开共享
`ContextMenu`，菜单按 `STANDARD_VIEWS` 的既有顺序列出七个真实标准视图
（top / bottom / front / back / left / right / isometric）。选择任一行统一经
既有 `shell.runStandardView(view)` 派发；等轴测仍可从本菜单或 ViewCube Home
进入。不新增命令名、IPC、存储或 i18n key；不可用视图保留并禁用；其它
Heads-up 项、分组、分隔、按钮 title/disabled 与 Confirmation Corner 挂载不变。

## 1. 实现

### 1.1 `apps/desktop-ui/src/domains/mechanical/headsup-orientation.ts`（新纯数据模型）

- `HEADSUP_VIEW_SECTION_ID = 'headsup.standard_views'`：单分区 id。
- `HEADSUP_STANDARD_VIEW_IDS`：每个标准视图的稳定 item id
  `headsup.view.<name>`（top/bottom/front/back/left/right/isometric）。
- `HeadSupStandardViewAvailability = (view) => boolean`：每视图可用性谓词；
  调用方从 `standardViewAvailable(shell, view)` 计算，模型不读 DOM/IPC/存储。
- `headsupStandardViewMenu(availability)`：由 `STANDARD_VIEWS` 生成七行，
  `key` 直接取既有 `labelKey`（`view.standard.*`），`command: null`（标准视图
  是携带 payload 的 typed 请求，不是 name-only 命令），`enabled` 由各视图
  availability 决定；禁用行保留。
- `headsupStandardViewForMenuId(id)`：把菜单 item id 反向解析为
  `StandardViewName`，非标准视图 id 返回 `null`。

### 1.2 `apps/desktop-ui/src/domains/mechanical/headsup.ts`

- 新增 `MECHANICAL_HEADSUP_ORIENTATION_ID = 'mechanical.headsup.isometric'`
  并在既有 item 上引用同一常量；item 的 id、labelKey、icon、group、
  `standardView: 'isometric'` 及九行顺序均未改变。

### 1.3 `apps/desktop-ui/src/domains/mechanical/HeadsUpToolbar.tsx`

- 仅对 `MECHANICAL_HEADSUP_ORIENTATION_ID` 的 onClick 改为：读取按钮
  `getBoundingClientRect()`，以按钮左下（`rect.left, rect.bottom`）为 anchor
  打开共享 `ContextMenu`；菜单经 `createPortal(..., document.body)` 渲染，
  避免被工具栏/浮层裁切。不再直接调用 `runStandardView('isometric')`。
- 菜单 `onRun` 先关闭菜单，再经 `headsupStandardViewForMenuId(item.id)` 命中
  标准视图后调用 `shell.runStandardView(view)`；不进入 `runCommand`。
  不可用行由共享 `ContextMenu` 渲染 disabled、跳过键盘遍历、不触发 onRun。
- Escape、菜单内 Home/End/方向键/Enter、菜单外按下、窗口 blur/resize/scroll
  关闭全部由共享 `ContextMenu` 处理，组件不新增监听器。菜单打开时再次点击
  该按钮：共享菜单的 outside pointerdown 先关闭，组件用指针抑制标记避免随后
  click 立即重开（键盘激活 `detail === 0` 不受影响）；点击其它按钮仍按原
  `shell.canCommand`/`runStandardView`/`runCommand` 路径执行，不被菜单吞掉。
- 工具栏不可见（非 mechanical 域或无可见文档）时关闭已打开的菜单；状态与
  ref 位于可见性早退之前，hook 顺序恒定。
- `.sw-headsup` 分组/分隔、`role="toolbar"`、aria-label、按钮 title/
  disabled、分组顺序、`<MechanicalConfirmationCorner />` 单次挂载均保持。
  未改 CSS、未改共享 `style.css`。

### 1.4 测试

- 新增 `apps/desktop-ui/test/mechanical-headsup-orientation.test.ts`：
  - 七个标准视图行的顺序、稳定 id、labelKey（来自 `STANDARD_VIEWS`）、
    `command: null` 与禁用状态；availability 被按 top→isometric 顺序询问；
    全禁用时七行仍在，全可用时全部 enabled；id→view 反向解析与非法 id 返回 null。
  - 组件静态契约：isometric 分支只做 `getBoundingClientRect()` +
    `setOrientationAnchor`，不含 `runStandardView`；菜单经 portal 到
    `document.body` 并渲染共享 `<ContextMenu>`；onRun 走
    `headsupStandardViewForMenuId` → `shell.runStandardView(view)` 且不调用
    `runCommand`；其它按钮仍保留 `shell.canCommand` /
    `shell.runStandardView(button.standardView)` / `shell.runCommand(button.command)`。
  - 无本地 keydown/pointerdown 监听（Escape/outside/keyboard 归共享菜单）；
    无新命令、IPC、存储、硬编码中文；菜单 labelKey 恰为既有七个
    `view.standard.*` 且 zh-CN/en 均有非空文案；相关文件 ≤1000 行。
- 既有 `mechanical-headsup.test.ts` 的分组、separator、唯一 token、CSS 范围与
  disabled 断言未放宽；原有 `shell.runStandardView(button.standardView)` 断言
  仍对其它标准视图分支成立。

## 2. 主控最小验证命令（本 lane 未运行）

```text
(cd apps/desktop-ui && node --test test/mechanical-headsup.test.ts test/mechanical-headsup-orientation.test.ts test/viewcube-context-menu.test.ts test/mechanical-confirmation-corner.test.ts)
(cd apps/desktop-ui && npx tsc --noEmit)
python3 scripts/check-i18n.py
python3 scripts/check-file-size.py
```

可选扩展：`(cd apps/desktop-ui && npm test)`（tsc + 全部前端测试）。

## 3. 证据边界

- 本 lane 按分工**未运行**任何测试或构建命令；上述命令输出待主控补录，当前
  全部 **NOT RUN**。
- 未修改 Rust、i18n 目录、共享 `style.css`、TaskPane/ToolPane/Copy/PMKeys/
  Confirmation Corner/Pointer 或 ViewCube 菜单；ViewCube Home 仍走既有等轴测。
- 未做真实宿主/GUI/浏览器或截图验证：未验证菜单实际渲染位置、七个标准视图
  在真实相机上的切换结果、禁用项 tooltip、再次点击/外部点击/Escape/键盘
  遍历/焦点与真实平台运行时；这些均为 NOT VERIFIED。
- 仅做静态核对：确认测试中的静态断言与实现文本一致。
