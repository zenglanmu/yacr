# 机械设计域 UI 复刻第 29 轮：Heads-up 视图工具栏整体显示/隐藏（2026-12-25）

本轮按官方 `View (Heads-Up)` 整体开关语义，为机械设计域的浮动 Heads-up
视图工具栏增加真实的显示/隐藏入口：机械 View 菜单在 Task Pane 之后新增
“视图工具栏”复选框行，点击后翻转 chrome-local session 状态，浮动工具栏
据此只隐藏视图工具栏自身（13 项按钮与其下拉菜单不渲染）；再次点击可恢复。
Confirmation Corner 是独立功能，仍按其既有门控渲染，不随工具栏隐藏。工具栏内部的 13 项按钮、两个下拉
菜单（隐藏/显示、视图设置）、标准视图菜单、打开菜单的点击抑制逻辑与
Confirmation Corner 挂载都保持原样，Task Pane / CommandManager / 托盘等
其它机械 chrome 不受影响。**不新增 CAD 命令、IPC、浏览器存储或 i18n key**；
状态只存在于会话内，关闭应用后回到默认“显示”。

## 1. 本轮改动

| 文件 | 内容 |
|---|---|
| `apps/desktop-ui/src/domains/mechanical/headsup-visible-store.ts`（新） | session 可见性 store：默认 `{ visible: true }`；导出 `headsupVisibleSnapshot`（快照对象，菜单勾选用）/ `headsupToolbarVisible`（布尔 selector，工具栏 gate 用）/ `subscribeHeadsUpVisible` / `setHeadsUpVisible` / `toggleHeadsUpVisible` / `resetHeadsUpVisibleState`；快照 `Object.freeze` 不可变，set 重复当前值不发布，toggle 每次发布一次，订阅者集合可退订；无 storage/DOM/IPC/命令/React |
| `apps/desktop-ui/src/ribbon/actions.ts` | 新增 `SHELL_ACTIONS.headsupToolbar = 'headsupToolbar'`（位于 `taskPane` 之后），仅此一个 action token |
| `apps/desktop-ui/src/shell/shell-value.ts` | `runAction` 在 `taskPane` 分支之后新增 `else if (action === 'headsupToolbar') toggleHeadsUpVisible();`；不调用 `submitCommand` / `invoke` / 存储 |
| `apps/desktop-ui/src/domains/mechanical/menu.ts` | `VIEW_DISPLAY` 在 `mechanical.menu.task_pane` 之后新增 `mechanical.menu.headsup_toolbar`：`labelKey: 'mechanical.headsup.label'`（复用既有 zh `视图工具栏` / en `View toolbar`）、`icon: 'view'`、`action: SHELL_ACTIONS.headsupToolbar`，无 `command`、无 `pendingKey` |
| `apps/desktop-ui/src/domains/mechanical/menu-state.ts` | `mechanicalMenuChecked` 新增该 id 的 checked = `headsupVisibleSnapshot().visible`；其余行仍返回 `undefined`；文件头注释同步 |
| `apps/desktop-ui/src/domains/ui/DomainMenuBar.tsx` | 为机械域名新增 `useSyncExternalStore(subscribeHeadsUpVisible, headsupVisibleSnapshot, headsupVisibleSnapshot)`（其它域沿用 `NO_MECHANICAL_SUBSCRIBE` / `NO_MECHANICAL_SNAPSHOT` no-op），使菜单打开的复选框随 store 重渲染；concept resolver/订阅不变 |
| `apps/desktop-ui/src/domains/mechanical/HeadsUpToolbar.tsx` | 组件通过 `useSyncExternalStore(subscribeHeadsUpVisible, headsupToolbarVisible, headsupToolbarVisible)` 读取**布尔** selector（不是 `{visible}` 快照对象）；拆成 `shellVisible = renderedDomain(...) === 'mechanical' && shell.documentVisible` 与 `toolbarVisible = headsUpVisible && shellVisible`。`!shellVisible` 仍 `return null`（沿用既有域/文档门控）；`!toolbarVisible` 不 early return，只把 `<div className="sw-headsup">` 与其三个 portal 菜单条件隐藏，`<MechanicalConfirmationCorner />` 留在 gate 之外继续渲染并按自身门控显示。13 项数据模型、菜单、分隔符、按钮渲染与 Corner 挂载未改 |
| `apps/desktop-ui/test/mechanical-headsup.test.ts` | 新增 store 默认/不可变/幂等/订阅/退订/重置断言与 `headsupToolbarVisible` 为布尔（隐藏时 snapshot 对象仍 truthy 而 selector 为 false）；组件使用该布尔 selector、不把 `headsupVisibleSnapshot` 对象传入 hook、`toolbarVisible` 仅包住 13 项 toolbar、Corner 位于 gate 之外、隐藏/恢复后 13 项顺序不变；View 行 label/icon/action/无 command/紧跟 Task Pane；i18n 复用既有 key（无新增）；无 storage/React/DOM 扫描；保留既有 13 项/分组/分隔符/菜单/Corner 相关断言 |
| `apps/desktop-ui/test/mechanical-headsup-visible.test.ts`（新） | 本轮专项：store 语义与无 storage/DOM/IPC/命令/React；**回归测试**“toolbar gate selector 返回 boolean，绝不把 truthy 快照对象当 gate”（`Boolean(headsupVisibleSnapshot()) === true` 时 `headsupToolbarVisible() === false`）；组件源码断言使用 boolean selector 且不含 `headsupVisibleSnapshot,`；`SHELL_ACTIONS` token 唯一且非 CAD 命令/非命令选择器；`runAction` 分支位置与无命令/IPC/存储；View 面板 8 项顺序（Task Pane 后追加）、label/icon/action；`mechanicalMenuChecked` 跟随 store；组件隐藏时只包住 13 项 toolbar、Corner 仍在 gate 外渲染、恢复 13 项；Task Pane/CommandManager/托盘 store 不受影响；DomainMenuBar 机械域订阅与 no-op；i18n 无新 key；改动文件 ≤1000 行 |
| `apps/desktop-ui/test/mechanical-domain.test.ts` | View display 面板 8 项、末尾两项 `task_pane` → `headsup_toolbar`、label/icon/action/无 command/非 pending；Heads-up 仍 13 项 |
| `apps/desktop-ui/test/mechanical-entrypoints.test.ts` | 新行是已登记 chrome-local shell action、无 command、非 pending |
| `apps/desktop-ui/test/mechanical-menu-checked.test.ts` | 新增 View Toolbar checked 跟随 store（默认勾选、隐藏取消、toggle 切换、忽略 host grid、订阅通知、与 Task Pane store 独立）；near-miss id 不借用；resolver 代码扫描含 `headsupVisibleSnapshot()` 与 id；DomainMenuBar 导入/订阅/no-op 断言与 6 个 `useSyncExternalStore` hook 计数；fixture hooks 先于 early return |
| `apps/desktop-ui/test/mechanical-taskpane-toggle.test.ts` | View display 精确顺序加入 `mechanical.menu.headsup_toolbar` 并更新为 8 行；既有 Task Pane 行/分支断言保留 |
| `apps/desktop-ui/test/mechanical-help-center.test.ts` | Help Center 从真实 menu/ribbon 派生：新增 `headsupToolbar` action 行（无 source hintKey → `mechanical.headsup.label.hint` 命名候选，目录无此 key 故不可见）使条目 151→152、候选 118→119、隐藏候选 110→111；explicit 33 / backed 8 / visible 41 不变 |

