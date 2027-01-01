# R61 验证记录：F2 命令历史文本窗口（command-history-window lane）

日期：2027-01-01。范围：`apps/desktop-ui` 前端 + i18n + 文档；无 Rust 改动。

## 交付

- **F2 只读命令历史文本窗口**：新增 `apps/desktop-ui/src/components/CommandHistoryWindow.tsx`，由
  `chrome-local` 状态 `shell.commandHistoryOpen` 控制，挂在唯一 Chrome 挂载点
  `components/ChromeSurfaces.tsx`；不新增 React root/第二棵树，不新增宿主 wire/命令，不改
  `cad_command` 历史记录。
- **内容与顺序**：复用 `commandWindowRows(shell.historyEntries, shell.status?.commandLog, t, units)`
  → `commandWindowText(rows, t)`。命令与拒绝句按 `historyEntries` 时间顺序（旧→新）渲染，拒绝句
  原文、不翻译用户输入；宿主 `commandLog` 回声按既有规则附在对应命令下。与 `TEXTSCR` 文本屏幕、
  命令行展开面板共用同一折叠与序列化，不维护第二份历史。
- **UI**：复用 `.text-screen` 外观（固定浮层），题头 `command.history`（“命令历史”），只读
  `<pre tabIndex={0}>`（可选择/复制、溢出滚动），空历史显示 `command.history_empty`；× 关闭按钮；
  底部提示 `command.history_window.hint`；`role="dialog"`、`aria-modal="true"`、`aria-label`；
  Tab 焦点限制在窗口内。
- **焦点/键盘**：打开时焦点进入 `<pre>`（空态进入窗口根）；`Esc` capture 关闭并阻止穿透到 shell
  的通用 Esc 分支；关闭时恢复打开前焦点，节点已卸载则回退 `.commandline__input` 或
  `.native-input`；`PageUp`/`PageDown`/`Home`/`End` 由纯函数
  `commands/history-window-scroll.ts::commandHistoryScrollTarget` 计算并滚动 `<pre>`；打开/更新时
  自动滚到底。
- **快捷键路由**：`layout/layout-surfaces.ts` 的 `history` 动作改为
  `toggle-command-history-window`（桌面/移动、textStep 与否均为该动作）；
  `layout/shell-shortcuts.ts` 的 `ShortcutTargets` 用 `setCommandHistoryOpen` 替代
  `setHistoryOpen`；`shell/use-shell-shortcuts.ts` 中 F2 分支保持在既有位置（在 Ctrl+9/Ctrl+1、
  accelerator/tool 分支与 `defaultPrevented` 守卫之后），经 `runShortcut('history')` 走同一 runner。
  outliner 行/场景页签的局部 F2 处理仍先 `stopPropagation`，不会被抢；F2 不再切换 `historyOpen`
  命令行历史面板（该面板仍由命令行自己的历史按钮开合），`Ctrl+9` 仍只切停靠命令行显示。
- **移动端**：F2 现在打开同一全局文本窗口（不再切命令栏历史 sheet）；sheet 仍由命令栏自身按钮
  开合。移动端 `commandLine` 动作仍为 `none`。

## i18n

新增 2 键（en/zh-CN 各 2 条，键数 11545 → **11547**）：
`command.history_window.close`、`command.history_window.hint`。
标题/空态复用既有 `command.history`/`command.history_empty`；关闭按钮 aria 用新键。

44 个 UI 计数断言文件由 `11545` 同步为 `11547`（均在 `apps/desktop-ui/test/`）：
`bim-r13-ui-registry.test.ts`、`bim-r14-registry.test.ts`、`bim-r15-registry.test.ts`、
`bim-r16-registry.test.ts`、`bim-r17-registry.test.ts`、`bim-r18-registry.test.ts`、
`bim-r19-registry.test.ts`、`bim-r20-registry.test.ts`、`bim-r21-registry.test.ts`、
`bim-r22-registry.test.ts`、`bim-r23-registry.test.ts`、`bim-r25-registry.test.ts`、
`bim-r26-registry.test.ts`、`bim-r27-registry.test.ts`、`bim-r28-registry.test.ts`、
`bim-r31-registry.test.ts`、`bim-r36-registry.test.ts`、`bim-r45-registry.test.ts`、
`bim-r47-curtain-panel-registry.test.ts`、`bim-r48-curtain-grid-positions.test.ts`、
`bim-r49-curtain-grid-name.test.ts`、`bim-r50-curtain-grid-material.test.ts`、
`bim-r51-curtain-by-face-registry.test.ts`、`bim-r52-registry.test.ts`、`detail-ellipse-panel.test.ts`、
`detail-scale.test.ts`、`drawing-fields-title-audit.test.ts`、`mechanical-balloon-size.test.ts`、
`mechanical-balloon-stack.test.ts`、`mechanical-balloon-stack-ui.test.ts`、
`mechanical-drawing-annotate-buttons.test.ts`、`mechanical-drawing-views-buttons.test.ts`、
`mechanical-hole-bspt-thread.test.ts`、`mechanical-hole-npt-thread.test.ts`、
`mechanical-hole-thread-groups.test.ts`、`mechanical-interference-ignore-hidden.test.ts`、
`mechanical-note-border-style.test.ts`、`mechanical-note-justify.test.ts`、
`mechanical-note-padding.test.ts`、`mechanical-section-pattern.test.ts`、
`mechanical-symbol-tool.test.ts`、`pending-copy.test.ts`、`revision-table-export.test.ts`、
`table-list-exports.test.ts`。

