# 第 103 轮机械设计域：命令可加到内置 CommandManager 页签（lane `builtintabs`）

分支：`solidworks/r103-builtintabs`；工作树
`/home/zenglanmu/sources/rust/yacr-worktrees/r103-builtintabs`（基于 main
`197da22bc`，含第 102 轮全部工作与第 101 轮自定义页签）。

全部验证 **NOT RUN**（本 lane 只编辑源码、测试与文档，由主控统一运行）。

## 范围

仅前端，chrome-local 持久化；不改 Rust、命令表（`commands/catalog*.ts` 只读）、
帮助中心静态条目（仍只收集 `MECHANICAL_RIBBON_TABS`）、`.ymodel` 或任何 IPC。
在既有 Customize → Commands 流程上补齐官方行为：Commands 页的命令既能加到
自定义页签，也能加到**内置机械页签**。内置页签的静态 rows 永不被修改，追加命令
在渲染时作为该页签末尾的一个额外 panel 呈现。

## 行为

- **内置页签追加面板**：`DomainRibbonBand` 在 `customTabStrip` 分支（仅普通
  机械 CommandManager，`below && showCustomTabs`）里先对注册 `tabs` 应用
  `withBuiltInAdditions(tabs, customTabs.additions, COMMAND_CATALOG)`，再在右侧
  拼接 `customTabRibbonTabs(customTabs.tabs, COMMAND_CATALOG)`；顺序为
  内置页签（含追加 panel）在前、自定义页签在右。页签对象只新增一个 panel：
  id `<tabId>.custom_additions`，titleKey `ribbon.customize_builtin_panel`
  （zh “自定义命令”，en “Custom Commands”）；`id`/`labelKey`/`label`/`icon`/
  `accent`/`contextual` 等字段保持不变，所以 hidden 集合、保存的顺序、键盘循环
  与浮动 store 继续按同一 id 生效。
- **命令来源**：追加按钮只来自当前 `COMMAND_CATALOG`（`labelKey`/`icon`/
  `command`），每个按钮 `large: true`（大按钮带文字），沿用共享 ribbon 面板的
  command 分派。catalog 不认识的已存储 token 在渲染时过滤（数据保留，不崩）。
- **与静态行去重**：`withBuiltInAdditions` 收集页签现有静态行（含 panels 的
  items、subgroups、split-button variants，排除 pending 行）的 command token，
  若追加 token 已静态存在于该页签则跳过，不重复渲染；同一 token 在 additions
  里重复只渲染一次；全部被过滤时不产生空 panel（页签对象原样返回）。
- **上限**：每个内置页签最多追加 **16** 条命令
  （`BUILT_IN_TAB_COMMANDS_MAX`）；达到上限后 `addCommandToBuiltInTab` 返回
  `null`，对话框对应行的 Add 按钮禁用并显示 `ribbon.customize_add_full`，
  drag 也不可启动。
- **对话框**：
  - 目标页签 `<select>` 现在包含内置页签（来自 `tabs` prop 中
    `!isCustomTabId(tab.id)` 的页签，optgroup 标签 `ribbon.customize_builtin_tabs`，
    标签走 `tabLabel(t, tab)`）与自定义页签（optgroup 标签
    `ribbon.custom_tabs_label`，用字面 `tab.name`）。默认仍优先第一个自定义
    页签，否则第一个内置页签；`targetTabId` 可存任意目标 id，选择失效时回退。
    下拉仅在目标列表为空时禁用（`targetTabIds.length === 0`，
    实际不会发生；保留 `ribbon.customize_no_custom_tab` 作为空状态提示）。
  - 添加：目标为自定义页签走 `addCommandToCustomTab`，目标为内置页签走
    `addCommandToBuiltInTab`；命令已在目标页签（静态行或 additions）显示禁用
    并提示 `ribbon.customize_add_duplicate`；非 catalog command 仍提示
    `ribbon.customize_add_unavailable`；添加失败（`null`）时在目标区显示
    `role="alert"` 的 `ribbon.customize_add_unavailable`。
  - 拖放：Commands 页每个命令行的 `draggable`/`onDragStart` 跟随 `canAdd`；
    自定义页签行仍可 drop；Commands 页新增“内置页签”列表，每个内置页签一行
    （`data-builtin-tab-id`，`onDragOver` + `onDrop`），drop 复用
    `dropCommandOnCustomTab` → `addCommandTokenToTab`，按 `isCustomTabId` 分派。
  - 管理已添加：目标为内置页签时，Commands 页显示该页签的 additions 列表
    （`data-added-command`），每行一个 `Remove` 按钮调用
    `removeCommandFromBuiltInTab` 并 `setCustomTabs` 刷新；为空显示
    `ribbon.customize_builtin_empty` 提示。
