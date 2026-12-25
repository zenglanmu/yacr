# 第 101 轮机械设计域：CommandManager 自定义页签（lane `customtabs`）

分支：`solidworks/r101-customtabs`；工作树
`/home/zenglanmu/sources/rust/yacr-worktrees/r101-customtabs`（基于 main
`b5d282354`，含第 100 轮全部工作）。

全部验证 **NOT RUN**（本 lane 只编辑源码、测试与文档，由主控统一运行）。

## 范围

仅前端，chrome-local 持久化；不改 Rust、命令表（`commands/catalog*.ts` 只读）、
帮助中心静态条目、`.ymodel` 或任何 IPC。新增 CommandManager 自定义页签：
New Tab → 自动落在已有页签右侧 → Rename Tab → 在 Commands 页把 catalog 命令
拖到自定义页签，或用目标页签下拉 + 添加到页签按钮完成同样操作；重置同时清空
自定义页签。

## 官方流程对应（`docs/solidworks-2026-ui-reference.md`）

- **Customize → New Tab**：右键机械 CommandManager 页签 → `Customize` 打开既有
  `CommandManagerCustomizeDialog`；CommandManager 页新增“Custom Tabs”区，
  `New Tab` 按钮调用 `createCustomTab(state, t('ribbon.custom_tab_default_name'))`，
  新页签 id 为 `custom-<n>`（现有最大编号 + 1），默认名来自 i18n（en `New Tab`，
  zh `新建页签`）。对话框每次打开时不会自动建页签，由 `New Tab` 按钮显式创建。
- **新页签出现在现有页签右侧**：`DomainRibbonBand` 用
  `[...tabs, ...customTabRibbonTabs(customTabs.tabs, COMMAND_CATALOG)]` 追加，
  注册页签恒在左、自定义页签恒在右（唯一确定的插入顺序）；隐藏/顺序存储仍以
  id 为键，右键 `Tabs` 显隐、`Move Tab Left/Right`、`Ctrl+Page Up/Down` 循环、
  浮动页签都走同一份 `realTabs`，自动覆盖自定义页签。
- **Rename Tab**：Custom Tabs 区每个自定义页签行有内联输入框 + `Rename Tab`
  按钮（Enter 等价提交）。提交经 `customTabNameErrorKey` 校验
  （必填、1–40 字符、禁止控制字符与首尾空白），错误时在该行显示
  `role="alert"` 的 i18n 错误文案；合法时调用 `renameCustomTab` 并
  `setCustomTabs`。同一名称允许重复（id 才是身份）。
- **Delete Tab**：删除按钮调用 `deleteCustomTab` 并 `setCustomTabs`，同时清理
  `ribbon-display-store` 中该 id 的 hidden 引用与 saved order 引用，避免之后
  `custom-<n>` 编号复用时继承陈旧布局状态。
- **Commands 拖放**：Commands 页命令行带 `draggable`（仅 `command` 类型且
  当前 `COMMAND_CATALOG` 中存在该 token 时可拖），`onDragStart` 用
  `event.dataTransfer.setData(CUSTOM_TAB_DRAG_MIME, token)`；Custom Tabs 区的
  页签行是 drop 目标（`onDragOver` preventDefault、`onDrop` 读取同一 MIME），
  经 `addCommandToCustomTab` 写入。CommandManager 处于模态对话框打开状态，
  band 页签条被 backdrop 覆盖不可达，因此 drop 目标放在对话框的页签行；
  这正是任务允许的“dialog 的自定义页签行”入口。
- **键盘等价路径**：Commands 页顶部有目标页签 `<select>`（`aria-labelledby`
  由关联 `<label>` 提供；默认第一个自定义页签，无自定义页签时禁用并显示
  “请先新建自定义页签”提示），每行有 `Add to Tab` 按钮，与拖放共用
  `addCommandToCustomTab`。命令已存在于目标页签、非 catalog 命令或 action 行
  时按钮禁用并给出 `customize_add_unavailable` 提示；拖放 start 对不可添加行
  `preventDefault`，drop 端再次用 catalog 校验。
