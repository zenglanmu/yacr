# 机械设计域 UI 复刻第 16 轮：选择上下文工具栏（2026-12-25）

本轮在机械图形区的 Selection Breadcrumbs 旁加入一条紧凑的横向选择上下文工具栏。它只在
现有 breadcrumbs 激活时出现（机械域、桌面、可见文档、单选、非 PropertyManager、非标注/
尺寸），每个按钮都是既有真实命令或既有 chrome 动作；不新增命令、IPC 或存储，也不复制
选择/文档状态。参考图为 `docs/reference/solidworks-2026/graphics-area-context-toolbar.png`
与 `featuremanager-context-toolbar.png`（第 15 轮采集，见 `docs/solidworks-2026-ui-reference.md`
§11）；本机未做参考图像素比对。

## 1. 改动文件

| 文件 | 内容 |
|---|---|
| `apps/desktop-ui/src/domains/mechanical/selection-context-toolbar.ts` | 纯数据行（4 项）+ `selectionContextToolbarEnabled`：command 行走 `canCommand`，properties 动作走 `palettesAvailable` 且不调 `canCommand` |
| `apps/desktop-ui/src/domains/mechanical/SelectionContextToolbar.tsx` | 渲染 `role="toolbar"` 横向行；`active` 为 false 返回 null；按钮 `title`/`aria-label` 共用 labelKey；`Icon` 复用；command 走 `shell.runCommand`，action 走 `shell.runAction` |
| `apps/desktop-ui/src/domains/mechanical/SelectionBreadcrumbs.tsx` | 仅新增 import 与 `<SelectionContextToolbar active={active} />`，放在同一 `<nav>` 的 `</ol>` 之后；构建/选择/迟到答案/placement 逻辑未动 |
| `apps/desktop-ui/src/domains/mechanical/selection-breadcrumbs.css` | 根 `nav` 改为横向 flex（gather trail 与工具条）；新增 `.sw-breadcrumbs__toolbar`/`__tool` 规则：26px 方按钮、pointer-events 只在按钮恢复、hover/focus-visible/disabled |
| `crates/cad-ui-core/i18n/zh-CN.json`、`en.json` | 只新增 aria-label 键 `mechanical.selection_toolbar.label`（zh“选择工具栏”/en“Selection toolbar”），两份目录同步 |
| `apps/desktop-ui/test/selection-context-toolbar.test.ts` | 新增契约测试（纯数据/启用逻辑/组件源码/挂载位置/无新命令 IPC 存储/i18n/CSS/行数） |
| `docs/validation-mechanical-ui-r16-seltoolbar.md` | 本记录 |

未改：Rust 源码、FeatureToolbar、Copy8、Confirmation Corner、Tree、`pointer-placement.ts`、
`Workspace.tsx`、共享 `.native-input` 布局与其它工作树。

## 2. 工具条行（固定顺序）

| # | id | icon | labelKey | 分派 | enabled |
|---|---|---|---|---|---|
| 1 | `mechanical.selection_toolbar.appearance` | `palette` | `mechanical.item.appearance` | command `MATERIALS` | `shell.canCommand('MATERIALS')` |
| 2 | `mechanical.selection_toolbar.hide` | `eyeOff` | `draw.kind.hideobjects` | command `HIDEOBJECTS` | `shell.canCommand('HIDEOBJECTS')` |
| 3 | `mechanical.selection_toolbar.zoom` | `fit` | `toolbar.zoom_object` | command `ZOOM OBJECT` | `shell.canCommand('ZOOM OBJECT')` |
| 4 | `mechanical.selection_toolbar.properties` | `properties` | `properties.panel` | action `SHELL_ACTIONS.properties` | `shell.palettesAvailable`（真实载体条件；不发 CAD 命令） |

命令存在性：`MATERIALS`、`HIDEOBJECTS` 是 `COMMAND_CATALOG` 既有命令；`ZOOM OBJECT` 是既有
`ZOOM` 选择器的既有参数形式（`ARGUMENT_COMMANDS.ZOOM.parse('OBJECT') === true`，ribbon 的
`ZOOM OBJECT` 行同样使用该 token）；`SHELL_ACTIONS.properties` 是既有 chrome 动作，调用
`shell.runAction` 而从不经 `runCommand`。四个按钮不保留任何本地“已执行”状态。

## 3. 布局与行为边界

- 工具条作为 SelectionBreadcrumbs 的子节点渲染在同一 `<nav class="sw-breadcrumbs">` 内：
  nav 的 `ref`/`style` 与 `usePointerPlacement` 不变，D 键把根移到指针时 trail 与工具条一起
  移动；`active`/`trail === null` 时整个 nav（含工具条）不渲染；点击工具条不关闭 trail。
- 视觉为横向 inline-flex 小工具条（26px 按钮、2px 圆角、1px 间隔），根与容器
  `pointer-events: none`，仅按钮 `pointer-events: auto`；不遮挡或拦截画布其余点击。
- 无下拉、无 popup、无 portal、无本地 React state；无选择（breadcrumbs 非激活）即不显示。
- CSS 全部限制在 `:root[data-domain="mechanical"]` 且选择器含 `.sw-breadcrumbs` 作用域；
  未改共享 `.native-input` 与其它布局；移动端沿用既有 `[data-layout="mobile"]` 隐藏规则。
- 未新增命令、IPC、事件监听或存储键；只新增 1 个必要的双目录 aria-label 键。

## 4. 主控最小测试命令

```bash
(cd apps/desktop-ui && node --test \
  test/selection-context-toolbar.test.ts \
  test/selection-breadcrumbs.test.ts \
  test/mechanical-pointer-placement.test.ts \
  test/mechanical-domain.test.ts \
  test/i18n.test.ts)

# 前端全量（tsc --noEmit + node --test）：
(cd apps/desktop-ui && npm test)

# i18n / 文件行数门禁：
python3 scripts/check-i18n.py
python3 scripts/check-file-size.py
```

## 5. 本轮验证状态

- 测试：**NOT RUN**（按本轮实施约束，未运行任何测试命令）。
- tsc/构建：**NOT RUN**。
- 真实宿主/截图/像素：**NOT RUN**（未使用系统截图工具）。
- 已做静态自查：`git status --porcelain`、逐文件 `git diff`、涉及文件行数人工统计
  （`selection-context-toolbar.ts` 73 行、`SelectionContextToolbar.tsx` 62 行、
  `SelectionBreadcrumbs.tsx` 160 行、`selection-breadcrumbs.css` 136 行、
  `selection-context-toolbar.test.ts` 354 行，均 ≤1000）。

## 6. 未验证点

1. 未运行 `node --test`/`tsc --noEmit`/Vite 构建；测试断言与类型检查 **NOT VERIFIED**。
2. 未在真实宿主或截图中验证工具条与 breadcrumbs 的并排宽度、长 trail 截断、disabled 灰态
   观感与 D 键移动后的视觉位置（仅静态 CSS/源码契约）。
3. `shell.palettesAvailable` 作为 properties 动作的真实启用条件未在具体载体上实跑；若主控
   希望 properties 恒可用，只需调整 `selectionContextToolbarEnabled` 的 action 分支。
4. 尚未实现参考图中的下拉选择框、多行图标与“Show on selection / quick configurations /
   quick mates”等自定义选项；本轮只交付四个真实动作的紧凑横向行。
