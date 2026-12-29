# 项目浏览器 2026 交互契约

> 仅描述实现契约与行为边界，不重复平台证据表。测试与门禁由主控统一运行。

## 数据来源

项目浏览器仍完全派生自宿主 `cad_status` 的既有字段（`views`、`layouts`、
`blocks`、`groups`、`references`、`sourceSurfaces`、`bimFamilies`），不新增 IPC、
不改 Rust、不保存第二份文档状态。分类无宿主数据时保留诚实的空状态句，不伪造行。
本轮新增的“图例”分类没有任何宿主字段，因此始终只有空状态句
`bim.dock.tree.legends.empty`。

## 八个固定页签

`project-browser-model.ts` 的 `BROWSER_TABS` 固定八项，顺序与官方 2026 帮助一致：

`全部`、`视图`、`图例`、`明细表`、`图纸`、`族`、`组`、`链接`。

页签 id 稳定为 `all|views|legends|schedules|sheets|families|groups|links`，标签来自
i18n key `bim.dock.tabs.*`（fragment：`docs/i18n-fragments/revit-r1-ui-pb.json`）。
默认页签是 `all`。`sectionsForTab` 把页签映射到分类：`all` 返回全部分类，其余各页签
只取同名分类；分类树本身按固定页签顺序排列（`views, legends, schedules, sheets,
families, groups, links`）。动态页签（配电盘明细表、报告、部件）未建模。

## 搜索范围与高亮

- 搜索词非空时，搜索在**所有页签的分类**中生效，与当前激活的哪个页签无关（官方 2026：
  搜索可在所有选项卡中运行）。结果按固定分类顺序（`views, legends, schedules, sheets,
  families, groups, links`）分组展示，只渲染有命中的分类；分类标题、层级树与高亮沿用
  既有渲染。
- 模型层纯函数 `browserSectionsForView(sections, tab, query, t)` 决定视图数据：查询非空
  时走全部分类的 `filterBrowserTree`，查询为空时走 `sectionsForTab` 回到当前页签。
  `filterBrowserTree` 与 `sectionsForTab` 的既有导出/行为保持不变。
- 搜索模式优先于页签：切换页签不清空查询、不改变搜索结果（页签条仍高亮当前页签）；
  清空查询后立即回到当前页签的分类视图。
- 过滤复用 `filterBrowserTree`：大小写不敏感的标签匹配；父命中保留全部子项，子命中
  保留父链；无命中分类被丢弃并显示 `bim.dock.browser.no_match`。
- 匹配片段由 `splitBrowserHighlight` 拆成普通/命中段，行标签中用 `<mark
  class="bim-dock__match">` 高亮所有层级上的关键字。
- 搜索中过滤结果强制全部展开（所有分类与节点，无论当前页签），以让每个命中可达；
  已保存的展开/收拢状态不被修改，清空搜索后恢复原样。
- 图例分类本身没有宿主数据；从“图例”页签搜索时不会伪造图例行，但其它分类的命中照常
  显示。
- 搜索模式提供隐藏的 `role="status"` 实时区域（`aria-live="polite"`），文案为
  `bim.dock.browser.search_results`（`{count}` 为可见行数），供辅助技术获知结果数量。

## 键盘导航

- 可见行由 `flattenVisibleRows` 按渲染顺序（父在前、子紧随）展开，与树组件的展开条件
  共用同一组纯函数，键盘列表不会与绘制结果漂移。
- 搜索框内 `ArrowDown`/`ArrowUp` 移动“活动行”（保持输入焦点）；`Enter` 执行活动行；
  `Escape` 清空搜索并清除活动行。
- 焦点在树容器（或树内非按钮区域）时方向键移动活动行并聚焦树容器，`Enter` 执行活动行；
  焦点在树内按钮上时 `Enter`/空格保留按钮自身的原生动作，避免双重派发。
- 树容器内的 `Home`/`End` 分别跳到首个/末个可见行（搜索结果集同样适用）；搜索框内
  `Home`/`End` 保持文本光标的原生行为，不劫持输入编辑。
- 活动行用 `aria-activedescendant`（DOM id `bim-pb-row-<index>`）+ `aria-selected` +
  `.is-active` 视觉高亮；无可见行时无活动行，两端钳制不回绕。