- **重置清空**：
  - 对话框底部 `Reset Tab Layout to Default`（`ribbon-tab-reset`）同时调用
    `resetRibbonDisplayState()` 与 `resetCustomTabs()`；`ribbonResetItem` 新增
    可选 `hasCustomTabs` 参数（默认 false，纯函数向后兼容），存在自定义页签时
    重置按钮也可用。
  - Toolbars 页 `Reset to Defaults`（Context Toolbar + QAT 范围）在
    `resetToolbarsToDefaults` 中追加 `resetCustomTabs()`；原 Context Toolbar/QAT
    重置行为不变，禁用的 `toolbarsAtDefaults` 条件保持原样。
  - band 右键菜单的 `Reset Tab Layout to Default` 行同样以
    `ribbonResetItem(ribbonDisplay, customTabs.tabs.length > 0)` 计算启用状态，
    执行时也调用 `resetCustomTabs()`。

## 纯模型（`apps/desktop-ui/src/domains/ui/custom-tabs.ts`）

- 类型：`CustomTab { id; name; commands }`、`CustomTabsState { tabs }`。
- 常量：最多 **8** 个自定义页签；名称最多 **40** 个字符；每页签最多 **32** 条
  命令；id 前缀 `custom-`；名称/默认名/页签标签/面板标题/错误文案的 i18n key
  常量；拖放 MIME `application/x-yacr-custom-tab-command`。
- 纯函数（全部接受 `CustomTabsState`、返回新的冻结状态或 `null`，输入不变）：
  - `createCustomTab(state, name)`：名称非法或到达 8 个上限返回 `null`；新页签
    追加在列表末尾，初始无命令。
  - `renameCustomTab(state, id, name)`、`deleteCustomTab(state, id)`。
  - `addCommandToCustomTab(state, id, command)`：**拒绝重复**（返回 `null`）、
    拒绝空/首尾空白/控制字符 token、未知页签返回 `null`、32 条上限返回 `null`；
    token 是否在当前 catalog 中不在此校验。
  - `removeCommandFromCustomTab(state, id, index)`：未知页签/越界/非整数索引
    返回 `null`。
  - `emptyCustomTabs()`：稳定的空冻结状态（纯模型层的“空重置”）。
  - `customTabNameErrorKey(name)`：非空 → `ribbon.customize_tab_name_required`；
    含控制字符或首尾空白 → `ribbon.customize_tab_name_invalid`；按
    `Array.from` 计字符数超过 40 → `ribbon.customize_tab_name_too_long`；
    合法 → `null`。
- 渲染辅助：
  - `customTabCatalogEntry(token, catalog)`：当前 catalog 查表（与
    `command-suggestions` 一致，重复 id 取后出现者）。
  - `customTabCommandItems(tab, catalog)`：每行从 catalog 取 `labelKey`/`icon`，
    生成 `{ command: entry.id, large: true }` 的 **大按钮 + 文字**；未知 token
    在渲染时过滤（数据保留）；重复 token 只渲染一次。
  - `customTabRibbonTab(tab, catalog)` / `customTabRibbonTabs(tabs, catalog)`：
    一个自定义页签对应一个 `RibbonTab`，`labelKey` 为合成的
    `ribbon.custom_tab_label`、`label` 为用户字面名称；内含一个
    “Commands”面板；无已知命令时不产生面板（不伪造空按钮）。

## Store（`apps/desktop-ui/src/domains/ui/custom-tabs-store.ts`）

- 单一 localStorage key：`yacr.mechanical.customTabs`，写入
  `{ "version": 1, "tabs": [{ "id", "name", "commands" }] }`。
- `parseCustomTabsStorage(raw)`：坏 JSON、错 version、非对象、`tabs` 非数组、
  超过 8 个页签、字段类型错误、非 `custom-<n>` id、重复 id、非法名称、非字符串
  命令、超过 32 条命令、超长原始载荷（> 131072 字符）一律返回 `null`；未知字段
  忽略；同一页签内重复命令在 hydrate 时折叠。
