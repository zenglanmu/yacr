# React 桌面外壳 UI（AutoCAD 风格）

本目录是 Linux / Windows 桌面宿主共用的唯一 React UI 包：Vite + React 19 +
TypeScript/TSX，不按平台分叉。它绘制标题、功能区、停靠面板、命令区和状态栏，
不拥有 CAD 数据库。原生宿主通过下层 CAD surface 合成图纸；`dom-canvas` 路径则由
wasm CAD 会话在 WebView 的 canvas 中绘制，wasm 会话是该路径唯一的数据库权威。

```sh
npm ci
npm test        # tsc --noEmit + node --test test/*.test.ts
npm run build   # 产出已忽略的 dist/
npm run dev     # http://127.0.0.1:1420
```

相对导入保留显式 `.ts` / `.tsx` 扩展名，类型导入使用 `import type`；仅使用可剥离语法。
`test/*.ts` 由 Node 类型剥离运行，目前不参与 `tsc` 类型检查。

## 目录与职责

| 目录 / 文件 | 职责 |
|---|---|
| `src/cad/` | CAD 状态与命令接线、选择集协议、surface 模式、canvas 传输、输入（`input.ts`；双指手势由 `pinch-intent.ts` 仲裁为一次只 pan 或只 zoom，缩放锚定在起始中点）、分区度量、坐标与 3D 视图 |
| `src/cad/cad.ts` | 绘图辅助开关、快捷键映射、工具步骤 / 就绪 / 预选提示与捕捉标签；不再转导出其他模块的符号 |
| `src/tools/` | 工具参数、开放步骤、文字输入与文字编辑 |
| `src/commands/` | 命令目录与准入、命令历史（`command-history.ts` 纯规则：命令/拒绝两类条目的有界日志 + `use-command-history.ts` 状态）、命令窗口合流（`command-window.ts`：把宿主 `commandLog` 的输出挂到对应输入行上，弹窗是唯一记录）、消息行文案（`command-message.ts`，行与历史共用同一句）、右键菜单模型、命令行控制器（`command-line-model.ts` 纯规则 + `use-command-line.ts` 状态）、插件提示路由（`plugin-prompt.ts`：`pendingPrompt` 挂起时这一行是答复数据，走 `cad_set_tool_text`，空行 = `CONFIRM`、Esc = `CANCEL`，不经命令准入）、插件消息回声（`plugin-message-echo.ts` 纯模型 + `use-plugin-echo.ts`：读 `src/plugin-api/messages.ts` 的有界缓冲，命令行只显示最新 3 行，不伪造消息）、应用域命令归属（`command-domains.ts`：BIM/concept/mechanical 专属命令表；未列入的名称是共享基座，跨域按 `command.domain` 拒绝） |
| `src/ribbon/` | 功能区模型与溢出计算。四个应用域的 File 菜单共用 `panel-items.ts` 的 `FILE_PANEL` / `FILE_UTILITIES_PANEL` / `DOMAIN_PANEL`：文件、文件信息、诊断、选项、插件、SQL 控制台与切换应用域只有这一处定义；域专属命令留在各自 tab/menu |
| `src/layout/` | 宽度布局开关（`matchMedia`，断点 1024 CSS px）、移动端抽屉状态与功能区折叠、移动端命令栏开关与“必须显示”规则（`mobile-commandbar.ts`）、共享拒绝句（按原因键折叠）、浮动窗口几何（`floating-window.ts`，纯函数：拖动/单轴或双轴缩放/层级）、左侧面板预设几何（`palette-window.ts`，纯函数）、QuickCalc 浮窗几何（`quick-calc-window.ts`，纯函数，视口坐标）、SQL 控制台浮窗几何（`sql-console-window.ts`，纯函数，视口坐标） |
| `src/layers/` | 图层投影、属性与标签 |
| `src/properties/` | 实体属性投影、显示模型与标签 |
| `src/sql/` | SQL 控制台：wire 客户端（submit/poll）、选中语句规则、`sql_tables`/`sql_columns` 目录解码与表名/参数引用（`catalog.ts`）、CSV/TSV 与下载锚点（`result-text.ts`）、表浏览器（`SchemaBrowser.tsx`）和结果表格/复制/导出/单元格编辑（`ResultGrid.tsx`）；`SqlConsole.tsx` 只编排事务与面板状态 |
| `src/params/` | 参数管理器：`cad_param_list` 严格解析、`-PARAMETERS` 命令构造与单飞写回状态机、面板开关（`PARAMETERS`/`PARAMETERSCLOSE` 本地选择子） |
| `src/recorder/` | 动作录制器面板：`cad_action_recorder` 严格解析、`ACTRECORD`/`ACTSTOP`/`ACTMANAGER` 命令构造与单飞写回、面板开关（ADR-0056） |
| `src/references/` | 外部引用投影（宿主状态码、稳定原因码）与 `RESOURCES` 本地选择器 |
| `src/fonts/` | 字体报告投影：严格 `cad_fonts` 解析（不把坏载荷折成空成功）、loaded/failed/unresolved 只读分组与 `FONTS` 本地选择器 |
| `src/popup/` | 弹窗状态、布局度量与文字编辑接线 |
| `src/options/` | 选项模型 |
| `src/plugins/ui-plugins.ts`、`src/plugins/shared-react.ts`、`src/components/PluginSidebar.tsx` | 内置 UI 插件宿主：加载 `plugins/ai-agent.js` 的 ABI v1 全局、保存侧栏贡献与开合状态、与插件共享 React 实例，并通过 `cad_plugin_config_read/write` 提供通用插件配置读写 |
| `plugins/ai-agent/` | 独立仓库 `yacr-ai-agent` 的 git submodule（`scripts/build-ai-agent-plugin.sh` → `public/plugins/ai-agent.js` + `agent.css`）：pi-ai 客户端/会话、模型工具（会话内 `select_domain`、相机/截图、`sql_query`、Worker 内运行的 `run_js_script`）、按域 `cad` 脚本 API（`script-api.ts`/`script-runner.ts`）、CAD 异步驱动、多 provider/模型设置与会话历史（插件配置，base URL 自动补 `/v1`）、聊天/历史/编辑重发/设置 React 组件；模型配置与历史只写运行时 `<config-dir>/plugins/ai-agent/config.json`，不随代码/包分发 |
| `src/plugin-api/` | 二次开发 API 的宿主侧适配：校验 `cad_api_status`、组装 `@yacr/plugin-api` 客户端、按名拒绝未实现的 wire 操作；自身不持有语义 |
| `src/theme/` | 主题：`data-theme` 唯一写入、首帧缓存（`yacr.theme`）、跟随宿主 `cad_status.theme` 的 hook 与 `cad_set_setting` 写入 |
| `src/components/` | 区域组件与共享控件（TSX） |
| `src/stacking-regression/` | 层序回归夹具，不是产品开关 |
| `src/App.tsx` | 单一 React 树的状态编排与接线，不按本次整理拆分 |
| `src/main.tsx`、`src/style.css`、`src/mobile.css`、`src/mobile-commandbar.css` | 入口与共享样式 token；`mobile.css` 是移动端增量（共享面的改动都由 `:root[data-layout="mobile"]` 守卫），命令栏与其向上 sheet 因 1000 行上限拆到 `mobile-commandbar.css`，仍在其后按序加载 |
| 根目录其他共享模块 | `icons.tsx`、`context.ts`、`catalogs.ts`、`i18n.ts`、`limits.ts`、`defaults.ts`、`focus-release.ts`、`fps.ts` |