- **重置**：band 右键菜单与对话框底部的 `ribbonResetItem` 启用条件改为
  `customTabs.tabs.length > 0 || builtInAdditionsTotal(customTabs) > 0`；
  `resetCustomTabs()` 清空 tabs 与 additions（含仅 additions 的情况）。
  对话框 Toolbars 页 `Reset to Defaults` 原有的 `resetCustomTabs()` 同样清空。
- **简化界面不应用 additions**：与自定义页签一致，只有 chrome 传入
  `showCustomTabs={mechanical && !simplified}` 的普通机械 CommandManager 才
  进入 `customTabStrip` 分支；简化界面、其它域、above 摆放都不应用 additions。

## 纯模型（`apps/desktop-ui/src/domains/ui/custom-tabs.ts`）

- `CustomTabsState` 加 `additions: Readonly<Record<string, readonly string[]>>`
  （内置页签 id → 追加的命令 token 列表；未知/缺省视为空）。
- 新常量：`BUILT_IN_TAB_COMMANDS_MAX = 16`、
  `BUILT_IN_ADDITIONS_PANEL_TITLE_KEY = 'ribbon.customize_builtin_panel'`、
  `BUILT_IN_ADDITIONS_PANEL_SUFFIX = '.custom_additions'`、
  `BUILT_IN_ADDITION_ITEM_ID_PREFIX = 'builtin-addition.'`。
- 新纯函数（不可变，输入不变）：
  - `addCommandToBuiltInTab(state, tabId, command)`：`isCustomTabCommandToken`
    校验（拒绝空/首尾空白/控制字符/超长 token）；`tabId` 必须非空且非
    `custom-<n>`；该页签 additions 已有该 token 返回 `null`（不静默去重）；
    16 条上限返回 `null`；成功返回新冻结 state，其它字段不变。token 是否在
    catalog 中仍由渲染/对话框校验（数据可保留未知 token，渲染时过滤）。
  - `removeCommandFromBuiltInTab(state, tabId, command)`：页签没有该 token
    返回 `null`；成功返回新 state，移除后该页签为空则从 `additions` 删除该键。
  - `builtInAdditionsFor(state, tabId)`：返回该页签的追加 token 列表（缺省为
    冻结空数组）；`builtInAdditionsTotal(state)`：所有内置页签追加命令总数。
  - `withBuiltInAdditions(tabs, additions, catalog)`：只处理非 `custom-<n>` 的
    页签；有可渲染追加命令时在 `panels` 末尾追加一个 panel；静态已存在命令
    跳过、未知 token 过滤、重复只渲染一次；无剩余时原样返回页签；输入 tabs
    不修改，返回冻结数组。
  - 既有 `createCustomTab`/`renameCustomTab`/`deleteCustomTab`/
    `addCommandToCustomTab`/`removeCommandFromCustomTab` 在冻结 state 时保留
    `additions` 不变。

## Store（`apps/desktop-ui/src/domains/ui/custom-tabs-store.ts`）

- 仍是单一 localStorage key `yacr.mechanical.customTabs`，version 仍为 **1**；
  写入形状变为
  `{ "version": 1, "tabs": [...], "additions": { "<内置页签 id>": ["LINE", ...] } }`。
  `additions` 是 **additive 可选字段**：旧数据（无该字段）hydrate 为 `{}`，
  仍兼容；JSON 中 `additions` 缺失也合法。
- hydrate 规则与既有 tabs 一致：`additions` 可选；存在时必须是非数组的普通
  对象；键必须是非空且非 `custom-<n>` 的字符串；值必须是数组、元素为合法
  command token、每页签不超过 16 条；同页签重复 token 在 hydrate 时折叠；
  任一字段类型错误使整个 payload 回默认空状态（与现有坏数据处理一致）。
  hydration 只读不写。
- `setCustomTabs` 原样复制并冻结 `tabs` 与 `additions`（含空的 `{}` 写入），
  相同状态不发布不写入；只写这一个 key。`resetCustomTabs` 清空 tabs 与
  additions 并删除存储 key；仅 additions 非空也会认为状态改变并通知。

## 边界（诚实声明）

- **只追加，不改变内置页签静态 rows**：不能通过本功能改变内置页签静态按钮的
  顺序、删除静态行或改写静态行；只在该页签 `panels` 末尾追加一个 panel。
  页签 id、labelKey 等字段不变。
- **只接受 catalog 可渲染命令作为按钮**：Commands 浏览器中 `command` 行且
  token 在 `COMMAND_CATALOG` 中存在时可添加/可拖；action 行与不在 catalog 中
  的命令行仍可 Run，但 Add 禁用并提示 `ribbon.customize_add_unavailable`。已
  存储但当前 catalog 不认识的 token 渲染时跳过，不会使 band 崩溃。
- **上限**：内置页签每个最多 16 条追加命令；自定义页签上限仍为 8 个页签、
  每页签 32 条命令，名称规则不变。
