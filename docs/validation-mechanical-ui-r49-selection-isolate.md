# 机械选择上下文工具栏增加 Isolate/Unisolate（第 49 轮）

本轮在 Mechanical 域已有 Selection Context Toolbar 中挂入两条真实会话可见性命令：
`ISOLATEOBJECTS` 与 `UNISOLATEOBJECTS`。它们作为既有命令的额外上下文入口，没有新增命令、
IPC、storage 或 i18n key，也没有修改 Feature Context Toolbar、上下文工具栏 `showOnSelection`
偏好、More、ARIA 或样式。未修改 Rust / Corner。

## 1. 数据与顺序

`apps/desktop-ui/src/domains/mechanical/selection-context-toolbar.ts` 在既有五行之后追加两行，
既有五行的相对顺序、命令/action 与标签图标保持不变：

| # | id | command | labelKey | icon |
|---|---|---|---|---|
| 1 | `mechanical.selection_toolbar.appearance` | `MATERIALS` | `mechanical.item.appearance` | `palette` |
| 2 | `mechanical.selection_toolbar.hide` | `HIDEOBJECTS` | `draw.kind.hideobjects` | `eyeOff` |
| 3 | `mechanical.selection_toolbar.zoom` | `ZOOM OBJECT` | `toolbar.zoom_object` | `fit` |
| 4 | `mechanical.selection_toolbar.properties` | action `SHELL_ACTIONS.properties` | `properties.panel` | `properties` |
| 5 | `mechanical.selection_toolbar.delete` | `ERASE` | `draw.kind.erase` | `erase` |
| 6 | `mechanical.selection_toolbar.isolate` | `ISOLATEOBJECTS` | `draw.kind.isolateobjects` | `layers` |
| 7 | `mechanical.selection_toolbar.unisolate` | `UNISOLATEOBJECTS` | `draw.kind.unisolateobjects` | `layers` |

- 选择尾部追加而不是插在 Hide/Zoom 之间，是为了保留参考五行连续顺序；既有
  `mechanical-row-context-menu.test.ts` 读取 `SELECTION_CONTEXT_TOOLBAR_ENTRIES.slice(0, 4)`
  的行菜单复用契约不受影响。
- 两行的 command、labelKey、icon 均与既有 `COMMAND_CATALOG` 中的
  `ISOLATEOBJECTS` / `UNISOLATEOBJECTS` 条目一致；两行没有 `action`。
- `ISOLATEOBJECTS` / `UNISOLATEOBJECTS` 本就在共享基座命令表与
  `SELECTION_REQUIREMENTS` 中（要求分别为 `count: 1` 与 `count: 0`），本轮未改命令域表。

## 2. 组件与准入

- `SelectionContextToolbar.tsx` 保持由 `SELECTION_CONTEXT_TOOLBAR_ENTRIES.map` 渲染，新增行自动
  进入同一 `role="toolbar"` 按钮行；点击仍走既有 `entry.command !== undefined` 分支调用
  `shell.runCommand(entry.command)`，`action` 仍走 `runAction`。
- `selectionContextToolbarEnabled` 仍对 command 行调用 `shell.canCommand(entry.command)`，
  没有本地选择数判断或特判。真实准入由共享
  `admitCommandText` / `canCommand` 决定：有选择时 `ISOLATEOBJECTS` 可执行；无选择时禁用并保留
  行（`draw.kind.isolateobjects.hint`）；`UNISOLATEOBJECTS` 无需选择，但无打开图纸时禁用。
- 选择工具栏仍只在既有 breadcrumbs `active` 且 `showOnSelection` 为真时渲染；隐藏语义未改。

## 3. 测试

更新 `apps/desktop-ui/test/selection-context-toolbar.test.ts`：

- 七行顺序、id、icon、labelKey、command/action 全量断言；id 唯一性与每行恰有一个派发 token；
  前四行保持供行菜单复用。
- 两条新行复用 `COMMAND_CATALOG` 既有条目的 command/icon/labelKey，非新命令表。
- `selectionContextToolbarEnabled` 以真实 `admitCommandText` 构建 `canCommand`：有选中时两行均启用；
  无选中时 isolate 禁用、unisolate 仍启用；无图纸时两行均禁用；禁用行仍在条目模型中。
- 既有 `enabled` 测试更新 `canCommand` 调用序列，包含两条新命令。
- 无新命令/IPC/storage 测试更新为六条既有命令集合；i18n 断言两行复用既有 `draw.kind.*` key。
- 既有的五行语义、属性 action 无命令、隐藏/位置断言、CSS 与 ≤1000 行检查保留。
- `apps/desktop-ui/test/context-toolbar-preference.test.ts` 的旧精确命令集合断言同步为
  `['ERASE', 'HIDEOBJECTS', 'ISOLATEOBJECTS', 'MATERIALS', 'UNISOLATEOBJECTS', 'ZOOM OBJECT']`，
  保留排序与无 IPC 等其它断言，不放宽。

## 4. 改动文件

- `apps/desktop-ui/src/domains/mechanical/selection-context-toolbar.ts`
- `apps/desktop-ui/test/selection-context-toolbar.test.ts`
- `apps/desktop-ui/test/context-toolbar-preference.test.ts`
- 本文件

## 5. 验证状态（**NOT RUN**）

按本轮分工要求，**没有运行任何测试或构建命令**；以下全部为 **NOT RUN**，需由主控执行：

```text
(cd apps/desktop-ui && node --test test/selection-context-toolbar.test.ts test/mechanical-row-context-menu.test.ts test/context-toolbar-preference.test.ts)
(cd apps/desktop-ui && npm test)      # tsc --noEmit + 全部前端测试
(cd apps/desktop-ui && npm run build)
python3 scripts/check-file-size.py
python3 scripts/check-i18n.py
```

主控最小测试命令：
`(cd apps/desktop-ui && node --test test/selection-context-toolbar.test.ts test/mechanical-row-context-menu.test.ts test/context-toolbar-preference.test.ts)`。

未验证点：

- 上述 Node 单测、`npm test`、`npm run build`、文件大小与 i18n 脚本 **NOT RUN**。
- 未在真实 WebView/浏览器观察七行工具栏的布局宽度、禁用态与选择后显示（本轮不使用截图工具）；
  只有源码与合成契约层结论。
- `ISOLATEOBJECTS` / `UNISOLATEOBJECTS` 命令本身的宿主机行为沿用既有实现，本轮未改、未复测。
- Windows/macOS/Android/Web 运行时 **NOT VERIFIED**。
- 未修改 Rust / Corner；未新增命令、IPC 或存储键。