新增纯逻辑优先放入对应功能目录；区域 UI 放入 `components/`。只有确实跨功能共享的基础模块
才放根目录。直接导入具体文件，不新增桶式导出或为整理目录增加抽象。
状态与导入进度直接从 `cad/cad-status.ts` 导入，命令漏斗从 `cad/cad-command.ts`
导入；选择协议、属性标签和工具参数分别从各自的实现文件导入，不经 `cad/cad.ts` 中转。

## 区域栈（自上而下）

`标题/QAT · 功能区 · 图纸标签 · 工作区（CAD 分区 + 浮动面板层：属性/图层/诊断/外部引用/字体，
默认贴左 | 方位球浮层，绘图区右上方 | 导航列：图标栏）· 模型/布局标签 · 命令行 · 状态栏`

左侧栏只剩开始页。五个面板（属性/图层/诊断/外部引用/字体）都由同一个
`components/PaletteWindow.tsx` 预设包成**非模态浮窗**，默认贴在绘图区左缘，可拖动、可调宽；
窗口本身（测量、拖动、缩放把手、层级与几何存储）由共享的
`components/FloatingWindow.tsx` 持有，`PaletteWindow` 只提供左侧级联与宽度规则。它们位于
`.native-input` 之后的绝对定位层里，**不占布局空间**，所以开关/移动/调宽都不会改变
CAD 分区矩形，也不会触发宿主重排或重绘原生表面。