- **不持久到文档**：additions 只在 chrome localStorage 原有单 key 的 additive
  字段中；不写 `.ymodel`、不新增 IPC 或 command、不改帮助中心静态条目
  （帮助中心仍只收集 `MECHANICAL_RIBBON_TABS`，additions 不进入）。
- **简化界面/其它域不显示**：与自定义页签相同，仅普通机械 CommandManager
  的 `customTabStrip` 应用 additions。

## 涉及文件

- `apps/desktop-ui/src/domains/ui/custom-tabs.ts`：`additions` 字段、新常量、
  `addCommandToBuiltInTab` / `removeCommandFromBuiltInTab` /
  `builtInAdditionsFor` / `builtInAdditionsTotal` / `withBuiltInAdditions`；
  既有自定义页签操作保留 additions。
- `apps/desktop-ui/src/domains/ui/custom-tabs-store.ts`：hydrate 可选 additions、
  序列化/复制/比较含 additions、reset 计入 additions。
- `apps/desktop-ui/src/domains/ui/DomainRibbonBand.tsx`：`allTabs` 先应用
  `withBuiltInAdditions` 再拼接自定义页签；重置行计入
  `builtInAdditionsTotal`。
- `apps/desktop-ui/src/domains/ui/CommandManagerCustomizeDialog.tsx`：内置页签
  目标 optgroup/列表、按目标分派的添加、内置页签 additions 列表与移除、禁用
  原因提示、drop 目标与错误 alert。
- `apps/desktop-ui/src/domains/ui/commandmanager-customize.css`：内置页签目标行、
  追加命令列表行/移除按钮的 mechanical 作用域样式。
- `crates/cad-ui-core/i18n/{zh-CN,en}.json`：成对新增
  `ribbon.customize_builtin_panel`、`ribbon.customize_remove_from_tab`、
  `ribbon.customize_add_duplicate`、`ribbon.customize_add_full`、
  `ribbon.customize_builtin_tabs`、`ribbon.customize_builtin_commands`、
  `ribbon.customize_builtin_empty`；并更新
  `customize_no_custom_tab` / `customize_custom_tabs_boundary` /
  `customize_add_unavailable` / `customize_drag_hint` 文案以不再声称“仅自定义
  页签可加”。两目录键集一致。
- `apps/desktop-ui/test/builtin-tab-additions.test.ts`（新增）：纯函数（添加/
  重复/上限/移除/空键删除/`withBuiltInAdditions` 追加 panel 且页签 id 不变、
  静态命令去重、未知 token 过滤、多页签、自定义页签不处理、不可变）；store
  hydrate（含/缺 additions、坏类型、重复折叠、持久化形状、单 key、reset、
  reload）；源码断言（band 应用 withBuiltInAdditions、dialog 内置目标与移除、
  无新 IPC/命令、i18n 双目录键、CSS 作用域、≤1000 行）。
- 更新受影响测试：`custom-tabs.test.ts`（新 band 拼接/重置表达式/对话框默认
  提示文案与持久化形状）、`commandmanager-commands-tab.test.ts`、
  `mechanical-commandmanager-customize.test.ts`、`ribbon-tab-reset.test.ts`、
  `domain-ribbon-tab-visibility.test.ts`、`ribbon-tab-order.test.ts`、
  `commandmanager-float.test.ts`（`ribbonResetItem` 新表达式与对话框目标禁用
  标记）。
- 未改帮助中心静态条目相关测试；`MECHANICAL_RIBBON_TABS` 与
  `mechanical-2024.json` 夹具不变。

## 主控验证命令

以下全部 **NOT RUN**（本 lane 未运行任何测试/构建/截图命令）：

```bash
(cd apps/desktop-ui && node --test test/builtin-tab-additions.test.ts \
  test/custom-tabs.test.ts test/commandmanager-commands-tab.test.ts \
  test/mechanical-commandmanager-customize.test.ts test/ribbon-tab-reset.test.ts \
  test/domain-ribbon-tab-visibility.test.ts test/ribbon-tab-order.test.ts \
  test/commandmanager-float.test.ts test/domain-ribbon-placement.test.ts)
(cd apps/desktop-ui && npm test)
(cd apps/desktop-ui && npm run build)
python3 scripts/check-i18n.py
python3 scripts/check-file-size.py
python3 scripts/check-file-naming.py
python3 scripts/check-command-docs.py
```

## 验证状态

- 单元/契约测试：**NOT RUN**
- 类型检查（`npx tsc` / `npm test` 内含）：**NOT RUN**
- 前端构建（`npm run build`）：**NOT RUN**
- i18n 门禁、文件大小/命名门禁、命令文档门禁：**NOT RUN**
- 机械 UI 运行截图/视觉证据：**NOT RUN**
- 主控全量门禁：**NOT RUN**
