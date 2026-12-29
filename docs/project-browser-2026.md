# 项目浏览器 2026 交互契约

> 仅描述实现契约与行为边界，不重复平台证据表。测试与门禁由主控统一运行。

## 数据来源

项目浏览器仍完全派生自宿主 `cad_status` 的既有字段（`views`、`layouts`、
`blocks`、`groups`、`references`、`sourceSurfaces`、`bimFamilies`），不新增 IPC、
不改 Rust、不保存第二份文档状态。分类无宿主数据时保留诚实的空状态句，不伪造行。
“图例”分类没有任何宿主字段，因此始终只有空状态句
`bim.dock.tree.legends.empty`。

## 单树根分组

项目浏览器是一个 `role="tree"` 单树，不再有文本页签条。顶层是七个可展开/收拢的根分组，
顺序固定为：

`视图`、`图例`、`明细表`、`图纸`、`族`、`组`、`链接/参照`。

分组顺序由 `dock-model.ts` 的 `BROWSER_SECTION_ORDER` 与 `sortBrowserSections` 固定；
`buildBrowserTree` 返回的分组已按该顺序排列。每个根分组行（`role="treeitem"`，
`aria-level="1"`，`aria-expanded`）显示 chevron、分组图标、标题和计数；计数由
`browserSectionCount` 给出，等于该分组的直接宿主行数（嵌套子项属于父行）。分组行下面是
缩进的节点行（`role="treeitem"`，层级递增），每行带 chevron（有子项时）、行图标、
标签和可选的 meta 计数。分组标题/空句使用既有 `bim.dock.tree.*` 键，不新增 i18n 键。

搜索框位于树上方（官方帮助说明 Search 框位于项目浏览器顶部），无文本页签条或
`role="tablist"`/`role="tabpanel"`。

## 搜索范围与高亮

- 搜索词非空时，搜索在**全部根分组**中生效（官方 2026：搜索可在所有 tab 中运行）。
  `browserTreeForQuery(sections, query, t)` 先按固定分组顺序排序，再走
  `filterBrowserTree`；结果只渲染有命中的分组，保持固定分组顺序。
- 查询为空时 `browserTreeForQuery` 返回完整且排序后的树；清空查询后恢复此前保存的
  展开/收拢状态。
- 过滤复用 `filterBrowserTree`：大小写不敏感的标签匹配；父命中保留全部子项，子命中
  保留父链；无命中分组被丢弃并显示 `bim.dock.browser.no_match`。
- 匹配片段由 `splitBrowserHighlight` 拆成普通/命中段，行标签中用 `<mark
  class="bim-dock__match">` 高亮所有层级上的关键字。
- 搜索中过滤结果强制全部展开（所有分组与节点，无论已存展开状态），以让每个命中可达；
  已保存的展开/收拢状态不被修改，清空搜索后恢复原样。
- “图例”分组本身没有宿主数据；搜索不会伪造图例行，但其它分组的命中照常显示。
- 搜索模式提供隐藏的 `role="status"` 实时区域（`aria-live="polite"`），文案为
  `bim.dock.browser.search_results`（`{count}` 为可见节点行数，根分组头不计入）。

## 键盘导航

- 可见行由 `flattenVisibleRows` 按渲染顺序（根分组头、父行、子行）生成；根分组头是
  `kind: 'group'` 行，节点行是 `kind: 'node'` 行，键盘列表与绘制结果共用同一组纯函数。
- 搜索框内 `ArrowDown`/`ArrowUp` 移动“活动行”（保持输入焦点）；`Enter` 执行活动行
  （根分组行切换展开/收拢，节点行执行既有派发）；`Escape` 清空搜索并清除活动行。
- 焦点在树容器（或树内非按钮区域）时方向键移动活动行并聚焦树容器，`Enter` 执行活动行；
  焦点在树内按钮上时 `Enter`/空格保留按钮自身的原生动作，避免双重派发。
- 树容器内的 `Home`/`End` 分别跳到首个/末个可见行（搜索结果集同样适用）；搜索框内
  `Home`/`End` 保持文本光标的原生行为，不劫持输入编辑。