**i18n**：View 行复用既有 `mechanical.headsup.label`（zh-CN `视图工具栏` / en
`View toolbar`），**未修改** `crates/cad-ui-core/i18n/zh-CN.json` / `en.json`，
未新增 key。**不变**：Rust、TaskPaneOrder、`MechanicalConfirmationCorner.tsx` /
`confirmation-corner.ts`、其它机械工具栏（Task Pane / CommandManager / 托盘）、
headsup 13 项数据、hide/show 与 view-settings 菜单、方向菜单、Corner 门控。

**存储策略**：明确选择 **session-only**（不写 localStorage）。`View (Heads-Up)`
开关与 Task Pane 折叠、CommandManager 开关同属 chrome-local 会话状态，关闭
应用回到默认显示；本轮不新增任何持久化键。

**Corner 说明**：Confirmation Corner 仍在 `MechanicalHeadsUpToolbar` 的同一
fragment 中单点挂载（既有断言保留），其自身 `confirmationCornerActive` 门控
与源文件未改。`View (Heads-Up)` 开关只隐藏视图工具栏本体（13 项按钮与三个
portal 下拉菜单）；`<MechanicalConfirmationCorner />` 位于 toolbar 条件之外，
在机械域且文档可见时照常渲染并由自身门控决定是否显示。只有既有的
`shellVisible`（非机械域 / 无文档）仍让整个组件返回 `null`，行为不变。

**真实宿主探针修复**：初版组件把 `useSyncExternalStore` 返回的
`{ visible: boolean }` 快照对象直接用于 `toolbarVisible = headsUpVisible &&
shellVisible`，对象恒为真，导致 View 菜单勾选已取消但
`.sw-headsup[role=toolbar]` 仍在 DOM/可见（主控探针 afterCount=1, afterVisible=395）。
现改为读取 `headsupToolbarVisible` 布尔 selector，并补“对象恒 truthy / selector
返回 false”的回归测试与组件源码断言；Corner 独立显示修复保持不变。

## 2. 主控最小验证命令（本 lane 未运行）

```text
(cd apps/desktop-ui && node --test test/mechanical-headsup.test.ts \
  test/mechanical-headsup-visible.test.ts test/mechanical-domain.test.ts \
  test/mechanical-entrypoints.test.ts test/mechanical-menu-checked.test.ts \
  test/mechanical-taskpane-toggle.test.ts test/mechanical-help-center.test.ts \
  test/mechanical-confirmation-corner.test.ts \
  test/mechanical-headsup-hide-show.test.ts \
  test/mechanical-headsup-view-settings.test.ts \
  test/mechanical-headsup-orientation.test.ts)
(cd apps/desktop-ui && npx tsc --noEmit)
python3 scripts/check-i18n.py
python3 scripts/check-file-size.py
```

扩展示例会跑 `(cd apps/desktop-ui && npm test)`（tsc + 全部前端测试）
与 `(cd apps/desktop-ui && npm run build)`。

## 3. 证据边界

- 按本轮分工要求，本 lane **没有运行任何测试、类型检查或构建命令**，也未使用
  系统截图工具；因此上述命令输出、`tsc`、打包与真实宿主渲染均为
  **NOT RUN / NOT VERIFIED**。
- 未在真实宿主中点击 View 菜单验证工具栏消失/恢复、13 项恢复、复选框
  aria-checked、隐藏时 Corner 仍显示，以及焦点/键盘/窄宽度/移动端行为：**NOT VERIFIED**
  （仅 store 行为测试与源码契约断言）。
- Help Center 条数变化（151→152）是依据冗余度分析得出的：新 action 仅出现于
  本菜单行、无已有同 token 去重、无目录 hint key；最终仍以主控运行
  `mechanical-help-center.test.ts` 为准。
- 未改 Rust / `TaskPaneOrder` / Corner 源文件 / i18n 目录；Windows、macOS、
  Android、Web 运行时 **NOT VERIFIED**。
