# 机械设计域 UI 复刻第 18 轮：选择上下文工具栏新增删除动作（2026-12-25）

第 18 轮在机械图形区 Selection Breadcrumbs 旁的选择上下文工具栏末尾新增一个真实“删除”
动作（`mechanical.selection_toolbar.delete`）。它复用既有 `ERASE` 路由命令、既有图标
`erase` 与既有文案键 `draw.kind.erase`；准入走共享 `shell.canCommand('ERASE')`，点击走
共享 `shell.runCommand('ERASE')`。不新增命令、IPC、事件、存储或 i18n key；不在本地清除
选择，也不宣称删除成功——宿主仍是唯一权威。

## 1. 改动文件

| 文件 | 内容 |
|---|---|
| `apps/desktop-ui/src/domains/mechanical/selection-context-toolbar.ts` | 在 `SELECTION_CONTEXT_TOOLBAR_ENTRIES` 末尾新增第 5 行 `mechanical.selection_toolbar.delete`：`icon: 'erase'`、`labelKey: 'draw.kind.erase'`、`command: 'ERASE'`；更新行说明注释 |
| `apps/desktop-ui/test/selection-context-toolbar.test.ts` | 更新并新增契约测试：5 行顺序/id/icon/labelKey/command-or-action、ERASE 由 `canCommand` 决定、删除经 `runCommand`、无本地选择清除/状态、无新命令 IPC 存储、i18n 复用、CSS 与 ≤1000 行；保留既有 4 动作、properties action、面包屑/指针断言 |
| `docs/validation-mechanical-ui-r18-seltoolbar.md` | 本记录 |

未改：`SelectionContextToolbar.tsx`（模型驱动，自动渲染第 5 行；通用 `onClick` 已按
`entry.command` 走 `runCommand`）、`SelectionBreadcrumbs.tsx`、`selection-breadcrumbs.css`、
两份 i18n 目录、Rust、FeatureToolbar、Copy10、Confirmation Corner 及其它工作树。

## 2. 工具条行（固定顺序）

| # | id | icon | labelKey | 分派 | enabled |
|---|---|---|---|---|---|
| 1 | `mechanical.selection_toolbar.appearance` | `palette` | `mechanical.item.appearance` | command `MATERIALS` | `shell.canCommand('MATERIALS')` |
| 2 | `mechanical.selection_toolbar.hide` | `eyeOff` | `draw.kind.hideobjects` | command `HIDEOBJECTS` | `shell.canCommand('HIDEOBJECTS')` |
| 3 | `mechanical.selection_toolbar.zoom` | `fit` | `toolbar.zoom_object` | command `ZOOM OBJECT` | `shell.canCommand('ZOOM OBJECT')` |
| 4 | `mechanical.selection_toolbar.properties` | `properties` | `properties.panel` | action `SHELL_ACTIONS.properties` | `shell.palettesAvailable` |
| 5 | `mechanical.selection_toolbar.delete` | `erase` | `draw.kind.erase` | command `ERASE` | `shell.canCommand('ERASE')` |

`ERASE` 是 `COMMAND_CATALOG` 既有命令（`draw.kind.erase` 与 `erase` 图标同样既有）；
`draw.kind.erase` 在 zh-CN（“删除”）与 en（“Erase”）中均已存在且非空，本轮未新增任何
i18n key。前 4 行的 id、顺序、分派与启用语义保持第 16 轮不变；properties 仍是唯一 action
行，从不经过 `runCommand`，删除行是 command 行，从不传 action。

## 3. 行为与边界

- 删除按钮由 `SelectionContextToolbar` 的通用 map 渲染：`title` 与 `aria-label` 共用
  `t(entry.labelKey)`，图标来自共享 `Icon`，禁用态为 `disabled={!enabled}`。
- 启用只由 `selectionContextToolbarEnabled` 进入 `shell.canCommand('ERASE')` 决定；
  `palettesAvailable` 不参与。`canCommand` 拒绝时按钮禁用，即使 palette 可用；`canCommand`
  允许且 palette 不可用时仍启用。所有命令行在 all-refusing shell 下均禁用。
- 点击经组件既有的 `if (entry.command !== undefined) shell.runCommand(entry.command);`
  发送 `ERASE`；组件没有删除专用分支，不捕获返回值、不本地修改选择、不设置“已删除”标志、
  不显示成功提示。是否删除、删除什么以及撤销记录由宿主权威决定。
- 工具条仍在 breadcrumbs 的同一 `<nav>` 内、D 指针 placement 与 `active` gate 未变；无下拉/
  popup/portal；无新增 CSS 规则，既有 compact/pointer-events/hover/focus/disabled/mobile
  规则原样保留。
- 无新命令词表、无 Tauri/IPC、无事件监听、无 localStorage/sessionStorage/indexedDB 或
  fetch/XMLHttpRequest；模型仍是纯数据 + 纯启用判断。

## 4. 测试覆盖（`apps/desktop-ui/test/selection-context-toolbar.test.ts`）

- 5 行顺序、唯一 id、icon/labelKey/command-or-action（末尾新增 delete 为 command `ERASE`）。
- 删除行的 icon/labelKey 与既有 `ERASE` 的 catalog 条目一致；`ERASE` 存在于 `COMMAND_CATALOG`。
- 删除行被 `canCommand('ERASE')` 单独启用/禁用，且不读取 `palettesAvailable`。
- 删除行经共享 `runCommand` 分支分派；组件不含 `ERASE`/delete 专用处理，不含本地选择清除
  或删除状态写入。
- 模型仅命名既有 4 个命令（`MATERIALS` / `HIDEOBJECTS` / `ZOOM OBJECT` / `ERASE`），
  模型与组件无新 IPC/存储/网络调用。
- i18n：删除行 labelKey 为既有 `draw.kind.erase`，双目录存在非空；工具条 family 仍只有
  aria-label 键；zh-CN/en 键集一致。
- CSS 作用域/紧凑/指针穿透断言与 ≤1000 行检查保持不变；既有 4 动作、properties action、
  面包屑挂载/pointer placement、active gate 断言全部保留。

## 5. 主控最小验证命令（本 lane 未运行）

```bash
(cd apps/desktop-ui && node --test \
  test/selection-context-toolbar.test.ts \
  test/selection-breadcrumbs.test.ts \
  test/mechanical-pointer-placement.test.ts)

(cd apps/desktop-ui && npx tsc --noEmit)
python3 scripts/check-i18n.py
python3 scripts/check-file-size.py
```

可选扩展：`(cd apps/desktop-ui && npm test)`（`tsc --noEmit` + 全部前端测试）。

## 6. 证据边界与未验证点

- 本 lane 按分工**未运行**任何测试、类型检查或构建命令；上述命令输出待主控补录，当前全部
  **NOT RUN**。
- 未修改两份 i18n 目录；未新增命令、IPC、存储键或事件。
- 未做真实宿主/GUI/浏览器/截图验证：工具条第 5 个按钮的真实渲染、`ERASE` 在真实选择上的
  宿主删除结果、撤销/重做与禁用灰态观感均为 **NOT VERIFIED**。
- 仅做静态核对：`git status --porcelain`、逐文件 `git diff`、行数统计
  （`selection-context-toolbar.ts` 82 行、`SelectionContextToolbar.tsx` 62 行、
  `SelectionBreadcrumbs.tsx` 160 行、`selection-breadcrumbs.css` 136 行、
  `selection-context-toolbar.test.ts` 437 行，均 ≤1000）。