- 活动行用 `aria-activedescendant`（DOM id `bim-pb-row-<index>`）+ `aria-selected` +
  `.is-active` 视觉高亮；无可见行时无活动行，两端钳制不回绕。
- `Enter`/点击走既有派发：`command` 走 `shell.runCommand`（如 `VIEW RESTORE <name>`、
  `VIEWSOURCE <id>`）；`action` 走既有动作（`bimBrowse`、`bimSchedule`、
  `bimFamilyType`）；`entityIds` 走 `cad_select_entities` 选择；根分组行切换该分组的
  展开/收拢。没有真实目标的行不派发任何东西（无操作，不伪造）。

## 展开/收拢与右键菜单

- 节点行（`role="treeitem"`）右键：`展开选定项`/`收拢选定项`，加 `展开全部`/`收拢全部`。
- 根分组行右键：同样四项；`展开选定项`/`收拢选定项` 作用于该分组的收拢状态。
- 树空白区域右键：仅 `展开全部`/`收拢全部`。
- 子项为空的叶子节点：两项“选定项”菜单项禁用（不静默无效）。
- 菜单是真实 `<div role="menu">` + `role="menuitem"` 按钮；点击外部
  （`pointerdown` 捕获阶段）或 `Escape` 关闭。
- 菜单是 `position: fixed`，打开时按指针坐标（`clientX/clientY`）定位；渲染后由
  `useLayoutEffect` 通过 ref 测量菜单尺寸（测量不可用时退回常量 132×112），再用纯函数
  `clampMenuPosition(x, y, menuWidth, menuHeight, viewportWidth, viewportHeight)` 夹取到
  视口内：右侧/底部溢出时向左/上滑动，负坐标与视口小于菜单时贴着左上角（0, 0），
  永不落到视口外。
- `展开全部` 清空分组收拢集合并展开当前完整分组树中所有有子项的节点；
  `收拢全部` 收拢全部分组并清空节点展开集合。二者都作用于完整分组树（不限于当前
  过滤），因此清空搜索后状态保持。
- 展开状态是组件本地 `useState`（会话级），不持久化；搜索期间仍可点击更新，但视觉要等
  清空搜索后才体现（见上）。

## Ctrl+滚轮缩放

- 树容器原生监听 `wheel`（`{ passive: false }`），仅 `ctrlKey` 时
  `preventDefault()` 阻止页面/WebView 缩放，并调整字号 8px–20px（默认 11px，每次滚轮
  一格 ±1px，钳制在边界）。
- 行高由 `browserZoomMetrics` 从字号派生（`max(16, round(font * 1.8))`），通过 CSS
  自定义属性 `--bim-pb-font` / `--bim-pb-row` 作用于行文本、元信息与行高。
- 缩放是组件本地 `useState`，仅会话内有效、不持久化；面板收拢卸载后恢复默认值。

## 测试

- `apps/desktop-ui/test/bim-project-browser.test.ts`：根分组顺序与计数、图例空分组、
  单树搜索（分组顺序、命中保留）、高亮拆分、可见行扁平化（含分组头）、活动行上下移动、
  Enter 目标判定、展开/收拢全部、右键菜单行、缩放模型与边界、源码接线断言、i18n
  key 校验。
- `apps/desktop-ui/test/bim-project-browser-search.test.ts`：单树搜索结果分组顺序与仅
  保留命中分组、清空恢复完整树与已存展开集、搜索结果上的行步进与 Enter 目标、
  `Home`/`End` 首末行、`clampMenuPosition` 各边界（左上/右下/负坐标/视口小于菜单/
  非有限输入）。
- `apps/desktop-ui/test/bim-project-browser-tree.test.ts`：单树分组顺序/计数/排序/
  搜索过滤纯函数、无文本页签与搜索框位于树上方、tree/treeitem/aria 角色、展开折叠、
  选择回调源码、图标解析、无产品名与硬编码 CJK、分组 i18n 键双语存在。
- `apps/desktop-ui/test/bim-dock.test.ts`：分类顺序为固定分组顺序（含图例）。
- 本轮未新增 i18n 键；继续使用既有 `bim.dock.tree.*` 与 `bim.dock.browser.*`。