`SQL` 控制台也用同一个 `FloatingWindow`：`container="viewport"`、portal 到 `document.body`、
`position: fixed`，标题栏拖动，右边/底边/右下角三处把手在**两个轴**上缩放，关闭后重新打开
保留位置与大小。它不占布局空间，也不会改变 CAD 分区。控制台自己的数字（右下角默认位置、
760px / 70% 视口初始大小与缩放上下限）在 `src/layout/sql-console-window.ts`，面板内没有窗口逻辑。
控制台内部左侧是 `sql_tables`/`sql_columns` 表浏览器（单击展开列、双击打开数据），右侧是
编辑器与结果表；结果表提供 Copy（TSV）、Export CSV 与仅对“可写表 + 主键结果”开放的
单元格编辑（每格一条命名绑定 `UPDATE`，COMMIT 前保持暂存）。紧凑布局（`data-layout="mobile"`）
把表浏览器收成编辑器上方的一条短列表。

`QUICKCALC` 是同一类**非模态**浮窗，但坐标空间是视口：`components/QuickCalcDialog.tsx`
portal 到 `document.body`，`position: fixed`，标题栏拖动、位置在会话内保留，无遮罩、不占布局
空间，因此不阻塞 CAD 分区。基础/科学两种宽度与 clamp 在 `src/layout/quick-calc-window.ts`
（纯函数）；科学函数由 `src/chrome/quick-calc.ts` 的真实引擎实现，不放占位键。

`FONTS` 是本地选择器，打开与图层/外部引用同一层的只读字体管理器（`FontsPanel.tsx`）：它只展示
`cad_fonts` 报告的面，不注册、不删除、不重载；`available:false` 显示宿主命名原因，空列表是
宿主真实回答，两者不混同。

## 紧凑布局（≤1024 CSS px，Web / Android / 桌面宿主共用同一 bundle）

宽度是唯一判据：`src/layout/use-layout-mode.ts` 订阅 `matchMedia('(max-width: 1024px)')`，
它是 `data-layout` 的**唯一写入者**，把结果写到 `document.documentElement`（即 `<html>`）上；
`main.shell` 不再携带该属性，所有紧凑样式都用 `:root[data-layout="mobile"]` 守卫。窗口实时改变宽度即切换，
不重新加载文档，也不重建 `<Workspace />`（它在两种布局里处于同一位置；左侧开始栏与浮动面板层在
`mobile.css` 里隐藏而非卸载，因此 CAD 会话不会被重挂）。方位球是独立浮层：桌面与紧凑布局**同在绘图区
右上方**（桌面让出 56px 导航竖条，紧凑布局让出导航卡宽度 + 8px），紧凑布局的左上角留给浮动菜单按钮。
导航列在紧凑布局保留，
图标栏默认收起（本地 chevron 展开），列宽不变，所以展开/收起不会移动 CAD 分区矩形；主题开关在导航卡的
**固定头部**（图标栏会滚动，头部不会；桌面用标题行，同一布局只出现一次）。

