# 机械设计域 UI 复刻第 17 轮：FeatureManager 上下文工具栏只读特征名称标签（2026-12-25）

本轮在第 16 轮的 FeatureManager 选中 feature 行浮动上下文工具栏前增加一个
**只读特征名称标签**：名称复用已有 `featureOperationKey(row.token)`，工具栏作用于
哪个特征一眼可见。不新增命令、IPC、存储或 i18n 键；5 个动作按钮的
order/disabled/onRun、placement、portal/fixed 与 scroll/resize listener 均未改动。

## 1. 改动文件

| 文件 | 内容 |
|---|---|
| `apps/desktop-ui/src/domains/mechanical/feature-toolbar.ts` | 新增纯 helper `featureToolbarLabelKey(row)`：复用 `featureOperationKey(row.token)`，11 个已知 token 返回既有 `mechanical.op.*` key，未知 token 返回 `null`（不猜名）；未改 `featureToolbarItems`/placement |
| `apps/desktop-ui/src/domains/mechanical/FeatureContextToolbar.tsx` | 在 5 个图标按钮前渲染只读 `span.sw-feature-toolbar__label`（`data-feature-toolbar-label`）；文本 `labelKey === null ? row.token : t(labelKey)`，`title`/`aria-label` 同文本；无 onClick/tabIndex/focus，不触发 action；`role="toolbar"` 原 aria 保留 |
| `apps/desktop-ui/src/domains/mechanical/mechanical-manager.css` | 机械域 scoped `.sw-feature-toolbar__label`：`max-width` + `overflow:hidden` + `text-overflow:ellipsis` + `white-space:nowrap`，`user-select:none`、`pointer-events:none`、右侧分隔线；工具栏容器 `pointer-events:none`，按钮 `pointer-events:auto`，保持仅按钮拦截指针 |
| `apps/desktop-ui/test/mechanical-tree-context-toolbar.test.ts` | 新增：11 个真实 token 的 label key 与 `featureOperationKey` 一致且互不相同、未知 token 返回 `null`；组件标签文本/未知 token 回退/title/不可点击/不 focus/位于按钮前；既有 5 按钮、portal、placement、scroll-resize、无新命令 IPC 存储 i18n 断言保留；CSS 标签截断/不可选/不拦截 pointer；i18n 复用既有 key 断言；≤1000 行 |
| `docs/validation-mechanical-ui-r17-featurelabel.md` | 本记录 |

## 2. 行为边界

- 文本：已知 feature token → 既有 `mechanical.op.*` 译名（中/英目录已存在）；未知 token →
  原样 `row.token`，不伪造名称。
- 只读：标签是 `span`，无按钮语义、无点击处理、无 `tabIndex`、无 focus 调用；CSS
  `pointer-events:none` / `user-select:none`，只读名称不遮挡指针事件，按钮仍是唯一可交互面。
- 布局：紧凑单行，最大宽度 110px、省略号截断，右侧分隔线与 5 个 22px 图标按钮视觉分离；
  工具栏仍 `createPortal(..., document.body)` + `position: fixed`，不改树/行布局、不改
  placement 与 viewport clamp。
- 动作：5 个按钮仍来自 `featureToolbarItems(row)`（`buildFeatureMenu`），顺序
  suppress/unsuppress/rollback/rollforward/edit，disabled/enabled 与 onRun 未改动。
- 未新增命令/IPC/存储/i18n；未改 Rust、`CommandManager`、Copy9、`MechanicalConfirmationCorner`
  或其它工作树。
- 文件行数（未运行测试的静态 `wc -l`）：`feature-toolbar.ts` 140、
  `FeatureContextToolbar.tsx` 169、`mechanical-manager.css` 558、
  `mechanical-tree-context-toolbar.test.ts` 392（均 ≤1000）。

## 3. 主控最小测试命令

```bash
(cd apps/desktop-ui && node --test test/mechanical-tree-context-toolbar.test.ts)

# 关联回归（可选）：
(cd apps/desktop-ui && node --test \
  test/mechanical-tree-context-toolbar.test.ts \
  test/feature-tree-menu.test.ts \
  test/mechanical-tree-structure.test.ts \
  test/mechanical-tree-selection.test.ts \
  test/mechanical-tree-filter.test.ts)

# 前端全量（tsc --noEmit + node --test）：
(cd apps/desktop-ui && npm test)

# 文件行数与 i18n 门禁：
python3 scripts/check-file-size.py
python3 scripts/check-i18n.py
```

## 4. 本轮验证状态

- 测试：**NOT RUN**（按本轮实施约束，未运行任何测试/构建命令）。
- 构建/tsc：**NOT RUN**。
- 截图/真实宿主外观：**NOT RUN**（未使用系统截图工具）。
- 已做静态自查：阅读相关源码与测试、静态行数统计。

## 5. 未验证点

1. 未运行 `node --test`/`tsc --noEmit`/Vite 构建；类型检查、测试结果与实际渲染
   **NOT VERIFIED**。
2. 标签在真实宿主中的最终宽度、省略号、分隔线视觉与 5 按钮组合的观感未做浏览器/屏幕验证。
3. 工具栏容器改为 `pointer-events:none`、按钮 `auto` 后，真实指针下按钮 hover/click 与标签
   穿透点击是否完全符合预期未做浏览器验证。
