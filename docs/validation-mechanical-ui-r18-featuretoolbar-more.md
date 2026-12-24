# 机械设计域 UI 复刻第 18 轮：FeatureManager 上下文工具栏“更多操作”下拉入口（2026-12-25）

本轮在 FeatureManager 选中 feature 行的浮动上下文工具栏末尾增加一个 **更多操作** 按钮
（`chevronDown`）。点击后不打开第二份菜单：组件只把行与按钮屏幕坐标通过 `onMore(row, anchor)`
交给 `MechanicalTree`，树用既有 `setMenu({ row, x, y })` 打开同一个共享
`ContextMenu`（`buildFeatureMenu` 的 5 个真实动作）。不新增 CAD 命令、IPC、存储或菜单项。

## 1. 改动文件

| 文件 | 内容 |
|---|---|
| `apps/desktop-ui/src/domains/mechanical/feature-toolbar.ts` | 新增纯类型 `FeatureToolbarMenuAnchor { x, y }`（viewport CSS px），描述工具栏请求树打开共享 feature 菜单的锚点；未改 `featureToolbarItems`/placement |
| `apps/desktop-ui/src/domains/mechanical/FeatureContextToolbar.tsx` | 新增 prop `onMore(row, anchor)`；在只读名称标签 + 5 个图标按钮之后渲染“更多”按钮（`data-feature-toolbar-more`，`title`/`aria-label` 使用新 key `mechanical.context_toolbar.more`，`aria-haspopup="menu"`，`icon chevronDown`）；点击 `stopPropagation` 后用 `event.currentTarget.getBoundingClientRect()` 取 `{ x: rect.left, y: rect.bottom }` 调 `onMore`；`onMouseDown` 阻止抢焦点；不本地开菜单、不复制菜单模型、不改变选择、不直接调命令 |
| `apps/desktop-ui/src/domains/mechanical/MechanicalTree.tsx` | 新增 `openFeatureMenuFromToolbar(row, anchor)`：`setBarMenu(null); setMenu({ row, x: anchor.x, y: anchor.y })`，并作为 `onMore={openFeatureMenuFromToolbar}` 传给工具栏；共享 `ContextMenu`（`menu={buildFeatureMenu(menu.row)}`、`onRun` → `runFeatureMenu`）未改；工具栏仍在 `hidden={menu !== null || barMenu !== null}` 时隐藏，菜单关闭（`setMenu(null)`）后若 feature 行仍选中则恢复 |
| `apps/desktop-ui/src/domains/mechanical/mechanical-manager.css` | 机械域 scoped `.sw-feature-toolbar__more`：左侧分隔线（`border-left`）+ 左边距 + 右侧圆角；保留原有按钮尺寸/滚动/placement |
| `crates/cad-ui-core/i18n/zh-CN.json` / `en.json` | 同步新增 `mechanical.context_toolbar.more`：zh “更多操作”、en “More actions”；不改其它键 |
| `apps/desktop-ui/test/mechanical-tree-context-toolbar.test.ts` | 新增：更多按钮存在/位于 5 按钮之后/唯一/title+aria+icon+`aria-haspopup`/`data-feature-toolbar-more`、`onMore` 传 row+anchor、不调用 `onRun`/命令/`setMenu`、不抢焦点；树 handler 仅 `setBarMenu(null)` + `setMenu({row,x,y})`、复用同一个 `buildFeatureMenu`/`runFeatureMenu`、菜单开时隐藏且关闭恢复；i18n 两目录新键与值；CSS 分隔/尺寸；≤1000 行。既有 5 按钮/顺序/placement/label/可访问性断言保留 |
| `apps/desktop-ui/test/feature-tree-menu.test.ts` | 断言工具栏仍只呈现 5 项（More 不是第 6 个动作）；新增共享菜单接线测试：More 打开既有 5 项菜单、handler 不新增 dispatch/选择路径、工具栏不建自己的菜单、无新命令/IPC |
| `docs/validation-mechanical-ui-r18-featuretoolbar-more.md` | 本记录 |

## 2. 行为边界

- 入口：只读名称标签后、5 个菜单动作后的第 6 个控件是“更多操作”按钮；它不来自
  `buildFeatureMenu`，不增加菜单项。
- 打开：`onMore(row, {x: rect.left, y: rect.bottom})` → 树 `setMenu` → 既有 `ContextMenu`
  （`buildFeatureMenu(menu.row)` 5 项：suppress/unsuppress/rollback/rollforward/edit）。
- 关闭/恢复：菜单打开时工具栏 `hidden`；`ContextMenu` 的 `onDismiss` 执行 `setMenu(null)`，
  仍选中 feature 行时工具栏恢复。
- 单一 dispatch：菜单项仍走 `runFeatureMenu` → `runFeatureCommand`/`loadFeatureIntoEdit`；
  More 路径不直接调用任何命令或 `runFeatureToolbarItem`。
- 不抢焦点、不改选择：More 按钮 `onMouseDown preventDefault`，无 `tabIndex`/`autoFocus`/
  `.focus()`；不调用 `selectRow`/`setLocalSelectedKey`。
- 未新增 CAD 命令、IPC、存储、Rust、SelectionToolbar、Copy10 或 ConfirmationCorner 改动。
- 文件行数（静态 `wc -l`，未运行测试）：`MechanicalTree.tsx` 834、`FeatureContextToolbar.tsx` 197、
  `feature-toolbar.ts` 150、`mechanical-manager.css` 564、
  `mechanical-tree-context-toolbar.test.ts` 470、`feature-tree-menu.test.ts` 269（均 ≤1000）。

## 3. 主控最小测试命令

```bash
(cd apps/desktop-ui && node --test test/mechanical-tree-context-toolbar.test.ts \
  test/feature-tree-menu.test.ts)

# 关联回归（可选）：
(cd apps/desktop-ui && node --test \
  test/mechanical-tree-context-toolbar.test.ts \
  test/feature-tree-menu.test.ts \
  test/mechanical-tree-structure.test.ts \
  test/mechanical-tree-selection.test.ts \
  test/mechanical-tree-filter.test.ts \
  test/mechanical-rollback-bar.test.ts)

# 前端全量（tsc --noEmit + node --test）：
(cd apps/desktop-ui && npm test)

# 文件行数与 i18n 门禁：
python3 scripts/check-file-size.py
python3 scripts/check-i18n.py
```

## 4. 本轮验证状态

- 测试：**NOT RUN**（按实施约束未运行任何测试/构建命令）。
- 构建/tsc：**NOT RUN**。
- 截图/真实宿主外观：**NOT RUN**（未使用系统截图工具）。
- 已做静态自查：阅读相关源码/测试、核对两个 i18n 目录键集一致（10594 键）、静态 `wc -l`。

## 5. 未验证点

1. 未运行 `node --test`/`tsc --noEmit`/Vite 构建；类型、测试结果与实际渲染 **NOT VERIFIED**。
2. More 按钮在真实宿主的视觉（分隔线、尺寸）及菜单在按钮下方打开后的翻转/夹取观感未做浏览器/屏幕验证。
3. 真实指针下 More 按钮 `onMouseDown preventDefault` 是否完全符合预期（不抢焦点但仍触发 click/键盘激活）未做浏览器验证。