**为什么是 1024**：布局只按屏幕宽度选（产品决定），而 1024 CSS px 是最后一个“手机/平板”而不是
“桌面窗口”的宽度——手机竖屏 390、手机横屏（2400×1080 类屏幕约 914）、平板两个方向（≤1024）都拿到
紧凑 chrome，1025 px 才是第一个桌面宽度。旧的 768 让横屏手机落到桌面 chrome，图纸只剩 37% 高度。

| 区域 | 桌面 | 紧凑 |
|---|---|---|
| 顶部 | 标题/QAT · 功能区 · 图纸标签 | **无顶栏**：绘图区从屏幕第一像素开始；左上角浮动 44×44 菜单按钮（`aria-expanded`/`aria-controls`，不占 flex 高度、不画背景/分隔线，只覆盖按钮本身）；方位球与桌面同向留在**右上角**、位于导航卡左侧（让出卡宽 + 8px 间距）；图纸名并入抽屉首行（一行省略号 + `title` 全名），主题开关在导航卡固定头部 |
| 工具 | 92px 功能区 | 抽屉式覆盖层（同一 React 树）：图纸名首行（一行省略号 + `title` 全名）+ 标签 chip 行（横向滚动，固定不滚走）+ 触摸网格（正文滚动，底部渐隐 + 细滚动条）；高度 ≤ `68dvh` 且始终给图纸留下 ≥96px（浮动按钮 + 一条图纸）；关闭方式 = 背景点击 / Escape / 执行后 |
| 中部 | 浮动面板层（默认贴左、可拖动/调宽）+ 导航列 | CAD 分区铺满整屏（`100dvh`；命令栏展开时才减掉它的高度）；导航列保留（ViewCube 常驻，图标栏默认收起）。属性/外部引用/字体/BIM 共用底部 sheet：属性是**唯一保留的调色板**（同一 `PropertiesDock` + `variant="floating"`，`PROPERTIES`、Ctrl+1 与抽屉里的入口都通向它），图层/文件信息/诊断仍无紧凑表面 |
| 底部 | 命令行 + 状态栏 | 默认隐藏；右下角浮动按钮（44×44）展开 `.mobile-commandbar`：输入、发送、消息（含错误）、向上展开的候选/历史 sheet（≤45dvh）。文字输入步 / 插件提示、宿主故障横幅、已展开的历史 sheet 存在时强制保持展开 |

抽屉与命令栏都不重写规则：抽屉用 `RIBBON_TABS` + `offeredPanels`/`offeredItems` + `runItem`/
`itemEnabled`/`unavailable`；命令栏用共享控制器 `useCommandLine()` 与 `CommandField`。
移动端不提供“干净屏幕”折叠开关与没有紧凑表面的调色板开关（**属性是例外**：它是底部 sheet，
`SHEET_PALETTE_ACTIONS` 让它穿过载波过滤），这是与 `dom-canvas` 载体同一条“不给死按钮”的规则。
命令栏自己的显隐在右下角浮动按钮上，
但文字输入步 / 插件提示、宿主故障横幅、已展开的历史 sheet 在场时由纯规则强制展开
（`layout/mobile-commandbar.ts`）。桌面布局（>1024 px）不变。

抽屉里的拒绝理由是**按原因键**折叠的（`layout/mobile-ribbon.ts` 的 `sharedRefusal` +
`panelRefusalKey`）：一个面板里所有工具因为同一个原因不可用时只打印一句面板级说明，不再在每个
卡片下面重复（Web 载体没有命令词表时，旧行为是 37 行几乎一样的灰字）。原因不同时仍逐个卡片保留。

### 宿主要设置的安全区变量

