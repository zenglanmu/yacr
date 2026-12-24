# 机械设计域 UI 复刻第 6 轮：Task Pane 图标栏补齐与宽度对齐（2026-12-25）

第 6 轮在机械域右侧 Task Pane 现有四个真实入口的基础上，追加两个**已有真实入口**
（参数管理器、选项），并按官方参考图把窄栏宽度/图标节奏从 30px 对齐到约 34px。
不新增命令、后端或假页签，不改变活动态来源、位置、不占布局与不遮挡性质。

## 入口表（自上而下）

| 顺序 | 入口 | 标签 key | 图标 | 类型 | 真实动作 |
|---|---|---|---|---|---|
| 1 | 视图调色板 | `drawing.panel.view_palette` | `drawing` | manager | `setMechanicalManager('__drawing')` + `focusTrayPanel('drawing.view_palette')` |
| 2 | 外观 | `mechanical.manager.appearance` | `palette` | manager | `setMechanicalManager('mechanical.appearance')` + `setTrayHidden(false)` |
| 3 | 属性 | `properties.panel` | `properties` | manager | `setMechanicalManager('mechanical.properties')` + `setTrayHidden(false)` |
| 4 | 参数管理器 | `parameters.open` | `properties` | action | `shell.runAction(SHELL_ACTIONS.parameters)` |
| 5 | 文件信息 | `fileinfo.title` | `info` | action | `shell.runAction(SHELL_ACTIONS.fileinfo)` |
| 6 | 选项 | `file.options` | `settings` | action | `shell.runAction(SHELL_ACTIONS.options)` |

原有四个入口（视图调色板、外观、属性、文件信息）的相对顺序与动作保持不变；
参数管理器插在属性与文件信息之间，选项追加在末尾（任务建议顺序）。

## 实现

- `apps/desktop-ui/src/domains/mechanical/taskpane.ts`：`TaskPaneEntryId` 增加
  `'parameters'`、`'options'`；`MECHANICAL_TASKPANE_ENTRIES` 增加两条
  `kind: 'action'` 条目（`labelKey: 'parameters.open'` / `'file.options'`，
  `icon: 'properties'` / `'settings'`，与既有 mechanical ribbon/menu 的图标一致）；
  `runTaskPaneEntry` 新增两个 case，只调用 `shell.runAction(SHELL_ACTIONS.parameters)`
  与 `shell.runAction(SHELL_ACTIONS.options)`。不带 `cad_command`、不新增命令/IPC/
  存储，条目上也没有 raw action token。
- `apps/desktop-ui/src/domains/mechanical/MechanicalTaskPane.tsx`：渲染
  `MECHANICAL_TASKPANE_ENTRIES` 的六个按钮（`title`/`aria-label` 取 `entry.labelKey`，
  图标 `entry.icon`，尺寸 20px，与参考图 20×20 图标一致）。活动态仍只在
  `entry.kind === 'manager'` 时按 `activeTaskPaneEntry(manager.active)` 计算，
  三个 action 入口的 `aria-pressed` 为 `undefined`；无条件
  `useSyncExternalStore` 与 `renderedDomain`/mobile/viewer/documentVisible 门控原样保留。
- `apps/desktop-ui/src/domains/mechanical/mechanical-taskpane.css`：`.sw-taskpane`
  宽度 `30px` → `34px`（参考图图标条 x=0–33，分隔线 x=33），按钮间距 `1px` → `2px`
  使页签节奏约 30px，按钮高度保持 `28px`（参考图页签高亮块约 28px）；仍为
  `:root[data-domain="mechanical"]` 作用域下的绝对覆盖层
  `top: 56px; right: 0; z-index: 7`，`max-height`/`overflow: hidden`/`pointer-events`
  策略不变，hover/focus/active/is-active 规则保留，无品牌、URL 或外部资源。
- `apps/desktop-ui/test/mechanical-taskpane.test.ts`：更新为六入口/顺序/标签 key/
  图标断言；新增参数管理器与选项的 shell action 测试（只转发对应 action，不改
  manager store、托盘可见性与 focused panel）；活动态测试覆盖三个 action 入口永不亮起；
  CSS 断言 34px 宽度与 2px 间距；i18n 断言复用现有 `parameters.open` /
  `file.options` 且 `mechanical.taskpane.*` 仍只有 `mechanical.taskpane.label`。
  Workspace 单点挂载、无命令/IPC、门控、无品牌/外部资源、≤1000 行断言保留。
- i18n：**未新增任何 key**；使用现有 `parameters.open`（zh-CN “参数管理器” / en
  “Parameters Manager”）与 `file.options`（zh-CN “选项” / en “Options”），两份目录一致。
- 未改 Rust、ToolPM、Rollback、Corner、Workspace、DomainTray、manager-store、
  Ribbon/Menu。

## 证据边界

- 按本轮指令**不运行任何测试/构建命令**，以下全部 **NOT RUN**：
  - `node --test test/mechanical-taskpane.test.ts`
  - `npm test` / `npm run build`（含 `tsc --noEmit`）
  - `python3 scripts/check-i18n.py`
  - `python3 scripts/check-file-size.py`
  - `python3 scripts/check-file-naming.py`
- 仅做静态核对：逐行检查 `git diff`，确认样式规则作用域、标签 key 均存在、测试
  断言与实现文本一致。
- 未验证：真实桌面宿主中六个按钮的点击效果（尤其参数管理面板与选项对话框的
  打开）、不同窗口尺寸下图标栏与域切换 chip / ViewCube / HeadsUp / 左侧管理器的
  视觉间距、键盘 Tab 顺序与焦点环像素、真实 GPU/真机截图。参考图测量来自
  `docs/solidworks-2026-ui-reference.md` §8.4，未在本环境重新做像素比对。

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
