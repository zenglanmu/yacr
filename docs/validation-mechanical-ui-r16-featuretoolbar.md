# 机械设计域 UI 复刻第 16 轮：FeatureManager 选中特征行浮动上下文工具栏（2026-12-25）

本轮为机械域 FeatureManager 的**选中 feature 行**增加一个真实浮动上下文工具栏。
工具栏是既有特征右键菜单的紧凑横向呈现：5 个动作全部复用 `buildFeatureMenu`
的 id/key/icon/command/enabled/顺序，点击走树内既有 dispatch。不新增命令、IPC、
存储或 i18n 键；不改树行布局、选择/双击/右键/回滚/过滤/selection highlight 逻辑。

## 1. 改动文件

| 文件 | 内容 |
|---|---|
| `apps/desktop-ui/src/domains/mechanical/feature-toolbar.ts` | 新增纯 helper：`featureToolbarItems(row)` 扁平复用 `buildFeatureMenu`；`featureRowForSelection(rows, selectedKey)` 只接受 feature 行；`featureToolbarVisible`；`placeFeatureToolbar`（优先行右侧覆盖绘图区、再下方、再上方、最终视口 clamp，常量 gap/margin=4） |
| `apps/desktop-ui/src/domains/mechanical/FeatureContextToolbar.tsx` | 新增 portal 到 `document.body` 的 fixed 工具条；`role="toolbar"`，5 个 `Icon` 按钮（title/aria 用 `item.key`，disabled 不 dispatch）；用 `[data-row-key]` 读选中行 rect；监听 window capture scroll + resize，清理 listener；行不可见/过滤掉/菜单打开时隐藏；不 focus、不改选择、不发 IPC |
| `apps/desktop-ui/src/domains/mechanical/MechanicalTree.tsx` | 引入 `FeatureContextToolbar` 与 `featureRowForSelection`；从过滤后的 `features` 找选中 feature 行；抽出 `runFeatureCommand(item,row)` 与 `runFeatureToolbarItem(item,row)` 共享命令 dispatch；`runFeatureMenu` 保持先 `setMenu(null)` 与原有 edit 分支；`hidden={menu !== null \|\| barMenu !== null}` |
| `apps/desktop-ui/src/domains/mechanical/mechanical-manager.css` | 追加机械域 scoped 的 `.sw-feature-toolbar` fixed 定位、`.is-unplaced` 隐藏、按钮 hover/disabled/focus-visible 样式 |
| `apps/desktop-ui/test/mechanical-tree-context-toolbar.test.ts` | 新增：5 动作 icon/key/command/enabled/顺序与菜单一致；只 feature 行；placement/visible 纯函数；portal/定位/scroll+resize/cleanup/不 focus；树 wiring 与共享 dispatch；无新命令/IPC/storage/i18n；CSS scoped；≤1000 行 |
| `apps/desktop-ui/test/feature-tree-menu.test.ts` | 追加：浮动工具栏复用菜单 5 项且不声明字面 command |
| `docs/validation-mechanical-ui-r16-featuretoolbar.md` | 本记录 |

## 2. 行为边界

- 显示条件：`selectedKey` 命中过滤后 `features` 中的 feature 行，且 `menu`/`barMenu`
  均为空。选中非 feature 行、清空选择、切换文档、过滤隐藏该行、打开右键菜单时隐藏或卸载。
- 位置：`createPortal(..., document.body)` + `position: fixed`；优先行右侧（覆盖绘图区，
  避免遮挡下一树行），空间不足转行下方、再上方，无空间时 clamp 进视口；`visibility: hidden` 的 `.is-unplaced` 用于首次
  测量。不修改行布局、不拦截工具条之外的树点击、不主动抢焦点。
- 动作：`feature.edit` → `loadFeatureIntoEdit(row)`（既有 `beginFeatureEdit` → PropertyManager）；
  其余 → `featureMenuCommand(item.id,row)` + `invoke('cad_command',{command})`；失败走既有
  `setEditError`，成功 `setNonce` 重读树；disabled 按钮不调用。
- 未新增命令/IPC/存储/i18n；未改 Rust、`SelectionBreadcrumbs`、`MechanicalConfirmationCorner`、
  Copy8 或其它工作树；未改既有 rollback/filter/selection/contextmenu/双击断言。
- 文件行数（人工 `wc -l`）：`MechanicalTree.tsx` 823、`FeatureContextToolbar.tsx` 156、
  `feature-toolbar.ts` 126、`mechanical-manager.css` 540。

## 3. 主控最小测试命令

```bash
(cd apps/desktop-ui && node --test \
  test/mechanical-tree-context-toolbar.test.ts \
  test/feature-tree-menu.test.ts \
  test/mechanical-tree-structure.test.ts \
  test/mechanical-tree-selection.test.ts \
  test/mechanical-tree-filter.test.ts \
  test/mechanical-tree-row-tone.test.ts \
  test/mechanical-tree-feature-tone.test.ts \
  test/mechanical-manager-chrome.test.ts)

# 或前端全量（tsc --noEmit + node --test）：
(cd apps/desktop-ui && npm test)

# 文件行数门禁：
python3 scripts/check-file-size.py
```

## 4. 本轮验证状态

- 测试：**NOT RUN**（按本轮实施约束，未运行任何测试/构建命令）。
- 构建/tsc：**NOT RUN**。
- 截图/真实宿主外观：**NOT RUN**（未使用系统截图工具）。
- 已做静态自查：阅读相关源码与测试、人工行数统计。

## 5. 未验证点

1. 未运行 `node --test`/`tsc --noEmit`/Vite 构建；类型检查、测试结果与实际渲染 **NOT VERIFIED**。
2. 动态交互（真实滚动/resize 下 fixed 定位、行移出视口后的隐藏、右键菜单与工具栏叠加时序、
   portal 后 z-index 与视口边距）未做浏览器/屏幕验证。
3. 新增测试断言尚未实际执行；若其它测试对 `MechanicalTree` 源码片段有额外顺序假设，
   需主控按实跑结果确认。