- `setCustomTabs(state)`：复制并冻结输入；相同状态不发布不写入；写入单 key。
- `resetCustomTabs()`：删除存储 key（即使内存已空也删除陈旧条目）、发布空冻结
  快照，状态变化时才通知；不写回空默认。
- `customTabsSnapshot` / `subscribeCustomTabs` / `hydrateCustomTabs` /
  `reloadCustomTabsForTests` / `setCustomTabsStorageForTests`；所有存储访问
  try/catch；无 IPC/命令/DOM（除 `globalThis.localStorage`），不引用 React。
- 导入时 `hydrateCustomTabs()`；订阅通过 `useSyncExternalStore` 在 band 与
  dialog 中使用。

## 边界（诚实声明）

- **只有自定义页签可加命令**：内置页签仍是静态注册数据，本构建不把按钮写入
  内置页签，也不提供假的“可拖到内置页签”入口；UI 中 `customize_custom_tabs_boundary`
  明示该边界。
- **只有 catalog 命令可被钉到自定义页签**：`Commands` 浏览器中 `command` 行且
  token 存在于 `COMMAND_CATALOG` 时可拖/可添加；action 行与不在 catalog 中的
  命令行仍可 `Run`，但 `Add to Tab` 禁用并显示 `customize_add_unavailable`。
  已存储但当前 catalog 不认识的 token 渲染时跳过，不会使 band 崩溃。
- **简化界面不显示自定义页签**：仅普通机械 CommandManager 由 chrome 传入
  `showCustomTabs={mechanical && !simplified}`；band 默认 `showCustomTabs=false`，
  仅在 `below && showCustomTabs` 时追加；BIM 等 above 域与简化界面不显示。
- **不持久到文档**：自定义页签只在 chrome localStorage 单 key；不写 `.ymodel`、
  不新增 IPC 命令、不改帮助中心静态条目（帮助中心仍只收集
  `MECHANICAL_RIBBON_TABS` 常量，自定义页签不进入）。切换域/重启后仍在
  chrome 中，但换机器/清浏览器存储即丢失。
- 不持久化“页签被拖到 band 条上”的 drop 目标（模态 backdrop 下不可达）；
  调整页签顺序仍走既有 Move Tab / 对话框 Move Up/Down / 顺序 store。

## 其它改动

- `DomainRibbonBand.tsx`：新增 `showCustomTabs?: boolean`；新增
  `useSyncExternalStore(subscribeCustomTabs, customTabsSnapshot, customTabsSnapshot)`;
  用 `allTabs` 组装注册页签 + 自定义页签（右侧）；`realTabs` 顺序、隐藏、循环、
  右键菜单、浮动、对话框仍基于同一 `realTabs`；对话框收到 `allTabs`；右键
  重置行/分支清空自定义页签；不新增 DOM listener、不接触 localStorage/IPC。
- `CommandManagerCustomizeDialog.tsx`：CommandManager 页新增 Custom Tabs 区
  （New Tab、逐行内联重命名 + Rename Tab + Delete Tab + 错误提示 + drop 目标）；
  Commands 页新增目标页签 `<select>`、拖放属性与每行 Add to Tab 按钮；
  底部与 Toolbars 重置清空自定义页签；`resetRow` 计入自定义页签。
- `chrome.tsx`：仅普通机械 CommandManager 传 `showCustomTabs`。
- `components/ContextMenu.tsx` / `commands/context-menu.ts`：`ContextMenuItem`
  新增可选字面 `label`，渲染 `item.label ?? t(item.key)`；`ribbonTabVisibilityTab`
  新增可选 `label` 并带到 visibility 行，使右键 Tabs 菜单显示自定义页签名称。
  内置行保持只带 `key`。
- `ribbon-tab-visibility.ts`：`RibbonTabVisibilityTab` 可选 `label`；
  `ribbonTabVisibilityItems` 仅在存在字面名称时复制 `label`。
- `ribbon-tab-reset.ts`：`ribbonResetItem(snapshot, hasCustomTabs = false)`，
  仅扩展启用条件，菜单行文案与结构不变。
- `commandmanager-customize.css`：新增 mechanical 作用域的
  custom-row / name-input / error / target / hint / add / draggable 样式。
