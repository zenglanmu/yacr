# 机械设计域 UI 复刻第 8 轮：Task Pane 真实内容抽屉（2026-12-25）

第 8 轮把机械域右侧 Task Pane 的八个真实入口分为「内容」与「动作」两类：
**视图调色板 / 外观 / 属性** 改为在图标栏左侧打开一个 Task Pane 自己的内容抽屉，
复用仓库已有的 `ViewPaletteBody`、`MaterialsBody`、`EntityInfoBody` 真实面板；
**参数管理器 / 文件信息 / 选项 / 动作录制器 / 诊断** 保持原有 `shell.runAction(...)`
语义。不新增命令、IPC、存储或假内容，不改左侧 manager / 托盘，不改 Workspace。

## 入口表（自上而下，顺序/标签/图标不变）

| 顺序 | 入口 | 标签 key | 图标 | 类型 | 真实行为 |
|---|---|---|---|---|---|
| 1 | 视图调色板 | `drawing.panel.view_palette` | `drawing` | content | 切换本地 `openContent='view_palette'`，抽屉渲染 `<ViewPaletteBody />` |
| 2 | 外观 | `mechanical.manager.appearance` | `palette` | content | 切换本地 `openContent='appearance'`，抽屉渲染 `<MaterialsBody />` |
| 3 | 属性 | `properties.panel` | `properties` | content | 切换本地 `openContent='properties'`，抽屉渲染 `<EntityInfoBody />` |
| 4 | 参数管理器 | `parameters.open` | `properties` | action | `shell.runAction(SHELL_ACTIONS.parameters)` |
| 5 | 文件信息 | `fileinfo.title` | `info` | action | `shell.runAction(SHELL_ACTIONS.fileinfo)` |
| 6 | 选项 | `file.options` | `settings` | action | `shell.runAction(SHELL_ACTIONS.options)` |
| 7 | 动作录制器 | `recorder.title` | `record` | action | `shell.runAction(SHELL_ACTIONS.actionRecorder)` |
| 8 | 诊断 | `diagnostics.open` | `diagnostics` | action | `shell.runAction(SHELL_ACTIONS.diagnostics)` |

内容入口不再调用 `setMechanicalManager` / `focusTrayPanel` / `setTrayHidden`。
再次点击当前内容入口关闭抽屉；点击另一内容入口切换；点击动作入口执行原
action 并保持当前内容抽屉不变（`taskPaneClick` 返回 `content` 原值、`run: true`）。

## 实现

- `apps/desktop-ui/src/domains/mechanical/taskpane.ts`
  - `TaskPaneEntryKind` 改为 `'content' | 'action'`；新增
    `TaskPaneContentId`（`view_palette` / `appearance` / `properties`）与
    `TaskPaneActionId`；内容条目带 `content` 标识，动作条目不携带。
  - 移除对 `../store.ts` 与 `manager-store.ts` 的依赖（不再有
    `setMechanicalManager` / `focusTrayPanel` / `setTrayHidden`）。
  - 新增纯函数 `taskPaneEntry(id)`、`nextTaskPaneContent(current, content)`、
    `taskPaneClick(current, id)`；`runTaskPaneEntry` 对内容入口直接返回，
    动作入口仍逐条 `shell.runAction(SHELL_ACTIONS.*)`。
  - 未新增命令词、raw action token、IPC 或存储访问。
- `apps/desktop-ui/src/domains/mechanical/MechanicalTaskPane.tsx`
  - 新增会话级 `openContent: TaskPaneContentId | null`（`useState`，不写
    storage/IPC/文档）；保持 `useSyncExternalStore` 订阅共享 manager store，
    两个 hook 都在 gating 早退之前无条件调用。
  - 点击走 `taskPaneClick(openContent, entry.id)`：内容入口只更新
    `openContent`；`outcome.run` 为真时调用 `runTaskPaneEntry(entry.id, shell)`。
  - content 入口的 `aria-pressed` 由 `openContent === entry.content` 决定，
    action 入口为 `undefined`；`is-active` 同步。
  - 右侧内容抽屉（`<aside class="sw-taskpane__drawer">`）在图标栏左侧渲染，
    标题复用当前入口的 `labelKey`，关闭按钮复用现有 `layers.close` 文案并
    把 `openContent` 置空；body 按标识分别渲染
    `<ViewPaletteBody />`、`<MaterialsBody />`、`<EntityInfoBody />`，不复制
    它们的读取/命令逻辑，也不新增 `cad_command`。
  - 外观内容外包一层 `.concept-tray--default > .concept-tray__body`，仅为
    激活已有 `concept-materials.css`；该组件原有样式不在本文件修改。
  - 折叠 toggle 保留：折叠时清空 `openContent` 并隐藏入口与抽屉；展开恢复
    图标栏。gating（mechanical / desktop / 非 viewer / 可见文档）保持。
