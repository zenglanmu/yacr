# 机械设计域 UI 复刻第 108 轮验收（lane `customizedrag`）

- 工作树：`/home/zenglanmu/sources/rust/yacr-worktrees/r108-customizedrag`
- 分支：`solidworks/r108-customizedrag`（基于 main `fda87786c`）
- 范围：仅前端（`apps/desktop-ui`）与测试/文档；**无 Rust 改动、无 i18n 新键、无存储键/IPC/命令**。
- 本 lane 只编辑源码、测试与本文档；**未运行**任何构建、测试、类型检查或截图命令
  （见下方全部 NOT RUN）。

## 1. 行为

Customize 对话框 Commands 页的两类“已添加命令”列表行现在都支持 HTML5 拖拽重排：

- 自定义目标：`.cm-customize__custom-additions` 列表（`activeCustomTargetTab.commands`）。
- 内置目标：`.cm-customize__builtin-additions` 列表（`activeTargetAdditions` =
  `builtInAdditionsFor(customTabs, tabId)`）。
- 每一行（`li.cm-customize__row.cm-customize__added-row`，保留 `data-added-command={token}`）加
  `draggable`：
  - `onDragStart`：`setData('application/x-yacr-added-command', token)`，同时
    `setData('text/plain', token)` 作为兼容；`effectAllowed = 'move'`。
  - `onDragOver`：`preventDefault()`、`dropEffect = 'move'`。
  - `onDrop`：`preventDefault()`；读
    `getData('application/x-yacr-added-command') || getData('text/plain')`；用当前列表求
    `from = commands.indexOf(source)`、目标行 `to = index`；仅当 `from >= 0 && from !== to`
    （且目标下标为整数且在列表范围内）时调用对应 move 回调，否则不做任何事。
  - 未使用局部拖拽状态，因此不需要 `onDragEnd` 清理。
- 成功移动后沿用既有 handler：自定义目标调 `moveCustomTabCommand(tabId, from, to)` →
  `moveCommandInCustomTab`；内置目标调 `moveBuiltInTabCommand(tabId, from, to)` →
  `moveBuiltInCommandInTab`；非 `null` 结果 `setCustomTabs(next)` 并 `setAddErrorKey(null)`。
- 上移/下移/移除按钮、首行禁用上移、末行禁用下移、`aria-label`（含行标签）、
  `cm-customize__move cm-customize__reorder` / `cm-customize__remove` 类名、
  `data-added-command`、空态提示（`role="status"`）、未知 token 显示为 `<code>{token}</code>`
  与不可用点击行为全部保持。
- 未知 token（模型里保留、目录里查不到）同样可拖拽并参与 `from` 查找。
- 拖拽/重排不改变目标页签（新增 `onMove` 接线不带 `setTargetTabId`），不动源列表/其它页签；
  模型纯函数不变，仍返回新冻结状态、不改输入。
- 列表的 `aria-label` 仍为既有的 `ribbon.customize_builtin_commands`（自定义与内置共用），
  视口内同一时刻只会渲染两段之一（`activeCustomTargetTab` 与 `activeBuiltInTargetTab` 互斥）。

## 2. 抽取结构（dialog 988 → 948 行）

为在文件行数上限内加入拖拽处理，把两类列表共用的行渲染抽成共享组件：

| 文件 | 行数 | 职责 |
|---|---|---|
| `apps/desktop-ui/src/domains/ui/AddedCommandsList.tsx`（新） | 104 | 共享列表渲染：`<ul className="cm-customize__list" aria-label={ariaLabel}>`、行 label/未知 token `<code>`、上移/下移/移除按钮（含首末禁用与 aria-label）、HTML5 拖拽事件（start/over/drop）与 `onMove(from, to)`/`onRemove(token)` 回调。内部用 `useI18n()`、`COMMAND_CATALOG`、`customTabCatalogEntry`、`itemLabel`（与旧 dialog 行渲染一致）。 |
| `apps/desktop-ui/src/domains/ui/added-command-drag.ts`（新） | 40 | 纯数据：`ADDED_COMMAND_DRAG_MIME = 'application/x-yacr-added-command'`；`addedCommandDropMove(commands, source, target)` 返回 `{ from, to }` 或 `null`（空 payload、源不在本列表、同一行、非整数/越界目标均 `null`）。无 React/存储/IPC/命令。 |
| `apps/desktop-ui/src/domains/ui/CommandManagerCustomizeDialog.tsx`（改） | 948 | 只保留状态、目标选择、空态提示与接线：`commands={activeTargetAdditions}` / `commands={activeCustomTargetTab.commands}`、`onMove` 分派到 `moveBuiltInTabCommand(activeBuiltInTargetTab.id, from, to)` / `moveCustomTabCommand(activeCustomTargetTab.id, from, to)`、`onRemove` 分派到 `removeBuiltInCommandFromTab` / `removeCustomCommandFromTab`。导入带显式 `.tsx` 的共享组件。 |

