# 机械设计域 UI 复刻第 19 轮：FeatureManager 右键菜单与上下文工具栏“删除特征”（2026-12-25）

本轮给 FeatureManager 特征行右键菜单与选中行上下文工具栏增加真实的 **删除特征** 动作
（官方右键 Delete Feature）。它复用既有命令 `FEATUREDELETE <order>`：菜单项由
`feature-menu.ts` 的 `buildFeatureMenu` 生成，命令由 `feature-ops.ts` 的
`featureDeleteCommand(order)` 生成；右键菜单与工具栏都自动获得第 6 项，没有第二份模型或第二份
dispatch。未新增 CAD 命令、IPC、存储、i18n 或 Rust 改动。

## 1. 改动文件

| 文件 | 内容 |
|---|---|
| `apps/desktop-ui/src/domains/mechanical/feature-menu.ts` | `FEATURE_MENU_ITEMS` 新增 `delete: 'feature.delete'`；`buildFeatureMenu` 在末尾新增第 6 项：`key: 'feature.ops.delete'`、`command: deleteCommand`（由 `featureDeleteCommand(order)` 生成）、`enabled: deleteCommand !== null`、`icon: 'trash'`。order 仍先经 `usableOrder`（非负安全整数），空/非法 order 得到 `command: null, enabled: false`。既有 suppress/unsuppress/rollback/rollforward/edit 的 id、key、command、enabled、icon 与顺序完全未改；无确认弹窗（与 `FeatureOpsPanel` 一致，直接 `FEATUREDELETE`，拒绝/undo 由宿主负责） |
| `apps/desktop-ui/src/domains/mechanical/feature-toolbar.ts` | 仅注释：菜单动作由 5 改为 6；`featureToolbarItems` 仍直接平铺 `buildFeatureMenu`，自动得到 6 项 |
| `apps/desktop-ui/src/domains/mechanical/FeatureContextToolbar.tsx` | 仅注释：六项菜单/六个动作；组件仍按 `featureToolbarItems(row)` 渲染 6 个图标按钮 + More，未改组件逻辑 |
| `apps/desktop-ui/src/domains/mechanical/MechanicalTree.tsx` | 仅一处注释：More 打开的是同一个六项右键菜单；未新增分支 —— `runFeatureMenu`/`runFeatureToolbarItem` 对 `feature.edit` 之外的项都走 `runFeatureCommand` → `featureMenuCommand(item.id, row)` → `invoke('cad_command', { command })`，delete 因此自动分发；disabled 项由 `featureMenuCommand` 返回 `null`，工具栏按钮另有 `disabled` + `if (!enabled) return` 双重保护 |
| `apps/desktop-ui/test/feature-tree-menu.test.ts` | 扩展：6 项 ids/keys/commands/enabled/icon/顺序；`FEATUREDELETE 2` / `FEATUREDELETE 0` 精确命令；null/-1/2.5/NaN/Infinity order 禁用且无命令；suppressed 仍可删除；`featureMenuCommand` 对 delete 返回命令、对无效 id 返回 null；`feature.ops.delete` 复用既有 zh“删除特征”/en“Delete feature”；图标新增 `trash` 且无字面命令/IPC/存储/class；工具栏 6 项（More 不是第 7 个动作）；More 打开 6 项菜单；树中无 delete 专用分支或字面 `FEATUREDELETE`，命令仍只走 `cad_command`/`cad_select_entities`；feature-menu.ts ≤1000 行 |
| `apps/desktop-ui/test/mechanical-tree-context-toolbar.test.ts` | 扩展/更新：6 项工具栏行（含 `trash`、`FEATUREDELETE 2`）；suppressed 索引 5 的 delete 仍带精确命令；非法 order（-1）六项全禁用；注释 5→6；行数守卫把 `feature-menu.ts` 纳入；其余 5 项断言（suppress/unsuppress/rollback/rollforward/edit 的 id/key/command/enabled/icon/顺序）未放宽 |
| `AGENTS.md` | 机械域能力段补充：FeatureManager 右键菜单/上下文工具栏现提供删除特征（真实 `FEATUREDELETE <order>`，无确认弹窗，拒绝/undo 由宿主负责）；Feature History 面板的删除/重排入口保持 |
| `docs/validation-mechanical-ui-r19-featuredelete.md` | 本记录 |

未改 `mechanical-manager.css`：工具栏是 `display:flex; white-space:nowrap`，按钮固定 22px、无固定宽度
或列数假设；6 个动作 + More 共 7 个按钮仍按同一 gap 排布。标签 `max-width:110px` 保持不变，
`placeFeatureToolbar` 的右/下/上/夹取放置逻辑按测量宽度计算，不依赖按钮数。CSS 未做视觉验证。