- `apps/desktop-ui/src/domains/mechanical/mechanical-taskpane.css`
  - 全部规则仍在 `:root[data-domain="mechanical"]` 作用域内，且每个选择器
    都含 `.sw-taskpane`；不碰共享 `style.css`、`.native-input` 布局或尺寸。
  - 图标栏保持 `position:absolute; top:56px; right:0; width:34px; z-index:7`、
    `pointer-events:none`，仅按钮 `pointer-events:auto`。
  - 抽屉：`position:absolute; top:56px; right:34px; width:260px;`
    `max-height:calc(100% - 112px); z-index:8; pointer-events:auto;
    overflow:hidden`——位于 34px 图标栏左侧、低于 palette 层（10）并高于
    ViewCube 层（6）；`max-width:calc(100% - 34px)` 防止窄窗口越界。
    标题条 `var(--mech-strip)`、细边 `var(--mech-rule)`、近白表面
    `var(--mech-band)`；关闭按钮与 `:focus-visible` 均有样式；内容 body
    `overflow-y:auto; overscroll-behavior:contain`。
  - 仅用最小兼容规则把复用的 `.concept-tray--default` 列宽/内边距和
    `.concept-tray__body` 内边距在抽屉内归零。
- i18n：**未新增 key**。标题复用入口既有 `labelKey`，关闭复用
  `layers.close`（zh-CN “关闭” / en “Close”）。`mechanical.taskpane.*` 仍只有
  `label` / `collapse` / `expand` 三个 key，zh/en 目录同步（本轮未改 JSON）。
- 未改 Rust、Tree、Ribbon、Reference、Corner、Pointer、Workspace、
  DomainTray、manager-store、共享 `style.css`。

## 契约测试更新

`apps/desktop-ui/test/mechanical-taskpane.test.ts` 更新为：

- 8 入口的顺序、`kind`、`content` 标识、标签 key 与图标；
- `nextTaskPaneContent` 的同项关闭/异项切换，`taskPaneClick` 对内容项
  `run:false`、对动作项保持当前 content 且 `run:true`；
- 三个内容入口的 `runTaskPaneEntry` 不改 manager store / tray 可见性 /
  focused panel，也不调用 `runAction`；
- 五个动作入口逐个断言仍只转发对应 `SHELL_ACTIONS.*`（原有行为断言保留）；
- 组件三组件 import 与渲染映射、标题/关闭按钮、抽屉 body、折叠清空内容与
  展开恢复、`aria-pressed` 来源、hooks 无条件、gating、无新命令/IPC/存储；
- CSS 作用域、34px 图标栏、抽屉 `right:34px` / `top:56px` / `z-index:8` /
  `max-height:calc(100% - 112px)` / `width:260px` / 滚动 / 关闭按钮
  focus-visible、兼容规则、不占布局、无品牌/外部资源/共享几何；
- i18n 复用 key（含 `layers.close`）、Workspace 单点挂载、四文件 ≤1000 行。

## 证据边界

- 按本轮指令**不运行任何测试/构建命令**，以下全部 **NOT RUN**：
  - `node --test test/mechanical-taskpane.test.ts`
  - `npm test` / `npm run build`（含 `tsc --noEmit`）
  - `python3 scripts/check-i18n.py`
  - `python3 scripts/check-file-size.py`
  - `python3 scripts/check-file-naming.py`
- 仅做静态核对：逐行检查 `git diff`、`git diff --check`，确认 CSS 规则
  作用域、i18n key 均存在、组件源码与测试断言文本一致。
- 未验证：真实桌面宿主中点击视图调色板/外观/属性后的抽屉渲染与滚动、关闭
  按钮、同项开关/异项切换、动作入口保持抽屉、折叠/展开；复用组件
  `MaterialsBody` / `EntityInfoBody` / `ViewPaletteBody` 在 260px 抽屉中的
  实际布局（含 `.concept-tray--default` 兼容层）、抽屉与 ViewCube 的覆盖
  外观（按 z-index 8 盖在层 6 上）、不同窗口尺寸下与图标栏/折叠按钮/
  HeadsUp/左侧 manager 的视觉间距、键盘 Tab 顺序与焦点环像素、真实 GPU/
  真机截图。参考图测量来自 `docs/solidworks-2026-ui-reference.md` §8.4，
  本轮未重新做像素比对。

## 主控最小验证命令

```bash
cd apps/desktop-ui
node --test test/mechanical-taskpane.test.ts
npm test
npm run build
cd ../..
python3 scripts/check-i18n.py
python3 scripts/check-file-size.py
python3 scripts/check-file-naming.py
```