## 测试

新增 `apps/desktop-ui/test/command-history-window.test.ts`（7 项）：

1. `F2 toggles the global history window and Ctrl+9 keeps the command line`
2. `the window renders the full typed log in order, with refusals verbatim and echoed output`
3. `paging keys move the scroll container and clamp at its ends`
4. `the component is a read-only dialog over the one folded log`
5. `ChromeSurfaces is the one mount point and the stylesheet keeps text selectable`
6. `the shell routes F2 without stealing a local outliner/scene-tab F2`
7. `the new copy is bilingual and free of development wording`

同步更新：
- `test/shell-shortcuts.test.ts`：harness 改 `setCommandHistoryOpen`；桌面/移动/文本步断言 F2 走
  历史窗口（不再期待 `setHistoryOpen`）。
- `test/mobile-actions.test.ts`：`history` 动作断言改为 `toggle-command-history-window`（desktop/
  mobile、textStep 前后均同）；F2 不再在移动端代表命令栏 history sheet。
- 上述 44 个计数文件：`11545` → `11547`。
- `components/CommandLine.tsx`：历史面板按钮 `title` 去掉 `(F2)`（F2 已不驱动该面板；面板自身
  开合行为/测试不变）。

## 已运行检查（静态门禁）

- `python3 scripts/check-i18n.py` → `i18n OK: 11547 keys, 2 catalogs, keys/placeholders consistent, ...`
- `python3 scripts/check-file-size.py` → `file-size OK: 9385 code file(s), limit 1000 lines`
- `python3 scripts/check-file-naming.py` → `file-name OK`（无 part<数字> 路径）
- 前端测试/类型检查/构建 **NOT RUN**（本 lane 约束禁止运行 npm/node；`test/command-history-window.test.ts`、
  `test/shell-shortcuts.test.ts`、`test/mobile-actions.test.ts`、44 个计数文件与
  `npm test`（tsc + node --test）、`npm run build` 由主控合并后运行）。
- Rust 编译/测试/clippy **NOT RUN**（无 Rust 改动；本 lane 禁止 cargo）。
- 真实宿主截图 **N/A**（纯前端 Chrome 浮层，本轮未启动宿主；无真机/像素/焦点/滚动运行证据）。

## 边界与诚实说明

- 焦点/滚动/关闭与键盘行为只有源码契约和纯函数断言（`commandHistoryScrollTarget`），没有真实 DOM
  或浏览器运行；Tab 焦点限制基于 `aria-modal` + 窗口内可聚焦元素循环，未做屏幕阅读器/真机键盘验收。
- 宿主弹窗（`shell.popupOpen`）或另一个 `aria-modal` 对话框在上层时，本窗口的 Escape capture 处理
  直接让出（不先关闭本窗口、不吞上层按键）；该路径同样只有源码契约，未做真实宿主验证。
- `TEXTSCR`/`GRAPHSCR` 的宿主 `cad_status.textScreen` 文本屏幕路径未改动，仍独立存在；F2 窗口与
  其共用呈现/折叠但不共享宿主旗标。两者若同时打开没有互斥逻辑（本轮未处理）。
- F2 在聚焦输入框（含 outliner 重命名输入框）时仍由 shell 的全局分支处理（继承既有设计“F2 是文本
  字段不吞的全局加速键”）；outliner 行/场景页签自身 F2 由目标级处理并 `stopPropagation` 优先。
- i18n 计数若与本轮其它 lane 的键冲突，以主控合并后的统一 `check-i18n.py` 与计数同步为准。
