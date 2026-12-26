# 第 105 轮机械设计域：重排自定义页签命令顺序（lane `customtabreorder`）

分支：`solidworks/r105-customtabreorder`；工作树
`/home/zenglanmu/sources/rust/yacr-worktrees/r105-customtabreorder`（基于 main
`aa2130555`，含第 104 轮全部工作，其中第 101/103/104 轮已交付自定义页签新建/重命名/删除、
命令添加与“已添加的命令”列表 + 移除）。

全部验证 **NOT RUN**（本 lane 只编辑源码、测试与文档，由主控统一运行）。

## 范围

仅前端，chrome-local 展示状态；不改 Rust、ribbon 静态页签、帮助中心条目、命令表、
`.ymodel`、存储键（仍为 `yacr.mechanical.customTabs`，version 1）、序列化字段或任何 IPC。
目标是在 Customize → Commands 页，当目标页签为**自定义页签**时，给“已添加的命令”列表的
每一行增加**上移 / 下移**，从而改变该类页签内命令的渲染顺序。

## 纯模型（`apps/desktop-ui/src/domains/ui/custom-tabs.ts`）

- 新增导出类型 `CustomTabCommandDirection = 'up' | 'down'`（可剥离语法，无 enum/namespace）。
- 新增 `canMoveCustomTabCommand(state, tabId, index, direction): boolean`：
  - 页签不存在、索引非整数、索引越界、空 `commands` → `false`；
  - `'up'` 在 index 0 为 `false`，`'down'` 在最后一位为 `false`；其余为 `true`。
  - 供对话框决定按钮禁用（本轮对话框实际用 `index === 0` 与
    `index === activeCustomTargetTab.commands.length - 1` 两个显式边界，与 helper 语义一致）。
- 新增 `moveCommandInCustomTab(state, tabId, from, to): CustomTabsState | null`：
  - 页签不存在 / `from`、`to` 非整数 / 任一越界 / `from === to` / 空列表 → 返回 `null`，
    调用方不得写 store；
  - 否则复制 `commands`，`splice(from, 1)` 后 `splice(to, 0, moved)`，通过
    `freezeStateWithAdditions` 返回新的冻结 state；
  - `to` 始终是被移动命令的**最终索引**（上移传 `index - 1`、下移传 `index + 1`）；
  - 其它自定义页签、`additions`、页签 id/name 等字段逻辑上不变（只有目标页签的 `commands`
    变化）；输入 state 及其 `commands` 数组不被修改。
  - 未知 catalog token 也按普通字符串参与重排（与现有添加/移除一致）。
- 既有 `addCommandToCustomTab`、`removeCommandFromCustomTab`、内置页签追加相关函数未改。

## 对话框 UI（`apps/desktop-ui/src/domains/ui/CommandManagerCustomizeDialog.tsx`）

- 仅在 `.cm-customize__custom-additions` 区（`activeCustomTargetTab !== null`，即目标页签
  为自定义页签）的每个 `.cm-customize__added-row` 内，“移除”按钮左侧新增两个 ghost Button：
  - 上移：`className="cm-customize__move cm-customize__reorder"`，文本与 aria-label 前缀
    `ribbon.customize_move_up`，`aria-label={`${t('ribbon.customize_move_up')} ${addedLabel}`}`，
    首行（`index === 0`）禁用，点击调用
    `moveCustomTabCommand(activeCustomTargetTab.id, index, index - 1)`；
  - 下移：同样式，文本/前缀 `ribbon.customize_move_down`，末行
    （`index === activeCustomTargetTab.commands.length - 1`）禁用，点击调用
    `moveCustomTabCommand(activeCustomTargetTab.id, index, index + 1)`。
  - `addedLabel` 沿用现有逻辑：已知 token 用 `itemLabel(t, entry)`，未知 token 用 token 文本；
    未知 token 行同样可上移/下移/移除。
- 新增 handler `moveCustomTabCommand(tabId, from, to)`：调用
  `moveCommandInCustomTab(customTabs, tabId, from, to)`；`next !== null` 时
  `setCustomTabs(next)` 写回既有 store 并清空 `addErrorKey`；`null` 时静默 no-op。
- 目标页签保持不变：handler 不调用 `setTargetTabId`；`tabId` 始终是当前
  `activeCustomTargetTab.id`，页签仍在 `customTabs.tabs` 中。
- 行 `key` 仍为 `${token}:${index}`，重排后 React 重新建立行；`data-added-command` 保留。
- **内置页签的追加命令列表**（`.cm-customize__builtin-additions`）**不加重排按钮**，
  保持插入顺序（本轮明确范围外）；该区只有原有“移除”按钮。