`CommandManagerCustomizeDialog.tsx` 的 `moveCustomTabCommand` / `moveBuiltInTabCommand` 及
`removeBuiltInCommandFromTab` / `removeCustomCommandFromTab` 实现原样保留；没有新增存储键、IPC、
CAD 命令或 Rust 改动；i18n 两个目录键集未改（复用既有 `ribbon.customize_*` 键）。

## 3. `to` 语义

读 `apps/desktop-ui/src/domains/ui/custom-tabs.ts`：`movedCommand(commands, from, to)` 先
`splice(from, 1)` 移除，再 `splice(to, 0, moved)` 插入，注释明确“`to` is the final index of the
moved entry”（与 r105/r106 测试一致）。因此拖拽 drop 传到 move handler 的 `to` 直接取目标行
`index`（即移除 `from` 后插入到目标位置），不需要 `to > from ? to - 1 : to` 的修正。纯测试
`added-command-drag.test.ts` 用 `moveCommandInCustomTab` / `moveBuiltInCommandInTab` 验证了
`LINE` 从 0 拖到 2 得到 `['CIRCLE', 'NOT_IN_CATALOG', 'LINE']`、`NOT_IN_CATALOG` 从 2 拖到 0
得到 `['NOT_IN_CATALOG', 'LINE', 'CIRCLE']`。

## 4. 边界

- **同列表内拖拽**：源 token 在当前列表 → `from = indexOf`；`from === to`（同一行）不调用
  `onMove`；首/末行拖拽照常可用，模型拒绝非法下标时状态不变。
- **跨列表拖拽不处理**：两段“已添加命令”列表互斥渲染，同一时刻只有一个；命令浏览器行拖拽
  携带的是既有 `application/x-yacr-custom-tab-command`（不写 `text/plain`），而拨放目标
  （`custom-tab` 行 / `builtin-target` 行）只读该 MIME，不消费本组件 payload；反过来，本组件
  行拖到上述目标行时 MIME 不匹配，`addCommandTokenToTab` 因空/非目录 token 无操作。本组件
  `onDrop` 在 payload 为空、token 不在当前列表（`indexOf < 0`）、同一行或目标非法时一律不调用
  `onMove`，因此不会改变目标页签或别的列表。
  - 注：若拖拽 payload 的 token 恰好也存在于当前列表（例如外部 `text/plain` 文本），按规格
    以当前列表的 `indexOf` 判定为同列表重排；HTML5 DnD 仅按 token 识别来源。
- **只读/空**：空列表时 dialog 渲染空态提示，不渲染列表组件；列表本身无额外只读态
  （沿用 r104–r106 行为，viewer 模式未单独门控这些按钮）。
- **未知 token**：模型保留、列表照常渲染 `<code>` 标签，可拖拽/参与 `from` 查找，move/remove
  仍走既有模型规则。
- **失败/非法**：`addedCommandDropMove` 对空 token、源不在本列表、同一行、非整数/负数/越界
  目标返回 `null`，组件直接返回，不调用 `onMove`；模型进一步拒绝非法 `from/to`，handler 保持
  `if (next === null) return;`。
- **UI 行为保持**：按钮文本/类名/aria-label、`data-added-command`、空态 `role="status"`、
  行 label（目录标签或未知 token `<code>`）与旧实现一致；列表 `aria-label` 不变。
- 无 `onDragEnd`（未使用拖拽局部状态）；未新增拖拽高亮 class（可选，未做）。

## 5. 测试改动