- 活动行、方向键步进与 `Enter` 派发都基于 `flattenVisibleRows` 展开的同一份可见行；
  搜索模式下即跨页签搜索结果集（父命中保留的子项也可步进/执行）。
- `Enter` 走与点击相同的既有派发：`command` 走 `shell.runCommand`（如
  `VIEW RESTORE <name>`、`VIEWSOURCE <id>`）；`action` 走既有动作（`bimBrowse`、
  `bimSchedule`、`bimFamilyType`）；`entityIds` 走 `cad_select_entities` 选择。没有
  真实目标的行不派发任何东西（无操作，不伪造）。

## 展开/收拢与右键菜单

- 节点（`role="treeitem"`）右键：`展开选定项`/`收拢选定项`，加 `展开全部`/`收拢全部`。
- 分类标题（顶层节点）右键：同样四项；`展开选定项`/`收拢选定项` 作用于该分类的收拢状态。
- 树空白区域右键：仅 `展开全部`/`收拢全部`。
- 子项为空的叶子节点：两项“选定项”菜单项禁用（不静默无效）。
- 菜单是真实 `<div role="menu">` + `role="menuitem"` 按钮；点击外部
  （`pointerdown` 捕获阶段）或 `Escape` 关闭。
- 菜单是 `position: fixed`，打开时按指针坐标（`clientX/clientY`）定位；渲染后由
  `useLayoutEffect` 通过 ref 测量菜单尺寸（测量不可用时退回常量 132×112），再用纯函数
  `clampMenuPosition(x, y, menuWidth, menuHeight, viewportWidth, viewportHeight)` 夹取到
  视口内：右侧/底部溢出时向左/上滑动，负坐标与视口小于菜单时贴着左上角（0, 0），
  永不落到视口外。
- `展开全部` 清空分类收拢集合并展开当前完整分类树中所有有子项的节点；
  `收拢全部` 收拢全部分类并清空节点展开集合。二者都作用于完整分类树（不限于当前
  过滤/页签），因此切换页签后状态保持。
- 搜索期间的选定项/全部项仍可点击并更新本地状态，但由于搜索中强制全部展开，视觉变化
  要等清空搜索后才体现（见上）。

## Ctrl+滚轮缩放

- 树容器原生监听 `wheel`（`{ passive: false }`），仅 `ctrlKey` 时
  `preventDefault()` 阻止页面/WebView 缩放，并调整字号 8px–20px（默认 11px，每次滚轮
  一格 ±1px，钳制在边界）。
- 行高由 `browserZoomMetrics` 从字号派生（`max(16, round(font * 1.8))`），通过 CSS
  自定义属性 `--bim-pb-font` / `--bim-pb-row` 作用于行文本、元信息与行高。
- 缩放是组件本地 `useState`，仅会话内有效、不持久化；面板收拢卸载后恢复默认值。

## 测试

- `apps/desktop-ui/test/bim-project-browser.test.ts`：页签顺序与映射、图例空分类、
  跨页签搜索（含“图例”页签命中其它分类）、高亮拆分、可见行扁平化、活动行上下移动、
  Enter 目标判定、展开/收拢全部、右键菜单行、缩放模型与边界、源码接线断言、i18n
  fragment key 校验。
- `apps/desktop-ui/test/bim-project-browser-search.test.ts`：搜索结果分类顺序与仅保留
  命中分类、切换页签结果不变、清空恢复当前页签与已存展开集、搜索结果上的行步进与
  Enter 目标、`Home`/`End` 首末行、`clampMenuPosition` 各边界（左上/右下/负坐标/
  视口小于菜单/非有限输入）。
- `apps/desktop-ui/test/bim-dock.test.ts`：分类顺序更新为固定页签顺序（含图例）。
- 第 1 轮 i18n key 见 `docs/i18n-fragments/revit-r1-ui-pb.json`；第 2 轮新增
  `bim.dock.browser.search_results` 写在 `docs/i18n-fragments/revit-r2-ui-pb2.json`，
  由主控合并进 `crates/cad-ui-core/i18n/{zh-CN,en}.json`。