## 2. 行为边界

- 菜单模型：每行始终是 6 项，顺序为 suppress、unsuppress、rollback、rollforward、edit、delete。
  Delete 放在末尾（edit 之后）的理由：保持既有 5 项的位置与含义完全不动，并把破坏性动作排在
  常规/编辑动作之后；官方右键 Delete Feature 可在末尾或编辑组之后，模型没有分隔符，末尾最不干扰
  既有顺序断言与工具栏布局。
- 图标：选择现有 `trash`（共享 `icons.tsx` 中“移除该行”的垃圾桶）；`erase` 也现有但更接近命令
  catalog 的橡皮块。两个都已存在，本轮没有改 icon 集。
- 启用规则：仅当 `row.order` 是非负安全整数且 `featureDeleteCommand(order)` 非 null 时启用；
  body 行（`order: null`）与非法 order 均为禁用、`command: null`；feature 处于 suppressed 状态时
  delete 仍启用（抑制不是删除的替代，宿主仍按 `feature.*` 拒绝）。
- 命令文本：纯 `FEATUREDELETE <order>`，由既有 `featureDeleteCommand` 生成；无确认弹窗、无新
  IPC、无新存储、无新 i18n key（复用 `feature.ops.delete`）。
- dispatch：右键菜单项 → `runFeatureMenu` → 非 edit 项 → `runFeatureCommand`；
  工具栏按钮 → `runFeatureToolbarItem` → 非 edit 项 → `runFeatureCommand`；More → 同一
  `ContextMenu`/`runFeatureMenu`。树中无 `FEATURE_MENU_ITEMS.delete` 分支，也没有
  `FEATUREDELETE` 字面量；disabled 的 delete 经 `featureMenuCommand` 返回 null，不会 IPC。
- 命令成功/拒绝沿用既有 `runFeatureCommand`：`accepted !== true` 抛错显示到 `editError`，
  成功则 `setNonce` 触发树刷新；菜单在 dispatch 前关闭。
- 未改 Rust、Customize、ViewPalette、Corner、FeatureOpsPanel、FeatureContextToolbar 的组件
  逻辑、Feature menu 的其它项、CSS、i18n 或命令/路由定义。

## 3. 主控最小测试命令

```bash
(cd apps/desktop-ui && node --test test/feature-tree-menu.test.ts \
  test/mechanical-tree-context-toolbar.test.ts)

# 关联回归（可选）：
(cd apps/desktop-ui && node --test \
  test/feature-tree-menu.test.ts \
  test/mechanical-tree-context-toolbar.test.ts \
  test/mechanical-manager-chrome.test.ts \
  test/mechanical-rollback-bar.test.ts \
  test/mechanical-property-manager.test.ts \
  test/feature-ops-panel.test.ts)

# 前端全量（tsc --noEmit + node --test）：
(cd apps/desktop-ui && npm test)

# 静态门禁（可选）：
python3 scripts/check-file-size.py
python3 scripts/check-i18n.py
```

## 4. 本轮验证状态

- 测试：**NOT RUN**（按实施约束未运行任何测试/构建命令）。
- 构建/tsc：**NOT RUN**。
- 截图/真实宿主：**NOT RUN**（未使用系统截图工具，未启动宿主）。
- 已做静态自查：阅读相关源码/测试；核对 `feature.ops.delete` 在 zh-CN/en 目录中既有且值分别为
  “删除特征”/“Delete feature”；核对 `trash` 图标存在于共享 `icons.tsx`；`git diff --check` 无输出；
  静态 `wc -l`（未运行测试）：`feature-menu.ts` 145、`feature-toolbar.ts` 150、
  `FeatureContextToolbar.tsx` 197、`MechanicalTree.tsx` 834、`mechanical-manager.css` 564、
  `feature-tree-menu.test.ts` 365、`mechanical-tree-context-toolbar.test.ts` 492（均 ≤1000）。

## 5. 未验证点

1. 未运行 `node --test` / `tsc --noEmit` / Vite 构建；类型、测试结果与真实渲染 **NOT VERIFIED**。
2. 未在真实宿主/浏览器验证 6 按钮 + More 工具栏的视觉宽度、窄托盘/窄窗口下的换行或溢出观感，
   以及右键菜单 6 项的高度/滚动；`placeFeatureToolbar` 的测量路径对 6 按钮的效果仅有静态推理。
3. 未验证 `FEATUREDELETE` 对真实 feature-history 文档的宿主拒绝/undo/树刷新结果（宿主/Rust 侧
   未改，沿用既有命令契约）。
4. 未验证右键菜单点击 delete 与工具栏点击 delete 的真实端到端点击（测试仅钉住纯模型、共享
   dispatch 源码接线和禁用保护）。
