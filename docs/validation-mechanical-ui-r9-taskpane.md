# 机械设计域 UI 复刻第 9 轮：Task Pane 参数内容入口与 350px 内容抽屉（2026-12-25）

第 9 轮按新增官方参考 `docs/reference/solidworks-2026/taskpane-view-palette-content.png`
与 `docs/solidworks-2026-ui-reference.md` §9.2 的实测，把 Task Pane 内容抽屉宽度从
260px 调到约 **350px**（图标栏保持 34px），并把「参数管理器」从 shell action 入口改为
Task Pane 自己的内容入口：在抽屉内复用既有 `ParamsPanel`，真实参数表读取/写入全部走该
组件原有逻辑。不新增命令、IPC、存储或假内容，不改左侧 manager / 托盘，不改 Workspace。

## 入口表（自上而下，顺序/标签/图标不变）

| 顺序 | 入口 | 标签 key | 图标 | 类型 | 真实行为 |
|---|---|---|---|---|---|
| 1 | 视图调色板 | `drawing.panel.view_palette` | `drawing` | content | 切换本地 `openContent='view_palette'`，抽屉渲染 `<ViewPaletteBody />` |
| 2 | 外观 | `mechanical.manager.appearance` | `palette` | content | 切换本地 `openContent='appearance'`，抽屉渲染 `<MaterialsBody />` |
| 3 | 属性 | `properties.panel` | `properties` | content | 切换本地 `openContent='properties'`，抽屉渲染 `<EntityInfoBody />` |
| 4 | 参数管理器 | `parameters.open` | `properties` | content | 切换本地 `openContent='parameters'`，抽屉渲染 `<ParamsPanel />` |
| 5 | 文件信息 | `fileinfo.title` | `info` | action | `shell.runAction(SHELL_ACTIONS.fileinfo)` |
| 6 | 选项 | `file.options` | `settings` | action | `shell.runAction(SHELL_ACTIONS.options)` |
| 7 | 动作录制器 | `recorder.title` | `record` | action | `shell.runAction(SHELL_ACTIONS.actionRecorder)` |
| 8 | 诊断 | `diagnostics.open` | `diagnostics` | action | `shell.runAction(SHELL_ACTIONS.diagnostics)` |

参数管理器现在是第 4 个 **content** 入口：点击只切换/开闭本地 `openContent`，不再调用
`shell.runAction(SHELL_ACTIONS.parameters)`；再次点击关闭抽屉，点击另一内容入口切换。
其余 4 个 action 入口行为不变（保持当前内容抽屉并转发各自的共享 shell action）。

## 实现

- `apps/desktop-ui/src/domains/mechanical/taskpane.ts`
  - `TaskPaneContentId` 增加 `'parameters'`；`TaskPaneActionId` 移除 `'parameters'`
    （保留 `fileinfo` / `options` / `action_recorder` / `diagnostics` 四项）。
  - `MECHANICAL_TASKPANE_ENTRIES` 第 4 项改为 `kind: 'content'`、`content: 'parameters'`，
    `labelKey: 'parameters.open'`、`icon: 'properties'` 不变。
  - `runTaskPaneEntry` 的 content 分支加入 `'parameters'` 并直接返回；移除
    `shell.runAction(SHELL_ACTIONS.parameters)` 分支。其余 action 分支不变。
  - 未新增命令词、raw action token、IPC 或存储访问。
- `apps/desktop-ui/src/domains/mechanical/MechanicalTaskPane.tsx`
  - 新增 `import { ParamsPanel } from '../../components/ParamsPanel.tsx';`；
    抽屉 body 在 `openContent === 'parameters'` 时渲染 `<ParamsPanel />`（默认 `window`
    variant），不复制其参数读取/写入/命令逻辑，不新增 `cad_command` 或存储。
  - 点击处理仍走 `taskPaneClick(openContent, entry.id)`：参数入口由 content 规则
    开/闭/切换，`outcome.run` 为 `false`，不再转发参数 shell action。
  - Task Pane 自己的标题条（`openEntry.labelKey`，参数即 `parameters.open`）与关闭按钮保留；
    `ParamsPanel` 自带的 `.palette__head` 只在抽屉作用域内由 CSS 隐藏，避免重复标题/关闭。
  - `openContent`、折叠时清空、切换/关闭、`aria-pressed` 活动态、4 个 action 入口行为、
    无条件 hooks/gating、Workspace 单点挂载均保持不变。