`.mobile-commandbar` 的底部内边距（以及浮动触发器的 `bottom`）是
`calc(8px + max(env(safe-area-inset-bottom, 0px), var(--yacr-safe-bottom, 0px)))`，
两者都在 `mobile-commandbar.css` 里。
`--yacr-safe-bottom` 由**宿主**设到 `document.documentElement` 上（默认 `0px`），用于
Android 强制 edge-to-edge 时系统手势条画在页面上、而 WebView 又报 `env()` 为 0 的情况：
宿主给出平台真正保留的高度，命令栏据此让开手势条，无需在 CSS 里写死设备数值。
Android 宿主（`apps/app-android` 的 `MainActivity`）读 `WindowInsets.Type.navigationBars()`
（÷ density ⇒ CSS px）后写入该变量，并在页面文档就绪后**读回确认**（`logcat` 有
`page layout:` 行），实现与实测见 `docs/android-host.md` §5。
浏览器/桌面宿主的 `env()` 与变量都是 0，行为与之前一致（8px）。

顶部同理：紧凑布局的三个浮层——浮动菜单按钮、方位球、右上角导航卡——都在 `mobile.css` 里取
`env(safe-area-inset-top)`（`top: calc(8px + env(safe-area-inset-top))`），因此 edge-to-edge + 刘海
设备上它们整体落在切口下方、彼此同高；导航卡的 `max-height` 也把这一个切口内缩减掉，展开图标栏时
底部不会越出绘图区。桌面布局的 `.navdock` 仍是 `top: 0` 的整列，不受影响。

| 区域 | 文件（相对 `src/components/`） |
|---|---|
| 标题 / 快速访问工具栏 / 语言 | `TitleBar.tsx`；共享 QAT 条在 `QuickAccessToolbar.tsx`，标题/CommandManager 位置状态在 `src/domains/ui/qat-location-store.ts` |
| 功能区 | `Ribbon.tsx`，模型在 `src/ribbon/ribbon-model.ts`；收起后同一行由 `RibbonMenuBar.tsx` 渲染多级菜单栏，投影在 `src/ribbon/ribbon-menu.ts` |
| 图纸标签 | `DocTabs.tsx` |
| 工作区 | `Workspace.tsx` |
| 浮动窗口容器 | `FloatingWindow.tsx`（唯一容器：拖动、单轴/双轴缩放、层级与几何存储；几何规则在 `src/layout/floating-window.ts`）；`PaletteWindow.tsx` 是左侧面板预设（级联/响应式宽度/工作区 preset） |
| 开始页 / 属性 / 图层 / 文件信息 / 诊断（性能）/ 外部引用 / 字体管理器 | `StartPanel.tsx`、`PropertiesDock.tsx`、`LayersPalette.tsx`、`FileInfoPalette.tsx`（静态文件信息）、`DiagnosticsPalette.tsx`（动态性能诊断；两者数据契约见 `docs/file-info-panel.md`）、`ReferencesPanel.tsx`、`FontsPanel.tsx` |
| 导航列（图标栏） | `NavigationDock.tsx`（固定宽度右缘列；紧凑布局的头部还挂主题开关）、`NavRail.tsx`（可收起、只放工具与面板开关；桌面跟宿主 `NAVBAR`，紧凑布局本地展开） |
| 方位球（独立浮动层） | `ViewCube.tsx` + `viewcube.css`（不透明球面 + 六个方向帽 + Home；由宿主相机基算出；桌面在绘图区右上方、导航列左侧，紧凑布局同样在右上方、导航卡左侧） |
| 主题开关 | `ThemeToggle.tsx`（桌面标题/QAT 行；紧凑布局挂在导航卡的固定头部，不随图标栏滚动，同一布局只出现一次；写入 `cad_set_setting`，不本地翻转） |
| 模型 / 布局标签 | `LayoutTabs.tsx` |
| 命令行 | `CommandLine.tsx`（桌面停靠区），控制器在 `src/commands/use-command-line.ts`；输入框上方是**完整提示行**（`line.promptLine`，最多两行、超长截断；`data-tool-prompt` 供契约探针读取），承载插件原句 / 文字步骤 / 当前工具步骤；关键词芯片与历史日志仍在输入行/浮层中。`writeMessage` 与无效输入仍在有界回声条内，浮层不改变命令区高度。命令行是**应用级全局**的：四个应用域都渲染同一条可键入命令行，profile 不再决定其显隐；**命令名**则按应用域过滤（`commands/command-domains.ts`），跨域命令在补全里标记不可用并按 `command.domain` 拒绝。与 AutoCAD 一致：绘图区没有文本焦点或模态对话框时，直接键入可打印字符（不含空格）会聚焦命令行并插入该字符，多步命令的提示同样无需先点命令行；聚焦文本框、`aria-modal` 界面、禁用字段与 IME 组字期间不抢键 |
| 状态栏 | `StatusBar.tsx`（工具芯片只留工具名 + 点数/可继续提示；完整提示不画在 26px 行里，保留在 `title` 供 hover；提示主通道是命令行的提示行与光标旁动态输入。`DYNPROMPT` chip 控制光标旁 prompt 是否显示，坐标读数与命令提示行不受影响；值与 `DYNMODE 0..3` 一起持久化在 `preference.json` 的 `interaction.*`，`cad_status` 每轮报告生效值） |
| 紧凑布局 | `MobileMenuButton.tsx`（浮动菜单按钮）、`MobileRibbonDrawer.tsx`、`MobilePropertiesSheet.tsx`（属性底部 sheet）、`MobileCommandBar.tsx`、`MobileCommandBarToggle.tsx`（浮动触发器）；开关规则在 `src/layout/mobile-commandbar.ts`；共享输入框 `CommandField.tsx` |
| 共享控件 | `primitives.tsx`，图标在 `src/icons.tsx` |