- i18n：`zh-CN.json` 与 `en.json` 成对新增 17 个
  `ribbon.custom_tab*` / `ribbon.customize_*` 键；键集一致。

## 测试

- 新增 `apps/desktop-ui/test/custom-tabs.test.ts`：纯模型 id/上限/非法名/重复
  拒绝/未知 token 渲染过滤/深冻结/输入不变；store 默认 hydrate、单 key 写入
  形状、重复状态 no-op、坏 JSON/错 version/错误类型/超限/超长载荷、坏数据回退
  空、存储抛出、重置删 key 与通知、reload/hydrate；band/chrome/dialog 源码级
  断言（右侧追加、仅普通机械、store 订阅、New Tab/Rename/Delete/拖放/Add 按钮/
  重置清空、无新 IPC/命令）；CSS mechanical 作用域；i18n 双目录键集与文案；
  文件 ≤1000 行。
- 更新精确源码断言测试：
  - `mechanical-commandmanager-customize.test.ts`：`resetRow` 新签名、底部
    重置同时清 custom tabs、band 向 dialog 传 `allTabs`。
  - `mechanical-simplified-commandmanager.test.ts`：chrome band 调用新增
    `showCustomTabs={mechanical && !simplified}`；band dialog 传 `allTabs`。
  - `domain-ribbon-placement.test.ts`：同一 chrome 调用串。
  - `ribbon-tab-order.test.ts`：band `realTabs` 由 `allTabs` 排序；reset 行新
    签名。
  - `commandmanager-commands-tab.test.ts`：dialog `resetRow` 新签名。
  - `context-toolbar-preference.test.ts`：dialog 底部重置箭头同时清 custom tabs。
  - `domain-ribbon-tab-visibility.test.ts` / `commandmanager-float.test.ts` /
    `ribbon-tab-reset.test.ts`：band reset 行 `ribbonResetItem(ribbonDisplay,
    customTabs.tabs.length > 0)`。
  - `context-menu.test.ts`：ContextMenu 标签渲染为
    `{item.label ?? t(item.key)}`。
- 未改：`mechanical-help-center.test.ts`（帮助中心静态条目不变）、
  `commands/catalog*.ts`、任何 Rust 文件。

## 主控验证命令（全部 NOT RUN）

```bash
cd /home/zenglanmu/sources/rust/yacr-worktrees/r101-customtabs

# 本轮新增/直接受影响的前端测试
(cd apps/desktop-ui && node --test \
  test/custom-tabs.test.ts \
  test/mechanical-commandmanager-customize.test.ts \
  test/commandmanager-commands-tab.test.ts \
  test/mechanical-simplified-commandmanager.test.ts \
  test/domain-ribbon-placement.test.ts \
  test/domain-ribbon-tab-visibility.test.ts \
  test/ribbon-tab-order.test.ts \
  test/ribbon-tab-reset.test.ts \
  test/commandmanager-float.test.ts \
  test/context-toolbar-preference.test.ts \
  test/context-menu.test.ts)

# 全量前端：tsc --noEmit + node --test test/*.test.ts
(cd apps/desktop-ui && npm test && npm run build)

# 静态门禁
python3 scripts/check-i18n.py
python3 scripts/check-file-size.py
python3 scripts/check-file-naming.py
```

无 Rust 改动，无需 Rust 门禁；主控若跑全量门禁按仓库既有清单执行。

## 证据边界

- **NOT RUN**：`cargo test` / `cargo build` / `cargo check` / `cargo clippy` /
  `cargo fmt --check`。
- **NOT RUN**：`npm test`、`npm run build`、`npx tsc`、`node --test`、任何截图或
  浏览器/桌面 UI 运行。
- **NOT VERIFIED**：类型检查、测试通过、真实 DOM 拖放、真实 CommandManager
  渲染、像素/布局/性能。
- 本 sub-agent 执行的唯一非构建检查：`python3` 解析两份 i18n JSON 并确认键集
  一致且新增键非空；`grep`/`wc` 核对文件行数与关键源码断言所依赖的字面串。
