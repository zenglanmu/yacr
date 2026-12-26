# 第 106 轮机械设计域：重排内置页签追加命令顺序（lane `builtinreorder`）

分支：`solidworks/r106-builtinreorder`；工作树
`/home/zenglanmu/sources/rust/yacr-worktrees/r106-builtinreorder`（基于 main
`c5f83053d`，含第 105 轮全部工作，其中第 105 轮已实现自定义页签命令重排、第 103/104 轮已实现
内置页签追加命令的列表/移除）。

全部验证 **NOT RUN**（本 lane 只编辑源码、测试与文档，由主控统一运行）。

## 范围

仅前端，chrome-local 展示状态；不改 Rust、ribbon 静态页签、帮助中心条目、命令表、
`.ymodel`、存储键（仍为 `yacr.mechanical.customTabs`，version 1）、序列化字段或任何 IPC。
目标是在 Customize → Commands 页，当目标页签为**内置页签**时，给“已添加的命令”列表的
每一行增加**上移 / 下移**，从而改变该类页签 `additions` 数组的顺序；band 的
`withBuiltInAdditions` 按该顺序渲染追加面板。

## 纯模型（`apps/desktop-ui/src/domains/ui/custom-tabs.ts`）

- 内部共用 helper `movedCommand(commands, from, to): readonly string[] | null`，抽出原先
  `moveCommandInCustomTab` 里的数组移动逻辑：
  - `from`/`to` 非整数、任一越界、`from === to`、空数组 → `null`；
  - 否则复制数组，`splice(from, 1)` 后 `splice(to, 0, moved)` 返回新数组；不修改输入；
  - `to` 始终是被移动项的**最终索引**。
  - `moveCommandInCustomTab` 改为调用该 helper，对外行为不变。
- 新增导出类型 `BuiltInTabCommandDirection = 'up' | 'down'`（可剥离语法，无 enum/namespace）。
- 新增 `canMoveBuiltInCommand(state, tabId, index, direction): boolean`：
  - 未知页签、自定义页签 id（`custom-<n>`）、空 id、无 `additions`、空数组、
    索引非整数或越界 → `false`；
  - `'up'` 在 index 0 为 `false`，`'down'` 在最后一位为 `false`；其余为 `true`；
  - 与 `canMoveCustomTabCommand` 对自定义页签命令的语义对称。
- 新增 `moveBuiltInCommandInTab(state, tabId, from, to): CustomTabsState | null`：
  - 未知/自定义/空 `tabId`、该页签无 `additions`、空列表、`from`/`to` 非整数、任一越界、
    `from === to` → 返回 `null`，输入 state 不变，调用方不得写 store；
  - 成功时通过 `freezeStateWithAdditions` 返回新的冻结 state，`freezeAdditions` 同样按不可变
    方式重建每条 `additions` 数组；仅目标 `tabId` 的 additions 顺序改变，
    `tabs`（含自定义页签及其命令）与其它 `additions` 键的值不变；
  - 未知 catalog token 也按普通字符串参与重排（与添加/移除及自定义页签重排一致）；
    catalog 过滤仍只发生在 `builtInAdditionItems`/`withBuiltInAdditions` 渲染时。
- `addCommandToBuiltInTab`、`removeCommandFromBuiltInTab`、`builtInAdditionsFor`、
  `withBuiltInAdditions` 本身未改：band 渲染顺序直接随 `additions` 数组顺序变化。

## 对话框 UI（`apps/desktop-ui/src/domains/ui/CommandManagerCustomizeDialog.tsx`）

- 在 `.cm-customize__builtin-additions` 区（`activeBuiltInTargetTab !== null`）的每个
  `.cm-customize__added-row` 内，“移除”按钮左侧新增两个 ghost Button（与自定义页签行同构）：
  - 上移：`className="cm-customize__move cm-customize__reorder"`，文本与 aria-label 前缀
    `ribbon.customize_move_up`，`aria-label={`${t('ribbon.customize_move_up')} ${addedLabel}`}`，
    首行（`index === 0`）禁用，点击调用
    `moveBuiltInTabCommand(activeBuiltInTargetTab.id, index, index - 1)`；
  - 下移：同样式，文本/前缀 `ribbon.customize_move_down`，末行
    （`index === activeTargetAdditions.length - 1`）禁用，点击调用
    `moveBuiltInTabCommand(activeBuiltInTargetTab.id, index, index + 1)`。
  - 行列表改为 `activeTargetAdditions.map((token, index) => ...)`；`addedLabel` 沿用现有逻辑
    （已知 token 用 `itemLabel(t, entry)`，未知 token 用 token 文本），未知 token 行同样可
    上移/下移/移除；`data-added-command` 与“移除”调用保留。
- 新增 handler `moveBuiltInTabCommand(tabId, from, to)`：
  `moveBuiltInCommandInTab(customTabs, tabId, from, to)`；`next !== null` 时
  `setCustomTabs(next)` 写回既有 store 并 `setAddErrorKey(null)`；`null` 时静默 no-op。