## 合成与输入约束

原生路径为 **DOM/WebView 在上、CAD surface 在下**（ADR 0023）。唯一输入漏斗是
`.native-input` → `probe_input`；菜单与模态弹窗在同一 React 树内，不另建 Tauri 窗口。
装饰层使用 `pointer-events: none`，交互控件使用 `pointer-events: auto`：`.palette-layer` 是前者，
每个 `.palette-window` 与其中的控件是后者，所以浮窗之外的图纸仍然可点。
`dom-canvas` 路径的 canvas 传输在 `src/cad/canvas-host.ts`（只做「加载 / 量尺寸 / 上报状态与首个
失败」），帧由 `src/cad/frame-loop.ts` 的 rAF 泵按需驱动（输入、被接受的命令、状态内容变化各 kick
一次；连续两步无 present 即停）。**相机不在这两层**：滚轮/中键拖拽与所有拾取都走上面那条唯一的
`.native-input` → `probe_input` lane，页面载体与原生载体是同一套事件。WebGL2 缺失必须显式拒绝，
不得以空白 canvas 或静默回退冒充成功。

### 载波（carrier）不是构建目标

`__YACR_RUNTIME__` 只说**这份 bundle 是为谁编的**，不说进程实际跑在哪个载波上：Linux 宿主在 GTK
启动前决议载波，并通过 `cad_status.surfaceMode` 上报（`apps/app-linux/src/host/surface.rs`：
`dom-canvas` 上 `native_cad_session: false`）。因此 `src/host/runtime.ts` 维护一个小状态机
`unknown | native-below | dom-canvas`：`web`/`android` 构建从 `dom-canvas` 起，`tauri` 构建从
`unknown`（= 先按原生处理）起；只有收到**恰好** `"dom-canvas"` 才切到该载波，其余一律
`native-below`（与 `cad/surface.ts` 同一条规则）。`src/host/invoke.ts` 的规则一句话：**谁拥有文档，
数据命令就归谁**——`dom-canvas` 上 CAD 数据走 wasm 适配器（与浏览器/Android 完全一致），两个
shell-only 报告在有 Tauri 桥时仍回原生宿主。唯一例外是**引导**：`tauri` 构建的第一次 `cad_status`
必须能到原生宿主（X11 正是靠这条回答宣告载波），此后每次 `cad_status` 都来自适配器。
`App.tsx` 把每份状态喂给 `observeCarrier(...)`，并在切到 `dom-canvas` 时重新加载命令词表与别名表
（原生宿主先前回答的是它自己的桌面词表）。X11 原生侧的 `cad_commands`/`cad_command_aliases`
在该载波上返回**空表**（`apps/app-linux/src/host/dispatch.rs`），作为纵深防御。

