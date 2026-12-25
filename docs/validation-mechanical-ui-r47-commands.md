# 机械设计域 CommandManager Customize “命令”页签（第 47 轮）

本轮为机械设计域 CommandManager 的 Customize 对话框增加真实“Commands / 命令”
页签：在对话框顶部新增 `CommandManager`（现有内容，默认）与 `Commands` 两个
页签，`Commands` 页浏览传入的真实 `tabs` 中带 `command` / `action` 的命令并
显示真实命令列表并可运行。不新造命令、数据、IPC 或存储键，不改 Rust / Corner。

## 1. 纯 helper 与数据来源

- 新增 `apps/desktop-ui/src/domains/ui/ribbon-command-browser.ts`：纯数据，无 React /
  IPC / storage / 网络，只从传入的 `tabs`（Dialog props）遍历所有
  `panel` / `item` / 子分组（`panelItems`）与 split-button `variants`。
- 只收集带真实 `command` / `action` 且无 `pendingKey` 的 `RibbonItem`；
  `pendingKey` 项、无 dispatch token 项、`standardView` / `viewPreset` 项不出现。
- 按 `kind` + 规范化 value 去重（command 去空白并大写，action 去空白），
  首个 tab/panel 出现者优先。
- 条目字段：`id`、`labelKey`、可选 `label`、`icon`、`category`（来源 tab 的
  `labelKey`）、`search`、`kind`、`command`/`action`。
- 搜索匹配 `id`、`labelKey`、字面 `label`、dispatch token 与实际本地化 label；
  空查询返回原列表；`ribbonCommandEntryEnabled` 让 command 走 `canCommand`，
  action 恒启用。

## 2. Dialog 改动

- `CommandManagerCustomizeDialog.tsx` 顶部新增 `role=tablist`：`CommandManager`
  （`ribbon.customize_commandmanager_tab`，默认）与 `Commands`
  （`ribbon.customize_commands_tab`）；`role=tab` / `aria-selected` /
  `aria-controls` / `tabIndex`，支持左右箭头、Home、End 切换与焦点移动。
- `Commands` 页：搜索框（`type=search`，`ribbon.command_search` /
  `ribbon.command_search_placeholder`）、真实命令列表（icon / 本地化 label /
  token / 来源类别），`Run` 按钮（`ribbon.command_run`）；command 用
  `shell.canCommand` 控制 disabled 并经 `shell.runCommand` 派发，action 走既有
  `shell.runAction`；运行后关闭对话框以便看到效果。空结果 / `tabs` 为空均为
  `role=status` 空状态（`ribbon.command_empty`）。
- 原 `CommandManager` 页全部内容与行为保留：tabs 可见性 / 顺序 / 大按钮 /
  启用 / 重置 / 上下文工具栏，编辑仍立即生效；默认打开页、Escape、backdrop、
  关闭按钮与 focus 恢复不变。
- 样式扩展 `commandmanager-customize.css`，全部选择器保持
  `:root[data-domain="mechanical"] .cm-customize…`，含 tab 选中/焦点、列表滚动、
  disabled 与紧凑布局。

## 3. i18n 新增 key

`crates/cad-ui-core/i18n/{zh-CN,en}.json` 同步新增 6 个 key：

- `ribbon.customize_commandmanager_tab`：`CommandManager` / `CommandManager`
- `ribbon.customize_commands_tab`：`命令` / `Commands`
- `ribbon.command_search`：`搜索命令` / `Search commands`
- `ribbon.command_search_placeholder`：`搜索命令或操作` / `Search commands or actions`
- `ribbon.command_run`：`运行` / `Run`
- `ribbon.command_empty`：`没有匹配的命令。` / `No commands match your search.`

## 4. 测试改动

- 新增 `apps/desktop-ui/test/commandmanager-commands-tab.test.ts`：helper 遍历 /
  子分组 / variants / 去重 / 过滤 / pending 排除 / 搜索 / 真实 tabs / 启用规则；
  dialog tablist、默认页、搜索、Run 的 command/action/disabled、关闭、
  空状态、aria、键盘、focus/Escape、无新 IPC/storage、i18n、CSS、≤1000 行。
- 更新 `test/mechanical-commandmanager-customize.test.ts` 与
  `test/context-toolbar-preference.test.ts` 中原“dialog 不得出现 runCommand”的
  断言：保留禁止 `invoke(` / `queueCadCommand` / `cad_command` / 存储 / 网络；
  收紧为只允许唯一一次 `shell.runCommand(entry.command)` 并强制
  `shell.runAction(entry.action)`，不新增第二派发路径。

## 5. 改动文件

- `apps/desktop-ui/src/domains/ui/ribbon-command-browser.ts`（新）
- `apps/desktop-ui/src/domains/ui/CommandManagerCustomizeDialog.tsx`
- `apps/desktop-ui/src/domains/ui/commandmanager-customize.css`
- `apps/desktop-ui/test/commandmanager-commands-tab.test.ts`（新）
- `apps/desktop-ui/test/mechanical-commandmanager-customize.test.ts`
- `apps/desktop-ui/test/context-toolbar-preference.test.ts`
- `crates/cad-ui-core/i18n/zh-CN.json` / `en.json`
- 本文件

## 6. 验证状态（**NOT RUN**）

按本轮分工要求，**没有运行任何测试或构建命令**；以下全部为 **NOT RUN**，需由主控执行：

```text
(cd apps/desktop-ui && node --test test/commandmanager-commands-tab.test.ts test/mechanical-commandmanager-customize.test.ts test/context-toolbar-preference.test.ts test/mechanical-simplified-commandmanager.test.ts test/mechanical-help-center.test.ts)
(cd apps/desktop-ui && npm test)      # tsc --noEmit + 全部前端测试
(cd apps/desktop-ui && npm run build)
python3 scripts/check-i18n.py
python3 scripts/check-file-size.py
```

主控最小测试命令：
`(cd apps/desktop-ui && node --test test/commandmanager-commands-tab.test.ts test/mechanical-commandmanager-customize.test.ts test/context-toolbar-preference.test.ts test/mechanical-simplified-commandmanager.test.ts test/mechanical-help-center.test.ts)`。

未验证点：

- 上述 Node 单测、`npm test`、`npm run build` 与 i18n/文件大小脚本 **NOT RUN**。
- 未在真实 WebView/浏览器打开 Customize 对话框查看“命令”页签的视觉、滚动与
  键盘交互（本轮不使用截图工具）；渲染/布局仅为源码与合成契约层结论。
- 未做真实命令运行时派发验证（`LINE` 等真实命令在宿主的执行结果由既有接线
  负责）；`shell.canCommand` / `shell.runCommand` 仅由源码契约覆盖。
- Windows/macOS/Android/Web 运行时 **NOT VERIFIED**。
- 未修改 Rust / Corner；未新增命令、IPC 或存储键。