- `apps/desktop-ui/src/domains/mechanical/mechanical-taskpane.css`
  - 抽屉：`position:absolute; top:56px; right:34px; width:350px;`
    `max-width:calc(100% - 60px); max-height:calc(100% - 112px); z-index:8;
    overflow:hidden; pointer-events:auto`，仍不占布局、不挡 native input。
  - 34px 图标栏、原有颜色与 focus-visible 等既有规则均不变；内容 body 仍是唯一滚动体。
  - 新增**抽屉作用域**的 `ParamsPanel` 适配：
    `.sw-taskpane__drawer .palette` / `.sw-taskpane__drawer .params` 去掉边框/背景并把
    宽度交回抽屉；`.sw-taskpane__drawer .palette__head { display: none; }` 隐藏复用面板
    自带头部；`.sw-taskpane__drawer .palette__body { padding: 0; overflow: visible; }`
    让抽屉 body 负责滚动。抽屉外的浮动 `ParamsPanel` 不受影响。
- i18n：**未新增 key**。全部复用既有 `parameters.open` / `parameters.title` /
  `parameters.close` 等键与 `layers.close`（zh-CN “关闭” / en “Close”）。
  本轮未改 zh-CN / en JSON。
- 未改 Rust、ToolPM、ViewMenu、Copy、Corner、Workspace、共享 `style.css` 或左侧托盘。

## 契约测试更新

`apps/desktop-ui/test/mechanical-taskpane.test.ts`:

- 8 入口顺序/标签/图标：第 4 项参数管理器断言由 action 更新为 content，
  `content: 'parameters'`；其余 3 个 content 与 4 个 action 断言保留；
  内容/动作各 4 项。
- 参数入口点击/切换/二次关闭，`runTaskPaneEntry('parameters')` 不调用任何 shell action；
  action 入口仍保持当前抽屉并 `run:true`。
- 选项、文件信息、动作录制器、诊断的既有 shell action 断言全部保留（仅移除参数的旧
  action 断言）。
- 组件：断言 import 并渲染 `<ParamsPanel />`、抽屉分支映射、不再出现
  `SHELL_ACTIONS.parameters` / `runAction(` / 第二个 params store / panel 模块开关；
  标题与关闭按钮、hooks/gating、无新命令/IPC/存储等断言保留。
- CSS：抽屉 `width: 350px`、`max-width: calc(100% - 60px)`、`right: 34px`、`top: 56px`、
  `z-index: 8`、`overflow: hidden`；图标栏仍 `width: 34px`；新增抽屉内
  `.palette` / `.params` / `.palette__head` / `.palette__body` 适配断言（含隐藏头部、
  仅抽屉作用域）；既有 focus-visible、Materials 兼容规则、不占布局/无品牌断言保留。
- i18n：复用键存在性（含 `parameters.*` 与 `layers.close`），`mechanical.taskpane.*`
  仍只有 `label` / `collapse` / `expand` 三个 key；目录键集一致。
- 四个相关源码/测试文件仍 ≤1000 行。

## 证据边界

- 按本轮指令**不运行任何测试/构建命令**，以下全部 **NOT RUN**：
  - `node --test test/mechanical-taskpane.test.ts`
  - `npm test` / `npm run build`（含 `tsc --noEmit`）
  - `python3 scripts/check-i18n.py`
  - `python3 scripts/check-file-size.py`
  - `python3 scripts/check-file-naming.py`
- 仅做静态核对：检查 `git diff`、来源引用路径与 CSS 选择器作用域、i18n key 存在性。
- 未验证：真实桌面宿主中打开参数管理器抽屉、`ParamsPanel` 在 350px 抽屉中的真实参数
  列表/创建/编辑/删除交互、隐藏内部头部后的标题/关闭外观、抽屉滚动、折叠/切换、
  不同窗口宽度下 `max-width` 行为、与 ViewCube/HeadsUp/左侧 manager 的视觉间距、
  真实 GPU/真机截图与像素比对。参考宽度 350px 来自
  `docs/solidworks-2026-ui-reference.md` §9.2 的截图测量，本轮未重新做像素比对。
  图标栏仍为 34px（§9.2 实测为 26px，但本轮按指令保留既有 34px 对齐）。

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