- 新增 `apps/desktop-ui/test/added-command-drag.test.ts`：
  - 纯测试 `ADDED_COMMAND_DRAG_MIME` 与 `addedCommandDropMove`：正常 `from/to`、未知 token
    可移动、空 payload、空列表、源不在本列表、同一行、负/越界/非整数目标、输入列表不变；
  - 与 `moveCommandInCustomTab` / `moveBuiltInCommandInTab` 联合验证 `to` 为最终下标语义；
  - 组件源码断言：两类列表共用的行 `draggable`、`onDragStart`/`onDragOver`/`onDrop`、
    两次 `preventDefault()`、自定义 MIME + `text/plain` 回退的 `setData`/`getData`、
    `effectAllowed = 'move'` / `dropEffect = 'move'`、`from = commands.indexOf(source)` 与
    `from < 0 || from === target` 拒绝、`onMove(move.from, move.to)`、上移/下移回调与首末禁用、
    remove 回调、aria-label/类名/未知 token `<code>`；
  - 组件/helper 不含 `runCommand`/`setTargetTabId`/`setCustomTabs`/`setAddErrorKey`/IPC/存储/
    硬编码 CJK；helper 无 React；行数 ≤1000。
- 更新 `apps/desktop-ui/test/custom-tabs.test.ts`：原 dialog 内行渲染的 `map`/`entry`/
  `data-added-command`/`<code>`/remove aria 断言迁移到共享组件（保持强度并同时断言 dialog
  传入 `commands={activeCustomTargetTab.commands}` 与 `onMove`/`onRemove` 接线）；dialog 侧
  新增 `<AddedCommandsList`、`role="status"`、无 `setTargetTabId` 断言；文件行数清单加入两个
  新文件。
- 更新 `apps/desktop-ui/test/builtin-tab-additions.test.ts`：原自定义/内置两段源断言迁移到
  组件 + dialog 接线（自定义 `onMove` 到 `moveCustomTabCommand`、内置 `onMove` 到
  `moveBuiltInTabCommand`，remove 接线分别到 `removeCustomCommandFromTab` /
  `removeBuiltInCommandFromTab`；目录标签/未知 token/按钮 aria/首末禁用/类名断言保留在共享
  组件文件上）；文件行数清单加入两个新文件。
- 既有模型测试（`custom-tabs.test.ts` 的 `moveCommandInCustomTab`、`builtin-tab-additions.test.ts`
  的 `moveBuiltInCommandInTab`）未改，仍覆盖 `from/to` 边界与不可变语义。
- `CommandManagerCustomizeDialog.tsx` 行数 948（≤1000），`AddedCommandsList.tsx` 104（≤1000），
  `added-command-drag.ts` 40（≤1000），三个测试文件分别 859 / 761 / 160 行（≤1000）。

## 6. 主控验证命令（全部 NOT RUN）

```text
NOT RUN  (cd apps/desktop-ui && node --test test/added-command-drag.test.ts)
NOT RUN  (cd apps/desktop-ui && node --test test/custom-tabs.test.ts)
NOT RUN  (cd apps/desktop-ui && node --test test/builtin-tab-additions.test.ts)
NOT RUN  (cd apps/desktop-ui && node --test test/commandmanager-commands-tab.test.ts)
NOT RUN  (cd apps/desktop-ui && npm test)
NOT RUN  (cd apps/desktop-ui && npm run build)
NOT RUN  python3 scripts/check-file-size.py
NOT RUN  python3 scripts/check-file-naming.py
NOT RUN  python3 scripts/check-i18n.py
NOT RUN  python3 scripts/check-architecture.py
```

本轮无 Rust 改动，`cargo test/check/build` 与截图命令未运行，也不由本 lane 运行。

## 7. 风险点

- 源码字符串断言测试对文本片段敏感：若后续格式化改动上述 handler/JSX 片段，需同步测试。
- 拖拽重排依赖 HTML5 DnD 的 `DataTransfer`；真实浏览器/WebKitGTK 的拖拽手感与 `text/plain`
  回退未在真实宿主验证（本轮 NOT RUN）。
- 跨列表拖拽按 token 识别：若将来允许同一 token 同时出现在同时渲染的两个列表中，需要额外的
  列表作用域标识才能区分来源；当前两段互斥渲染且命令浏览器使用独立 MIME，不存在该路径。
- 只读态/禁用态未新增：沿用现有 dialog 行为，viewer 模式对这两段列表按钮未单独门控。