- 目标页签保持不变：handler 不调用 `setTargetTabId`；`tabId` 始终是当前
  `activeBuiltInTargetTab.id`，页签仍在 `targetTabIds` 中。
- 自定义页签的“已添加的命令”列表与 `moveCustomTabCommand` handler、其它对话框行为
  （新建/重命名/删除页签、添加/拖放、内置目标列表、Reset to Defaults、目标选择器、
  Toolbars 页、footer）未改。
- 行数：`CommandManagerCustomizeDialog.tsx` 988 行（≤1000）；新增两行按钮复用 r105 的
  `.cm-customize__reorder`，未新增子组件文件。

## i18n / CSS

- 复用第 105 轮已有 `ribbon.customize_move_up` / `ribbon.customize_move_down`（两目录成对）；
  未新增键，未改两 catalog。TS/TSX 未新增硬编码中文。
- CSS 未改：`.cm-customize__move`（高度/边框/hover/focus/disabled）与
  `.cm-customize__reorder { min-width: 0; padding: 0 4px; }` 均为既有机械作用域规则，
  内置追加行复用同一类组合。

## 测试改动

- `apps/desktop-ui/test/builtin-tab-additions.test.ts`
  - 导入 `canMoveBuiltInCommand`、`moveBuiltInCommandInTab`；
  - 新增模型测试 `moveBuiltInCommandInTab reorders one built-in tab immutably and refuses bad indices`：
    上移/下移、首位/末位跳转、`from === to`、越界（含负数/小数）、未知页签、无 additions、
    自定义页签 id、空 id、空 state → `null` 且输入不变；结果冻结；`tabs` 与其它
    `additions` 键（及总数）不变；未知 catalog token 可重排；
  - 新增 `canMoveBuiltInCommand disables the first Move Up and last Move Down`：首/末禁用、
    中间可动、单条与空 state、非法入参、未知/自定义页签；
  - 新增 `withBuiltInAdditions follows the moved additions order for the rendered panel`：
    用空静态面板的内置页签验证重排后的 `additions` 让追加面板 items 顺序随之前后变化，
    旧 state 仍按旧顺序渲染；
  - 对话框源码断言更新：导入含 `moveBuiltInCommandInTab`；截取
    `.cm-customize__builtin-additions` 到 `.cm-customize__custom-additions` 之间源码，
    断言内置追加区现含上移/下移 aria-label、首/末禁用表达式、onClick 调用
    `moveBuiltInTabCommand(activeBuiltInTargetTab.id, index, index ± 1)`、
    `cm-customize__move cm-customize__reorder`、`activeTargetAdditions.map((token, index) => {`
    与既有移除调用（替换 r105 中“内置区无重排”的断言）；断言
    `moveBuiltInTabCommand` handler 调用模型、`setCustomTabs(next)`、`setAddErrorKey(null)`、
    `null` no-op，且不含 `setTargetTabId`；自定义列表断言保持不变；
  - 文件行数门禁含本套件与对话框（动态计算，均 ≤1000）。
- `apps/desktop-ui/test/custom-tabs.test.ts`：无需改动（自定义列表与 `moveCommandInCustomTab`
  断言、i18n 键断言、行数门禁仍成立；共享 helper 不改变其行为）。
- 文件行数（本轮编辑后）：`custom-tabs.ts` 581、`CommandManagerCustomizeDialog.tsx` 988、
  `builtin-tab-additions.test.ts` 751、`custom-tabs.test.ts` 848（未改）、
  `commandmanager-customize.css` 628（未改），均 ≤1000。

## 边界与证据

- 内置追加与自定义页签命令的重排对称：模型拒绝条件一致；对话框首行禁用上移、末行禁用下移；
  未知 token 可重排/移除；重排只改展示顺序，不新增命令、不改命令表。
- 持久化：排序结果随既有 `additions` 字段写入同一 key/version，由 store 现有 hydration/
  copy 路径保留；无需 schema 变更。
- band 渲染顺序随 `additions` 顺序变化（`builtInAdditionItems` 按数组顺序生成 items）；
  静态行仍先于追加面板，目录未知或与静态行重复的 token 在渲染时跳过。
- 本次不运行任何测试/构建/检查/截图；所有结论以源码与测试断言为准，由主控统一验证。
  真实 UI 交互（点击上移/下移、focus 顺序、视觉布局、持久化重载）**NOT VERIFIED**。
- 既有 `docs/compatibility.md` 中第 105 轮“内置页签追加不可重排”的历史记述本轮未改
  （本轮按要求只写本验证文档）。

## 主控验证命令（全部 **NOT RUN**）

```bash
(cd apps/desktop-ui && node --test test/builtin-tab-additions.test.ts test/custom-tabs.test.ts)
(cd apps/desktop-ui && npm test)
(cd apps/desktop-ui && npm run build)
python3 scripts/check-i18n.py
python3 scripts/check-file-size.py
python3 scripts/check-file-naming.py && python3 scripts/test-check-file-naming.py
git diff --check
```