`src/host/web-adapter.ts` 是**薄转发层**，不是第二套命令表：`cad_status`/`cad_commands`/
`cad_command_aliases`/`probe_input` 各自转发到同名 wasm 导出，其余每条命令（含陌生名字）都是
`invoke(name, JSON.stringify(args))` 后拆 `{ok,value}` / 原样抛 `{ok:false,error}`。唯一的宿主
专属行为是 `OPEN`（DOM 文件选择器 + `open_bytes`，wasm 没有文件系统）。因此 chrome 在
`dom-canvas` 上看到的拒绝就是会话自己的句子。

`src/host/transport-capabilities.ts` 是**唯一**的能力覆盖点：只把 `canOpen` 从会话的 `false`
抬成载波的 `true`（选择器与字节归页面所有），其余能力（`canNew`/`canSave`/`canPlot`/`canFit`）
一律保持会话自己的回答。`web-adapter.ts` 的 `cad_status` 回答与 `cad/cad-events.ts` 的 wasm
推送通道（首帧、每个实时帧、`shell_status` 恢复读）都经过它——否则推送帧会把抬升冲掉，
`OPEN` 又会被 chrome 拒绝。原生宿主走自己的真实 `canOpen`，不经过该覆盖。

`src/cad/metrics.ts` 负责 CAD 分区矩形、去重与有效性判断；`src/cad/input.ts`
观察布局变化并上报 CSS 像素矩形与 DPR。功能区折叠、窗口尺寸、命令区与开始栏变化都必须保持
分区矩形与宿主度量同步；浮动面板则相反——它是 `.native-input` 的绝对定位兄弟层，开关/拖动/调宽
都不改变分区矩形，因此不会触发宿主重排或重绘。`test/metrics.test.ts` 与
`test/palette-window.test.ts` 共同钉住这条边界。

浮动面板宽度（`src/layout/palette-window.ts`，全部是纯数字，不把 CSS `min()` 塞进几何存储）：
打开宽度 = `layerWidth × 0.38`，下限 300、上限 560，且不超过实测绘图区；拖拽/键盘调整范围是
`[280, min(layerWidth, 720)]`（720 是绝对上限，窄绘图区仍以绘图区为准）。工作区 preset 的宽度上限
`WORKSPACE_PANEL_MAX_WIDTH` 与运行期上限同为 720，`WorkspaceSurfaces` 表单的 min/max 直接读这两个常量；
渲染时一律经 `clampGeometry` 收紧，所以 preset、拖拽与首次测量永远不会要求比绘图区更宽。
SQL 控制台的视口坐标默认值与双轴缩放上下限在 `src/layout/sql-console-window.ts`；两者的
拖动/缩放/位置收紧都走 `src/layout/floating-window.ts` 的同一组纯函数。

## 文案与能力

所有用户可见文案来自 `crates/cad-ui-core/i18n/{zh-CN,en}.json`（别名 `@i18n`），
键集与占位符须一致。组件不硬编码可见文案。命令 ack 只代表入队，不代表业务完成；
能力缺失必须显式拒绝或禁用，不能制造假状态。数据库、相机与渲染算法不在此包重实现。

## 测试与证据边界

`npm test` 包含类型检查、纯函数测试和源码契约断言。`readModule()` 使用精确的
`src` 相对路径；`readAppSource()` 递归收集源码，`readComponentsSource()` 只收集组件。
源码契约不是运行时 DOM 挂载测试，也不是像素、真实 GPU 或跨平台验收。
本次目录整理的实际运行结果见 `docs/handoff-archive/` 对应条目；历史截图不能代替本轮验证。