- 其余对话框行为（页签新建/重命名/删除、添加/拖放、内置追加、Reset to Defaults、目标选择器、
  Toolbars 页、footer）未改。

## CSS（`apps/desktop-ui/src/domains/ui/commandmanager-customize.css`）

- 新增机械作用域规则
  `:root[data-domain="mechanical"] .cm-customize__reorder { min-width: 0; padding: 0 4px; }`；
  上移/下移按钮复用既有 `.cm-customize__move` 的高度、字体、边框、hover/focus/disabled 样式，
  仅去掉 48px 最小宽度并收紧内边距，三按钮同行不挤掉行标签（行标签 `flex: 1 1 auto` +
  省略号）。所有 `.cm-customize` 选择器仍以 `:root[data-domain="mechanical"]` 开头。

## i18n

两目录成对新增（键集保持一致）：

- `ribbon.customize_move_up`：zh-CN“上移”，en "Move Up"；
- `ribbon.customize_move_down`：zh-CN“下移”，en "Move Down"。

复用的既有键不变：`ribbon.customize_remove_from_tab`、`ribbon.customize_builtin_commands`、
`ribbon.customize_builtin_empty` 等。TS/TSX 未新增硬编码中文；测试中既有/新增的中文仅为
catalog 值断言。

## 测试改动

- `apps/desktop-ui/test/custom-tabs.test.ts`
  - 导入 `canMoveCustomTabCommand`、`moveCommandInCustomTab`、`addCommandToBuiltInTab`；
  - 新增模型测试：上移/下移到首位/末位、`from === to`、越界（含负数/小数）、未知页签、
    空列表 → `null` 且输入不变；不可变/冻结；其它自定义页签与 `additions` 不受影响；
    未知 catalog token 可重排；`customTabCommandItems` 的按钮顺序随新命令顺序变化；
    重排后首/末位移除边界；`canMoveCustomTabCommand` 首/末禁用与非法入参；
  - i18n 键清单与中英文精确值加入两个新键。
- `apps/desktop-ui/test/builtin-tab-additions.test.ts`
  - 新增 `between` helper；对话框源码断言：`moveCommandInCustomTab` handler、
    `setCustomTabs(next)` 写 store、上移/下移 aria-label 与 onClick、
    首行/末行禁用表达式、`cm-customize__move cm-customize__reorder` 类组合；
  - 断言重排 handler 不含 `setTargetTabId`（目标保持）；
  - 截取 `.cm-customize__builtin-additions` 到 `.cm-customize__custom-additions` 之间源码，
    断言内置追加区不含 `customize_move_up/down`、`moveCommandInCustomTab`、
    `cm-customize__reorder`（内置区无重排）；
  - i18n 键清单/精确值加入新键；CSS 选择器清单加入 `.cm-customize__reorder`。
- 文件行数（本轮编辑后）：`custom-tabs.ts` 514、`CommandManagerCustomizeDialog.tsx` 978、
  `custom-tabs.test.ts` 848、`builtin-tab-additions.test.ts` 585、
  `commandmanager-customize.css` 628，均 ≤1000。

## 边界与证据

- 内置页签追加区不可重排（本轮范围）；其顺序仍为添加顺序，`withBuiltInAdditions` 未改。
- 未知 token 行可上移/下移/移除；catalog 不认识的 token 不渲染为 band 按钮，
  `customTabCommandItems` 仅在渲染时跳过它们，但命令数组顺序保留。
- 重排只影响自定义页签 band 的按钮顺序：`customTabCommandItems` 按 `tab.commands` 顺序生成
  `RibbonItem`，`customTabRibbonTab` 的 panel 项随之改变；不新增命令、不改命令表。
- 本次不运行任何测试/构建/检查/截图；所有结论以源码与测试断言为准，由主控统一验证。
  真实 UI 交互（点击上移/下移、focus 顺序、视觉布局）**NOT VERIFIED**。

## 主控验证命令（全部 **NOT RUN**）

```bash
(cd apps/desktop-ui && npm test)
(cd apps/desktop-ui && node --test test/custom-tabs.test.ts test/builtin-tab-additions.test.ts)
(cd apps/desktop-ui && npm run build)
python3 scripts/check-i18n.py
python3 scripts/check-file-size.py
python3 scripts/check-file-naming.py && python3 scripts/test-check-file-naming.py
git diff --check
```

说明：`npm test` 含 `tsc --noEmit` 与全部 `test/*.test.ts`；单文件 Node 运行验证两套相关契约。
以上命令在本 lane **全部 NOT RUN**。
