# AutoCAD-style UI pass：图层特性管理器、特性面板与 Ribbon/状态栏（2026-12-17）

## 1. 范围与改动

本轮在保留全部自有功能（临时显隐覆盖与恢复、行内新建/重命名/删除、颜色 ACI 选择器、
属性编辑与单飞确认、临时工具参数、导航坞、移动布局等）的前提下，向 AutoCAD 2024
桌面界面靠拢：

- **图层特性管理器（`layers-palette.css`、`LayersPalette.tsx`、`LayerRowItem.tsx`、
  `LayersPaletteTools.tsx`）**
  - 标题改为“图层特性管理器 / Layer Properties Manager”（`layers.panel` 仍用于 ribbon
    面板标题“图层 / Layers”）。
  - 工具栏条：真实“新建图层”按钮（可展开既有行内表单）、仅在有临时覆盖时出现的“恢复” +
    覆盖计数，右侧搜索框；没有虚构的过滤器/状态管理器按钮。
  - 11 列表格：状态、名称、开、冻结、锁定、颜色、线型、线宽、透明度、打印、末尾操作列。
    表头 sticky，表头与行共用同一 CSS Grid；窄窗横向滚动，默认宽 640px（`PaletteWindow`
    新增可选 `defaultWidth`，仍受 `PALETTE_MIN_WIDTH`/`PALETTE_MAX_WIDTH` 与绘图区宽度约束）。
  - 状态列：当前图层绿色对勾；非当前行保留可点击设为当前按钮。
  - 开列：灯泡图标（新增 `lightbulb`/`lightbulbOff`）；冻结列：太阳/雪花（新增
    `snowflake`）；锁定列：锁/解锁（新增 `lock`/`unlock`）；打印列：打印机图标；全部走既有
    `onToggleFlag` → `store.setProperty` 单飞写入。
  - 颜色列：直接嵌入共享 `ColorField`（ACI 色板 + 真彩色输入，`aci:N`/`#rrggbb` 文本），
    不再需要打开详情行才能选色。线型/线宽/透明度逐字显示宿主投影。
  - 保留既有详情行、删除确认行、forced-on 说明、键盘 roving focus、焦点归还、错误行、
    骨架/空/等待状态与全部 ARIA 名称；新增 key 均同时写入中英文目录。
- **特性面板（`properties-palette.css`、`PropertiesPalette.tsx`、`properties-view.ts`）**
  - 标题下新增只读 `<output>` 选择上下文条（AutoCAD 组合框位置）：无选择显示“未选择”，
    多选显示本地化计数，单选使用宿主 `type` 行原值，不猜测实体类型；没有伪造下拉交互。
  - 属性区改为扁平双列表格：`42% / 1fr`，22px 行高，标签列右侧 1px 分隔线，只读值无圆角
    输入框外观，可编辑字段平时无边框、悬停/聚焦显示字段与 `--focus` 环；分组条 22px 大写
    灰色带，左侧折叠箭头；保留斑马纹、混合值、错误行、颜色选择器与文字编辑器。
  - 保留现有本地草稿/回车或失焦提交/单选多选写入/服务器回显确认/拒绝恢复/IME 与键盘逻辑。
- **Ribbon、标题栏、状态栏、布局标签与命令行（`style.css`、`TitleBar.tsx`、`StatusBar.tsx`）**
  - Ribbon 面板标题居中、launcher 固定右下；大按钮图标 28px；活动 tab 与面板带连成一体；
    保留 `--ribbon-h: 92px` 固定带高与 in-band 变体弹层（不改变原生 CAD 分区矩形）。
  - 标题/QAT 行：应用菜单按钮独立化，QAT 文件组/历史组之间分隔，右侧工具组（侧栏、主题、
    语言）收紧。
  - 状态栏：坐标读数移到左侧簇（状态字之后、绘图辅助开关之前），固定宽度单元；保留全部
    真实开关、工具参数与右侧工具。
  - 布局标签/命令行/折叠菜单栏样式收紧；未添加被契约禁止的假“+”按钮。
- **图纸标签（`DocTabs.tsx`、`cad/document-tab-label.ts`）**：标签只显示文件名最后一段
  （`synthetic-four-lines.dwg`），完整宿主标签保留在 `title`；新增纯函数测试。
- **样式表拆分**：题目中 1645–1908 行的图层样式与 1397–1593 行的特性样式拆到
  `layers-palette.css` / `properties-palette.css`（`style.css` 保留 `/* @yacr-import ... */`
  占位注释，`main.tsx` 按序引入；测试 `readCss()` 解析占位以保持原契约切片）。

## 2. 实际执行（2026-12-17，Linux）

| 命令 / 工具 | 结果 |
|---|---|
| `(cd apps/desktop-ui && npm test)` | exit 0；`tsc --noEmit` + 插件 tsconfig + Node 测试 **2636 passed / 0 failed** |
| `(cd apps/desktop-ui && npm run build)` | exit 0；Vite 产出 `dist`（501 modules） |
| `cargo build --locked -p app-linux --bin yacr --features tauri/custom-protocol` | exit 0（增量编译 app-linux 9.01s） |
| `python3 scripts/check-i18n.py` | exit 0；`4710 keys, 2 catalogs`，键/占位一致、无硬编码 CJK |
| `python3 scripts/check-file-size.py` | exit 0；`5601 code file(s), limit 1000 lines` |
| `python3 scripts/check-file-naming.py` | exit 0；无 `part<digits>` |
| `python3 scripts/check-architecture.py` | exit 0；42 packages acyclic |
| `python3 scripts/check-command-docs.py` | exit 0；0 mismatches |
| `git diff --check` | exit 0 |

### 截图证据（项目自带 `scripts/capture-full.sh`）

使用项目截图工具（`YACR_PROBE_CAPTURE_FULL` → `cad_capture_full` 的 WebKit snapshot +
原生 CAD readback 合成，不读取系统桌面帧缓冲），在 Linux 原生 Wayland（`wayland-0`，
当前已保存浅色主题偏好）真实宿主 + 真实 GPU 上抓取，视口 1853×1011：

- `docs/evidence/autocad-ui-2026-12-17/desktop-home.png`：Home 界面（居中面板标题、
  文件名标签、左侧坐标读数、固定 92px 带高）。
- `docs/evidence/autocad-ui-2026-12-17/layer-properties-manager.png`：通过
  `YACR_PROBE_CAD_SCRIPT_FILE` 合成输入 `LAYER` 打开图层面板后的真实宿主截图：工具栏、
  11 列表头、当前图层绿色对勾、灯泡/太阳/锁/颜色/打印机列。
- `docs/evidence/autocad-ui-2026-12-17/properties-palette.png`：合成输入 `SELECTALL` →
  `PROPERTIES` 打开的特性面板截图：选择上下文条（“已选 4”）、对象/几何/显示分组、
  扁平双列网格、混合值与可编辑下拉。

边界说明：`YACR_PROBE_CAD_SCRIPT_FILE` 是**合成 IPC/DOM 输入，不是真实鼠标**；截图证明了
真实宿主 WebView + CAD 合成下的布局与视觉，不证明真实键盘/鼠标操作、暗色主题或其它载体。

## 3. NOT RUN / NOT VERIFIED

- 未运行全量 Rust workspace 测试/门禁（本轮只改前端与 i18n 目录；`cargo build` 已编译
  `cad-ui-core`/`cad-desktop-shell`/`app-linux`）。
- Windows/macOS/Android/iOS/Web 运行时与暗色主题截图 **NOT VERIFIED**。
- 图层面板截图只有合成夹具的图层 0 一行；多行、重命名/删除/新建表单、颜色选择弹层、
  横向溢出、真实鼠标交互没有像素证据（有纯函数/源码契约测试）。
- `LayerDetails` 在表格新布局下仍可用但未单独截图；`PropertiesPalette` 的移动底部面板
  未截图。
- 视觉对照基于 AutoCAD 布局解剖（`.slim/deepwork/replace-slint-ui/autocad-anatomy.md`），
  未取得许可的 AutoCAD 截图做逐像素 diff；因此“像素级复刻”仍是目标方向，不是像素差结论。

## 4. 第二轮（同日）：ViewCube 立方体/罗盘、浮动 NavBar、InfoCenter 搜索

- **ViewCube（`ViewCube.tsx`、`viewcube-cube.ts`、`viewcube.css`）**：所有应用域改为
  AutoCAD 2024 风格 ViewCube 立方体（不再按域区分球体/立方体）；按面法向三档明暗着色、
  圆角/内高光/清晰边线，悬停/聚焦高亮，禁用面虚线；`TOP/FRONT/RIGHT...` 标签居中且随窄面
  缩字号；新增投影罗盘环（N/E/S/W 从世界坐标轴投影，过度透视缩短时省略）；新增 `:root`
  与浅色主题 `--cube-*` token。保留标准视图点击、轨道拖拽、Home、隐藏方向按钮、不可用
  状态、ResizeObserver/主题观察器、无动画循环与无 localStorage 契约。
- **浮动 NavBar（`style.css`、`NavigationDock.tsx`）**：`.navdock` 从满高不透明右栏改为
  右上角浮动圆角卡片（`top:14px; right:8px; bottom:auto; max-height:calc(100% - 28px)`，
  `--chrome-2` 底、完整 1px 边框、6px 圆角、阴影、`overflow:hidden`）；head 固定、rail 为
  唯一滚动区；`--navrail-w: 56px` 与绝对定位不改，CAD 分区矩形不变；机械域覆盖同步中和
  新边框/阴影；`navigation-dock.test.ts` 更新为新卡片契约。
- **欢迎页/命令行（`style.css`、`recent.css`）**：欢迎页改为左侧命令面板 + 右分隔线 +
  右侧恢复/最近卡片，窄屏单列；最近文件行加图标框与统一悬停/焦点；命令行改为浅渐变凹槽
  表面、焦点色提示符、内阴影与 `--focus` 环，保持 26px 行高与既有覆盖层锚点。
- **InfoCenter 命令搜索（`TitleBar.tsx`、`InfoCenter.tsx`、`commands/infocenter.ts`、
  `infocenter.css`、i18n 中英各 5 键）**：标题栏右上真实搜索命令/别名，复用
  `filterCommandSuggestions`（历史频率、宿主别名、当前渲染域），下拉列表显示图标/命令/
  别名目标/本地化标签；支持 ArrowUp/Down、Enter、Escape（阻止冒泡，不误触 CANCEL）、Tab、
  外部点击/失焦/窗口变化关闭；禁用行给出共享 reasonKey 且不可点击；别名行派发 canonical
  `target`，仅对启用行调用 `shell.runCommand`；移动布局隐藏（由移动命令栏承担）；搜索
  弹层绝对定位，打开时标题行仅在 `is-menu-open` 下提升 z-index，不改变 30px 标题行高度。
- **特性面板清理**：多选计数只在上方上下文条显示一次，下方仅保留“应用到全部 N 个选中
  对象”提示。

### 第二轮验证（已运行）

| 命令 / 工具 | 结果 |
|---|---|
| `(cd apps/desktop-ui && npm test)` | exit 0；`tsc --noEmit` + 插件 tsconfig + Node 测试 **2649 passed / 0 failed** |
| `(cd apps/desktop-ui && npm run build)` | exit 0（Vite 产出 `dist`） |
| `cargo build --locked -p app-linux --bin yacr --features tauri/custom-protocol` | exit 0（8.29s 最终构建） |
| `cargo test -p cad-ui-core --lib --locked` | exit 0；1117 passed / 0 failed / 1 ignored（i18n 目录加载与 UI 核心契约） |
| `python3 scripts/check-i18n.py` | exit 0；**4715 keys, 2 catalogs** |
| `python3 scripts/check-file-size.py` | exit 0；5602 code files ≤1000 lines |
| `python3 scripts/check-file-naming.py` / `check-architecture.py` / `check-command-docs.py` / `git diff --check` | 全部 exit 0 |

第二轮项目截图（`scripts/capture-full.sh` 同一实机 Wayland/真实 GPU 链路，浅色主题偏好）：

- `docs/evidence/autocad-ui-2026-12-17/desktop-home.png` 已更新：右上 ViewCube 立方体 +
  N/E/S/W 罗盘、浮动 NavBar 卡片、标题栏 InfoCenter 搜索框。
- `docs/evidence/autocad-ui-2026-12-17/infocenter-search.png`：合成输入 `l` 打开 9 条命令
  结果（LAYCUR/LAYDEL/LAYER…），显示图标、命令名、中文标签与高亮行。
- `docs/evidence/autocad-ui-2026-12-17/layer-properties-manager.png`、
  `properties-palette.png` 已按最终构建重抓（图层面板 1 行；特性面板 `SELECTALL` 后
  13 行、上下文条“已选 4”）。
- **暗色主题**（`XDG_CONFIG_HOME=/tmp/opencode/yacr-dark-config` 临时偏好，不改用户配置）：
  `desktop-home-dark.png`（Ribbon/ViewCube/浮动 NavBar/InfoCenter 暗色）、
  `layer-properties-manager-dark.png`（暗色图层特性管理器）。
- 截图仍以 `YACR_PROBE_CAD_SCRIPT_FILE` 合成输入打开面板，不是真实鼠标；真实键鼠交互、
  标准视图点击/轨道拖拽像素与 Windows/macOS/Android/iOS/Web 运行时仍未截图验证。

## 5. 第三轮（同日）：Start 页项目截图、图层交互、QAT 菜单与修复

- **Start 页项目内截图路径**：`cad_capture_full`（Linux `native-below`）在存在 session 但无文档
  （`capture.no_document`）时不再失败，改为返回 WebView-only 快照——Start 页整块不透明表面就是
  完整应用内容区，绝不伪造 CAD 半层；其它 `capture.no_frame`/渲染错误仍原样拒绝。新增
  `gtk_bridge::full_capture_ui_png`、`host_read::split_document_capture` 纯判定与单测；
  `scripts/capture-full.sh` 新增 `--no-open` 选项；`scripts/test-capture-full.py` 契约同步；
  `docs/commands.md` 更新 `cad_capture_full` 说明。实机抓图：`start-page.png`。
- **真实缺陷修复（ColorChooser 被裁剪）**：交互截图发现 `.palette-window` 的 `animation: rise`
  + `overflow: hidden` 让内部 `position: fixed` 的颜色选择器相对 palette 定位并被裁剪。
  `ColorChooser` 现经 `createPortal(..., document.body)` 挂到 body，实机复测颜色选择器正常
  显示在 DIMS 行下方（`layer-color-chooser-dark.png`），并补充 portal 契约测试。
- **图层管理器交互**：
  - 图层表头可排序：新增纯 `layers/layer-sort.ts`（`current/name/visible/frozen/locked/color/
    linetype/lineweight/transparency/plot`，`unsorted → asc → desc → unsorted`，稳定保序、
    空字符串始终在后、颜色 ACI/rgb 比较）；表头按钮带 `layers__sort`、活动列 `▲/▼` 与
    i18n `layers.sort.*`；仅本地视图排序、零 IPC/零主机表修改。截图
    `layer-sort-name-dark.png`（名称升序，表头 `名称 ▲`）。
  - 图层行右键菜单：新增纯 `layers/layer-menu.ts` 复用 `ContextMenuModel`，通过
    `createPortal`/共享 `ContextMenu` 打开，含设为当前（当前层/忙时禁用）、重命名、删除
    （默认层 0 禁用）、隐藏/显示、冻结/解冻、锁定/解锁、不打印/打印、图层特性；支持
    ContextMenu 键/Shift+F10、外部点击/Escape/滚动/窗口变化关闭与焦点归还。截图
    `layer-context-menu-dark.png`。
  - `LayerRowItem` 的 `onContextMenu` 在重命名输入框内不抢事件；右键菜单/详情/表单焦点
    恢复与既有行焦点管理衔接。
- **QAT 自定义菜单**：新增 `components/QatCustomizeMenu.tsx` + `qat-customize.css`，替换标题栏
  原禁用下拉：真实“显示/隐藏快速访问工具栏”（`TOOLBAR` / `-TOOLBAR HIDE`，tooltip 标注恢复
  命令）、折叠/展开功能区、命令行开关、全屏显示开关；portal 到 body、`placeContextMenu`
  翻转/夹取、完整键盘（Up/Down/Home/End/Enter/Escape/Tab）与外部点击/失焦/滚动关闭；
  触发按钮仍在 QAT 条内（隐藏 QAT 时一并隐藏，与 AutoCAD 一致；命令行 `TOOLBAR` 可恢复）。
  截图 `qat-customize-menu-dark.png`。
- **多行图层与交互截图**：在真实宿主机用合成 `-LAYER NEW/COLOR/LOCK/PLOT N/FREEZE` 命令
  创建 `WALLS/DIMS/AXIS/HATCH/FURNITURE`，抓取
  `layer-properties-manager-multi-dark.png`、`layer-color-chooser-dark.png`、
  `layer-rename-dark.png`、`layer-delete-confirm-dark.png`。

### 第三轮验证（已运行）

| 命令 / 工具 | 结果 |
|---|---|
| `(cd apps/desktop-ui && npm test)` | exit 0；**2671 passed / 0 failed**（含新 `layer-manager-interactions`、`qat-customize`、`infocenter` 测试） |
| `(cd apps/desktop-ui && npm run build)` | exit 0 |
| `cargo build --locked -p app-linux --bin yacr --features tauri/custom-protocol` | exit 0（11.94s） |
| `cargo test -p app-linux --lib --locked host_read::tests` | exit 0；4 passed（含 start-page no-document 分支单测） |
| `cargo test -p app-linux --lib --locked` | exit 0；**221 passed / 0 failed** |
| `python3 scripts/check-i18n.py` | exit 0；**4723 keys, 2 catalogs** |
| `python3 scripts/check-file-size.py` | exit 0；**5605 code files** ≤1000 lines |
| `python3 scripts/check-file-naming.py` / `check-architecture.py` / `check-command-docs.py` / `test-capture-full.py` / `git diff --check` | 全部 exit 0 |

第三轮项目截图（`scripts/capture-full.sh` 同一实机 Wayland/真实 GPU 链路）：

- `start-page.png`：`--no-open`，浅色主题，Start 页整窗（左命令面板 + 右恢复/最近卡片）。
- `qat-customize-menu-dark.png`：QAT 自定义菜单打开（显示快速访问工具栏/折叠功能区/命令行/全屏显示）。
- `layer-sort-name-dark.png`：6 行图层表按名称升序（`名称 ▲`）。
- `layer-context-menu-dark.png`：DIMS 行右键菜单（设为当前/重命名/删除/隐藏/冻结/解锁/不打印/图层特性）。
- `layer-color-chooser-dark.png`、`layer-rename-dark.png`、`layer-delete-confirm-dark.png`：
  颜色选择器（portal 修复后可见）、行内重命名、删除确认。
- 边界：这些交互仍由 `YACR_PROBE_CAD_SCRIPT_FILE` 合成 DOM 事件驱动，不是真实鼠标/键盘；
  真实键鼠、标准视图点击/ViewCube 拖拽像素、Windows/macOS/Android/iOS/Web 运行时仍未验证。

## 6. 第四轮（同日）：可复现指针/键盘探针、布局基线与主题同步修复

- **项目内可复现指针/键盘探针**：新增 `scripts/lib/autocad-ui-probe/scenario.js` 与
  `scripts/autocad-ui-probe.cjs`。通过真实 Linux `native-below` 宿主 +
  `YACR_PROBE_CAD_SCRIPT_FILE` 注入场景，向真实 React 控件派发合成的
  `PointerEvent` / `MouseEvent` / `KeyboardEvent`（**不是 OS 设备输入**），并把真实宿主
  `cad_status` / `cad_layers` 读回做断言；同时由 `scripts/capture-full.sh` 写出
  `cad_capture_full` 截图。场景覆盖 14 项：
  - Home ribbon 图层按钮真实指针点击 → 打开图层特性管理器；
  - 名称列头点击排序（`data-sort=asc`，行序 `0, PROBE_A, PROBE_B`）；
  - 行右键 `contextmenu` 打开 portal 菜单 → 点击“设为当前” → 宿主 `cad_layers.active=PROBE_A`；
  - 颜色 swatch 触发 `ColorChooser`（rect 在视窗内可见）→ 点击 ACI 5 色块 → 宿主颜色 `aci:5/#0000ff`；
  - QAT 自定义菜单打开 → 点击“命令行”隐藏并再次恢复；
  - InfoCenter 输入 `FIT` + Enter → 宿主 `commandLog` 出现 `FIT`；
  - ViewCube：`SWITCH2D3D` 后拖拽 canvas 指针 → `cad_status.view.eye/up` 改变；点击 Home
    → 回到等轴测标准视图；点击立方体面 → 相机切换为 2D 顶视正交。
- **实测**：`node scripts/autocad-ui-probe.cjs --theme dark` **14/14 PASS**（elapsed ~18.9s）；
  `--theme light` **14/14 PASS**。结果 JSON 与截图复制到
  `docs/evidence/autocad-ui-2026-12-17/ui-probe-result-{dark,light}.json` 与
  `ui-probe-final-dark.png`。边界：合成 DOM 事件，不是真实 OS 鼠标/键盘；但输入经过真实
  WebView、真实 React chrome 与真实宿主 IPC，可重复执行。
- **可重复 AutoCAD 参考布局/颜色基线**：新增
  `apps/desktop-ui/test/fixtures/autocad-ui-layout.json`（依据 AutoCAD 2024 桌面解剖
  翻译的几何/颜色目标：titlebar 30、ribbon 92/bar 26、doc tabs 26、command row 26、
  palette head 26、layer header 22/row 24、properties row 22、navrail 56、ViewCube 128、
  palette 280–720、layers default 640、NavBar 14/8/6、深/浅主题 token、属性 42% 网格、
  图层 11 列模板）与 `test/autocad-ui-layout.test.ts`（4 项测试，锁定 CSS token、网格、
  居中标题/launcher、立方体 ViewCube 与列存在）。这是**我们自己的目标基线**，不是许可
  AutoCAD 截图的逐像素 diff。
- **主题同步真实缺陷修复**：移动布局 Start 页既不挂 `TitleBar` 也不挂导航坞，原
  `useHostTheme` 只在 `ThemeToggle` 里调用，导致宿主 `theme=light` 不生效、页面停留在
  首次绘制缓存（暗色）。`ShellChrome` 现在在最外层调用
  `useHostTheme(shell.status?.theme, reportedSurfaceMode(shell))`，主题在桌面/移动/Start
  页都按宿主值应用；`theme.test.ts` 增加回归断言。实机复测移动 Start 页浅色背景
  `rgb(221,227,234)`，并抓取 `start-page-mobile-light.png` / `start-page-mobile-dark.png`。
- **Start 页浅/暗/移动截图**：`start-page.png`（浅色桌面）、`start-page-dark.png`
  （暗色桌面）、`start-page-mobile-light.png`、`start-page-mobile-dark.png` 均由
  `scripts/capture-full.sh --no-open`（无文档 WebView-only 分支）实机抓取。

### 第四轮验证（已运行）

| 命令 / 工具 | 结果 |
|---|---|
| `node scripts/autocad-ui-probe.cjs --theme dark` | exit 0；**14/14 checks passed** |
| `node scripts/autocad-ui-probe.cjs --theme light` | exit 0；**14/14 checks passed** |
| `(cd apps/desktop-ui && npm test)` | exit 0；**2676 passed / 0 failed** |
| `(cd apps/desktop-ui && npm run build)` | exit 0 |
| `cargo build --locked -p app-linux --bin yacr --features tauri/custom-protocol` | exit 0 |
| `cargo test -p app-linux --lib --locked` | exit 0；**221 passed / 0 failed** |
| `python3 scripts/check-i18n.py` / `check-file-size.py`（5610 files） / `check-file-naming.py` / `check-architecture.py` / `check-command-docs.py` / `test-capture-full.py` / `git diff --check` | 全部 exit 0 |
| `node --check scripts/autocad-ui-probe.cjs` / `node --check scripts/lib/autocad-ui-probe/scenario.js` | exit 0 |

边界：未取得许可 AutoCAD 参考截图逐像素 diff；`autocad-ui-probe` 为可复现的合成 DOM
指针/键盘事件（非 OS 设备）；其它载体 Windows/macOS/Android/iOS/Web 运行时仍 **NOT VERIFIED**。

## 7. 第五轮（同日）：Ribbon 上下文选项卡（文字编辑器）

- **功能**：新增 `apps/desktop-ui/src/ribbon/contextual-text.ts`，实现 AutoCAD 风格的
  选区上下文选项卡 **文字编辑器 / Text Editor**：
  - 仅当宿主 `cad_status.selection` 非空且 `type` 行是单值未混合的文本族
    （`AcDbText` / `AcDbMText` / `AcDbMultiLeader`，大小写不敏感）时出现；混合/未知/空
    选区不猜测。
  - 追加在永久 `RIBBON_TABS` 尾部（不破坏 AutoCAD 结构 fixture）；出现时自动切到该选项卡，
    选区结束/类型变化时回到之前的永久选项卡，用户在上下文选项卡可见时手动切换不强制拉回。
  - 面板“文字编辑 / Text Edit”：`TEXTEDIT`（大按钮）、`SCALETEXT`、`TEXTFIT`、
    `JUSTIFYTEXT`、`TEXTALIGN`、`TEXTMASK`、`TEXTUNMASK`；面板“属性 / Properties”：
    `PROPERTIES`（大按钮）、`TEXTTOFRONT`。全部是真实 host 命令/共享 shell action，无
    占位按钮；折叠菜单栏（`RibbonMenuBar`）接收同一 `tabs` 列表。
  - `RibbonTab` 既有 `contextual` 标记用于 `.ribbon-tab.is-contextual` 样式（`--ok` 顶部
    强调条，active 时 `--ok` 下边线）；新增 i18n 键 `ribbon.contextual.text`、
    `ribbon.panel.contextual_text`（中英各 2 键）。
- **探针扩展**：`scripts/lib/autocad-ui-probe/scenario.js` 增加第 8 阶段：`SELECTALL` →
  `ERASE` → `TEXT`（合成指针点击画布点 + 命令文本 `HELLO`）→ `SELECTALL`，验证
  `.ribbon-tab.is-contextual` 与“文字编辑/Text Edit”面板出现；同时关闭图层面板使最终
  截图显示干净的上下文选项卡。探针现在 **15 项检查**，暗/浅主题均 **15/15 PASS**；
  结果 JSON 与截图更新到 `ui-probe-result-{dark,light}.json`、
  `contextual-text-tab-{dark,light}.png`。
- **验证**：`(cd apps/desktop-ui && npm test)` **2680 passed / 0 failed**；
  `autocad-ui-probe` 暗/浅 **15/15 PASS**；`npm run build` / `cargo build` OK；
  `check-i18n.py`（4725 keys）、`check-file-size.py`（5613 files）、`check-file-naming.py`、
  `check-architecture.py`、`check-command-docs.py`、`test-capture-full.py`、
  `git diff --check`、`node --check` 全部通过；新增 `test/contextual-ribbon.test.ts` 4 项。
- **边界**：上下文选项卡检测为满足 `type` 行文本族的选区；混合选区中的单个文字对象不会
  触发（与当前宿主选区投影一致），未实现更复杂的 AutoCAD 多上下文选项卡（如表格/标注/
  多重引线专属选项卡）；探针仍为合成 DOM 事件，不是 OS 设备输入；其它载体运行时
  **NOT VERIFIED**。

## 8. 第六轮（同日）：图层状态管理器（Layer States Manager）

- **结构化读**：新增 request-carrying host read `cad_layer_states`（`kind:
  "layerStates"`）：
  - `crates/cad-ui-core/src/layer_state.rs`：`LayerStatesResponse { states: [{ name,
    layerCount }], cap }`、`LAYER_STATES_KIND`、`LAYER_STATES_UNSUPPORTED =
    "unsupported-runtime: layerStates"`、`from_host` 与 JSON camelCase 测试；
  - `crates/cad-host/src/layer_states.rs`：`HostCore::layer_states()` 从既有会话
    `LayerStates` 读取快照列表与 cap（32），无文档返回空列表 + cap 32；
  - `crates/cad-ui-core/src/host_read.rs` / `session/host_read.rs` / `session/registry.rs`：
    新 Request/Answer 变体、序列化/反序列化、no-seam 拒绝、会话路由与共享 row
    `cad_layer_states`；`app-web` viewer 的 shared-command 列表与
    `cad-desktop-shell` registered_commands fixture 同步。
  - `docs/commands.md` 增加 `cad_layer_states` 段；`docs/compatibility.md` 更新
    `LAYERSTATE`/`LAYERSTATESAVE` 行。
- **前端对话框**：新增 `layers/layer-states.ts`（解析、`LAYERSTATE SAVE/RESTORE/DELETE`
  命令构造与空名/控制字符拒绝、错误识别）与 `components/LayerStatesDialog.tsx` +
  `layer-states.css`：
  - 从图层特性管理器工具栏“图层状态管理器”按钮打开（`.layers__states-trigger`），
    portal 到 `document.body` 的模态居中对话框（AutoCAD 风格标题栏、名称输入 + 保存状态、
    状态计数 `n / 32`、名称/图层数表头与可选行、恢复/删除/关闭底栏、两步删除确认、
    Escape 关闭/取消确认、背景点击关闭、初始焦点落在名称输入）；
  - 读 `cad_layer_states`；写仍走共享命令漏斗的 `LAYERSTATE …` 行（不新增第二写 IPC）；
    保存/删除后轮询有界读取宿主结果，恢复后回调刷新图层面板，拒绝原因按 `layerstate.*`
    显示，空名在本地拒绝；全部文案中英同步（新增 20 keys，共 4745 keys）。
- **探针**：`scripts/lib/autocad-ui-probe/scenario.js` 增加 Layer States Manager 阶段：
  从图层工具栏打开对话框 → 输入 `PLAN A` 保存并由宿主 `cad_layer_states` 验证 →
  关闭后经 PROBE_B 锁定约束说明改用层 `0` 切当前层 → 重开对话框恢复 `PLAN A` 并验证
  `cad_layers.active` 从 `0` 回到 `PROBE_A` → 两步确认删除并验证宿主列表移除。
  探针现在 **19 项检查**，暗/浅主题均 **19/19 PASS**。
- **截图**：实机 `capture-full.sh` 抓取
  `layer-states-manager-dark.png` / `layer-states-manager-light.png`（真实宿主中通过
  `-LAYER` 创建 6 层后保存 `PLAN A`/`PLAN B` 两状态并选中第一行；非真实鼠标，
  `YACR_PROBE_CAD_SCRIPT_FILE` 合成 DOM 事件驱动）。

### 第六轮验证（已运行）

| 命令 / 工具 | 结果 |
|---|---|
| `cargo test -p cad-ui-core --lib --locked` | exit 0；**1123 passed / 1 ignored** |
| `cargo test -p cad-host --lib --locked` | exit 0；**566 passed / 0 failed** |
| `cargo test -p app-linux --lib --locked` | exit 0；**221 passed / 0 failed** |
| `cargo test -p app-web --locked` | exit 0 |
| `cargo fmt --all -- --check` | exit 0（修齐既有 `host_read.rs` 测试换行） |
| `(cd apps/desktop-ui && npm test)` | exit 0；**2687 passed / 0 failed**（含新 `layer-states.test.ts` 7 项） |
| `node scripts/autocad-ui-probe.cjs --theme dark/light --at 32 --timeout 110` | 各 exit 0；**19/19 PASS** |
| `(cd apps/desktop-ui && npm run build)` / `cargo build --locked -p app-linux --bin yacr --features tauri/custom-protocol` | exit 0 |
| `check-i18n.py`（4745 keys）/ `check-file-size.py` / `check-file-naming.py` / `check-architecture.py` / `check-command-docs.py` / `test-capture-full.py` / `git diff --check` | 全部通过 |

边界：命名图层状态仍是**会话内**存储（无 DWG 命名层状态表、无 `.las` 文件），对话框/探针
明确展示此边界；探针仍是合成 DOM 事件，非 OS 设备输入；其它载体运行时 **NOT VERIFIED**。

## 9. 第七轮（同日）：图层状态过滤器与真实 OS 级输入探针（Xvfb + X11 XTEST）

- **图层状态过滤器**：新增 `layers/layer-filter.ts`（`all` / `on` / `off` / `frozen` /
  `locked` / `overridden`，按宿主存储的 `off`/`frozen`/`locked`/`overridden` 字段过滤，
  未知过滤值回退全部、不修改输入数组）；图层特性管理器工具栏新增真实 `<select>` 过滤器
  （`.layers__filter-select`，图标 + 无障碍标签），应用顺序为搜索 → 状态过滤 → 排序；
  中英各新增 7 keys（共 4752）。实机截图 `layer-filter-locked-dark.png`：在 6 行图层表中
  选择“锁定的图层”后仅显示 DIMS 行。
- **真实缺陷修复（OS 探针发现）**：`LayerStatesDialog` 在首次 `cad_layer_states` 读取
  未完成时禁用名称输入，但原挂载 `useEffect` 立即调用 `focus()`，对 disabled 输入无效；
  真实指针/键盘探针发现打开对话框后键入落回触发按钮。现改为 loading 结束后聚焦一次
  （`initialFocusDone` ref，后续动作不抢焦点），并补契约断言。
- **可重复真实 OS 级输入探针**：新增 `scripts/autocad-ui-os-probe.cjs` +
  `scripts/lib/autocad-ui-os-probe/{geometry,scenario}.js`：
  - 脚本自行启动私有 `Xvfb` 1600×1000（X11 `native-below` 宿主，`GDK_BACKEND=x11`），
    用 `xdotool` 经 **X11 XTEST 注入真实 OS 级指针与键盘事件**（不是 DOM 合成事件）；
    先在相同布局上做一次 DOM 几何发现，再用真实事件驱动下列流程：
    * 真实鼠标点击命令输入框 + 真实键盘输入 `-LAYER NEW OSA,OSB`、`LAYER` 打开图层特性管理器；
    * 真实鼠标点击 OSA 状态单元格设为当前层；
    * 真实鼠标点击“图层状态管理器”+ 键盘输入 `OS STATE` 回车保存、Esc 关闭；
    * 真实鼠标点击层 0、重新打开图层状态管理器、键盘 Tab×2 + Enter 恢复、Esc 关闭；
    * 真实鼠标打开 QAT 自定义菜单 + 键盘 Down/Down/Enter 关闭再恢复命令行；
    * 真实鼠标点击 InfoCenter + 键盘输入 `FIT` 回车执行。
  - 页面脚本仅监听真实送达的 DOM 事件并读回宿主 `cad_layers` / `cad_layer_states` /
    `cad_status`；断言真实 pointer/keyboard 事件计数、图层创建、活动层 `0 → OSA → 0 → OSA`
    时间线、`OS STATE` 保存、命令行恢复、`FIT` 日志。
  - **实测**：`--theme dark` 与 `--theme light` 均 **7/7 checks passed**；结果 JSON
    `docs/evidence/autocad-ui-2026-12-17/os-probe-result-{dark,light}.json`。
- **边界（诚实）**：该探针是 **Xvfb 虚拟显示 + X11 XTEST** 的真实 OS 输入路径，不是物理
  USB/PS2 设备，也不是 Wayland 合成器输入（本会话中 Wayland 下 ydotoold 可注入 uinput 事件
  但无法确认目标窗口焦点，未作为验收）；真实物理键鼠、Wayland 原生输入与
  Windows/macOS/Android/iOS/Web 运行时仍 **NOT VERIFIED**。

### 第七轮验证（已运行）

| 命令 / 工具 | 结果 |
|---|---|
| `node scripts/autocad-ui-os-probe.cjs --theme dark` | exit 0；**7/7 checks passed** |
| `node scripts/autocad-ui-os-probe.cjs --theme light` | exit 0；**7/7 checks passed** |
| `(cd apps/desktop-ui && npm test)` | exit 0；**2690 passed / 0 failed**（含 `layer-filter.test.ts`） |
| `(cd apps/desktop-ui && npx tsc --noEmit)` / `npm run build` / `cargo build --locked -p app-linux --bin yacr --features tauri/custom-protocol` | exit 0 |
| `python3 scripts/check-i18n.py` | exit 0；**4752 keys, 2 catalogs** |
| `check-file-size.py`（5622 files）/ `check-file-naming.py` / `check-architecture.py` / `check-command-docs.py` / `test-capture-full.py` / `git diff --check` / `node --check`（4 脚本） | 全部通过 |

边界：图层过滤器只过滤本地视图、不写宿主；OS 探针为 Xvfb + X11 XTEST 虚拟显示输入
（非物理设备/Wayland）；未与许可 AutoCAD 截图逐像素 diff；其它载体运行时仍 **NOT VERIFIED**。

## 10. 第八轮（同日）：Ribbon 当前图层画廊、受限布局/像素基线与探针扩展

- **Ribbon 当前图层画廊（AutoCAD 图层下拉框）**：
  - 新增 `apps/desktop-ui/src/ribbon/gallery.ts`（`RibbonGallerySpec` / `LAYER_GALLERY`、
    当前层优先的只读投影、真实 `off`/`frozen`/`locked` 状态标记）与
    `components/RibbonLayerGallery.tsx`；作为 `RibbonPanel.gallery` 数据挂在 Home > Layers 面板
    头部（不进入 `items` 命令模型、不新增命令 token；`palettesOffered === false` 的载体不渲染）。
  - 触发按钮显示当前层颜色点、层名、状态图标与下拉箭头；弹出列表复用宿主 `cad_layers` 的
    真实行数据（颜色点、名称、灯泡/雪花/锁标记、当前层勾选），点击行经共享 store
    `setActive` 发送 `cad_set_active_layer`（与图层特性管理器状态单元格同一宿主写入），
    底部固定入口打开图层特性管理器。弹出层与 QAT 菜单同模式 portal 到 `document.body`、
    `position: fixed` 锚定触发器并随视口变化夹紧；不改变固定 92px ribbon 带高度。
  - 新增 `apps/desktop-ui/src/layers/shared-store.ts`：图层特性管理器与 ribbon 画廊共用
    一份 `LayersStore`，任一表面的当前层/层表写入立即发布到另一表面；管理器打开时仍主动
    `load()` 刷新。中英各新增 5 keys（共 **4757**）。新增契约测试
    `apps/desktop-ui/test/ribbon-layer-gallery.test.ts`（6 项）。
  - 实机截图（`docs/evidence/autocad-ui-2026-12-17/`）：
    `layer-gallery-dark.png` / `layer-gallery-light.png` 显示 0 / WALLS（红点）/
    DIMS（绿点 + 锁标记）与“图层特性管理器”入口；暗/浅色下触发按钮 open 态分别采用各自的
    `--pressed` 色（截图时移除了背景 transition，避免未聚焦 WebView 快照停在过渡起点）。
- **受限布局/像素对照基线脚本**：
  - 新增 `scripts/autocad-ui-baseline.py` 与自测 `scripts/test-autocad-ui-baseline.py`：
    以仓库自有 fixtures `apps/desktop-ui/test/fixtures/autocad-ui-layout.json`（AutoCAD 2024
    桌面解剖的自有测量目标，**非许可 AutoCAD 截图**）为基线，检查真实全窗截图的区域高度
    顺序、各带主色（titlebar / ribbon tabs / ribbon band / document tabs / layout tabs /
    statusbar）、工作区画布背景色（fixture `backgrounds` 记录捕获配置文件使用的 native
    clear colour：dark `#212830`、light `#ffffff`）与命令行输入域存在性；含深/浅容差与 JSON
    报告。fixture 新增 `layoutTabsHeightPx` / `statusbarHeightPx` / `backgrounds`，并由
    `autocad-ui-layout.test.ts` 锁定。
  - 真实暗/浅截屏对照：`python3 scripts/autocad-ui-baseline.py --dark ... --light ...` 均
    **2/2 screenshots passed**，报告 `layout-baseline-report.json`，截图
    `layout-baseline-home-{dark,light}.png`；脚本自测 `test-autocad-ui-baseline.py` 对合成帧
    通过、篡改 ribbon 带色后按预期失败。
- **OS 级输入探针扩展到 8 项**：`scripts/autocad-ui-os-probe.cjs` 几何发现新增读取
  `.ribbon-gallery__trigger` 与弹出层 `0` / `OSA` 行中心；真实 X11 XTEST 流程在图层状态
  恢复后真实点击打开画廊并点击 `0` 行把当前层切回 `0`，断言时间线最终为 `0`、触发按钮
  文本同步为 `0`、弹出层关闭。`--theme dark` / `--theme light` 均 **8/8 checks passed**，
  结果见 `os-probe-result-{dark,light}.json`。
- **DOM 探针稳定性修正**：`scripts/lib/autocad-ui-probe/scenario.js` 在 `TEXT` 点选前显式
  派发一次 `resize` 并等待 350ms，让未聚焦 WebView 延迟的 ResizeObserver 报告落地为宿主
  canvas metrics；此前该拍点请求被宿主以 `InvalidInput("stale canvas metrics revision")`
  拒绝（探针阶段性问题，**未改宿主输入路径**）。修正后 `autocad-ui-probe.cjs` 暗/浅主题
  均 **19/19 checks passed**。

### 第八轮验证（已运行）

| 命令 / 工具 | 结果 |
|---|---|
| `node scripts/autocad-ui-os-probe.cjs --theme dark` | exit 0；**8/8 checks passed** |
| `node scripts/autocad-ui-os-probe.cjs --theme light` | exit 0；**8/8 checks passed** |
| `node scripts/autocad-ui-probe.cjs --theme dark` / `--theme light` | exit 0；均 **19/19 checks passed** |
| `python3 scripts/autocad-ui-baseline.py --dark ... --light ...` | exit 0；**2/2 screenshots passed** |
| `python3 scripts/test-autocad-ui-baseline.py` | **self-test OK** |
| `(cd apps/desktop-ui && npm test)` | exit 0；**2696 passed / 0 failed**（含 `ribbon-layer-gallery.test.ts`） |
| `(cd apps/desktop-ui && npx tsc --noEmit)` / `npm run build` / `cargo build --locked -p app-linux --bin yacr --features tauri/custom-protocol` | exit 0 |
| `cargo test -p cad-ui-core --lib --locked` | exit 0；**1123 passed / 1 ignored** |
| `cargo test -p cad-host --lib --locked` | exit 0；**566 passed** |
| `cargo test -p app-linux --lib --locked` | exit 0；**221 passed** |
| `cargo test -p app-web --locked` / `cargo fmt --all -- --check` | exit 0 |
| `python3 scripts/check-i18n.py` | exit 0；**4757 keys, 2 catalogs** |
| `check-file-size.py`（5627 files）/ `check-file-naming.py` / `check-architecture.py` / `check-command-docs.py` / `test-capture-full.py` / `git diff --check` / `node --check`（3 个 OS 探针脚本） | 全部通过 |

边界：图层画廊只读取宿主 `cad_layers` 并通过既有 `cad_set_active_layer` 写当前层，不新增
渲染/图层语义；基线是自有 fixture 的受限布局/主色对照，**不是**许可 AutoCAD 截图逐像素
diff；OS 探针仍是 Xvfb + X11 XTEST 虚拟显示输入（非物理设备/Wayland 合成器）；真实物理
键鼠、Wayland 原生输入与 Windows/macOS/Android/iOS/Web 运行时仍 **NOT VERIFIED**。

## 11. 第九轮（同日）：Visual Styles 画廊、Options 已修改标记与许可截图边界

- **Ribbon Visual Styles 画廊（View > Visualize）**：
  - 扩展 `ribbon/gallery.ts` 的 `RibbonGalleryKind` 为 `layers | visualStyles`，新增
    `VISUAL_STYLES_GALLERY`；新增 `ribbon/visual-styles-gallery.ts` 纯模型与
    `components/RibbonVisualStylesGallery.tsx`；`VIEW_VISUALIZE_PANEL` 以 panel data
    挂载，不进入命令 `items`、不重排既有 2D/3D、Projection、IBL 控件。
  - 画廊列出 7 个卡片：live `Wireframe`（`VSCURRENT WIREFRAME`）与 `Shaded`
    （`VSCURRENT SHADED`）；`Conceptual` / `Hidden` / `Realistic` / `Sketchy` / `X-Ray`
    为真实 pending 卡片（`disabled`、虚线预览、`Not wired` 徽标，`title` 说明本构建只实现
    Wireframe/Shaded），**无 command 字段、不可点击**。live 卡片经 `shell.canCommand`
    + `DOCUMENT_SCOPED_COMMANDS` 门禁，点击走统一 `shell.runCommand`。
  - 与图层画廊同模式 portal 固定下拉（2 列卡片网格），视口内夹紧、随 resize 重定位；
    触发按钮显示当前宿主 `cad_status.visualStyle` 的预览与名称；`visualStyleToken`
    只接受宿主文档拼写（`WIREFRAME/2DWIREFRAME/2D`、`SHADED/SHADEDWITHEDGES`），未知值
    不猜测。中英各新增 13 keys（共 **4772**）。新增契约测试
    `ribbon-visual-styles-gallery.test.ts`（5 项）；暗/浅截图
    `visual-styles-gallery-{dark,light}.png`（活跃 Shaded 带勾选，Wireframe 为另一可用
    卡片，其余 5 个 pending）。
- **Options 对话框细节：已修改页签标记**：
  - 新增纯函数 `dirtyTabs(dirtyFieldIds)`（`options/options-draft.ts`，经 `options.ts`
    导出），把 staged 差异字段映射为不重复的页签 id；`OptionsDialog` 在页签按钮上渲染
    `.options-tab__dirty` 强调色圆点，并给出 `options.tab.modified_aria` 可访问名称与
    `options.tab.modified` tooltip；未修改页签不显示标记。中英各新增 2 keys（计入 4772）。
    新增契约测试 `options-dirty-tabs.test.ts`（2 项）；暗/浅截图
    `options-dialog-dirty-{dark,light}.png` 显示修改 `crosshairSize` 后“显示”页签圆点与
    底部“未应用的修改：1”。
- **许可 AutoCAD 参考截图边界（显式记录）**：新增
  `docs/autocad-ui-reference-baseline.md`，记录本仓库/环境没有许可 AutoCAD 截图且不可再
  分发；现有基线仅为自有解剖 fixture 的结构/主色容差对照，不宣称逐像素复刻；文档给出
  未来若获得本机许可截图时的区域/间距/色板容差流程与不得入库/不得改 token 对比度的规则。
- **OS 级探针扩展到 9 项**：真实点击切换到 View 页签、打开 Visual Styles 画廊并点击
  Wireframe 卡片，断言宿主 `cad_status.visualStyle === 'WIREFRAME'`、菜单关闭、触发按钮
  更新；图层画廊触发文本在切页签后通过轮询快照保留。场景读回从 12s 延到 15s（runner
  17s/23s 预算）以避免固定读回落在真实点击之后。暗/浅均 **9/9 checks passed**；DOM 探针
  暗/浅均 **19/19 checks passed**。

### 第九轮验证（已运行）

| 命令 / 工具 | 结果 |
|---|---|
| `node scripts/autocad-ui-os-probe.cjs --theme dark` / `--theme light` | exit 0；均 **9/9 checks passed** |
| `node scripts/autocad-ui-probe.cjs --theme dark` / `--theme light` | exit 0；均 **19/19 checks passed** |
| `(cd apps/desktop-ui && npx tsc --noEmit && npm test)` | exit 0；**2703 passed / 0 failed**（含 2 个新测试文件） |
| `(cd apps/desktop-ui && npm run build)` / `cargo build --locked -p app-linux --bin yacr --features tauri/custom-protocol` | exit 0 |
| `cargo test -p cad-ui-core --lib --locked` | exit 0；**1123 passed / 1 ignored** |
| `cargo test -p cad-host --lib --locked` | exit 0；**566 passed** |
| `cargo test -p app-linux --lib --locked` | exit 0；**221 passed** |
| `cargo test -p app-web --locked` / `cargo fmt --all -- --check` | exit 0 |
| `python3 scripts/check-i18n.py` | exit 0；**4772 keys, 2 catalogs** |
| `check-file-size.py`（5633 files）/ `check-file-naming.py` / `check-architecture.py` / `check-command-docs.py` / `test-capture-full.py` / `test-autocad-ui-baseline.py` / `git diff --check` / `node --check` | 全部通过 |

边界：Visual Styles 画廊只有 Wireframe/Shaded 为真实宿主 token，其余 5 个是显式禁用
pending（未实现、不改渲染）；Options 标记只反映 staged 差异、不写宿主；许可 AutoCAD
截图对照 **NOT RUN**（无许可参考截图，见 `docs/autocad-ui-reference-baseline.md`）；
OS 探针仍是 Xvfb + X11 XTEST 虚拟显示输入，真实物理键鼠/Wayland 原生输入与
Windows/macOS/Android/iOS/Web 运行时仍 **NOT VERIFIED**。

## 12. 第十轮（同日）：许可参考截图对照工具、真实 Wayland 输入尝试与探针清理

- **可选本机参考截图对照（`--reference` / `--reference-spec`）**：
  - `scripts/autocad-ui-baseline.py` 新增外部参考图比较模式：参考图仅按路径读取、不复制/
    不入库（许可 AutoCAD 截图必须放仓库外）。规格 JSON 用归一化坐标定义 `regions` 与
    `boundaries`：区域逐项比较主色（`colorTolerance` 默认 12）、平均 RGB
    （`meanTolerance` 默认 18）、主色占比差（`shareTolerance` 默认 0.25）、top-3 色板
    （`paletteTolerance` 默认 24）；边界在 `y ± tolerance` 归一化窗口内检测相邻行最大
    RGB 跳变，要求目标图与参考图都达到 `minContrast`（默认 4）。任何一项超差都会让该
    截图 FAIL，报告 JSON 记录 `reference.results`。
  - 自测 `scripts/test-autocad-ui-baseline.py` 增加三条路径：合成参考帧通过“区域/色板”
    与“边界”检查、参考标题栏改色触发 `reference-region-titlebar-dominant` FAIL（目标自身
    fixture 基线仍 PASS）、在均匀带内伪造边界触发 `reference-boundary-flat-band` FAIL。
  - **未对许可 AutoCAD 截图运行**（环境无许可截图；`docs/autocad-ui-reference-baseline.md`
    已记录边界、规格示例与不提交规则）；自测仅使用合成帧，不构成真实软件对照结论。
- **真实 Wayland 原生输入尝试（本机 GNOME/Mutter `wayland-0`，session active）**：
  - `wtype -k a` / `wtype 'abc'` → `Compositor does not support the virtual keyboard
    protocol`（exit 1）：Mutter 不实现 `zwp_virtual_keyboard_v1`。
  - `ydotoold`（自定义 socket）创建 `event16`（`/proc/bus/input/devices` 可见
    `ydotoold virtual device`），但 `ydotool mousemove -a -x 500 -y 500` 后
    XWayland `xdotool getmouselocation` 仍为 `x:567 y:1034`；应用页监听脚本
    `events {pointerdown:0,mousedown:0,click:0,keydown:0}`。即输入未到达活动 Wayland
    seat/应用。
  - `org.gnome.Mutter.RemoteDesktop.CreateSession`：短连接 gdbus 首次返回 session 路径但
    进程退出后对象消失；持久 `Gio` 连接可 introspect 到
    `org.gnome.Mutter.RemoteDesktop.Session`（含 `Start/Stop`、
    `NotifyPointerMotionAbsolute/Relative`、`NotifyPointerButton`、
    `NotifyKeyboardKeycode/Keysym`），随后 `CreateSession` 返回
    `org.freedesktop.DBus.Error.Failed: Session creation inhibited`，无法建立可重复的
    原生注入会话；未绕过权限/解锁/系统截图。
  - 结论：真实 Wayland 原生输入在本环境 **BLOCKED / NOT VERIFIED**；已清理 ydotoold
    与 socket，`ydotoold_left=0`。
- **OS 探针清理修复**：`scripts/autocad-ui-os-probe.cjs` 原先在 try 末尾调用
  `process.exit(code)`，跳过 finally 导致每轮遗留私有 `Xvfb` 进程；改为设置
  `process.exitCode` 并 `return`（catch 同样），验证 `xvfb_before=0` → 9/9 PASS →
  `xvfb_after=0`。暗/浅仍 **9/9 checks passed**，结果 JSON 已更新。
- **文档**：`docs/autocad-ui-reference-baseline.md` 补充外部参考对照规格/命令与 Wayland
  尝试结果；本轮改动仅脚本与文档，未改前端/Rust 源码。

### 第十轮验证（已运行）

| 命令 / 工具 | 结果 |
|---|---|
| `python3 scripts/test-autocad-ui-baseline.py` | **self-test OK**（含 reference 通过/区域失败/边界失败三路径） |
| `python3 -m py_compile scripts/autocad-ui-baseline.py scripts/test-autocad-ui-baseline.py` | exit 0 |
| `node scripts/autocad-ui-os-probe.cjs --theme dark` / `--theme light` | exit 0；均 **9/9 checks passed**；`xvfb_left=0`/`ydotool_left=0` |
| `(cd apps/desktop-ui && npm test)` / `npx tsc --noEmit` | exit 0；**2703 passed / 0 failed**（本轮无前端改动，最终树复核） |
| `cargo test -p cad-ui-core --lib --locked` / `cargo test -p cad-host --lib --locked` / `cargo test -p app-linux --lib --locked` / `cargo test -p app-web --locked` / `cargo fmt --all -- --check` | exit 0（1123/1 ignored、566、221、app-web、fmt） |
| `check-i18n.py`（4772 keys）/ `check-file-size.py`（5637 files）/ `check-file-naming.py` / `check-architecture.py` / `check-command-docs.py` / `check-tauri-capabilities.py` / `check-fixture-manifest.py` / `test-capture-full.py` / `git diff --check` / `node --check` | 全部通过 |

边界：参考对照模式仅以合成帧自测，**许可 AutoCAD 截图对照 NOT RUN**；Wayland 原生输入
尝试因合成器协议/权限受阻，**NOT VERIFIED**；OS 探针仍为 Xvfb + X11 XTEST 虚拟显示输入；
物理键鼠与 Windows/macOS/Android/iOS/Web 运行时仍 **NOT VERIFIED**。

## 13. 第十一轮（同日）：Hatch Editor 上下文选项卡

- **上下文 Hatch Editor 选项卡**：新增 `apps/desktop-ui/src/ribbon/contextual-hatch.ts`：
  - `hatchSelectionType(selection)` / `contextualHatchTab(selection)` 只在非空、单一未混合
    `type` 行为 `AcDbHatch`（大小写不敏感）时打开；缺失/混合/空/其它类型不猜测。
  - `CONTEXTUAL_HATCH_TAB` 为冻结的 `contextual: true` 尾随选项卡（不在 `RIBBON_TABS` 中），
    三个面板：Pattern（`HATCHEDIT` 大按钮 + 既有 SOLID/GRADIENT 变体、`HATCHTOBACK`）、
    Boundary（`HATCHGENERATEBOUNDARY`、`HATCHSETBOUNDARY`）、Properties（`PROPERTIES`
    shell action）。全部条目都是已有真实命令/shell action，无 `pendingKey`/假按钮；裸
    `HATCHEDIT` 仍保持既有 `hatchedit.needs_option` 明确拒绝，不伪造编辑对话框。
  - `Ribbon.tsx` 将原 Text Editor 专用逻辑泛化为**单一上下文槽**：`textContextual ??
    hatchContextual` 计算 `contextualTab/contextualId`，动态追加到 `RIBBON_TABS` 尾部，
    自动选中并在选区结束/切换家族时恢复上一个永久页签；手动切走仍保留（AutoCAD 行为）。
  - 中英各新增 3 keys（共 **4775**）：`ribbon.contextual.hatch`、
    `ribbon.panel.hatch_pattern`、`ribbon.panel.hatch_boundary`。新增
    `contextual-hatch.test.ts`（3 项），更新 `contextual-ribbon.test.ts` 的通用尾随槽断言。
  - 本轮未新增 Hatch Editor 实机截图：脚本化创建 HATCH 选区时 `HATCH` 工具仍需确认
    边界捕获，未在截图中展示；该页签由纯检测测试、词表/目录测试与 Ribbon 源码契约覆盖。
- **前端完整验证**：`(cd apps/desktop-ui && npx tsc --noEmit && npm test)` →
  **2706 passed / 0 failed**；`npm run build` / `cargo build --locked -p app-linux --bin yacr
  --features tauri/custom-protocol` exit 0；DOM 探针暗/浅均 **19/19**；OS 探针暗/浅均
  **9/9**（运行前后 `xvfb_left=0`/`ydotool_left=0`）。

### 第十一轮验证（已运行）

| 命令 / 工具 | 结果 |
|---|---|
| `(cd apps/desktop-ui && npx tsc --noEmit && npm test)` | exit 0；**2706 passed / 0 failed** |
| `npm run build` / `cargo build --locked -p app-linux --bin yacr --features tauri/custom-protocol` | exit 0 |
| `node scripts/autocad-ui-probe.cjs --theme dark` / `--theme light` | 均 **19/19 checks passed** |
| `node scripts/autocad-ui-os-probe.cjs --theme dark` / `--theme light` | 均 **9/9 checks passed** |
| `cargo test -p cad-ui-core --lib --locked` | **1123 passed / 1 ignored** |
| `cargo test -p cad-host --lib --locked` | **566 passed** |
| `cargo test -p app-linux --lib --locked` | **221 passed** |
| `cargo test -p app-web --locked` / `cargo fmt --all -- --check` | exit 0 |
| `check-i18n.py`（**4775 keys**）/ `check-file-size.py`（**5637 files**）/ naming / test-check-file-naming / architecture / command-docs / test-check-command-docs / tauri-capabilities / fixture-manifest / capture-full / test-autocad-ui-baseline / `git diff --check` / `node --check`（4 脚本） | 全部通过 |

边界：Hatch Editor 页签仅按宿主 `type` 行检测，未实机截图；许可 AutoCAD 截图对照仍
**NOT RUN**；Wayland 原生/物理输入与 Windows/macOS/Android/iOS/Web 运行时仍
**NOT VERIFIED**。

## 14. 第十二轮（同日）：Quick Select 对话框与结构化 QSELECT 准入

- **AutoCAD 风格 Quick Select 模态对话框**：
  - 新增 `properties/quick-select.ts`（纯模型）：10 个宿主 `SelectionProperty`（TYPE/LAYER/
    COLOR/LINETYPE/LINEWEIGHT/LINETYPESCALE/TRANSPARENCY/SPACE/TEXT/NAME）、8 个运算符
    （`= != > < >= <= ~ *`）、两种作用域（整个图形当前空间 / 当前选择）、三种应用方式
    （包含/排除/追加）；`quickSelectCommand` 生成宿主 `parse_qselect_request` 接受的精确
    `QSELECT <PROPERTY> <OP> <VALUE> [APPEND|EXCLUDE] [SELECTION]` 行；含空格值自动双引号，
    内嵌双引号在本地按 `properties.quick_select.quote_unsupported` 拒绝（宿主语法无转义）；
    运算符 `*`（Select All）按宿主语义忽略值并输出 `*`。所有匹配/拒绝仍由宿主负责。
  - 新增 `components/QuickSelectDialog.tsx` + `components/quick-select.css`：portal 到
    `document.body` 的模态（role=dialog / aria-modal，Escape/backdrop 关闭），表单含
    特性、运算符、值（`*` 时禁用）、应用到、如何应用、实时命令行预览、错误/拒绝行、
    Cancel/OK；OK 前用 `shell.canCommand(command)` 与 `DOCUMENT_SCOPED_COMMANDS` 门禁，
    提交走唯一 `shell.submitCommand(command)` 漏斗；首焦点落在值输入。
  - `PropertiesPalette` 头部新增 Quick Select 图标按钮（`properties__head-actions` 包裹，
    保留既有 close 按钮与命令），点击打开对话框。
  - **准入镜像补全**：前端 `argument-command-predicates.ts` 新增 `isQSelectArgument`：
    保留 legacy `<PROPERTY> <value>`，并按宿主 `looks_like_structured_query` 规则校验结构化
    形（完整属性表、运算符表、非空值、单次 APPEND/EXCLUDE/SELECTION、拒绝未知尾 token），
    `ARGUMENT_COMMANDS.QSELECT.parse` 改用它；未放宽 FILTER/GETSEL 的既有语法。
  - 中英各新增 38 keys（共 **4810**）。新增 `quick-select.test.ts`（5 项）：选项表/双语文案、
    命令行构造（含引号/通配符/Apply/Scope/错误）、legacy+结构化准入、组件源码与 CSS token。
  - 实机截图：`quick-select-dialog-{dark,light}.png`（LAYER `~` `Wall*` + 当前选择 + 追加，
    预览 `QSELECT LAYER ~ Wall* APPEND SELECTION`）。端到端宿主检查
    `quick-select-execution.json`：合成 DOM 触发打开属性面板与对话框，输入 LAYER `0`
    提交后宿主 `commandLog=["QSELECT"]`、`selectionCount=4`、`error=null`、对话框关闭。

### 第十二轮验证（已运行）

| 命令 / 工具 | 结果 |
|---|---|
| `(cd apps/desktop-ui && npx tsc --noEmit && npm test)` | exit 0；**2711 passed / 0 failed** |
| `npm run build` / `cargo build --locked -p app-linux --bin yacr --features tauri/custom-protocol` | exit 0 |
| `node scripts/autocad-ui-probe.cjs --theme dark` / `--theme light` | 均 **19/19 checks passed** |
| `node scripts/autocad-ui-os-probe.cjs --theme dark` / `--theme light` | 均 **9/9 checks passed**；`xvfb_left=0`/`ydotool_left=0` |
| Quick Select 端到端宿主检查（`quick-select-execution.json`） | `commandLog=["QSELECT"]`、`selectionCount=4`、`error=null` |
| `cargo test -p cad-ui-core --lib --locked` | **1123 passed / 1 ignored** |
| `cargo test -p cad-host --lib --locked` | **566 passed** |
| `cargo test -p app-linux --lib --locked` | **221 passed** |
| `cargo test -p app-web --locked` / `cargo fmt --all -- --check` | exit 0 |
| `check-i18n.py`（**4810 keys**）/ `check-file-size.py`（**5639 files**）/ naming / test-check-file-naming / architecture / command-docs / test-check-command-docs / tauri-capabilities / fixture-manifest / capture-full / test-autocad-ui-baseline / `git diff --check` / `node --check`（4 脚本） | 全部通过 |

边界：Quick Select 不提供宿主未建模的独立 "Object type" 字段（用 TYPE 特性谓词代替），也不
伪造 `.nfl` 命名过滤器；许可 AutoCAD 参考截图对照仍 **NOT RUN**；Wayland 原生/物理输入与
Windows/macOS/Android/iOS/Web 运行时仍 **NOT VERIFIED**。

## 15. 第十三轮（同日）：Find and Replace Text 对话框

- **AutoCAD 风格 Find and Replace 对话框**：
  - 新增 `search/find-replace.ts`：生成宿主 `parse_find_argument` 接受的精确
    `FIND <needle>`（报告）与 `FIND <needle> => <replacement>`（一次事务替换，空替换为显式
    删除）命令行；needle 去首尾空白且非空；needle 内含 `=>` 本地拒绝
    （`find_replace.needle_arrow`，宿主无转义）；换行/控制字符拒绝
    （`find_replace.control_char`）。
  - 新增 `components/FindReplaceDialog.tsx` + `components/find-replace.css`：portal 模态
    （role=dialog、aria-modal、Escape/backdrop 关闭，首焦点在“查找内容”），字段“查找内容 /
    替换为”，实时双行命令行预览（`查找：FIND …` 与 `全部替换：FIND … => …`），Find / Replace
    All / Close 按钮；两按钮都经 `shell.canCommand` + `DOCUMENT_SCOPED_COMMANDS` 门禁并走
    唯一 `shell.submitCommand` 漏斗；宿主仍拥有匹配、大小写/块标志（FINDMATCH/FINDINCLUDE）
    与拒绝。说明文字明确“替换为空即删除匹配”。
  - **入口**：Annotate > Text 面板新增 `FIND` 小按钮（`action: SHELL_ACTIONS.findReplace`，
    不冒充裸 router token）；`chrome/surfaces.ts` 新增 `findReplace` 单浮层状态 +
    `openFindReplace/closeFindReplace`，`ChromeSurfaces` 渲染对话框，`PANEL_ACTIONS` 映射
    `findReplace: openFindReplace`；`local-selectors.ts` 把**裸** `FIND` 作为 chrome-local
    `findReplace` 拦截（`FIND alpha` / `FIND alpha => beta` 仍走既有 router 语法，不受影响）。
  - 中英各新增 15 keys（共 **4825**）。新增 `find-replace.test.ts`（5 项）：命令行构造/
    校验、裸 FIND 与参数形式分流、组件与入口接线、surfaces store 幂等、双语文案与 CSS token。
  - 同时移除 Quick Select 与 Find 对话框 backdrop/card 的入场动画，避免未聚焦 WebView 快照
    停在动画起点（与图层/视觉样式画廊相同的确定性截图修正）。
  - 实机截图：`find-replace-dialog-{dark,light}.png`（HELLO → WORLD，预览
    `查找：FIND HELLO` / `全部替换：FIND HELLO => WORLD`）。端到端宿主检查
    `find-replace-execution.json`：裸 `FIND` 打开对话框，输入 alpha 点击“查找” →
    对话框关闭、`commandLog=["FIND"]`、`error=null`。

### 第十三轮验证（已运行）

| 命令 / 工具 | 结果 |
|---|---|
| `(cd apps/desktop-ui && npx tsc --noEmit && npm test)` | exit 0；**2716 passed / 0 failed** |
| `npm run build` / `cargo build --locked -p app-linux --bin yacr --features tauri/custom-protocol` | exit 0 |
| `node scripts/autocad-ui-probe.cjs --theme dark` / `--theme light` | 均 **19/19 checks passed** |
| `node scripts/autocad-ui-os-probe.cjs --theme dark` / `--theme light` | 均 **9/9 checks passed**；`xvfb_left=0`/`ydotool_left=0` |
| Find and Replace 端到端宿主检查（`find-replace-execution.json`） | `commandLog=["FIND"]`、`dialogClosed=true`、`error=null` |
| `cargo test -p cad-ui-core --lib --locked` | **1123 passed / 1 ignored** |
| `cargo test -p cad-host --lib --locked` | **566 passed** |
| `cargo test -p app-linux --lib --locked` | **221 passed** |
| `cargo test -p app-web --locked` / `cargo fmt --all -- --check` | exit 0 |
| `check-i18n.py`（**4825 keys**）/ `check-file-size.py`（**5642 files**）/ naming / test-check-file-naming / architecture / command-docs / test-check-command-docs / tauri-capabilities / fixture-manifest / capture-full / test-autocad-ui-baseline / `git diff --check` / `node --check`（4 脚本） | 全部通过 |

边界：Find 对话框只提供宿主已有的报告/全部替换两种动作（无逐个 Replace/Find Next 导航、
无命名过滤器文件）；许可 AutoCAD 参考截图对照仍 **NOT RUN**；Wayland 原生/物理输入与
Windows/macOS/Android/iOS/Web 运行时仍 **NOT VERIFIED**。

## 16. 第十四轮（同日）：Block Reference 上下文选项卡

- **上下文 Block Reference 选项卡**：新增 `apps/desktop-ui/src/ribbon/contextual-block.ts`：
  - `blockSelectionType(selection)` / `contextualBlockTab(selection)` 只在非空、单一未混合
    `type` 行为 `AcDbBlockReference`（大小写不敏感）时打开；缺失/混合/空/其它类型不猜测。
  - `CONTEXTUAL_BLOCK_TAB` 为冻结的 `contextual: true` 尾随选项卡（不在 `RIBBON_TABS` 中），
    两个面板：Block（`EXPLODE` 大按钮、`ATTSYNC`、`BATTORDER`、`ATTDISP`、`PROPERTIES`
    action）与 Modify（`COPY`/`MOVE`/`ROTATE`/`SCALE`/`MIRROR`/`ERASE`/`SELECTSIMILAR`）；
    全部是既有真实命令/shell action，无 `pendingKey`/假按钮；`BEDIT` 为宿主具名拒绝，故意不
    放入（避免死按钮）。
  - `Ribbon.tsx` 的单一上下文槽继续级联：`textContextual ?? hatchContextual ?? blockContextual`，
    动态追加到 `RIBBON_TABS` 尾部并保留恢复永久页签逻辑。
  - 中英各新增 1 key（`ribbon.contextual.block`，共 **4826**）；新增
    `contextual-block.test.ts`（3 项），更新 `contextual-hatch.test.ts` 的级联断言。
  - 未新增实机截图：测试夹具不含块参照，脚本化创建/选择 INSERT 未纳入本轮截图；该页签由
    纯检测测试、目录/文案测试与 Ribbon 源码契约覆盖。

### 第十四轮验证（已运行）

| 命令 / 工具 | 结果 |
|---|---|
| `(cd apps/desktop-ui && npx tsc --noEmit && npm test)` | exit 0；**2719 passed / 0 failed** |
| `npm run build` / `cargo build --locked -p app-linux --bin yacr --features tauri/custom-protocol` | exit 0 |
| `node scripts/autocad-ui-probe.cjs --theme dark` / `--theme light` | 均 **19/19 checks passed** |
| `node scripts/autocad-ui-os-probe.cjs --theme dark` / `--theme light` | 均 **9/9 checks passed**；`xvfb_left=0`/`ydotool_left=0` |
| `cargo test -p cad-ui-core --lib --locked` | **1123 passed / 1 ignored** |
| `cargo test -p cad-host --lib --locked` | **566 passed** |
| `cargo test -p app-linux --lib --locked` | **221 passed** |
| `cargo test -p app-web --locked` / `cargo fmt --all -- --check` | exit 0 |
| `check-i18n.py`（**4826 keys**）/ `check-file-size.py`（**5645 files**）/ naming / test-check-file-naming / architecture / command-docs / test-check-command-docs / tauri-capabilities / fixture-manifest / capture-full / test-autocad-ui-baseline / `git diff --check` / `node --check`（4 脚本） | 全部通过 |

边界：Block Reference 页签无实机截图；许可 AutoCAD 参考截图对照仍 **NOT RUN**；Wayland
原生/物理输入与 Windows/macOS/Android/iOS/Web 运行时仍 **NOT VERIFIED**。

## 17. 第十五轮（同日）：Layout 条"新建布局"控件与 Hatch/Block 上下文页签截图证据

- **Layout 条"新建布局"按钮（AutoCAD 底部布局条 +）**：
  - `layout/layout-tabs.ts` 新增纯函数 `layoutNewCommand(rawName)`：去首尾空白、空名/控制
    字符返回 `null`，否则生成宿主 `LAYOUT NEW <name>`（`isLayoutArgument` 已支持带空格名字）。
  - `components/LayoutTabs.tsx` 在 tab 列表尾部加入 `+` 图标按钮（`shell.canCommand('LAYOUT NEW Layout1')`
    门禁），点击后在 26px 条内显示内联名称输入（自动聚焦、Enter 提交走 `shell.submitCommand`，
    Escape/blur 取消并回焦 `+`）；不改变布局条高度与分区 rect。中英各 +2 keys
    （`layout.new` / `layout.new_placeholder`，共 **4828**）。
  - 新增 `layout-new-control.test.ts`（3 项）：命令行构造/拒绝、组件接线、条高度样式；更新
    `chrome-affordances.test.ts` 的 import 断言。
  - 实机截图：`layout-new-tab-{dark,light}.png`（example01.dxf 新建 QA SHEET 后布局条显示
    模型/Layout1/Layout2/QA SHEET 与尾部 `+`）。端到端宿主检查 `layout-new-execution.json`：
    `+` 点击 → 输入框聚焦 → 输入 `QA Sheet` 提交 → `layoutNames=["Layout1","Layout2","QA SHEET"]`、
    表单关闭、`error=null`。
- **补齐 Hatch Editor / Block Reference 上下文页签实机截图**：
  - Hatch：`fixtures/dxf/hatch-styles/multi-style.dxf`（3 个 HATCH）在 `SELECTALL` 后出现
    “图案填充编辑器”页签（Pattern/Boundary/Properties 面板，选中 3 个 AcDbHatch）—— 截图
    `hatch-contextual-{dark,light}.png`。
  - Block：`fixtures/dxf/qcad-examples/example01.dxf` 经 `QSELECT TYPE = INSERT` 选中 5 个
    `AcDbBlockReference` 后出现“块参照”页签（Block/Modify 面板）—— 截图
    `block-contextual-{dark,light}.png`（无导入错误提示；`QSELECT` 同时验证结构化准入与块参照
    上下文页签的真实宿主联动）。

### 第十五轮验证（已运行）

| 命令 / 工具 | 结果 |
|---|---|
| `(cd apps/desktop-ui && npx tsc --noEmit && npm test)` | exit 0；**2722 passed / 0 failed** |
| `npm run build` / `cargo build --locked -p app-linux --bin yacr --features tauri/custom-protocol` | exit 0 |
| `node scripts/autocad-ui-probe.cjs --theme dark` / `--theme light` | 均 **19/19 checks passed** |
| `node scripts/autocad-ui-os-probe.cjs --theme dark` / `--theme light` | 均 **9/9 checks passed**；`xvfb_left=0`/`ydotool_left=0` |
| Layout 新建端到端宿主检查（`layout-new-execution.json`） | `layoutNames` 含 `QA SHEET`、表单关闭、`error=null` |
| `cargo test -p cad-ui-core --lib --locked` | **1123 passed / 1 ignored** |
| `cargo test -p cad-host --lib --locked` | **566 passed** |
| `cargo test -p app-linux --lib --locked` | **221 passed** |
| `cargo test -p app-web --locked` / `cargo fmt --all -- --check` | exit 0 |
| `check-i18n.py`（**4828 keys**）/ `check-file-size.py`（**5647 files**）/ naming / test-check-file-naming / architecture / command-docs / test-check-command-docs / tauri-capabilities / fixture-manifest / capture-full / test-autocad-ui-baseline / `git diff --check` / `node --check`（4 脚本） | 全部通过 |

边界：布局 `+` 只做 `LAYOUT NEW <name>`（重命名/删除仍走现有命令/键入入口）；许可 AutoCAD
参考截图对照仍 **NOT RUN**；Wayland 原生/物理输入与 Windows/macOS/Android/iOS/Web 运行时
仍 **NOT VERIFIED**。

## 18. 第十六轮（同日）：状态栏 Workspace Switching 入口

- **状态栏工作空间切换按钮（AutoCAD 右下角 Workspace Switching）**：
  - `StatusBar.tsx` 在右侧工具区（Options 之前）新增紧凑 `IconButton`
    `statusbar__workspace-switch`（`icon="swap"`、`aria-label` `status.workspace`），点击通过
    既有 chrome-local `shell.runCommand('WORKSPACE')` 打开真实 `WorkspaceSelector` 面板；
    `title` 显示当前工作空间名（`useWorkspaceSnapshot` +
    `workspacePreset/workspaceName`，如“工作空间: 草图与注释 (WORKSPACE)”）。
  - 仅 22×20px 图标，不挤压状态栏右侧预算，不新增 shell 状态或假字段。复用既有
    `status.workspace` / workspace 文案 keys，未新增 i18n key（保持 4828）。
  - 移除 `.workspace-panel` 入场动画（`rise var(--t-med)`），使未聚焦 WebView 快照也能确定性
    显示面板（与图层/视觉样式/Quick Select/Find 对话框同一处理）。
  - 新增 `statusbar-workspace.test.ts`（2 项）：按钮接线/无硬编码 CJK/文案 keys、22×20px
    几何与 hover token。
  - 实机截图：`workspace-switch-{dark,light}.png`（点击后左上角显示“工作空间”浮层，
    含“草图与注释/当前/内置”与设置/保存按钮，状态栏右下角可见切换图标）。
    端到端检查 `workspace-switch-execution.json`：点击后 `/workspace-panel` 打开，
    `rows=["草图与注释当前内置"]`，title 含当前工作空间名。

### 第十六轮验证（已运行）

| 命令 / 工具 | 结果 |
|---|---|
| `(cd apps/desktop-ui && npx tsc --noEmit && npm test)` | exit 0；**2724 passed / 0 failed** |
| `npm run build` / `cargo build --locked -p app-linux --bin yacr --features tauri/custom-protocol` | exit 0 |
| `node scripts/autocad-ui-probe.cjs --theme dark` / `--theme light` | 均 **19/19 checks passed** |
| `node scripts/autocad-ui-os-probe.cjs --theme dark` / `--theme light` | 均 **9/9 checks passed**（dark 与并发 npm test 同跑出现一次 6/9 计时抖动，单独重跑 9/9；light 9/9）；`xvfb_left=0`/`ydotool_left=0` |
| Workspace 切换端到端检查（`workspace-switch-execution.json`） | 面板打开、当前工作空间行正确、title 正确 |
| `cargo test -p cad-ui-core --lib --locked` | **1123 passed / 1 ignored** |
| `cargo test -p cad-host --lib --locked` | **566 passed** |
| `cargo test -p app-linux --lib --locked` | **221 passed** |
| `cargo test -p app-web --locked` / `cargo fmt --all -- --check` | exit 0 |
| `check-i18n.py`（**4828 keys**）/ `check-file-size.py`（**5648 files**）/ naming / test-check-file-naming / architecture / command-docs / test-check-command-docs / tauri-capabilities / fixture-manifest / capture-full / test-autocad-ui-baseline / `git diff --check` / `node --check`（4 脚本） | 全部通过 |

边界：工作空间预设仍为会话内内存状态（不落盘）；许可 AutoCAD 参考截图对照仍
**NOT RUN**；Wayland 原生/物理输入与 Windows/macOS/Android/iOS/Web 运行时仍
**NOT VERIFIED**。

## 19. 第十七轮（同日）：布局页签右键菜单（激活/重命名/删除/新建）

- **AutoCAD 布局条右键菜单**：
  - 新增纯数据 `layout/layout-menu.ts`：`layoutTabMenu(tab, canCreate)` 生成
    激活布局 / 重命名布局… / 删除布局… / 新建布局… 四项（稳定的 `LAYOUT_MENU_IDS`；
    模型页与不支持的页签禁用重命名/删除，当前激活页禁用激活，无 `LAYOUT` 命令时禁用新建）；
    `layoutDeleteConfirmMenu()` 提供两步删除确认（删除布局 / 取消）。
  - `layout/layout-tabs.ts` 新增 `layoutRenameCommand(old, new)` 与 `layoutDeleteCommand(name)`
    纯函数（trim、拒绝空名/控制字符、重命名同名 no-op），分别生成宿主
    `LAYOUT RENAME <old> <new>` / `LAYOUT DELETE <name>`。
  - `components/LayoutTabs.tsx` 给每个布局页签接 `onContextMenu`，复用既有共享
    `ContextMenu`（与图层行/CAD 快捷键菜单相同的键盘/外部点击关闭行为）；重命名在页签位置
    显示内联输入（自动聚焦并全选、Enter 提交走共享 `shell.submitCommand`、Escape/blur 取消），
    删除先进入确认菜单再提交，新建复用第十五轮的布局条内联 `+` 表单。
  - 移除共享 `.context-menu` 的入场 `fade` 动画，避免未聚焦 WebView 快照静止在 opacity 0
    （此前暗色截图菜单不可见、浅色偶然可见；移除后暗/浅均确定绘制）。
  - 中英各 +6 keys（`layout.menu.activate/rename/delete/new`、`layout.rename`、
    `layout.delete_yes`，共 **4834**）。新增 `layout-context-menu.test.ts`（3 项）覆盖命令构造器、
    菜单模型启用状态、组件接线与无动画断言；同步更新既有 import 断言。
  - 实机截图：`layout-context-menu-{dark,light}.png`（example01.dxf 右键 Layout1 显示
    激活/重命名/删除/新建菜单）。端到端 `layout-menu-execution.json`：菜单重命名 Layout1 →
    内联输入 `QA Sheet` → 宿主 `layouts=["QA SHEET","Layout2"]`；再右键 Layout2 → 删除布局…
    → 确认菜单 `["删除布局","取消"]` → 点击删除 → `layouts=["QA SHEET"]`，全程 `error=null`。

### 第十七轮验证（已运行）

| 命令 / 工具 | 结果 |
|---|---|
| `(cd apps/desktop-ui && npx tsc --noEmit && npm test)` | exit 0；**2727 passed / 0 failed** |
| `npm run build` / `cargo build --locked -p app-linux --bin yacr --features tauri/custom-protocol` | exit 0 |
| `node scripts/autocad-ui-probe.cjs --theme dark` / `--theme light` | 均 **19/19 checks passed** |
| `node scripts/autocad-ui-os-probe.cjs --theme dark` / `--theme light` | 均 **9/9 checks passed**；`xvfb_left=0`/`ydotool_left=0` |
| Layout 右键菜单端到端宿主检查（`layout-menu-execution.json`） | 重命名/删除均落宿主、确认两步、`error=null` |
| `check-i18n.py`（**4834 keys**）/ `check-file-size.py`（**5649 files**）/ naming / architecture / command-docs / tauri-capabilities / fixture-manifest / capture-full / test-autocad-ui-baseline / `git diff --check` | 全部通过 |

边界：右键菜单的删除是布局行级真实操作（无内容恢复/撤销语义，由宿主 `LAYOUT DELETE`
决定）；许可 AutoCAD 参考截图对照仍 **NOT RUN**；Wayland 原生/物理输入与
Windows/macOS/Android/iOS/Web 运行时仍 **NOT VERIFIED**。

## 20. 第十八轮（同日）：上下文 Dimension（尺寸标注）页签

- **AutoCAD 风格标注上下文页签**：
  - 新增 `ribbon/contextual-dimension.ts`：`dimensionSelectionType(selection)` 只在非空、单一
    未混合 `type` 行为 `AcDbDimension`（大小写不敏感、trim）时返回类型名；混合/空/其它类型
    返回 `null`。`CONTEXTUAL_DIMENSION_TAB` 为冻结的 `contextual: true` 尾随页签（不在
    `RIBBON_TABS` 中），含两个面板：
    - **标注**（`ribbon.panel.dimension`）：`DIMEDIT`（大按钮，文字替代）、`DIMTEDIT`（文字
      位置/旋转）、`DIMOVERRIDE`（标注变量覆盖）、`DIMSPACE`（调整标注间距）；
    - **样式**（`ribbon.panel.dimension_style`）：`DIMSTYLE`（大按钮）、`PROPERTIES`（共享
      属性面板 action）。
  - 全部条目都是真实宿主命令或共享 shell action，无 `pendingKey`/假按钮；`Ribbon.tsx` 在既有
    text → hatch → block 级联之后追加 dimension 尾随槽，并沿用相同的自动切换/退出回退逻辑。
  - 中英各 +2 keys（`ribbon.contextual.dimension`、`ribbon.panel.dimension_style`，共
    **4836**）；新增 `contextual-dimension.test.ts`（3 项）覆盖检测、冻结页签/真实命令与
    级联接线；同步更新 `contextual-block.test.ts` / `contextual-hatch.test.ts` 级联断言。
  - 实机截图：`dimension-contextual-{dark,light}.png`（`fixtures/dxf/qcad-examples/example01.dxf`
    经 `QSELECT TYPE = DIMENSION` 选中 13 个 `AcDbDimension`，页签条尾部出现“尺寸标注”上下文
    页签并显示“标注/样式”两个面板，选中标注以橙色夹点高亮）。端到端检查
    `dimension-contextual-execution.json`：`selectionCount=13`、`typeRow.value="AcDbDimension"`、
    `contextualTab="尺寸标注"`、`panels=["标注","样式"]`、`error=null`。

### 第十八轮验证（已运行）

| 命令 / 工具 | 结果 |
|---|---|
| `(cd apps/desktop-ui && npx tsc --noEmit && npm test)` | exit 0；**2730 passed / 0 failed** |
| `npm run build` / `cargo build --locked -p app-linux --bin yacr --features tauri/custom-protocol` | exit 0 |
| `node scripts/autocad-ui-probe.cjs --theme dark` / `--theme light` | 均 **19/19 checks passed** |
| `node scripts/autocad-ui-os-probe.cjs --theme dark` / `--theme light` | 均 **9/9 checks passed**；`xvfb_left=0`/`ydotool_left=0` |
| Dimension 上下文页签端到端检查（`dimension-contextual-execution.json`） | 13 个 `AcDbDimension`、上下文页签/面板正确、`error=null` |
| `check-i18n.py`（**4836 keys**）/ `check-file-size.py`（**5651 files**）/ naming / architecture / command-docs / tauri-capabilities / fixture-manifest / capture-full / test-autocad-ui-baseline / `git diff --check` | 全部通过 |

边界：上下文页签只呈现真实命令，`DIMEDIT`/`DIMTEDIT`/`DIMOVERRIDE`/`DIMSPACE` 的宿主语法与
拒绝仍由宿主决定；`DIMJOGLINE`/`DIMBREAK` 等具名拒绝未放入页签；许可 AutoCAD 参考截图对照
仍 **NOT RUN**；Wayland 原生/物理输入与 Windows/macOS/Android/iOS/Web 运行时仍 **NOT VERIFIED**。

## 21. 第十九轮（同日）：上下文 Table（表格）页签

- **AutoCAD 风格表格上下文页签**：
  - 新增 `ribbon/contextual-table.ts`：`tableSelectionType(selection)` 只在非空、单一未混合
    `type` 行为 `AcDbTable`（大小写不敏感、trim）时命中；混合/空/其它类型返回 `null`。
    `CONTEXTUAL_TABLE_TAB` 为冻结的 `contextual: true` 尾随页签（不在 `RIBBON_TABS` 中），
    含两个面板：
    - **表格**（`ribbon.panel.table`）：`TABLEDIT`（大按钮，单元格编辑，带 `draw.kind.tabledit.hint`）、
      `TABLEEXPORT`（导出 CSV，带 hint）、`TABLESTYLE`（表格样式，带 hint）；
    - **属性**（`properties.panel`）：`PROPERTIES`（共享属性面板 action，大按钮）。
  - 全部条目均为真实宿主命令或共享 shell action，无 `pendingKey`/假按钮；`Ribbon.tsx` 在
    text → hatch → block → dimension 级联之后追加 table 尾随槽，沿用同一自动切换/退出回退逻辑。
  - 中英各 +1 key（`ribbon.contextual.table`，共 **4837**）；新增
    `contextual-table.test.ts`（3 项）覆盖检测、冻结页签/真实命令/提示键与级联接线；同步更新
    `contextual-block.test.ts` / `contextual-hatch.test.ts` / `contextual-dimension.test.ts`
    的级联断言。
  - 实机截图：`table-contextual-{dark,light}.png`（无文档启动后经虚拟命令输入 `NEW` →
    `TABLE 2 2 40 10 0 0` → `SELECTALL`，新建 2×2 表格并选中 1 个 `AcDbTable`，页签条尾部出现
    “表格”上下文页签，显示“表格/属性”面板）。端到端检查
    `table-contextual-execution.json`：`selectionCount=1`、`typeRow.value="AcDbTable"`、
    `contextualTab="表格"`、`panels=["表格","属性"]`、`error=null`。

### 第十九轮验证（已运行）

| 命令 / 工具 | 结果 |
|---|---|
| `(cd apps/desktop-ui && npx tsc --noEmit && npm test)` | exit 0；**2733 passed / 0 failed** |
| `npm run build` / `cargo build --locked -p app-linux --bin yacr --features tauri/custom-protocol` | exit 0 |
| `node scripts/autocad-ui-probe.cjs --theme dark` / `--theme light` | 均 **19/19 checks passed** |
| `node scripts/autocad-ui-os-probe.cjs --theme dark` / `--theme light` | 均 **9/9 checks passed**；`xvfb_left=0`/`ydotool_left=0` |
| Table 上下文页签端到端检查（`table-contextual-execution.json`） | 选中 `AcDbTable`、上下文页签/面板正确、`error=null` |
| `check-i18n.py`（**4837 keys**）/ `check-file-size.py`（**5653 files**）/ naming / architecture / command-docs / tauri-capabilities / fixture-manifest / capture-full / test-autocad-ui-baseline / `git diff --check` | 全部通过 |

边界：表格页签只呈现真实命令，`TABLEDIT` 等宿主语法/拒绝仍由宿主决定；该截图从无文档启动
新建空白图并用虚拟命令输入造表（合成 DOM 事件经真实 WebView，不是真实鼠标/键盘）；许可
AutoCAD 参考截图对照仍 **NOT RUN**；Wayland 原生/物理输入与 Windows/macOS/Android/iOS/Web
运行时仍 **NOT VERIFIED**。

## 22. 第二十轮（同日）：图纸页签右键菜单

- **AutoCAD 风格图纸页签右键菜单**：
  - 新增纯数据 `cad/doc-tab-menu.ts`：`docTabMenu(can)` 生成固定顺序的四项真实宿主命令：
    - 第一组 `doc.file`：`NEW`（新建，键 `qat.new`）、`OPEN`（打开图纸，键 `file.open`）、
      `SAVE`（保存，键 `qat.save`）；
    - 第二组 `doc.close`（分隔线后）：`CLOSE`（关闭图纸，键 `doctabs.close`）。
    - 每项按 `shell.canCommand(command)` 决定 `enabled`，不可用时不隐藏而是禁用；
      `DOC_TAB_MENU_IDS` 固定稳定 id。
  - `components/DocTabs.tsx` 给打开的图纸页签接 `onContextMenu`（`preventDefault` 后记录
    指针位置），复用共享 `ContextMenu`（与图层行、布局页签、CAD 快捷键菜单相同的键盘/外部
    点击关闭模型）；`onRun` 关闭菜单并把 `item.command` 交给共享 `shell.runCommand` 漏斗。
  - 复用既有四个 i18n 键，无新增 key（保持 **4837**）；新增 `doc-tab-menu.test.ts`（2 项）
    覆盖模型顺序/命令/admission 与组件接线、无硬编码 CJK。
  - 实机截图：`doc-tab-menu-{dark,light}.png`（example01.dxf 右键图纸页签显示
    新建/打开图纸/保存/关闭图纸 四项菜单）。端到端 `doc-tab-menu-execution.json`：右键 →
    点击“关闭图纸” → 图纸页签消失并回到开始页，`beforeLabel=fixtures/.../example01.dxf`、
    `afterLabel=null`、`startTabActive=true`、菜单关闭、`error=null`。

### 第二十轮验证（已运行）

| 命令 / 工具 | 结果 |
|---|---|
| `(cd apps/desktop-ui && npx tsc --noEmit && npm test)` | exit 0；**2735 passed / 0 failed** |
| `npm run build` / `cargo build --locked -p app-linux --bin yacr --features tauri/custom-protocol` | exit 0 |
| `node scripts/autocad-ui-probe.cjs --theme dark` / `--theme light` | 均 **19/19 checks passed** |
| `node scripts/autocad-ui-os-probe.cjs --theme dark` / `--theme light` | 均 **9/9 checks passed**；`xvfb_left=0`/`ydotool_left=0` |
| 图纸页签菜单端到端检查（`doc-tab-menu-execution.json`） | 点击关闭图纸后 `afterLabel=null`、回到开始页、`error=null` |
| `check-i18n.py`（**4837 keys**）/ `check-file-size.py`（**5655 files**）/ naming / architecture / command-docs / tauri-capabilities / fixture-manifest / capture-full / test-autocad-ui-baseline / `git diff --check` | 全部通过 |

边界：菜单只派发既有真实命令，`OPEN`/`SAVE` 的宿主文件对话框与写盘语义不变；截图与端到端
为合成 DOM 事件经真实 WebView（非真实鼠标）；许可 AutoCAD 参考截图对照仍 **NOT RUN**；
Wayland 原生/物理输入与 Windows/macOS/Android/iOS/Web 运行时仍 **NOT VERIFIED**。

## 23. 第二十一轮（同日）：状态栏右键自定义菜单

- **AutoCAD 风格状态栏自定义（Status Bar Customization）**：
  - 新增 chrome-local 会话 store `chrome/statusbar-items.ts`（`statusBarItemsSnapshot` /
    `subscribeStatusBarItems` / `toggleStatusBarItem` / `setStatusBarItemVisible` /
    `resetStatusBarItems` / `statusBarItemFromMenuId`）：仅保存**可见性**，不改 CAD 设置；
    7 个可切换项默认全部可见——`coordinates`（坐标）、`viewMode`（视图模式）、`grid`（栅格）、
    `ortho`（正交）、`snap`（捕捉）、`osnap`（对象捕捉）、`hoverPreview`（悬停预览）。
    外层 store 与 workspace 相同（`useSyncExternalStore`），新增 `useStatusBarItems` hook。
  - `statusBarCustomizeMenu(visible, available)` 纯函数生成三分组菜单模型：显示
    （坐标/视图模式）、绘图辅助（栅格/正交/捕捉/对象捕捉/悬停预览）、重置（全部显示）。
    可切换项带 `checked`，当前宿主未投影的项（`available=false`）保持可见但禁用；全部可见时
    “全部显示”禁用、任意隐藏后启用。
  - **共享 `ContextMenu` 支持可勾选行**：`ContextMenuItem` 新增可选 `checked`；
    `ContextMenu.tsx` 对带 `checked` 的行渲染 `role="menuitemcheckbox"` + `aria-checked` 和
    `.context-menu__check` 勾选位（未带 `checked` 的既有菜单完全不变，仍为 `menuitem`）；新增
    `.context-menu__check` 12px 对齐样式。
  - `components/StatusBarContextMenu.tsx` 为菜单状态提供独立 hook（不影响 `StatusBar.tsx`
    “纯投影、无本地 useState”的既有契约）：在状态栏根节点 `onContextMenu` 上阻止浏览器
    默认菜单并打开共享 `ContextMenu`；`onRun` 识别 `STATUS_BAR_MENU_IDS.reset` 调
    `resetStatusBarItems()`，其余经 `statusBarItemFromMenuId` 调 `toggleStatusBarItem`。
  - `components/StatusBar.tsx` 按 `statusItems.*` 条件渲染坐标、视图模式与五个绘图辅助
    toggle；隐藏只影响可见性，功能仍可通过命令/功能键访问；菜单本身可在状态栏任意位置
    再次右键打开，不会自锁。
  - 中英各 +1 key（`status.customize.show_all`，共 **4838**）；新增
    `statusbar-customize.test.ts`（3 项）覆盖 store 切换/订阅/重置、菜单模型 checked/enabled
    与可用性、组件接线/无硬编码 CJK/共享菜单勾选支持；同步更新 `statusbar-workspace.test.ts`
    的组合 import 断言与 `context-menu.test.ts` 的菜单项 role 断言。
  - 实机截图：`statusbar-menu-{dark,light}.png`（example01.dxf 右键状态栏显示 7 项勾选 +
    禁用的“全部显示”）。端到端 `statusbar-menu-execution.json`：右键→点击“栅格”→状态栏
    栅格 chip 消失；再次打开菜单该行 `aria-checked=false`、`全部显示` 启用；点击“全部显示”
    → 栅格 chip 恢复，菜单关闭，`error=null`。

### 第二十一轮验证（已运行）

| 命令 / 工具 | 结果 |
|---|---|
| `(cd apps/desktop-ui && npx tsc --noEmit && npm test)` | exit 0；**2738 passed / 0 failed** |
| `npm run build` / `cargo build --locked -p app-linux --bin yacr --features tauri/custom-protocol` | exit 0 |
| `node scripts/autocad-ui-probe.cjs --theme dark` / `--theme light` | 均 **19/19 checks passed** |
| `node scripts/autocad-ui-os-probe.cjs --theme dark` / `--theme light` | 均 **9/9 checks passed**；`xvfb_left=0`/`ydotool_left=0` |
| 状态栏自定义端到端检查（`statusbar-menu-execution.json`） | 隐藏栅格后 chip 消失、check 状态与 Show all 正确、恢复后 chip 回归、`error=null` |
| `check-i18n.py`（**4838 keys**）/ `check-file-size.py`（**5657 files**）/ naming / architecture / command-docs / tauri-capabilities / fixture-manifest / capture-full / test-autocad-ui-baseline / `git diff --check` | 全部通过 |

边界：状态栏可见性为会话内 chrome 状态（不落盘、不改变任何 CAD 开关，也不进入 workspace
预设快照）；截图与端到端为合成 DOM 事件经真实 WebView（非真实鼠标）；许可 AutoCAD 参考截图
对照仍 **NOT RUN**；Wayland 原生/物理输入与 Windows/macOS/Android/iOS/Web 运行时仍 **NOT VERIFIED**。

## 24. 第二十二轮（同日）：状态栏可见性纳入工作空间快照

- **工作空间（WSSAVE / WORKSPACE）捕获并恢复状态栏项可见性**：
  - `chrome/statusbar-items.ts` 新增 `applyStatusBarItems(next)`：一次性发布整份快照，
    避免工作空间应用时状态栏出现半应用中间态。
  - `chrome/workspaces.ts`：`WorkspacePreset` 新增 `statusBarItems` 字段；内置
    “Drafting & Annotation” 使用 `DEFAULT_STATUS_BAR_ITEMS`（全部可见）；`saveWorkspace` 新增
    可选第 4 参数 `statusBarItems = DEFAULT_STATUS_BAR_ITEMS`（保持既有调用兼容），并深拷贝冻结。
  - `components/WorkspaceSurfaces.tsx` 保存当前工作空间时传入 `statusBarItemsSnapshot()`；
    `App.tsx` 的工作空间应用 effect 在 `setChromeVisibility`/`applyPaletteWidthPreset` 之后调用
    `applyStatusBarItems(preset.statusBarItems)`，与应用其它 chrome 状态同一事件回合完成。
  - 状态栏可见性仍为会话内 chrome 状态（不落盘、不改 CAD 开关）。
  - 无新增 i18n key（保持 **4838**）；`statusbar-customize.test.ts` 新增第 4 项覆盖预设捕获/
    恢复/内置重置与组件/App 接线。
  - 端到端宿主检查 `statusbar-workspace-execution.json`：右键状态栏隐藏“栅格”→ `WSSAVE`
    保存预设 `Compact` → 再隐藏“坐标”→ `WORKSPACE` 应用 `Compact`：坐标恢复、栅格保持隐藏；
    再应用内置“草图与注释”：栅格恢复、坐标保持可见，面板关闭、`error=null`。

### 第二十二轮验证（已运行）

| 命令 / 工具 | 结果 |
|---|---|
| `(cd apps/desktop-ui && npx tsc --noEmit && npm test)` | exit 0；**2739 passed / 0 failed** |
| `npm run build` / `cargo build --locked -p app-linux --bin yacr --features tauri/custom-protocol` | exit 0 |
| `node scripts/autocad-ui-probe.cjs --theme dark` / `--theme light` | 均 **19/19 checks passed** |
| `node scripts/autocad-ui-os-probe.cjs --theme dark` / `--theme light` | 均 **9/9 checks passed**；`xvfb_left=0`/`ydotool_left=0` |
| 状态栏-工作空间往返端到端检查（`statusbar-workspace-execution.json`） | 保存/应用/内置重置均符合预期、`error=null` |
| `check-i18n.py`（**4838 keys**）/ `check-file-size.py`（**5660 files**）/ naming / architecture / command-docs / tauri-capabilities / fixture-manifest / capture-full / test-autocad-ui-baseline / `git diff --check` | 全部通过 |

边界：工作空间预设仍仅存在于本次会话内存（不写文件）；端到端为合成 DOM 事件经真实
WebView（非真实鼠标/键盘）；许可 AutoCAD 参考截图对照仍 **NOT RUN**；Wayland 原生/物理输入
与 Windows/macOS/Android/iOS/Web 运行时仍 **NOT VERIFIED**。

## 25. 第二十三轮（同日）：状态栏自定义扩展至实用工具项

- **状态栏右键菜单补齐实用工具可见性**：
  - `chrome/statusbar-items.ts` 的可切换项由 7 项扩展到 **13 项**：新增
    `commandLine`（命令行）、`dynamicPrompt`（动态提示）、`cleanScreen`（全屏显示）、
    `properties`（属性）、`fileInfo`（文件信息）、`diagnostics`（诊断）；默认全部可见，
    复用既有文案键 `status.command_line` / `status.toggle.dynamic_prompt` /
    `status.clean_screen` / `properties.panel` / `fileinfo.title` / `diagnostics.title`。
  - `statusBarCustomizeMenu` 新增 `statusbar.utilities` 分组（位于绘图辅助之后、重置之前），
    item id 稳定为 `statusbar.command_line` 等；`availability` 中属性/文件信息/诊断仍由
    `palettesOffered(shell)` 决定，缺失载体的项保持可见但禁用。
  - `components/StatusBar.tsx` 为 6 个实用工具 Toggle 增加 `statusItems.*` 门禁（保留既有
    tray 与 `palettesOffered(shell)` 门禁及所有既有测试可断言的源码形态）；隐藏只影响状态栏
    chip 可见性，命令/快捷键/面板入口不变。
  - 工作空间预设自动包含这 6 项（`WorkspacePreset.statusBarItems` 整份快照），无需额外结构改动；
    测试断言从 7 项更新为 13 项。
  - 无新增 i18n key（保持 **4838**）；`statusbar-customize.test.ts` 更新菜单分组顺序与
     utility 门禁断言。
  - 实机截图：`statusbar-menu-{dark,light}.png`（更新为 13 项勾选 + 禁用的“全部显示”，
    四组由分隔线区分）。端到端 `statusbar-utilities-execution.json`：菜单 14 行（13 checkbox
    + 全部显示），点击“命令行”→ chip 消失；再次打开菜单该行 `aria-checked=false`、
    “全部显示”启用；点击“全部显示”→ chip 恢复，菜单关闭，`error=null`。

### 第二十三轮验证（已运行）

| 命令 / 工具 | 结果 |
|---|---|
| `(cd apps/desktop-ui && npx tsc --noEmit && npm test)` | exit 0；**2739 passed / 0 failed** |
| `npm run build` / `cargo build --locked -p app-linux --bin yacr --features tauri/custom-protocol` | exit 0 |
| `node scripts/autocad-ui-probe.cjs --theme dark` / `--theme light` | 均 **19/19 checks passed** |
| `node scripts/autocad-ui-os-probe.cjs --theme dark` / `--theme light` | 均 **9/9 checks passed**；`xvfb_left=0`/`ydotool_left=0` |
| 状态栏实用工具端到端检查（`statusbar-utilities-execution.json`） | 隐藏命令行 chip 消失、check 状态与 Show all 正确、恢复后回归、`error=null` |
| `check-i18n.py`（**4838 keys**）/ `check-file-size.py`（**5660 files**）/ naming / architecture / command-docs / tauri-capabilities / fixture-manifest / capture-full / test-autocad-ui-baseline / `git diff --check` | 全部通过 |

边界：状态栏可见性仍为会话内 chrome 状态（不落盘、不改变任何 CAD 开关/面板状态）；截图与
端到端为合成 DOM 事件经真实 WebView（非真实鼠标）；许可 AutoCAD 参考截图对照仍 **NOT RUN**；
Wayland 原生/物理输入与 Windows/macOS/Android/iOS/Web 运行时仍 **NOT VERIFIED**。

## 26. 第二十四轮（同日）：图层管理器通配符名称筛选

- **AutoCAD 风格图层名通配符过滤**：
  - `layers/layers-model.ts` 新增 `layerNamePattern(needle)`：名称筛选含 `*`（任意长度）或
    `?`（单个字符）时按整名模式匹配（大小写不敏感）；其余正则元字符按字面量转义，保证
    `A+B`、`layer[1]` 等名称可搜索；不含通配符时保持既有大小写不敏感子串匹配（空查询返回
    原数组、不触发重渲染）。`layers.ts` 重新导出该 helper。
  - `components/LayersPaletteTools.tsx` 搜索输入框增加 `title` 提示（`layers.search_hint`），
    中英各 +1 key（共 **4839**）：英文“Filter layer names; supports wildcards (* any
    characters, ? one character)”，中文“按图层名筛选；支持通配符（* 任意字符，? 单个字符）”。
  - 新增 `layer-search-wildcard.test.ts`（3 项）：纯子串保持、通配符整名匹配/元字符转义/
    空输入语义、搜索框 hint 与双语文案。
  - 实机截图：`layer-wildcard-{dark,light}.png`（example01.dxf 打开 `LAYER` 图层面板，
    搜索框输入 `h*`，8 个图层过滤为 `hatch`/`hatch_border` 两行）。端到端
    `layer-wildcard-execution.json`：`query="h*"`、`matched=["hatch","hatch_border"]`、
    `allLayers` 8 条、`emptyMessage=null`、`error=null`。

### 第二十四轮验证（已运行）

| 命令 / 工具 | 结果 |
|---|---|
| `(cd apps/desktop-ui && npx tsc --noEmit && npm test)` | exit 0；**2742 passed / 0 failed** |
| `npm run build` / `cargo build --locked -p app-linux --bin yacr --features tauri/custom-protocol` | exit 0 |
| `node scripts/autocad-ui-probe.cjs --theme dark` / `--theme light` | 均 **19/19 checks passed** |
| `node scripts/autocad-ui-os-probe.cjs --theme dark` / `--theme light` | 均 **9/9 checks passed**；`xvfb_left=0`/`ydotool_left=0` |
| 图层通配符端到端检查（`layer-wildcard-execution.json`） | 8 图层过滤为 2 行、hint 正确、`error=null` |
| `check-i18n.py`（**4839 keys**）/ `check-file-size.py`（**5660 files**）/ naming / architecture / command-docs / tauri-capabilities / fixture-manifest / capture-full / test-autocad-ui-baseline / `git diff --check` | 全部通过 |

边界：过滤仍是本地视图（不改图层表、不发 IPC）；截图与端到端为合成 DOM 事件经真实
WebView（非真实鼠标/键盘）；许可 AutoCAD 参考截图对照仍 **NOT RUN**；Wayland 原生/物理输入
与 Windows/macOS/Android/iOS/Web 运行时仍 **NOT VERIFIED**。

## 27. 第二十五轮（同日）：功能区页签右键菜单

- **AutoCAD 风格 Ribbon 页签右键菜单**：
  - 新增纯数据 `ribbon/ribbon-tab-menu.ts`：`ribbonTabMenu(collapsed, canClose)` 生成
    “折叠功能区/展开功能区”（随当前显示状态切换文案）与“关闭功能区”两项；关闭项命令为真实
    `RIBBONCLOSE`，由 `canClose` 决定启用，未准入时保持可见但禁用；`RIBBON_TAB_MENU_IDS`
    固定稳定 id。
  - 新增 `components/RibbonTabContextMenu.tsx`（`useRibbonTabContextMenu`）：只在 React 状态
    持有菜单锚点，复用共享 `ContextMenu`；折叠/展开项更新唯一所有者
    `shell.setRibbonCollapsed(value => !value)`，关闭项把 `item.command` 交给共享
    `shell.runCommand` 漏斗。
  - `components/Ribbon.tsx` 给展开态每个 `.ribbon-tab` 接 `onContextMenu`；
    `components/RibbonMenuBar.tsx` 在折叠态（`showExpand` 为真）给每个菜单栏触发器接同一
    `onContextMenu`，因此折叠态右键可再次展开；概念域用其作为真实菜单栏时（`showExpand=false`）
    不启用该菜单。
  - 中英各 +1 key（`ribbon.close`，共 **4840**）；新增 `ribbon-tab-context-menu.test.ts`
    （2 项）覆盖菜单模型、折叠/展开文案、RBAC 可用性与 band/menubar 接线。
  - 实机截图：`ribbon-tab-menu-{dark,light}.png`（example01.dxf 右键“常用”页签显示
    “折叠功能区/关闭功能区”）。端到端 `ribbon-tab-menu-execution.json`：右键折叠 → 折叠态
    `ribbon__menubar` 出现；右键菜单栏项 → 菜单含“展开功能区/关闭功能区” → 点击展开回到
    9 个页签；再次右键关闭 → `RIBBON` 区域消失；键入 `RIBBON` → 恢复 9 个页签，`error=null`。

### 第二十五轮验证（已运行）

| 命令 / 工具 | 结果 |
|---|---|
| `(cd apps/desktop-ui && npx tsc --noEmit && npm test)` | exit 0；**2744 passed / 0 failed** |
| `npm run build` / `cargo build --locked -p app-linux --bin yacr --features tauri/custom-protocol` | exit 0 |
| `node scripts/autocad-ui-probe.cjs --theme dark` / `--theme light` | 均 **19/19 checks passed** |
| `node scripts/autocad-ui-os-probe.cjs --theme dark` / `--theme light` | 均 **9/9 checks passed**；`xvfb_left=0`/`ydotool_left=0` |
| 功能区页签右键端到端检查（`ribbon-tab-menu-execution.json`） | 折叠/展开/关闭/命令恢复全部正确、`error=null` |
| `check-i18n.py`（**4840 keys**）/ `check-file-size.py`（**5661 files**）/ naming / architecture / command-docs / tauri-capabilities / fixture-manifest / capture-full / test-autocad-ui-baseline / `git diff --check` | 全部通过 |

边界：菜单只操作既有 ribbon 显示状态/真实 `RIBBONCLOSE` 命令；`RIBBONCLOSE` 隐藏后无菜单
入口，恢复依赖命令/界面入口（与既有 chrome 契约一致）；截图与端到端为合成 DOM 事件经真实
WebView（非真实鼠标）；许可 AutoCAD 参考截图对照仍 **NOT RUN**；Wayland 原生/物理输入与
Windows/macOS/Android/iOS/Web 运行时仍 **NOT VERIFIED**。

## 28. 第二十六轮（同日）：标题栏工作空间下拉框

- **AutoCAD 顶部 Workspace 下拉（QAT 右侧）**：
  - `components/TitleBar.tsx` 在 QAT 与品牌文字之间新增紧凑工作空间下拉按钮
    `.titlebar__workspace`：显示当前工作空间名（`useWorkspaceSnapshot` +
    `workspacePreset/workspaceName`，内置显示“草图与注释”，用户预设显示其名称），右侧带
    `chevronDown`；`aria-haspopup="dialog"`、`aria-expanded` 读 chrome surfaces
    `workspaceSelector`、`title`/`aria-label` 为“工作空间: <name>”；点击走既有
    `shell.runCommand('WORKSPACE')` 打开共享 `WorkspaceSelector` 面板。
  - viewer 与移动端不渲染该下拉（`viewer || shell.mobile ? null : ...`）；30px 标题行高度
    与既有 QAT/InfoCenter/主题/语言控件不变；复用 `status.workspace` / workspace 文案键，
    无新增 i18n key（保持 **4840**）。
  - `style.css` 新增 `.titlebar__workspace`（22px 高、最大宽 180px、`--field` 表面、hover/
    expanded 高亮、按钮 focus ring）与 `.titlebar__workspace-label` 单行省略样式。
  - 新增 `titlebar-workspace.test.ts`（2 项）覆盖当前名来源/共享 WORKSPACE 命令/无障碍属性/
    viewer+mobile 隐藏/无硬编码 CJK 与 22px 几何。
  - 实机截图：`titlebar-workspace-{dark,light}.png`（顶部显示“草图与注释”下拉，点击后左上角
    打开“工作空间”面板）。端到端 `titlebar-workspace-execution.json`：初始 label=草图与注释 →
    点击 → 面板打开 → 保存当前工作空间 `Top Combo` → 顶部 label 实时变为 `Top Combo` →
    关闭对话框仍为 `Top Combo` → 再点下拉应用内置“草图与注释” → label 回到 `草图与注释`、
    面板关闭，`error=null`。

### 第二十六轮验证（已运行）

| 命令 / 工具 | 结果 |
|---|---|
| `(cd apps/desktop-ui && npx tsc --noEmit && npm test)` | exit 0；**2746 passed / 0 failed** |
| `npm run build` / `cargo build --locked -p app-linux --bin yacr --features tauri/custom-protocol` | exit 0 |
| `node scripts/autocad-ui-probe.cjs --theme dark` / `--theme light` | 均 **19/19 checks passed** |
| `node scripts/autocad-ui-os-probe.cjs --theme dark` / `--theme light` | 均 **9/9 checks passed**（dark 首次 5/9 计时抖动，单独重跑 9/9；light 9/9）；`xvfb_left=0`/`ydotool_left=0` |
| 标题栏工作空间端到端检查（`titlebar-workspace-execution.json`） | label 随保存/应用实时更新、面板开关正确、`error=null` |
| `check-i18n.py`（**4840 keys**）/ `check-file-size.py`（**5664 files**）/ naming / architecture / command-docs / tauri-capabilities / fixture-manifest / capture-full / test-autocad-ui-baseline / `git diff --check` | 全部通过 |

边界：工作空间预设仍为会话内存态；截图与端到端为合成 DOM 点击经真实 WebView（非真实鼠标/
键盘）；许可 AutoCAD 参考截图对照仍 **NOT RUN**；Wayland 原生/物理输入与
Windows/macOS/Android/iOS/Web 运行时仍 **NOT VERIFIED**。

## 29. 第二十七轮（同日）：上下文 3D Solid（三维实体）页签

- **AutoCAD 风格三维实体上下文页签**：
  - 新增 `ribbon/contextual-solid.ts`：`solidSelectionType(selection)` 只在非空、单一未混合
    `type` 行为 `AcDb3dSolid`（大小写不敏感、trim）时命中；`CONTEXTUAL_SOLID_TAB` 为冻结的
    `contextual: true` 尾随页签（不在 `RIBBON_TABS` 中），含两个面板：
    - **实体**（`ribbon.panel.solid`）：`UNION`（大按钮，并集）、`SUBTRACT`、`INTERSECT`、
      `CHAMFEREDGE`、`FILLETEDGE`、`SHELLBOX`（标签复用 `draw.kind.shell`），均带既有 hint 键；
    - **修改**（`ribbon.panel.modify`）：`PROPERTIES`（大按钮，共享属性面板 action）、`COPY`、
      `MOVE`、`ROTATE`、`SCALE`、`MIRROR`、`ERASE`。
  - 全部条目均为真实宿主命令或共享 shell action，无 `pendingKey`/假按钮；`Ribbon.tsx` 在
    text → hatch → block → dimension → table 级联之后追加 solid 尾随槽，沿用同一自动切换与
    退出回退逻辑。
  - 中英各 +2 keys（`ribbon.contextual.solid`、`ribbon.panel.solid`，共 **4842**）；新增
    `contextual-solid.test.ts`（3 项）覆盖检测、冻结页签/真实命令/hint 键、级联接线；同步
    更新 block/hatch/dimension/table 级联断言。
  - 实机截图：`solid-contextual-{dark,light}.png`（`fixtures/dxf/synthetic-acis-cube.dxf`
    经 `SELECTALL` 选中 1 个 `AcDb3dSolid`，页签条尾部出现“三维实体”上下文页签并显示
    “实体/修改”面板）。端到端 `solid-contextual-execution.json`：`selectionCount=1`、
    `typeRow.value="AcDb3dSolid"`、`contextualTab="三维实体"`、`panels=["实体","修改"]`、
    `error=null`。

### 第二十七轮验证（已运行）

| 命令 / 工具 | 结果 |
|---|---|
| `(cd apps/desktop-ui && npx tsc --noEmit && npm test)` | exit 0；**2749 passed / 0 failed** |
| `npm run build` / `cargo build --locked -p app-linux --bin yacr --features tauri/custom-protocol` | exit 0 |
| `node scripts/autocad-ui-probe.cjs --theme dark` / `--theme light` | 均 **19/19 checks passed** |
| `node scripts/autocad-ui-os-probe.cjs --theme dark` / `--theme light` | 均 **9/9 checks passed**；`xvfb_left=0`/`ydotool_left=0` |
| 3D Solid 上下文页签端到端检查（`solid-contextual-execution.json`） | 1 个 `AcDb3dSolid`、上下文页签/面板正确、`error=null` |
| `check-i18n.py`（**4842 keys**）/ `check-file-size.py`（**5665 files**）/ naming / architecture / command-docs / tauri-capabilities / fixture-manifest / capture-full / test-autocad-ui-baseline / `git diff --check` | 全部通过 |

边界：页签只呈现真实命令，`UNION`/`SUBTRACT`/`INTERSECT` 等仍需宿主内核/选择约束，是否拒绝
由宿主决定；截图与端到端为合成 DOM 事件经真实 WebView（非真实鼠标/键盘）；许可 AutoCAD 参考
截图对照仍 **NOT RUN**；Wayland 原生/物理输入与 Windows/macOS/Android/iOS/Web 运行时仍
**NOT VERIFIED**。

## 30. 第二十八轮（同日）：ViewCube 右键菜单

- **AutoCAD 风格 ViewCube 上下文菜单**：
  - 新增纯数据 `cad/viewcube-menu.ts`：`viewCubeMenu(canHome, canSwitch, canProjection)` 生成
    两项分组：
    - 视图：`viewcube.home`（主页（等轴测），`enabled` 来自 `standardViewAvailable(isometric)`）；
    - 模式：`ribbon.command.view_switch2d3d`（`SWITCH2D3D`）与 `view.projection`
      （`PROJECTION`），`enabled` 来自共享 `shell.canCommand`。
  - 新增 `components/ViewCubeContextMenu.tsx`（`useViewCubeContextMenu`）：菜单经
    `createPortal(..., document.body)` 渲染共享 `ContextMenu`（避免被 `.viewcube` 的
    `pointer-events: none`/层叠上下文影响）；Home 项调用既有 `shell.runStandardView('isometric')`，
    其余项经 `item.command` 走共享 `shell.runCommand` 漏斗。
  - `components/ViewCube.tsx` 在可用/降级两种 `viewcube` 容器及 `CubeStage` 上接
    `onContextMenu`，并渲染菜单；既有 canvas 绘制/拖拽/Home/键盘方向按钮不变。
  - 复用既有 3 个文案键，无新增 i18n key（保持 **4842**）；新增
    `viewcube-context-menu.test.ts`（2 项）覆盖模型/可用性/portalled 共享菜单接线与双语键。
  - 实机截图：`viewcube-menu-{dark,light}.png`（example01.dxf 右键 ViewCube 显示
    “主页（等轴测）/二维 / 三维/投影”菜单）。端到端 `viewcube-menu-execution.json`：
    初始 `2d/orthographic` → 点击“二维 / 三维” → `3d/perspective` → 点击“投影”（host 语义：
    SwitchProjection 切换 ortho 2D / perspective 3D）→ `2d/orthographic` → 点击“主页” →
    `3d/perspective`，三步 `error=null`。

### 第二十八轮验证（已运行）

| 命令 / 工具 | 结果 |
|---|---|
| `(cd apps/desktop-ui && npx tsc --noEmit && npm test)` | exit 0；**2751 passed / 0 failed** |
| `npm run build` / `cargo build --locked -p app-linux --bin yacr --features tauri/custom-protocol` | exit 0 |
| `node scripts/autocad-ui-probe.cjs --theme dark` / `--theme light` | 均 **19/19 checks passed** |
| `node scripts/autocad-ui-os-probe.cjs --theme dark` / `--theme light` | 均 **9/9 checks passed**；`xvfb_left=0`/`ydotool_left=0` |
| ViewCube 右键端到端检查（`viewcube-menu-execution.json`） | 2D/3D、Projection、Home 均经宿主生效、`error=null` |
| `check-i18n.py`（**4842 keys**）/ `check-file-size.py`（**5667 files**）/ naming / architecture / command-docs / tauri-capabilities / fixture-manifest / capture-full / test-autocad-ui-baseline / `git diff --check` | 全部通过 |

边界：菜单只派发既有标准视图/宿主命令，具体显示语义仍由宿主决定（例如 Projection 的 2D/3D
投影切换）；截图与端到端为合成 DOM 事件经真实 WebView（非真实鼠标）；许可 AutoCAD 参考截图
对照仍 **NOT RUN**；Wayland 原生/物理输入与 Windows/macOS/Android/iOS/Web 运行时仍 **NOT VERIFIED**。

## 31. 第二十九轮（同日）：布局/图纸页签菜单补全出图与导出

- **布局页签与图纸页签右键菜单新增输出项**：
  - `layout/layout-menu.ts` 新增 `plot` / `export` 两个稳定 id（`layout.plot` / `layout.export`）与
    `LayoutOutputAdmission` 参数（默认 `plot/export` 均 true 保持旧调用兼容）；菜单新增
    `layout.output` 分组（出图 → `PLOT`、导出… → `EXPORT`），位于管理组与新建组之间。
  - `components/LayoutTabs.tsx` 调 `layoutTabMenu(menu.tab, canCreate, { plot:
    shell.canCommand('PLOT'), export: shell.canCommand('EXPORT') })`；`runMenu` 新增
    `plot`/`export` 分支经共享 `shell.runCommand('PLOT'/'EXPORT')` 派发。
  - `cad/doc-tab-menu.ts` 新增 `plot` / `export` 稳定 id 与 `doc.output` 分组（位于文件组与关闭组
    之间），命令为 `PLOT` / `EXPORT`，按 `docTabMenu(can)` 的共享准入禁用。
  - 复用既有文案键 `file.plot`（出图/Plot）与 `file.export`（导出…/Export…），无新增 i18n key
    （保持 **4842**）。
  - `layout-context-menu.test.ts` / `doc-tab-menu.test.ts` 更新分组/顺序/命令/准入断言。
  - 实机截图更新：`layout-context-menu-{dark,light}.png`（激活/重命名/删除/出图/导出/新建布局）、
    `doc-tab-menu-{dark,light}.png`（新建/打开图纸/保存/出图/导出/关闭图纸）；端到端
    `tab-output-menus-execution.json` 记录两菜单六项全部启用、`error=null`。

### 第二十九轮验证（已运行）

| 命令 / 工具 | 结果 |
|---|---|
| `(cd apps/desktop-ui && npx tsc --noEmit && npm test)` | exit 0；**2751 passed / 0 failed** |
| `npm run build` / `cargo build --locked -p app-linux --bin yacr --features tauri/custom-protocol` | exit 0 |
| `node scripts/autocad-ui-probe.cjs --theme dark` / `--theme light` | 均 **19/19 checks passed** |
| `node scripts/autocad-ui-os-probe.cjs --theme dark` / `--theme light` | 均 **9/9 checks passed**；`xvfb_left=0`/`ydotool_left=0` |
| 布局/图纸页签输出菜单检查（`tab-output-menus-execution.json`） | 两菜单均含出图/导出且启用、`error=null` |
| `check-i18n.py`（**4842 keys**）/ `check-file-size.py`（**5670 files**）/ naming / architecture / command-docs / tauri-capabilities / fixture-manifest / capture-full / test-autocad-ui-baseline / `git diff --check` | 全部通过 |

边界：出图/导出仅派发既有真实宿主命令（`PLOT`/`EXPORT`），保存/出图文件对话框与写盘语义不变；
截图与端到端为合成 DOM 事件经真实 WebView（非真实鼠标）；许可 AutoCAD 参考截图对照仍
**NOT RUN**；Wayland 原生/物理输入与 Windows/macOS/Android/iOS/Web 运行时仍 **NOT VERIFIED**。

## 32. 第三十轮（同日）：状态栏右键菜单补全设置入口

- **状态栏右键菜单新增草图设置/选项入口**：
  - `chrome/statusbar-items.ts` 新增 `STATUS_BAR_ACTION_IDS`
    （`statusbar.drafting_settings` / `statusbar.options`）与 `StatusBarActionId`；
    `statusBarCustomizeMenu` 新增可选第 3 参数 `actions`（默认均启用），在 utilities 组与
    “全部显示”之间新增 `statusbar.actions` 分组：
    - **草图设置…** → 真实 `DSETTINGS` chrome-local selector（打开 Options 对话框）；
    - **选项…** → 真实 `OPTIONS` chrome-local selector（同一 Options 对话框入口）。
    可切换项仍全部为 checkbox，动作项无 `checked`；禁用时保持可见。
  - `components/StatusBarContextMenu.tsx` 在 `onRun` 中优先处理
    `item.command !== null`，经共享 `shell.runCommand(item.command)` 派发；其余保持
    reset / status-item 切换路径。
  - 中英各 +2 keys（`status.customize.drafting_settings`、`status.customize.options`，共
    **4844**）；`statusbar-customize.test.ts` 更新分组顺序（5 组）、item id 列表、动作项
    command/enabled/disabled 断言、双语文案与 hook 派发断言。
  - 实机截图更新：`statusbar-menu-{dark,light}.png`（13 个勾选项 + 草图设置… + 选项… + 禁用
    的全部显示，五组由分隔线区分）。端到端 `statusbar-actions-execution.json`：右键状态栏 →
    点击“草图设置…”→ Options 对话框打开（6 个页签：显示/草图与选择/打印与发布/单位与文件/
    用户偏好/插件）→ Escape 关闭 → 再右键点击“选项…”→ Options 再次打开，`error=null`。

### 第三十轮验证（已运行）

| 命令 / 工具 | 结果 |
|---|---|
| `(cd apps/desktop-ui && npx tsc --noEmit && npm test)` | exit 0；**2751 passed / 0 failed** |
| `npm run build` / `cargo build --locked -p app-linux --bin yacr --features tauri/custom-protocol` | exit 0 |
| `node scripts/autocad-ui-probe.cjs --theme dark` / `--theme light` | 均 **19/19 checks passed** |
| `node scripts/autocad-ui-os-probe.cjs --theme dark` / `--theme light` | 均 **9/9 checks passed**；`xvfb_left=0`/`ydotool_left=0` |
| 状态栏设置入口端到端检查（`statusbar-actions-execution.json`） | 草图设置/选项均打开 Options、Escape 可关闭、`error=null` |
| `check-i18n.py`（**4844 keys**）/ `check-file-size.py`（**5670 files**）/ naming / architecture / command-docs / tauri-capabilities / fixture-manifest / capture-full / test-autocad-ui-baseline / `git diff --check` | 全部通过 |

边界：两个入口只派发既有 chrome-local `DSETTINGS`/`OPTIONS` selector（打开现有 Options
对话框，Tab 内容由 Options 自身决定）；截图与端到端为合成 DOM 事件经真实 WebView（非真实
鼠标）；许可 AutoCAD 参考截图对照仍 **NOT RUN**；Wayland 原生/物理输入与
Windows/macOS/Android/iOS/Web 运行时仍 **NOT VERIFIED**。

## 33. 第三十一轮（同日）：Named Views（命名视图）管理器

- **AutoCAD 风格命名视图对话框**：
  - 新增纯模型 `cad/named-views.ts`：`isNamedViewsDialogCommand` 仅匹配裸 `VIEW`
    （`VIEW SAVE/RESTORE/DELETE …` 仍走既有参数命令）、`namedViewNameErrorKey`（空名/
    控制字符/以 WINDOW 开头保留字）、`namedViewSaveCommand`（`NEWVIEW <name>`）、
    `namedViewRestoreCommand`（`VIEW RESTORE <name>`）、`namedViewDeleteCommand`
    （`VIEW DELETE <name>`）与 `namedViewSpaceKey`（model/paper/block）。
  - 新增 `components/NamedViewsDialog.tsx` + `named-views.css`：portalled 模态对话框，读取
    `cad_status.views[]`（`tables/views.json` 投影），显示名称/2D-3D/空间徽标；顶部保存表单
    （Enter 提交 `NEWVIEW <name>`，本地空名/控制字符/WINDOW 前缀校验，宿主拒绝原样显示）；
    每行“恢复”（`VIEW RESTORE` 成功后关闭对话框）与两步“删除”（`VIEW DELETE`）；
    Escape/遮罩关闭；空状态显式“尚无命名视图”。
  - 接入既有 chrome surface store：`chrome/surfaces.ts` 新增 `namedViews` +
    `openNamedViews`/`closeNamedViews`；`commands/local-selectors.ts` 新增 `namedViews`
    selector 结果与 host 回调，`App.tsx` 接线 `openNamedViews`，`ChromeSurfaces.tsx` 渲染
    对话框；`VIEW` 无文档也由 chrome 本地作答，不伪装成宿主成功。
  - 中英各 +17 keys（`named_views.*`，共 **4861**）；新增 `named-views.test.ts`（3 项）覆盖
    裸 VIEW selector/参数不拦截、命令构造与本地校验、对话框/ChromeSurfaces/App 接线与双语文案。
  - 实机截图：`named-views-{dark,light}.png`（example01.dxf 键入 `VIEW`，保存 `Front QA`
    后对话框显示 `FRONT QA` + 二维 + 模型空间徽标及恢复/删除按钮）。端到端
    `named-views-execution.json`：`VIEW` → 保存 `QA View` → 行显示 `QA VIEW` → 恢复 → 对话框
    关闭 → 重新打开 → 删除出现确认“删除视图“QA VIEW”？”→ 确认后列表为空并显示“尚无命名视图”
    → `cad_status.views=[]`，`error=null`。

### 第三十一轮验证（已运行）

| 命令 / 工具 | 结果 |
|---|---|
| `(cd apps/desktop-ui && npx tsc --noEmit && npm test)` | exit 0；**2754 passed / 0 failed** |
| `npm run build` / `cargo build --locked -p app-linux --bin yacr --features tauri/custom-protocol` | exit 0 |
| `node scripts/autocad-ui-probe.cjs --theme dark` / `--theme light` | 均 **19/19 checks passed** |
| `node scripts/autocad-ui-os-probe.cjs --theme dark` / `--theme light` | 均 **9/9 checks passed**；`xvfb_left=0`/`ydotool_left=0` |
| 命名视图端到端检查（`named-views-execution.json`） | 保存/恢复/两步删除/空状态均正确、`error=null` |
| `check-i18n.py`（**4861 keys**）/ `check-file-size.py`（**5670 files**）/ naming / architecture / command-docs / tauri-capabilities / fixture-manifest / capture-full / test-autocad-ui-baseline / `git diff --check` | 全部通过 |

边界：对话框只派发既有 `NEWVIEW`/`VIEW RESTORE`/`VIEW DELETE` 命令，重名、32 上限与恢复拒绝
由宿主决定；截图与端到端为合成 DOM 事件经真实 WebView（非真实鼠标/键盘）；许可 AutoCAD 参考
截图对照仍 **NOT RUN**；Wayland 原生/物理输入与 Windows/macOS/Android/iOS/Web 运行时仍
**NOT VERIFIED**。

## 34. 第三十二轮（2026-12-18）：Quick Select 共享表面与 CAD 右键菜单入口

- **Quick Select 提升为共享 Chrome 表面**：
  - `properties/quick-select.ts` 新增 `isQuickSelectDialogCommand`（仅匹配裸 `QSELECT`；
    `QSELECT TYPE = INSERT` 等结构化行仍走参数命令）。
  - `chrome/surfaces.ts` 新增 `quickSelect` 状态与 `openQuickSelect`/`closeQuickSelect`；
    `components/PropertiesPalette.tsx` 头部按钮改为直接调用 `openQuickSelect`（移除局部
    `quickSelectOpen` 状态与内嵌对话框），`components/ChromeSurfaces.tsx` 统一挂载
    `QuickSelectDialog`，`commands/local-selectors.ts`（`quickSelect` 结果 + host 回调）与
    `App.tsx` 接线裸 `QSELECT`。
  - `commands/context-menu.ts` 的 selection 分组在“选择类似对象”后新增
    `selection.quickselect`（`menu.selection.quickselect`，命令 `QSELECT`，始终可见且启用），
    右键选择菜单可直接打开快速选择对话框。
  - 中英各 +1 key（`menu.selection.quickselect`，共 **4862**）；更新 `quick-select.test.ts`
    （共享表面与裸 QSELECT selector 断言）、`context-menu.test.ts`（选择分组/命令/17 项计数）、
    `named-views.test.ts`（App 接线断言）。
  - 实机截图：`quick-select-menu-{dark,light}.png`（example01.dxf 在绘图区右键，selection
    分组显示“快速选择…”；暗/浅主题均正确）。端到端 `quick-select-menu-execution.json`：
    右键画布 → 点击“快速选择…” → 对话框打开（标题“快速选择”）→ Escape 关闭 → 通过
    `PROPERTIES` 打开属性面板并点击头部按钮 → 同一对话框再次打开，`error=null`。

### 第三十二轮验证（已运行）

| 命令 / 工具 | 结果 |
|---|---|
| `(cd apps/desktop-ui && npx tsc --noEmit && npm test)` | exit 0；**2755 passed / 0 failed** |
| `npm run build` / `cargo build --locked -p app-linux --bin yacr --features tauri/custom-protocol` | exit 0 |
| `node scripts/autocad-ui-probe.cjs --theme dark` / `--theme light` | 均 **19/19 checks passed** |
| `node scripts/autocad-ui-os-probe.cjs --theme dark` / `--theme light` | 均 **9/9 checks passed**；`xvfb_left=0`/`ydotool_left=0` |
| 快速选择右键端到端检查（`quick-select-menu-execution.json`） | 菜单点击/对话框打开/Escape 关闭/属性面板入口均正确、`error=null` |
| `check-i18n.py`（**4862 keys**）/ `check-file-size.py`（**5673 files**）/ naming / architecture / command-docs / tauri-capabilities / fixture-manifest / capture-full / test-autocad-ui-baseline / `git diff --check` | 全部通过 |

边界：Quick Select 仍只派发宿主结构化 `QSELECT` 语法（无独立对象类型字段）；截图与端到端为
合成 DOM 事件经真实 WebView（非真实鼠标/键盘）；许可 AutoCAD 参考截图对照仍 **NOT RUN**；
Wayland 原生/物理输入与 Windows/macOS/Android/iOS/Web 运行时仍 **NOT VERIFIED**。

## 35. 第三十三轮（2026-12-18）：DSETTINGS 深链到 Options 草图与选择页

- **DSETTINGS 打开 Options 对应页签**：
  - `commands/local-selectors.ts` 的 `options` 结果携带可选 `tab`：`OPTIONS` →
    `{ kind:'options', tab:null }`，`DSETTINGS` → `{ kind:'options', tab:'drafting' }`；
    `LocalSelectorHost.requestOptions` 签名改为 `(tab: string | null) => void`，switch 传
    `requestOptions(result.tab)`。
  - `App.tsx` 接线为 `requestOptions: tab => openOptionsDialog(requestOpenPopup, tab)`；
    既有 `openOptionsDialog`/`requestOptionsTab`/`OptionsDialog.takeOptionsTab()` 深链机制
    原样复用（未知页签仍回退首 tab）。
  - 同步更新 `extended-wave10.test.ts` 与 `options-fields.test.ts` 的 selector/App 断言；
    新增 `options-drafting-link.test.ts`（2 项）：DSETTINGS 携带 drafting tab、OPTIONS 无 tab，
    selector→App→opener→dialog 的单一路径接线。
  - 无新增 i18n key（保持 **4862**）。
  - 实机截图：`options-dsettings-{dark,light}.png`（DSETTINGS 打开 Options 且左侧“草图与选择”
    页签选中）。端到端 `options-dsettings-execution.json`：`DSETTINGS` 打开 Options，活动页签
    `options-tab-drafting`（草图与选择）→ Escape 关闭 → `OPTIONS` 打开 Options，活动页签
    `options-tab-display`（显示）→ 再次 `DSETTINGS` 回到 `options-tab-drafting`，`error=null`。

### 第三十三轮验证（已运行）

| 命令 / 工具 | 结果 |
|---|---|
| `(cd apps/desktop-ui && npx tsc --noEmit && npm test)` | exit 0；**2757 passed / 0 failed** |
| `npm run build` / `cargo build --locked -p app-linux --bin yacr --features tauri/custom-protocol` | exit 0 |
| `node scripts/autocad-ui-probe.cjs --theme dark` / `--theme light` | 均 **19/19 checks passed** |
| `node scripts/autocad-ui-os-probe.cjs --theme dark` / `--theme light` | 均 **9/9 checks passed**；`xvfb_left=0`/`ydotool_left=0` |
| DSETTINGS 深链端到端检查（`options-dsettings-execution.json`） | DSETTINGS→drafting、OPTIONS→display、再次 DSETTINGS→drafting，`error=null` |
| `check-i18n.py`（**4862 keys**）/ `check-file-size.py`（**5673 files**）/ naming / architecture / command-docs / tauri-capabilities / fixture-manifest / capture-full / test-autocad-ui-baseline / `git diff --check` | 全部通过 |

边界：Options 内容仍是既有暂存设置对话框，DSETTINGS 仅选择既有 drafting 页签；截图与端到端为
合成 DOM 事件经真实 WebView（非真实鼠标/键盘）；许可 AutoCAD 参考截图对照仍 **NOT RUN**；
Wayland 原生/物理输入与 Windows/macOS/Android/iOS/Web 运行时仍 **NOT VERIFIED**。

## 36. 第三十四轮（2026-12-18）：图纸页签中键关闭

- **AutoCAD 图纸页签中键关闭**：
  - `components/DocTabs.tsx` 在打开的图纸页签上新增 `onMouseDown`（中键阻止自动滚动）与
    `onAuxClick`（仅 `button === 1` 时 `preventDefault`/`stopPropagation` 并经共享
    `shell.runCommand('CLOSE')` 关闭图纸）；左键/右键菜单/页签关闭按钮路径不变，Start 页签
    不挂该处理器。
  - 无新增 i18n key（保持 **4862**）；新增 `doc-tab-middle-click.test.ts`（1 项）校验处理器
    位置与关闭命令走共享漏斗，无硬编码 CJK。
  - 实机截图：`doc-tab-middle-close-{dark,light}.png`（中键关闭 example01.dxf 后回到 Start
    页面，图纸页签消失）。端到端 `doc-tab-middle-close-execution.json`：
    `beforeTitle=fixtures/dxf/qcad-examples/example01.dxf` → 中键 `auxclick` 后
    `afterLabel=null`、`documentTabGone=true`、`startActive=true`、`error=null`。

### 第三十四轮验证（已运行）

| 命令 / 工具 | 结果 |
|---|---|
| `(cd apps/desktop-ui && npx tsc --noEmit && npm test)` | exit 0；**2758 passed / 0 failed** |
| `npm run build` / `cargo build --locked -p app-linux --bin yacr --features tauri/custom-protocol` | exit 0 |
| `node scripts/autocad-ui-probe.cjs --theme dark` / `--theme light` | 均 **19/19 checks passed** |
| `node scripts/autocad-ui-os-probe.cjs --theme dark` / `--theme light` | 均 **9/9 checks passed**；`xvfb_left=0`/`ydotool_left=0` |
| 图纸页签中键关闭端到端检查（`doc-tab-middle-close-execution.json`） | 中键关闭后回到 Start、`afterLabel=null`、`error=null` |
| `check-i18n.py`（**4862 keys**）/ `check-file-size.py`（**5674 files**）/ naming / architecture / command-docs / tauri-capabilities / fixture-manifest / capture-full / test-autocad-ui-baseline / `git diff --check` | 全部通过 |

边界：CLOSE 语义与图纸页签关闭按钮完全一致（宿主决定确认/保存门禁）；截图与端到端为合成
DOM 事件经真实 WebView（非真实鼠标）；许可 AutoCAD 参考截图对照仍 **NOT RUN**；Wayland 原生/
物理输入与 Windows/macOS/Android/iOS/Web 运行时仍 **NOT VERIFIED**。

## 37. 第三十五轮（2026-12-18）：图层管理器“选择该图层上的全部对象”

- **图层行右键菜单新增按层选择**：
  - `layers/layer-menu.ts` 新增 `layerSelectCommand(rawName)`：生成结构化宿主选区查询
    `QSELECT LAYER = <token>`；含空格的名称用双引号包裹，空名/控制字符/内嵌双引号返回 `null`
    （菜单项禁用），宿主仍是候选集权威。新增稳定 id `layer.select_all` 与
    `layer.select` 分组（位于管理组与状态组之间）。
  - `components/LayersPalette.tsx` 的 `runLayerMenu` 新增 `selectAll` 分支：调用
    `layerSelectCommand(layer.name)` 并经共享 `shell.submitCommand` 提交。
  - 中英各 +1 key（`layers.select_all`，共 **4863**）；更新
    `layer-manager-interactions.test.ts` 的分组/项/键/处理器断言与新增
    `layerSelectCommand` 引号/拒绝测试。
  - 实机截图：`layer-select-menu-{dark,light}.png`（example01.dxf 打开 `LAYER` 面板，右键
    `hatch` 图层显示“选择该图层上的所有对象”）。端到端 `layer-select-all-execution.json`：
    点击该项后菜单关闭、`cad_status.selection.count=1`、选区行 `type=AcDbHatch` 与
    `layer=hatch (3)`、`error=null`。

### 第三十五轮验证（已运行）

| 命令 / 工具 | 结果 |
|---|---|
| `(cd apps/desktop-ui && npx tsc --noEmit && npm test)` | exit 0；**2759 passed / 0 failed** |
| `npm run build` / `cargo build --locked -p app-linux --bin yacr --features tauri/custom-protocol` | exit 0 |
| `node scripts/autocad-ui-probe.cjs --theme dark` / `--theme light` | 均 **19/19 checks passed** |
| `node scripts/autocad-ui-os-probe.cjs --theme dark` / `--theme light` | 均 **9/9 checks passed**；`xvfb_left=0`/`ydotool_left=0` |
| 图层按层选择端到端检查（`layer-select-all-execution.json`） | 选区查询命中 `AcDbHatch`/`hatch (3)`、菜单关闭、`error=null` |
| `check-i18n.py`（**4863 keys**）/ `check-file-size.py`（**5675 files**）/ naming / architecture / command-docs / tauri-capabilities / fixture-manifest / capture-full / test-autocad-ui-baseline / `git diff --check` | 全部通过 |

边界：按层选择只提交既有结构化 `QSELECT` 选区查询（不写图层/图纸）；截图与端到端为合成
DOM 事件经真实 WebView（非真实鼠标/键盘）；许可 AutoCAD 参考截图对照仍 **NOT RUN**；
Wayland 原生/物理输入与 Windows/macOS/Android/iOS/Web 运行时仍 **NOT VERIFIED**。

## 38. 第三十六轮（2026-12-18）：CAD 右键菜单补全修改工具

- **快捷菜单选择段新增修改命令**：
  - `commands/context-menu.ts` 在 selection 分组（快捷选择… 与删除之间）新增四项真实宿主修改命令：
    `selection.move`（移动 → `MOVE`）、`selection.copy`（复制 → `COPY`）、`selection.rotate`
    （旋转 → `ROTATE`）、`selection.scale`（缩放 → `SCALE`）；全部复用既有 `draw.kind.*` 文案键，
    启用条件沿用 `editable`（有选区且非捕获中工具），捕获态/无选区时保持可见但禁用。
  - 无新增 i18n key（保持 **4863**）；更新 `context-menu.test.ts` 的 selection 分组 ids、
    文案 key 列表、命令表与 21 项计数、无选区/捕获态禁用列表。
  - 实机截图：`context-menu-modify-{dark,light}.png`（`fixtures/dwg/synthetic-four-lines.dwg`
    `QSELECT TYPE = LINE` 选中 4 条线后在绘图区右键，selection 分组显示 移动/复制/旋转/缩放/
    删除/特性）。端到端 `context-menu-modify-execution.json`：点击“移动”后菜单关闭、宿主
    `cad_status.tool.key = "draw.move"`、`toolPoints=0`、`error=null`；Escape 后 tool 清空、
    `error=null`。

### 第三十六轮验证（已运行）

| 命令 / 工具 | 结果 |
|---|---|
| `(cd apps/desktop-ui && npx tsc --noEmit && npm test)` | exit 0；**2759 passed / 0 failed** |
| `npm run build` / `cargo build --locked -p app-linux --bin yacr --features tauri/custom-protocol` | exit 0 |
| `node scripts/autocad-ui-probe.cjs --theme dark` / `--theme light` | 均 **19/19 checks passed** |
| `node scripts/autocad-ui-os-probe.cjs --theme dark` / `--theme light` | 均 **9/9 checks passed**；`xvfb_left=0`/`ydotool_left=0` |
| CAD 右键移动端到端检查（`context-menu-modify-execution.json`） | MOVE 进入 `draw.move` 工具、Escape 取消、`error=null` |
| `check-i18n.py`（**4863 keys**）/ `check-file-size.py`（**5675 files**）/ naming / architecture / command-docs / tauri-capabilities / fixture-manifest / capture-full / test-autocad-ui-baseline / `git diff --check` | 全部通过 |

边界：快捷菜单只派发既有 MOVE/COPY/ROTATE/SCALE 工具命令，后续取点/确认语义与 Ribbon 相同；
截图与端到端为合成 DOM 事件经真实 WebView（非真实鼠标/键盘）；许可 AutoCAD 参考截图对照仍
**NOT RUN**；Wayland 原生/物理输入与 Windows/macOS/Android/iOS/Web 运行时仍 **NOT VERIFIED**。

## 39. 第三十七轮（2026-12-18）：布局页签菜单“复制布局”

- **AutoCAD 布局复制入口**：
  - `layout/layout-tabs.ts` 新增 `layoutCopyCommand(oldName, newName)`：生成宿主
    `LAYOUT COPY <source> <new>`；trim、空名/控制字符/同名 no-op 返回 `null`，重名与上限
    拒绝仍由宿主决定。
  - `layout/layout-menu.ts` 新增 `LAYOUT_MENU_IDS.copy`（`layout.copy`）与
    “复制布局…”项（管理组中位于重命名与删除之间，仅对支持的 paper 页签启用）。
  - `components/LayoutTabs.tsx` 新增 `copying` 内联输入状态：输入框自动聚焦并全选，
    Enter 提交 `LAYOUT COPY` 走共享 `shell.submitCommand`，Escape/blur 取消；打开右键菜单时
    清除复制/重命名编辑态。
  - 中英各 +2 keys（`layout.menu.copy`、`layout.copy_name`，共 **4865**）；更新
    `layout-context-menu.test.ts`（复制命令构造/拒绝、菜单 id/顺序、组件接线与文案键）与
    `chrome-affordances.test.ts` / `layout-new-control.test.ts` import 断言。
  - 实机截图更新：`layout-context-menu-{dark,light}.png`（激活布局/重命名布局…/复制布局…/
    删除布局…/出图/导出…/新建布局…）。端到端 `layout-copy-execution.json`：
    右键 Layout1 → 复制布局… → 内联输入自动聚焦 → 输入 `Layout Copy` 提交 →
    `layouts=["Layout1","Layout2","LAYOUT COPY"]`、页签标签含 `LAYOUT COPY`、表单关闭、
    `error=null`。

### 第三十七轮验证（已运行）

| 命令 / 工具 | 结果 |
|---|---|
| `(cd apps/desktop-ui && npx tsc --noEmit && npm test)` | exit 0；**2759 passed / 0 failed** |
| `npm run build` / `cargo build --locked -p app-linux --bin yacr --features tauri/custom-protocol` | exit 0 |
| `node scripts/autocad-ui-probe.cjs --theme dark` / `--theme light` | 均 **19/19 checks passed** |
| `node scripts/autocad-ui-os-probe.cjs --theme dark` / `--theme light` | 均 **9/9 checks passed**；`xvfb_left=0`/`ydotool_left=0` |
| 布局复制端到端检查（`layout-copy-execution.json`） | 复制生成 `LAYOUT COPY`、表单关闭、`error=null` |
| `check-i18n.py`（**4865 keys**）/ `check-file-size.py`（**5675 files**）/ naming / architecture / command-docs / tauri-capabilities / fixture-manifest / capture-full / test-autocad-ui-baseline / `git diff --check` | 全部通过 |

边界：复制布局只派发宿主既有 `LAYOUT COPY` 命令（复制页签/内容/页面设置由宿主决定）；
截图与端到端为合成 DOM 事件经真实 WebView（非真实鼠标/键盘）；许可 AutoCAD 参考截图对照仍
**NOT RUN**；Wayland 原生/物理输入与 Windows/macOS/Android/iOS/Web 运行时仍 **NOT VERIFIED**。

## 40. 第三十八轮（2026-12-18）：图形特性（Drawing Properties）对话框与结构化状态投影

- **结构化读**：
  - 新增 `cad-ui-core/src/session/status/document_properties.rs`：`CadDocumentProperties`
    （title/author/subject/keywords/comments + 有序 `custom` 行）由
    `cad_db::DocumentMetadata` 原样投影；`default()` 为全空，`is_empty()` 控制
    `#[serde(skip_serializing_if = "CadDocumentProperties::is_empty")]`，无元数据的文档
    status wire 保持逐字节不变。
  - `CadStatus` 新增 `document_properties` 字段；`assemble_status` / `status_unsupported` /
    shell 测试构造器补默认值；`session/snapshot.rs` 从打开数据库的
    `document_metadata()` 投影真实字段；`cad-ui-core/src/session/mod.rs` 重导出
    `CadDocumentProperties`/`CadCustomDocumentProperty`；新增 Rust 单测 2 项。
  - 前端 `cad-status-shape.ts` 新增可选 `documentProperties` 类型（旧宿主缺省为空）。
- **DWGPROPS 命令链**：
  - 新增 `commands/argument-drawing-properties-grammar.ts`（`TITLE/AUTHOR/SUBJECT/KEYWORDS/
    COMMENTS <text>`、`CUSTOM <name> <value>`、引号/空值 token 规则与宿主一致）并接入
    `ARGUMENT_COMMANDS.DWGPROPS`；`commands/command-text.ts` 将 `DWGPROPS` 加入
    `CASE_PRESERVING_ARGUMENTS`，保证标题/作者/自定义值保留大小写（修复了首测被统一大写的
    实际缺陷）。
  - `commands/local-selectors.ts` 新增裸 `DWGPROPS` → `drawingProperties` chrome-local
    selector；`chrome/surfaces.ts` 新增 `drawingProperties` 表面（open/close）；`App.tsx` 与
    `ChromeSurfaces.tsx` 接线。
- **对话框**：
  - 新增 `properties/drawing-properties.ts` 纯模型（快照归一化、5 字段摘要、`DWGPROPS` 命令构造、
    自定义名校验、仅按变更生成命令计划）与 `components/DrawingPropertiesDialog.tsx` +
    `drawing-properties.css`：portalled 模态对话框，Summary 五字段 + Custom properties 列表
    （现值编辑、移除、新增 Name/Value），确定时逐条经共享 `shell.submitCommand` 提交，空字段用
    `""` 清除，Escape/遮罩关闭；引号/控制字符与重名在本地显式拒绝。
  - 中英各 +20 keys（`drawing_properties.*`，共 **4885**）；新增 `drawing-properties.test.ts`
    （4 项）覆盖 grammar/selection、命令构造、快照/计划、对话框与共享表面接线；更新 3 个
    `ARGUMENT_COMMANDS` key 快照测试追加 `DWGPROPS`。
  - 实机截图：`drawing-properties-{dark,light}.png`（example01.dxf 键入 `DWGPROPS` 打开
    “图形特性”对话框，填写并重开后显示 Title `QA Plan`/Author `A. Drafter`/自定义 `Project=North`）。
    端到端 `drawing-properties-execution.json`：保存后 `cad_status.documentProperties` 精确回读
    `title="QA Plan"`、`author="A. Drafter"`、`custom=[{"name":"Project","value":"North"}]`，
    对话框关闭；重开后字段与自定义行一致，`error=null`。

### 第三十八轮验证（已运行）

| 命令 / 工具 | 结果 |
|---|---|
| `(cd apps/desktop-ui && npx tsc --noEmit && npm test)` | exit 0；**2763 passed / 0 failed** |
| `npm run build` / `cargo build --locked -p app-linux --bin yacr --features tauri/custom-protocol` | exit 0 |
| `cargo check --workspace --all-targets --locked` / `cargo test -p cad-ui-core --lib --locked` | exit 0 / **1125 passed, 1 ignored** |
| `cargo fmt --all -- --check` | exit 0 |
| `node scripts/autocad-ui-probe.cjs --theme dark` / `--theme light` | 均 **19/19 checks passed** |
| `node scripts/autocad-ui-os-probe.cjs --theme dark` / `--theme light` | 均 **9/9 checks passed**；`xvfb_left=0`/`ydotool_left=0` |
| 图形特性端到端检查（`drawing-properties-execution.json`） | 保存回读/重开/自定义属性均正确、`error=null` |
| `check-i18n.py`（**4885 keys**）/ `check-file-size.py`（**5675 files**）/ naming / architecture / command-docs / tauri-capabilities / fixture-manifest / capture-full / test-autocad-ui-baseline / `git diff --check` | 全部通过 |

边界：保存会为每个变更字段发一条 `DWGPROPS` 命令（宿主按字段各记一次修订、无撤销步骤，
无批量事务）；值的首尾空白会被 host tokenizer 规范化，双引号/控制字符在本地明确拒绝；截图与
端到端为合成 DOM 事件经真实 WebView（非真实鼠标/键盘）；许可 AutoCAD 参考截图对照仍
**NOT RUN**；Wayland 原生/物理输入与 Windows/macOS/Android/iOS/Web 运行时仍 **NOT VERIFIED**。

## 41. 第三十九轮（2026-12-18）：上下文 Multileader（多重引线）页签

- **AutoCAD 风格多重引线上下文页签**：
  - 新增 `ribbon/contextual-mleader.ts`：`mleaderSelectionType(selection)` 只在非空、单一未混合
    `type` 行为 `AcDbMultiLeader` 时命中；`CONTEXTUAL_MLEADER_TAB` 为冻结 `contextual: true`
    尾随页签（不在 `RIBBON_TABS`），含“引线”（`ribbon.panel.leader`）面板的 `MLEADERSTYLE`
    （大按钮，带既有 hint）与“修改”（`ribbon.panel.modify`）面板的 `PROPERTIES`（大按钮）、
    `COPY`/`MOVE`/`ROTATE`/`SCALE`/`MIRROR`/`ERASE`。
  - `ribbon/contextual-text.ts` 的 `TEXT_SELECTION_TYPES` 移除 `AcDbMultiLeader`（文字页签不再
    吞掉多重引线）；`Ribbon.tsx` 在 solid 级联后追加 `mleaderContextual` 尾随槽。
  - 全部条目均为真实命令/共享 action，无 `pendingKey`；中英各 +1 key
    （`ribbon.contextual.mleader`，共 **4886**）；新增 `contextual-mleader.test.ts`（3 项），
    更新既有 contextual cascade 断言与 `mleader-tool.test.ts` 的 chrome 提及清单。
  - 实机截图：`mleader-contextual-{dark,light}.png`（从无文档启动 `NEW` → `QLEADER 1,2 3,4 Note`
    → `SELECTALL`，选中 1 个 `AcDbMultiLeader`，页签条尾部出现“多重引线”上下文页签并显示
    “引线/修改”面板）。端到端 `mleader-contextual-execution.json`：`selectionCount=1`、
    `typeRow.value="AcDbMultiLeader"`、`contextualTab="多重引线"`、`panels=["引线","修改"]`、
    `error=null`。

### 第三十九轮验证（已运行）

| 命令 / 工具 | 结果 |
|---|---|
| `(cd apps/desktop-ui && npx tsc --noEmit && npm test)` | exit 0；**2766 passed / 0 failed** |
| `npm run build` / `cargo build --locked -p app-linux --bin yacr --features tauri/custom-protocol` | exit 0 |
| `node scripts/autocad-ui-probe.cjs --theme dark` / `--theme light` | 均 **19/19 checks passed** |
| `node scripts/autocad-ui-os-probe.cjs --theme dark` / `--theme light` | 均 **9/9 checks passed**；`xvfb_left=0`/`ydotool_left=0` |
| 多重引线上下文页签端到端检查（`mleader-contextual-execution.json`） | 1 个 `AcDbMultiLeader`、上下文页签/面板正确、`error=null` |
| `check-i18n.py`（**4886 keys**）/ `check-file-size.py`（**5680 files**）/ naming / architecture / command-docs / tauri-capabilities / fixture-manifest / capture-full / test-autocad-ui-baseline / `git diff --check` | 全部通过 |

边界：多重引线页签只呈现 `MLEADERSTYLE`（宿主只读报告）与通用修改命令/属性面板，未实现
`MLEADERALIGN`/`MLEADEREDIT`/`MLEADERCOLLECT`（宿主具名拒绝）按钮；截图与端到端为合成 DOM
事件经真实 WebView（非真实鼠标/键盘）；许可 AutoCAD 参考截图对照仍 **NOT RUN**；Wayland
原生/物理输入与 Windows/macOS/Android/iOS/Web 运行时仍 **NOT VERIFIED**。

## 42. 第四十轮（2026-12-18）：Ribbon 入口补全（Drawing Properties / Named Views）

- **File 实用工具面板新增 Drawing Properties 按钮**：
  - `ribbon/panel-items.ts` 的 `FILE_UTILITIES_PANEL` 在 `recover` 后新增
    `{ id:'DWGPROPS', labelKey:'drawing_properties.title', icon:'properties', command:'DWGPROPS',
    hintKey:'drawing_properties.hint' }`；裸 `DWGPROPS` 经 chrome-local selector 打开共享图形特性
    对话框（文字键全部复用既有 `drawing_properties.*`，无新增 i18n key）。
  - 更新 `audit-command.test.ts`、`bim-domain.test.ts`、`mechanical-domain.test.ts`、
    `mobile-layout.test.ts` 的 File 实用工具项清单断言。
- **View 页签 View state 面板新增 Named Views 按钮**：
  - `VIEW_STATE_PANEL` 在 `REGENALL` 与 `VIEWBACK` 间新增
    `{ id:'VIEW', labelKey:'draw.kind.view', icon:'view', command:'VIEW',
    hintKey:'named_views.hint' }`；点击经裸 `VIEW` selector 打开共享命名视图对话框。
  - `view-batch.test.ts` 更新面板项列表，并将 `VIEW` 从“无按钮的参数选择器”清单移除
    （`VIEWGO`/`VPOINT` 仍无按钮）。
- 实机截图：`ribbon-drawing-properties-{dark,light}.png`（File 实用工具面板含 Drawing Properties
  按钮并打开“图形特性”对话框）、`ribbon-named-views-{dark,light}.png`（View 页签 View state
  面板含 Named Views 按钮并打开“命名视图”对话框）。端到端 `ribbon-dialog-entries-execution.json`：
  两按钮均找到、点击后对应对话框打开（`title` 为“图形特性”/“命名视图”）、`error=null`。

### 第四十轮验证（已运行）

| 命令 / 工具 | 结果 |
|---|---|
| `(cd apps/desktop-ui && npx tsc --noEmit && npm test)` | exit 0；**2766 passed / 0 failed** |
| `npm run build` / `cargo build --locked -p app-linux --bin yacr --features tauri/custom-protocol` | exit 0 |
| `node scripts/autocad-ui-probe.cjs --theme dark` / `--theme light` | 均 **19/19 checks passed** |
| `node scripts/autocad-ui-os-probe.cjs --theme dark` / `--theme light` | 均 **9/9 checks passed**；`xvfb_left=0`/`ydotool_left=0` |
| Ribbon 对话框入口端到端检查（`ribbon-dialog-entries-execution.json`） | 两按钮打开各自对话框、`error=null` |
| `check-i18n.py`（**4886 keys**）/ `check-file-size.py`（**5682 files**）/ naming / architecture / command-docs / tauri-capabilities / fixture-manifest / capture-full / test-autocad-ui-baseline / `git diff --check` | 全部通过 |

边界：两个按钮只挂接既有真实对话框 selector（不新增伪造功能）；截图与端到端为合成 DOM 事件经
真实 WebView（非真实鼠标/键盘）；许可 AutoCAD 参考截图对照仍 **NOT RUN**；Wayland 原生/物理
输入与 Windows/macOS/Android/iOS/Web 运行时仍 **NOT VERIFIED**。

## 43. 第四十一轮（2026-12-18）：上下文 Image（图像）页签与 Image Adjust 对话框

- **AutoCAD 风格图像上下文页签**：
  - 新增 `ribbon/contextual-image.ts`：`imageSelectionType(selection)` 只在非空、单一未混合
    `type` 行为 `AcDbRasterImage` 时命中；`CONTEXTUAL_IMAGE_TAB` 为冻结 `contextual: true`
    尾随页签（不在 `RIBBON_TABS`），包含三个面板：
    - **调整**（`ribbon.panel.adjust`）：`IMAGEADJUST`（大按钮，带 `image_adjust.hint`）；
    - **裁剪**（`ribbon.panel.clipping`）：`IMAGECLIP`（大按钮）、`CLIP`（小按钮）；
    - **修改**（`ribbon.panel.modify`）：`PROPERTIES`（大按钮）、`COPY`/`MOVE`/`ROTATE`/
      `SCALE`/`MIRROR`/`ERASE`。
  - `Ribbon.tsx` 在 solid 级联后、mleader 级联前追加 `imageContextual` 尾随槽；全部条目均为
    真实命令/共享 action，无 `pendingKey`。
- **Image Adjust 对话框（裸 `IMAGEADJUST`）**：
  - 新增 `properties/image-adjust.ts`：`imageAdjustTarget(status)` 用单选区 `type` 行
    `AcDbRasterImage` 与 `id` 行匹配 `cad_status.images[]`；`imageAdjustCommand(current, next)`
    生成一条 `IMAGEADJUST <brightness> <contrast> <fade> MONO|COLOR`，中性草稿用
    `IMAGEADJUST RESET`，无变化返回 `null`；`imageAdjustValues` 对旧宿主缺省字段回退中性
    `50/50/0/false`。
  - 新增 `components/ImageAdjustDialog.tsx` + `image-adjust.css`：模态对话框显示选中图像的文件键/
    像素尺寸，亮度/对比度/淡出滑块与数字框（0-100）、单色复选、重置/取消/确定；通过
    `shell.submitCommand` 提交真实命令，Escape/背景关闭，错误经 `image_adjust.error.failed` 呈现。
  - 裸 `IMAGEADJUST` 在 `local-selectors.ts` 为 chrome-local `imageAdjust` 选择器（参数形式
    `IMAGEADJUST 30 70 20 MONO` / `RESET` 仍走参数命令）；打开/关闭经
    `chrome/surfaces.ts` 的 `openImageAdjust`/`closeImageAdjust` 与 `ChromeSurfaces.tsx` 挂载，
    `App.tsx` 接线。
- **状态投影**：
  - `crates/cad-ui-core/src/session/status/classic.rs` 新增 `CadImageAdjustStatus`
    （brightness/contrast/fade/monochrome），`CadImageStatus` 增加 `adjust`（始终序列化）；
    `snapshot.rs` 从 `SemanticGeometry::Image.adjust` 复制；`lib.rs`/`session/mod.rs`/
    `status.rs` 导出。
  - 前端 `CadImageStatus.adjust?` 可选（旧宿主可省略），`cad-status-parse.ts` 对出现时的 0-100
    整数与布尔值严格校验。
  - `draw.kind.imageadjust.hint` 中英同步说明裸 `IMAGEADJUST` 打开对话框；新增中英各 14 个 key
    （`ribbon.contextual.image`、`ribbon.panel.adjust`、`ribbon.panel.clipping` 与
    `image_adjust.*`），总计 **4900**。
- **测试**：新增 `test/contextual-image.test.ts`（3 项）与 `test/image-adjust.test.ts`（4 项），
  `classic-panels.test.ts` 增加 `adjust` 合法/非法解析断言；`contextual-*` 级联断言保持通过。
- **实机证据**：
  - `image-contextual-{dark,light}.png`：在 `/tmp/opencode/imgdoc/blank.dxf` 上
    `IMAGEATTACH flange.png 0 0 200 150 1` → `SELECTALL`，显示“图像”上下文页签与
    “调整/裁剪/修改”面板；`image-contextual-execution.json`：`attachError=null`、`images=1`、
    `selectionCount=1`、`type=AcDbRasterImage`、`contextualTab=图像`、`error=null`。
  - `image-adjust-dialog-{dark,light}.png`：先 `IMAGEADJUST 70 40 20 MONO` 再打开对话框，显示
    `flange.png`、`200 x 150 像素`、70/40/20 与单色勾选；`image-adjust-dialog-execution.json`
    记录相同值。
  - 真实写入验证 `image-adjust-apply-execution.json`：通过对话框把字段改为 25/80/10 + 单色并点
    确定，`cad_status.images[0].adjust` 从 `50/50/0/false` 变为 `25/80/10/true`，对话框关闭、
    `error=null`。

### 第四十一轮验证（已运行）

| 命令 / 工具 | 结果 |
|---|---|
| `(cd apps/desktop-ui && npx tsc --noEmit && npm test)` | exit 0；**2773 passed / 0 failed** |
| `cargo test -p cad-ui-core --lib --locked` | exit 0；**1125 passed / 1 ignored** |
| `cargo check --workspace --all-targets --locked` | exit 0 |
| `cargo fmt --all -- --check` | exit 0（已格式化） |
| `npm run build` / `cargo build --locked -p app-linux --bin yacr --features tauri/custom-protocol` | exit 0 |
| `node scripts/autocad-ui-probe.cjs --theme dark` / `--theme light` | 均 **19/19 checks passed** |
| `node scripts/autocad-ui-os-probe.cjs --theme dark` / `--theme light` | 均 **9/9 checks passed**；`xvfb_left=0`/`ydotool_left=0` |
| 图像上下文页签 / Image Adjust 对话框 / 对话框真实写入（三份 execution JSON） | 均通过，`error=null` |
| `check-i18n.py`（**4900 keys**）/ `check-file-size.py` / naming / architecture / command-docs / tauri-capabilities / fixture-manifest / capture-full / test-autocad-ui-baseline / `git diff --check` | 全部通过 |

边界：`IMAGEADJUST` 的显示传递仍是渲染器声明的近似，本构建未实现 `IMAGEQUALITY`/
`IMAGEEDIT` 等具名拒绝能力；对话框只在选中单个图像时可编辑，无选择/多选/非图像时显示提示并
禁用确定。截图与端到端为合成 DOM 事件经真实 WebView（非真实鼠标/键盘）；许可 AutoCAD 参考
截图对照仍 **NOT RUN**；Wayland 原生/物理输入与 Windows/macOS/Android/iOS/Web 运行时仍
**NOT VERIFIED**。

## 44. 第四十二轮（2026-12-18）：Layer Walk（图层漫游）对话框

- **裸 `LAYWALK` 打开 AutoCAD 风格图层漫游对话框**：
  - 新增 `layers/layer-walk.ts`：`isLayerWalkDialogCommand` 只认裸词 `LAYWALK`；
    `layerWalkInitialSelection` 以当前有效可见图层 + 当前图层作为初始保留集；
    `layerWalkSelectedNames` 按图层表顺序取选中名；`layerWalkCommand` 生成
    `LAYWALK <name>[,<name>...]` 并拒绝空列表/逗号/控制字符；
    `LAYER_WALK_RESTORE_COMMAND = 'LAYUNISO'` 清除全部临时覆盖。
  - 新增 `components/LayerWalkDialog.tsx` + `layer-walk.css`：模态对话框经
    `sharedLayersStore`（`cad_layers`）列出图层，带搜索、全选/清除其他（当前图层始终
    锁定勾选并标“当前”）、图层色块、隐藏/临时覆盖徽标、临时覆盖计数、重置恢复、关闭、
    应用；应用/恢复后按层存储的两帧窗口重新读取，保证界面显示宿主的新状态。
  - `commands/local-selectors.ts` 增加 `layerWalk` chrome-local 选择器（带参数的
    `LAYWALK WALLS,DIMS` 仍走参数命令与宿主）；`chrome/surfaces.ts` 增加
    `openLayerWalk`/`closeLayerWalk`，`App.tsx`/`ChromeSurfaces.tsx` 接线。
  - `draw.kind.laywalk.hint` 中英同步说明双击/点击按钮打开对话框及代码参数形式；新增中英各
    13 个 `layer_walk.*` key，共 **4913 keys**。
- **测试**：新增 `test/layer-walk.test.ts`（4 项）：裸/带参数选择器与语法、初始保留集、
  `LAYWALK`/`LAYUNISO` 构建与拒绝、共享表面挂载与文案键。
- **实机证据**：
  - `layer-walk-{dark,light}.png`：`--open fixtures/dxf/qcad-examples/example01.dxf` 后经
    命令输入裸 `LAYWALK` 打开对话框；取消勾选 `contour` 并应用后，对话框显示“临时覆盖: 2”、
    `contour`/`construction` 带“隐藏/临时”徽标，当前图层 `0` 保持勾选与“当前”徽标；
    `layer-walk-execution.json`：`layerCount=8`、`overriddenAfter=2`、
    `hiddenAfter=[\"contour\",\"construction\"]`、`activeVisible=true`、`error=null`。
  - `layer-walk-restore-execution.json`：同一路径点击“全部恢复”后 `overriddenAfterRestore=0`，
    仅数据库隐藏图层 `construction` 仍隐藏，对话框保持打开，`error=null`。

### 第四十二轮验证（已运行）

| 命令 / 工具 | 结果 |
|---|---|
| `(cd apps/desktop-ui && npx tsc --noEmit && npm test)` | exit 0；**2777 passed / 0 failed** |
| `cargo test -p cad-ui-core --lib --locked` | exit 0；**1125 passed / 1 ignored** |
| `cargo fmt --all -- --check` | exit 0 |
| `npm run build` / `cargo build --locked -p app-linux --bin yacr --features tauri/custom-protocol` | exit 0 |
| `node scripts/autocad-ui-probe.cjs --theme dark` / `--theme light` | 均 **19/19 checks passed** |
| `node scripts/autocad-ui-os-probe.cjs --theme dark` / `--theme light` | 均 **9/9 checks passed**；`xvfb_left=0`/`ydotool_left=0` |
| 图层漫游应用 / 全部恢复（两份 execution JSON） | 均通过，`error=null` |
| `check-i18n.py`（**4913 keys**）/ `check-file-size.py` / naming / architecture / command-docs / tauri-capabilities / fixture-manifest / capture-full / test-autocad-ui-baseline / `git diff --check` | 全部通过 |

边界：图层漫游行只更改会话临时覆盖（不写图层表/不产生撤销步骤，与宿主 `LAYWALK` 一致）；
不提供 `LAYWALK` 的 AutoCAD 附加选项（如图层选择集持久化）。截图为合成 DOM 事件经真实
WebView（非真实鼠标/键盘）；许可 AutoCAD 参考截图对照仍 **NOT RUN**；Wayland 原生/物理输入
与 Windows/macOS/Android/iOS/Web 运行时仍 **NOT VERIFIED**。

## 45. 第四十三轮（2026-12-18）：Quick Properties（快速特性）浮动面板

- **桌面 Quick Properties 紧凑面板**：
  - 新增 `properties/quick-properties.ts`：`quickPropertiesView` 复用完整 `propertiesView`
    的宿主行，按常用键集合（图层/颜色/线型/线宽/透明度 + 常用几何/文字/块/图像键）过滤、
    按原有分组顺序保留最多 8 行，若实体键不在默认集合则回退前 6 行；`quickPropertiesGeometry`
    给出右上角默认位置（宽 268、最小 220、最大 360，避开 ViewCube）。
  - 新增 `components/QuickPropertiesWindow.tsx` + `quick-properties.css`：使用共享
    `FloatingWindow`（`container="viewport"`，宽度可拖动/键盘调整、默认 portal 到 body），
    内部挂载 `<PropertiesPalette variant="quick" onClose={closeQuickPropertiesPanel} />`；
    同一编辑状态机、`RowEditor` 与属性写入通道，没有第二份属性数据。
  - `PropertiesPalette` 增加 `variant='quick'`：标题“快速特性”，头部提供“打开特性”按钮
    （关闭 Quick Properties 并打开完整 Properties），关闭按钮只关闭快速面板；行区域复用
    `properties--quick` 压缩样式。
  - 新增 `properties/quick-properties-panel.ts` 模块级 open 状态与
    `use-quick-properties-panel.ts`；`local-selectors.ts` 桌面端把裸 `QUICKPROPERTIES`
    路由到 `quickProperties`（紧凑布局仍打开完整 Properties 底部表单）；
    `Workspace.tsx` 订阅并在桌面、非起始页、可用 palette 挂载；`App.tsx` 接线
    `openQuickProperties: openQuickPropertiesPanel`，`openProperties` 同时关闭快速面板。
  - 中英各 +2 key（`quick_properties.title`、`quick_properties.open_full`），共 **4915 keys**。
- **测试**：新增 `test/quick-properties.test.ts`（4 项）：子集过滤/上限/回退、几何定位、
  桌面/紧凑选择器与模块 store、共享表面与文案键；更新 `extended-wave10.test.ts` 的桌面
  `QUICKPROPERTIES` 期望。
- **实机证据**：
  - `quick-properties-{dark,light}.png`：临时空白 DXF 中 `-LAYER NEW WALLS` →
    `IMAGEATTACH flange.png 0 0 200 150 1` → `SELECTALL` → `QUICKPROPERTIES`，右上角显示
    “快速特性”紧凑浮动窗，含 AcDbRasterImage 上下文条与“图层/像素尺寸/文件/可见/颜色/线型/
    线宽/透明度”8 行（含真实下拉/颜色/数字编辑器）；
    `quick-properties-execution.json`：`panelOpen=true`、`title=快速特性`、
    `context=AcDbRasterImage`、`error=null`。
  - `quick-properties-edit-execution.json`：在快速面板把图层下拉从 `0 (0)` 改为 `WALLS`，
    `cad_status.selection` 的 layer 行变为 `WALLS (1)`、面板保持打开、`error=null`
    （真实属性写入路径，截图 `quick-properties-edited-dark.png`）。

### 第四十三轮验证（已运行）

| 命令 / 工具 | 结果 |
|---|---|
| `(cd apps/desktop-ui && npx tsc --noEmit && npm test)` | exit 0；**2781 passed / 0 failed** |
| `cargo test -p cad-ui-core --lib --locked` | exit 0；**1125 passed / 1 ignored** |
| `npm run build` / `cargo build --locked -p app-linux --bin yacr --features tauri/custom-protocol` | exit 0 |
| `node scripts/autocad-ui-probe.cjs --theme dark` / `--theme light` | 均 **19/19 checks passed** |
| `node scripts/autocad-ui-os-probe.cjs --theme dark` / `--theme light` | 均 **9/9 checks passed**；`xvfb_left=0`/`ydotool_left=0` |
| Quick Properties 打开 / 编辑图层（两份 execution JSON） | 均通过，`error=null` |
| `check-i18n.py`（**4915 keys**）/ `check-file-size.py` / naming / architecture / command-docs / tauri-capabilities / fixture-manifest / capture-full / test-autocad-ui-baseline / `git diff --check` | 全部通过 |

边界：快速特性默认子集是固定常用键（尚未做 AutoCAD 式按对象类型自定义勾选配置）；紧凑布局
仍把 `QUICKPROPERTIES` 映射到完整 Properties 底部表单；截图与 execution 为合成 DOM 事件经
真实 WebView（非真实鼠标/键盘）；许可 AutoCAD 参考截图对照仍 **NOT RUN**；Wayland 原生/
物理输入与 Windows/macOS/Android/iOS/Web 运行时仍 **NOT VERIFIED**。

## 46. 第四十四轮（2026-12-18）：Dimension Style Manager（标注样式管理器）

- **AutoCAD 风格标注样式管理器（裸 `DIMSTYLE`）**：
  - 新增纯模型 `properties/dimension-style.ts`：
    - `isDimensionStyleDialogCommand` 只认裸 `DIMSTYLE`；参数形式（`SET/NEW/RENAME/DELETE/MODIFY`）继续走参数命令；
    - `dimensionStyleRows` / `currentDimensionStyle` 读取 `cad_status.dimStyles[]`（旧宿主缺省为空）；
    - `dimStyleNameErrorKey`（空名/引号/控制字符/重名，重命名允许原名）与 `dimStyleNewCommand` /
      `dimStyleRenameCommand` / `dimStyleDeleteCommand` / `dimStyleSetCommand` /
      `dimStyleModifyCommand`（含空格名称的双引号 token）；
    - `dimStyleDraft` / `dimStyleFieldErrorKey` / `dimStyleModifyPlan` 覆盖 10 个常用变量
      （DIMTXT/DIMASZ/DIMSCALE/DIMDEC/DIMEXO/DIMEXE/DIMGAP/DIMRND/DIMCEN/DIMLFAC）的本地校验与
      diff 生成；`dimStyleIsStandard` 保护默认 `Standard` 行。
  - 新增 `components/DimensionStyleDialog.tsx` + `dimension-style.css`：模态两栏管理器，左侧样式
    列表（当前徽标、置为当前/新建/重命名/删除内联表单与确认），右侧常用变量表单（文字样式只读、
    10 个可编辑输入、重置/应用）；所有写入经 `shell.submitCommand` 发真实 `DIMSTYLE` 命令。
  - `commands/argument-command-predicates.ts` 的 `isDimStyleArgument` 补全 `NEW`/`RENAME`/
    `DELETE`/`MODIFY` 的带引号语法（与宿主 `parse_dimstyle_argument` 对齐）；
    `commands/command-text.ts` 将 `DIMSTYLE`/`-DIMSTYLE` 列入保留大小写的参数尾，创建/重命名时
    不再把 `Detail` 变成 `DETAIL`。
  - `chrome/surfaces.ts` 增加 `dimensionStyle` 打开/关闭，`local-selectors.ts` 接入
    `dimensionStyle` 选择器，`App.tsx`/`ChromeSurfaces.tsx` 挂载；`draw.kind.dimstyle.hint`
    与本轮 41 个 `dim_style.*` key 中英同步，共 **4956 keys**。
  - **宿主状态投影**：`crates/cad-ui-core/src/session/status/classic.rs` 新增
    `CadDimStyleStatus`（name/current + textHeight/arrowSize/extOffset/extBeyond/textGap/scale/
    decimals/centerMark/linearFactor/rounding/textStyleName），`CadStatus.dim_styles`
    （`skip_serializing_if = "Vec::is_empty"`）；`snapshot.rs` 从 `drawing.dim_styles()` 投影并用
    session 当前样式名标记 `current`；`lib.rs`/`session/mod.rs`/`status.rs` 导出；前端
    `cad-status-drawing.ts`/`cad-status-shape.ts`/`cad-status-parse.ts` 增加可选严格校验字段。
- **测试**：
  - Rust 新增 `classic_status::dim_styles_project_the_table_and_the_session_current_flag`。
  - 前端新增 `test/dimension-style.test.ts`（5 项）：裸/参数选择器与大小写保留、名称与命令构建、
    modify plan 与字段错误、状态解析（含旧宿主缺省与非法行拒绝）、对话框挂载与全部文案键。
- **实机证据**：
  - `dimension-style-{dark,light}.png`：打开 `fixtures/dxf/qcad-examples/example01.dxf`，裸
    `DIMSTYLE` 打开管理器；新建 `Detail`（以 `Standard` 为基础）、修改文字高度 4.5/箭头 3/
    小数位 2 并应用后，列表选中 `Detail` 并标“当前”，右侧显示 DIMTXT=4.5、DIMASZ=3、
    DIMDEC=2 等值；`dimension-style-execution.json`：`listAfter=["Standard","QCADDimStyle","Detail"]`、
    `detail.current=true`、`textHeight=4.5`、`arrowSize=3`、`decimals=2`、`error=null`。
  - `dimension-style-ops-execution.json`：先选 `QCADDimStyle` 置为当前 → 新建 `Temp` → 重命名
    `TempRenamed` → 确认删除；记录 `setCurrentName=["QCADDimStyle"]`、`renamedPresent=true`、
    `finalList=["Standard","QCADDimStyle"]`、`finalCurrent=["Standard"]`、`error=null`。

### 第四十四轮验证（已运行）

| 命令 / 工具 | 结果 |
|---|---|
| `(cd apps/desktop-ui && npx tsc --noEmit && npm test)` | exit 0；**2786 passed / 0 failed** |
| `cargo test -p cad-ui-core --lib --locked` | exit 0；**1126 passed / 1 ignored** |
| `cargo check --workspace --all-targets --locked` | exit 0 |
| `cargo fmt --all -- --check` | exit 0 |
| `npm run build` / `cargo build --locked -p app-linux --bin yacr --features tauri/custom-protocol` | exit 0 |
| `node scripts/autocad-ui-probe.cjs --theme dark` / `--theme light` | 均 **19/19 checks passed** |
| `node scripts/autocad-ui-os-probe.cjs --theme dark` / `--theme light` | 均 **9/9 checks passed**；`xvfb_left=0`/`ydotool_left=0` |
| Dimension Style Manager 创建+修改 / 置当前+重命名+删除（两份 execution JSON） | 均通过，`error=null` |
| `check-i18n.py`（**4956 keys**）/ `check-file-size.py` / naming / architecture / command-docs / tauri-capabilities / fixture-manifest / capture-full / test-autocad-ui-baseline / `git diff --check` | 全部通过 |

边界：管理器只编辑 10 个常用 DIMSTYLE 变量（其余存储变量仍可通过命令行 `DIMSTYLE MODIFY` 写入），
未实现 AutoCAD 的“替代/比较/预览”标签页；截图为合成 DOM 事件经真实 WebView（非真实鼠标/键盘）；
许可 AutoCAD 参考截图对照仍 **NOT RUN**；Wayland 原生/物理输入与 Windows/macOS/Android/iOS/Web
运行时仍 **NOT VERIFIED**。

## 47. 第四十五轮（2026-12-18）：Multileader Style Manager（多重引线样式管理器）

- **AutoCAD 风格多重引线样式管理器（裸 `MLEADERSTYLE`）**：
  - 新增纯模型 `properties/mleader-style.ts`：
    - 裸 `MLEADERSTYLE` 作为对话框选择器；带参数的 `?`/`LIST`、`SET`、`NEW`、`RENAME`、
      `DELETE`、`MODIFY` 继续走参数命令；`mleaderStyleRows` / `currentMLeaderStyle` 读取
      `cad_status.mleaderStyles[]`（旧宿主缺省为空）。
    - 名称校验与带引号 token 命令构建；`mleaderStyleModifyPlan` 覆盖 8 个常用字段：5 个数值
      （TEXT_HEIGHT / ARROWHEAD_SIZE / LANDING_GAP / DOGLEG_LENGTH / LEFT_ATTACHMENT）与 3 个
      选项（PATH_TYPE = INVISIBLE/STRAIGHT/SPLINE；CONTENT_TYPE = 0..3；TEXT_ANGLE_TYPE =
      PARALLEL/HORIZONTAL/OPTIMIZED）；`mleaderStyleIsStandard` 保护 `Standard` 删除。
  - 新增 `components/MultileaderStyleDialog.tsx` + `mleader-style.css`：两栏管理器，左侧样式列表
    （当前徽标、置为当前/新建/重命名/删除内联表单与确认），右侧只读文字样式 + 数值/下拉编辑与
    重置/应用；全部写入经 `shell.submitCommand` 发真实 `MLEADERSTYLE` 命令。
  - `commands/argument-mleader-grammar.ts` 新增 `isMLeaderStyleArgument` 并接入
    `ARGUMENT_COMMANDS.MLEADERSTYLE`；`commands/command-text.ts` 将 `MLEADERSTYLE` 列入
    大小写保留参数尾；`chrome/surfaces.ts`、`local-selectors.ts`、`App.tsx`、
    `ChromeSurfaces.tsx` 接线；`draw.kind.mleaderstyle.hint` 更新为打开样式管理器并说明会话
    SET 永不写图；中英新增 `mleader_style.*` key，共 **5004 keys**。
  - **宿主状态投影**：新增 `crates/cad-ui-core/src/session/status/style_status.rs`
    （从 `classic.rs` 拆出以满足 1000 行门禁），定义 `CadDimStyleStatus` 与
    `CadMLeaderStyleStatus`；`CadStatus.mleader_styles`（`skip_serializing_if =
    "Vec::is_empty"`）在 `snapshot.rs` 从 `drawing.mleader_styles()` 投影并按 session
    `current_mleader_style` 标记 `current`；前端 `cad-status-drawing.ts`/`shape.ts`/`parse.ts`
    增加可选的严格校验字段。
- **测试**：
  - Rust 新增 `classic_status::mleader_styles_project_the_table_and_the_session_current_flag`。
  - 前端新增 `test/mleader-style.test.ts`（5 项）：裸/参数选择器与大小写保留、名称与命令构建、
    modify plan/选项校验、状态解析与旧宿主缺省、对话框挂载与文案键；更新三份
    `ARGUMENT_COMMANDS` 精确键清单与 `mleader-tool.test.ts` 的 owner 清单。
- **实机证据**：
  - `mleader-style-{dark,light}.png`：打开 `fixtures/dxf/qcad-examples/example01.dxf`，裸
    `MLEADERSTYLE` 打开管理器；新建 `Callout`、修改 1.5 / 0.5 / 0.2 / 0.8 / 左侧附着 4 并选择
    样条曲线 / 块 / 优化角度后应用；列表选中 `Callout` 并标“当前”，右侧显示修改后的值；
    `mleader-style-execution.json`：`listAfter=["Standard","Callout"]`、`callout.current=true`、
    `pathType=SPLINE`、`contentType=1`、`textHeight=1.5`、`textAngleType=OPTIMIZED`、
    `error=null`。
  - `mleader-style-ops-execution.json`：新建 `Callout` → 选 `Standard` 置为当前 → 重命名
    `CalloutRenamed` → 确认删除；记录 `renamedList=["Standard","CalloutRenamed"]`、
    `currentAfterRename=["Standard"]`、`finalList=["Standard"]`、`finalCurrent=["Standard"]`、
    `error=null`。

### 第四十五轮验证（已运行）

| 命令 / 工具 | 结果 |
|---|---|
| `(cd apps/desktop-ui && npx tsc --noEmit && npm test)` | exit 0；**2791 passed / 0 failed** |
| `cargo test -p cad-ui-core --lib --locked` | exit 0；**1127 passed / 1 ignored** |
| `cargo check --workspace --all-targets --locked` | exit 0 |
| `cargo fmt --all -- --check` | exit 0 |
| `npm run build` / `cargo build --locked -p app-linux --bin yacr --features tauri/custom-protocol` | exit 0 |
| `node scripts/autocad-ui-probe.cjs --theme dark` / `--theme light` | 均 **19/19 checks passed** |
| `node scripts/autocad-ui-os-probe.cjs --theme dark` / `--theme light` | 均 **9/9 checks passed**；`xvfb_left=0`/`ydotool_left=0` |
| Multileader Style Manager 创建+修改 / 置当前+重命名+删除（两份 execution JSON） | 均通过，`error=null` |
| `check-i18n.py`（**5004 keys**）/ `check-file-size.py` / naming / architecture / command-docs / tauri-capabilities / fixture-manifest / capture-full / test-autocad-ui-baseline / `git diff --check` | 全部通过 |

边界：管理器覆盖 8 个常用 MLEADERSTYLE 字段（文字样式只读；其它存储字段仍可经命令行
`MLEADERSTYLE MODIFY` 写入）；未绘制 AutoCAD 式引线外观预览；截图为合成 DOM 事件经真实
WebView（非真实鼠标/键盘）；许可 AutoCAD 参考截图对照仍 **NOT RUN**；Wayland 原生/物理输入
与 Windows/macOS/Android/iOS/Web 运行时仍 **NOT VERIFIED**。

## 48. 第四十六轮（2026-12-18）：Text Style Manager（文字样式管理器）

- **AutoCAD 风格文字样式管理器（裸 `STYLE`）**：
  - 新增纯模型 `properties/text-style.ts`：
    - 裸 `STYLE` 作为对话框选择器；带参数的 `?`/`LIST`、`NEW`、`RENAME`、`DELETE`、
      `SET`/`MODIFY <name> <field> <value>` 继续走参数命令（`-STYLE` 保持参数形式）。
    - `textStyleRows` 读取 `cad_status.textStyles[]`（旧宿主缺省为空）；本构建没有当前文字样式
      变量，模型和界面均不虚构 current 标记。
    - 名称校验、带空格名称双引号 token、`STYLE NEW/RENAME/DELETE` 构建；字体资源键校验
      （拒绝空白/逗号/控制字符）、`textStyleModifyPlan` 与 `STYLE SET <name> KEYS <keys>` 构建
      （空列表写 `KEYS ""`）。
  - 新增 `components/TextStyleDialog.tsx` + `text-style.css`：两栏管理器，左侧样式列表（资源键
    数量徽标、新建/重命名/删除内联表单与确认），右侧字体资源键列表（逐项移除、输入新增）与
    重置/应用；全部写入经 `shell.submitCommand` 发真实 `STYLE` 命令。
  - `commands/argument-command-predicates.ts` 新增 `isTextStyleArgument` 并接入
    `ARGUMENT_COMMANDS.STYLE`/`-STYLE`；`commands/command-text.ts` 将两者列入大小写保留参数尾；
    `chrome/surfaces.ts`、`local-selectors.ts`、`App.tsx`、`ChromeSurfaces.tsx` 接线；
    `draw.kind.style.hint`/`draw.kind.dashstyle.hint` 更新为打开管理器/命令形式说明；中英新增
    `text_style.*`，共 **5033 keys**。
  - **宿主状态投影**：`style_status.rs` 新增 `CadTextStyleStatus { name, resource_keys }`；
    `CadStatus.text_styles`（`skip_serializing_if = "Vec::is_empty"`）在 `snapshot.rs` 从
    `drawing.styles()` 投影；前端 `cad-status-drawing.ts`/`shape.ts`/`parse.ts` 增加可选严格
    校验字段。
- **测试**：
  - Rust 新增 `classic_status::text_styles_project_the_table_and_resource_keys`。
  - 前端新增 `test/text-style.test.ts`（5 项）：裸/参数选择器与大小写保留、名称与命令构建、
    资源键校验/KEYS 计划与命令、状态解析（旧宿主缺省与非法行拒绝）、对话框挂载与全部文案键；
    同步三份 `ARGUMENT_COMMANDS` 精确键清单。
- **实机证据**：
  - `text-style-{dark,light}.png`：打开 `fixtures/dxf/qcad-examples/example01.dxf`，裸 `STYLE`
    打开管理器；新建 `Heading`（以 `Standard` 为基础，继承 `txt`），添加
    `fonts/noto-sans.ttf` 与 `fonts/noto-bold.ttf` 并应用，列表/右侧显示 3 个资源键；
    `text-style-execution.json`：`listAfter` 末项为 `Heading`、
    `heading.resourceKeys=["txt","fonts/noto-sans.ttf","fonts/noto-bold.ttf"]`、
    `selectedRow="Heading"`、`error=null`。
  - `text-style-ops-execution.json`：新建 `Temp` → 重命名 `TempRenamed` → 确认删除；
    `renamedPresent=true`、`finalNames` 恢复为原 6 个样式、`error=null`。

### 第四十六轮验证（已运行）

| 命令 / 工具 | 结果 |
|---|---|
| `(cd apps/desktop-ui && npx tsc --noEmit && npm test)` | exit 0；**2796 passed / 0 failed** |
| `cargo test -p cad-ui-core --lib --locked` | exit 0；**1128 passed / 1 ignored** |
| `cargo check --workspace --all-targets --locked` | exit 0 |
| `cargo fmt --all -- --check` | exit 0 |
| `npm run build` / `cargo build --locked -p app-linux --bin yacr --features tauri/custom-protocol` | exit 0 |
| `node scripts/autocad-ui-probe.cjs --theme dark` / `--theme light` | 均 **19/19 checks passed** |
| `node scripts/autocad-ui-os-probe.cjs --theme dark` / `--theme light` | 均 **9/9 checks passed**；`xvfb_left=0`/`ydotool_left=0` |
| Text Style Manager 新建+资源键 / 重命名+删除（两份 execution JSON） | 均通过，`error=null` |
| `check-i18n.py`（**5033 keys**）/ `check-file-size.py` / naming / architecture / command-docs / tauri-capabilities / fixture-manifest / capture-full / test-autocad-ui-baseline / `git diff --check` | 全部通过 |

边界：文字样式管理器只编辑本构建建模的名称与逻辑字体资源键列表，未实现 AutoCAD 的固定字高、
宽度因子、倾斜角、大字体与预览；本构建没有当前文字样式变量，界面不提供“置为当前”伪按钮；
截图为合成 DOM 事件经真实 WebView（非真实鼠标/键盘）；许可 AutoCAD 参考截图对照仍 **NOT RUN**；
Wayland 原生/物理输入与 Windows/macOS/Android/iOS/Web 运行时仍 **NOT VERIFIED**。

## 49. 第四十七轮（2026-12-18）：样式管理器补全字段（DIMSTYLE 扩展 + MLEADERSTYLE 文字样式）

- **Dimension Style Manager 扩展字段**：
  - 宿主 `CadDimStyleStatus` 新增 `textVertical`（DIMTAD）、`postfix`（DIMPOST）、
    `suppressExt1`/`suppressExt2`（DIMSE1/DIMSE2）、`suppressDim1`/`suppressDim2`
    （DIMSD1/DIMSD2）；`style_status.rs` 从 `cad_db::DimStyle` 原样投影；Rust 测试断言新增字段
    及序列化。
  - 前端 `CadDimStyleStatus` 将新字段设为可选（旧宿主缺省默认 `1`/`""`/`false`），解析器对
    出现时的类型/范围严格校验；`dimension-style.ts` 扩展现有草稿与校验：文字位置 0–4（i18n
    选项 0..4）、文字样式、前后缀（保留首尾空格，带空格时用双引号 token，空值写 `""`）、
    4 个隐藏开关（ON/OFF）；`dimStyleModifyPlan` 仅输出变化项。
  - `DimensionStyleDialog` 右侧增加文字位置下拉、文字样式下拉（来自 `cad_status.textStyles`，
    当前值缺失时回退显示）、前后缀输入与 4 个隐藏复选框；中英新增对应字段/选项/错误 key。
- **Multileader Style Manager 文字样式字段**：
  - `mleader-style.ts` 增加 `textStyleName`（host 变量 `TEXT_STYLE`），支持带空格名称的 token
    引用；`MultileaderStyleDialog` 用 `cad_status.textStyles` 的下拉替换原只读文字样式行，
    从而覆盖该表全部 9 个已建模变量。
- **i18n**：中英各 +16 key（`dim_style.field.*` 新字段、`dim_style.text_vertical.0..4`、
  `dim_style.error.value`/`text_vertical_range`、`mleader_style.field.textStyleName`、
  `mleader_style.error.text_style`），共 **5049 keys**。
- **测试**：`dimension-style.test.ts` 增加扩展字段 modify 计划/错误 key/文案断言（仍 5 项）；
  `mleader-style.test.ts` 更新字段数 9、文字样式计划/错误与文案断言。
- **实机证据**：
  - `dimension-style-fields-{dark,light}.png`：新建 `Detail` 后设置 DIMTXT=4.5、DIMASZ=3、
    DIMDEC=2、前缀/后缀 `" mm"`、文字位置“外部”(2)、文字样式 `textstyle1`、DIMSE1=ON、
    DIMSD2=ON；`dimension-style-fields-execution.json` 记录 `textStyleName="textstyle1"`、
    `textVertical=2`、`postfix=" mm"`、`suppressExt1=true`、`suppressDim2=true`、`error=null`。
  - `mleader-style-fields-{dark,light}.png`：新建 `Callout`，设置文字高度 1.5、路径“样条曲线”、
    文字样式 `textstyle1`；`mleader-style-fields-execution.json` 记录
    `textStyleOptions=["Standard","textstyle0","textstyle1","textstyle2","textstyle3","textstyle4"]`、
    `callout.textStyleName="textstyle1"`、`error=null`。

### 第四十七轮验证（已运行）

| 命令 / 工具 | 结果 |
|---|---|
| `(cd apps/desktop-ui && npx tsc --noEmit && npm test)` | exit 0；**2796 passed / 0 failed** |
| `cargo test -p cad-ui-core --lib --locked` | exit 0；**1128 passed / 1 ignored** |
| `cargo check --workspace --all-targets --locked` | exit 0 |
| `cargo fmt --all -- --check` | exit 0 |
| `npm run build` / `cargo build --locked -p app-linux --bin yacr --features tauri/custom-protocol` | exit 0 |
| `node scripts/autocad-ui-probe.cjs --theme dark` / `--theme light` | 均 **19/19 checks passed** |
| `node scripts/autocad-ui-os-probe.cjs --theme dark` / `--theme light` | 均 **9/9 checks passed**；`xvfb_left=0`/`ydotool_left=0` |
| DIMSTYLE 扩展字段 / MLEADERSTYLE 文字样式（两份 execution JSON） | 均通过，`error=null` |
| `check-i18n.py`（**5049 keys**）/ `check-file-size.py` / naming / architecture / command-docs / tauri-capabilities / fixture-manifest / capture-full / test-autocad-ui-baseline / `git diff --check` | 全部通过 |

边界：DIMSTYLE 仍未覆盖全部存储变量（如箭头块/单位格式/线色/文字对齐细分等，仍可经命令行
`DIMSTYLE MODIFY` 写入）；MLEADERSTYLE 仍无外观预览；截图为合成 DOM 事件经真实 WebView
（非真实鼠标/键盘）；许可 AutoCAD 参考截图对照仍 **NOT RUN**；Wayland 原生/物理输入与
Windows/macOS/Android/iOS/Web 运行时仍 **NOT VERIFIED**。

## 50. 第四十八轮（2026-12-18）：Page Setup（页面设置）对话框

- **AutoCAD 风格 Page Setup 对话框（裸 `PAGESETUP`）**：
  - 新增纯模型 `cad/page-setup.ts`：
    - 裸 `PAGESETUP` 作为对话框选择器；带参数的 `PAGESETUP <layout> <paper> <width> <height> [<num>:<den>] [0|90|180|270]` 继续走参数命令（`-PAGESETUP` 保持命令行形式）。
    - `pageSetupLayouts` / `initialPageSetupLayout` 从 `cad_status.layouts` 读取纸空间布局并优先选择当前活动纸布局；`pageSetupDraft` 将存储的 paper/width/height/scale/rotation 转为草稿。
    - `pageSetupFieldErrorKey` / `pageSetupLayoutErrorKey` / `pageSetupChanged` / `pageSetupCommand` 校验单 token 纸张名、正宽高、`num:den` 正比例、四个旋转角与单 token 布局名，并生成完整 `PAGESETUP <layout> ...` 命令。
  - 新增 `components/PageSetupDialog.tsx` + `page-setup.css`：左侧纸布局列表（活动徽标），右侧纸张名、宽/高、比例、旋转、来源徽标与重置/应用；应用经 `shell.submitCommand` 发真实 `PAGESETUP` 命令。
  - `chrome/surfaces.ts`、`local-selectors.ts`、`App.tsx`、`ChromeSurfaces.tsx` 接线；`draw.kind.pagesetup.hint` 更新为打开页面设置对话框；中英新增 `page_setup.*` key，共 **5077 keys**。
  - **宿主状态投影**：`layout_tabs.rs` 新增 `CadLayoutPaperStatus`（name/width/height/scaleNumerator/scaleDenominator/rotation/provenance）并作为 `CadLayoutTab.paper`（可选、缺省省略）投影；`snapshot/drawing_status.rs` 从 `database.plot_settings_for(layout_id)` 复制并映射旋转与 provenance（imported/authored/default）；前端 `drawing-status.ts` 的 `isLayoutTab` 增加可选 `paper` 严格校验。
- **测试**：
  - Rust 新增 `layout_status::layout_paper_status_projects_pagesetup_defaults_and_authored_writes`（默认 A4 与 PAGESETUP 写入后 A3/420/297/1:2/90/authored）。
  - 前端新增 `test/page-setup.test.ts`（4 项）：裸/参数选择器、布局选择/字段校验/命令构建/变化判断、paper 状态解析与旧宿主缺省/非法值拒绝、对话框挂载与文案键。
- **实机证据**：
  - `page-setup-{dark,light}.png`：打开 `fixtures/dxf/qcad-examples/example01.dxf`，裸 `PAGESETUP` 打开对话框（布局 `Layout1`/`Layout2`，选中 `Layout1`），设置纸张 `A3`、宽 420、高 297、比例 `1:2`、旋转 90° 并应用；对话框保持打开，来源徽标更新为“已写入”；
    `page-setup-execution.json`：`paperAfter={"name":"A3","width":420,"height":297,"scaleNumerator":1,"scaleDenominator":2,"rotation":90,"provenance":"authored"}`、`error=null`。

### 第四十八轮验证（已运行）

| 命令 / 工具 | 结果 |
|---|---|
| `(cd apps/desktop-ui && npx tsc --noEmit && npm test)` | exit 0；**2800 passed / 0 failed** |
| `cargo test -p cad-ui-core --lib --locked` | exit 0；**1129 passed / 1 ignored** |
| `cargo check --workspace --all-targets --locked` | exit 0 |
| `cargo fmt --all -- --check` | exit 0 |
| `npm run build` / `cargo build --locked -p app-linux --bin yacr --features tauri/custom-protocol` | exit 0 |
| `node scripts/autocad-ui-probe.cjs --theme dark` / `--theme light` | 均 **19/19 checks passed** |
| `node scripts/autocad-ui-os-probe.cjs --theme dark` / `--theme light` | 均 **9/9 checks passed**；`xvfb_left=0`/`ydotool_left=0` |
| Page Setup 对话框写入（execution JSON） | 通过，`error=null` |
| `check-i18n.py`（**5077 keys**）/ `check-file-size.py` / naming / architecture / command-docs / tauri-capabilities / fixture-manifest / capture-full / test-autocad-ui-baseline / `git diff --check` | 全部通过 |

边界：Page Setup 只编辑本构建 `PAGESETUP` 语法建模的纸张名称/宽高/比例/旋转（页边距、出图设备、打印样式表未建模，界面不伪造）；布局/纸张名必须是单 token（含空格布局名由 `PAGESETUP` 自身限制并显式提示）；截图为合成 DOM 事件经真实 WebView（非真实鼠标/键盘）；许可 AutoCAD 参考截图对照仍 **NOT RUN**；Wayland 原生/物理输入与 Windows/macOS/Android/iOS/Web 运行时仍 **NOT VERIFIED**。

## 51. 第四十九轮（2026-12-18）：UCS Manager（UCS 管理器）对话框

- **AutoCAD 风格 UCS 管理器（裸 `UCSMAN`）**：
  - 新增纯模型 `cad/ucs-manager.ts`：裸 `UCSMAN` 作为对话框选择器；带参数 `UCSMAN LIST/RESTORE/DELETE`
    与 `UCS SAVE/WORLD/...` 继续走参数命令；`ucsManagerRows` 读取 `cad_status.ucsNamed[]`（旧宿主
    缺省为空）；`ucsSaveCommand`/`ucsRestoreCommand`/`ucsDeleteCommand`/`ucsWorldCommand` 生成
    真实命令（保留带空格 UCS 名称）；`ucsNameErrorKey` 拒绝空名/引号/控制字符；`formatUcsVector`
    统一六位小数。
  - 新增 `components/UcsManagerDialog.tsx` + `ucs-manager.css`：两栏对话框，左侧命名 UCS 列表
    （当前徽标、恢复/删除/世界按钮、删除内联确认、当前 UCS 另存为输入），右侧只读当前/所选 UCS
    的原点与 X/Y/Z 轴；全部写入经 `shell.submitCommand` 发真实命令。
  - `commands/command-text.ts` 将 `UCS`/`UCSMAN` 列入大小写保留参数尾，保存名称不再被统一大写；
    `chrome/surfaces.ts`、`local-selectors.ts`、`App.tsx`、`ChromeSurfaces.tsx` 接线；
    `draw.kind.ucsman.hint` 更新为打开 UCS 管理器并保持会话/未持久化边界说明；中英新增
    `ucs_manager.*`，共 **5098 keys**。
  - **宿主状态投影**：`CadStatus.ucs_named`（`cad_status.ucsNamed[]`，可选、空时省略）与
    `CadNamedUcsStatus`（name/origin/xAxis/yAxis/zAxis）在 `snapshot/drawing_status.rs` 从
    `session.ucs.named()` 投影，非有限 basis 行跳过；前端 `cad-status-types.ts`/`shape.ts`/
    `parse.ts` 增加可选严格校验字段与 `ucsNamedOf`。
- **测试**：
  - Rust 新增 `ucs_arguments::ucs_named_projects_saved_rows_with_their_plane_basis`。
  - 前端新增 `test/ucs-manager.test.ts`（4 项）：裸/参数选择器、命令构建与名称校验、状态解析
    （旧宿主缺省/非法行拒绝）、对话框挂载与全部文案键。
- **实机证据**：
  - `ucs-manager-{dark,light}.png`：打开 `fixtures/dxf/qcad-examples/example01.dxf`，先
    `UCS Z 30`，裸 `UCSMAN` 打开对话框，保存当前为 `Wall Plane`（保留大小写），切到 World 后
    选择 `Wall Plane` 并恢复；列表与右侧显示 `Wall Plane` 当前、原点与旋转后的 X/Y 轴；
    `ucs-manager-execution.json`：`namedAfterSave=["Wall Plane"]`、
    `finalCurrent="Wall Plane"`、`selectedRow="Wall Plane"`、`error=null`。

### 第四十九轮验证（已运行）

| 命令 / 工具 | 结果 |
|---|---|
| `(cd apps/desktop-ui && npx tsc --noEmit && npm test)` | exit 0；**2804 passed / 0 failed** |
| `cargo test -p cad-ui-core --lib --locked` | exit 0；**1130 passed / 1 ignored** |
| `cargo check --workspace --all-targets --locked` | exit 0 |
| `cargo fmt --all -- --check` | exit 0 |
| `npm run build` / `cargo build --locked -p app-linux --bin yacr --features tauri/custom-protocol` | exit 0 |
| `node scripts/autocad-ui-probe.cjs --theme dark` / `--theme light` | 均 **19/19 checks passed** |
| `node scripts/autocad-ui-os-probe.cjs --theme dark` / `--theme light` | 均 **9/9 checks passed**；`xvfb_left=0`/`ydotool_left=0` |
| UCS Manager 保存/切换世界/恢复（execution JSON） | 通过，`error=null` |
| `check-i18n.py`（**5098 keys**）/ `check-file-size.py` / naming / architecture / command-docs / tauri-capabilities / fixture-manifest / capture-full / test-autocad-ui-baseline / `git diff --check` | 全部通过 |

边界：命名 UCS 表是会话状态，未持久化到 `.ymodel`（界面与提示明确说明）；不实现正交 UCS /
设置标签页；截图为合成 DOM 事件经真实 WebView（非真实鼠标/键盘）；许可 AutoCAD 参考截图对照仍
**NOT RUN**；Wayland 原生/物理输入与 Windows/macOS/Android/iOS/Web 运行时仍 **NOT VERIFIED**。

## 52. 第五十轮（2026-12-18）：Dimension Style Manager 覆盖全部已建模变量

- **补齐剩余 16 个 DIMSTYLE 变量**：
  - 宿主 `CadDimStyleStatus` 新增并投影：`textVerticalPosition`（DIMTVP）、
    `zeroSuppression`（DIMZIN）、`linearUnitFormat`（DIMLUNIT）、`decimalSeparator`
    （DIMDSEP）、`textJustification`（DIMJUST）、`textInsideHorizontal`（DIMTIH）、
    `textOutsideHorizontal`（DIMTOH）、`textFit`（DIMATFIT）、`textInsideExtensions`
    （DIMTIX）、`textOutsideFlowLine`（DIMTOFL）、`dimLineColor`（DIMCLRD）、
    `extLineColor`（DIMCLRE）、`textColor`（DIMCLRT）、`dimLineExtension`（DIMDLE）、
    `dimLineIncrement`（DIMDLI）、`continueMode`（DIMCONTINUEMODE）。
  - 前端 `CadDimStyleStatus` 将新字段设为可选（旧宿主缺省使用 `DimStyle::standard_metric`
    默认值），解析器对整数/i16 范围、有限数值与布尔类型严格校验。
  - `dimension-style.ts` 的 numeric 字段扩展至 21 个（新增 11 个），boolean 开关扩展至 9 个
    （新增 5 个）；`dimStyleDraft` / `dimStyleFieldErrorKey` / `dimStyleModifyPlan` 支持所有
    字段并正确使用旧宿主默认值比较；整数范围错误单独映射到 `dim_style.error.integer_range`。
  - `DimensionStyleDialog` 自动渲染全部 numeric 字段与开关，无需新增布局代码；对话框内容可滚动。
- **i18n**：中英各 +17 key（16 个新字段标签 + `dim_style.error.integer_range`），共 **5115 keys**。
- **测试**：`dimension-style.test.ts` 更新字段数量（21 numeric / 9 boolean）、全部新字段 modify
  计划、错误 key 与文案断言；Rust `dim_styles_project...` 断言新增字段投影与 JSON 序列化。
- **实机证据**：
  - `dimension-style-full-{dark,light}.png`：新建 `Detail` 后设置全部 33 个变量（含 DIMTVP=0.5、
    DIMZIN=4、DIMLUNIT=3、DIMDSEP=44、DIMJUST=2、DIMATFIT=2、DIMCLRD/RE/RT=1/2/3、
    DIMDLE=0.5、DIMDLI=5、DIMTIH=OFF、DIMTIX=ON、DIMCONTINUEMODE=OFF 等）并应用；
    `dimension-style-full-execution.json` 记录 `detail` 全部字段与 `error=null`。

### 第五十轮验证（已运行）

| 命令 / 工具 | 结果 |
|---|---|
| `(cd apps/desktop-ui && npx tsc --noEmit && npm test)` | exit 0；**2804 passed / 0 failed** |
| `cargo test -p cad-ui-core --lib --locked` | exit 0；**1130 passed / 1 ignored** |
| `cargo check --workspace --all-targets --locked` | exit 0 |
| `cargo fmt --all -- --check` | exit 0 |
| `npm run build` / `cargo build --locked -p app-linux --bin yacr --features tauri/custom-protocol` | exit 0 |
| `node scripts/autocad-ui-probe.cjs --theme dark` / `--theme light` | 均 **19/19 checks passed** |
| `node scripts/autocad-ui-os-probe.cjs --theme dark` / `--theme light` | 均 **9/9 checks passed**；`xvfb_left=0`/`ydotool_left=0` |
| Dimension Style Manager 全变量写入（execution JSON） | 通过，`error=null` |
| `check-i18n.py`（**5115 keys**）/ `check-file-size.py` / naming / architecture / command-docs / tauri-capabilities / fixture-manifest / capture-full / test-autocad-ui-baseline / `git diff --check` | 全部通过 |

边界：Dimension Style Manager 现已覆盖 `cad_db::DimStyle` 全部 33 个存储变量的编辑，但仍无
AutoCAD 的替代/比较/预览标签页；截图为合成 DOM 事件经真实 WebView（非真实鼠标/键盘）；许可
AutoCAD 参考截图对照仍 **NOT RUN**；Wayland 原生/物理输入与 Windows/macOS/Android/iOS/Web
运行时仍 **NOT VERIFIED**。

## 53. 第五十一轮（2026-12-18）：Edit Drawing Scales（SCALELISTEDIT）对话框

- **AutoCAD 风格比例列表对话框（裸 `SCALELISTEDIT`）**：
  - 新增纯模型 `cad/scale-list.ts`：裸 `SCALELISTEDIT` 为对话框选择器（`-SCALELISTEDIT`
    仍为命令行报告/写入形式），`scaleListRows`/`activeScaleStatus` 读取可选状态；本地校验
    与主机对齐（名称非空、单行、不区分大小写唯一、无未转义双引号；比例分量为普通正小数）；
    `scaleAddCommand`/`scaleRenameCommand`/`scaleDeleteCommand` 生成真实 `SCALELISTEDIT`
    命令并在名称含空格时加双引号，保留键入大小写。
  - 新增 `components/ScaleListDialog.tsx` + `scale-list.css`：两栏对话框，左侧 `ACAD_SCALELIST`
    行（名称、存储比例、`CANNOSCALE` 徽标）与 Add/Rename/Delete 行内表单（删除需确认），
    右侧只读所选比例与当前 `CANNOSCALE` 解析状态；含引号名称因键入语法无转义而禁用
    Rename/Delete 并明示；`RESET` 无默认模板，界面不提供伪造按钮，提示与真实命令边界一致。
  - 新增 `commands/argument-command-predicates.ts::isScaleListArgument`（精确镜像主机的
    quote tokenizer）并在 `ARGUMENT_COMMANDS` 注册 `SCALELISTEDIT`/`-SCALELISTEDIT`；
    `command-text.ts` 将两者列入大小写保留参数尾；`draw.kind.scalelistedit.hint` 与
    `draw.kind.dashscalelistedit.hint` 修正为当前真实能力（旧文案仍称“没有比例存储”）。
  - `chrome/surfaces.ts`、`local-selectors.ts`、`App.tsx`、`ChromeSurfaces.tsx` 接线；
    中英新增 `scale_list.*` 共 **5150 keys**。
- **宿主状态投影**：新增 `CadScaleStatus`/`CadActiveScaleStatus`（`cad_status.scales[]`、
  `cad_status.activeScale`，均为可选，空/未设时省略）并在 `drawing_status.rs` 从
  `database.scales()`（按 `ScaleId` 排序）与 `active_annotation_scale()` 投影；前端
  `cad-status-drawing.ts`/`shape.ts`/`parse.ts` 增加可选严格校验字段与 `scalesOf`/
  `activeScaleOf`。新增 Rust 投影测试与 `test/scale-list.test.ts`（5 项，含 admission 与
  quote grammar），并同步 3 个 `ARGUMENT_COMMANDS` 键序快照测试。
- **实机证据**：
  - `scale-list-{dark,light}.png`：打开 `fixtures/dxf/qcad-examples/example01.dxf`，裸
    `SCALELISTEDIT` 打开对话框；Add `Detail 1:20` → Rename `Detail 1:25` → Add
    `Temp 1:250` → Delete `Temp`，最终列表仅保留 `Detail 1:25`，右侧显示比例 `1:20` 与因子
    `0.05`；夹具无比例行时 `CANNOSCALE 1:1` 如实显示“不在比例表中”与表头值回退警告；
    `scale-list-execution.json` 记录 `initialScales=[]`、`afterAdd=["Detail 1:20"]`、
    `afterRename=["Detail 1:25"]`、`afterTemp=["Detail 1:25","Temp 1:250"]`、
    `finalScales=["Detail 1:25"]`、`activeScale={"name":"1:1","value":1,"named":false}`、
    `error=null`。

### 第五十一轮验证（已运行）

| 命令 / 工具 | 结果 |
|---|---|
| `(cd apps/desktop-ui && npx tsc --noEmit && npm test)` | exit 0；**2809 passed / 0 failed** |
| `cargo test -p cad-ui-core --lib --locked` | exit 0；**1131 passed / 1 ignored** |
| `cargo check --workspace --all-targets --locked` | exit 0 |
| `cargo fmt --all -- --check` | exit 0 |
| `npm run build` / `cargo build --locked -p app-linux --bin yacr --features tauri/custom-protocol` | exit 0 |
| `node scripts/autocad-ui-probe.cjs --theme dark` / `--theme light` | 均 **19/19 checks passed** |
| `node scripts/autocad-ui-os-probe.cjs --theme dark` / `--theme light` | 均 **9/9 checks passed**；`xvfb_left=0`/`ydotool_left=0` |
| Scale List 对话框 Add/Rename/Delete（execution JSON） | 通过，`error=null` |
| `check-i18n.py`（**5150 keys**）/ `check-file-size.py`（5711 files）/ naming / architecture / command-docs / tauri-capabilities / fixture-manifest / capture-full / test-autocad-ui-baseline / `git diff --check` | 全部通过 |

边界：`SCALELISTEDIT` 写入一修订且**没有撤销步**（`cad-history` 无 scale-row patch kind）；
`RESET` 未实现；含双引号的比例名（如 `1" = 1'-0"`）无法通过键入语法编辑；没有
“置为当前 CANNOSCALE”命令，对话框只读显示真实表头值；截图为合成 DOM 事件经真实 WebView
（非真实鼠标/键盘）；许可 AutoCAD 参考截图对照仍 **NOT RUN**；Wayland 原生/物理输入与
Windows/macOS/Android/iOS/Web 运行时仍 **NOT VERIFIED**。

## 54. 第五十二轮（2026-12-18）：Multiline Style（MLSTYLE）对话框

- **AutoCAD 风格多线样式对话框（裸 `MLSTYLE`）**：
  - 新增纯模型 `cad/multiline-style.ts`：裸 `MLSTYLE` 为对话框选择器；`MLSTYLE LIST` 与
    `MLSTYLE SET <name> <spacing>` 保持真实参数命令。本地校验与键入语法一致（名称非空、单行、
    无空格/控制字符、≤64 字符；新建时 16 项上限；更新已有名称不区分大小写合法；间距为普通正
    小数）；`multilineStyleSetCommand` 生成真实 `MLSTYLE SET` 命令。
  - 新增 `components/MultilineStyleDialog.tsx` + `ml-style.css`：两栏对话框，左侧当前会话
    MLSTYLE 列表（名称、间距、当前徽标与 n/16 计数）、`New...` 本地重置与创建/更新表单
    （样式名 + 间距 + Set current）；右侧只读所选样式与当前样式（说明 MLINE 默认使用当前
    样式间距）。不伪造 Delete/Rename/单元表/端头/线型等宿主未建模功能，提示明确说明 16 项上限、
    仅会话、不持久化到图纸，以及元素表/caps/joins/线型/DWG 记录 **NOT IMPLEMENTED**。
  - `chrome/surfaces.ts`、`local-selectors.ts`、`App.tsx`、`ChromeSurfaces.tsx` 接线；
    `command-text.ts` 将 `MLSTYLE` 列入大小写保留参数尾；`draw.kind.mlstyle.hint` 更新为打开
    对话框与读写边界；中英新增 `ml_style.*`，共 **5173 keys**。
- **宿主状态投影**：新增 `CadMultilineStyleStatus`（`cad_status.multilineStyles[]`，可选、空时
  省略）在 `drawing_status.rs` 从 `session.ml_styles.styles()` 与 `current_name()` 投影
  （仅在有文档时投影）；前端 `cad-status-drawing.ts`/`shape.ts`/`parse.ts` 增加可选严格校验
  字段与 `multilineStylesOf`。新增 Rust 投影测试
  `classic_status::multiline_styles_project_the_session_store_and_current_flag` 与
  `test/multiline-style.test.ts`（4 项）。
- **实机证据**：
  - `multiline-style-{dark,light}.png`：打开 `fixtures/dxf/qcad-examples/example01.dxf`，裸
    `MLSTYLE` 打开对话框；初始 `STANDARD`（间距 1，当前）→ 创建 `WallTrim` 间距 `2.5`
    并设为当前 → 以 `walltrim` 小写更新同名样式间距 `3`（保留存储拼写 `WallTrim` 且仍为当前）；
    列表、所选卡与当前卡一致显示。
  - `multiline-style-execution.json`：`initial=[STANDARD 1 current]`、
    `afterCreate=[STANDARD 1 false, WallTrim 2.5 true]`、
    `afterUpdate=[STANDARD 1 false, WallTrim 3 true]`、`formName="WallTrim"`、
    `formSpacing="3"`、`error=null`。

### 第五十二轮验证（已运行）

| 命令 / 工具 | 结果 |
|---|---|
| `(cd apps/desktop-ui && npx tsc --noEmit && npm test)` | exit 0；**2813 passed / 0 failed** |
| `cargo test -p cad-ui-core --lib --locked` | exit 0；**1132 passed / 1 ignored** |
| `cargo check --workspace --all-targets --locked` | exit 0 |
| `cargo fmt --all -- --check` | exit 0 |
| `npm run build` / `cargo build --locked -p app-linux --bin yacr --features tauri/custom-protocol` | exit 0 |
| `node scripts/autocad-ui-probe.cjs --theme dark` / `--theme light` | 均 **19/19 checks passed** |
| `node scripts/autocad-ui-os-probe.cjs --theme dark` / `--theme light` | light **9/9**；dark 首次运行 5/9（层已创建但 LAYER 面板未在探针时序内打开，环境性 flake），同命令重跑 **9/9**；`xvfb_left=0`/`ydotool_left=0` |
| Multiline Style 创建/更新/大小写保留（execution JSON） | 通过，`error=null` |
| `check-i18n.py`（**5173 keys**）/ `check-file-size.py`（5715 files）/ naming / architecture / command-docs / tauri-capabilities / fixture-manifest / capture-full / test-autocad-ui-baseline / `git diff --check` | 全部通过 |

边界：MLSTYLE 存储仅会话、上限 16、供 MLINE 默认间距使用，不写入图纸或 DWG；宿主未建模
元素表、caps/joins、线型与 DWG 样式记录，对话框不伪造这些控件；截图为合成 DOM 事件经真实
WebView（非真实鼠标/键盘）；许可 AutoCAD 参考截图对照仍 **NOT RUN**；Wayland 原生/物理输入
与 Windows/macOS/Android/iOS/Web 运行时仍 **NOT VERIFIED**。

## 55. 第五十三轮（2026-12-18）：Drawing Units（UNITS）对话框

- **AutoCAD 风格图形单位对话框（裸 `UNITS`）**：
  - 新增纯模型 `cad/units-dialog.ts`：裸 `UNITS` 为对话框选择器；`-UNITS`、`UNITS <unit>
    <precision>`、`UNITS LENGTH …`、`UNITS ANGLE …`、`UNITS ANGLE DIRECTION …` 保持真实参数
    命令。`unitsDraft` 从真实 `cad_status.units` 生成草稿；`unitsDialogPlan` 只把变更字段转换为
    稳定顺序的真实命令（`UNITS cm 2` → `UNITS LENGTH architectural` → `UNITS ANGLE dms 3` →
    `UNITS ANGLE DIRECTION other 45.5 CW`），无变更时不发命令；本地校验精度 0..8、Other 基准角
    有限小数、旧宿主缺 `lengthUnit` 时修改精度前必须选择单位。
  - 新增 `components/UnitsDialog.tsx` + `units-dialog.css`：Length 卡（图形单位、类型、精度）与
    Angle 卡（类型、精度、基准方向 + Other 角度、顺时针为正），`Reset` + `Apply` 与页脚 `Close`；
    `$INSUNITS` 插入缩放未建模、表头修订无撤销步均在提示中明示，不伪造未建模字段。
  - **补齐真实命令准入缺口**：`ARGUMENT_COMMANDS` 之前没有 `UNITS`/`-UNITS`，键入式
    `UNITS LENGTH/ANGLE/…` 在 chrome 准入会被拒绝；新增
    `argument-command-predicates.ts::isUnitsArgument` 镜像宿主语法并注册两拼写，更新 3 个
    `ARGUMENT_COMMANDS` 键序快照测试。`chrome/surfaces.ts`、`local-selectors.ts`、`App.tsx`、
    `ChromeSurfaces.tsx` 接线；修正过期的 `draw.kind.units(.hint)` / `draw.kind.dashunits(.hint)`
    （旧文案仍称只读报告、4 位小数固定、对话框未实现）；中英新增 `units_dialog.*`，共
    **5214 keys**。
- **宿主投影与诊断**：`CadUnits` 新增可选 `length_unit`（`cad_status.units.lengthUnit`，从
  `UnitContext.display` 的 `unit_token` 投影）；前端 `units-format.ts` 将 `lengthUnit` 设为
  可选严格校验字段以兼容旧宿主。更新 `app_extended_w9_reports.rs` 的模块/诊断文案（不再称
  “Units dialog 未实现”，保留 `$INSUNITS` NOT MODELED 边界）与 `units_display.rs` /
  `units.rs` 注释。新增 Rust 投影测试
  `utility_arguments::units_status_projects_declared_unit_with_length_and_angle_settings` 与
  `test/units-dialog.test.ts`（6 项，含本地语法/admission 镜像）。
- **实机证据**：
  - `units-dialog-{dark,light}.png`：打开 `fixtures/dxf/qcad-examples/example01.dxf`，裸
    `UNITS` 打开对话框；初始显示 `mm / decimal / 3 / decimal_degrees / 0 / east / 0 / CCW`；
    选择 `cm / architectural / 2`、`dms / 3`、`other 45.5` 并勾选顺时针后 Apply，四项设置
    全部写入并由 `cad_status` 读回。
  - `units-dialog-execution.json`：`initial.lengthUnit="mm"`、`initial.lengthPrecision=3` →
    `after={lengthUnit:"cm",lengthFormat:"architectural",lengthPrecision:2,
    angleFormat:"degrees_minutes_seconds",anglePrecision:3,angleBaseDegrees:45.5,
    angleClockwise:true}`，`form` 与最终状态一致，`error=null`。

### 第五十三轮验证（已运行）

| 命令 / 工具 | 结果 |
|---|---|
| `(cd apps/desktop-ui && npx tsc --noEmit && npm test)` | exit 0；**2819 passed / 0 failed** |
| `cargo test -p cad-ui-core --lib --locked` | exit 0；**1133 passed / 1 ignored** |
| `cargo test -p cad-app --lib units_ --locked` | exit 0；**7 passed / 0 failed** |
| `cargo check --workspace --all-targets --locked` | exit 0 |
| `cargo fmt --all -- --check` | exit 0 |
| `npm run build` / `cargo build --locked -p app-linux --bin yacr --features tauri/custom-protocol` | exit 0 |
| `node scripts/autocad-ui-probe.cjs --theme dark` / `--theme light` | 均 **19/19 checks passed** |
| `node scripts/autocad-ui-os-probe.cjs --theme dark` / `--theme light` | 均 **9/9 checks passed**；`xvfb_left=0`/`ydotool_left=0` |
| Drawing Units 对话框 Apply 四项写入（execution JSON） | 通过，`error=null` |
| `check-i18n.py`（**5214 keys**）/ `check-file-size.py`（5719 files）/ naming / architecture / command-docs / tauri-capabilities / fixture-manifest / capture-full / test-autocad-ui-baseline / `git diff --check` | 全部通过 |

边界：`$INSUNITS` 插入缩放（按源/目标单位缩放已插入图形）**NOT MODELED**；表头写入每字段
一个修订且无撤销步；对话框不提供 AutoCAD 的“方向”弹出罗盘与示例预览；截图为合成 DOM 事件经
真实 WebView（非真实鼠标/键盘）；许可 AutoCAD 参考截图对照仍 **NOT RUN**；Wayland 原生/物理
输入与 Windows/macOS/Android/iOS/Web 运行时仍 **NOT VERIFIED**。

## 56. 第五十四轮（2026-12-18）：Alias Editor（ALIASEDIT）对话框

- **AutoCAD 风格别名编辑器（裸 `ALIASEDIT`）**：
  - 新增纯模型 `cad/alias-editor.ts`：裸 `ALIASEDIT` 为对话框选择器；`ALIASEDIT LIST`、
    `ALIASEDIT ADD <alias> <target>`、`ALIASEDIT REMOVE <alias>` 保持真实命令。`aliasEditorRows`
    读取可选 `cad_status.runtimeAliases[]`；`aliasNameErrorKey` 本地镜像宿主规则（1..20 字符、
    ASCII 字母数字与 `-_?*+`、关键命令不可覆盖、运行时重名、与内置别名冲突）；
    `aliasTargetErrorKey` 校验目标非空/单行并结合已加载命令目录与内置别名做存在性检查；
    `aliasAddCommand`/`aliasRemoveCommand` 生成真实 `ALIASEDIT` 命令行。
  - 新增 `components/AliasEditorDialog.tsx` + `alias-editor.css`：两栏对话框，左侧 durable
    运行时别名列表（`别名 → 目标`）、`New...`、内联移除确认与添加表单；右侧所选别名详情与
    解析规则说明。提示明确：ADD/REMOVE 通过宿主首选项持久化、**从不读写 `acad.pgp`**、运行时
    别名优先于内置别名、内置别名只读、关键命令不可被别名覆盖。
  - `chrome/surfaces.ts`、`local-selectors.ts`、`App.tsx`、`ChromeSurfaces.tsx` 接线；
    更新过期的 `draw.kind.aliasedit.hint` 与宿主 `command_overrides.rs`/`argument-record-grammar`
    说明（不再称“无交互对话框”）；中英新增 `alias_editor.*`，共 **5241 keys**。
- **宿主状态投影**：新增 `CadRuntimeAliasStatus`（`cad_status.runtimeAliases[]`，可选、空时
  省略），在 `drawing_status.rs` 从 `CadSession::runtime_command_aliases()` 投影已验证的持久化
  运行时表；前端 `cad-status-types.ts`/`shape.ts`/`parse.ts` 增加可选严格校验字段与
  `runtimeAliasesOf`。新增 Rust 投影测试
  `classic_status::runtime_aliases_project_the_validated_runtime_table_into_cad_status` 与
  `test/alias-editor.test.ts`（4 项）。
- **实机证据**（使用独立临时配置目录 `/tmp/opencode/yacr-alias-{dark,light}-config`，不污染
  共享配置）：
  - `alias-editor-{dark,light}.png`：打开 `fixtures/dxf/qcad-examples/example01.dxf`，裸
    `ALIASEDIT` 打开对话框；Add `QA → FIT` → Add `QB → CIRCLE` → 选中 `QB` 移除，最终保留
    `QA → FIT`，列表与右侧所选卡一致显示。
  - `alias-editor-execution.json`：`initial=[]`、`afterAdd1=[{QA,FIT}]`、
    `afterAdd2=[{QA,FIT},{QB,CIRCLE}]`、`final=[{QA,FIT}]`、`selected="QA"`、
    `formAlias="QA"`、`formTarget="FIT"`、`error=null`。

### 第五十四轮验证（已运行）

| 命令 / 工具 | 结果 |
|---|---|
| `(cd apps/desktop-ui && npx tsc --noEmit && npm test)` | exit 0；**2823 passed / 0 failed** |
| `cargo test -p cad-ui-core --lib --locked` | exit 0；**1134 passed / 1 ignored** |
| `cargo check --workspace --all-targets --locked` | exit 0 |
| `cargo fmt --all -- --check` | exit 0 |
| `npm run build` / `cargo build --locked -p app-linux --bin yacr --features tauri/custom-protocol` | exit 0 |
| `node scripts/autocad-ui-probe.cjs --theme dark` / `--theme light` | 均 **19/19 checks passed** |
| `node scripts/autocad-ui-os-probe.cjs --theme dark` / `--theme light` | 均 **9/9 checks passed**；`xvfb_left=0`/`ydotool_left=0` |
| Alias Editor 添加/移除运行时别名（execution JSON） | 通过，`error=null` |
| `check-i18n.py`（**5241 keys**）/ `check-file-size.py`（5722 files）/ naming / architecture / command-docs / tauri-capabilities / fixture-manifest / capture-full / test-autocad-ui-baseline / `git diff --check` | 全部通过 |

边界：别名编辑器只管理宿主持久化的**运行时**别名行；内置别名表（含 acad.pgp 风格缩写）只读且
不明细列出，不读写 `acad.pgp`；目标存在性本地检查基于已加载命令目录与内置别名，语义最终以宿主
`ALIASEDIT` 为准；宿主拒绝不会在对话框内显示（与现有对话框同一模式）；截图为合成 DOM 事件经
真实 WebView（非真实鼠标/键盘）；许可 AutoCAD 参考截图对照仍 **NOT RUN**；Wayland 原生/物理
输入与 Windows/macOS/Android/iOS/Web 运行时仍 **NOT VERIFIED**。

## 57. 第五十五轮（2026-12-18）：System Variables（SYSVDLG）对话框

- **AutoCAD 风格系统变量对话框（裸 `SYSVDLG`）**：
  - 新增纯模型 `cad/system-variables.ts`：裸 `SYSVDLG` 为对话框选择器；`SYSVDLG <name>`、
    `SYSVDLG <name> <value>`、`SYSVDLG SAVE/RESTORE <file.json>` 保持真实参数命令。
    `systemVariableRows` 读取可选 `cad_status.systemVariables[]`；`filterSystemVariables`
    按名称/类型/值/缺失原因做本地筛选；`systemVariableValueErrorKey` 校验非空单行；
    `systemVariableSetCommand` 生成 `SYSVDLG <NAME> <value>`；`systemVariableWatchCommand`
    在 `SYSVARMONITOR ADD/REMOVE <NAME>` 间切换。
  - 新增 `components/SystemVariablesDialog.tsx` + `system-variables.css`：左侧已建模变量列表
    （名称、值/未存储、监控徽标、计数 17/17 与筛选框），右侧所选变量卡片（类型/值/缺失原因 +
    监视开关）与编辑卡片（新值 + 重置/应用）。提示明确仅 17 个封闭 SETVAR 变量、集合外
    **NOT IMPLEMENTED**、SAVE/RESTORE 仍是键入式 `.json` 命令（**never `.svf`**）、监视仅会话且
    无后台通知。
  - **补齐真实命令准入缺口**：`ARGUMENT_COMMANDS` 之前没有 `SYSVDLG`；新增
    `isSysvdlgArgument` 并注册 `SYSVDLG`（`<name> [<value…>]` 与 `SAVE|RESTORE <file.json>`，
    镜像宿主 token 形状），把 `SYSVDLG` 加入大小写保留参数尾（`.json` 路径不丢失大小写），
    同步 3 个 `ARGUMENT_COMMANDS` 键序快照测试。`chrome/surfaces.ts`、`local-selectors.ts`、
    `App.tsx`、`ChromeSurfaces.tsx` 接线；更新过期的 `draw.kind.sysvdlg(.hint)` /
    `draw.kind.sysvarmonitor(.hint)`；中英新增 `system_variables.*`，共 **5265 keys**。
- **宿主投影与诊断**：新增 `CadSystemVariableStatus`（`cad_status.systemVariables[]`，可选、
  无文档时省略）在 `drawing_status.rs` 从 `cad_app::modelled_system_variable` 与
  `SessionState::sysvar_monitor.contains` 投影（value/kind 或 absent 原因 + watched，二者不
  同时伪造）；前端 `cad-status-drawing.ts`/`shape.ts`/`parse.ts` 增加可选严格校验字段与
  `systemVariablesOf`。宿主 SYSVDLG 报告诊断从 `sysvdlg.dialog_not_implemented` 更新为
  `sysvdlg.chrome_dialog`（说明桌面 chrome 从裸 `SYSVDLG` 打开对话框），同步 `cad-app` 测试与
  `sysvdlg_dialog.rs` 注释。新增 Rust 投影测试与 `test/system-variables.test.ts`（4 项）。
- **实机证据**：
  - `system-variables-{dark,light}.png`：打开 `fixtures/dxf/qcad-examples/example01.dxf`，
    裸 `SYSVDLG` 打开对话框，17 行已建模变量；`PDMODE` 初始 `0`（integer，未监视）→ 输入 `3`
    并 Apply（`SYSVDLG PDMODE 3`）→ 点击监视（`SYSVARMONITOR ADD PDMODE`）；最终行与右侧卡显示
    `PDMODE = 3`、监控徽标与“取消监视”，`CVPORT` 行显示 `未存储`。
  - `system-variables-execution.json`：`rowCount=17`、`initialPdmode={value:"0",watched:false}`、
    `afterApplyPdmode={value:"3",watched:false}`、`afterWatchPdmode={value:"3",watched:true}`、
    `cvportAbsent=true`、`selected="PDMODE"`、`formValue="3"`、`watchedBadge=true`、`error=null`。

### 第五十五轮验证（已运行）

| 命令 / 工具 | 结果 |
|---|---|
| `(cd apps/desktop-ui && npx tsc --noEmit && npm test)` | exit 0；**2827 passed / 0 failed** |
| `cargo test -p cad-ui-core --lib --locked` | exit 0；**1135 passed / 1 ignored** |
| `cargo test -p cad-app --lib sysvar_dialog --locked` | exit 0；**6 passed / 0 failed** |
| `cargo check --workspace --all-targets --locked` | exit 0 |
| `cargo fmt --all -- --check` | exit 0 |
| `npm run build` / `cargo build --locked -p app-linux --bin yacr --features tauri/custom-protocol` | exit 0 |
| `node scripts/autocad-ui-probe.cjs --theme dark` / `--theme light` | 均 **19/19 checks passed** |
| `node scripts/autocad-ui-os-probe.cjs --theme dark` / `--theme light` | 均 **9/9 checks passed**；`xvfb_left=0`/`ydotool_left=0` |
| System Variables 编辑 PDMODE + 监视切换（execution JSON） | 通过，`error=null` |
| `check-i18n.py`（**5265 keys**）/ `check-file-size.py`（5725 files）/ naming / architecture / command-docs / tauri-capabilities / fixture-manifest / capture-full / test-autocad-ui-baseline / `git diff --check` | 全部通过 |

边界：仅编辑 `MODELLED_SYSTEM_VARIABLES` 的 17 个已建模变量；其它 AutoCAD 系统变量
**NOT IMPLEMENTED**；`SYSVDLG SAVE/RESTORE` 只有键入式 `.json` 路径（无文件对话框、无 `.svf`
编解码）；监视仅会话状态，仅在被查询时检测变化；宿主拒绝值范围不会在对话框内显示（沿用现有
对话框模式）；截图为合成 DOM 事件经真实 WebView（非真实鼠标/键盘）；许可 AutoCAD 参考截图
对照仍 **NOT RUN**；Wayland 原生/物理输入与 Windows/macOS/Android/iOS/Web 运行时仍
**NOT VERIFIED**。

## 58. 第五十六轮（2026-12-18）：Point Style（PTYPE）对话框

- **AutoCAD 风格点样式对话框（裸 `PTYPE`）**：
  - 新增纯模型 `cad/point-style.ts`：裸 `PTYPE` 为对话框选择器；`PTYPE <code> [size]`
    保持真实命令（`ARGUMENT_COMMANDS.PTYPE` 已有语法，无需改动键序）。`pointStyleState`
    从 `cad_status.systemVariables[]` 的 `PDMODE`/`PDSIZE` 读取真实值；`decodePointMode`/
    `encodePointMode` 处理基础位 0 点、1 无、2 加号、3 叉号、4 竖线与外围位 32 圆 / 64 方
    （96 两者），未知位/负值/基础位 >4 保持 `supported=false` 不静默替换；`pointStyleDraft`
    / `pointStyleDraftErrorKey` / `pointStyleDraftChanged` / `pointStyleCommand` 生成真实
    `PTYPE <mode> <size>`（默认 0、相对屏幕为负百分比、绝对单位为正值）。
  - 新增 `components/PointStyleDialog.tsx` + `point-style.css`：左侧基础样式 5 格、外围形状 4 格、
    大小模式（默认 / 相对屏幕 / 绝对单位）与数值输入；右侧 SVG 预览（按宿主解码形状绘制圆/
    方与基础线段）、当前/草稿 PDMODE/PDSIZE 与边界说明；提示明确 PDMODE 0 以小加号近似绘制、
    其它模式/位未实现并由渲染器报告、表头写入不支持撤销。
  - `chrome/surfaces.ts`、`local-selectors.ts`、`App.tsx`、`ChromeSurfaces.tsx` 接线；
    `draw.kind.ptype` 与 `.hint` 更新为打开对话框并保留未实现边界；中英新增 `point_style.*`，
    共 **5301 keys**。
- **测试**：新增 `test/point-style.test.ts`（4 项）：裸/参数选择器与 admission、20 种基础/外围
  组合往返与不支持模式、草稿映射/错误与命令生成、对话框挂载与全部文案键。未新增 Rust 投影
  （复用上一轮 `systemVariables` 投影）。
- **实机证据**：
  - `point-style-{dark,light}.png`：打开 `fixtures/dxf/qcad-examples/example01.dxf`，裸
    `PTYPE` 打开对话框，初始 `PDMODE=0 / PDSIZE=0`；选择 `cross` 基础 + `circle` 外围、
    `absolute` 大小模式输入 `2.5` 并 Apply；最终 `cad_status.systemVariables` 读回
    `PDMODE=35`、`PDSIZE=2.5`；预览与选中格显示圆内叉号。
  - `point-style-execution.json`：`initialMode="0"`、`initialSize="0"`、`afterMode="35"`、
    `afterSize="2.5"`、`selectedBase="cross"`、`selectedSurround="circle"`、
    `sizeMode="absolute"`、`sizeValue="2.5"`、`error=null`。

### 第五十六轮验证（已运行）

| 命令 / 工具 | 结果 |
|---|---|
| `(cd apps/desktop-ui && npx tsc --noEmit && npm test)` | exit 0；**2831 passed / 0 failed** |
| `cargo test -p cad-ui-core --lib --locked` | exit 0；**1135 passed / 1 ignored** |
| `cargo check --workspace --all-targets --locked` | exit 0 |
| `cargo fmt --all -- --check` | exit 0 |
| `npm run build` / `cargo build --locked -p app-linux --bin yacr --features tauri/custom-protocol` | exit 0 |
| `node scripts/autocad-ui-probe.cjs --theme dark` / `--theme light` | 均 **19/19 checks passed** |
| `node scripts/autocad-ui-os-probe.cjs --theme dark` / `--theme light` | 均 **9/9 checks passed**；`xvfb_left=0`/`ydotool_left=0` |
| Point Style 选择 cross+circle / 绝对 2.5（execution JSON） | 通过，`error=null` |
| `check-i18n.py`（**5301 keys**）/ `check-file-size.py`（5728 files）/ naming / architecture / command-docs / tauri-capabilities / fixture-manifest / capture-full / test-autocad-ui-baseline / `git diff --check` | 全部通过 |

边界：点样式仅影响显示、不修改 POINT 几何；`PDMODE 0` 由本构建 overlay 以小加号近似绘制
（非真实点）；基础位 >4、负 mode 或 `32/64` 以外的位未实现并由渲染器报告；PDMODE/PDSIZE 为表头
写入且不支持撤销；对话框不创建/缩放对象；截图为合成 DOM 事件经真实 WebView（非真实鼠标/键盘）；
许可 AutoCAD 参考截图对照仍 **NOT RUN**；Wayland 原生/物理输入与 Windows/macOS/Android/iOS/
Web 运行时仍 **NOT VERIFIED**。

## 59. 第五十七轮（2026-12-18）：System Variable Monitor（SYSVARMONITOR）界面

- **AutoCAD 风格系统变量监视界面（裸 `SYSVARMONITOR`）**：
  - 复用上一轮 `SystemVariablesDialog`，新增 `monitor` 属性：监视模式使用独立标题/提示与
    `data-testid="system-variable-monitor"`，并默认勾选新增的 **Watched only** 复选框
    （`#sysvar-watched-only`）；取消勾选可查看全部 17 个已建模变量。列表在监视模式下只显示
    `cad_status.systemVariables[]` 中 `watched=true` 的行，仍可编辑值（`SYSVDLG`）与取消监视
    （`SYSVARMONITOR REMOVE`）；无监视变量时显示明确空态。
  - 模型 `cad/system-variables.ts` 新增 `isSystemVariableMonitorDialogCommand`（裸
    `SYSVARMONITOR`）与 `watchedSystemVariableRows`；`SYSVARMONITOR ADD/REMOVE/LIST` 保持真实
    键入式命令。
  - `chrome/surfaces.ts` 新增独立 `systemVariableMonitor` surface 与
    `openSystemVariableMonitor`/`closeSystemVariableMonitor`；`local-selectors.ts`、`App.tsx`、
    `ChromeSurfaces.tsx` 接线；`draw.kind.sysvarmonitor` 标签/hint 更新为打开监视界面；中英新增
    `system_variable_monitor.*` 与 `system_variables.watched_only`，共 **5305 keys**。
- **测试**：`test/system-variables.test.ts` 新增裸 `SYSVARMONITOR` 选择器与 watched 过滤测试，
  并更新 surface/keys 断言（共 5 项）。无 Rust 改动，复用现有 `systemVariables` 投影。
- **实机证据**：
  - `system-variable-monitor-{dark,light}.png`：打开 `example01.dxf`，先键入
    `SYSVARMONITOR ADD PDMODE` 将 PDMODE 加入会话监视，再裸 `SYSVARMONITOR` 打开监视界面；
    “仅监视”默认勾选、列表仅 1 行 `PDMODE`（初始值 0、监控中）；编辑值为 3 并 Apply
    （`SYSVDLG PDMODE 3`），最终 `PDMODE=3`、`watched=true`。
  - `system-variable-monitor-execution.json`：`watchedOnlyChecked=true`、
    `initialVisibleRows=1`、`visibleRowNames=["PDMODE"]`、
    `initialPdmode={value:"0",watched:true}`、`afterPdmode={value:"3",watched:true}`、
    `formValue="3"`、`error=null`。

### 第五十七轮验证（已运行）

| 命令 / 工具 | 结果 |
|---|---|
| `(cd apps/desktop-ui && npx tsc --noEmit && npm test)` | exit 0；**2832 passed / 0 failed** |
| `cargo test -p cad-ui-core --lib --locked` | exit 0；**1135 passed / 1 ignored** |
| `cargo check --workspace --all-targets --locked` | exit 0 |
| `cargo fmt --all -- --check` | exit 0 |
| `npm run build` / `cargo build --locked -p app-linux --bin yacr --features tauri/custom-protocol` | exit 0 |
| `node scripts/autocad-ui-probe.cjs --theme dark` / `--theme light` | 均 **19/19 checks passed** |
| `node scripts/autocad-ui-os-probe.cjs --theme dark` / `--theme light` | 均 **9/9 checks passed**；`xvfb_left=0`/`ydotool_left=0` |
| Monitor 仅监视过滤 + PDMODE 编辑（execution JSON） | 通过，`error=null` |
| `check-i18n.py`（**5305 keys**）/ `check-file-size.py`（5731 files）/ naming / architecture / command-docs / tauri-capabilities / fixture-manifest / capture-full / test-autocad-ui-baseline / `git diff --check` | 全部通过 |

边界：监视仅会话状态，不持久化；没有后台通知，仅当宿主 `SYSVARMONITOR LIST` 被查询时检测
变化；监视界面把 `SYSVARMONITOR LIST` 保持为键入式命令，界面上不显示 expected snapshot 差异；
无 `SYSVARMONITOR` 文件对话框；截图为合成 DOM 事件经真实 WebView（非真实鼠标/键盘）；
许可 AutoCAD 参考截图对照仍 **NOT RUN**；Wayland 原生/物理输入与 Windows/macOS/Android/iOS/
Web 运行时仍 **NOT VERIFIED**。

## 60. 第五十八轮（2026-12-18）：Table Style（TABLESTYLE）编辑器

- **AutoCAD 风格表格样式对话框（裸 `TABLESTYLE`）**：
  - 新增纯模型 `cad/table-style.ts`：裸 `TABLESTYLE` 为对话框选择器；带字段命令保持真实
    `TABLESTYLE [<name>] [DESC <text>] [MARGIN <h> <v>] [ROW <KIND>] [HEIGHT <h>]
    [TEXTSTYLE <name>] [ALIGN <code>] [TITLE|HEADER <ON|OFF>]`。`tableStyleState` 读取新增
    可选 `cad_status.tableStyle`；`tableStyleDraft` 映射样式名称/说明/边距/标题与表头可见性，
    以及 Data/Title/Header 三组行值（Title/Header 当前链接到 Data 时取有效值并标记继承）；
    `tableStylePlan` 仅发变更字段，说明文本放在最后；修改样式名时按宿主语义从命名默认值开始，
    因此重发全部暴露字段以保留草稿；本地校验名称单 token、说明单行、边距非负、行高正数、
    文字样式单 token 与九种对齐代码，并明确拒绝清空已有说明（键入式 `DESC` 无法清空）。
  - 新增 `components/TableStyleDialog.tsx` + `table-style.css`：左侧样式名称/说明、水平/垂直
    单元格边距、标题/表头行可见性；右侧 Data/Title/Header 页签（文字高度、文字样式下拉、对齐
    九宫格代码）与边界说明（逐行 COLOR/FILL/BORDER/LINEWEIGHT 与双边框间距仍走键入式表单）。
    无唯一选中表格时显示明确提示；应用经真实 `TABLESTYLE` 命令写入选中的表格。
  - **补齐真实命令准入缺口**：`ARGUMENT_COMMANDS` 之前没有 `TABLESTYLE`；新增
    `argument-command-predicates.ts::isTableStyleArgument` 镜像宿主 token 形状并注册
    `TABLESTYLE`，把 `TABLESTYLE` 加入大小写保留参数尾（说明/名称保持大小写），同步 3 个
    `ARGUMENT_COMMANDS` 键序快照测试。`chrome/surfaces.ts`、`local-selectors.ts`、`App.tsx`、
    `ChromeSurfaces.tsx` 接线；`draw.kind.tablestyle` / `.hint` 更新为打开对话框并保留键入式
    字段说明；中英新增 `table_style.*`，共 **5344 keys**（同步修正渲染文案中易触发旧
    OFFSET/MIRROR 守卫的 “double-line” 措辞为 “double border spacing”）。
- **宿主状态投影**：新增 `CadTableStyleRowStatus` / `CadTableStyleStatus`，在
  `drawing_status.rs` 仅当恰好选中一个可直接寻址的 `SemanticGeometry::Table` 时，从该表格的
  `TableGeometry::style()` 投影 `table_id`、名称、说明、边距、data row、可选的 distinct
  title/header row、标题/表头抑制标志到 `cad_status.tableStyle`（可选，未选中时为 null/省略）；
  前端 `cad-status-drawing.ts`/`shape.ts`/`parse.ts` 增加严格可选校验与 `tableStyleOf`。新增
  Rust 投影/写入往返测试 `table_style_projects_the_selected_table_snapshot_and_tracks_tablestyle_writes`
  与 `test/table-style.test.ts`（5 项）。
- **实机证据**（`--no-open`，新建空白临时图，避免污染夹具）：
  - `table-style-{dark,light}.png`：`NEW` → `TABLE 3 3 20 8 0 0` → `SELECTALL` → 裸
    `TABLESTYLE` 打开对话框（上下文 Table 页签同时出现）；初始 `Standard` / 边距 `0.06/0.06`
    / Data 行高 `2.5`、`Standard`、`MC`；修改为 `Report`、说明 `Bill of materials`、边距
    `0.2/0.1`、隐藏标题行、Data 行高 `4.5`、对齐 `TC` 并 Apply；最终 `cad_status.tableStyle`
    逐项读回新值。
  - `table-style-execution.json`：`initialStyle` 与 `afterStyle` 全字段、表单回读
    `formName="Report"`、`formDescription="Bill of materials"`、`formHorizontal="0.2"`、
    `formVertical="0.1"`、`formHeight="4.5"`、`formAlignment="TC"`、`titleShown=false`、
    `error=null`。

### 第五十八轮验证（已运行）

| 命令 / 工具 | 结果 |
|---|---|
| `(cd apps/desktop-ui && npx tsc --noEmit && npm test)` | exit 0；**2837 passed / 0 failed** |
| `cargo test -p cad-ui-core --lib --locked` | exit 0；**1136 passed / 1 ignored** |
| `cargo check --workspace --all-targets --locked` | exit 0 |
| `cargo fmt --all -- --check` | exit 0 |
| `npm run build` / `cargo build --locked -p app-linux --bin yacr --features tauri/custom-protocol` | exit 0 |
| `node scripts/autocad-ui-probe.cjs --theme dark` / `--theme light` | 均 **19/19 checks passed** |
| `node scripts/autocad-ui-os-probe.cjs --theme dark` / `--theme light` | dark **9/9**；light 首次 5/9（layer 创建成功但 LAYER 面板未在探针时序内打开，环境性 flake），同命令重跑 **9/9**；`xvfb_left=0`/`ydotool_left=0` |
| Table Style 编辑并写回（execution JSON） | 通过，`error=null` |
| `check-i18n.py`（**5344 keys**）/ `check-file-size.py`（5731 files）/ naming / architecture / command-docs / tauri-capabilities / fixture-manifest / capture-full / test-autocad-ui-baseline / `git diff --check` | 全部通过 |

边界：表格样式在本构建是**每实体快照**（无图纸级 `ACAD_TABLESTYLE` 表），对话框只编辑前
一个直接选中 TABLE；逐行文字/填充颜色、边框颜色/线宽与双边框间距未在对话框暴露，仍由键入式
`TABLESTYLE` 写入；键入式 `DESC` 不能把已有说明清空，对话框明确拒绝并在改名时可回到默认空值；
含空格的文字样式名无法通过单 token 键入式地址选择；截图为合成 DOM 事件经真实 WebView（非真实
鼠标/键盘）；许可 AutoCAD 参考截图对照仍 **NOT RUN**；Wayland 原生/物理输入与
Windows/macOS/Android/iOS/Web 运行时仍 **NOT VERIFIED**。

## 61. 第五十九轮（2026-12-18）：按 AutoCAD 2024 官方文档对齐图层管理器头部/状态行

- **官方 2024 参考**：查阅 Autodesk AutoCAD 2024 Help 官方文档：
  - 《Layer Properties Manager》`https://help.autodesk.com/cloudhelp/2024/ENU/AutoCAD-Core/files/GUID-B297EBD9-D68C-47E1-87CE-1B3798496599.htm`
    与其官方 511×294 截图（`GUID-8DFB9596-AD14-49C6-8D12-2BFB704073FB.png`）；
  - 《About the Ribbon》`https://help.autodesk.com/cloudhelp/2024/ENU/AutoCAD-Core/files/GUID-D20EF1D7-4135-48A7-B68E-65BF3BFF3D70.htm`
    与层级面板/上下文页签官方截图；
  - 《Manage and Customize Your Workspace》`https://help.autodesk.com/cloudhelp/2024/ENU/AutoCAD-DidYouKnow/files/GUID-1D87D5C3-21BC-499E-A560-79592348D47E.htm`。
  官方截图仅保存在仓库外 `/tmp/opencode/autocad-2024-ref/` 作对照，**未提交**进仓库。
- **按官方图层管理器截图修正的布局元素**：
  - 在图层面板工具条上方增加 `Current layer: <name>`（`layers.current_layer` +
    `data-testid="layers-current-layer"`），读取宿主真实 `current` 图层名，未读到时显示 `—`。
  - 在图层面板底部增加状态行（`layers.status_line` + `data-testid="layers-statusline"`）：
    `{filter}: {shown} layers displayed of {total} total layers`，使用当前搜索/状态过滤后的
    显示行数与宿主总行数，例如 `All layers: 7 layers displayed of 7 total layers`。
  - `LayersPaletteTools.tsx` 增加 `currentLayer` 属性；`LayersPalette.tsx` 从 `state.layers`
    计算 `currentLayer` 并传入，状态行调用 `layerFilterLabelKey(stateFilter)`；`layers-palette.css`
    增加 `.layers__current-line` 与 `.layers__statusline` 样式，继续复用 chrome tokens。
  - 中英新增 `layers.current_layer` / `layers.status_line`（共 **5346 keys**），并更新
    `test/layer-palette-copy.test.ts` 断言。
- **验证（按用户要求降低重复探针开销）**：本轮只改图层面板内部布局/文案，未改 Ribbon/命令栏/
  输入路由，**不**重复运行 DOM 19 项 / OS 9 项探针；仅运行 tsc、全量前端单测、生产构建与静态门禁：
  - `(cd apps/desktop-ui && npx tsc --noEmit && npm test)` → **2837 passed / 0 failed**
  - `npm run build` → exit 0
  - `check-i18n.py`（**5346 keys**）/ `check-file-size.py`（5734 files）/ naming / architecture /
    command-docs / tauri-capabilities / fixture-manifest / capture-full / test-autocad-ui-baseline /
    `git diff --check` → 全部通过
  - DOM/OS 实机探针、Rust 编译/测试：本轮 **NOT RUN**（未改 Rust 或主壳输入路径）
- 边界：官方 2024 截图仅辅助确认 `Current layer` 与底部计数行的存在和措辞；未做许可本地
  AutoCAD 截图逐像素 baseline 对照（仍 **NOT RUN**）。

## 62. 第六十轮（2026-12-18）：按 AutoCAD 2024 官方特性面板/图层管理器截图补 Invert filter 与分组箭头

- **官方 2024 参考**（截图仅保存在仓库外 `/tmp/opencode/autocad-2024-ref/`，未提交）：
  - 《About Object Properties Tools》
    `https://help.autodesk.com/cloudhelp/2024/ENU/AutoCAD-Core/files/GUID-81585857-F1B1-44F4-B7D0-B707386CA721.htm`
    与官方 Properties 面板截图 `GUID-4356BFAA-1D9B-44EA-A4D3-7E7931C75CD1.png`（350×582）：
    分组条为 Title Case（“General / 3D Visualization / Plot style / View / Misc”），折叠箭头在
    分组条最右侧；
  - 《Layer Properties Manager》官方截图 `GUID-8DFB9596-AD14-49C6-8D12-2BFB704073FB.png`：
    过滤器区域底部有 “Invert filter” 复选框，状态行为
    “All: n layers displayed of m total layers”。
- **特性面板分组条（`PropertiesPalette.tsx` / `properties-palette.css`）**：
  - 折叠箭头移到分组条最右侧（标签在前、箭头在后），保持真实 `button` + `aria-expanded`
    展开/折叠与本地草稿保留不变；
  - 去掉分组条 `text-transform: uppercase` 与字距，英文目录标签按 AutoCAD 2024 的 Title Case
    显示（`Entity / Geometry / Text / Display / BIM / Parameters`）；字号 11px、22px 带高、
    左右 8/6px 内边距与既有 chrome tokens 不变。
  - `test/properties.test.ts` 增加契约：标签在箭头之前、分组条规则无 uppercase、英文分组名
    Title Case。
- **图层管理器 “Invert filter”（`layer-filter.ts` / `LayersPalette.tsx` /
  `LayersPaletteTools.tsx` / `layers-palette.css`）**：
  - 新增纯函数 `invertLayerRows(all, shown)`：按图层名取补集，保持宿主原始顺序、不修改输入；
    与全部过滤拼成 `search → state filter → invert → sort` 的本地视图管线，不改图形、零 IPC。
  - 工具条新增真实 checkbox `layers__invert-box`（标签 `反转过滤器 / Invert filter`，附 title
    提示说明仅本地视图）；中英新增 `layers.filter.invert` 与 `layers.filter.invert_hint`
    （共 **5348 keys**）。`test/layer-filter.test.ts` 增加补集/空集/不修改输入/源码接线测试，
    并同步两处排序管线源码断言。
- **验证（本轮触及图层管理器与属性框两条核心表面，按策略运行探针）**：
  - `(cd apps/desktop-ui && npx tsc --noEmit && npm test)` → **2838 passed / 0 failed**
  - `npm run build` → exit 0；`cargo build --locked -p app-linux --bin yacr --features tauri/custom-protocol` → exit 0
  - `node scripts/autocad-ui-probe.cjs --theme dark` / `--theme light` → 均 **19/19 checks passed**
  - `node scripts/autocad-ui-os-probe.cjs --theme dark` / `--theme light` → 均 **9/9 checks passed**（Xvfb + X11 XTEST）
  - `check-i18n.py`（**5348 keys**）/ `check-file-size.py`（5734 files）/ naming / architecture /
    command-docs / tauri-capabilities / fixture-manifest / capture-full / test-autocad-ui-baseline /
    `git diff --check` → 全部通过。
  - 聚焦截图（`scripts/capture-full.sh`，真实 Linux native-below WebKit snapshot + CAD 合成，
    暗/浅主题，`docs/evidence/` 本地不提交）：
    - `r60-layers-{dark,light}.png`：读回 `currentLayer="0"`、`statusLine="全部图层：显示 1 个图层，共 1 个图层"`、`invertCheckbox=true/false`；
    - `r60-properties-{dark,light}.png`：SELECTALL → PROPERTIES，三组标签均 `labelBeforeChevron=true` 且 `textTransform="none"`。
- 边界：官方截图仅用于确定控件存在/措辞与箭头位置；未做许可本地 AutoCAD 截图逐像素 baseline
  对照（仍 **NOT RUN**）；OS 探针为 Xvfb + X11 XTEST 虚拟显示输入，不是物理设备或 Wayland 合成器；
  Windows/macOS/Android/iOS/Web 运行时仍 **NOT VERIFIED**。

## 63. 第六十一轮（2026-12-18）：AutoCAD 2024 官方通配符语法与图层管理器 Refresh 按钮

- **官方 2024 参考**：Autodesk AutoCAD 2024 Help《Layer Properties Manager》
  `https://help.autodesk.com/cloudhelp/2024/ENU/AutoCAD-Core/files/GUID-B297EBD9-D68C-47E1-87CE-1B3798496599.htm`
  的 “Search for Layer” 通配符表与 “Miscellaneous Tools → Refresh” 说明。
- **官方通配符语法（`layers/layers-model.ts`）**：
  - `layerNamePattern` 由仅 `*`/`?` 扩展为官方 2024 表列出的完整集合：
    `#` 数字、`@` 字母、`.` 非字母数字、`*` 任意串、`?` 单字符、前导 `~` 取反、
    `[ ]` 字符集、`[~ ]` 取反字符集、`[A-G]` 范围、`` ` `` 转义下一字符；
    其余字符保持字面量，正则元字符仍按字面量转义；无通配符时保持原有不区分大小写子串搜索，
    空输入保持返回原数组不拷贝。
  - 行为变更以官方文档为准：`layer[1]` 现在按字符集匹配（只匹配 `layer1`），字面量
    `layer[1]` 需写作 `` layer`[1`] ``；测试 `test/layer-search-wildcard.test.ts` 更新并新增
    10 组覆盖 `# @ . ~ [ ] \`` 的断言。
  - `layers.search_hint` 中英文同步列出完整通配符说明。
- **Refresh 按钮（`LayersPaletteTools.tsx` / `LayersPalette.tsx` / `layers-palette.css`）**：
  - 工具条在 Layer States Manager 旁新增真实图标按钮（`refresh` 图标、
    `aria-label=layers.refresh`、title=`layers.refresh_hint`、`disabled={busy}`），点击调用
    `store.load()` 重新读取宿主图层表与状态；不伪造“刷新成功”文案，不改变任何行/写入逻辑。
  - 中英新增 `layers.refresh` / `layers.refresh_hint`（共 **5350 keys**）；
    `test/layer-palette-copy.test.ts` 校验按钮类名、真实 `store.load()` 接线与双语 key。
- **验证（触及图层面板，按策略运行探针）**：
  - `(cd apps/desktop-ui && npx tsc --noEmit && npm test)` → **2839 passed / 0 failed**
  - `npm run build` → exit 0；`cargo build --locked -p app-linux --bin yacr --features tauri/custom-protocol` → exit 0
  - `node scripts/autocad-ui-probe.cjs --theme dark` / `--theme light` → 均 **19/19 checks passed**
  - `node scripts/autocad-ui-os-probe.cjs --theme dark` / `--theme light` → 均 **9/9 checks passed**（Xvfb + X11 XTEST，无遗留进程）
  - `check-i18n.py`（**5350 keys**）/ `check-file-size.py`（5734 files）/ naming / architecture /
    command-docs / tauri-capabilities / fixture-manifest / capture-full / test-autocad-ui-baseline /
    `git diff --check` → 全部通过。
  - 聚焦截图 `r61-layers-dark.png`（`scripts/capture-full.sh`，暗色，`docs/evidence/` 本地不提交）：
    工具条依次可见 新建图层、图层状态管理器、Refresh 图标、状态过滤、反转过滤器、搜索，
    读回 `paletteOpen=true`、`currentLayer="0"`、`statusLine="全部图层：显示 1 个图层，共 1 个图层"`。
- 边界：未取得本机许可 AutoCAD 2024 截屏，`scripts/autocad-ui-baseline.py --reference --reference-spec`
  逐像素比较仍 **NOT RUN**；官方 Help 文本仅作为语法/控件依据；OS 探针为 Xvfb + X11 XTEST 虚拟显示；
  其它载体运行时 **NOT VERIFIED**。

## 64. 第六十二轮（2026-12-18）：图层宿主 usage 投影与官方 “All Used Layers” 过滤器

- **官方依据**：AutoCAD 2024 Help《Layer Properties Manager》的 Filters List 预定义过滤器
  “All Used Layers — Lists all the layers that contain objects”
  （`https://help.autodesk.com/cloudhelp/2024/ENU/AutoCAD-Core/files/GUID-B297EBD9-D68C-47E1-87CE-1B3798496599.html`）。
- **宿主真实数据投影（Rust）**：
  - `CadLayer` 新增 `used: bool`（camelCase `used`），由 `CadSession::layers` 从数据库自身的
    `drawing.entities()` 收集实际 `LayerId` 集合后按行投影；不由 `visible`/`off`/`frozen` 推断。
    模型、图纸空间与块定义实体都计入（与既有 `STATUS status.layer_usage` 同源事实，不新增第二套
    统计口径）。
  - `crates/cad-desktop-shell/tests/layer_commands.rs` 的序列化契约加入 `used` 字段；
    `tests_layers/fresh_session.rs` 断言 Demo 图形的 `WALLS` 行 `used=true`（实际承载房间轮廓实体）。
- **前端模型与过滤器**：
  - `LayerRow` 增加可选 `used?: boolean`（旧宿主缺省 → `false`，不伪装）；`parseLayersAnswer`
    将 `fields.used === true` 归一化为布尔；wire 注释同步。
  - `LayerFilterKey` / `LAYER_FILTER_KEYS` 增加 `used`（紧随 `all`），
    `matchesLayerFilter(row, 'used')` 只读取宿主投影 `row.used === true`；工具条状态过滤下拉
    新增 `已使用的图层 / All used layers`。中英新增 `layers.filter.used`（共 **5351 keys**）。
  - 测试：`test/layer-filter.test.ts` 更新键序并验证 `used` 只按投影选择、同时拒绝把可见但
    未使用的层或未报告 used 的旧行算进去；`test/layers-wire.test.ts`/`test/layers.test.ts`
    更新行归一化期望并断言 `used: true` 透传。
- **验证（触及图层宿主投影与面板，运行对应 Rust/前端/探针）**：
  - `cargo test -p cad-ui-core --lib layers --locked` → **27 passed / 0 failed**
  - `cargo test -p cad-desktop-shell --test layer_commands --locked` → **12 passed / 0 failed**
  - `cargo fmt --all -- --check` → exit 0
  - `(cd apps/desktop-ui && npx tsc --noEmit && npm test)` → **2840 passed / 0 failed**
  - `npm run build` → exit 0；`cargo build --locked -p app-linux --bin yacr --features tauri/custom-protocol` → exit 0
  - `node scripts/autocad-ui-probe.cjs --theme dark` / `--theme light` → 均 **19/19 checks passed**
  - `node scripts/autocad-ui-os-probe.cjs --theme dark` / `--theme light` → 均 **9/9 checks passed**（Xvfb + X11 XTEST，无遗留进程）
  - `check-i18n.py`（**5351 keys**）/ `check-file-size.py`（5734 files）/ naming / architecture /
    command-docs / tauri-capabilities / fixture-manifest / capture-full / test-autocad-ui-baseline /
    `git diff --check` → 全部通过。
  - 聚焦截图 `r62-layers-used-{dark,light}.png`（`scripts/capture-full.sh`，`docs/evidence/` 本地
    不提交）：选中 `已使用的图层` 后读回选项顺序 `all, used, on, off, frozen, locked, overridden`、
    `selectValue="used"`、宿主行 `0` `used=true`、显示行 `["0"]`、状态行
    `已使用的图层：显示 1 个图层，共 1 个图层`。
- 边界：`synthetic-four-lines.dwg` 夹具只有 1 个图层，过滤后的视觉计数为 1/1；多图层
  used/unused 组合由 Rust 投影测试与纯函数测试覆盖。许可 AutoCAD 截图逐像素对比仍 **NOT RUN**
  （仓库外无用户提供截图）；OS 探针为 Xvfb + X11 XTEST 虚拟显示；其它载体运行时 **NOT VERIFIED**。

## 65. 第六十三轮（2026-12-18）：属性框无选择态显示真实当前属性（COLOR + 当前图层）

- **官方依据**：AutoCAD 2024 Help《About Object Properties Tools》
  （`https://help.autodesk.com/cloudhelp/2024/ENU/AutoCAD-Core/files/GUID-81585857-F1B1-44F4-B7D0-B707386CA721.htm`）
  的 “Use the Properties Palette”：无选择时应显示并可修改新对象将继承的当前属性；以及官方
  350×582 Properties 面板截图中的 “No selection” 态。
- **宿主状态投影（Rust，additive）**：
  - `cad_status` 新增可选 `currentProperties: { colorAci }`（`CadCurrentProperties`，
    `skip_serializing_if = "Option::is_none"`）：仅在有文档时投影
    `drafting_extras.current_color()`（`COLOR` 会话令牌：`0` ByBlock / `1..=255` ACI /
    `256` ByLayer）；无文档/旧宿主缺省。`assemble_status`、`unsupported_status`、`shell` 测试
    构造与 `CadStatus` 字段同步；`session::mod`/`status` 导出新类型。
  - Rust 测试扩展 `color_command_stores_the_one_token_and_bare_color_still_reports`，验证
    `snapshot().current_properties.color_aci` 随 `COLOR 1` 从 256 变为 1；未虚构线型/线宽/透明度。
- **前端属性框无选择态（`PropertiesPalette.tsx` / `current-properties.ts` / CSS / i18n）**：
  - 新增纯模型 `properties/current-properties.ts`：`currentColorValue`（`aci:N`）、
    `currentColorLabel`（ByLayer/ByBlock/颜色索引/未报告）、`currentColorCommand`（选择器结果 →
    仅本构建支持的 `COLOR <0..256|ByLayer|ByBlock>`，其他返回 `null` 不发送）、
    `currentLayerName`（共享图层 store 的 current/active）。
  - 当 `view.kind === 'empty' && !quick` 且宿主报告 `currentProperties` 时，属性框显示
    “常规 / General” 可折叠分组：
    - **图层** 行：真实 `<select>` 列出共享图层 store 的宿主行，切换调用
      `layersStore.setActive(name)`（`cad_set_active_layer`）；空/忙碌时禁用。
    - **颜色** 行：共享 `ColorField` + `ColorChooser`（仅 ACI 1..=255 网格与 ByLayer/ByBlock，
      不含真彩色输入），选择后经 `shell.submitCommand('COLOR …')` 走真实命令漏斗；标签与色块
      来自宿主投影。
    - 边界提示 `properties.current.hint` 明示：本构建仅保存会话颜色令牌与当前图层；线型、线宽、
      透明度尚无会话令牌，因此不显示（不以 ByLayer 伪造）。
    - 图层变更拒绝沿用共享错误行 `layers.write_failed`；颜色命令拒绝由真实宿主状态呈现。
  - 中英新增 `properties.group.general`、`properties.current.unknown`、
    `properties.current.hint`（共 **5354 keys**）；`cad-status-types/shape/parse` 增加可选
    `currentProperties` 校验（存在时必须为整数 `colorAci` 0..=256，缺省容忍）。
  - 新增 `test/current-properties.test.ts`（3 项：block 校验/容忍、纯函数与 COLOR 语法、组件
    真实接线与双语 key）；`test/properties.test.ts` 的 row 切片改为从 `{open ? (` 之后查找
    `</dl>`（新的无选择分组在其前含一个 `<dl>`）。
- **验证（触及属性框与 `cad_status` 投影）**：
  - `(cd apps/desktop-ui && npx tsc --noEmit && npm test)` → **2843 passed / 0 failed**
  - `cargo test -p cad-ui-core --lib --locked` → **1136 passed / 1 ignored**
  - `cargo check --workspace --all-targets --locked` → exit 0；`cargo fmt --all -- --check` → exit 0
  - `npm run build` → exit 0；`cargo build --locked -p app-linux --bin yacr --features tauri/custom-protocol` → exit 0
  - `node scripts/autocad-ui-probe.cjs --theme dark` / `--theme light` → 均 **19/19 checks passed**
  - `node scripts/autocad-ui-os-probe.cjs --theme dark` / `--theme light` → 均 **9/9 checks passed**（Xvfb + X11 XTEST，无遗留进程）
  - `check-i18n.py`（**5354 keys**）/ `check-file-size.py`（5734 files）/ naming / architecture /
    command-docs / tauri-capabilities / fixture-manifest / capture-full / test-autocad-ui-baseline /
    `git diff --check` → 全部通过。
  - 聚焦截图 `r63-current-properties-{dark,light}.png`（`scripts/capture-full.sh` + `example01.dxf`，
    `docs/evidence/` 本地不提交）：无选择打开 `PROPERTIES` 后读回
    `section=true`、`layerValue="0"`、`layerOptionCount=8`、`colorLabel="ByLayer"`、
    `currentProperties={colorAci:256}`；键入 `COLOR 3` 后标签变为 `颜色索引 3`、`aci=3`；
    图层下拉选 `contour` 后宿主 `cad_layers.active="contour"` 且 select 值 `"contour"`。
- 边界：本构建的当前属性仅颜色令牌与当前图层被宿主保存/可编辑；线型/线宽/透明度无会话令牌，
  表单明确不显示；`ColorChooser` 不含真彩色输入（`COLOR` 只接受 0..=256/BY*）。许可 AutoCAD
  截图逐像素对比仍 **NOT RUN**（仓库外无用户提供截图）；OS 探针为 Xvfb + X11 XTEST 虚拟显示；
  其它载体运行时 **NOT VERIFIED**。

## 66. 第六十四轮（2026-12-18）：Ribbon Home > Properties 当前颜色下拉控件

- **官方依据**：AutoCAD 2024 Help《About Object Properties Tools》
  （`https://help.autodesk.com/cloudhelp/2024/ENU/AutoCAD-Core/files/GUID-81585857-F1B1-44F4-B7D0-B707386CA721.htm`）
  “Use the Properties Panel on the Ribbon”：Home 选项板的 Properties 面板显示并修改当前
  `layer / color / lineweight / linetype` 下拉；官方截图
  `GUID-8AD69F53-7F5A-4F13-98CE-F63EE79DC20E.png` 中 Properties 面板左侧为颜色等下拉。
- **改动（`ribbon/gallery.ts`、`ribbon/panel-items.ts`、`Ribbon.tsx`、新增
  `components/RibbonCurrentColor.tsx`、`style.css`、i18n）**：
  - `RibbonGalleryKind` 增加 `currentColor`，新增 `CURRENT_COLOR_GALLERY` 并挂到
    `HOME_PROPERTIES_PANEL.gallery`；`RibbonPanelView` 在 Properties 面板头部条件渲染
    `<RibbonCurrentColor />`。
  - 新组件读取真实宿主 `cad_status.currentProperties.colorAci`：无文档/旧宿主无该块时
    **不渲染**（不显示伪造 ByLayer）；渲染时触发按钮显示 12px 色块（符号值用斜纹）、本地化
    颜色标签（ByLayer/ByBlock/颜色索引 N）与 chevron，尺寸与图层 gallery 同 26px 高、
    132px 宽，复用 chrome tokens。
  - 点击触发按钮把共享 `ColorChooser` portal 到 viewport：仅提供 ByLayer/ByBlock 与
    ACI 1..=255 网格（无 `custom` 自由输入，避免 `COLOR` 语法拒绝的输入）；选择后经
    `currentColorCommand` 生成 `COLOR <0..256|ByLayer|ByBlock>` 并调用
    `shell.submitCommand` 走真实命令漏斗，关闭后焦点归还触发按钮；`Escape`/外部点击由
    `ColorChooser` 既有规则关闭。
  - 中英新增 `ribbon.current_color` / `ribbon.current_color.hint`（共 **5356 keys**）。
  - 测试：新增 `test/ribbon-current-color.test.ts`（描述符挂在 HOME_PROPERTIES_PANEL、
    `aci === null` 不渲染、真实 `shell.submitCommand`、无 `custom=`/无 `invoke(`、共享
    ColorChooser、CSS 尺寸契约）；`test/ribbon-layer-gallery.test.ts` 的 gallery 载体列表
    更新为 `current-color-gallery` / `layer-gallery` / `visual-style-gallery`。
- **验证**：
  - `(cd apps/desktop-ui && npx tsc --noEmit && npm test)` → **2845 passed / 0 failed**
  - `npm run build` → exit 0；`cargo build --locked -p app-linux --bin yacr --features tauri/custom-protocol` → exit 0
  - `node scripts/autocad-ui-probe.cjs --theme dark` / `--theme light` → 均 **19/19 checks passed**
  - `node scripts/autocad-ui-os-probe.cjs --theme dark` / `--theme light` → 均 **9/9 checks passed**（Xvfb + X11 XTEST，无遗留进程）
  - `check-i18n.py`（**5356 keys**）/ `check-file-size.py`（5736 files）/ naming / architecture /
    command-docs / tauri-capabilities / fixture-manifest / capture-full / test-autocad-ui-baseline /
    `git diff --check` → 全部通过
  - 本机 Rust 单元测试：本轮未改 Rust 源码，**NOT RUN**（仅 `cargo build` 重建嵌入前端）。
  - 聚焦截图 `r64-ribbon-color-{dark,light}.png`（`example01.dxf`，本地不提交）读回：
    `triggerPresent=true`、初始 `ByLayer`/`currentProperties.colorAci=256`；点击触发后
    `chooserOpen=true`、`chooserSymbols=2`、`swatchCount=255`；点击第 3 个色块（`颜色索引 3`）
    后 `afterLabel="颜色索引 3"`、`afterAci=3`、`chooserClosed=true`，Ribbon 右侧出现真实溢出
    滚动 cue（添加控件后面板条仍可滚动访问）。
- 边界：仅颜色当前令牌由宿主保存/可编辑，因此 Properties 面板只增加颜色下拉；线型/线宽/透明度
  尚无会话令牌，未绘制伪控件（已在属性面板 no-selection 分组提示中说明）。许可 AutoCAD 截图
  逐像素对比仍 **NOT RUN**；OS 探针为 Xvfb + X11 XTEST 虚拟显示；移动端 Ribbon drawer 不渲染
  桌面 gallery（与既有图层 gallery 一致）；其它载体运行时 **NOT VERIFIED**。

## 67. 第六十五轮（2026-12-18）：图层管理器列标签右键菜单（Column Names / Restore Defaults）

- **官方依据**：AutoCAD 2024 Help《Layer Properties Manager》的 “Column Label Shortcut Menu”
  （`https://help.autodesk.com/cloudhelp/2024/ENU/AutoCAD-Core/files/GUID-B297EBD9-D68C-47E1-87CE-1B3798496599.htm`）：
  “Column Names — Lists all columns by name. A check mark indicates that the column is included in
  the display. Click a column name to display or hide the column.” 与
  “Restore All Columns to Defaults”。
- **改动（新增 `layers/layer-columns.ts`；`LayersPalette.tsx` / `layers-palette.css` / i18n）**：
  - 纯模型 `layer-columns.ts`：`LAYER_COLUMNS`（status/name/visibility/freeze/lock/color/
    linetype/lineweight/transparency/plot 及其默认宽度，匹配 `.layers__body` 的 CSS
    `--layers-grid`）、`DEFAULT_LAYER_COLUMN_VISIBILITY`、`toggleLayerColumn`（不修改输入）、
    `layerGridTemplate`（隐藏列时去掉对应轨道，固定追加 56px actions 轨道）、
    `layerColumnsCustomized`、`layerColumnMenu`（复用共享 `ContextMenuModel`，每列一项
    `checked` 复选框 + 独立 reset section）。
  - `LayersPalette.tsx`：表头容器 `onContextMenu` 打开共享 portal `ContextMenu`（坐标来自事件）；
    `Shift+F10`/`ContextMenu` 键在排序按钮上同样打开列菜单；运行切换/重置后焦点回到首个可见
    排序按钮；隐藏状态仅在本地 `useState`，不调用任何 host 命令；仅当偏离默认时在 `.layers__body`
    写内联 `--layers-grid`，默认 CSS 网格逐字节不变。
  - `layers-palette.css`：为 10 列增加 `.layers.is-hide-<key>` 规则，同时隐藏表头 `.layers__column--<key>`
    与对应行单元格（`.layers__cell--status` / `.layers__name-cell`+`.layers__rename` /
    `.layers__eye` / `.layers__flag--freeze|lock|plot` / `.layers__color` /
    `.layers__attr-cell--linetype|lineweight|transparency`），行内其余单元格由 CSS Grid 自动前移对齐；
    actions 列始终保留，行操作仍可达。
  - 中英新增 `layers.columns.reset`（共 **5357 keys**）。
  - 明确边界：官方菜单中的 Maximize/Optimize/Freeze column 与列宽拖拽/重排本构建尚未实现，**未**
    绘制对应假菜单项；只实现真实可用的显示/隐藏与恢复默认。
  - 测试：新增 `test/layer-columns.test.ts`（默认模板与 CSS 一致、隐藏单列/全部列模板、菜单
    复选与 reset、无双语遗漏、无 host 写入、CSS 隐藏规则与组件接线）；更新
    `test/layer-manager-interactions.test.ts` 的表头标题断言（`ref`/右键处理器导致 JSX 分行）。
- **验证**：
  - `(cd apps/desktop-ui && npx tsc --noEmit && npm test)` → **2848 passed / 0 failed**
  - `npm run build` → exit 0；`cargo build --locked -p app-linux --bin yacr --features tauri/custom-protocol` → exit 0
  - `node scripts/autocad-ui-probe.cjs --theme dark` / `--theme light` → 均 **19/19 checks passed**
  - `node scripts/autocad-ui-os-probe.cjs --theme dark` / `--theme light` → 均 **9/9 checks passed**（Xvfb + X11 XTEST，无遗留进程）
  - `check-i18n.py`（**5357 keys**）/ `check-file-size.py`（5738 files）/ naming / architecture /
    command-docs / tauri-capabilities / fixture-manifest / capture-full / test-autocad-ui-baseline /
    `git diff --check` → 全部通过
  - 本机 Rust 单元测试：本轮未改 Rust 源码，**NOT RUN**（仅 `cargo build` 重建嵌入前端/i18n）。
  - 聚焦截图 `r65-column-menu-{dark,light}.png`（`example01.dxf`，本地不提交）读回：
    - 右键表头：`menuOpen=true`、`itemCount=11`（10 列 + 恢复默认）、`labels=["状态","名称","开","冻结","锁定","颜色","线型","线宽","透明度","打印","恢复所有默认列"]`、`checkedCount=10`；
    - 点击“线型”：`sectionClass="palette layers is-hide-linetype"`、表头 `headerDisplay="none"`、行单元格 `cellDisplay="none"`、内联 `--layers-grid="28px minmax(110px, 1fr) 30px 30px 30px 82px 66px 72px 34px 56px"`；
    - 点击“恢复所有默认列”：`sectionClass="palette layers"`、`headerDisplay="flex"`、内联 `--layers-grid=""`；
    - 最终再次打开菜单留在截图：`finalMenuOpen=true`。
- 边界：列显示/隐藏为本地视图状态，不持久化、不修改图层表；未实现列宽调整/最大化/冻结列；
  许可 AutoCAD 截图逐像素对比仍 **NOT RUN**；OS 探针为 Xvfb + X11 XTEST 虚拟显示；其它载体
  运行时 **NOT VERIFIED**。

## 68. 第六十六轮（2026-12-18）：图层管理器左侧 Filter List 面板与 Invert filter 归位

- **官方依据**：AutoCAD 2024 Help《Layer Properties Manager》的 Filters List 区域与官方 511×294
  截图（`GUID-8DFB9596-AD14-49C6-8D12-2BFB704073FB.png`）：左侧 “Filters” 列表（All 根节点 +
  子过滤器）与底部 “Invert filter” 复选框；状态行使用 “All: n layers displayed...”。
- **改动（新增 `components/LayersFilterPane.tsx`；`LayersPaletteTools.tsx` /
  `LayersPalette.tsx` / `layers-palette.css` / i18n）**：
  - 左侧可折叠 `aside.layers__filters`（150px，chrome-2 底 + 右分隔线）：标题 “过滤器 / Filters”，
    树形列表复用同一组真实过滤器键 `all, used, on, off, frozen, locked, overridden`（All 根节点
    加粗，其余子项缩进），当前项 `is-active` + `aria-pressed`；底部 “Invert filter / 反转过滤器”
    真实 checkbox（同一 `invertFilter` 状态，local view only）。
  - 工具栏移除原紧凑 `<select>` 与工具栏内 Invert 复选框，改为左侧真实 filter 图标 toggle
    （`IconButton pressed={filtersOpen}`，title/aria `显示或隐藏过滤器列表`）；面板外
    `.layers__split` 为 flex 分栏：左侧 filters（可收起）+ 右侧原 `.layers__body` 表格（窄时沿用
    既有的横向滚动，官方截图同样有横向滚动条）。
  - 中英新增 `layers.filters.title` / `layers.filters.toggle`，并把 `layers.filter.all` 对齐为
    官方措辞 `All / 全部`（共 **5359 keys**）；状态行例如 `全部：显示 8 个图层，共 8 个图层`。
  - 原有过滤/反转/搜索/排序/列可见性/Invert 功能均保留，仅改变控件位置；工具栏 no-op 的旧
    `.layers__filter`/select CSS 保留暂未删除（不参与任何契约）。
  - 测试：新增 `test/layers-filter-pane.test.ts`（pane 键/双语/checkbox/接线/分栏 CSS）；
    更新 `test/layer-filter.test.ts` 的源契约从工具栏 select 改为 pane + palette 接线。
- **验证**：
  - `(cd apps/desktop-ui && npx tsc --noEmit && npm test)` → **2850 passed / 0 failed**
  - `npm run build` → exit 0；`cargo build --locked -p app-linux --bin yacr --features tauri/custom-protocol` → exit 0
  - `node scripts/autocad-ui-probe.cjs --theme dark` / `--theme light` → 均 **19/19 checks passed**
  - `node scripts/autocad-ui-os-probe.cjs --theme dark` / `--theme light` → 均 **9/9 checks passed**（Xvfb + X11 XTEST，无遗留进程）
  - `check-i18n.py`（**5359 keys**）/ `check-file-size.py`（5740 files）/ naming / architecture /
    command-docs / tauri-capabilities / fixture-manifest / capture-full / test-autocad-ui-baseline /
    `git diff --check` → 全部通过
  - 本机 Rust 单元测试：本轮未改 Rust 源码，**NOT RUN**（仅 `cargo build` 重建嵌入前端/i18n）。
  - 聚焦截图 `r66-filter-pane-{dark,light}.png`（`example01.dxf`，本地不提交）读回：
    - 初始：`paneOpen=true`、`title="过滤器"`、`labels=["全部","已使用的图层","打开的图层","关闭的图层","冻结的图层","锁定的图层","临时覆盖"]`、`active=["all"]`、`invertPresent=true`、`rows=8`；
    - 点击“已使用的图层”：状态行 `已使用的图层：显示 8 个图层，共 8 个图层`、`rows=8`；
    - 勾选反转：状态行 `已使用的图层：显示 0 个图层，共 8 个图层`、`rows=0`；
    - 点击工具栏 filter toggle：`paneOpen=false`、`rows=0`；再次点击恢复 `paneOpen=true`；
    - 切回“全部”并取消反转后，画面显示左 Filters + 右图层表（带横向滚动），`active="all"`。
- 边界：过滤树为本地视图，不新增命名过滤器/组过滤器/Filter Properties 对话框（未绘制假按钮）；
  默认展开 150px 面板会使 640px 默认宽下的图层表出现横向滚动（官方同样如此，可收起或拉宽）；
  许可 AutoCAD 截图逐像素对比仍 **NOT RUN**；OS 探针为 Xvfb + X11 XTEST 虚拟显示；其它载体
  运行时 **NOT VERIFIED**。

## 69. 第六十七轮（2026-12-18）：会话当前线型/线宽令牌（CELTYPE/CELWEIGHT）与 Ribbon/属性框控件

- **官方依据**：AutoCAD 2024 Help《About Object Properties Tools》Ribbon Properties 面板与无选择态
  当前属性；官方 350×582 Properties 面板截图（No selection 态 General 组）与 Ribbon 截图
  （Properties 面板三行下拉：颜色、线型、线宽）。
- **宿主会话令牌（Rust）**：
  - `DraftingExtras` 新增 `current_linetype`（`CELTYPE`，默认 `ByLayer`）与
    `current_lineweight`（`CELWEIGHT`，默认 `ByLayer`）及访问/设置方法；
    `current_color`（`CECOLOR` 别名走既有 `COLOR` 命令）保持原域。
  - `SETVAR` 闭集（cad-ui-core `MODELLED_VARIABLES` / cad-app `MODELLED_SYSTEM_VARIABLES`
    17→20 项）加入 `CECOLOR`、`CELTYPE`、`CELWEIGHT`：`CECOLOR` 路由既有 `COLOR` 命令；
    `CELTYPE`/`CELWEIGHT` 通过 `property_value::canonical_value` 对当前图纸的线型表与规范线宽表
    校验并规范化（拒绝 `property.unknown_linetype`/`property.invalid_value`），Viewer 模式按
    `setvar.viewer_write` 拒绝，不写图形/不产生 revision/undo。
  - `SYSVDLG` 保存/恢复与批量 APPLY 同步支持这三个会话令牌（`app_extended_sysvar_dialog.rs`），
    修复全量 `cad-ui-core` 测试里的 closed-set unreachable 分支。
  - **创建漏斗**：`create_inputs.rs` 新增 `new_entity_style(drawing, session)`，按 `COLOR` +
    `CELTYPE`（解析为 `EntityLineType::Explicit/ByBlock/ByLayer`）+ `CELWEIGHT`（显式/Default/
    符号）构造 `EntityDisplayState`；全默认时仍返回 `None`（不 stage，旧行为不变）。`NewEntityInsert`
    的 `color` 改为 `style: Option<EntityDisplayState>`，模型与布局创建、typed/batch 与 OFFSET
    合并路径统一走它（OFFSET 首实体保留源状态并覆盖这三项当前属性；ADDSELECTED 复制路径仍传
    `style: None`）。
  - `cad_status.currentProperties` 增加：`linetype`、`linetypeOptions`（`ByLayer`/`ByBlock` +
    图纸线型表名，去重）、`lineweight`、`lineweightOptions`（共享
    `property_value::lineweight_options()` 27 项）。前端 `CadCurrentProperties` 与
    `parseCadStatus` 对新增字段做可选严格校验（旧宿主缺省容忍）。
  - Rust 测试：`utility_arguments.rs` 新增 SETVAR CECOLOR/CELTYPE/CELWEIGHT 读写/校验/Viewer
    拒绝/无 revision 断言；`create_color.rs` 新增当前线型/线宽实际落到新建 LINE/CIRCLE 属性及
    ByLayer 复位测试。
- **前端 Properties 面板与 Ribbon Properties 面板**：
  - `current-properties.ts` 新增 `currentLinetypeCommand` / `currentLineweightCommand`
    （`SETVAR CELTYPE <value>` / `SETVAR CELWEIGHT <value>`，空/多行本地拒绝）。
  - 属性框无选择 “常规” 分组新增 **线型** 与 **线宽** 行：选项完全来自宿主
    `linetypeOptions`/`lineweightOptions`，select 变更经 `shell.submitCommand` 发送
    `SETVAR`；提示文案更新为仅透明度无会话令牌不显示。
  - `RibbonCurrentColor.tsx` 扩展为三行堆叠（`.ribbon-props`）：颜色触发（共享 ColorChooser）
    + 线型 select + 线宽 select，各 132×20px 与官方 Properties 面板三行下拉同构，仍在固定
    92px Ribbon 带内；单测与 README 级契约更新。
  - 中英新增 `ribbon.current_linetype.hint` / `ribbon.current_lineweight.hint`，更新
    `properties.current.hint`（共 **5361 keys**）。
- **验证**：
  - `(cd apps/desktop-ui && npx tsc --noEmit && npm test)` → **2850 passed / 0 failed**
  - `cargo test -p cad-ui-core --lib --locked` → **1137 passed / 1 ignored**
  - `cargo test -p cad-app --lib create_color --locked` → **9 passed / 0 failed**（含新用例）
  - `cargo test -p cad-app --lib current_linetype_and_lineweight_tokens --locked` → **1 passed**
  - `cargo check --workspace --all-targets --locked` → exit 0；`cargo fmt --all -- --check` → exit 0
  - `npm run build` → exit 0；`cargo build --locked -p app-linux --bin yacr --features tauri/custom-protocol` → exit 0
  - `node scripts/autocad-ui-probe.cjs --theme dark` / `--theme light` → 均 **19/19 checks passed**
  - `node scripts/autocad-ui-os-probe.cjs --theme dark` / `--theme light` → 均 **9/9 checks passed**（Xvfb + X11 XTEST，无遗留进程）
  - `check-i18n.py`（**5361 keys**）/ `check-file-size.py`（5742 files）/ naming / architecture /
    command-docs / tauri-capabilities / fixture-manifest / capture-full / test-autocad-ui-baseline /
    `git diff --check` → 全部通过
  - 聚焦截图 `r67-props-tokens-{dark,light}.png`（`example01.dxf`，本地不提交）读回：
    - 初始：`{colorAci:256, linetype:"ByLayer", lineweight:"ByLayer", linetypeOptionCount:21, lineweightOptionCount:27}`，Ribbon 2 个 select 值 `["ByLayer","ByLayer"]`，属性框两行同值；
    - 通过 Ribbon 线宽下拉选 `0.35`：宿主 `lineweight="0.35"`；
    - 通过属性框线型下拉选 `Continuous`：宿主 `linetype="Continuous"`，Ribbon select 同步为 `["Continuous","0.35"]`，属性框同步 `Continuous / 0.35`。
- 边界：透明度仍无会话令牌，提示明确说明且不显示伪控件；`CELTYPE` 仅接受当前图纸线型表已存在名字或
  符号（无现成名可在键入式 `LINETYPE CREATE` 后选择，面板下拉按当前宿主选项实时投影）；许可
  AutoCAD 截图逐像素对比仍 **NOT RUN**；OS 探针为 Xvfb + X11 XTEST 虚拟显示；其它载体运行时
  **NOT VERIFIED**。

## 70. 第六十八轮（2026-12-18）：会话当前透明度令牌（CETRANSPARENCY）与属性框行

- **官方依据**：AutoCAD 2024 Help《About Object Properties Tools》与官方 350×582 Properties 面板
  截图（No selection 的 General 组包含 Transparency 行，可选 ByLayer/ByBlock 与 0..=90 百分比）。
- **宿主会话令牌（Rust）**：
  - `DraftingExtras` 新增 `current_transparency`（`CETRANSPARENCY`，默认 `ByLayer`）及
    accessors；`property_value` 新增 `transparency_options()`（`ByLayer`,`ByBlock`, `0..=90`，
    共 93 项，单一来源 Production）。
  - `SETVAR` 闭集新增 `CETRANSPARENCY`（cad-ui-core 21 项 / cad-app `MODELLED_SYSTEM_VARIABLES`
    21 项）：经 `property_value::canonical_value(drawing, "transparency", value)` 校验并规范化
    （`91` 等拒绝 `property.invalid_value`），Viewer 模式 `setvar.viewer_write` 拒绝，不写图形/
    revision/undo；`SYSVDLG` 保存/恢复与 APPLY 同步支持。
  - **创建漏斗**：`new_entity_style` 新增第四项解析：`Transparency::ByLayer` 不 stage，否则写入
    `state.attributes.transparency`；`insert_new_entities` 的 OFFSET 首实体合并同步覆盖
    transparency；仍保证全默认时返回 `None`。
  - `cad_status.currentProperties` 新增 `transparency` 与 `transparencyOptions`；前端
    `CadCurrentProperties` / `parseCadStatus` 做可选严格校验。
  - Rust 测试：`utility_arguments.rs` 扩展 `SETVAR CETRANSPARENCY 40`/`91` 拒绝/投影断言；
    `create_color.rs` 断言新建 LINE 属性 `EntityTransparency::Explicit(0.6)` 与复位 ByLayer。
- **前端属性框**：
  - `current-properties.ts` 新增 `currentTransparencyCommand`（`SETVAR CETRANSPARENCY <v>`，
    空/多行本地拒绝）。
  - 属性框无选择 “常规” 分组新增 **透明度** 行：select 选项完全来自宿主
    `transparencyOptions`（初始 `ByLayer`，93 项），变更经 `shell.submitCommand` 真实 SETVAR；
    提示更新为五种当前属性（图层/颜色/线型/线宽/透明度）均由宿主会话保存。
  - Ribbon Properties 面板按官方截图保持三行（颜色/线型/线宽），不增加透明度 commit 行。
  - 中英仅更新 `properties.current.hint` 文案（键集仍 **5361 keys**）；`test/current-properties.test.ts`
    增加解析、命令与组件接线断言。
- **验证**：
  - `(cd apps/desktop-ui && npx tsc --noEmit && npm test)` → **2850 passed / 0 failed**
  - `cargo test -p cad-ui-core --lib --locked` → **1137 passed / 1 ignored**
  - `cargo test -p cad-app --lib create_color --locked` → **9 passed / 0 failed**
  - `cargo check --workspace --all-targets --locked` → exit 0；`cargo fmt --all -- --check` → exit 0
  - `npm run build` → exit 0；`cargo build --locked -p app-linux --bin yacr --features tauri/custom-protocol` → exit 0
  - `node scripts/autocad-ui-probe.cjs --theme dark` / `--theme light` → 均 **19/19 checks passed**
  - `node scripts/autocad-ui-os-probe.cjs --theme dark` / `--theme light` → 均 **9/9 checks passed**（Xvfb + X11 XTEST，无遗留进程）
  - `check-i18n.py`（**5361 keys**）/ `check-file-size.py`（5742 files）/ naming / architecture /
    command-docs / tauri-capabilities / fixture-manifest / capture-full / test-autocad-ui-baseline /
    `git diff --check` → 全部通过
  - 聚焦截图 `r68-props-transparency-{dark,light}.png`（`example01.dxf`，本地不提交）读回：
    - 初始：`{colorAci:256, linetype:"ByLayer", lineweight:"ByLayer", transparency:"ByLayer", transparencyOptionCount:93}`、`selectPresent=true`、`selectValue="ByLayer"`、Ribbon select 仍为 2 个；
    - 属性框透明度下拉选 `40`：宿主 `transparency="40"`、`selectAfter="40"`。
- 边界：透明度令牌为会话状态（不持久化到图纸）；渲染层对显式透明度是否实际生效取决于既有渲染器，
  本轮只证明存储属性与创建漏斗 stamp；许可 AutoCAD 截图逐像素对比仍 **NOT RUN**；OS 探针为
  Xvfb + X11 XTEST 虚拟显示；其它载体运行时 **NOT VERIFIED**。

## 71. 第六十九轮（2026-12-18）：多 lane 并行——Drafting Settings 对话框、属性框 Misc/LTSCALE、图层列宽拖拽、Parametric 面板接线

- **官方 2024 参考（仓库外只读）**：本轮由调研 lane 从 AutoCAD 2024 ENU AutoCAD-Core Help 下载真实
  截图与文字到 `/tmp/opencode/autocad-2024-ref/`（`NOTES.md` 592 行，含逐项页面 URL、原始图片 URL
  与可见英文标签原文；**未提交进仓库**，也未写入 `docs/evidence`）：
  - Drafting Settings Dialog Box：`https://help.autodesk.com/cloudhelp/2024/ENU/AutoCAD-Core/files/GUID-A2CA18D5-E772-4146-B1AF-6DD3B93D794D.htm`
    与 7 个页签子页（Snap and Grid / Polar Tracking / Object Snap / 3D Object Snap / Dynamic Input /
    Quick Properties / Selection Cycling）。**2024 没有独立 Object Snap Tracking 页**（F11 在
    Object Snap 页，`Object Snap Tracking Settings` 分组在 Polar Tracking 页）；底部按钮左侧
    `Options...`、右侧 `OK` `Cancel` `Help`。
  - Properties No selection：`About Object Properties Tools`（`GUID-81585857-...htm`，截图
    `GUID-4356BFAA-...png`）的 General / 3D Visualization / Plot style / View / Misc 分组与行序；
    General 行序为 Color, Layer, Linetype, Linetype scale, Lineweight, Transparency, Thickness。
  - Layer Properties Manager：`GUID-B297EBD9-D68C-47E1-87CE-1B3798496599.htm`（列头可拖拽列宽；
    列标签快捷菜单含 `Maximize All Columns` / `Maximize Column` / `Optimize all columns` /
    `Optimize column` / `Freeze column (or Unfreeze column)` / `Restore All Columns to Defaults`）。
- **A. Drafting Settings 对话框（`DSETTINGS`）**：
  - 新 chrome-local surface `draftingSettings`（`chrome/surfaces.ts` 的 `openDraftingSettings`/
    `closeDraftingSettings`）；`local-selectors.ts` 把 `DSETTINGS` 路由到 `{ kind: 'draftingSettings' }`，
    `OPTIONS` 仍走 Options 对话框（`{ kind: 'options', tab: null }`）；`App.tsx` / `ChromeSurfaces.tsx`
    接线并渲染 `components/DraftingSettingsDialog.tsx` + `drafting-settings.css`。
  - 7 页签（官方顺序与中英文名）：Snap and Grid / Polar Tracking / Object Snap / 3D Object Snap /
    Dynamic Input / Quick Properties / Selection Cycling。底部 `Options...`（真实
    `shell.openOptionsPopup()`）、`OK`（应用待提交的 SNAPUNIT 草稿后关闭）、`Cancel`（丢弃草稿并关闭）、
    `Help`（禁用 + 明确提示本宿主无帮助查看器）；Escape / 背景点击关闭；tabs 键盘方向键/Home/End。
  - 真实数据与写入：Snap On (F9) ← `status.snapGridEnabled` → `SETVAR SNAP ON|OFF`；Grid On (F7) ←
    `status.gridEnabled` → `SETVAR GRID ON|OFF`；Snap spacing ← `status.snapSpacing` →
    `SETVAR SNAPUNIT <positive decimal>`（本地 `^\d+(?:\.\d+)?$` 且有限>0）；Object Snap On (F3) ←
    `status.snapEnabled`，仅在目标状态与当前不同时发真实 `OSNAP`；Dynamic Input 的 Pointer Input
    (`dynMode` bit1)、Dimension Input (bit2) 与 Dynamic Prompts (`dynamicPrompt`) 走既有
    `writeSetting(invoke, 'dynMode'|'dynamicPrompt', …)` → `cad_set_setting`，写入后以 `cad_status`
    回显为准。所有未建模项（Grid X/Y spacing、Snap type、Polar spacing、Polar Tracking F10、
    Object Snap Tracking F11、逐项捕捉模式、3D Object Snap F4、Quick Properties、Selection Cycling）
    在对应页显示明确未建模提示，不绘制假控件。
  - `draw.kind.dsettings.hint` 更新为“打开草稿设置对话框”说明；`options-drafting-link.test.ts`、
    `extended-wave10.test.ts` 的旧契约同步更新；新增 `test/drafting-settings.test.ts`。
- **B. 属性框无选择态：General 顺序 + Linetype scale + Misc 分组**：
  - 宿主 `CadCurrentProperties` 新增 `linetype_scale: f64`（camelCase `linetypeScale`），在
    `snapshot.rs` 从 `database.linetype_scale()` 投影；`utility_arguments.rs` 新增测试
    `current_properties_project_the_drawing_linetype_scale`（基线、`SETVAR LTSCALE 2.5` 写入、wire 键、
    非法值拒绝不改 header、Viewer 拒绝）。
  - 前端 `CadCurrentProperties.linetypeScale?` 可选严格校验（有限正数，旧宿主缺省容忍）；纯函数
    `isPositiveDecimalText` / `currentLinetypeScaleCommand` / `currentLinetypeScaleText` /
    `currentUcsIconLabel`。
  - `PropertiesPalette.tsx`：General 重排为 **颜色 → 图层 → 线型 → 线型比例 → 线宽 → 透明度**
    （AutoCAD 2024 行序）；新增 Linetype scale 文本行，Enter/blur 提交 `SETVAR LTSCALE <值>`，本地
    非法时 `aria-invalid` + 错误行且不发送，Esc 取消草稿，宿主值/文档变化重置草稿；新增可折叠
    **杂项 (Misc)** 分组，只显示真实宿主值：Annotation scale（`activeScale.name`）、UCS icon On
    （`ucs.iconVisible` → 是/否）、UCS Name（`ucs.name`）；未建模项（UCS icon at origin、UCS per
    viewport、Thickness、3D Visualization / Plot style / View 组）不显示并在提示中明示省略。
  - 中英新增 `properties.group.misc`、`properties.row.linetype_scale`、`properties.row.annotation_scale`、
    `properties.row.ucs_icon`、`properties.row.ucs_name`、`properties.value.yes`、`properties.value.no`、
    `properties.current.misc_hint`、`properties.current.linetype_scale_invalid` 并更新
    `properties.current.hint`。
- **C. 图层特性管理器列宽拖拽**：
  - `layers/layer-columns.ts` 新增 `LayerColumnWidths`、`DEFAULT_LAYER_COLUMN_WIDTHS`、
    `LAYER_COLUMN_MIN_WIDTH=24`、`LAYER_COLUMN_MAX_WIDTH=480`、`LAYER_COLUMN_KEYBOARD_STEP=8` 及纯函数
    `clampLayerColumnWidth` / `layerColumnDefaultWidth` / `layerColumnWidth` /
    `layerColumnWidthExpression` / `setLayerColumnWidth` / `resetLayerColumnWidths`；
    `layerGridTemplate(visibility, widths?)` 仅在用户调整某列后把该轨道换成固定 px，默认状态与 CSS
    模板保持逐字节一致；`layerColumnsCustomized` 同时考虑列宽。
  - 新组件 `components/LayerColumnResizer.tsx`：表头右边界把手（`.layers__resizer`），pointer
    capture / pointercancel / lostpointercapture / blur / 卸载清理，拖拽期间阻止表头排序；键盘
    `role="separator"`、`aria-orientation="vertical"`、`aria-valuemin/max/now`、`tabIndex=0`、左右方向键
    8px 步长；无 IPC、无 host 写入、无持久化。`LayersPalette.tsx` 为 10 个数据列接把手（隐藏列
    不渲染），`--layers-grid` 内联纳入列宽；`恢复所有默认列` 同时复位列可见性与列宽；
    `layers-palette.css` 增加把手/拖拽态样式。
  - 中英新增 `layers.column.resize` / `layers.columns.resize_hint`；`test/layer-columns.test.ts` 扩为
    8 项（clamp/模板/源码契约/CSS/i18n）。
- **D. Parametric 功能区 Geometric / Dimensional 面板与 CONCENTRIC 准入**：
  - 新增 `ribbon/parametric-panels.ts`：`PARAMETRIC_GEOMETRIC_PANEL` 用真实命令
    `GEOMCONSTRAINT COINCIDENT|CONCENTRIC|PARALLEL|PERPENDICULAR|HORIZONTAL|VERTICAL|EQUAL` +
    `DELCONSTRAINT`；未建模的 AutoConstrain/Collinear/Fix/Tangent/Smooth/Symmetric 用
    `pendingKey` 禁用项（明确拒绝句，无 dispatch token）。`PARAMETRIC_DIMENSIONAL_PANEL` 的唯一可点
    按钮为裸 `DIMCONSTRAINT`（Smart Dimension，宿主注释确认的 ribbon 入口），其余 DC* 变体为
    `pendingKey` 禁用项（说明需带值命令行），不发非法参数。`panel-items.ts` 移除两个 `pending()`
    定义并 re-export 新模块；`PARAMETRIC_MANAGE_PANEL` 不动。
  - 前端准入修正：`argument-constraint-grammar.ts` 的 `GEOMCONSTRAINT` 闭合词表补 `CONCENTRIC`/`CONC`
    （与宿主 `constraint_arguments.rs::parse_geomconstraint_kind` 对齐）；`constraint-argument.test.ts`
    补测试。
  - 宿主 `ConstraintGlyphs` 补 `CONCENTRIC` 映射（glyph `◎` + `constraint.kind.concentric`）。
  - `test/fixtures/autocad-2024-drafting.json` 的 `pendingPanels` 移除 `geometric`/`dimensional`；
    新增 `test/ribbon-parametric-panels.test.ts`（8 项）；`autocad-structure.test.ts` /
    `mobile-layout.test.ts` 注释同步。中英新增 22 键（`constraint.kind.concentric/collinear/fix/
    tangent/smooth/symmetric/linear/aligned`、`ribbon.parametric.*`）。
- **E. 合并遗留清理**：删除 `apps/desktop-ui/test/vendor-plugin-hvac-equipment.test.ts`（上一合并已把
  该测试族与 `vendor-plugin-fixtures.ts` 迁入 `plugins/tch/test/`，只剩此文件引用已删除的 fixtures
  导致整套 `npm test` 失败）；插件测试本体在 `plugins/tch/test/` 保持不动。另对
  `LayerColumnResizer` 的 `setPointerCapture` 做 `try/catch`，使合成 PointerEvent 探针也能驱动拖拽。

### 第六十九轮验证（已运行）

| 命令 / 工具 | 结果 |
|---|---|
| `(cd apps/desktop-ui && npm test)` | exit 0；**2729 passed / 0 failed**（含 4 个 tsconfig 检查） |
| `cargo test -p cad-ui-core --lib --locked` | exit 0；**1138 passed / 0 failed / 1 ignored** |
| `cargo check --workspace --all-targets --locked` | exit 0 |
| `cargo fmt --all -- --check` | exit 0 |
| `npm run build` / `cargo build --locked -p app-linux --bin yacr --features tauri/custom-protocol` | exit 0 |
| `node scripts/autocad-ui-probe.cjs --theme dark` / `--theme light` | 均 **19/19 checks passed** |
| `node scripts/autocad-ui-os-probe.cjs --theme dark` / `--theme light` | 均 **9/9 checks passed**；无遗留进程 |
| `check-i18n.py`（**5539 keys**）/ `check-file-size.py`（**5727 files**）/ naming / architecture（42 packages）/ command-docs / tauri-capabilities / fixture-manifest / test-capture-full / test-autocad-ui-baseline / `git diff --check` | 全部通过 |
| 聚焦截图 `r69-props-misc-{dark,light}.png`（`example01.dxf`） | 读回 groups=`[常规, 杂项]`、General 行序 `颜色,图层,线型,线型比例,线宽,透明度`、Misc `注释比例 1:1 / UCS 图标开 否 / UCS 名称 World`；输入线型比例 `2.5` 回车后宿主 `linetypeScale=2.5`、输入框回读 `2.5` |
| 聚焦截图 `r69-drafting-settings-{dark,light}.png` | 对话框打开、7 页签中英文名与官方一致；`Snap On` 切换后宿主 `snapGridEnabled=true`；Snap spacing 输入 `2.5` 应用后 `snapSpacing=2.5`；切到动态输入页关闭 Pointer Input 后宿主 `dynMode=2`（3→2）；最终回到 Snap and Grid 页 |
| 聚焦截图 `r69-layer-resize-{dark,light}.png` | 10 个 resizer（status/name/visibility/freeze/lock/color/linetype/lineweight/transparency/plot）；默认 `--layers-grid` 为空；color 列 ArrowRight 后 `aria-valuenow 82→90`、模板含 `90px`；拖动 name 列 +60px 后模板含 `170px`、拖拽中 section 含 `is-resizing-column`；恢复默认后模板清空、color 回到 `82` |
| 聚焦截图 `r69-parametric-{dark,light}.png` | 参数化页 3 面板：几何约束 8 个可点（重合/同心/平行/垂直/水平/竖直/相等/删除约束）+6 个 pending 禁用（自动约束/共线/固定/相切/平滑/对称）；标注约束 1 个可点（智能尺寸）+8 个 pending；管理 1 个可点（参数管理器）；`pendingNote=false` |

边界：许可 AutoCAD 2024 截图仅作结构/措辞依据（仓库外，未提交），逐像素 baseline 对照仍 **NOT RUN**；
截图/探针为合成 DOM 事件或 Xvfb+X11 XTEST 虚拟显示，Wayland 原生/物理输入仍 **NOT VERIFIED**；
Windows/macOS/Android/iOS/Web 运行时 **NOT VERIFIED**。Drafting Settings 仅真实接线已建模的
Snap/Grid/Snap spacing/Object Snap 开关与动态输入三项，其余页为明确未建模提示，`Help` 禁用；
属性框无选择态仍缺 Thickness、UCS icon at origin、UCS per viewport、3D Visualization/Plot style/View
分组（未建模、不显示假数据）；列宽为本地会话视图状态（不持久化），未实现 Maximize/Optimize/Freeze
column 动作；Parametric 面板只接线上述真实命令，带值 `DIMCONSTRAINT` 变体未做可点按钮。

## 72. 第七十轮（2026-12-18）：多 lane 并行——图层列菜单/自定义列对话框、属性框 View 分组、Annotate 标注样式与 Home 剪贴板面板

- **官方 2024 参考（仓库外只读）**：第 2 轮调研产物在 `/tmp/opencode/autocad-2024-ref/NOTES-ROUND2.md`
  与 11 张 `r2-*.png`（未提交仓库）。要点：
  - Annotate > Dimensions 面板存在 `Dimension Style` 下拉（`Click Annotate tab Dimensions panel Dimension
    Style.`，官方页 `GUID-38A3E134-...htm` / `To Set the Current Dimension Style`），面板标题为复数
    `Dimensions`；同面板还有 Dim layer override 下拉、`Linear`（Dimension Types：Linear, Aligned,
    Angular, Arc Length, Radius, Diameter, Jogged, Ordinate）、`Quick`、`Continue` 等（本轮未做）。
  - Home > Clipboard 面板：2024 Help 文字确认 `Paste`（下拉 `Paste Special` / `Paste as Block` /
    `Paste to Original Coordinates`）、`Copy Clip`；`Cut` 的 2024 Help 页面写在 Utilities 面板但
    Autodesk 官方技巧电子书与 GstarCAD 等将其列在 Clipboard 面板；`Match Properties` 的 2024
    command reference 明确在 `Home tab > Properties panel > Match Properties`。2024 Help 没有该面板
    官方截图，完整项序以文字与电子书为准。
  - 图层列标签菜单 8 项顺序、`Customize Layer Columns` 对话框（`Check the columns you want to display.`
    + 13 列默认序 + Move Up/Move Down/Select All/Clear All/OK/Cancel/Help）已在 NOTES §3 核实。
  - 后续素材：Plot / Purge / Layer Settings 对话框截图与标签列表、Annotate > Text 面板、Ribbon
    选项卡（含 Collaborate 与 Express Tools）已记录供后续轮次使用。
- **A. 图层特性管理器列（官方列序 + 列菜单动作 + Customize 对话框）**：
  - 官方默认列序：Status, Name, On, Freeze, Lock, **Plot**, Color, Linetype, Lineweight,
    Transparency（`plot` 从末尾移到 `lock` 与 `color` 间）。`layer-columns.ts` 新增 `LayerColumnOrder`
    与 `normalizeLayerColumnOrder` / `moveLayerColumn` / `visibleLayerColumnKeys` /
    `layerColumnOrderCustomized`、`setAllLayerColumnsVisible`、`LayerColumnMeasurement` +
    `layerColumnFitWidth` / `fitLayerColumnWidths`、`frozenLayerColumnKeys`；新增 `layer-measure.ts`
    做真实 DOM 测量（`canvas.measureText`，无 2D context 退回隐藏 span；图标/色块用
    `getBoundingClientRect`；padding/border/flex gap 读 computed style，无硬编码宽度）。
  - 列标签快捷菜单 17 项（官方顺序）：Column Names 的 10 个复选项（按当前列序）→ `Customize` →
    `Maximize All Columns` → `Maximize Column` → `Optimize all columns` → `Optimize column` →
    `Freeze column`（已冻结时 `Unfreeze column`）→ `Restore All Columns to Defaults`；菜单记录当前列
    （右键所在 / 键盘焦点列）供单列动作使用；`layers.options` 全部本地会话状态、零 IPC。
  - Maximize（表头+内容）与 Optimize（仅内容）用真实测量宽度；Freeze 为真实实现：冻结边界列及
    其左侧可见列，通过 `.layers__body` 的 `scrollLeft` 反向 `translateX(var(--layers-freeze-shift))`
    保持可见（不透明行底色 + 边界投影），隐藏边界列自动解除冻结。
  - 新 `LayerColumnCustomizeDialog.tsx` + `layer-columns-dialog.css`（palette-local portal，同
    LayerStatesDialog 模式）：`role=dialog`、10 列复选清单（按当前顺序）、Move Up / Move Down /
    Select All / Clear All、OK（应用可见性+顺序）/ Cancel（丢弃草稿）/ Help（禁用 + 明确 pending
    说明）；Escape/背景点击关闭；初始焦点与焦点归还沿用既有对话框惯例。
  - `LayersPalette.tsx`（953 行）表头与 `LayerRowItem.tsx`（518 行）行单元格改为按 order 映射渲染，
    单元格带 `data-column`/`data-frozen` 等；`layers-palette.css` 更新默认 `--layers-grid` 并移除固定
    `grid-column` 编号；`test/fixtures/autocad-ui-layout.json` 的模板与列序同步。中英新增 18 键。
  - 既有 `layer-columns.test.ts`/`layer-manager-interactions.test.ts` 更新，新增
    `test/layer-column-customize.test.ts`。
- **B. 属性框无选择态 View 分组（真实宿主投影）**：
  - `cad_status.currentProperties.viewExtent` 可选块：`{centerX, centerY, centerZ, height, width}`，
    来自 2D 视口相机 `Camera2dParams.center`（`centerZ` = 相机 `target.z`）与
    `logical_size × world_per_px`；仅当活动视口有有效正交 2D 相机且所有值有限/正时投影，3D/perspective
    或无文档时省略。Rust 在 `view_status.rs` 新增 4 个测试（投影与相机一致、ZOOM 跟随且 3D 省略、
    无文档缺省、非有限/非正拒绝）。
  - 前端 `CadViewExtent` + `viewExtentOf` + `parseCadViewExtent` 严格校验（旧宿主缺省容忍）与
    `currentViewExtentText`（最多 4 位小数、去尾零）；Properties 无选择态分组顺序为
    **General → View → Misc**，View 行：Center X / Center Y / Center Z / Height / Width（只读真实值，
    无值时显示未报告）；Misc 提示更新为列出仍未建模的 3D Visualization/Plot style/Thickness/
    UCS icon at origin/UCS per viewport。中英新增 6 键并更新 `misc_hint`。
- **C. Ribbon 对齐**：
  - 新增 `RibbonDimStyle.tsx`（`DIM_STYLE_GALLERY`，`gallery.kind='dimStyle'`）挂到
    `ANNOTATE_DIMENSION_PANEL`：trigger 显示 `cad_status.dimStyle`，菜单列出全部 `dimStyles[]`，
    选择非当前行经既有 `dimStyleSetCommand` → `shell.submitCommand('DIMSTYLE SET <name>')` 走真实
    命令漏斗；无文档/空列表/无当前名不渲染；无乐观镜像；非法名称行禁用。原 11 个标注按钮顺序不变。
    `ribbon.panel.dimension` 英文对齐为 `Dimensions`。
  - `HOME_CLIPBOARD_PANEL` 按官方重排为：`PASTECLIP`（large，variants `PASTECLIP`/`PASTEBLOCK`/
    `PASTEORIG`）→ `CUTCLIP` → `COPYCLIP` → `COPYBASE`。`MATCHPROP` 依 2024 command reference 移到
    `HOME_PROPERTIES_PANEL`（`PROPERTIES` 之后，保留 Modify 面板既有按钮）；`SELECTALL` 留在 Ctrl+A/
    快捷菜单，`CUTBASE` 留在 Ctrl+Shift+X/快捷菜单；标签英文对齐 `Paste as Block` /
    `Paste to Original Coordinates`、`Match Properties`。新增 `ribbon-dim-style.test.ts`、
    `ribbon-clipboard-panel.test.ts` 并更新 `paste-block` / `command-suggestions` /
    `ribbon-layer-gallery` / `inquiry-commands` / `chrome-affordances` /
    `commands-affordances-draw-modify` / `ribbon-menubar`。中英新增 13 键 + 更新 6 个标签值。
- **D. 合并后的完整门禁与实机读回**见下表；`docs/evidence/autocad-ui-2026-12-17/` 本地截图（不提交）：
  `r69-layer-cols-{dark,light}.png`、`r2-props-view-{dark,light}.png`、`r2-ribbon-{dark,light}.png`。

### 第七十轮验证（已运行）

| 命令 / 工具 | 结果 |
|---|---|
| `(cd apps/desktop-ui && npm test)` | exit 0；**2748 passed / 0 failed** |
| `cargo test -p cad-ui-core --lib --locked` | exit 0；**1142 passed / 0 failed / 1 ignored** |
| `cargo check --workspace --all-targets --locked` | exit 0 |
| `cargo fmt --all -- --check` | exit 0 |
| `npm run build` / `cargo build --locked -p app-linux --bin yacr --features tauri/custom-protocol` | exit 0 |
| `node scripts/autocad-ui-probe.cjs --theme dark` / `--theme light` | 均 **19/19 checks passed** |
| `node scripts/autocad-ui-os-probe.cjs --theme dark` / `--theme light` | 均 **9/9 checks passed** |
| 静态门禁：i18n **5577 keys** / file-size **5732** / naming / architecture（42）/ command-docs / tauri-capabilities / fixture-manifest（50）/ capture-full / baseline / `git diff --check` | 全部通过 |
| 聚焦读回 `r69-layer-cols-{dark,light}`（`example01.dxf`，`LAYER`） | 默认列序 `status,name,visibility,freeze,lock,plot,color,linetype,lineweight,transparency`；列菜单 17 项（10 复选 + 自定义/最大化所有列/最大化列/优化所有列/优化列/冻结列/恢复默认）；对 `color` 执行 Maximize Column 后模板 `… 69px 82px …`；Freeze column 后 7 个冻结表头 + 56 个冻结行单元格；Customize 对话框 10 行、8 个按钮（帮助禁用）；取消勾选 `plot` + 把 `color` 上移并 OK 后表头顺序变为 `… lock,color,linetype…`（plot 隐藏）、模板同步；恢复默认后列序与模板复原 |
| 聚焦读回 `r2-props-view-{dark,light}`（`PROPERTIES` 无选择） | 分组 `["常规","视图","杂项"]`；View 行 `中心 X 83.2163 / 中心 Y 10.8494 / 中心 Z 0 / 高度 187.2163 / 宽度 463.7859`，与宿主 `currentProperties.viewExtent`（centerX 83.216333…, height 187.216333…, width 463.785917…）一致；Misc 仍为 `注释比例 1:1 / UCS 图标开 否 / UCS 名称 World` |
| 聚焦读回 `r2-ribbon-{dark,light}`（`example01.dxf`） | Annotate 页 Dimensions 面板标题 `标注`、`11` 个原按钮；`DIMSTYLE NEW QA` + `DIMSTYLE SET Standard` 后 trigger 显示 `Standard`，菜单行 `Standard(当前)/QCADDimStyle/QA`，点击 `QA` 后宿主 `cad_status.dimStyle='QA'`、trigger 回读 `QA`、菜单关闭；Home 页 Clipboard 面板 `粘贴/剪切/复制剪辑/带基点复制` 4 按钮 + Paste 下拉 `粘贴/粘贴为块/粘贴到原坐标` |

边界：许可 AutoCAD 截图仅作结构/措辞依据（仓库外，未提交），逐像素 baseline 对照仍 **NOT RUN**；
截图/探针为合成 DOM 事件或 Xvfb+X11 XTEST 虚拟显示，Wayland 原生/物理输入仍 **NOT VERIFIED**；
Windows/macOS/Android/iOS/Web 运行时 **NOT VERIFIED**。图层列：Plot Style/New VP Freeze/Description
与 5 个 VP 列仍未建模不显示；Maximize/Optimize 只测可见列；Freeze 以 `scrollLeft` 反向平移实现，
读回只证明了冻结单元格数量/属性与滚动处理接线，未做真实滚轮/拖动横向滚动下的逐像素验证；列宽/
顺序/可见性/冻结均为本地会话视图状态，不持久化。Properties：View 组仅 2D 正交相机可投影，
Center Z 取相机 target.z；3D Visualization/Plot style/Thickness/UCS icon at origin/UCS per viewport
仍未建模不显示。Ribbon：Dimensions 面板仅新增 Dimension Style 下拉，尚未做 Dim layer override
下拉、Linear 类型下拉、Quick/Continue 与右侧小图标；Clipboard 面板项序依据 2024 Help 文字与
Autodesk 技巧电子书（无官方 2024 Clipboard 截图）；Paste Special/OLE 未建模不提供。

## 73. 第七十一轮（2026-12-18）：多 lane——Annotate Text 面板（TEXTSTYLE/TEXTSIZE/Find text）、图层行右键菜单 24 项与行多选、Collaborate/Express Tools 选项卡

- **官方 2024 参考（仓库外只读）**：第 3 轮调研 `/tmp/opencode/autocad-2024-ref/NOTES-ROUND3.md` + `r3-*.png`：
  - Annotate > Text 面板（`r2-annotate-text-panel.png`）：`Multiline Text` 大按钮 + `Text Style` 下拉（`Standard`）
    + `Find text` + 文字高度（`0.2000`）；官方页 `To Set the Current Text Style` /
    `About Text Styles`：`Click Annotate tab Text panel Text Style drop-down list.`；TEXTSTYLE sysvar 初始
    `Standard`（Drawing/String），TEXTSIZE sysvar 初始 `0.2000 (imperial) / 2.5000 (metric)`（Drawing/Real）。
  - Layer List Shortcut Menu 24 项（`GUID-B297EBD9-...htm` 的 Layer List Shortcut Menu 段，逐项行为原文已核对）。
  - OSMODE 2024 位值表（供后续）：1 ENDpoint, 2 MIDpoint, 4 CENter, 8 NODe, 16 QUAdrant, 32 INTersection,
    64 INSertion, 128 PERpendicular, 256 TANgent, 512 NEArest, 1024 Geometric CEnter,
    2048 APParent Intersection, 4096 EXTension, 8192 PARallel, 16384 suppress running snaps；初始 `4133`。
  - Layer States Manager 2024 截图（`r3-layer-states-manager.png`）：列 `Name / Space / Same as DWG / Description`，
    按钮 `New... / Update / Edit... / Rename / Delete / Import... / Export...`，`Restore options` 与 11 项
    `Layer properties to restore` 等（本轮只记录，未实现）。
  - Express Tools：2024 Help 无选项卡截图、未枚举 ribbon 面板布局；Express Tools Reference 85 条命令。
- **A. Annotate > Text 面板 / 当前文字样式（TEXTSTYLE）**：
  - 宿主 `DraftingExtras` 新增 `current_text_style: String`（默认 `Standard`）；`SETVAR TEXTSTYLE <name>`
    校验图纸 style 表存在、Viewer 拒绝、不写图形/revision/undo；`MODELLED_VARIABLES` 与
    `MODELLED_SYSTEM_VARIABLES` 加入 `TEXTSTYLE`（22 项），`SYSVDLG` 读取/APPLY/SAVE/RESTORE 同步。
  - 创建漏斗：`resolve_created_text_style(drawing, session)` 改读会话令牌（移除硬编码 `TEXT_STYLE_NAME`，
    保留 `StyleId(0)` 回退）；TEXT/MTEXT/TOLERANCE/ATTDEF/SHAPE 全部接线；新增
    `crates/cad-app/src/tests/drawing/text/current_text_style.rs`（4 项：SETVAR 拒绝/接受、TEXT/MTEXT
    style 来自令牌、默认仍 Standard）。
  - `cad_status.currentProperties` 增 `textStyle`、`textStyleOptions`（图纸真实 style 表名）与可选
    `textHeight`（`ToolParameter::TextHeight` 的真实值；非正/不可读省略）；前端可选严格校验。
  - 新 `components/RibbonTextStyle.tsx`（`gallery.kind='textStyle'`，`TEXT_STYLE_GALLERY` 挂
    `ANNOTATE_TEXT_PANEL`）：Text Style 触发 + 列表（选择非当前行 → `SETVAR TEXTSTYLE <name>` 经真实
    命令漏斗）；文字高度输入（Enter/blur → `SETVAR TEXTSIZE <positive decimal>`，本地正数校验，显示 4 位
    小数）；`Find text` 输入（Enter → `findCommand(needle)` 生成的 `FIND <text>`，经 `shell.canCommand`
    准入后提交，空/控制字符/含 `=>` 本地拒绝）；无数据不渲染、无乐观镜像。原 10 个 Text 面板项顺序不变。
  - 中英新增 9 键（`ribbon.current_text_style{,.hint,.current,.list,.invalid_name}`、
    `ribbon.text_height{,.hint}`、`ribbon.find_text{,.hint}`）；新 `test/ribbon-text-style.test.ts`。
- **B. 图层列表右键菜单（官方 24 项）+ 图层行多选**：
  - `layers/layer-menu.ts` 重写：官方 24 项顺序/英文标签（`Show Filter Tree`, `Show Filters in Layer
    List`, `Set Current`, `New Layer`, `Rename Layer`, `Delete Layer`, `Change Description`,
    `Remove from Group Filter`, `Reset Xref Layer Properties for`, `Reconcile Layer`,
    `Remove Viewport Overrides For`, `New Layer Frozen in All Viewports`, `VP Freeze Layer`,
    `VP Thaw Layer in All Viewports`, `Isolate Selected Layers`, `Merge Selected Layer(s) To`,
    `Select All`, `Clear All`, `Select All But Current`, `Invert Selection`, `Invert Layer Filter`,
    `Layer Filters`, `Save Layer States`, `Restore Layer State`）。
  - 13 项真实动作：Show Filter Tree（与 filter 图标同一 `filtersOpen`，菜单 checked 同源）、
    Set Current / New Layer / Rename Layer / Delete Layer（既有行处理器）、Select All / Clear All /
    Select All But Current / Invert Selection（基于新增图层行多选）、Invert Layer Filter（与 Invert
    filter 同源 checked）、Layer Filters（打开 Filters 面板并聚焦）、Save Layer States / Restore Layer
    State（打开既有 Layer States Manager）。
  - 11 项未建模动作为禁用项：`ContextMenuItem` 新增可选 `pendingKey`，`ContextMenu` 把拒绝句作为
    title 展示，分发器不执行（Show Filters in Layer List、Change Description、Remove from Group
    Filter、Reset Xref Layer Properties for、Reconcile Layer、Remove Viewport Overrides For、New Layer
    Frozen in All Viewports、VP Freeze Layer、VP Thaw Layer in All Viewports、Isolate Selected Layers、
    Merge Selected Layer(s) To）。
  - **图层行多选**：新增 `layers/layer-row-selection.ts`（纯 set 运算）与 `layers/use-layer-row-selection.ts`；
    点击行/名称选中，Ctrl/Meta 切换，Shift 按锚点范围选择（Ctrl+Shift 叠加），Esc/空白清除，
    `.layers__row.is-selected` 高亮；右键未选中行先单选该行；删除/重命名/换文档后裁剪或清空。
  - 中英新增 35 键（24 label + 11 pending）；新 `test/layer-row-menu.test.ts`，同步
    `layer-manager-interactions.test.ts`。探针 `scripts/lib/autocad-ui-probe/scenario.js` 的
    Set Current 项匹配更新为新官方标签（`置为当前` / `Set Current`）。
- **C. Ribbon：Collaborate 与 Express Tools 选项卡**：
  - `RIBBON_TABS` 追加 `collaborate`（在 addins 之后，有 2024 About the Ribbon 图依据）与 `express`
    （在 collaborate 之后；2024 Help 只确认 “Express Tools tab”，无截图证明精确顺序）。当前 11 个页签：
    `file | home | insert | annotate | parametric | view | manage | output | addins | collaborate | express`。
  - Collaborate：`COLLABORATE_SHARE_PANEL`（`Share` / 共享）含 `Shared Views`（pendingKey 禁用项，无
    command，拒绝句明确“未建模共享视图；不会发送任何命令”）。
  - Express Tools：新 `ribbon/express-panels.ts`，6 个面板（分组为本构建按命令族自定，已在注释与
    fixture note 声明非官方布局）：Text（TORIENT, TCASE[T/U/L/S/G], TXT2MTXT, TEXTMASK, TEXTUNMASK）、
    Blocks（BCOUNT, BLOCK, BURST, BTRIM, BEXTEND, CLIPIT）、Modify（EXTRIM, TREX[TRIM/EXTEND],
    MPEDIT[CLOSE/OPEN/REVERSE], CDORDER, FLATTEN）、Dimension（DIMREASSOC）、Reports（XDLIST, XLIST,
    ACADINFO, EDITTIME, JULIAN）、Tools（SSX, ALIASEDIT, SYSVDLG, TFRAMES, DWGLOG）。所有可点 token 均
    为真实实现（非 refusal、在 HOST_NAMES、`isSupportedCommand` 为真）；命名拒绝/typed-only 命令不放
    可点按钮。既有 Annotate Text / Home Modify 的 Express 项保留。
  - 中英新增 11 键；新 `test/ribbon-express-tab.test.ts`（8 项）；更新 `autocad-structure.test.ts`、
    `text-commands.test.ts`、`test/fixtures/autocad-2024-drafting.json`。
- **D. 聚焦实机读回**（`docs/evidence/autocad-ui-2026-12-17/` 本地不提交）：
  `r3-text-panel-{dark,light}.png`、`r3-rowmenu-{dark,light}.png`、`r3-tabs-dark.png`。

### 第七十一轮验证（已运行）

| 命令 / 工具 | 结果 |
|---|---|
| `(cd apps/desktop-ui && npm test)` | exit 0；**2768 passed / 0 failed** |
| `cargo test -p cad-ui-core --lib --locked` | exit 0；**1143 passed / 0 failed / 1 ignored** |
| `cargo test -p cad-app --lib current_text_style` / `style_tables` / `extended_reports2` / `text` | **4 / 15 / 16 / 315 passed** |
| `cargo check --workspace --all-targets --locked` | exit 0 |
| `cargo fmt --all -- --check` | exit 0 |
| `npm run build` / `cargo build --locked -p app-linux --bin yacr --features tauri/custom-protocol` | exit 0 |
| `node scripts/autocad-ui-probe.cjs --theme dark` / `--theme light` | 均 **19/19 checks passed** |
| `node scripts/autocad-ui-os-probe.cjs --theme dark` / `--theme light` | 均 **9/9 checks passed** |
| 静态门禁：i18n **5632 keys** / file-size **5738** / naming / architecture（42）/ command-docs / tauri-capabilities / fixture-manifest（50）/ capture-full / baseline / `git diff --check` | 全部通过 |
| 聚焦读回 `r3-text-panel-{dark,light}`（`example01.dxf`，Annotate 页） | 面板标题 `文字`、trigger `当前文字样式：Standard`、2 个输入框、高度 `2.5000`；`STYLE NEW QA` 后列表 7 行（`Standard, textstyle0..4, QA`）；点 `QA` 后宿主 `currentProperties.textStyle='QA'`、trigger 回读 `QA`、菜单关闭；高度改 `3.5` 回车后宿主 `textHeight=3.5`、输入框 `3.5000` |
| 聚焦读回 `r3-rowmenu-{dark,light}`（`LAYER`，右键 `hatch` 行） | 菜单 24 项、11 项禁用；`Show Filter Tree` 关闭→复选框取消→再开恢复（filters 面板消失/回归）；`Select All` 8 行、`Clear All` 0 行、`Select All But Current` 7 行；最终菜单保持打开 |
| 聚焦读回 `r3-tabs-dark`（`example01.dxf`） | 页签 11 个：`文件, 常用, 插入, 注释, 参数化, 视图, 管理, 输出, 附加模块, 协作, Express 工具`；协作页 1 面板 `共享` 含禁用 `共享视图`；Express 页 6 面板 `文字(5)/块(6)/修改(5)/标注(1)/报告(5)/工具(5)` |

边界：许可 AutoCAD 截图仅作结构/措辞依据（仓库外，未提交），逐像素 baseline 仍 **NOT RUN**；
截图/探针为合成 DOM 事件或 Xvfb+X11 XTEST 虚拟显示，Wayland 原生/物理输入仍 **NOT VERIFIED**；
Windows/macOS/Android/iOS/Web 运行时 **NOT VERIFIED**。Text 面板：`Find text` 走 `FIND <text>` 报告式
命令（不是预填 FindReplaceDialog）；TEXTSIZE 的“当前文字样式固定高度时无效”规则未建模；TEXTSTYLE 为
会话令牌（不随图保存）。图层行菜单：11 项 xref/VP/说明/组过滤器/合并/隔离未建模保持 pending；图层多选
为本地视图状态；`Layer Filters` 映射为 Filters 面板显示/聚焦；Save/Restore Layer State 均打开 Layer
States Manager（尚无 Update/Edit/Rename/Import/Export）。Ribbon：Express Tools 面板分组/面板名无 2024
官方截图依据；Express 命令只选取仓库真实实现的子集；Collaborate 仅有 Share/Shared Views（pending），
未做其他 Collaborate 面板；Express Tools 页签精确顺序无 2024 截图证明。

## 74. 第七十二轮（2026-12-18）：多 lane——Object Snap 模式（OSMODE）与 Object Snap 页、Layer States Manager 对话框、Find and Replace 对话框

- **官方 2024 参考（仓库外只读）**：第 3 轮调研 `/tmp/opencode/autocad-2024-ref/NOTES-ROUND3.md`（r3-find-replace-dialog.png、
  r3-layer-states-manager.png）与第 4 轮调研 `NOTES-ROUND4.md`（27 张 `r4-*.png`，含 Select Color 3 页签、
  Select Linetype/Lineweight、Layer Filter Properties、Quick Select 官方布局、Properties 选中态分组、
  Status Bar 36+ 按钮顺序、Object Selection Filters / Load or Reload Linetypes / Hatch and Gradient 等后续素材）。
  - OSMODE 2024：Bitcode，初始 `4133`；位：1 Endpoint, 2 Midpoint, 4 Center, 8 Node, 16 Quadrant,
    32 Intersection, 64 Insertion, 128 Perpendicular, 256 Tangent, 512 Nearest, 1024 Geometric Center,
    2048 Apparent Intersection, 4096 Extension, 8192 Parallel, 16384 suppress running snaps。
  - Object Snap 页 14 项（左列 Endpoint, Midpoint, Center, Geometric Center, Node, Quadrant,
    Intersection；右列 Extension, Insertion, Perpendicular, Tangent, Nearest, Apparent intersection,
    Parallel）+ `Select All` / `Clear All`（`Turns on/off all running object snap modes`）。
  - Find and Replace 2024 截图（617×417）：`Find what` / `Replace with` / `Find where`（`Entire Drawing`）
    / `List results` / `Replace` `Replace All` `Find` `Done` `Help` / `Search Options` 8 项 / `Text Types` 6 项。
  - Layer States Manager 2024 截图：列 `Name/Space/Same as DWG/Description`；按钮 `New...`, `Update`,
    `Edit...`, `Rename`, `Delete`, `Import...`, `Export...`；`Restore options`；11 项
    `Layer properties to restore`；状态行 `Current layer state: "UNSAVED"`；底部 `Restore/Close/Help`。
- **A. Object Snap 模式（OSMODE）与 Drafting Settings Object Snap 页**：
  - `SessionState::osnap_mode: u16`，默认 **4133**（AutoCAD 初始值）；`osnap_mode_allows` 为共享过滤：
    `resolve_snap`（点击提交）与 `snap_hints_near_cursor`（hint 覆盖层）都按当前掩码过滤候选；
    `snap_enabled` 主开关仍优先返回空。位映射：endpoint 1, midpoint 2, center 4, quadrant 16,
    intersection 32, perpendicular 128；未建模位（8/64/256/512/1024/2048/4096/8192/16384）原样存储保留、
    不参与过滤（文档化）。**默认 4133 下仅 endpoint/center/intersection 生效**（midpoint/quadrant/
    perpendicular 默认关闭——AutoCAD 官方默认行为；extension 位未建模）。
  - `SETVAR OSMODE <0..=32767>`：加入 `MODELLED_VARIABLES` 与 `MODELLED_SYSTEM_VARIABLES`（23 项）；
    严格单整数，非法 `setvar.invalid_value`；会话状态、不写图形/revision/undo；Viewer 可写；
    `SYSVDLG OSMODE` 读取/APPLY/SAVE/RESTORE 同步（非法 `sysvdlg.invalid_value`）。
  - `cad_status.osnapMode` 投影（无文档会话核心 4133 / unsupported 0）；前端可选严格校验
    `0..=32767`，缺省时禁用模式控件。
  - Drafting Settings → Object Snap 页：顶部 `Object Snap On (F3)` 保留；官方两列 14 项顺序：
    **6 个真实**（Endpoint、Midpoint、Center、Quadrant、Intersection、Perpendicular）→ 勾选由掩码位决定，
    切换发 `SETVAR OSMODE <newmask>`，无乐观镜像；**8 个禁用**（Geometric Center、Node、Extension、
    Insertion、Tangent、Nearest、Apparent intersection、Parallel）显示已存位并带“未建模”标记与提示；
    `Select All` / `Clear All` 对 6 个已建模位执行 `mode | 183` / `mode & ~183`（保留未建模位；
    4133 → Clear All 得 4096）；`Object Snap Tracking On (F11)` 保留未建模提示；原有
    `unmodelled.object_snap_modes` 提示改为只列 8 个未建模模式。新增 23 i18n 键。
  - 受默认 4133 影响的既有测试处理：cad-app `aperture_token_widens_the_snap_pick_aperture` 显式开
    midpoint；`cached_snap_matches_the_uncached_reference_on_probe_points` 开全部 6 个建模位；
    cad-ui-core `status_projects_the_best_snap_candidate_kind_or_none` 显式开 quadrant；cad-host
    aperture 两测试开 quadrant；`p4_trace`/`p4_origin_dispatch` 夹具关闭对象捕捉；sysvdlg 值行数
    `18 → 19` 且含 OSMODE；新增 `host/tests/snap/osnap_mode_filters_snap_candidates.rs` 与前端
    `test/object-snap-modes.test.ts`。
- **B. Layer States Manager 对话框（对齐 2024 官方布局）**：
  - `LayerStatesDialog.tsx`（502 行）+ `layer-states.css` 重排：标题 `Layer States Manager`；列表列
    `Name` + `Layers`（宿主真实 `layerCount`）；官方 `Space`、`Same as DWG`、`Description` 无宿主数据
    **不渲染**并在列表下方显示可见说明 `layers.states.columns_omitted`（不伪造单元格）；
    右侧动作列按官方顺序 `New...`、`Update`、`Edit...`、`Rename`、`Delete`、`Import...`、`Export...`：
    **真实** = `New...`（聚焦内联名称表单，`LAYERSTATE SAVE <name>`）、`Delete`（二次确认 →
    `LAYERSTATE DELETE <name>`）；其余 5 项禁用 + 各自 pending `title` + 可见 pending 说明。
  - `Don't list layer states in Xrefs`、`Restore options` 2 项、`Layer properties to restore` 11 项
    （官方顺序）+ `Select All`/`Clear All`：全部禁用占位（不伪造勾选态），说明
    “LAYERSTATE 始终恢复整份快照，本构建不支持逐特性/恢复选项选择”；底部 `Restore`（真实）/
    `Close`（真实）/ `Help`（禁用+pending）+ 真实折叠/展开按钮（`aria-expanded`/`aria-controls`）。
  - 状态行诚实：`Current layer state: not tracked in this build`（宿主无当前状态概念，不用本地选中
    推测 `UNSAVED`）；保留 `cad_layer_states` 读取、cap 计数、错误/通知、Escape（先撤删除确认）、
    背景点击、删除确认、`onChanged`、`cad_waiting` 重试。14 个复选框全部 disabled。i18n 41 项新增/更新。
  - `test/layer-states.test.ts` 扩为 10 项；DOM 探针 scenario 更新 Restore/Delete 标签匹配，
    OS 探针 geometry 增测 Restore 按钮并改为真实点击（不再依赖 Tab 次序）。
- **C. Find and Replace 对话框（对齐 2024 官方布局）**：
  - `cad_status.findOptions: { matchCase, includeBlocks }` 可选块（`DraftingExtras::find_match_case()` /
    `find_include()`，有文档时投影、无文档省略）；Rust `tests_find_options.rs` 2 项；前端可选严格校验。
  - `FindReplaceDialog.tsx` 重排：标题 `Find and Replace`；`Find what:`、`Replace with:`、
    `Find where:`（只读 `Entire Drawing` + 禁用 Select Objects 按钮 + 说明）、`List results`（禁用+pending）、
    按钮行：折叠/展开圆按钮（真实本地状态，控制 Search Options + Text Types）、`Replace`（禁用+pending，
    宿主只有全部替换）、`Replace All`（→ `FIND <needle> => <replacement>`）、`Find`（→ `FIND <needle>`）、
    `Done`（关闭）、`Help`（禁用+pending）。
  - `Search Options` 8 项官方顺序：**真实** `Match case`（← `findOptions.matchCase`，切换发 `FINDMATCH`）、
    `Search blocks`（← `findOptions.includeBlocks`，切换发 `FINDINCLUDE`）——均以 cad_status 回显为准、
    无本地翻转；其余 6 项（Find whole words only / Use wildcards / Search xrefs / Ignore hidden items /
    Match diacritics / Match half or full width forms）禁用 + pending 标记；`Text Types` 6 项官方顺序
    全部禁用 + pending（本构建 FIND 覆盖文字/多行文字，Text Types 过滤未建模）。保留 portal/
    role=dialog/aria-modal、Escape、背景点击、初始焦点、错误行、`findReplaceErrorKey`、准入、busy 与
    命令行预览技术行。i18n 新增/更新 42 键；`test/find-replace.test.ts` 扩为 8 项。
- **D. 图表/实机读回**（`docs/evidence/autocad-ui-2026-12-17/` 本地不提交）：
  `r4-osnap-{dark,light}.png`、`r4-layerstates-{dark,light}.png`、`r4-findreplace-{dark,light}.png`。

### 第七十二轮验证（已运行）

| 命令 / 工具 | 结果 |
|---|---|
| `(cd apps/desktop-ui && npm test)` | exit 0；**2779 passed / 0 failed** |
| `cargo test -p cad-ui-core --lib --locked` | exit 0；**1147 passed / 0 failed / 1 ignored** |
| `cargo test -p cad-app --lib --locked` | exit 0；**3998 passed / 0 failed / 3 ignored** |
| `cargo check --workspace --all-targets --locked` | exit 0 |
| `cargo fmt --all -- --check` | exit 0（lane 新增测试先经 `cargo fmt --all`） |
| `npm run build` / `cargo build --locked -p app-linux --bin yacr --features tauri/custom-protocol` | exit 0 |
| `node scripts/autocad-ui-probe.cjs --theme dark` / `--theme light` | 均 **19/19 checks passed** |
| `node scripts/autocad-ui-os-probe.cjs --theme dark` / `--theme light` | 均 **9/9 checks passed**（更新 geometry + Restore 点击后） |
| 静态门禁：i18n **5731 keys** / file-size **5746+** / naming / architecture（42）/ command-docs / tauri-capabilities / fixture-manifest（50）/ capture-full / baseline / `git diff --check` | 全部通过 |
| `cargo test -p cad-host --lib --locked`（lane 运行） | 566 passed，**1 项既有失败** `tests::vendor_views::vendor_snapshot_switches_between_plan_and_spatial_with_view_mode`（lane 在 HEAD 临时 worktree 复现为既有，与本轮改动无关；本机复跑同样失败，未修改） |
| 聚焦读回 `r4-osnap-{dark,light}`（`DSETTINGS` → Object Snap 页） | 初始 `osnapMode=4133`、`snapEnabled=true`；14 复选框顺序与官方一致：endpoint/center/intersection checked+enabled、extension checked+disabled、8 个未建模项 disabled、midpoint/quadrant/perpendicular unchecked+enabled；点 Midpoint 后 `4135`（checked=true）；Select All → `4279`；Clear All → `4096`；再 Select All → `4279` |
| 聚焦读回 `r4-layerstates-{dark,light}`（`LAYER` → Layer States Manager） | 标题 `图层状态管理器`；列 `["名称","图层数"]`；组 `["图层状态","恢复选项","要恢复的图层特性"]`；状态行 `当前图层状态：本构建不追踪`；按钮：`新建...`/`删除`/`关闭` 可用，`更新`/`编辑...`/`重命名`/`导入...`/`导出...`/`帮助`/`全选`/`清除全部`/`恢复`（无选中）禁用；14 个复选框全部 disabled |
| 聚焦读回 `r4-findreplace-{dark,light}`（`FIND`） | 标题 `查找和替换`；按钮 `替换`(disabled)/`全部替换`/`查找`/`完成`/`帮助`(disabled)；8 个 Search Options：`match_case` enabled(false)、`search_blocks` enabled(true)、其余 6 项 disabled（“未建模”文案）；6 个 Text Types 全部 disabled；初始 `{matchCase:false, includeBlocks:true}`；点 Match case → `{true,true}` 且 checkbox 同步；点 Search blocks → `{true,false}`；再切回恢复 `{false,true}` |

边界：许可 AutoCAD 截图仅作结构/措辞依据（仓库外，未提交），逐像素 baseline 仍 **NOT RUN**；
截图/探针为合成 DOM 事件或 Xvfb+X11 XTEST 虚拟显示，Wayland 原生/物理输入仍 **NOT VERIFIED**；
Windows/macOS/Android/iOS/Web 运行时 **NOT VERIFIED**。Object Snap：只有 6 类候选被引擎认识，其余
OSMODE 位存储保留但不生效；默认 4133 只启用 endpoint/center/intersection；OSMODE 为会话令牌
（不持久化）。Layer States Manager：列 `Space`/`Same as DWG`/`Description`、`Update`/`Edit`/`Rename`/
`Import`/`Export`、恢复选项与逐属性勾选、当前状态行均未建模（不显示/禁用+说明）；Layer States 仍
会话级 cap 32。Find and Replace：`Find where` 固定整图、`List results`、单次 `Replace`、`Help`、
6 个 Search Options 与 6 个 Text Types 未建模（禁用+说明）；`Find`/`Replace All` 仍为 `FIND ...` /
`FIND ... => ...` 命令语义。既有 cad-host vendor 视图测试失败为 HEAD 既有问题（未在本轮修复）。

## 75. 第七十三轮（2026-12-18）：多 lane——Quick Select 对话框、图层属性单元格编辑器、Properties 选中态与状态栏对齐

- **官方 2024 参考（仓库外只读）**：第 4 轮调研 `NOTES-ROUND4.md` + `r4-*.png`
  （`r4-quick-select-dialog.png`、`r4-select-linetype-dialog.png`、`r4-lineweight-dialog.png`、
  `r4-properties-selected-circle.png`、`r4-status-bar-default-2024.png`、`r4-status-bar-customize-menu.png`）；
  第 5 轮调研 `NOTES-ROUND5.md`（837 行）+ 9 张 `r5-*.png`（Purge 2024 DYK 两视图、Plot/Add Page Setup、
  Import Page Setups、Publish Page Setup、Overkill 等）与 `r5-pages/`、`r5-img/`。
- **A. Quick Select 对话框（`QuickSelectDialog.tsx` / `quick-select.ts` / `quick-select.css`）**：
  - 按 2024 截图重排字段：`Apply to`（真实 scope 两值：`Entire drawing` / `Current selection`）+ 选择对象
    图标按钮（禁用+pending）→ `Object type`（宿主 `QSELECT` 的 `object_type` 恒为 None → 只读禁用显示
    `Multiple` + 提示；Properties 中保留真实 `Object type`(TYPE) 属性）→ `Properties` 列表框（官方相对顺序的
    6 个宿主属性 `Color, Layer, Linetype, Linetype scale, Lineweight, Transparency`；`Plot style`/
    `Hyperlink` 为禁用占位“未建模”行；其后“本构建额外”区 `Object type, Space, Text, Block name`；
    role=listbox/option + roving + ↑↓/Home/End）→ `Operator`（`= Equals` 等官方措辞）→ `Value`
    （文本输入 + hint；空值/双引号/`*` 语义保留）→ `How to apply` 两个单选（`Include in new selection set` /
    `Exclude from new selection set`）→ `Append to current selection set` 复选框 → `OK/Cancel/Help`
    （Help 禁用+pending）。
  - 模型由 `apply` 改为 `method: include|exclude` + `append: boolean`；命令映射：include→无后缀、
    include+append→`APPEND`、exclude→`EXCLUDE`、scope selection 追加 `SELECTION`；宿主文法无法表达
    EXCLUDE+APPEND → 选 Exclude 时禁用 Append 并重置并说明（测试固定）；保留 `Command line` 预览行。
    中英新增/更新 23 键；`test/quick-select.test.ts` 6 项。
- **B. 图层属性单元格编辑器（`LayerRowItem.tsx` + 三个新对话框 + `layer-attributes.ts`）**：
  - Linetype / Lineweight / Transparency 三格改为真实 `<button>`（保留原 class/data-column/data-frozen 与
    文本；aria-haspopup=dialog/aria-expanded/aria-disabled；busy 忽略；关闭后焦点归还），点击打开 portal
    模态对话框；写入全部复用既有 `onToggleFlag` → LayersPalette `writeProperty` → `store.setProperty`
    单飞路径，无新 IPC、无本地乐观镜像。`LayersPalette.tsx` 未改（保持 982 行）。
  - **Select Linetype**：`linetypeOptions` 去 ByLayer/ByBlock/空/重复后的真实表名列表；列头保留官方
    `Linetype | Appearance | Description`（后两列无宿主数据 → `—` + 说明不伪造图案/描述）；`Load...`、
    `Help` 禁用+pending；OK 写 `linetype`。
  - **Lineweight**：`lineweightOptions` 过滤出 layer 语法合法项（ByLayer/Default + 0.00–2.11 mm 的
    1/100 mm 整数字符串，剔除 ByBlock）；按官方样式显示 `0.00 mm` 等并带比例样例线；`Original:`/`New:`
    预览；OK 写 1/100 mm 整数（如 0.35 mm → `35`）。
  - **Layer Transparency**：`Transparency Value` 0–90 输入，本地校验空/整数/范围，错误 `role=alert`，
    OK 写 `transparency` 百分比整数；说明图层表本身接受 0–100 而本对话框按 2024 限 0–90。
  - `layer-attribute-dialogs.css`；中英新增 29 键并更新 `layers.attributes.hint`；新增
    `test/layer-attribute-editors.test.ts`，更新 `layer-attributes.test.ts`。
- **C. Properties 选中态分组与状态栏对齐**：
  - Properties：`entity` 组标签改为 `General`（en）/`常规`（zh）；`display` 组行并入 `General`；分组顺序
    `General → Geometry → Text → Parameters`（BIM 仍按既有规则在 Parameters 后）；General 行顺序
    `color → layer → linetype → linetype_scale → lineweight → transparency → 其余宿主行`；补
    `linetype_scale` 目录标签；未建模行（Plot style/Hyperlink/Thickness、3D Visualization/Material）不伪造，
    选中态下方显示可见说明 `properties.selected.unmodelled_note`（中英）。
  - Status bar：drafting chip 顺序改为官方相对序 `Grid (F7) → Snap (F9) → Ortho (F8) → Object Snap (F3)`
    （snapKind 读白与 hoverPreview 扩展仍在其后）；状态词+坐标之后新增只读空间 chip
    `.statusbar__space`（`data-space=model|paper`，显示 `模型` 或活动布局名；无切换交互）；最右端新增真实
    Customization 图标按钮 `.statusbar__customize`（复用 `statusBarCustomizeMenu` 模型与
    `StatusBarContextMenu`；`useStatusBarContextMenu` 新增 `onCustomizeClick` 用按钮 rect 作 anchor；
    右键行为不变；`STATUS_BAR_ITEM_IDS` 13 项不变）。中英新增 3 键。
  - 测试：`properties-view.test.ts`、`properties.test.ts`、`statusbar.test.ts`、`statusbar-customize.test.ts`
    更新。
- **D. 实机读回**（`docs/evidence/autocad-ui-2026-12-17/` 本地不提交）：
  `r5-quickselect-{dark,light}.png`、`r5-layer-editors-{dark,light}.png`、`r5-chrome-{dark,light}.png`。

### 第七十三轮验证（已运行）

| 命令 / 工具 | 结果 |
|---|---|
| `(cd apps/desktop-ui && npm test)` | exit 0；**2799 passed / 0 failed** |
| `cargo test -p cad-ui-core --lib --locked`（无 Rust 源码改动，仅 i18n 重新嵌入） | exit 0；**1147 passed / 0 failed / 1 ignored** |
| `npm run build` / `cargo build --locked -p app-linux --bin yacr --features tauri/custom-protocol` | exit 0 |
| `node scripts/autocad-ui-probe.cjs --theme dark` / `--theme light` | 均 **19/19 checks passed** |
| `node scripts/autocad-ui-os-probe.cjs --theme dark` / `--theme light` | 均 **9/9 checks passed** |
| 静态门禁：i18n **5777 keys** / file-size **5749+** / naming / architecture（42）/ command-docs / tauri-capabilities / fixture-manifest（50）/ capture-full / baseline / `git diff --check` | 全部通过 |
| 聚焦读回 `r5-quickselect-{dark,light}`（`QSELECT`） | 标题 `快速选择`；标签 `应用到/对象类型/特性/运算符/值/如何应用`；scope 选项 `整个图形/当前选择`；对象类型 `multiple` 且 disabled；Properties 列表 `颜色,图层,线型,线型比例,[打印样式 未建模],线宽,透明度,[超链接 未建模],对象类型,空间,文字,块名`；运算符 8 项官方措辞；按钮 `确定`(disabled until value)/`取消`/`帮助`(disabled)；选 Color + 值 `Red` → 预览 `QSELECT COLOR = Red`、OK 可用；选 Exclude → 预览 `QSELECT COLOR = Red EXCLUDE`、Append 禁用 |
| 聚焦读回 `r5-layer-editors-{dark,light}`（`LAYER`，行 `hatch`） | 初始 `{lineweight:13, transparency:0, linetype:Continuous}`；Lineweight 对话框标题 `线宽`、26 行（`ByLayer, Default, 0.00 mm, 0.05 mm…`），选 `0.35 mm` OK 后宿主 `lineweight=35`；Transparency 输入 `40` OK 后 `transparency=40`；Select Linetype 标题 `选择线型`、19 行，选 `DASHEDX2` OK 后 `linetype=DASHEDX2`；对话框关闭 |
| 聚焦读回 `r5-chrome-{dark,light}`（`example01.dxf`，`SELECTALL` + `PROPERTIES`） | 状态栏 chip 顺序 `栅格,捕捉,正交,对象捕捉,悬停预览,…`；空间 chip `模型`/`data-space=model`；Customization 按钮存在且点击打开菜单 16 项；属性分组 `常规` 行序 `颜色,图层,线型,线宽,透明度,对象 ID,句柄,类型`；未建模说明 `本构建未建模、未显示：打印样式、超链接、厚度；三维可视化（材质）。` |

边界：许可 AutoCAD 截图仅作结构/措辞依据（仓库外，未提交），逐像素 baseline 仍 **NOT RUN**；
截图/探针为合成 DOM 事件或 Xvfb+X11 XTEST 虚拟显示，Wayland 原生/物理输入仍 **NOT VERIFIED**；
Windows/macOS/Android/iOS/Web 运行时 **NOT VERIFIED**。Quick Select：Object type 独立字段/对话框内拾取
对象/值下拉/Plot style/Hyperlink/Help 未建模；EXCLUDE+APPEND 不可表达（Exclude 时禁用 Append）；
保留命令预览技术行。图层编辑器：Appearance/Description 显示破折号并说明（无宿主线型样例/描述）；
`Load...`/Help 禁用；透明度对话框限 0–90（宿主 0–100，91–100 当前值显示但不可提交）；不新增 host 能力。
Chrome：空间 chip 只读；Customization 菜单仅真实可切换项；Properties 未建模 General 行与 3D
Visualization 不显示；Text/BIM/Parameters 为扩展分组。本轮无 Rust 源码改动（仅 i18n JSON）；cad-host
既有 vendor 测试失败未涉及、未修复。

## 76. 第七十四轮（2026-12-18）：多 lane——Purge 对话框、Layer Settings 对话框、Select Color 三页签

- **官方 2024 参考（仓库外只读）**：`/tmp/opencode/autocad-2024-ref/r2-purge-dialog-*.png`、`r5-purge-*.png`、
  `r2-layer-settings-dialog.png`、`r4-select-color-*.png`、`NOTES-ROUND4.md`/`NOTES-ROUND5.md`
  （Purge 两视图标签/顺序、Layer Settings 五组字段、Select Color 三页签内容）；第 6 轮调研在
  `NOTES-ROUND6.md`（Options/Page Setup Manager/图层过滤器/属性顶栏/Grip 等，只读仓库外产物）。
- **A. Purge 对话框（`PurgeDialog.tsx` + `commands/purge-dialog.ts` + `purge-dialog.css`）**：
  - 裸 `PURGE` 通过 chrome-local selector（`localSelectorFor` → `{kind:'purge'}`）打开新
    `chrome/surfaces.ts` 的 `purge` surface；`PURGE LAYER|BLOCK|STYLE|LINETYPE` 与 `-PURGE`、
    `PURGEAECDATA` 不被拦截；`PURGE` 仍保留在 `ARGUMENT_COMMANDS`。无文档时对话框显示
    `purge.no_document` 并禁用清理动作。
  - 布局对齐 2024：标题 `Purge`；页签 `Purgeable Items` / `Find Non-Purgeable Items`；
    `Named Items Not Used` 树按官方 15 类顺序（`Blocks, Detail view style, Dimension styles, Groups,
    Layers, Linetypes, Materials, Mline styles, Multileader styles, Plot styles, Section view style,
    Shapes, Table styles, Text styles, Visual styles`）+ `All items` 三态根复选框；**4 个建模类别**
    `Blocks`/`Layers`/`Linetypes`/`Text styles` 真实可勾选（默认全选），其余 11 类禁用占位 +
    “未建模”标记；树不展开单个候选项（无宿主读取，可见说明“按类别清理，不列单个候选项/数量”）；
    `Preview` 占位；`Options`（`Confirm each item to be purged`、`Purge nested items`）与
    `Purge Unnamed Objects`（`Zero-length geometry`、`Empty text objects`、`Orphaned data`）禁用+pending；
    `Find Non-Purgeable Items` 视图树头 `Named Items In Use` 与 `Possible Reasons`/`Details`/`Select Objects`
    为禁用占位 + pending。
  - 真实动作：`Purge Checked Items` → 对勾选类别顺序提交 `PURGE BLOCK|LAYER|LINETYPE|STYLE`
    （经 `shell.submitCommand`）；`Purge All` → 四条全提交（**不提交裸 PURGE**，避免重新打开对话框）；
    提交后对话框保持打开并显示已提交说明（不宣称清理成功，结果以宿主命令/错误通道为准）；`Close`
    关闭；`Help` 禁用+pending；busy 防重入；portal/role=dialog/aria-modal/Tab 陷阱/Escape/背景点击/
    焦点归还。中英新增 55 个 `purge.*` 键；新 `test/purge-dialog.test.ts`（8 项）并更新受影响测试。
- **B. Layer Settings 对话框（`LayerSettingsDialog.tsx` + `layer-settings-dialog.css`）**：
  - `LayersPaletteTools.tsx` 在 Refresh 之后新增 Settings 齿轮按钮（`.layers__settings-trigger`，
    aria-haspopup/aria-expanded），打开 palette-local portal 对话框（参照 LayerStatesDialog；Escape/
    背景关闭/焦点归还）。既有工具栏按钮与顺序不变。
  - 对话框按 2024 截图 729×593 渲染五组：`New Layer Notification`（`Evaluate new layers added to
    drawing`、`Evaluate new xref layers only`/`Evaluate all new layers`、`Notify when new layers are
    present`、`Open/Save/Attach/Reload xrefs/Insert/Restore layer state/Display alert for plot when new
    layers are present`）、`Isolate Layer Settings`（`Setting for layers not isolated`：`Lock and fade`
    `50%` / `Off`；`In paper space viewport use`：`Off`/`VP Freeze`）、`Xref Layer Settings`
    （`Retain overrides to xref layer properties`、`Xref layer properties to reload (except overrides)`、
    11 项复选网格 `On/Off|Color` 等、`Don't retain overrides…`、`Treat xref object properties as
    ByLayer`）、`Override Display Settings`（`Enable layer property overrides background color` +
    `Viewport override background color:`/`Xref override background color:` 色块 `#6AB6E2` + 下拉
    `106,182,226`）、`Dialog Settings`（`Apply layer filter to layer toolbar`、`Indicate layers in use`）；
    底部 `OK`（初始焦点）/`Cancel` 仅关闭、`Help` 禁用+pending。
  - 宿主无这些设置模型 → 顶部可见 `layers.settings.pending_note`，**37 个 input/select 全部 disabled**
    （仅以 `defaultChecked` 展示官方参考默认值），无任何 onChange 写；标签按官方截图原文（含
    `Indicate layers in use`）。中英新增 55 个 `layers.settings.*` 键；新 `test/layer-settings-dialog.test.ts`
    （7 项）。
- **C. Select Color 三页签（`ColorChooser.tsx` + 新 `color/true-color.ts` + `style.css` 的 chooser 段）**：
  - 在既有锚定 popover 内新增官方三页签 `Index Color`（默认）→ `True Color` → `Color Books`
    （role=tablist/tab/tabpanel、tab roving、箭头/Home/End）；保留锚定测量/翻转、无 backdrop、外部点击
    不吞事件、Escape/trigger 切换、网格 roving、符号与 `custom` 自由输入、既有 class 与调用方 API。
  - Index 页：保留符号 + ACI 网格 + custom 输入/写入语法；新增真实读数 `Index color: N` 与
    `Red, Green, Blue: r,g,b`（由当前 value 推导）。
  - True Color 页：`Hue/Saturation/Luminance`（0–360/0–100/0–100）与 `Red/Green/Blue`（0–255）字段，
    HSL↔RGB 双向同步、本地校验；色块预览 + 小写 `#rrggbb` 读数；**仅当调用方 `custom` 存在且接受
    `#rrggbb` 时可用**（`onPick(custom(hex))`，不绕过 caller 语法）；否则该页禁用并显示说明。图层
    行/详情（`colorPayload`）可用；Properties/Ribbon current color（无 custom）禁用说明。
  - Color Books 页：禁用只读 `Color book` 占位 + pending 说明（无颜色簿模型，不列假颜色）。
  - 仍为锚定 popover（非 modal，无 OK/Cancel/Help、旧/新色块对照）；中英新增/更新 24 键；
    新 `test/color-chooser-tabs.test.ts`。
- **D. 实机读回**（`docs/evidence/autocad-ui-2026-12-17/` 本地不提交）：
  `r6-purge-{dark,light}.png`、`r6-layersettings-{dark,light}.png`、`r6-colorchooser-{dark,light}.png`。

### 第七十四轮验证（已运行）

| 命令 / 工具 | 结果 |
|---|---|
| `(cd apps/desktop-ui && npm test)` | exit 0；**2829 passed / 0 failed** |
| `cargo test -p cad-ui-core --lib`（无 Rust 源码改动，仅 i18n 重新嵌入；`cargo build` 通过） | 本轮未重跑（前轮 1147 passed/1 ignored；改动仅 i18n JSON） |
| `npm run build` / `cargo build --locked -p app-linux --bin yacr --features tauri/custom-protocol` | exit 0 |
| `node scripts/autocad-ui-probe.cjs --theme dark` / `--theme light` | 均 **19/19 checks passed** |
| `node scripts/autocad-ui-os-probe.cjs --theme dark` / `--theme light` | 均 **9/9 checks passed** |
| 静态门禁：i18n **5910 keys** / file-size **5753+** / naming / architecture（42）/ command-docs / tauri-capabilities / fixture-manifest（50）/ capture-full / baseline / `git diff --check` | 全部通过 |
| 聚焦读回 `r6-purge-{dark,light}`（`PURGE`） | 标题 `清理`；页签 `可清理项目/查找不可清理项目`；树顺序 15 类（4 建模类 enabled 默认勾选，11 类 `unmodeled` 禁用）；组 `预览/选项/清理未命名对象` + 非可清理视图 `预览/可能的原因/详细信息`；按钮 `清理已勾选项目/全部清理/关闭` 可用、`帮助` 禁用；取消勾选 `图层` 后点 `清理已勾选项目` → 宿主 commandLog 尾部 3 条 `PURGE`（= BLOCK/LINETYPE/STYLE 三条），对话框保持打开 |
| 聚焦读回 `r6-layersettings-{dark,light}`（`LAYER` → Settings 按钮） | 标题 `图层设置`；5 组 `新图层通知/隔离图层设置/外部参照图层设置/替代显示设置/对话框设置`；37 个 input/select **全部 disabled**；按钮 `确定/取消` 可用、`帮助` 禁用；pending 说明可见；trigger `aria-expanded=true` |
| 聚焦读回 `r6-colorchooser-{dark,light}`（`LAYER` → hatch 颜色触发） | 页签 `索引颜色(选中)/真彩色/颜色簿`；Index 读数 `索引颜色：—`、`红、绿、蓝：0,255,0`；切到真彩色后 RGB 字段可用（`0/255/0`）；输入 `255/127/0` → 读数 `真彩色值 #ff7f00`；点应用 → 宿主 `hatch.color = {aci:null, rgb:'#ff7f00'}`；截图停在真彩色页 |

边界：许可 AutoCAD 截图仅作结构/措辞依据（仓库外未提交），逐像素 baseline 仍 **NOT RUN**；
截图/探针为合成 DOM 事件或 Xvfb+X11 XTEST 虚拟显示，Wayland 原生/物理输入仍 **NOT VERIFIED**；
Windows/macOS/Android/iOS/Web 运行时 **NOT VERIFIED**。Purge：无逐项候选/计数/Preview/使用原因读取，
`Options`/未命名对象/Non-Purgeable 视图未建模；按类别清理不等同逐项 Purge；提交后不读回清理结果。
Layer Settings：宿主无这些设置模型，全部控件只读禁用（官方参考默认值占位）；无运行时写入或读取。
Select Color：仍为锚定 popover（非 modal，无 OK/Cancel/Help、旧/新色块）；True Color 无官方色域方块/
亮度滑条/`Color model` 下拉；仅传 `custom` 的调用方可用真彩色；Color Books 未建模。

## 77. 第七十五轮（2026-12-18）：多 lane——Options 官方框架、Page Setup Manager、图层过滤器面板、Properties 顶栏

- **官方 2024 参考（仓库外只读）**：`/tmp/opencode/autocad-2024-ref/NOTES-ROUND6.md` §1–§4 +
  `r6-options-*.png`、`r6-page-setup-manager.png`、`r6-page-setup-dialog.png`、`r6-layout-*-menu-2024.png`、
  `r6-layer-filters-pane-2024.png`、`r4-layer-filters-pane.png`、`r6-properties-controls-numbered.png`、
  `r6-properties-topbar-crop.png`。
- **A. Options 对话框官方框架（`OptionsDialog.tsx` + 新 `options.css` + `options/options-tables.ts` 等）**：
  - 顶部水平页签条（`role=tablist`，Left/Right/Home/End roving），官方 10 页签顺序 + 本构建扩展 `plugins`：
    `Files → Display → Open and Save → Plot and Publish → System → User Preferences → Drafting →
    3D Modeling → Selection → Profiles → Plugins`（zh：文件/显示/打开和保存/打印和发布/系统/用户系统配置/
    绘图/三维建模/选择集/配置/插件）。
  - 顶部信息行 `Current profile:`（显示 `—` + “此宿主未建模”，不伪造 profile 名）与 `Current drawing:`
    （真实 `documentLabel`）；底部官方顺序 `OK` / `Cancel` / `Apply` / `Help`（Help 禁用+pending）。
  - 字段归类（全部保留且可编辑、settings keys 不变）：display 保留；原 drafting 拆为 `drafting`
    （对象捕捉、捕捉间距、3D 旋转灵敏度/极点行为/双指手势——3D Modeling 为壳故留此）与 `selection`
    （悬停预览、拾取框大小、对象捕捉靶框、左键拖动平移）；原 plot → plot；原 files 拆分：dxfVersion/
    acisVersion/recoveryInterval/importMaxMeshEdges → `openSave`、drawingUnit/displayUnit/unitPrecision →
    `user`、fontsDir/fontsDirEffective → `files`（真实可编辑）；原 user → user。新壳页 `system`/
    `modeling3d`/`profiles` 与 `files` 其余官方分组显示 pending notice + 官方分组参考列表，无可写控件。
  - 旧页签 id 兼容映射（`options-draft.ts` `resolveOptionsTabId` + `OPTIONS_TAB_ALIASES`）：
    `draftingSelection`→drafting、`openAndSave`→openSave、`unitsFiles`/`units`→user、`modeling`→modeling3d；
    未知 id 落首个页签。新增 `options-pending.ts`；`test/options-dialog-shell.test.ts` 8 项 +
    更新 8 个 options 测试。中英 20 键更新/新增。
- **B. Page Setup Manager（新 `PageSetupManagerDialog.tsx` + `cad/page-setup.ts` + 布局菜单）**：
  - 裸 `PAGESETUP` → Manager（surface `pageSetup` 渲染目标改为 Manager；`PAGESETUP <layout> ...` 不变）。
    Manager 布局：标题 `Page Setup Manager`；`Current layout:`（模型 / 当前 paper 布局名 / 无文档 `—`）；
    `Page setups` 列表来自真实 `cad_status.layouts`（`*Layout1*` 等 + `Current` 标记）；`Current page setup:
    <None>`（命名页面设置未建模，真实空值）；`Selected page setup details` 显示真实 paper 名称/宽/高/
    打印比例/旋转，`Device name`/`Plotter`/`Plot style table`/`Plot area`/`Where`/`Description` 禁用占位；
    `Display when creating a new layout` 禁用占位+pending；按钮 `Set Current`（真实：`SPACE #<id>`/
    `MODEL` 与布局标签同路径，仅非当前且 supported）、`New...`/`Import...`/`Help` 禁用+pending
    （已核对 PSETUPIN 仅同图复制、跨图未实现）、`Modify...` → 既有 `PageSetupDialog`（新增可选
    `initialLayout` 预选所选布局，表单原行为不变）、`Close`。
  - 布局标签右键菜单在 Activate/Rename/Copy/Delete 之后、Plot/Export 之前新增真实
    `Page Setup Manager...`（id `layout.page_setup_manager`，调用 `openPageSetup()` 与裸 PAGESETUP
    同一 Manager）；官方截图中其余缺失项本轮省略未加假入口。35 i18n 键；`page-setup.test.ts`、
    `layout-context-menu.test.ts` 更新。
- **C. 图层过滤器面板（`LayersFilterPane.tsx` + `layers/layer-filter.ts` + 新 `layers/layer-filter-menu.ts`）**：
  - 面板顶部按官方顺序显示 7 个预定义：`All`（真实）、`All non-Xref Layers`（真实=全部行，title 说明
    外部参照层未建模、当前均为非参照层）、`All Used Layers`（真实复用 used）、`Xref`、`Xref Overrides`、
    `Viewport Overrides`、`Unreconciled New Layers`（禁用+pending）；之后次级分组“本构建状态过滤器”
    `on/off/frozen/locked/overridden` 真实；`Invert Filter` 复选框与 `data-filter`/`aria-pressed` 保留。
  - 面板头部新增 `New Property Filter`、`New Group Filter` 禁用+pending 按钮。
  - Filter List 右键菜单（共享 `ContextMenu`；右键或 ContextMenu/Shift+F10）：官方 12 顶层项 + 子项
    （Visibility→Off/On/Thaw/Freeze；Lock→Lock/Unlock；Viewport→VP Freeze/VP Thaw；Isolate Group→
    All Viewports/Active Viewport Only；Select Layers→Add/Replace）；**真实 6 项**：Visibility 的 Off/On/
    Thaw/Freeze 与 Lock 的 Lock/Unlock 经 `sharedLayersStore().setProperty` 顺序写当前过滤器匹配层的
    `off`/`frozen`/`locked`（无匹配层或 busy 时禁用）；其余全部禁用+pending。`LayersPalette.tsx` 未改
    （982 行）。46 i18n 键；`layer-filter.test.ts`、`layers-filter-pane.test.ts` 更新 + 新
    `layer-filter-menu.test.ts`。
- **D. Properties 顶栏（`PropertiesPalette.tsx` + `properties-palette.css`）**：
  - 新 `.properties__topbar`：`Object Type` 只读组合框（`<output role=combobox aria-readonly=true>`，
    沿用真实 `contextLabel`/`countLabel`，无选项/无 chevron）→ 三图标按钮官方顺序
    `Toggle Value of PICKADD Sysvar`（禁用+pending）、`Select Objects`（禁用+pending）、
    `Quick Select`（真实 `openQuickSelect`，从 head-actions 迁入且全文件仅一处）；头部 close/quick
    open_full 保留；quick 变体不渲染三按钮。7 i18n 键；`properties.test.ts` 更新。

### 第七十五轮验证（已运行）

| 命令 / 工具 | 结果 |
|---|---|
| `(cd apps/desktop-ui && npm test)` | exit 0；**2851 passed / 0 failed** |
| `cargo test -p cad-ui-core --lib --locked`（仅 i18n 重新嵌入） | exit 0；**1147 passed / 0 failed / 1 ignored** |
| `npm run build` / `cargo build --locked -p app-linux --bin yacr --features tauri/custom-protocol` | exit 0 |
| `node scripts/autocad-ui-probe.cjs --theme dark` / `--theme light` | 均 **19/19 checks passed** |
| `node scripts/autocad-ui-os-probe.cjs --theme dark` / `--theme light` | 均 **9/9 checks passed** |
| 静态门禁：i18n **6013 keys** / file-size **5760+** / naming / architecture（42）/ command-docs / tauri-capabilities / fixture-manifest（50）/ capture-full / baseline / `git diff --check` | 全部通过 |
| 聚焦读回 `r7-options-{dark,light}`（`OPTIONS`） | 11 页签顺序 `文件,显示,打开和保存,打印和发布,系统,用户系统配置,绘图,三维建模,选择集,配置,插件`；信息行 `当前配置：—此宿主未建模`、`当前图形：…example01.dxf`；Selection 字段 `悬停预览,拾取框大小,对象捕捉靶框,左键拖动平移`；Drafting 字段 `对象捕捉,捕捉间距,三维旋转灵敏度,…`；System 壳页 pending 说明可见 |
| 聚焦读回 `r7-pagesetup-{dark,light}`（`PAGESETUP`） | 标题 `页面设置管理器`；当前布局 `模型`；列表 `*Layout1*`,`*Layout2*`；按钮 `关闭` 可用、`帮助` 禁用；详情 `设备名称/绘图仪/打印样式表/纸张名称 ISO_A4_(210.00_x_297.00_MM)/宽度 210 mm/高度 297 mm/打印比例 1:1/旋转 0°`；`修改...` 真实打开 Page Setup 表单（随后关闭，截图停在 Manager） |
| 聚焦读回 `r7-layerfilters-{dark,light}`（`LAYER`） | 预定义 `全部/所有非外部参照图层/所有已使用图层`（真实）+`外部参照/外部参照替代/视口替代/未协调的新图层`（禁用 pending）；分组 `本构建状态过滤器`；工具栏 `新建特性过滤器/新建组过滤器` 禁用；右键菜单父项与子项按官方序，`关闭/打开/解冻/冻结/锁定/解锁` 可用，其余 pending |
| 聚焦读回 `r7-topbar-{dark,light}`（`PROPERTIES`） | 顶栏 context `未选择`（role=combobox、aria-readonly=true）；按钮顺序 `切换 PICKADD 系统变量值`(禁用)、`选择对象`(禁用)、`快速选择`(可用)；点击 Quick Select 真实打开 `.quick-select` 对话框 |

边界：许可 AutoCAD 截图仅作结构/措辞依据（仓库外未提交），逐像素 baseline 仍 **NOT RUN**；
截图/探针为合成 DOM 事件或 Xvfb+X11 XTEST 虚拟显示，Wayland 原生/物理输入仍 **NOT VERIFIED**；
Windows/macOS/Android/iOS/Web 运行时 **NOT VERIFIED**。Options：`system`/`modeling3d`/`profiles` 纯壳、
`files` 仅字体目录可编辑、`openSave`/`user`/`selection` 的字段归位是本构建对官方页签的近似映射；
Current profile 未建模。Page Setup Manager：命名页面设置/New/Import/跨图/Display when creating a new
layout/设备与打印样式等未建模；布局菜单其它官方条目省略。图层过滤器：`All non-Xref Layers` 语义基于
宿主不建模 xref 层；用户特性/组过滤器与命名过滤器未建模（菜单相关项 pending）；仅 Visibility/Lock
6 个子项为真实写。Properties 顶栏：PICKADD 与 Select Objects 未建模（禁用 pending）；Object Type 只读
不可下拉。本轮无 Rust 源码改动（仅 i18n JSON）。

## 78. 第七十六轮（2026-12-18）：多 lane——Plot 对话框、命令行右键菜单与 Input Search Options、Options 壳页详情、New Page Setup

- **官方 2024 参考（仓库外只读）**：`/tmp/opencode/autocad-2024-ref/r2-plot-dialog.png` + `NOTES-ROUND5.md §4.2`；
  `r6-commandline-context-menu-recent.png`、`r6-input-search-options-dialog.png` + `NOTES-ROUND6.md §6`；
  `r6-options-*-tab.png` + `NOTES-ROUND6.md §1`；`r6-new-page-setup.png` + `NOTES-ROUND6.md §2`。
- **A. Plot 对话框（`PlotDialog.tsx` + `plot-dialog.css` + `cad/plot-dialog.ts`）**：
  - 裸 `PLOT` 与 `PRINT`（单 token）经 local selector 打开新 `plot` surface；`-PLOT`、`PLOT <args>` 不拦截；
    无文档时提示并禁用 OK。`PLOT` 仍在宿主命令词表（`admitCommandText('PLOT')` 不变）。
  - 官方布局：左列 `Page setup`（Name `<None>` + Add...）、`Printer/plotter`（Name/Properties.../Plotter/
    Where/Description/Plot to file/纸张预览）、`Paper size`、`Number of copies`、`Plot area`（What to plot）、
    `Plot offset (origin set to printable area)`（X/Y/Center the plot）、`Plot scale`（Fit to paper/Scale/
    mm=unit/Scale lineweights）、`Preview...`；右列 `Plot style table (pen assignments)`、`Shaded viewport
    options`（Shade plot/Quality/DPI）、`Plot options` 8 项、`Drawing orientation`（Portrait/Landscape/
    Plot upside-down/图标）；底部 `Apply to Layout`/`OK`/`Cancel`/`Help`/折叠箭头。
  - 真实数据（只读+title 说明）：标题 `Plot - <模型/活动布局名>`；`Page setup Name: <None>`；
    `Paper size` 真实活动布局 paper（`名称 (宽.00 x 高.00 MM)`；model space 回退首个带 paper 布局）；
    `Plot scale` 真实 `n:d`；`Drawing orientation` 由 rotation 映射（0/180→Portrait，90/270→Landscape）；
    `Number of copies` `1`。
  - 其余控件全部 `disabled` + pending 说明（无 defaultChecked 假可改）；`OK` 有文档且非 busy 时直接
    `invoke('cad_command', { command: 'PLOT' })`（绕开 selector），失败显示 `role=alert`，接受后保持打开显示
    “已发送宿主，结果以宿主为准”；`Cancel` 关闭；portal/role=dialog/aria-modal/Escape/背景/Tab trap/焦点归还。
    75 个 `plot_dialog.*` 键；新 `test/plot-dialog.test.ts`。
- **B. 命令行右键菜单 + Input Search Options（`CommandLine.tsx` + 新 `InputSearchOptionsDialog.tsx` +
  `commands/input-search-options.ts` + `command-suggestions.ts`/`command-line-model.ts`/`use-command-line.ts`）**：
  - 右键菜单（右键 / ContextMenu 键 / Shift+F10；共享 `ContextMenu`）官方顺序：`Recent Commands`（真实
    子菜单：`shell.historyEntries` 中 kind=command、新→旧、按 normalized 去重、最多 10 条；点击填入并提交；
    无历史/文本模式时禁用说明）、`Input Settings`（真实子菜单：AutoComplete / Mid-string search 勾选联动
    本地偏好）、`Lines of Prompt History`（pending）、`Input Search Options...`（真实）、`Cut`/`Copy`
    （选区；剪贴板写成功才删草稿）、`Copy History`（真实复用既有 copyAll）、`Paste`/`Paste to CommandLine`
    （`navigator.clipboard.readText`；失败报错不伪造；后者替换整行）、`Transparency...`（pending）、
    `Options...`（真实打开 Options）。子菜单为同一共享 ContextMenu 切换渲染（该组件无嵌套能力）。
  - `Input Search Options` 对话框（586px 双列官方布局）：真实接线 `Enable AutoComplete`（关时建议列表不显示、
    Enter 提交原文）、`Enable Mid-string search`（关时仅前缀匹配）、`Suggestion list delay time`（默认 300ms，
    整数 0..5000 校验，键入后延迟打开列表）；其余（Sort suggestions 频率/字母、Enable AutoCorrect、Remember
    corrections after 3 mistypes、Search system variables、Separate commands and system variables、Search
    content at command line + Content Type 六项列表 + 上下箭头）禁用+pending；`OK` 校验保存并关闭、`Cancel`/
    Escape/背景 丢弃关闭、`Help` 禁用+pending；关闭后焦点归命令行输入。
  - 本地偏好：`localStorage['yacr.input-search-options']`（本机 profile 级；`{autoComplete, midStringSearch,
    suggestionDelayMs}` 默认 `{true,true,300}`、逐字段容错、延迟 clamp 0..5000、损坏回退默认）；模块 store +
    `useSyncExternalStore`，桌面命令行与移动端命令栏共用。55 个 i18n 键；新 `test/commandline-menu.test.ts`
    16 项；更新 `command-aliases`/`command-line-model`/`text-tool` 断言。
- **C. Options 壳页详情（`options/options-pending-fields.ts` + `options-pending.ts` + `OptionsDialog.tsx` +
  `options.css`）**：
  - `files`：保留字体目录两行真实可编辑；其余官方 Files 分组（支持文件搜索路径、工作支持文件搜索路径、受信任
    位置、设备驱动程序、工程文件搜索路径、自定义文件、帮助和其他文件名、文字编辑器/字典/字体、打印文件与后台
    打印、打印机支持文件路径、自动保存文件位置、颜色簿位置、工具选项板位置、日志文件、样板设置/图形样板文件名、
    打印发布日志等）以 disabled 占位（45 字段 + Browse + 6 个底部按钮）。
  - `system`：10 组 19 字段（硬件加速、当前定点设备、用户名、触摸体验、布局重生成选项、常规选项、帮助、
    信息中心、安全、dbConnect 选项）全部 disabled。
  - `modeling3d`：5 组 20 字段（三维十字光标、视口中显示工具、三维对象、三维导航、动态输入；不含 drafting
    已有手势字段）。
  - `profiles`：1 组（Current profile + Available Profiles 列表 + Set Current/Add to List/Rename/Delete/
    Export/Import/Reset 按钮）全部 disabled。
  - 所有占位：原生 `input/select/button` `disabled` + `aria-disabled="true"` + `data-pending="true"`，无任何
    onClick/onChange/onInput/onSubmit；官方参考值以 reference 徽标/placeholder 显示并注明；可见 pending 说明。
    135 个 i18n 键；新 `test/options-pending-fields.test.ts` + 更新 `options-dialog-shell.test.ts`。
- **D. New Page Setup 对话框（新 `NewPageSetupDialog.tsx` + `PageSetupManagerDialog.tsx` + `cad/page-setup.ts`）**：
  - Manager 的 `New...` 从禁用改为真实打开 `New Page Setup`（Manager 保持挂载；Escape 只关 New Page Setup；
    焦点归 New... 按钮；背景点击仅关 New Page Setup）。
  - 字段：标题 `New Page Setup`；`Page setup name` 输入 disabled（placeholder 说明未建模）；`Base setup`
    下拉 disabled，选项 `<None>`（默认）/`<Default output device>`/`<Previous Plot>`；可见 pending 说明；
    `OK` 禁用+pending、`Cancel` 关闭、`Help` 禁用+pending。纯模型 `NEW_PAGE_SETUP_BASE_OPTIONS`/
    `NEW_PAGE_SETUP_DEFAULT_BASE`/`newPageSetupModel()`。15 个 `new_page_setup.*` i18n 键；更新 `page-setup.test.ts`。
- **E. 实机读回**（`docs/evidence/autocad-ui-2026-12-17/` 本地不提交）：`r8-plot-{dark,light}.png`、
  `r8-cmdline-{dark,light}.png`、`r8-optionsdetails-{dark,light}.png`、`r8-pagesetupnew-{dark,light}.png`。

### 第七十六轮验证（已运行）

| 命令 / 工具 | 结果 |
|---|---|
| `(cd apps/desktop-ui && npm test)` | exit 0；**2886 passed / 0 failed** |
| `cargo test -p cad-ui-core --lib --locked`（仅 i18n 重新嵌入） | exit 0；**1147 passed / 0 failed / 1 ignored** |
| `npm run build` / `cargo build --locked -p app-linux --bin yacr --features tauri/custom-protocol` | exit 0 |
| `node scripts/autocad-ui-probe.cjs --theme dark` / `--theme light` | 均 **19/19 checks passed** |
| `node scripts/autocad-ui-os-probe.cjs --theme dark` / `--theme light` | 均 **9/9 checks passed** |
| 静态门禁：i18n **6291 keys** / file-size **5765+** / naming / architecture（42）/ command-docs / tauri-capabilities / fixture-manifest（50）/ capture-full / baseline / `git diff --check` | 全部通过 |
| 聚焦读回 `r8-plot-{dark,light}`（`PLOT`） | 标题 `打印 - 模型`；11 组按官方序（`页面设置,打印机/绘图仪未建模,图纸尺寸,打印份数,打印区域未建模,打印偏移…,打印比例,打印样式表…,着色视口选项…,打印选项…,图形方向`）；按钮 `应用到布局`(禁用)/`确定`(可用)/`取消`(可用)/`帮助`(禁用)/折叠(禁用)；pending 说明可见 |
| 聚焦读回 `r8-cmdline-{dark,light}`（右键命令行） | 菜单 11 项按官方序：`最近命令,输入设置,提示历史行数(禁用),输入搜索选项...,剪切(无选区禁用),复制(禁用),复制历史记录,粘贴,粘贴到命令行,透明度...(禁用),选项...`；点击 `输入搜索选项...` 打开对话框（标题 `输入搜索选项`，前两项 checkbox 可用，延迟输入 `300` 可用，其余 disabled，`确定/取消` 可用、`帮助` 禁用）。注：合成脚本下 Recent 子菜单读回为空（合成键入未产生 `historyEntries`），模型由单测固定 |
| 聚焦读回 `r8-optionsdetails-{dark,light}`（`OPTIONS`） | 页签 11 项；`系统` 页 10 组/19 控件全部 disabled（`硬件加速,当前定点设备,用户名,触摸体验,布局重生成选项,常规选项,帮助,信息中心,安全,dbConnect 选项`）；`三维建模` 页 5 组/22 控件全部 disabled；`文件` 页 128 个 `data-pending` 标记/55 控件（53 disabled；字体目录 2 行真实） |
| 聚焦读回 `r8-pagesetupnew-{dark,light}`（`PAGESETUP` → `新建...`） | 标题 `新建页面设置`；输入框 disabled（placeholder 未建模说明）；Base setup 下拉 disabled 选项 `<无>,<默认输出设备>,<上一次打印>`（默认 `<无>`）；`确定` 禁用、`取消` 可用、`帮助` 禁用；pending 说明可见；Manager 仍打开 |

边界：许可 AutoCAD 截图仅作结构/措辞依据（仓库外未提交），逐像素 baseline 仍 **NOT RUN**；
截图/探针为合成 DOM 事件或 Xvfb+X11 XTEST 虚拟显示，Wayland 原生/物理输入仍 **NOT VERIFIED**；
Windows/macOS/Android/iOS/Web 运行时 **NOT VERIFIED**。Plot：仅页面数据来自真实布局；打印机/绘图仪、Plot area/
offset/scale 编辑、预览、样式表、着色视口、Plot options、Apply to Layout、Help 未建模；`OK` 只发宿主 PLOT，
结果以宿主保存/导出流程为准。命令行：Recent Commands 基于本地命令历史；Input Settings 仅 AutoComplete/
Mid-string；AutoCorrect/排序/系统变量搜索/命名内容搜索/Content Type/透明度/Help 未建模；剪贴板读取需安全上下文
`navigator.clipboard.readText`（不可用则禁用）；子菜单为单层切换非悬停嵌套；`INPUTSEARCHOPTIONS` 命令本身仍未接。
Options 壳页：字段/控件类型为官方文本近似，全部只读参考占位。New Page Setup：命名页面设置未建模，OK 禁用。
本轮无 Rust 源码改动（仅 i18n JSON）。

## 79. 第七十七轮（2026-12-18）：多 lane——QPMODE/QPLOCATION 与 Drafting Settings 页签、Layer Filter Properties、布局菜单、FILTER 对话框

- **官方 2024 参考（仓库外只读）**：`/tmp/opencode/autocad-2024-ref/NOTES-ROUND6.md` §5（QPMODE/QPLOCATION/SELECTIONCYCLING
  与 Drafting Settings 三页签字段）+ `r6-dsettings-{quick-properties,selection-cycling,dynamic-input}-tab.png`、
  `r6-quick-properties-palette.png`；NOTES-ROUND4/6 §3 + `r4-layer-filter-properties-dialog*.png`；
  `r6-layout-tab-menu-2024.png`、`r6-layout-context-menu-2024.png` + NOTES §2；`r4-object-selection-filters-dialog.png`
  + NOTES-ROUND5 §1。
- **A. QPMODE / QPLOCATION + Quick Properties 自动显示 + Drafting Settings 页签（Rust + TS）**：
  - Rust：`SessionState` 新增 `qp_mode: i16`（范围 -32768..=32767，初始 **-1**）与 `qp_location: u8`（0/1，
    初始 0）；`SETVAR QPMODE|QPLOCATION` 加入 modelled 闭集（23→**25** 项）、`SYSVDLG` 同步、非法值
    `setvar.invalid_value`/`sysvdlg.invalid_value`、仅会话状态（不写图/不增 revision/undo）；`cad_status.qpMode`
    与 `cad_status.qpLocation` 始终投影；新增可选 `cad_status.selectionKey`（排序后真实选择 ref 身份，空选择省略）。
  - 前端：严格可选 int 解析；`properties/quick-properties-auto.ts` 纯状态机 + `use-quick-properties-auto.ts`
    hook（挂在 `Workspace.tsx`，未新增 surface/selector）；可见性
    `manualOpen || (qpMode>0 && selectionKey!=null && dismissedSelectionKey!==selectionKey)`：QPMODE>0 且
    选择非空自动显示、选择清空自动隐藏、QPMODE<=0 不自动显示、手动 `QUICKPROPERTIES` 独立保留、手动关闭后按
    当前 selectionKey 记 dismissed（选择变化或 QPMODE 开关切换清除）。QPMODE=2 无 CUI 对象列表按所有对象处理
    并原样保留值。
  - QPLOCATION：仅存储+投影（项目无共享指针位置状态，未做真实跟随）；页签位置控件禁用+pending。
  - Drafting Settings：**Quick Properties** 页真实接线 `Display the Quick Properties Palette on selection
    (CTRL+SHIFT+P)`（↔`SETVAR QPMODE 1|0`）与 `All objects` 单选（↔QPMODE 1）；`Only objects with specified
    properties`、Palette Location 组（Cursor-dependent/Static/Quadrant Top-Right/50 px）、Palette behavior
    （Collapse palette automatically/Minimum number of rows 3）禁用+pending；**Selection Cycling** 页全部官方
    字段禁用占位+pending（未新增 SELECTIONCYCLING）；**Dynamic Input** 页保留 3 个真实开关并补官方其余字段
    禁用占位（Pointer/Dimension Input 预览+Settings...、Dynamic Prompts 预览+Settings...、Show additional tips、
    Drafting Tooltip Appearance...）；`DraftingSettingsDialog.tsx` 拆到 858 行。39 i18n 键；新
    `test/quick-properties-auto.test.ts`。
  - Rust 验证：`cargo test -p cad-ui-core --lib` **1149 passed / 1 ignored**；`cargo test -p cad-app --lib`
    **3998 passed / 3 ignored**；`cargo check --workspace --all-targets --locked` 与 `cargo fmt --all` 通过。
- **B. Layer Filter Properties 对话框（`LayerFilterPropertiesDialog.tsx` 294 行 + css + `LayersFilterPane.tsx` +
  `layers/layer-filter-menu.ts`）**：
  - 官方布局：标题 `图层过滤器特性`；`Filter name`（placeholder `Annotation`）、`Filter definition`
    行列表（Property/Operator/Value + 行删除 + `Add row`，行内 AND/行间 OR 说明）、`Filter preview` 表
    （Status/Name/On/Freeze/Lock/Plot/Color + 官方 Annotation 示例行）、`OK`/`Cancel`/`Help`。
  - 宿主无命名/用户过滤器存储 → 除 `Cancel` 外控件全部 `disabled` + `data-pending="true"`，可见 pending 说明；
    `Cancel`/Escape/背景关闭，焦点归还触发按钮。
  - 入口：面板头部 `New Property Filter` 改为真实打开；菜单 `New Properties Filter` 与 `Properties` 变为真实打开
    （`openDialog`）；`New Group Filter` 仍 pending；Visibility/Lock 6 个真实写项与菜单顺序不变。50 i18n 键；
    layer* 测试 173 pass。
- **C. 布局标签条 hamburger 菜单 + 官方右键菜单项（`layout/layout-menu.ts` 265 行 + `LayoutTabs.tsx` 383 行 +
  `style.css` 布局段 `.layouttabs__menu` 22×22）**：
  - Hamburger 菜单（标签条最左）：`New Layout`（真实：复用 inline 表单/`LAYOUT NEW`）、`From Template...`(pending)、
    `Page Setup Manager...`（真实 `openPageSetup()`）、`Select All Layouts`(pending)、
    `Publish Selected Layouts...`(pending)、`Dock above Status Bar`/`Dock Inline with Status Bar`(pending)、
    真实布局列表（`Model` + 各真实布局行，当前 `checked`，点击 = `MODEL`/`SPACE #<id>`；unsupported 禁用）。
  - 右键菜单最终顺序：Activate layout、Rename layout…、Copy layout…、Delete layout…、Move or Copy...(pending)、
    Select All Layouts(pending)、**Activate Previous Layout（真实：`LayoutTabs` 记录上一个活动 tab key，
    可派发时启用，否则状态禁用）**、**Activate Model Tab（真实 `MODEL`）**、Page Setup Manager...（真实）、
    Plot...、Publish Selected Layouts...(pending)、Drafting Standard Setup...(pending)、Import Layout as
    Sheet...(pending)、Export Layout to Model...(pending)、Export、New layout…、布局列表（真实）。21 i18n 键；
    layout* 测试 75 pass。
- **D. Object Selection Filters 对话框（`ObjectSelectionFiltersDialog.tsx` 373 行 + css 273 + `cad/selection-filter-dialog.ts`
  180 行；local-selectors/surfaces/App/ChromeSurfaces）**：
  - 裸 `FILTER`（单 token）经 local selector 打开新 `selectionFilter` surface；`FILTER (AND ...)`/`FILTER LAYER ...`/
    `-FILTER`/`SSX` 不拦截；`admitCommandText('FILTER')` 与 `ARGUMENT_COMMANDS` 不变；无文档可打开并提示、Apply 禁用。
  - 布局：标题 `对象选择过滤器`；pending 说明；Filter list 空占位（`role=listbox` `aria-disabled`
    `data-pending`）；`Select Filter` 区：`Filter Property List` 10 个官方属性 + 8 个逻辑运算符（Begin/End
    AND/OR/XOR/NOT）禁用按钮；表达式只读区显示 `FILTER (AND (LAYER = "Walls") ...)` 并说明宿主已支持命令行
    表达式但对话框构建器未建模；属性下拉/`Select...`/X/Y/Z 行（`=`+文本）/`Add to List`/`Substitute`/
    `Add Selected Object <` 禁用；右侧 `Edit Item`/`Delete`/`Clear List` 禁用；`Named Filters`：`Current` 下拉
    禁用 `<None>`、`Save As...`（禁用输入 maxLength 18）、`Delete Current Filter List` 禁用；底部
    `Apply` 禁用+pending、`Cancel` 关闭、`Help` 禁用+pending。39 控件 37 disabled；55 i18n 键；新测试 8 项。
- **E. 实机读回**（`docs/evidence/autocad-ui-2026-12-17/` 本地不提交）：`r9-qptab-{dark,light}.png`、
  `r9-qpauto-{dark,light}.png`、`r9-filterprops-{dark,light}.png`、`r9-layoutmenu-{dark,light}.png`、
  `r9-filterdialog-{dark,light}.png`。

### 第七十七轮验证（已运行）

| 命令 / 工具 | 结果 |
|---|---|
| `(cd apps/desktop-ui && npm test)` | exit 0；**2917 passed / 0 failed** |
| `cargo test -p cad-ui-core --lib --locked` | exit 0；**1149 passed / 0 failed / 1 ignored** |
| `cargo test -p cad-app --lib --locked` | exit 0；**3998 passed / 0 failed / 3 ignored** |
| `cargo fmt --all -- --check` / `cargo check --workspace --all-targets --locked`（lane 运行） | 通过 |
| `npm run build` / `cargo build --locked -p app-linux --bin yacr --features tauri/custom-protocol` | exit 0 |
| `node scripts/autocad-ui-probe.cjs --theme dark` / `--theme light` | 均 **19/19 checks passed** |
| `node scripts/autocad-ui-os-probe.cjs --theme dark` / `--theme light` | 均 **9/9 checks passed** |
| 静态门禁：i18n **6450 keys** / file-size **5774+** / naming / architecture（42）/ command-docs / tauri-capabilities / fixture-manifest（50）/ capture-full / baseline / `git diff --check` | 全部通过 |
| 聚焦读回 `r9-qptab-{dark,light}`（`DSETTINGS` → 快捷特性页） | 7 页签顺序不变；初始 `qpMode=-1, qpLocation=0`；勾选 `Display the Quick Properties Palette on selection` → `qpMode=1`；页内 `data-pending` 18 处；`qp-display`/`qp-all-objects` 可用，`qp-specified` 与位置/行为字段禁用 |
| 聚焦读回 `r9-qpauto-{dark,light}`（`SETVAR QPMODE 1` + `SELECTALL`） | `qpMode=1`、`selectionKey` 存在、`[data-testid="quick-properties"]` 可见（自动显示 Quick Properties） |
| 聚焦读回 `r9-filterprops-{dark,light}`（`LAYER` → 新建特性过滤器） | 工具栏 `新建特性过滤器` 可用、`新建组过滤器` 禁用；菜单 `新建特性过滤器` 与 `特性` 可用、其余 pending；对话框标题 `图层过滤器特性`、13 控件 12 disabled（取消可用）、pending 说明可见 |
| 聚焦读回 `r9-layoutmenu-{dark,light}` | hamburger `新建布局(可用), 从样板...(禁用), 页面设置管理器...(可用), 选择所有布局(禁用), 发布选中的布局...(禁用), 停靠…(禁用×2), ✓模型, Layout1, Layout2`；右键菜单 17 项：`激活布局, 重命名布局…, 复制布局…, 删除布局…, 移动或复制...(禁), 选择所有布局(禁), 激活上一个布局(当前禁用—无历史), 激活模型标签(当前为模型故禁), 页面设置管理器..., 出图, 发布…(禁), 绘图标准设置...(禁), 将布局作为图纸导入...(禁), 将布局导出到模型...(禁), 导出…, 新建布局…, ✓模型, Layout1, Layout2` |
| 聚焦读回 `r9-filterdialog-{dark,light}`（`FILTER`） | 标题 `对象选择过滤器`；39 控件 37 disabled（取消可用）；标题 `过滤器列表/选择过滤器/命名过滤器`；按钮 `应用`(禁)/`取消`/`帮助`(禁)；pending 说明可见 |

边界：许可 AutoCAD 截图仅作结构/措辞依据（仓库外未提交），逐像素 baseline 仍 **NOT RUN**；
截图/探针为合成 DOM 事件或 Xvfb+X11 XTEST 虚拟显示，Wayland 原生/物理输入仍 **NOT VERIFIED**；
Windows/macOS/Android/iOS/Web 运行时 **NOT VERIFIED**。QPMODE：2 无 CUI 对象列表按所有对象、QPLOCATION 仅存储
无真实光标定位、Selection Cycling 未建模、Dynamic Input 仅显示型；Layer Filter Properties 全部只读占位、
无用户/命名过滤器；布局菜单 Move/Copy、Publish、Drafting Standard Setup、Import/Export Layout、From Template、
Select All Layouts、Docking 未建模；Activate Previous 为本地会话记录（重启后无历史）；FILTER 对话框无构建器/
命名过滤器，Apply 永远禁用，真实入口为命令行 `FILTER <expr>`。

## 80. 第七十八轮（2026-12-18）：多 lane——FILTER 真实构建器与结构化准入、Drafting Settings 页签与 QPLOCATION 定位、INPUTSEARCHOPTIONS 命令、第 7 轮调研

- **官方 2024 参考（仓库外只读）**：`/tmp/opencode/autocad-2024-ref/r4-object-selection-filters-dialog.png` +
  `NOTES-ROUND5.md §1`；`dsettings-{snap-grid,polar-tracking,object-snap,3d-object-snap}-tab.png` +
  `NOTES-ROUND3.md`/`NOTES-ROUND6.md §5`；`NOTES-ROUND7.md`（1360 行，18 个对话框差距矩阵 + 40 张 `r7-*.png`、
  66 个官方页、96 张原图）。
- **A. FILTER 真实表达式构建器 + FILTER 结构化准入（`ObjectSelectionFiltersDialog.tsx`、`cad/selection-filter-dialog.ts`、
  `argument-command-predicates.ts`、`argument-commands-core.ts`）**：
  - 前端 FILTER 准入新增 `isFilterArgument`（`ARGUMENT_COMMANDS.FILTER.parse` 改用它）：保留 legacy
    `isPropertyFilter`（4 属性）并接受宿主已支持的**结构化前缀表达式**——镜像宿主 `split_tokens`/
    `parse_filter_request`/`parse_selection_operator`：双引号保留空格与括号、**无转义**（`\"` 照常切引号，
    未闭合拒绝）；运算符闭集 `= == != <> > < >= <= ~ *`（`*` 仍要求非空值 token，构建器以字面量 `*` 表示）；
    `(AND/OR term...)` ≥1、`(XOR t t)` 恰 2、`(NOT t)` 恰 1、term=`PROP OP VALUE` 非空、恰好消费全部 token；
    属性 10 项（TYPE/LAYER/COLOR/LINETYPE/LINEWEIGHT/LINETYPESCALE/TRANSPARENCY/SPACE/TEXT/NAME）。结构化
    开头非法行拒绝；以 legacy 属性词开头但结构化非法者按宿主落回 legacy（如 `LAYER ! 1`）。
  - 对话框真实构建器：`Filter Property List` 10 个属性行真实可选（映射宿主属性词）；属性下拉/10 项比较运算符
    下拉/值输入（内嵌引号本地 `selection_filter.error.quote`，空值禁用 Add）；`Add to List`、`Substitute`、
    `Edit Item`、`Delete`、`Clear List` 真实操作表达式列表（带序号、行可选中）；顶层逻辑 `AND|OR|XOR`
    （≥2 项启用，默认 AND；XOR 仅恰 2 项可生成，否则 `selection_filter.error.xor_arity`；不提供 NOT 并提示走
    命令行）；实时 `FILTER` 预览；`Apply` 在 有文档+列表非空+表达式合法+`canCommand` 时可用 →
    `shell.submitCommand(command)` 后关闭（拒绝/失败本地错误）；`Cancel` 关闭。
  - 仍禁用+pending：8 个 Begin/End 嵌套运算符行、`Select...`、X/Y/Z 行、`Add Selected Object <`、
    Named Filters（Current / Save As...（18 字符）/ Delete Current Filter List，无 `filter.nfl`）、`Help`。
  - 生成样例：`FILTER LAYER = WALLS`；`FILTER LAYER = "Walls 2"`；`FILTER TEXT ~ "Detail (A)"`；
    `FILTER (AND (LAYER = WALLS) (TYPE = LINE))`；`FILTER (OR …)`；`FILTER (XOR (TYPE = LINE) (TYPE = ARC))`；
    `FILTER (AND (TYPE * *) (LAYER = WALLS))`。中英更新 9 + 新增 28 键；`test/object-selection-filters.test.ts` 重写。
- **B. Drafting Settings 剩余四页签占位 + QPLOCATION 真实定位**：
  - 文件：`DraftingSettingsDialog.tsx` 858→688 行；新增 `drafting-settings-fields.ts`（414）、
    `drafting-settings-placeholders.tsx`（160）、`drafting-settings-{snap-grid,polar-tracking,object-snap,
    3d-object-snap}-tab.tsx`（123/22/161/19）；`QuickPropertiesWindow.tsx` 43→66；`properties/quick-properties.ts`
    72→80；新 `properties/quick-properties-position.ts` 218；`drafting-settings.css` 359→442。全部 ≤1000 行。
  - Snap and Grid：保留 Snap On(F9)/Grid On(F7)/Snap spacing 真实；新增 disabled 占位 Snap X/Y spacing、
    Equal X and Y、Polar spacing/distance、Snap type（Grid/Rectangular/Isometric/PolarSnap）、Grid style
    （2D model space/Block editor/Sheet layout）、Grid spacing（X/Y、Major line every 5）、Grid behavior
    （Adaptive grid、Allow subdivision below grid spacing、Display grid beyond Limits、Follow Dynamic UCS）。
  - Polar Tracking：全占位（Polar Tracking On F10、Increment angle、Additional angles 列表/New/Delete、
    Object Snap Tracking settings：Track orthogonally only / Track using all polar angle settings、Polar angle
    measurement：Absolute / Relative to last segment）。
  - Object Snap：保留 F3/14 项/6 真实/8 禁用/Select All/Clear All；补 `Object Snap Tracking On (F11)` 禁用占位，
    8 个未建模行加 `data-pending="true"`。
  - 3D Object Snap：全占位（3D Object Snap On F4；Vertex/Midpoint on edge/Center of face/Node/Knot/Perpendicular/
    Nearest to face；Point Cloud Node/Intersection/Edge/Corner/Nearest to plane/Perpendicular to plane/
    Perpendicular to edge/Centerline；Select All/Clear All 禁用；性能提示）。
  - QPLOCATION 真实定位：`quick-properties-position.ts` 模块加载即惰性启动 window `pointermove` 跟踪
    （`typeof window` guard、`startQuickPropertiesPointerTracking(target?)` 可注入测试、`stop…()` teardown；
    窗口未挂载也记录位置）；`QuickPropertiesWindow` 读 `statusQpLocation`：0（Cursor-dependent）且已有指针 →
    锚点 = 指针右下 12px，越界翻到左上，再 clamp 到 `[12, viewport-12-box]`，宽度上限视口宽、按名义高度 380
    预留；1/缺失 → 静态默认 `quickPropertiesGeometry`；QPLOCATION 切换经 placement key 重新挂载未拖拽窗口，
    用户拖拽过的窗口保留其位置。Drafting Settings Quick Properties 页 `Palette Location` 的 `Cursor-dependent`/
    `Static` 单选真实 ↔ `SETVAR QPLOCATION 0|1`（以 status.qpLocation 回显为准）；Quadrant/Distance 仍 pending。
  - 中英 68 键；新 `test/drafting-settings-tabs.test.ts`、`test/quick-properties-position.test.ts`；更新
    `drafting-settings.test.ts`、`object-snap-modes.test.ts`、`quick-properties-auto.test.ts`。
- **C. INPUTSEARCHOPTIONS 命令接入（surface 化）**：
  - `chrome/surfaces.ts` 新 `inputSearchOptions` surface（open/close 幂等）；`commands/input-search-options.ts`
    新增 `isInputSearchOptionsDialogCommand`（单 token trim 后大写匹配）；`local-selectors.ts` 新结果
    `inputSearchOptions` + `openInputSearchOptions`；`App.tsx` 注入；`ChromeSurfaces.tsx` 渲染
    `InputSearchOptionsDialog`（onApply 保存本地偏好并关闭）。`CommandLine.tsx` 移除本地 state 与渲染；
    菜单 `Input Search Options...` 先 `focusCommandInput()` 再打开 surface；其余菜单项不变。
  - 路由：裸 `INPUTSEARCHOPTIONS`（任意大小写/首尾空白）→ 打开对话框（无文档也可，selector 在准入前拦截）；
    `-INPUTSEARCHOPTIONS`、带参数、多 token 不匹配。`admitCommandText`/gating 不变。
  - 关闭：OK 校验保存并关闭；Cancel/X/Escape/背景关闭并丢弃草稿；焦点归还原 activeElement（命令行输入）。
  - 13 键 hint 更新；`commandline-menu.test.ts` 等测试更新（91+84 相关用例通过）。
- **D. 第 7 轮调研（仓库外只读 `NOTES-ROUND7.md` 1360 行 + 40 张 `r7-*.png`、66 页、96 图）**：18 个现有对话框
  差距矩阵；差距最大：View Manager、UCS 管理器、LayerWalk、TextStyle、TableStyle/MultilineStyle；下一轮 P0：
  DimensionStyle 拆官方 7 页签+Compare、Units Sample Output/Direction Control、QuickCalc History/Units
  Conversion/Variables、PointStyle 4×5 网格、ImageAdjust Dark/Light、ScaleList 状态行、DrawingProperties 页签、
  AliasEditor、LayerWalk 右键、MLeader 3 页签；P1 需 host 扩展项清单。
- **E. 实机读回**（`docs/evidence/autocad-ui-2026-12-17/` 本地不提交）：`r10-filterbuilder-{dark,light}.png`、
  `r10-dstabs-{dark,light}.png`、`r10-qplocation-{dark,light}.png`、`r10-inputsearch-{dark,light}.png`。

### 第七十八轮验证（已运行）

| 命令 / 工具 | 结果 |
|---|---|
| `(cd apps/desktop-ui && npm test)` | exit 0；**2939 passed / 0 failed** |
| `cargo test -p cad-ui-core --lib --locked`（仅 i18n 重新嵌入） | exit 0；**1149 passed / 0 failed / 1 ignored** |
| `cargo fmt --all -- --check` | exit 0 |
| `npm run build` / `cargo build --locked -p app-linux --bin yacr --features tauri/custom-protocol` | exit 0 |
| `node scripts/autocad-ui-probe.cjs --theme dark` / `--theme light` | 均 **19/19 checks passed** |
| `node scripts/autocad-ui-os-probe.cjs --theme dark` / `--theme light` | 均 **9/9 checks passed** |
| 静态门禁：i18n **6536 keys** / file-size **5783+** / naming / architecture（42）/ command-docs / tauri-capabilities / fixture-manifest（50）/ capture-full / baseline / `git diff --check` | 全部通过 |
| 聚焦读回 `r10-filterbuilder-{dark,light}`（`FILTER`） | 标题 `对象选择过滤器`；添加 `LAYER="Walls 2"` → 列表 `1.LAYER = "Walls 2"`；再添加 `TYPE=LINE` → `2.TYPE = LINE`；预览 `FILTER (AND (LAYER = "Walls 2") (TYPE = LINE))`；按钮 `应用`(可用)/`取消`(可用)/`帮助`(禁用)；`data-pending` 20 处 |
| 聚焦读回 `r10-dstabs-{dark,light}`（`DSETTINGS` 各页） | 7 页签顺序不变；`snap` 22 控件 3 启用/19 禁用（pending 42）；`polar` 10 控件全禁用（pending 21）；`osnap` 18 控件 9 启用/9 禁用（pending 18）；`snap3d` 18 控件全禁用（pending 36）；`qp` 11 控件 4 启用/7 禁用（pending 13）；点击 `Static` → `qpLocation 0→1` |
| 聚焦读回 `r10-qplocation-{dark,light}`（`SETVAR QPLOCATION 0`+`QPMODE 1`+指针 (520,340)+`SELECTALL`） | `qpMode=1`、窗口可见、Quick Properties 窗口 rect `left=532, top=352, width=268, height=254`（=指针 +12px；首次自动显示即取到挂载前指针位置） |
| 聚焦读回 `r10-inputsearch-{dark,light}`（命令行输入 `INPUTSEARCHOPTIONS`） | 打开 surface 对话框：标题 `输入搜索选项`，22 个控件、6 处 `data-pending` |

边界：许可 AutoCAD 截图仅作结构/措辞依据（仓库外未提交），逐像素 baseline 仍 **NOT RUN**；
截图/探针为合成 DOM 事件或 Xvfb+X11 XTEST 虚拟显示，Wayland 原生/物理输入仍 **NOT VERIFIED**；
Windows/macOS/Android/iOS/Web 运行时 **NOT VERIFIED**。FILTER 构建器只做顶层单一 AND/OR/XOR（不支持嵌套/NOT/
命名过滤器/X-Y-Z/Select 值枚举）；结构化表达式值不支持内嵌引号（宿主无转义）；前端仅准入 10 个规范属性拼写。
QPLOCATION=1 或从未收到 pointermove 时回退静态；窗口显示后指针移动不会实时拖动；用户拖拽过的窗口不随 QPLOCATION
改位。Drafting Settings 的 Polar Tracking/3D Object Snap/Selection Cycling 仍全占位，Snap and Grid 仅 3 个真实控件；
QPMODE/QPLOCATION 仍为会话变量（不持久化）。INPUTSEARCHOPTIONS 仅前端本地偏好对话框，宿主命令仍具名拒绝，
`-INPUTSEARCHOPTIONS` 未接。本轮无 Rust 源码改动（仅 i18n JSON）。

## 81. 第七十九轮（2026-12-18）：多 lane——Dimension Style 7 页签与 Compare、QuickCalc 扩能、Units/PointStyle/ImageAdjust/ScaleList、DWGPROPS/AliasEditor/LayerWalk、MLeader 3 页签

- **官方 2024 参考（仓库外只读）**：`/tmp/opencode/autocad-2024-ref/NOTES-ROUND7.md`（§1 DimStyle、§4 MLeader、
  §6 ScaleList、§7 Units、§10 DrawingProperties、§11 LayerWalk、§12 ImageAdjust、§13 PointStyle、
  §15 AliasEditor、§16 QuickCalc）+ `r7-*.png`（40 张）。
- **A. Dimension Style Manager（7 页签 + Compare）**：
  - 文件：`DimensionStyleDialog.tsx` 554、新 `DimensionStyleModify.tsx` 462、新 `DimensionStyleCompare.tsx` 169、
    `properties/dimension-style.ts` 530、新 `dimension-style-layout.ts` 490、新 `dimension-style-compare.ts` 86、
    `dimension-style.css` 616；211 i18n 键。
  - Manager：`Current dimension style` 行、`Styles:` 列表、`List:`（All styles 真实；Styles in use 禁用 pending）、
    `Don't list styles in Xrefs` pending、`Preview of:` 只读数值摘要（DIMTXT/DIMASZ/DIMSCALE/DIMDEC/DIMTXSTY，
    明示无渲染预览）、`Description`、按钮 `Set Current`/`New...`/`Modify...`/`Override...`(pending)/`Compare...`/
    `Close`/`Help`(pending)，保留 Rename/Delete；New 表单标题/Copy of <base>/Start With 真实，Annotative/Use for pending。
  - Modify 官方 7 页签 `Lines`/`Symbols and Arrows`/`Text`/`Fit`/`Primary Units`/`Alternate Units`/`Tolerances`：
    33 个真实 host 字段全部保留可编辑并归位（DIMCLRD/DIMDLE/DIMDLI/DIMSD1/2/DIMCONTINUEMODE/DIMCLRE/DIMSE1/2/
    DIMEXE/DIMEXO；DIMASZ + DIMCEN（派生的 None/Mark/Line 三态）；DIMTXSTY/DIMCLRT/DIMTXT/DIMTAD/DIMJUST/DIMGAP/
    DIMTVP/DIMTIH/DIMTOH；DIMATFIT/DIMTIX/DIMSCALE/DIMTOFL；DIMLUNIT/DIMDEC/DIMDSEP/DIMRND/DIMPOST/DIMLFAC/DIMZIN）；
    65 个未建模官方字段（7/7/4/5/12/14/16 分布）全部 `disabled`+`data-pending` 占位+每页 pending 清单。
    `OK` = 原 Apply 语义（`DIMSTYLE MODIFY` diff 计划），校验/错误路径保留；Cancel 丢弃 draft；Reset 保留；
    Modify 视图 header 关闭等价 Cancel。
  - `Compare Dimension Styles` 只读对话框：`Compare:`/`With:` 真实 dimStyles 下拉；结果表列
    Description/Variable/Compare/With，仅列出 33 字段归一化后差异（按变量名排序，布尔 ON/OFF）；无差异说明；
    `Copy to Clipboard` 真实（制表符报告；剪贴板不可用/失败显示错误）；Close、Help pending；Escape 分层关闭
    （Compare→Modify→内联表单→Manager）；不写样式。
  - 读回 `r11-dimstyle-*`：标题 `标注样式管理器`；按钮 `Standard当前/QCADDimStyle/重命名.../删除(禁)/置为当前(禁)/
    新建.../修改.../替代...(禁)/比较...(可)/关闭/帮助(禁)`；Compare 打开标题 `比较标注样式`；Modify 页签
    `直线,符号和箭头,文字,调整,主单位,换算单位,公差`；Lines 页 `data-pending` 16 处。
- **B. QuickCalc 扩能（History / Units Conversion / Variables / 新函数）**：
  - 文件：`QuickCalcDialog.tsx` 545；新 `properties/quickcalc-{engine,history,variables,units}.ts`（354/72/179/142）、
    新 `components/quickcalc-panels.tsx` 328；`style.css` quickcalc 段 +115；新 `test/quickcalc-features.test.ts`；
    43 i18n 键。
  - History：有效提交（Enter/`=` 且结果有限）记录 `{expression,result}`，最新在上、上限 50；点击回填表达式并
    聚焦；可清空；模块级会话 store 跨关闭/重开保留。Units Conversion：`Units type`/`Convert from`/`Convert to`/
    `Value to convert`/`Converted value` 实时；类别 Length(m,mm,cm,km,in,ft,yd,mi)、Area(m²,mm²,cm²,km²,in²,
    ft²,yd²,ha,acre)、Volume(m³,mm³,cm³,L,mL,in³,ft³,yd³)、Angle(deg,rad,grad,arcmin,arcsec)，非法输入显示
    Invalid number；其它类别不伪造。Variables：真实默认变量 `Phi=π`；表达式支持变量名/`$Name`（大小写不敏感）；
    新建/编辑（名称+值表达式）/删除；名称规则（字母开头、字母数字下划线、≤64、大小写无关唯一、禁与内置常量/函数
    冲突）；`dee`/`ile`/`mee`/`nee` 几何示例以 pending chips 列出（无点拾取不伪造）；Organize/Retrieve pending。
    新函数 `log10`、`10^x`、`e^x`、`r2d`、`d2r`、`rnd`、`trunc`；数字区 `√`；原有函数/内存/角度/复制保留。
  - 读回 `r11-quickcalc-*`：分区 `历史,单位换算,变量`；`2+3` → 历史 `2+3= 5`；单位换算结果区可见；变量区按钮
    `组织变量,取回变量,Phi,编辑,删除,新建变量`。
- **C. Units / PointStyle / ImageAdjust / ScaleList**：
  - Units：`UnitsDialog` 330 + 新 `UnitsDirectionDialog` 206 + `cad/units-direction.ts` 130 + `units-sample-output.ts` 65；
    `Sample Output` 真实派生（5 长度格式 + 5 角度格式，含 base/clockwise 影响）；`Direction...` 打开独立
    `Direction Control`（East 0.00/North 90.00/West 180.00/South 270.00/Other + Angle + Pick/Type；写入既有
    `UNITS ANGLE DIRECTION <preset|other X> <CW|CCW>`；Pick an Angle 禁用 pending）；`Insertion scale`/`Lighting`/
    Help 禁用 pending；`lengthUnit` 保留在 Length 组并标注 host 扩展（不冒充 Insertion scale）；原内联 Base direction 移除。
  - PointStyle：`PointStyleDialog` 324 + 新 `cad/point-style-grid.ts` 71：官方 4 行×5 列 20 点样式网格
    （none/dot/…/bez 语义映射 PDMODE 0–4/32–36/64–68/96–100 不变）、relative `%`、OK/Cancel、Reset 扩展、
    PDMODE/PDSIZE 预览标 host 扩展；Help pending。
  - ImageAdjust：`ImageAdjustDialog` 249：Dark/Light、Low/High、Min/Max 端点文字；Monochrome 标注 host 扩展；
    Image Preview 只读占位+pending（不伪造预览）；Help pending。
  - ScaleList：`ScaleListDialog` 523 + 新 `cad/scale-list-status.ts` 35：状态行 `1 paper unit = N drawing units`；
    Add.../Edit... 子对话框（Scale name / Paper units / Drawing units；Add 真实 `SCALELISTEDIT ADD`；Edit 名称真实
    `SCALELISTEDIT RENAME`，比例字段禁用 pending）；Delete 真实；Move Up/Move Down/Reset/Help pending。
  - 59 i18n 键；`test/{units-dialog,point-style,image-adjust,scale-list}.test.ts` 27 pass。
  - 读回 `r11-units-*`：Sample `1.500, 2.000, 0.000` / `45°`；按钮 `重置(禁)/确定(禁)/取消/方向.../帮助(禁)`；
    pending 6；Direction 标题 `方向控制`、5 个单选真实、`拾取角度` 禁用。
- **D. DrawingProperties / AliasEditor / LayerWalk**：
  - DrawingProperties（`DrawingPropertiesDialog.tsx` 487 + 新 `AddCustomPropertyDialog.tsx` 98）：页签
    `General/Summary/Statistics/Custom`；Summary 字段序 Title→Subject→Author→Keywords→Comments，Hyperlink base
    禁用 pending；Custom 列表真实 + `Add...` 独立对话框（名称必填/唯一/引号与控制字符校验、值可空，走既有
    staged 新增）+ Delete 真实；General/Statistics 只读占位（Not modelled，不伪造文件元数据/时间）；Help pending。
  - AliasEditor（`AliasEditorDialog.tsx` 688 + `cad/alias-editor.ts`）：页签 `Command Aliases`(真实)/`Shell Commands`
    (占位 pending)；`Edit` 固定为 `ALIASEDIT REMOVE <old>` 后 `ALIASEDIT ADD <new> <target>`，ADD 失败自动
    `ALIASEDIT ADD <old> <oldtarget>` 恢复（成功报 edit_rolled_back、失败 edit_partial）；`Confirm changes`
    会话级（默认开，门控 Remove/Edit）；`OK` 提交草稿后关闭、`Apply` 提交并保留（无有效草稿禁用）、`Close`
    仅关闭（即时写不可丢弃，note_immediate 说明）、Help pending。
  - LayerWalk（`LayerWalkDialog.tsx` 465 + `layers/layer-walk.ts`）：标题 `Layer Walk ({count} layers)`；`Invert
    Selection` 真实（工具条+菜单）；保留集对应 checkbox/Always Show，保留行显示 `*`（data-always-show），双击切换；
    Layer List 右键共享 ContextMenu，官方 12 项：前六真实（Hold Selection/Release Selection/Release All/Clear All/
    Select All/Invert Selection），后六禁用 pending（Select Unreferenced/Save Layer State/Inspect/Copy as Filter/
    Save Current Filter/Delete Current Filter）；`Restore on Exit` 真实（默认关；勾选后 Escape/背景/关闭图标/
    Close 先走既有 Restore `LAYUNISO` 并等待回读，失败保持打开并报错）；Filter/Select Objects/Purge 占位 pending；
    菜单层 z-index 抬至 62（`.layer-walk__menu-layer`）。
  - 80 i18n 键；`test/{drawing-properties,alias-editor,layer-walk}.test.ts` 16 pass。
  - 读回 `r11-smallsb-*`：DWGPROPS 页签 `常规,摘要,统计,自定义`（pending 23）；Alias 页签 `命令别名,Shell 命令`
    （按钮含 添加.../移除/编辑..., pending 9）；LayerWalk 标题 `图层漫游（8 个图层）`、含 `全选/全部清除/反向选择/
    选择对象/清理/…/全部恢复`（pending 6）。
- **E. Multileader Style Manager（3 页签）**：
  - 文件：`MultileaderStyleDialog.tsx` 599、新 `MultileaderStyleModifyDialog.tsx` 270、`properties/mleader-style.ts`
    295、新 `mleader-style-layout.ts` 243、`mleader-style.css` 476；87 i18n 键；`test/mleader-style.test.ts` 427 +
    `mleader-tool.test.ts` 更新。
  - Manager：`Current multileader style:` 行、`Styles:` 列表、`List:`（All Styles 真实；Styles in Use pending）、
    `Preview of:` 只读 9 字段摘要、按钮 `Set Current`/`New...`/`Modify...`/`Delete`（Rename... 保留为显式扩展）、
    `Close`/`Help`(pending)；Create New 内联表单 `New Style Name`/`Start With`/`Annotative`(pending)/`Use for`(pending)/
    `Continue`；Delete 二次确认。
  - Modify `修改多重引线样式：<name>`：页签 `Leader Format`/`Leader Structure`/`Content`（ARIA 键盘导航）；9 真实字段
    归位：pathType→Leader Format General Type；arrowheadSize→Arrowhead Size；doglegLength→Leader Structure Set
    landing distance（注记 DOGLEG_LENGTH 与官方 landing distance 语义差异）；textHeight/textStyleName/textAngleType/
    contentType/leftAttachment/landingGap→Content 对应项（注记 textAngle 为枚举、leftAttachment 为 0–10 索引、
    landingGap 单一值）；其余官方字段 disabled+data-pending（每页 pending 说明）。`OK` = 原 submitModify
    （`MLEADERSTYLE MODIFY <name> ...`），成功清空草稿并回 Manager；Cancel 丢弃；Reset 恢复快照；校验/错误保留。
  - 读回 `r11-mleader-*`：标题 `多重引线样式管理器`；按钮 `Standard当前/置为当前(禁)/新建.../修改.../删除(禁)/
    重命名.../关闭/帮助(禁)`；Modify 页签 `引线格式,引线结构,内容`；`data-pending` 12 处。
- **F. 实机读回**（`docs/evidence/autocad-ui-2026-12-17/` 本地不提交）：`r11-dimstyle-{dark,light}.png`、
  `r11-quickcalc-{dark,light}.png`、`r11-units-{dark,light}.png`、`r11-mleader-{dark,light}.png`、
  `r11-smallsb-{dark,light}.png`。

### 第七十九轮验证（已运行）

| 命令 / 工具 | 结果 |
|---|---|
| `(cd apps/desktop-ui && npm test)` | exit 0；**2979 passed / 0 failed** |
| `cargo test -p cad-ui-core --lib --locked` | 发现 `i18n::tests::catalogs_have_matching_placeholders` 失败：`dim_style.description.other` zh/en 占位符顺序不一致 → 经 `/tmp/yacr_i18n_add.py` 修正 zh 文案后 exit 0；**1149 passed / 0 failed / 1 ignored** |
| `cargo fmt --all -- --check` | exit 0 |
| `npm run build` / `cargo build --locked -p app-linux --bin yacr --features tauri/custom-protocol` | exit 0（i18n 修正后再次构建通过） |
| `node scripts/autocad-ui-probe.cjs --theme dark` / `--theme light` | 均 **19/19 checks passed** |
| `node scripts/autocad-ui-os-probe.cjs --theme dark` / `--theme light` | 均 **9/9 checks passed** |
| 静态门禁：i18n **6985 keys** / file-size **5792+** / naming / architecture（42）/ command-docs / tauri-capabilities / fixture-manifest（50）/ capture-full / baseline / `git diff --check` | 全部通过 |
| 聚焦读回见上文 A–E 各节（`r11-*`） | 已列 |
| 逐文件行数：新增/改动最大 688 行（AliasEditor）/616（dimension-style.css）/599（MLeader manager）等，全部 ≤1000 | 已核对 |

边界：许可 AutoCAD 截图仅作结构/措辞依据（仓库外未提交），逐像素 baseline 仍 **NOT RUN**；
截图/探针为合成 DOM 事件或 Xvfb+X11 XTEST 虚拟显示，Wayland 原生/物理输入仍 **NOT VERIFIED**；
Windows/macOS/Android/iOS/Web 运行时 **NOT VERIFIED**。DimStyle：Styles in use/Don't list in Xrefs/Override/
Annotative/Use for/Help 与 Alternate Units/Tolerances 全组占位，65 个官方字段未建模；Preview 为文本摘要。
QuickCalc：无 Apply 到 Properties/命令行、无分数/英制混合输入、无顶部 common operations 工具栏；dee/ile/mee/nee
几何示例与 Organize/Retrieve pending；单位换算仅列表四类。Units：Insertion scale/Lighting/Pick an Angle 未建模；
PointStyle/ImageAdjust/ScaleList：预览、Move Up/Down/Reset、比例编辑等未建模。DrawingProperties：General/
Statistics/Hyperlink base 未建模；AliasEditor：Shell Commands 未建模、Edit 为 remove+add 两写（非原子）、
Close 不能丢弃已写更改；LayerWalk：Filter/Select Objects/Purge/未引用/图层状态/命名过滤器未建模。
MLeader：12 个页签级 pending + 其余官方字段占位、Styles in Use/Annotative/Use for 未建模；9 个真实字段语义
注记见上。本轮无 Rust 源码改动（仅 i18n JSON；cargo 测试重嵌入）。

## 82. 第八十轮（2026-12-18）：多 lane——用户属性过滤器真实化、LayerWalk P1、UCS 三页签、系统变量元数据、Quick Properties 标题栏

- **官方 2024 参考（仓库外只读）**：`/tmp/opencode/autocad-2024-ref/NOTES-ROUND4.md`、`NOTES-ROUND6.md §3`、
  `NOTES-ROUND7.md`（§8 UCS、§11 LayerWalk、§13/§14 系统变量、§20 Quick Properties header）+ `r4-layer-filter-properties-dialog*.png`、
  `r7-ucs-*.png`、`r6-quick-properties-palette.png`。
- **A. 用户属性过滤器真实化（`LayerFilterPropertiesDialog.tsx`、`layers/layer-user-filter.ts` 新、`layers/use-layer-view-filters.ts` 新、
  `LayersFilterPane.tsx`、`layer-filter-menu.ts`、`LayersPalette.tsx`）**：
  - 新会话级用户过滤器 store（`sharedUserFilterStore()`，useSyncExternalStore 订阅，仅内存不持久化）：
    `create/update/remove/rename/reset/getState/subscribe`，名称 trim 后大小写不敏感唯一，定义非空全部合法。
  - 属性词表（真实 LayerRow 字段）：`name`/`linetype`（文本通配符 `*`/`?`，大小写不敏感）、`color`（ACI 0..255 或 `#rrggbb`）、
    `lineweight`（按 mm 数值比较 `= <> < <= > >=`，`35`=0.35mm，符号 ByLayer/Default 仅 `=`/`<>`，范围 0..2.11）、
    `transparency`（0..100 数值比较）、`on`/`freeze`/`lock`/`plot`（布尔：True/False/On/Off/Yes/No/1/0/frozen/thawed/locked/unlocked/plotted/not plotted）、
    `used`（本构建扩展）。语义：同一行内多条件 AND、不同行间 OR（官方 2024 原文）；空定义/空行/非法条件不匹配。
  - 对话框真实编辑：`Filter name`（必填唯一校验）、定义行（属性下拉/随属性收敛的运算符下拉/布尔下拉或文本数值输入）、`Add row`/
    删行/再加条件（AND）/删除条件、实时 `Filter preview`（真实匹配计数 + 最多 10 行真实图层预览 + 截断提示）、`Named Filters`
    （Current 下拉载入会话过滤器、`Save As...` 新建、`Delete Current Filter List` 删除）、`OK` 创建/更新、`Cancel`/Escape/背景放弃；
    Help 保持禁用 pending；可见"仅会话、不随图形保存"说明。
  - 面板与 Palette 集成：Filters 面板新增"用户过滤器（会话）"组（点击应用并高亮、无用户过滤器时空说明）；`useLayerViewFilters`
    hook 抽出状态/用户过滤器互斥 + Invert 组合 + 过滤管线（Palette 981 行 ≤1000）；右键菜单 `New Properties Filter` 真实新建、
    `Properties` 仅选中用户过滤器时启用（否则禁用+说明）、`Delete` 仅用户过滤器启用、`Rename` 仅用户过滤器启用（内联输入，
    Enter 提交/Escape 取消，重名/空名本地报错）；组过滤器/xref/viewport/isolate 等仍 pending；Visibility/Lock 六项对用户过滤器
    匹配层同样生效。
  - 测试 192 layer* 通过；i18n 42 键。
- **B. LayerWalk P1（`LayerWalkDialog.tsx` 924 行、`layers/layer-walk.ts` 367、新 `layers/layer-walk-filter.ts` 175、css 519）**：
  - `Filter` 复选框 + 通配符输入（`*`/`?`，大小写不敏感；非法模式本地提示；与搜索叠加；不改保留集）；会话级已保存过滤器列表
    （点击应用、右键 `Save Current Filter` 保存/`Delete Current Filter` 删除、名称 trim 后大小写不敏感覆盖原位更新）。
  - `Select Unreferenced` 真实（`used !== true` 派生，加入保留集并高亮，当前层保护）；`Purge` 真实（内联确认 →
    `PURGE LAYER` 经 `shell.submitCommand`，准入/busy 检查，重读图层表对比报告实际删除数/零删除；根据宿主 `DELETELAYER` 走
    `layer_edit` 清理临时覆盖的代码判定与 LayerWalk 覆盖不冲突）；`Save Layer State` 真实（内联名称 → `LAYERSTATE SAVE <name>`，
    读回确认存在才提示成功，失败显示宿主原因）；`Copy as Filter` 真实（保留集按表顺序以 `,` 连接写剪贴板）；`Inspect` 真实
    （内联只读面板展示高亮首层的引用状态/徽标/颜色 rgb+ACI/线型线宽透明度）；`Select Objects` 保持禁用 pending。
  - 右键菜单 12 项全部真实（`LAYER_WALK_MENU_PENDING_IDS=[]`）；Apply/Restore/Restore on Exit/Hold/Release/Invert/星号/双击保持；
    i18n 38 对键；`layer-walk.test.ts` 11 项。
- **C. UCS 对话框三页签（`UcsManagerDialog.tsx` 743 + 新 `UcsDetailsDialog.tsx` 133、`ucs-manager.ts` 363、css 537）**：
  - 标题 `UCS`；页签 `Named UCSs` / `Orthographic UCSs` / `Settings`（role=tablist 键盘）；Named 真实（`Current UCS:`、World +
    已保存列表、Set Current（`UCS WORLD`/`UCSMAN RESTORE`）、Save current as `UCS SAVE`、Delete 二次确认（`UCSMAN DELETE`）、
    右键 `Set Current`/`Rename`(pending，宿主无 rename)/`Delete`、`Details` 按钮打开独立只读 `UCS Details`（Name/Origin/X/Y/Z Axis/
    Relative To=World））；Orthographic 六行（Top/Bottom/Front/Back/Left/Right + Depth 0.0000）+ `Relative to:` + 右键
    `Reset`/`Depth` 全部 disabled+pending；Settings 的 6 个复选框 disabled+pending；底部 `OK`(仅关闭，即时提交说明)/`Cancel`/`Help`(pending)。
    i18n 43 键；`ucs-manager`/`ucs-dialog` 测试 23 通过。
- **D. System Variables 元数据（`SystemVariablesDialog.tsx` 330、`cad/system-variables.ts` 334、css 328）**：
  - 25 个已建模变量的元数据表（顺序与 host `MODELLED_SYSTEM_VARIABLES` 一致）：AutoCAD 2024 参考初始值（PDMODE 0、PDSIZE 0.0000、
    LTSCALE 1.0000、SNAPUNIT 0.5/10、OSMODE 4133、QPMODE -1、QPLOCATION 0、CECOLOR/CELTYPE BYLAYER、CELWEIGHT -1、TEXTSTYLE Standard、
    WIPEOUTFRAME 1、CVPORT 2 等；GRID/SNAP/ORTHO/ELEV 以对应 *MODE/ELEVATION 参考并注明；FSMODE 保存位置 null；EXPMODE 为 EXPLMODE 别名）、
    宿主实际存储 savedIn（drawing 6 / session 19）与官方参考保存位置（Drawing/Registry/Not-saved）；宿主与 2024 参考差异在描述中注明。
  - 对话框选中变量卡显示只读 `Initial Value`、`Saved In`（如 `会话（AutoCAD 2024：注册表）`）、`Description`；参考说明可见；
    过滤搜索覆盖描述/initial/savedIn/参考保存位置；编辑 `SYSVDLG`/监视 `SYSVARMONITOR`/absent/错误处理/monitor 视图不变。
    i18n 36 键；系统变量相关测试 48 通过。
- **E. Quick Properties 标题栏（`PropertiesPalette.tsx` 861 行、`quick-properties.css` 95、`properties-palette.css` 300）**：
  - quick 变体 header 改为官方结构：点阵拖动手柄 `.properties__quick-grip`（`.palette__head` 仍为 FloatingWindow dragHandle）+
    对象类型只读显示（`<output role=combobox aria-readonly>`，复用真实 `contextLabel`：`Line`/`已选 N`/`No selection`）+
    CUI `Customize` 按钮（禁用 + `data-pending` + pending title/说明）+ `open_full`（本构建扩展）+ `close`；quick 内不再出现
    `Quick Properties` 标题文本（`<h2>` 移除；可访问性由 section aria-label/FloatingWindow ariaLabel 承担）；`.properties__topbar`
    仅 full 变体渲染（避免重复 Object Type；PICKADD/Select Objects/Quick Select 语义不变）；full 变体完全不变；拖拽/停靠/
    QPLOCATION 定位未改。i18n 3 键；quick-properties 相关 60 通过。
- **F. 实机读回**（`docs/evidence/autocad-ui-2026-12-17/` 本地不提交）：`r12-userfilter-{dark,light}.png`、
  `r12-layerwalk-{dark,light}.png`、`r12-ucs-{dark,light}.png`、`r12-sysvar-{dark,light}.png`、`r12-qpheader-{dark,light}.png`。

### 第八十轮验证（已运行）

| 命令 / 工具 | 结果 |
|---|---|
| `(cd apps/desktop-ui && npm test)` | exit 0；**3009 passed / 0 failed** |
| `cargo test -p cad-ui-core --lib --locked` | 本轮未重跑（无 Rust 源码改动，仅 i18n JSON；`cargo build` 重新嵌入通过） |
| `npm run build` / `cargo build --locked -p app-linux --bin yacr --features tauri/custom-protocol` | exit 0 |
| `node scripts/autocad-ui-probe.cjs --theme dark` / `--theme light` | 均 **19/19 checks passed** |
| `node scripts/autocad-ui-os-probe.cjs --theme dark` / `--theme light` | 均 **9/9 checks passed** |
| 静态门禁：i18n **7137 keys** / file-size **5810+** / naming / architecture（42）/ command-docs / tauri-capabilities / fixture-manifest（50）/ capture-full / baseline / `git diff --check` | 全部通过 |
| 聚焦读回 `r12-userfilter-{dark,light}`（LAYER → 新建特性过滤器） | 标题 `图层过滤器特性`；name `Walls` + 条件 `name = h*` → 预览 `匹配 2 / 8 个图层`（`hatch`,`hatch_border`）；按钮 `添加条件（与）/删除行/添加行/另存为...(可用)/删除当前过滤器列表(禁)/确定/取消/帮助(禁)`；确定后保存、面板出现用户过滤器 `Walls`；点击应用后可见图层行仅 `hatch`,`hatch_border` |
| 聚焦读回 `r12-layerwalk-{dark,light}`（LAYWALK） | 标题 `图层漫游（8 个图层）`；Filter 复选框+输入存在；输入 `h*` 后列表仅 `hatch`,`hatch_border`（带 `*` 标记）；按钮含 `全选/全部清除/反向选择/清理/选择对象(禁)/…/全部恢复/关闭/应用` |
| 聚焦读回 `r12-ucs-{dark,light}`（UCSMAN） | 标题 `UCS`；页签 `命名 UCS / 正交 UCS / 设置`；`当前 UCS：世界`；Details 对话框 `UCS 详细信息`（世界/原点 0,0,0/X 1,0,0/Y 0,1,0/Z 0,0,1/相对于 世界…）；设置页 `data-pending` 18 处 |
| 聚焦读回 `r12-sysvar-{dark,light}`（SYSVDLG，选 OSMODE） | 标题 `系统变量`；25 行；Initial `4133`；Saved In `会话（AutoCAD 2024：注册表）`；Description 说明（运行对象捕捉位码…范围 0-32767）；参考说明可见 |
| 聚焦读回 `r12-qpheader-{dark,light}`（SELECTALL + QUICKPROPERTIES） | quick header 无 `<h2>`、有拖动手柄、对象类型 `role=combobox aria-readonly` 文本 `已选 94`、CUI 按钮 `disabled data-pending=true`、`打开特性`/`关闭` 可用；quick 内无 `.properties__topbar` |

边界：许可 AutoCAD 截图仅作结构/措辞依据（仓库外未提交），逐像素 baseline 仍 **NOT RUN**；Wayland 原生/物理输入、其它载体运行时
**NOT VERIFIED**。用户属性过滤器仅会话内存（不持久化、不写 .ymodel）；组过滤器/xref/viewport/isolate 仍 pending；颜色仅 ACI/#rrggbb
不识别颜色名；`opacity:<raw>` 透明度行不做数值比较。LayerWalk：Select Objects 仍 pending；Inspect 仅只读首层；Purge 走
`PURGE LAYER` 由宿主执行；Save Layer State 以当前实时状态调用宿主命令。UCS：Orthographic/Depth/Settings/Rename/Previous/持久化
未建模；OK 仅关闭。系统变量元数据仅为只读参考、不参与 host 校验写入。Quick Properties：CUI 定制按钮 pending；标题文本移除后
可访问性由 aria-label 承担。本轮无 Rust 源码改动（仅 i18n JSON）。

## 83. 第八十轮补充（2026-12-18）：`.ymodel` 持久化（命名 UCS + 文件级系统变量）与用户界面文案清理

用户指出：UCS 与系统变量“缺乏持久化保存，应像参考软件一样支持——文件级设置可保存在 `.ymodel`”；同时“UI 中出现 AutoCAD 2024 字样，界面面向用户、不应出现这些内部参考字样”。本轮补充完成两项：

- **A. `.ymodel` 持久化（Rust；cad-db / cad-app / cad-host）**：
  - `document.json` → `variables` 新增两个**可选块**（opt-in；默认省略；旧 archive 无 key 沿用默认；`DocumentHeader.variables` 为 opaque 对象，无需 format minor bump；未知 key 仍严格拒绝）：
    - `file_settings`（13 个文件级变量；块内缺省字段 = 默认）：`snap_unit`(SNAPUNIT, 10.0)、`grid`(GRID, false)、`snap`(SNAP, false)、`ortho`(ORTHO, false)、`text_size`(TEXTSIZE, 2.5)、`wipeout_frame`(WIPEOUTFRAME, 1)、`cvport`(CVPORT；`[{layout,index}]` 按布局 id 排序，仅显式存在的零基 marker)、`elev`(ELEV, 0.0)、`cecolor`(CECOLOR ACI 0/1..255/256, 默认 256)、`celtype`(CELTYPE, "ByLayer")、`celweight`(CELWEIGHT, "ByLayer")、`cetransparency`(CETRANSPARENCY, "ByLayer")、`textstyle`(TEXTSTYLE, "Standard")。
    - `named_ucs`（可选数组；空表不写）：`[{name, origin, x_axis, y_axis, z_axis}]`；解码校验名称非空/trim/≤255/大小写不敏感唯一、WorkPlane 正交右手、z_axis 与叉积一致；非法/未知字段以 `INVALID_DOCUMENT` 拒绝。
  - 新文件：`crates/cad-db/src/drawing/file_settings.rs`（`DocumentFileSettings`/`NamedUcsEntry`、默认/校验、DrawingDatabase 访问器与 builder setter）、`crates/cad-db/src/snapshot/header_settings.rs`（`DocumentSnapshot::set_file_settings`/`set_named_ucs`）、`crates/cad-app/src/session_state/file_settings.rs`（session↔header 块转换）、`crates/cad-app/src/host/snapshot/persisted_settings.rs`（脏标记同步/baseline rebase/恢复）、新测试 `cad-app/src/host/tests/persisted_settings.rs`、`cad-host/src/tests/ymodel/persisted_settings.rs`。修改 cad-db variables 编解码（`variables.rs`/`encode_with_times.rs`/`new.rs`）与 snapshot build/from_snapshot、cad-app session_state（ucs/viewport_marker/toggles/session_state_2/drafting_extras/wipeout_frames）+ `app_extended_sysvar.rs`/`persistence.rs`/host snapshot（`max_export_records`/`install_snapshot`/set_units/with_demo_document/display_switches）、cad-host `lib_new`/`cad_setting_value`/`startup`/`export_ymodel`/`recovery`。
  - 保存接线：`SnapshotInput::capture_snapshot_input` 导出 `persisted_file_settings()`/`persisted_named_ucs()`（session 为实时 owner），`SnapshotInput::build` 覆盖 `snapshot.header.variables` 新块 → SAVE / Save As / recovery 快照都写最新值。打开：`install_snapshot` 记录 baseline 后 `restore_file_settings`（13 变量）+ `restore_named_ucs`；空白/New/导入走默认。cad-host `seed_session_interaction`：文档带 `file_settings` 块时跳过 app 偏好对 SNAP/ORTHO/SNAPUNIT 的覆盖（图纸值优先）；`note_document_replaced` 播种后 `rebase_file_settings_baseline`。
  - 脏标记：`execute`/`execute_traced` 比较命令前后 revision；若会话文件设置变化且命令未推进 DB revision，经既有 header-only 机制 `Document::note_header_change()`（`revision_offset+1`）+ `ChangeScope::header` 标记（无 DB 写/撤销步/历史）；已推进 DB revision 的命令只更新 baseline；HostController 直接 setter 同步；`export_ymodel`/recovery tick 快照前 `sync_file_settings_dirty()` 兜底；`is_dirty()` 比较 session 与 baseline。`document.json` 总是重编码，SAVE 无“无 revision 变化”门槛。
  - 验证：`cargo test -p cad-db --lib` **551 passed**（新增 file_settings/named_ucs roundtrip、opt-in 缺省默认、严格双向测试）；`cargo test -p cad-app --lib` **4001 passed / 3 ignored**（新增 persisted_settings 3 项）；`cargo test -p cad-host --lib` **567 passed / 1 failed（既有 vendor_views，HEAD 既有，未修）**（新增 ymodel persisted_settings save→reopen 通过）；`cargo check --workspace --all-targets`、`cargo fmt --all -- --check`、`cargo clippy -p cad-db -p cad-app -p cad-host --all-targets -- -D warnings` 通过。
  - 边界：Registry 级 `OSMODE`/`QPMODE`/`QPLOCATION`、Not-saved `FSMODE`/`EXPLMODE`/`EXPMODE` 仍会话级不写入 ymodel；UCS 仅持久化命名表（当前活动 UCS 平面/`current_name`/`UCS Previous` 仍会话/视图状态）；旧 archive 无块沿用默认（cad-host 可由 app 偏好播种）；`CECOLOR` 以内部 ACI 整数持久化；`CVPORT` 按每布局零基 marker 持久化。
- **B. 前端元数据/文案与 UI 清理（TS）**：
  - `SYSTEM_VARIABLE_METADATA`：13 个文件级变量的 `savedIn` 由 `session` 改为 `drawing`（现 drawing 19 / session 6：FSMODE、EXPLMODE、EXPMODE、OSMODE、QPMODE、QPLOCATION）；描述注明“.ymodel 文档头 variables”并保留宿主差异注记；`savedIn` 显示 helper 在 build 与参考类别相同时只显示单个标签、不同时 `{build}（参考：{reference}）`。
  - UCS 文案：`ucs_manager.hint`/`empty`、`draw.kind.ucs.hint`/`ucsman.hint` 等改为“命名 UCS 列表随图形（.ymodel）保存；活动 UCS 平面与 UCS Previous 历史仍为会话/视图状态”；`draw.kind.elev.hint`、ribbon `current_color/current_linetype/current_lineweight.hint` 同步为随图形保存。
  - **UI 去品牌化**：从用户可见 i18n 文案中移除全部 “AutoCAD 2024”/“AutoCAD” 字样（35 个键重写为中性表述：`system_variables.*` 参考说明/Saved In 模板/13 描述、`ucs_manager.pending.settings`、`options.pending.body`、`layers.settings.*`、`layers.filter_props.pending.*`、`layers.transparency_dialog.bounds_note`、`new_page_setup.pending.notice`、`input_search.pending_note`、`selection_filter.named_hint`、`color.palette`→“Color Index (ACI):/颜色索引 (ACI)：”、`draw.kind.tcount/texttofront/exporttoautocad*.hint`、`save.dwg_exported_*`/`save.exported_acis_sab*`、`open.notice.detail.dwg`、`point.display.mode.hint`、`tray.contents`）；验证 i18n 中不再有 `AutoCAD` 或 `2024` 字样（脚本检查 0 命中）。更新测试断言（system-variables/ucs-dialog/extended-wave8/color-chooser-tabs）；`npm test` **3011 passed / 0 failed**。
- **C. 验证（补充）**：`npm test` **3011 passed / 0 failed**；`cargo test -p cad-ui-core --lib`（i18n 重新嵌入 + 占位符一致性）**1149 passed / 1 ignored**；`npm run build` / `cargo build --locked -p app-linux ...` exit 0；DOM 探针暗/浅 19/19；OS 探针暗/浅 9/9；门禁全过（i18n 7137 / file-size 5816+ / naming / architecture / command-docs / tauri-capabilities / fixture-manifest / capture-full / baseline / diff --check）；`cargo fmt --all -- --check` 通过。
  - 说明：许可 AutoCAD 截图仅作内部结构/措辞依据（仓库外，不进入 UI 文案）；逐像素 baseline 仍 **NOT RUN**；Wayland 原生/物理输入、其它载体运行时 **NOT VERIFIED**。持久化测试为 cargo 单元/宿主契约证据（未做真实桌面保存/重开界面截图验证）。

## 84. 第八十一轮（2026-12-18）：多 lane——View Manager、Text Style、Table/Multiline Style、Load Linetypes、状态栏注释比例、Rust 消息去品牌化、第 8 轮调研

- **官方 2024 参考（仓库外只读）**：`/tmp/opencode/autocad-2024-ref/NOTES-ROUND7.md`（§2 TextStyle、§3 TableStyle、§5
  MultilineStyle、§9 View Manager）+ `r7-*.png`；`NOTES-ROUND5.md §3` + `r4-load-reload-linetypes-dialog.png`；
  `NOTES-ROUND6.md §5`；`NOTES-ROUND8.md`（833 行）+ 54 张 `r8-*.png`、38 页、93 图。
- **A. View Manager（`NamedViewsDialog.tsx` 818 + `named-views.css` 554 + `cad/named-views.ts` 374）**：
  - 标题 `View Manager`；`Current View:` 显示真实 activeSpace（`当前 — 模型空间`/`布局空间`）；Views 树：`Current`
    只读行 + `Model Views`（space model 真实视图）+ `Layout Views`（paper 真实视图）+ `Block Views`（仅真实存在 block
    视图时出现）+ `Preset Views` 空 + pending；保留名称筛选与 `Save current view`（`NEWVIEW <name>`）。
  - 属性面板 `View`/`Value`：Name/Space/2D-3D 真实只读；`General`（其余）、`Animation`（22 项）、`View`（Camera/Target/
    Roll/Height/Width/Perspective/Lens/FOV 12 项）、`Clipping`（3 项）disabled 占位 + pending 说明。
  - 按钮：`Set Current`（真实 `VIEW RESTORE <name>`，仅选中非当前且文档就绪）、`New...`（打开
    `New View / Shot Properties` 壳：`View name` 本地草稿不提交、category/type、Boundary、`View Properties`/`Shot Properties`
    页签；其余与 OK 禁用+pending；Cancel/Help）、`Update Layers`(pending)、`Edit Boundaries...`(pending)、`Delete`
    （真实 `VIEW DELETE <name>` 保留确认）；底部 `OK`/`Cancel` 仅关闭（注明即时提交）、`Apply` disabled、`Help` pending。
    i18n 119 键；测试 9 项 + 相关。
- **B. Text Style（`TextStyleDialog.tsx` 648 + `properties/text-style.ts` 251 + `text-style.css` 416）**：
  - 标题 `Text Style`；`Styles:` 真实列表（current/选中标记）；`Set Current` 真实 `SETVAR TEXTSTYLE <name>`
    （`textStyleSetCurrentPlan`，选中即当前/当前未上报/非法名/无选中禁用；以 `currentProperties.textStyle` 回显为准）；
    `New...`（`STYLE NEW`）、`Rename...`（`STYLE RENAME`）、`Delete`（确认，`STYLE DELETE`）、Font `Font resource keys`
    增删/`Apply`（`STYLE SET <name> KEYS ...`）、`Cancel`/`Help`(pending) 保留；占位（disabled+data-pending）：All styles
    过滤、Font Name/Font Style/Use Big Font、Annotative/Match orientation/Height、Effects（Upside down/Backwards/Vertical/
    Width Factor/Oblique Angle）、Preview 说明（17 处 pending）。i18n 新增 31/更新 3 键。
- **C. Table Style / Multiline Style（`TableStyleDialog.tsx` 524 + 新 `TableStyleModifyDialog.tsx` 516 + `table-style-layout.ts` 343；
  `MultilineStyleDialog.tsx` 523 + 新 `MultilineStyleModifyDialog.tsx` 331 + `multiline-style-layout.ts` 231；css 502/529）**：
  - Table Style：Manager（`Current Tablestyle`、Styles 列表当前快照、`Preview of:` 只读摘要、`Set Current`/`Delete`/`List`
    pending、`New...`→Create New 表单→New/Modify 表单、`Modify...` 真实）；Modify 3 页签 `General`/`Text`/`Borders`：
    真实字段归位（Alignment、Margins H/V、Show title/header row、Text style、Text height、行集 Data/Title/Header 选择）；
    其余官方字段（Fill color/Format/Type/Table direction/Cell styles/Text color/Text angle/Borders 全套 8 按钮等）disabled
    pending；`OK` 提交 `TABLESTYLE` plan、Reset 恢复、Cancel 丢弃。`Copy of <base>` 落为 `<base>_Copy`（单词元语法，报告注明）。
  - Multiline Style：Manager（`Current Multiline Style`、Styles 会话行、Preview 摘要；`Set Current`→`MLSTYLE SET <name> <spacing>`、
    `New...`→Create New→New/Modify 表单、`Modify...` 真实 Spacing 编辑；`Rename`/`Delete`/`Load...`/`Save...` pending）；
    New/Modify：真实 Spacing 字段 + Caps/Fill/Display joints/Elements（三列表、Add/Delete、Offset/Color/Linetype...）占位 pending。
    报告：Table Manager Set Current/Delete 无宿主命令 pending；ML 样式仍会话级。
- **D. Load or Reload Linetypes（新 `LoadLinetypesDialog.tsx` 150 + css 155；`SelectLinetypeDialog.tsx` 229）**：
  - `SelectLinetypeDialog` 的 `Load...` 改为真实打开新对话框（嵌套 portal z-index 61 > 父 60，Escape 只关最上层，焦点归还
    Load...）；新对话框标题 `Load or Reload Linetypes`、`File...`、`File Name`、`Available Linetypes` 两列
    `Linetype`/`Description`、`OK`/`Cancel`/`Help`；宿主无 `.lin` 解析/加载 → 除 Cancel 外全部 disabled + data-pending +
    pending 说明；不伪造文件名/线型。i18n 11 新 + 2 更新键；测试 4 项。
- **E. 状态栏注释比例（`StatusBar.tsx` 646 + `style.css` statusbar 段 `.statusbar__scale`）**：
  - drafting chips 之后、工具 chip 之前新增只读 `<output className="statusbar__scale">`（图标+`.mono` 值），数据来自真实
    `cad_status.activeScale`（`activeScaleOf`）；有值时显示 `1:1` 等 name，缺失/null/空名不渲染（不伪造 1:1）；title 说明只读
    与 `CANNOSCALE`/`SCALELISTEDIT` 入口；aria-label `注释比例: <name>`；固定宽度 11ch 防布局跳动；不新增
    `STATUS_BAR_ITEM_IDS` 项；不改既有顺序/开关。i18n 2 键。
- **F. Rust 用户可见消息去品牌化（task-57；28 生产文件 + 4 测试文件）**：
  - 将 Rust 层用户可见 message 字符串中的参考产品名（AutoCAD/AutoCAD 2024/ODA/BricsCAD/acadrust 等）改为中性表述（如
    “this build”“the reference range/wizard”“the built-in DWG reader”“bundled DWG writer”“any third-party CAD
    application/reader”）；例：`"…so AutoCAD does not explode it…"` → `"…so this build does not explode it…"`；
    `"layout.invalid_name: … contains an AutoCAD-illegal character"` → `"… an illegal character"`；`exporttoautocad.unsupported`
    marker 前缀保留、message 改为 “another drawing version”。**保留**：稳定错误码/marker、`EXPORTTOAUTOCAD` 命令名 token、
    `AutoCAD Binary DXF` 握手字节、`AutoCAD-86 shapes/bigfont` 字体魔数、`acad.pgp`/`filter.nfl` 文件名与内部注释。
  - 最终扫描非测试 Rust 字符串字面量只剩上述保留项 13 处；`ODA`/`BricsCAD`/`AutoCAD 2024` 为 0。验证：cad-app lib
    **4001 passed/3 ignored**；cad-ui-core **1149/1 ignored**；cad-db **551**；cad-host **567 passed/1 failed（既有
    vendor_views）**；cad-connector-acadrust **552 passed/1 ignored**；`cargo check --workspace --all-targets`、
    `cargo fmt --all -- --check` 通过。
- **G. 第 8 轮调研（仓库外 `NOTES-ROUND8.md` 833 行 + 54 张 r8 图、38 页、93 原图）**：Publish（无整窗截图，补齐全部字段
  原文与 DYK 新图：Publish Job Progress/Auto Publish/Save as PDF/Export 等）、Drawing Recovery Manager（仅示意图，字段原文
  完整）、Sheet Set Manager（真实 2024 截图 r8-sheetset-*、Sheet Set Properties、New Sheet）、DesignCenter（两张真实截图）、
  Tool Palettes（多张 2024 DYK 图 + Core Customize 对话框）、Hatch/Plot/Purge/Load Linetypes 摘录、Block Attributes
  （ATTDEF/BATTMAN/Block Attribute Settings/EATTEDIT 三页签真实截图 + Attribute Extraction）、Data Extraction 8 页、
  Insert Table 对话框；Content Explorer 已废弃（N/A）。下轮优先级：Plot/Purge 标签核对、Insert Table（空表）对话框、
  Tool Palettes 只读、块属性投影后 ATTDEF/BATTMAN/EATTEDIT；P1：.lin 解析加载、Hatch and Gradient、Plot/Purge host 模型。
- **H. 实机读回**（`docs/evidence/autocad-ui-2026-12-17/` 本地不提交）：`r13-viewmanager-{dark,light}.png`、
  `r13-textstyle-{dark,light}.png`、`r13-tableml-{dark,light}.png`、`r13-linetype-{dark,light}.png`、
  `r13-statusbar-{dark,light}.png`。

### 第八十一轮验证（已运行）

| 命令 / 工具 | 结果 |
|---|---|
| `(cd apps/desktop-ui && npm test)` | exit 0；**3041 passed / 0 failed** |
| `cargo test -p cad-ui-core --lib --locked` | exit 0；**1149 passed / 0 failed / 1 ignored** |
| `cargo build --locked -p app-linux --bin yacr --features tauri/custom-protocol` | exit 0 |
| `cargo fmt --all -- --check` | exit 0 |
| `npm run build` | exit 0 |
| `node scripts/autocad-ui-probe.cjs --theme dark` / `--theme light` | 均 **19/19 checks passed** |
| `node scripts/autocad-ui-os-probe.cjs --theme dark` / `--theme light` | 均 **9/9 checks passed** |
| 静态门禁：i18n **7439 keys** / file-size **5822+** / naming / architecture（42）/ command-docs / tauri-capabilities / fixture-manifest（50）/ capture-full / baseline / `git diff --check` | 全部通过；i18n 中 `AutoCAD`/`2024` 命中 0 |
| 聚焦读回 `r13-viewmanager-{dark,light}`（`VIEW`） | 标题 `视图管理器`；当前 `当前 — 模型空间`；树组 `模型视图/布局视图/预设视图`；按钮 `当前/设为当前(禁)/新建.../更新图层(禁)/编辑边界...(禁)/删除(禁)/保存当前视图/确定/取消/应用(禁)/帮助(禁)`；pending 54；New 对话框标题 `新建视图/快照特性`，页签 `视图特性/快照特性`，pending 18，OK 禁用 |
| 聚焦读回 `r13-textstyle-{dark,light}`（`STYLE`） | 标题 `文字样式`；当前 `当前文字样式：Standard`；按钮含 `设为当前(禁，当前即当前)/新建.../删除/应用(禁)/取消/帮助(禁)`；pending 17；官方占位字段 `fontName,fontStyle,useBigFont,annotative,matchOrientation,height,upsideDown,backwards,vertical,widthFactor,obliqueAngle` |
| 聚焦读回 `r13-tableml-{dark,light}`（`TABLESTYLE` → `MLSTYLE`） | 表格样式标题 `表格样式`（Manager；Modify/New 按钮为无文本图标按钮，测试覆盖）；多线样式标题 `多线样式`，按钮 `STANDARD1当前/设为当前(禁，当前)/新建.../修改.../重命名(禁)/删除(禁)/加载...(禁)/保存...(禁)/确定/取消/帮助(禁)` |
| 聚焦读回 `r13-linetype-{dark,light}`（LAYER → 线型单元格 → `加载...`） | Load 按钮可用并打开 `加载或重载线型`：按钮 `文件...(禁)/确定(禁)/取消/帮助(禁)`；pending 5 |
| 聚焦读回 `r13-statusbar-{dark,light}`（example01 加载后） | `.statusbar__scale` = `<output>` 文本 `1:1`，aria-label `注释比例: 1:1`，title 含只读/CANNOSCALE/SCALELISTEDIT 说明；drafting chip 顺序仍 `栅格,捕捉,正交,对象捕捉` |

边界：许可 AutoCAD 截图仅作内部结构/措辞依据（仓库外，不进入 UI 文案）；逐像素 baseline 仍 **NOT RUN**；Wayland 原生/物理输入、
其它载体运行时 **NOT VERIFIED**。View Manager：属性/相机/New 创建/Update Layers/Edit Boundaries/Preset Views 未建模；
Text Style：Font/Size/Effects/Preview/All styles 过滤未建模（仅 Font resource keys 与样式表 CRUD/Set Current 真实）；
Table Style：Set Current/Delete/List、Starting table/Table direction/Cell styles/Borders 全套未建模，Copy 名落 `<base>_Copy`；
Multiline：Rename/Delete/Load/Save 与 Caps/Fill/Elements 未建模（样式会话级）；Load Linetypes：全部加载器未实现仅壳；
Status annotation scale 只读不可在此修改；Rust 去品牌仅改 message 字面量（协议魔数/稳定 marker/命令 token/注释保留）；
本轮无新的函数行为改动。第 8 轮调研产物在仓库外只读。

## 85. 第八十二轮（2026-12-18）：多 lane——Insert Table 对话框、UCS 正交 UCS 真实化、多线样式 `.ymodel` 持久化、截图视觉 QA

- **官方参考（仓库外只读）**：`/tmp/opencode/autocad-2024-ref/NOTES-ROUND8.md §7` + `r8-insert-table-dialog.png`；
  `NOTES-ROUND7.md §8` UCS；`docs/evidence` 最近截图（r13/r12/r11/r8 等）。
- **A. Insert Table 对话框（新 `InsertTableDialog.tsx` 500 + `insert-table-dialog.css` 241 + 纯模型 `insert-table-dialog.ts` 324）**：
  - 裸 `TABLE` 经 chrome-local selector 打开新 surface `insertTable`（带参 `TABLE rows cols ...`、`-TABLE`、`TABLEDIT`、
    `TABLEEXPORT` 不拦截，`TABLESTYLE` 仍走自己的对话框）；Ribbon TABLE 按钮同入口。
  - 官方布局：`插入表格`；`表格样式`（显示真实表格快照名，宿主无命名样式表 → 只读 pending）`从空表格开始`（唯一真实分支）、
    `从数据链接开始`/`从图形中的对象数据开始（数据提取）` pending；`指定插入点`/`指定窗口`（后者 pending）；`插入点 X/Y`
    （本构建扩展，初值取真实 `cursorWorld` 或 0/0）；`列数`/`列宽`/`数据行`/`行高` 真实可编辑（对齐宿主上限 1000、
    正有限数、行列积 ≤100000）；`预览` 由真实行列绘制网格；`确定`/`取消`/`帮助`(pending)。
  - OK 生成 `TABLE <rows> <cols> <col_width> <row_height> <x> <y>`（默认样例 `TABLE 1 5 2.5 1 0 0`），经既有
    `shell.submitCommand` 唯一漏斗提交并校验 `ARGUMENT_COMMANDS.TABLE.parse`；失败留在对话框内；成功关闭。i18n 52 键。
- **B. UCS Orthographic + Settings 真实化（`UcsManagerDialog.tsx` 870、`ucs-manager.ts` 559、`UcsDetailsDialog.tsx` 145、css 558）**：
  - 六预设命令（基于宿主 `WorkPlane::from_three_points` 与标准视图 `eye_offset` 推导，均通过前端 UCS 准入）：
    Top=`UCS WORLD`；Bottom=`UCS 3POINT 0 0 0 -1 0 0 0 1 0`；Front=`UCS 3POINT 0 0 0 1 0 0 0 0 1`；
    Back=`UCS 3POINT 0 0 0 -1 0 0 0 0 1`；Left=`UCS 3POINT 0 0 0 0 -1 0 0 0 1`；Right=`UCS 3POINT 0 0 0 0 1 0 0 0 1`。
    `Set Current` 真实提交（选中即当前禁用；当前行据 `cad_status.ucs` 四元组容差 `1e-6` 判定并高亮）；`详细信息`
    只读展示预设定义；Depth/`Relative to`/右键 Reset·Depth/其余图标设置 pending。
  - Settings：`UCS Icon settings` 的 `On` 真实 `UCSICON ON|OFF`（`cad_status.ucs.iconVisible` 回显；不可读则禁用提示），
    其余 5 项 pending。新增 7 键/改写 2 键。
- **C. 多线样式 `.ymodel` 持久化（Rust）**：`document.json` → `variables.multiline_styles`（opt-in；默认 STANDARD@1.0
  不写 key；`{current, styles:[{name,spacing}]}`；严格解码/未知 key 拒绝/名称唯一 ≤64/spacing>0/≤16 行）；SAVE/Save As/
  recovery 由 `SnapshotInput` 用 session 覆盖写入，`install_snapshot` 恢复到 `MultilineStyleStore`，新建/导入默认；
  header-only 脏标记（MLSTYLE 不推进 DB revision，命令后 wrapper 只加一次 `revision_offset+1`，保存清除）。
  新文件 `cad-db/src/drawing/multiline_style.rs`、`cad-app/src/session_state/multiline_style.rs` 等；未新增
  format minor（header `variables` 为 opaque 对象）。边界：DWG MLSTYLE 记录仍未实现（不伪造 elements/caps/fill）。
- **D. 截图视觉 QA（`plot-dialog.css` +6、`quick-calc-window.ts` 常量、`quickcalc-window.test.ts`）**：
  - 修复 Plot：`.plot-dialog__group > .plot-dialog__value` 的列向 flex-basis 120px 把空值盒拉高（实测 126px→21px），
    不再把“打印比例”挤出视口；修复 QuickCalc 基础高度 440→470，键盘最后一行不再被切（测试固定值同步）。
  - 跳过并记录：Drafting Settings 页签折行、DimStyle “度:” 孤字（需改模板，超本 lane 范围）；SysVar 列表滚动裁切属正常；
    `r13-tableml` 截图实际是多线样式对话框（脚本先 Escape 关了表格样式），表格样式最新截图 **NOT RUN**。
- **E. 实机读回**（`docs/evidence/autocad-ui-2026-12-17/` 本地不提交）：`r14-inserttable-{dark,light}.png`、
  `r14-ucsortho-{dark,light}.png`。

### 第八十二轮验证（已运行）

| 命令 / 工具 | 结果 |
|---|---|
| `(cd apps/desktop-ui && npm test)` | exit 0；**3054 passed / 0 failed** |
| `cargo test -p cad-ui-core --lib --locked` | exit 0；**1149 passed / 1 ignored** |
| `cargo test -p cad-db --lib --locked` | **553 passed / 0 failed** |
| `cargo test -p cad-app --lib --locked` | **4003 passed / 0 failed / 3 ignored** |
| `cargo test -p cad-host --lib --locked` | **568 passed / 1 failed**（既有 `vendor_views`，HEAD 已有，未修） |
| `cargo check --workspace --all-targets --locked` / `cargo fmt --all -- --check` / clippy（改动 crate） | 通过 |
| `npm run build` / `cargo build --locked -p app-linux --bin yacr --features tauri/custom-protocol` | exit 0 |
| `node scripts/autocad-ui-probe.cjs --theme dark` / `--theme light` | 均 **19/19 checks passed** |
| `node scripts/autocad-ui-os-probe.cjs --theme dark` / `--theme light` | 均 **9/9 checks passed** |
| 静态门禁：i18n **7498 keys** / file-size **5830** / naming / architecture（42）/ command-docs / tauri-capabilities / fixture-manifest（50）/ capture-full / baseline / `git diff --check` | 全部通过；i18n 中 `AutoCAD`/`2024` 命中 0 |
| 聚焦读回 `r14-inserttable-{dark,light}`（`TABLE`） | 标题 `插入表格`；字段 `表格样式/从空表格开始/从数据链接开始/从图形中的对象数据开始（数据提取）/预览/指定插入点/指定窗口/插入点 X/Y/列数/列宽/数据行/行高`；按钮 `确定(可用)/取消/帮助(禁)`；默认输入列 5、列宽 2.5、原点 0/0（真实 cursorWorld 缺省） |
| 聚焦读回 `r14-ucsortho-{dark,light}`（`UCSMAN` → 正交 UCS 页签） | 页签 `命名 UCS/正交 UCS/设置`；六行 `俯视当前/仰视/前视/后视/左视/右视`（各 Depth 0.0000），`俯视` 带 `is-current`；按钮 `设为当前(禁用，当前)/详细信息(可用)/删除(禁)/帮助(禁)`；pending 9 |

边界：许可 AutoCAD 截图仅作内部结构/措辞依据（仓库外，不进入 UI 文案）；逐像素 baseline 仍 **NOT RUN**；Wayland 原生/
物理输入、其它载体运行时 **NOT VERIFIED**。Insert Table：命名表格样式/创建、Data Link、Data Extraction、窗口插入、
Title/Header/Data 单元格样式、Help、图中拾取原点（原点为扩展输入框）未实现；`TABLE` 的 rows 即总行数（无标题/表头行）。
UCS Orthographic：Depth/Relative to/右键 Reset·Depth/其余 UCS 图标设置未建模；六预设轴向由宿主公式推导并有一个宿主
测试印证（right），其余五个无逐条端到端宿主测试。多线样式持久化：DWG MLSTYLE 记录未实现；recovery 定时器端到端
NOT RUN；status 投影 doc 注释仍写 session-only（无线行为影响，待后续清理）。视觉 QA 未做 r14 重拍（NOT RUN），
仅 Chromium 盒模型 + 源码契约；科学模式 QuickCalc 未验证。

## 86. 第八十三轮（2026-12-19）：块属性 GUI、Tool Palettes View Options、QuickCalc 科学模式、视觉续修、第二轮视觉 QA、第 9–11 轮调研

- **官方参考（仓库外只读）**：NOTES-ROUND8 §4/§6；NOTES-ROUND9（722 行 + 34 图）；NOTES-ROUND10（858 行 + 23 图）；
  NOTES-ROUND11（451 行 + 6 图 + 110 页）；r9/r10/r11 截图；docs/evidence 近轮截图。
- **A. 块属性 GUI（Rust 投影 + TS 对话框；`block_attribute_status.rs` 250、`block_attributes.rs` 165、三个对话框 + css + 纯模型 + 测试）**：
  - `cad_status.blockAttributes` 新可选投影（无文档省略）：`blocks[]`（块名/引用计数/当前空间计数/ATTDEF 行：tag/prompt/default/order/flags）
    + `selectedInsert`（仅选中恰 1 个顶层 INSERT：entityId/block/属性值行+flags）。`prompt` 对 stale 值诚实为 null；无 ATTDEF 块不列入。
  - `Block Attribute Manager`：`Block` 下拉真实块名、Tag/Prompt/Default/Modes 真实表、引用计数真实；`Sync` 真实 `ATTSYNC <block>`
    （引号处理，无法表示时本地拒绝）；`Settings...` 打开配置壳；`选择块/上移/下移/编辑/删除/应用/帮助` pending（无写模型）。
  - `Block Attribute Settings`：17 个列复选 + 全选/清除 + Emphasize duplicate tags + Apply changes… 全 disabled pending（ATTDISP 语义不同，不假映射）。
  - `Enhanced Attribute Editor`：Attribute 页真实 Tag/Prompt/Value 列表，非常量行 `Value` 可编辑，`Apply`/`OK` 提交
    `EATTEDIT <block> "<TAG>=<value>"`（语法依据 `parse_eattedit`；含引号/等号本地拒绝）；Text Options/Properties 全 pending。
  - 裸 `BATTMAN`/`EATTEDIT` 经 local-selectors/surfaces 打开；带参命令不拦截。i18n 88 键。Rust 测试 cad-ui-core **1150**、
    cad-app **4008**；tsc/全量前端 3082（本轮最终）通过。
- **B. Tool Palettes View Options（`tool-palettes.ts` 397 + 3 对话框 + 面板改造 + css + 18 测试）**：
  - 以 2024 截图为权威：`Image size` 三档 Small/Medium/Large（16/24/32px）真实改变图标；`View style` `Icon only`/`Icon with text`/
    `List view` 真实（列表复用共享 BlockList）；`Apply to` Current/All Palettes（仅 1 palette，文案如实说明）；`OK` 应用关闭、`Cancel`
    丢弃草稿；官方无 Apply/Help（未造假）。设置是会话内存，不写 localStorage/不持久化。
  - 入口：面板头部 View Options 图标按钮 + `more` 菜单 + 面板右键菜单（View Options/Tool Properties/Flyout Options 真实；
    Allow Docking/Auto-hide/Transparency/Sort By/Customize… pending）；Tool Properties 只读（Name 真实、Color/Linetype 真实当前值、
    其余 —/pending）；Flyout Options 空态诚实说明。
- **C. QuickCalc 科学模式（`quick-calc-window.ts` + 测试）**：真实 UI 点击科学按钮回读 `is-scientific`；实测 552 高时键盘底部溢出
  −117px，修正 `QUICKCALC_SCIENTIFIC_HEIGHT` 552→672（box model 来源注释）；重拍后 dark/light 键盘余量 +3px、无 footer 重叠；
  基础 470 未动。新截图 `r15-qa-quickcalc-scientific-{dark,light}.png`。
- **D. 视觉续修（DraftingSettings css、DimensionStyleModify/css、TableStyleDialog/css + 测试）**：
  - Drafting Settings 7 页签改 `nowrap` + overflow-x + 紧贴下边线；实测 zh 单行、7 页签 top/bottom 一致、下边线连续
    （en 仍单行但要横向滚动，报告注明）。
  - DimStyle `pending_note` 改为逐项 `nowrap` span（同 key 未改文案），末项「长度:」不再被折断。
  - TABLESTYLE 首次真正拍到（需先 NEW→TABLE 3 3 30 8 0 0→SELECTALL）；预览行可见性子句拆 span 修复窄列断行；
    新截图 `r14-qa-tablestyle-{dark,light}.png`、`r14-qa-tablestyle-modify-*`，无横向溢出。
- **E. 第二轮视觉 QA（`options.css` + 测试）**：15 个面盒模型测量（zh/en）；唯一确定缺陷：Options 11 个页签在 en 需 765px 而卡片
  718px、`Plugins` 被裁切——`.options-tabs { flex-wrap: wrap; }` 修复（en 10+1 两行，zh 仍单行；栏高 28→56）。其余候选为正常
  滚动/设计省略号或校验时机问题（LayerFilterProperties 打开即红字，记录未改）。新截图 `r15-qa-options-*`。
- **F. 第 9 轮调研（NOTES-ROUND9 722 行 + 34 图 + 57 页）**：Layer Properties Manager（无整窗图，完整控件/过滤器/列菜单/24 项右键）、
  Layer States Manager（Edit/Select Layers 子对话框）、MTEXT（Richard 工具栏 32 控件、8 面板、Paragraph/Background Mask/Stack/Columns）、
  Table Editor（7 面板 + Manage Cell Content）、Block Editor（21 控件条带）、Field/Hyperlink（全窗三态）、Plot Style Table Editor
  （3 页签与官方文字矛盾已注明）、Page Setup 家族。P0 建议：LSM Update/Edit、Table Rows/Columns/Merge、Manage Cell Content、Page Setup 命名设置。
- **G. 第 10 轮调研（NOTES-ROUND10 858 行 + 23 图 + 30 页）**：Hatch and Gradient 全字段（含 Hatch Pattern Palette 2024 截图实际存在、
  Hatch Creation 功能区 6 面板 37 控件、Hatch Edit、`-HATCH` 分支）、Options 全 10 页签（修正旧前提：无 Aids/Online；补 22 漏项）、
  Plot/Purge 原文补齐。P0 建议：Hatch Creation 面板扩参数、Options Files/Profiles/Display 按钮、Plot PDF Options 入口。
- **H. 第 11 轮调研（NOTES-ROUND11 451 行 + 6 图 + 110 页）**：命令的 2024 ribbon/菜单入口原文 18 条（BATTMAN/UCSMAN/PLOT/PURGE/
  QUICKCALC/STYLE/TABLESTYLE 等）；发现差距主形态是“命令能开框但 ribbon/状态栏无按钮”；另记录 QUICKCALC 现挂 View▸Interface
  （官方 Home▸Utilities）、ATTDISP 在 View▸Display 无官方证据、DDPTYPE 字面量缺失等。P0 建议：UCSMAN 入 View▸Coordinates、QUICKCALC 迁移、
  STYLE 入 Annotate▸Text、MLEADERSTYLE 入 Leaders 下拉、DIMSTYLE 补 Home 入口、DDPTYPE 入 catalog。
- **I. 实机读回**（docs/evidence 本地不提交）：`r15-battman-{dark,light}.png`、`r15-toolpalettes-options-{dark,light}.png`、
  `r15-qa-quickcalc-scientific-*`、`r15-qa-options-*`、`r14-qa-{dstabs,dimstyle,tablestyle}*`。

### 第八十三轮验证（已运行）

| 命令 / 工具 | 结果 |
|---|---|
| `(cd apps/desktop-ui && npm test)` | exit 0；**3082 passed / 0 failed** |
| `cargo test -p cad-ui-core --lib --locked` | **1150 passed / 1 ignored** |
| `cargo test -p cad-app --lib --locked` | **4008 passed / 3 ignored** |
| `cargo check --workspace --all-targets --locked` / clippy（改动 crate） | 通过 |
| `cargo fmt --all -- --check` | 通过 |
| `npm run build` / `cargo build --locked -p app-linux --bin yacr --features tauri/custom-protocol` | exit 0 |
| `node scripts/autocad-ui-probe.cjs --theme dark` / `--theme light` | 均 **19/19 checks passed** |
| `node scripts/autocad-ui-os-probe.cjs --theme dark` / `--theme light` | 均 **9/9 checks passed** |
| 静态门禁：i18n **7634 keys** / file-size **5835** / naming / architecture（42）/ command-docs / tauri-capabilities / fixture-manifest（50）/ capture-full / baseline / diff --check | 全部通过；i18n `AutoCAD`/`2024` 命中 0 |
| 聚焦读回 `r15-battman-{dark,light}`（`BATTMAN`，flange.dxf） | 标题 `块属性管理器`；Block 下拉 `Title`；属性表空（该文件 ATTDEF 不在块定义内，诚实空）；按钮 `选择块(禁)/同步/上移(禁)/下移(禁)/编辑...(禁)/删除(禁)/设置.../应用(禁)/确定/取消/帮助(禁)`；pending 7 |
| 聚焦读回 `r15-toolpalettes-options-{dark,light}`（`TOOLPALETTES` → View Options） | 标题 `视图选项`；字段 `图像大小/视图样式(仅图标/图标和文字/列表视图)/应用到`；按钮 `确定/取消` 可用 |
| QuickCalc 科学模式读回 | 真实按钮切换 `is-scientific`；窗口 672 高、键盘余量 +3px、无 footer 重叠 |
| Drafting Settings / DimStyle / TableStyle / Options 读回 | 7 页签单行连续；DimStyle 末项完整；TABLESTYLE 管理器 + 修改无横向溢出；en Options 页签 10+1 两行全部可见 |

边界：许可 AutoCAD 截图仅作内部结构/措辞依据（仓库外，不进入 UI 文案）；逐像素 baseline 仍 **NOT RUN**；Wayland 原生/物理输入、
其它载体运行时 **NOT VERIFIED**。块属性：仅支持“恰 1 个顶层 INSERT”的选择态；无名块同步/EATTEDIT 本地拒绝；Modes 不显示
annotative（参考图例无字母）；Text Options/Properties 未投影；ATTDEF 对话框未做。Tool Palettes：设置仅会话内存；ALL palettes
退化为单 palette；无 Tool Properties 编辑。QuickCalc：历史列表满时仍滚动；基础模式仍有 −6px（既有，未动）；跨平台字体度量未验证。
视觉 QA：英文 Drafting Settings 页签需横向滚动；LayerFilterProperties 打开即红字（校验时机，未改）；窄窗口 <1024px 未实测；
证据抓帧仍有合成抖动（见下轮任务）。调研产物均在仓库外只读。

## 87. 第八十四轮（2026-12-19）：证据抓帧合成抖动修复（dom-on-top / WebKit 快照新鲜度）

- **问题**：`cad_capture_full` 在 light 主题多次运行中把 CAD 原生层合成到 WebView 之上，浮动窗（QuickCalc/对话框）从截图消失，
  而 DOM 测量正常；只有日志出现 `[dom-on-top] parent-commit … since_child_us < 6s` 的运行正确。此前记录在 4 次里 6/9 light 失败。
- **根因（两层）**：
  1) Wayland `wl_subsurface.place_below` 是**父级相对的双缓冲状态**：新建子 surface 在父级下一次 commit 前默认位于父级**上方**；
     旧 presenter 在 parent commit 前就 present，CAD 层压过 WebView（DOM 浮动窗被遮）。
  2) `WebView::snapshot` 渲染的是 WebKit **已绘制**状态；窗口未被合成器渲染（无 frame clock）时快照任意陈旧。且浮窗从
     `requestAnimationFrame` 加 class + 短 CSS transition 淡入，单次强制绘制可能拍到 `opacity:0`（矩形已正确）。
- **修复**：
  - `apps/app-linux/src/gtk_bridge/present.rs` + `stacking_regression.rs`：新增 presenter 排序门 `stacking_gate_waits`——当前世代
    `place_below` 未经 GTK 父级 commit 消费前不 present（`place_below` 通过 parent commit 后 `stacking_applied` 开门）；等待有界
    （5s）并每秒打一行 `[dom-on-top] stacking-wait … present=deferred`；超时只打一次 `expired … composite=NOT_VERIFIED` 并放行。
  - `apps/app-linux/src/gtk_bridge/capture.rs`：`snapshot_settled_ui`——先等待 WebView 自身 `draw`（1200ms，无绘制则抬窗重试 1200ms），
    再按 8 轮 ×120ms 强制绘制并比较连续两张快照；差异 ≤0.1% 才接受（`settled rounds=… changed_fraction=…`）；无法稳定则
    返回稳定 marker `fullCapture.snapshot_stalled`，**拒绝写出**可能缺浮窗的合成图（隐藏浮窗比诚实拒绝更糟证据）。
  - `scripts/capture-full.sh`：无 PNG 且日志含 `fullCapture.snapshot_stalled` 时给出命名错误并退出 3（不再只 dump 日志）。
- **验证**：真实 Wayland `native-below`，`QUICKCALC` 切科学模式，light **10/10**、dark **6/6** 抓帧中浮窗均可见
  （以 QuickCalc 强调蓝像素计：light 5022/5022、dark 3080/3080 一致；日志每次 `parent-commit … since_child_us=197034`、
  `settled rounds=1 changed_fraction=0.000000`，无 `snapshot_stalled`）。修复后 `cargo test -p app-linux --lib` **224 passed**；
  `cargo build -p app-linux …`、`cargo fmt --check`、`test-capture-full`、i18n（7634）等门禁通过；DOM/OS 探针暗/浅 19/19、9/9。
- **边界**：仅 Linux Wayland native-below 有重复抓帧证据；X11/XWayland、Windows/macOS/Android/Web 运行时 **NOT VERIFIED**；
  其它浮动窗（对话框）本轮未逐一重复 10 次；5s 超时窗口若真无 frame clock 会放行并明确标 `composite=NOT_VERIFIED`。

## 88. 第八十五轮（2026-12-19）：转向 CAD 核心赛道——DimStyle 缺失变量、Layer States Update/Edit、核心命令官方入口、核心差距调研

用户指出不应继续围绕计算器等非核心对话框，要求转向 CAD 核心功能复刻。本轮四个核心 lane：

- **A. DimStyle 缺失标注变量（Rust+TS，核心标注）**：`DimStyle` 新增 9 字段并真实持久化/校验/投影/编辑：
  `DIMLTYPE`（默认 ByBlock，线型表名/符号）、`DIMLWD`/`DIMLWE`（线宽 token）、`DIMTFAC`（>0 有限）、`DIMFRAC`（0..=4）、
  `DIMARCSYM`（0..=2）、`DIMBLK1/2`/`DIMLDRBLK`（块名或空=内置箭头；不存在 `dimstyle.unknown_block`）。flat-table 兼容宏
  （新字段仅非默认写出、旧档缺键=默认、未知键仍拒绝）；`cad_status.dimStyles[]` 真实字段；DimensionStyle 修改表单
  Lines/Symbols and Arrows/Text/Primary Units 对应字段从 pending 启用为真实 select/Swatch；其余（DIMBREAK/DIMJOGANG/DIMTFILL/
  DIMSOXD/DIMTMOVE/DIMANNO 等）仍 pending。边界：渲染/DXF 对 DIMLTYPE/DIMLWD/DIMLWE/DIMTFAC/DIMFRAC/DIMARCSYM/箭头块
  未全部消费（仅存储/导出），已在报告注明。
- **B. Layer States Manager P1（TS，核心图层）**：按钮顺序按官方 `New.../Update/Edit.../Rename/Delete/Import.../Export...`；
  `Update` 真实提交 `LAYERSTATE SAVE <selected>`（宿主同名 replace）并轮询 `cad_layer_states` + `cad_layers` 交叉校验
  （missing/not_newest/count_mismatch/ok，才提示更新成功）；`Edit...` 打开 Edit Layer State 壳（真实名称/层数；11 个 restore
  复选框、Restore options、Help 禁用 pending，壳内无写命令）；Import/Export pending；New/Delete/Restore 保留。
- **C. 核心命令官方入口（TS）**：按 NOTES-ROUND11 补齐真实 ribbon/菜单入口：`UCSMAN`→View▸Coordinates（UCSICON 之后）、
  `STYLE`→Annotate▸Text、`MLEADERSTYLE`→Annotate▸Leaders（无假样式下拉）、`DIMSTYLE`→Home▸Annotation、`PURGE`→Application▸
  Drawing Utilities（manage▸cleanup 保留）、`DDPTYPE` 入 catalog/点样式谓词/local chrome（官方无 ribbon，不加按钮）；
  `ATTDISP` 从 View▸Display 移除（命令保留）；`ribbon.panel.viewstate` 显示名对齐 `Named Views`。全部走既有命令漏斗，
  新增源码契约 11 条。
- **D. 第 12 轮核心差距调研（NOTES-ROUND12 660 行 + 12 图 + 910 页）**：抽取 60+ 核心命令与仓库对照：无一条在 306 条具名拒绝表，
  差距是“命令内交互/上下文选项卡”；最大单点缺口 HATCH 创建（官方 7 面板 vs 仓库 3 面板 4 条目、捕获 0 个点）；夹点仅单模式
  GRIPSTRETCH；动态输入/捕捉追踪/极轴追踪/选择循环缺失；`MEASURE` 与测量命令同名冲突；28 条 fake GUID。下轮 P0：MEASURE、
  Hatch Creation 上下文面板、Hatch Editor 6 面板、Text Editor 8 面板、GRIPOBJLIMIT、修 GUID；P1：HATCH 多步捕获、夹点模式、
  动态输入+追踪、选择循环、在位 MTEXT 等。

### 第八十五轮验证（已运行）

| 命令 / 工具 | 结果 |
|---|---|
| `(cd apps/desktop-ui && npm test)` | exit 0；**3096 passed / 0 failed** |
| `cargo test -p cad-db --lib --locked` | **554 passed** |
| `cargo test -p cad-app --lib --locked` | **4010 passed / 3 ignored** |
| `cargo test -p cad-ui-core --lib --locked` | **1150 passed / 1 ignored** |
| `cargo check --workspace --all-targets --locked` / `cargo fmt --all -- --check` / clippy（改动 crate） | 通过 |
| `npm run build` / app-linux 构建 | exit 0 |
| DOM/OS 探针暗/浅 | 19/19、19/19、9/9、9/9 |
| 静态门禁：i18n **7669** / file-size **5849** / naming / architecture / command-docs / tauri-capabilities / fixture-manifest / capture-full / baseline / diff --check | 全部通过；i18n `AutoCAD`/`2024` 命中 0 |

边界：DimStyle 新字段渲染/DXF 互操作未全部消费（见报告）；Layer States 逐属性还原/Import/Export/Rename 未做；DDPTYPE 带参仍按
PTYPE 文法拒绝；ATTDISP 仅移除 ribbon 槽位；核心调研未改仓库。许可截图仅内部参照；逐像素 baseline NOT RUN；其它载体运行时
NOT VERIFIED。

## 89. 第八十六轮（2026-12-19）：八个并行核心 CAD 赛道——Hatch 创建/编辑上下文、Text Editor 8 面板、图层过滤器、TextStyle 字段、官方 MEASURE、GRIPOBJLIMIT、动态输入/追踪/选择循环与 HATCH 多步捕获调研

- **A. Hatch 上下文（TS；`contextual-hatch-create.ts` 385 新 + `contextual-hatch.ts` 231 重写 + 测试）**：
  - Hatch Creation 7 面板按官方顺序（边界/指定边界集/图案/属性/原点/选项/关闭）；真实项 Pick points→`HATCHPOINT`、
    Recreate→`HATCHGENERATEBOUNDARY`、参数行接既有 10 个 `hatch*` 工具参数、`HATCHTOBACK`、`HATCHEDIT` 族、Close→`CANCEL`；
    未建模项（Select objects/Remove boundaries/边界集/Pattern palette/颜色/透明度/图层/Associativity/Gap 等）disabled+pending。
  - Hatch Editor 3→6 面板（官方顺序），真实命令 14 条，其余 pending 并点名真实命令行形式。
  - lead 集成：`Ribbon.tsx` 在 `cad_status.tool` 为 `draw.hatch|draw.hatchpoint` 时优先显示 Creation 页签，捕获结束交还选择期
    Hatch Editor；readback `r18-hatch-creation-{dark,light}`：active tab `填充创建`、7 面板 `边界/指定边界集/图案/属性/原点/选项/关闭`。
- **B. Text Editor 上下文（TS；`contextual-text.ts` 重写 299 + 新测试）**：官方 8 面板（Style/Formatting/Paragraph/Insert/Spell
  Check/Tools/Options/Close），48 条目（13 live：`SETVAR TEXTSTYLE`/`SETVAR TEXTSIZE`/`FIND`/`TEXTMASK`/`TEXTUNMASK`/`SCALETEXT`/
  `TCASE` 5 型/`TEXTFIT`/`JUSTIFYTEXT` 9 位置/`TEXTALIGN`/`TEXTEDIT`/`PROPERTIES`/`TEXTTOFRONT`/`UNDO`/`REDO`；34 pending 富文本/
  字体/段落/列/字段/拼写）；无就地富文本会话，未伪造。
- **C. 图层过滤器/列菜单（TS；`layer-filter.ts`、`layer-filter-menu.ts`、`layer-columns.ts`、`LayersFilterPane.tsx`、`LayersPalette.tsx`）**：
  - 7 个官方预定义过滤器：All/All non-Xref（宿主无 xref ⇒ 恒真且 hint 说明）/All Used 真实；Xref/Xref Overrides/Viewport
    Overrides/Unreconciled pending；列菜单 8 项全真实（新增 9 个未建模列按官方顺序 disabled+pending）；过滤器右键 12 项，
    Isolate Group All Viewports/Active Viewport Only 变真实（frozen/off，跳过当前层与已目标状态层），其余真实项保留。
- **D. TextStyle 字体/尺寸/效果（Rust+TS；`StyleAttributes` 新类型 + `STYLE SET` 字段 + 状态 + 对话框）**：12 个字段
  （Font Name/Font Style/Big Font/Use Big Font/Height/Width Factor/Oblique/Upside down/Backwards/Vertical/Annotative/
  Match orientation）；旧档缺键=默认、非默认才写 `.ymodel`、严格解码、拒绝码 11 类、字段+resource keys 一条命令一次撤销；
  cad_status 12 字段严格投影；TextStyleDialog 对应控件真实可编辑。未消费：渲染/字距与 DXF/DWG 互操作（报告注明）。
- **E. 官方 MEASURE（Rust+TS）**：新 `CommandId::MeasurePoints`（选择子 `MEASURE`）按间隔放 POINT（LINE/ARC/CIRCLE/SPLINE/
  ELLIPSE/LWPOLYLINE 弧长权威；开曲线从不放远端端点、周期曲线含接缝；一条事务/一步撤销；拒绝 10 类含 4096 上限）；
  原距离测量 `CommandId::Measure` 改绑官方 `DIST`（行为/payload 不变，`MEASUREGEOM DISTANCE` 仍路由）；`MEASURE <distance>`
  session 文法/IPC 前拒绝；TS catalog/admission/hint 同步；块放置明确不支持（指向 DIVIDE）。
- **F. GRIPOBJLIMIT（Rust+TS；`cad-app/grips/limit.rs` 等）**：官方默认 100、范围 0..=32767、0=始终显示；真实 preference
  `view.grip.objLimit`（HostSettings/CadSettings/cad_set_setting）；超限无夹点 marker 且不可 arm、锁定层夹点抑制（混合保留非锁
  定）、解锁恢复、不写不撤销；`cad_status.gripSuppression` 可选投影；Options ▸ Selection 真实 Grip limit 行。
- **G. 调研 13（NOTES-ROUND13 701 行 + 20 图 + 42 页）**：动态输入/捕捉追踪/极轴追踪/选择循环官方行为；发现 `AUTOSNAP`
  总开关、动态输入已有只读浮层、四项均无需 DB/minor、`DYNBLOCKS` 不存在；P0 极轴追踪，P1 选择循环/OTRACK，P2 动态输入。
- **H. 调研 14（NOTES-ROUND14 668 行 + 29 图 + 48 页）**：HATCH 创建期多步捕获方案——`HatchPick` 工具种类 + `HatchPoints`
  载荷 + `create_hatch_from_points` 复用内部点→边界/孤岛管线；一致性与交互规范（Enter 应用/Esc 退出/拾点失败文案）；
  默认值差异（HPISLANDDETECTION=1、HPDRAWORDER=3）；Gap/Associativity/预览分阶段。
- **I. 探针/门禁**：DOM 探针需更新 Text Editor 面板选择器（旧 `文字编辑`→通用 `.ribbon-panel`），更新后 19/19；OS dark 第一轮
  5/9 是 **localStorage 持久化的图层面板开关**导致 `LAYER` 把已打开面板关掉（非应用回归），面板状态复位后重跑 9/9；已在文档记录该
  探针幂等性缺口。

### 第八十六轮验证（已运行）

| 命令 / 工具 | 结果 |
|---|---|
| `(cd apps/desktop-ui && npm test)` | exit 0；**3130 passed / 0 failed** |
| `cargo test -p cad-db --lib --locked` | **563 passed** |
| `cargo test -p cad-app --lib --locked` | **4044 passed / 3 ignored** |
| `cargo test -p cad-ui-core --lib --locked` | **1156 passed / 1 ignored** |
| `cargo test -p cad-host --lib --locked` | **574 passed / 1 failed**（既有 `vendor_views`，HEAD 已有） |
| `cargo check --workspace --all-targets --locked` / `cargo fmt --all -- --check` | 通过 |
| `npm run build` / app-linux 构建 | exit 0 |
| DOM 探针暗/浅 | **19/19、19/19** |
| OS 探针浅 / 暗（重跑） | **9/9、9/9**（暗首轮 5/9 为持久化面板开关状态） |
| 静态门禁：i18n **7860** / file-size **5850** / naming / architecture / command-docs / tauri-capabilities / fixture-manifest / capture-full / baseline / diff --check | 全部通过；i18n `AutoCAD`/`2024` 命中 0 |
| 聚焦读回 `r18-hatch-creation-{dark,light}`（`HATCH` 工具激活） | active tab `填充创建`；7 面板 `边界/指定边界集/图案/属性/原点/选项/关闭`；page tab 列表含临时 `填充创建` |

边界：Hatch Creation 真实参数行当前由既有工具选项条渲染（ribbon 内联参数控件未做）；Text Editor 无就地富文本会话（8 面板中
Insert/Spell/Close 等 pending）；TextStyle 字段渲染/DXF 未消费；MEASURE 无零拾取工具/ribbon 按钮/块放置；GRIPOBJLIMIT 无
命令行 sysvar 入口，纸空间/3D/其它载体未验证；动态输入/追踪/选择循环仅调研；HATCH 多步捕获仅方案。许可截图仅内部参照；逐像素
baseline NOT RUN；其它载体运行时 NOT VERIFIED。OS 探针的面板开关持久化幂等性问题仍存在（未修）。

## 90. 第八十七轮（2026-12-19）：八个并行核心赛道——HATCH Pick Points、极轴追踪、图案库、ATTDEF、Layer States 持久化、探针幂等性、官方 URL 修复、Grips 调研

- **A. HATCH Pick Points P0（Rust）**：`DrawToolKind::HatchPick`（`requires_selection=false`、Exact(1)，命令仍 `CommandId::Hatch`）+
  `DrawIntent::HatchPoints{seeds}` + `CommandPayload::HatchPoints` + `app_drawing/hatch_points.rs::create_hatch_from_points`；逐 seed
  复用内部点→边界/孤岛发现，多 seed 同平面合并为一条填充，一条事务/一步撤销；`create_hatch_point` 改为共用同一管线；与
  HATCHPOINT 同 seed/参数产出逐字段相等测试；拒绝码 `hatch.points/points_not_model/points_mixed_plane`；Enter 应用/Esc 取消。
  前端未接线（`draw.hatchpick` 未加入 tool keys/prompts），多点累加仍 Exact(1)。
- **B. 极轴追踪 P0（Rust+TS）**：`polar.rs` 纯函数（增量角倍数 + 附加角、最近角 5° 阈值、PolarSnap、Z 保持）；会话令牌
  `AUTOSNAP`=63、`POLARANG`=90、`POLARADDANG`、`POLARMODE`=0、`POLARDIST`=0、`SNAPTYPE`=0（`SETVAR`/SYSVDLG 闭集 25→31）；
  极轴与正交双向互斥（F8/`SETVAR AUTOSNAP` 同规则）；`cad_status.polar` 常驻 + `polarTracking` 命中 hint；状态栏 `POLAR` chip、
  F10 加速键；Drafting Settings Polar 页真实（增量角/附加角/绝对·相对）、Snap and Grid 的 PolarSnap/Polar Distance 真实；
  OTRACK/F11 与追踪设置仍 pending。TS 严格 parse；15+15+8 测试。
- **C. Hatch Pattern Palette（TS）**：新 `HatchPatternPaletteDialog`（ANSI/ISO/Other Predefined/Custom 四页签；ANSI 3 个真实图案由
  `TOOL_PARAMETER_SPECS.hatchPattern.choices` 派生；其余空+pending；选择经 `shell.stepToolParameter('hatchPattern')`，必要时先写
  `hatchPatternType=2`；无 hatch 捕捉时不可写）。lead 已接入 `Ribbon.tsx`（action → open，Host 挂载）。readback title `填充图案库`、
  四页签、OK/取消可用、帮助 pending。
- **D. ATTDEF Attribute Definition（TS）**：官方四组布局（Mode/Attribute/Text Settings/Insertion Point）；真实 Block（`cad_status.blocks`
  命名块）/Tag/Prompt/Default/Height/Rotation/X-Y-Z/Mode 组装 typed `ATTDEF ...`（引号规则、19 类拒绝、预览行）；裸 ATTDEF 经
  chrome-local surface 打开，带参不拦截；Justification/Text style/Annotative/Boundary width/拾取点/Help pending。readback title
  `属性定义`、字段/11 pending、确定在无有效 Tag/块时禁用（诚实）。
- **E. Layer States 持久化（Rust+TS）**：`.ymodel` → `variables.layer_states`（可选块；名称唯一/active 在表内/overrides 子集/上限 32/
  严格未知 key 拒绝；attributes 与 `tables/layers.json` 同 codec；空表不写、旧档=空、不升 minor）；SAVE/Save As/recovery 用 session
  覆盖、`install_snapshot` 恢复、new/import 清空、header-only 脏标记；前端提示由 session-only 改为随图保存；save→reopen 测试。
- **F. 探针幂等性（scripts）**：OS 探针从 437→902 行：独立 XDG data/cache/state/config、每次启动 wipe、按 PID 选窗/校验 1600x1000、
  幂等序列（`LAYERCLOSE`→`-LAYER NEW`→`LAYER`）、ffmpeg X11 帧差门控真实渲染帧、观测预算 30s、整轮重试；8/8（dark/light ×
  初始面板开/关各 2 次）9/9。**更正 §89 的记录**：此前面板开关并非 localStorage 持久化（源码为 idempotent open），失败根因是
  观测预算竞速 + 真实 chrome 延迟；现已修复。
- **G. 官方 URL 修复（docs）**：实测 38 条占位 GUID + 1 条拼错 GUID（共 39，非 NOTES 的 28）；19 条真实命令换真 GUID（CHS+ENU
  200 且标题一致），19 条本项目自造命令统一到官方命令索引并标“自造命令”，`MLEADERCOLLECT` 拼写修好；207/207 spec URL 实测 200；
  README 增 URL hygiene 说明；生成物手工同步未重跑。
- **H. 调研 15（NOTES-ROUND15 679 行 + 27 图 + 28 页）**：Grips 官方语义（Stretch→Move→Rotate→Scale→Mirror、Space/Enter 循环、
  右键/悬停菜单、Ctrl 循环、Shift 多夹点、Copy/Base point、Esc 保留已提交）；仓库仅 GRIPSTRETCH 单夹点；`GRIPSIZE` 决定框大小/
  命中区域（仓库用 pick_tolerance）；Move/Rotate/Scale/Mirror 可用 `transform_geometry`；菜单需证据门控；给出 P0 GripMode/菜单 →
  P1 ghost 预览/Shift 多夹点 → P2 子对象夹点方案。

### 第八十七轮验证（已运行）

| 命令 / 工具 | 结果 |
|---|---|
| `(cd apps/desktop-ui && npm test)` | exit 0；**3162 passed / 0 failed** |
| `cargo test -p cad-db --lib --locked` | **566 passed** |
| `cargo test -p cad-app --lib --locked` | **4099 passed / 3 ignored** |
| `cargo test -p cad-ui-core --lib --locked` | **1160 passed / 1 ignored** |
| `cargo test -p cad-host --lib --locked -- --test-threads=1` | **575 passed / 1 failed**（既有 `vendor_views`）；并行全量出现 `text3d` 与字体全局 OnceLock 的测试顺序竞态，官方全量门禁用 `--test-threads=1` |
| `cargo check --workspace --all-targets --locked` / `cargo fmt --all -- --check` | 通过 |
| `npm run build` / app-linux 构建 | exit 0 |
| DOM 探针暗/浅 | **19/19、19/19** |
| OS 探针暗/浅（新幂等脚本） | **9/9、9/9**（初始面板 closed；探针矩阵 8/8 全过） |
| 静态门禁：i18n **7966** / file-size **5868** / naming / architecture / command-docs / tauri-capabilities / fixture-manifest / capture-full / baseline / diff --check | 全部通过；i18n `AutoCAD`/`2024` 命中 0 |
| 聚焦读回 `r19-attdef-{dark,light}`（`ATTDEF`） | 标题 `属性定义`；Mode/Attribute/Text Settings/Insertion Point 字段；11 处 pending；无有效 Tag/块时确定禁用 |
| 聚焦读回 `r19-hatch-palette-{dark,light}`（HATCH → Pattern palette） | 标题 `填充图案库`；页签 `ANSI3/ISO0/其它预定义0/自定义0`；确定/取消可用、帮助 pending |

边界：HATCH Pick Points 前端未接线、仍 Exact(1)、Gap/Associativity/预览/边界集未做；极轴仅 2D、OTRACK/F11 未实现、阈值 5° 为本构建
声明值；图案库仅 ANSI 3 个真实图案；ATTDEF 未建模 Justification/Text style/Annotative/拾取点；Layer States 异机/其它载体未验证；
官方 URL 生成物手工同步未重跑；Grips 仅调研。许可截图仅内部参照；逐像素 baseline NOT RUN；其它载体运行时 NOT VERIFIED。

## 91. 第八十八轮（2026-12-19，安全点收尾）：HATCH 启动接入 HatchPick、Grips 模式/菜单模型、选择候选查询、DIMTEDIT 上下文；其余任务停止在安全点

用户要求停止在安全点、等待并行 agent 收尾；本轮只合并已自洽可编译的成果，未启动新功能。

- **已落地**：
  - **HATCH 启动**（Rust+TS）：裸 `HATCH` 路由改为 `BeginDraw(HatchPick)`（官方拾取内部点），`HATCHPOINT` 保留；HatchPick 从 Exact(1) 放宽
    `AtLeast(1)`（多点累加、Enter 应用、Esc 丢弃）；前端 `HATCH_CREATION_TOOL_KEYS`/`TOOL_PARAMETERS`/提示加入 `draw.hatchpick`，Hatch Creation
    页签在真实捕获中出现；同一 10 个 hatch 参数共用；新增提示 3 键。
  - **Grips P0 纯模型**（Rust）：`grips/mode.rs`（GripMode Stretch/Move/Rotate/Scale/Mirror 循环、Copy/Base point 状态）+
    `grips/menu.rs`（仅有截图证据的多段线顶点/边中点/圆弧/填充菜单；Add/Remove Vertex/Convert to Arc 等 pending；LINE/TEXT/INSERT/
    DIMENSION 不编造）。未接 host wire/marker/UI。
  - **选择候选查询**（Rust）：新 `picking/pick_candidates.rs`（同 pickbox 多候选、按距离排序、`candidates[0]` 与单命中逐字段一致；
    上限 16/truncated；旧 `PickReport` 不变）+ 8 测试。`SELECTIONCYCLING` sysvar/Ctrl+W/状态栏/DSETTINGS 未做（task 已释放待重新指派）。
  - **DIMTEDIT 上下文**（TS）：Dim 上下文页签补 `DIMEDIT`/`DIMTEDIT`/`DIMOVERRIDE`/`DIMSPACE` 头与 caret 子菜单；仅 `DIMEDIT RESET`
    为真实 live 行（其余选项 pending，因前端 `argument-command-predicates.ts` 尚未接纳 host 文法；该文件不在本轮写域）。
- **停止/未做（安全点）**：
  - GRIPSIZE 任务（task-96）无改动，已释放回 pending（发现真实持久化需改 viewer_config/render overlay，超出原写域；建议重新指派并扩范围）。
  - 选择循环只落候选查询；grip 模式未接 host；HATCH 多点捕获前端提示已接，但 Gap/Assoc/预览/Remove boundaries/边界集未做。
  - 本轮无新截图（避免在收尾时占用构建/证据）；上轮截图仍有效。
- **子 agent 收尾**：8 个 lane 均完成或被释放；工作树只保留可编译成果，任务板无 in_progress 遗留（selection/grip-size 已释放 pending）。

### 安全点验证（已运行）

| 命令 / 工具 | 结果 |
|---|---|
| `npm test` | **3167 passed / 0 failed** |
| `cargo test -p cad-db --lib --locked -- --test-threads=1` | **566 passed** |
| `cargo test -p cad-app --lib --locked -- --test-threads=1` | **4130 passed / 3 ignored** |
| `cargo test -p cad-ui-core --lib --locked -- --test-threads=1` | **1160 passed / 1 ignored** |
| `cargo test -p cad-host --lib --locked -- --test-threads=1` | **575 passed / 1 failed**（既有 `vendor_views`） |
| `cargo check --workspace --all-targets --locked` / `cargo fmt --check` | 通过 |
| `npm run build` / app-linux 构建 | exit 0 |
| DOM 探针暗/浅 | 19/19、19/19 |
| OS 探针暗/浅（幂等脚本） | 9/9、9/9 |
| 静态门禁（i18n 7990 / file-size 5887 / naming / architecture / command-docs / tauri-capabilities / fixture-manifest / capture-full / baseline / diff --check） | 全部通过；i18n `AutoCAD`/`2024` 命中 0 |

边界：本轮为停止在安全点，未做像素级视觉验收/新截图；HatchPick 前端已接工具键但未做真实点击截图；Grips/选择循环为模型/候选查询，未接交互；
Grip-size 未实现；其它载体运行时 NOT VERIFIED。

## 92. 第八十九轮（2026-12-19）：八核心赛道——GRIPSIZE、选择循环完成、HATCH 捕获 Undo、DIMTEDIT 文法、Plot P0、Table 7 面板、动态输入/MTEXT 调研

- **A. GRIPSIZE 完整实现（Rust+TS）**：官方默认 5、范围 1..255（DIP）；`grips/extent.rs` 单一派生 `grip_half_extent_world`，
  marker 尺寸与 `grip_at` 命中半径同源（删除视口高 1% 常量与 `pick_tolerance` 命中）；`ViewGrip.size`（旧档缺省 5）、
  viewer_config 越界拒绝、HostSettings/CadSettings/`cad_set_setting gripSize`/白名单；Options ▸ Selection 新增 Grip size 行；
  `cad_status.gripSize` 可选块 + 前端严格 parse（拆 `cad-status-parse-grip.ts`）；cad-engine overflow 探针同步，navigation 计数 +1 有注释。
- **B. 选择循环完成（Rust+TS）**：`SELECTIONCYCLING` sysvar（-2..=2、初始 0、负值关但记住）读/写/SYSVDLG；`cad_status.selectionCycling`
  （value/enabled/candidates/index，严格可选）；`Shift+Space` → `InputKind::CycleSelection` 在宿主实时光标重解析候选并循环；状态栏
  `SC` 芯片真实开关 + 候选计数；DSETTINGS `Allow selection cycling` 真实（列表盒/光标相关/象限/距离/静态仍 pending）；值 2 的
  Windows 对话框未实现（行为同 1，如实报告）。
- **C. HATCH 捕获 Undo（Rust+TS）**：官方创建期提示只有 `Undo` 键（无 Backspace/无内部点清空）；`undo_last_point` 对 HatchPick 弹掉
  最后 seed（空捕获拒绝），LINE 原语义保留；提示行追加真实计数 `已拾取 N 个内部点`；`U` 走 `cad_tool_option Undo`；Esc 取消仍不写。
- **D. DIMTEDIT/DIMEDIT 文法修正（TS）**：`argument-command-predicates.ts` 镜像宿主 `MOVE|LEFT|RIGHT|CENTER|HOME|ANGLE|OBLIQUE` 与
  `TEXT|RESET|HOME|ROTATE|OBLIQUE`，删除不存在的 DIMTEDIT ROTATE/RESET；Dim 上下文 `DIMTEDIT LEFT/RIGHT/CENTER/HOME`、`DIMEDIT HOME`
  变真实；Annotate ▸ Dimensions 尾部加 DIMEDIT/DIMTEDIT caret 头（selection gate 已有）；数值/文本项仍 pending。
- **E. Plot/Page Setup P0（Rust+TS）**：修复 `plot_layout()` 取“视口最多布局”缺陷 → 当前布局优先（陈旧 id 回退），Layout2 打印逐字节
  断言；Plot 对话框纸张/比例/旋转真实可编辑并回写（既有 payload），互斥按官方（to-file⇒copies、Layout⇒Center、Fit⇒Scale），
  Apply to Layout/OK 真实；Page Setup Manager 真实投影纸张/尺寸/来源，New/Import 按宿主无命名库改 pending；`PAGESETUP` 纸张/布局名
  支持引号名（含空格），未加引号空格仍拒绝；未增 format minor。
- **F. Table Cell 上下文 7 面板（TS）**：`contextual-table.ts` 扩为 Rows/Columns/Merge/Cell Styles/Cell Format/Insert/Data；真实 4 项
  `TABLEDIT`/`TABLESTYLE`/`TABLEEXPORT`/`PROPERTIES`，26 项 pending 并逐条写明真实命令行（`TABLEDIT MERGE/UNMERGE`、`MATCHCELL`、
  `TABLEDIT FORMAT …` 等）；保留原检测与真实项。
- **G. 调研 18（NOTES-ROUND18 698 行 + 8 图 + 25 页）**：DYN* 家族/字段锁/前缀 `#@*<`/错误态/DYNMODE 负值；仓库浮层只读、字段/
  词法/持久化缺口；P0 五件套（`cad_status.dynamicInput`、`dyn-field` 状态机、`dynFieldOwnsKey`、词法 v2、7 键持久化）。
- **H. 调研 19（NOTES-ROUND19 804 行 + 15 图 + 38 页）**：MTEXT 编辑器 3 形态/右键 22 项/8 面板 38 条目/格式码 16 行/DXF 组码 50 复用；
  仓库读侧近全覆盖、写侧为零；P0（原始/纯文本双视图、属性 5 行、文案修正、单行 TEXT 窄面板）、P1（格式码写回）、P2（行距/背景/列，
  背景+列需 FORMAT_MINOR 63）。
- **安全点/磁盘**：期间 /home 曾满（target 203G），已删 `target/debug/incremental`（-51G）恢复；其余 lane 用 `CARGO_INCREMENTAL=0` 继续。

### 第八十九轮验证（已运行）

| 命令 / 工具 | 结果 |
|---|---|
| `(cd apps/desktop-ui && npm test)` | exit 0；**3198 passed / 0 failed**（修正 text-tool 对 hatch 计数行的误断言） |
| `cargo test -p cad-db --lib -- --test-threads=1` | **566 passed** |
| `cargo test -p cad-app --lib -- --test-threads=1` | **4145 passed / 3 ignored** |
| `cargo test -p cad-ui-core --lib -- --test-threads=1` | **1168 passed / 1 ignored** |
| `cargo test -p cad-host --lib -- --test-threads=1` | **588 passed / 1 failed**（既有 `vendor_views`） |
| `cargo check --workspace --all-targets --locked` / `cargo fmt --all -- --check` | 通过 |
| `npm run build` / app-linux 构建 | exit 0 |
| DOM 探针暗（`--timeout 180`）/浅 | **19/19、19/19**（暗首轮 80s 超时因构建/磁盘慢；提高超时通过） |
| OS 探针暗/浅（幂等脚本） | **9/9、9/9** |
| 静态门禁：i18n **8067** / file-size **5891** / naming / architecture / command-docs / tauri-capabilities / fixture-manifest / capture-full / baseline / diff --check | 全部通过；i18n `AutoCAD`/`2024` 命中 0 |
| 聚焦读回 `r21-plot-{dark,light}`（PLOT） | 标题 `打印 - 模型`；字段/互斥/禁用态按 pending 输出；截图已生成 |

边界：GRIPSIZE 仅 2D marker/命中，无像素/GPU 证据；选择循环值 2 的 Windows 对话框未实现、画布徽标/列表盒未绘制；HATCH 只 undo-last，
无 clear/Remove boundaries/边界集；DIMTEDIT 数值/文本项 pending；Plot 设备/CTB-STB/stamp/预览/命名页面设置库未做；Table 无单元格选择模型；
动态输入/MTEXT 仅调研。其它载体运行时 NOT VERIFIED；逐像素 baseline NOT RUN。

（2026-12-19 收口注记：本段是**第 89 轮**边界；命名页面设置库、表格单元格选择、动态输入 P0、HatchEdit 对话框已在第 90 轮推进，
见下一节 §93。选择循环值 2 的 Windows 对话框、画布徽标/列表盒、HATCH 边界集与 clear 仍未做。）

## 93. 第九十轮（2026-12-19）：八核心赛道——动态输入 P0、MTEXT 双视图、表格单元格选择、命名页面设置库、Hatch 编辑对话框、视口/关联性/Grips P1 调研

- **A. 动态输入 P0（Rust+TS）**：`cad_status.dynamicInput`（fields/base/delta/pickOnly；base 复用 `ortho_previous_point`，delta 走 grid/PolarSnap
  输入管线但不施极轴/正交；无捕获省略）；`dyn-field.ts` 纯字段状态机（X 初始焦点、Tab 锁、`,`/`<`、`#@*`、非法红框、Esc 清字段、Enter
  提交）；词法 v2（`#`/`@`/`*`/`d<a`/裸距离）与 `apply_typed_tool_distance`（方向用受约束预览射线）接线；`dynFieldOwnsKey` 在 typeahead 前
  接管、无 DOM input、字段镜像单一草稿；`dynamicInput.delta` 列为 per-frame volatile。未做浮层 DOM/7 键/负值 DYNMODE/标注输入。
- **B. MTEXT P0（TS）**：新 `text-format.ts`（镜像 host `parse_mtext`，717 行）+ `text-format-summary.ts`；TextEditDialog 增「原始标记/纯文本」
  双视图（纯文本只读、切换零丢稿，焦点回原视图到末尾）；修 3 条与代码不符 pending 文案与多行 hint；`CLEAR_FORMATTING` 经官方 ENU/CHS
  复核**不移动**（Font→Color→Clear Formatting），新增顺序契约；5 条属性行未投影，报告 pending。
- **C. 表格单元格选择（Rust+TS）**：`TableCellSelection{entity,row,col}` 1-based；点击投影到表格平面网格（半开区间、合并回锚点、越界拒绝
  不夹取）；会话槽 + `cad_status.tableCell`（二次校验单一选择/网格）；上下文 7 面板在真实 cell 下将 `TABLEDIT MERGE/UNMERGE/FORMAT
  BORDER/ALIGN/ROTATION/COLOR/FILL/BORDERCOLOR/LINEWEIGHT`、`MATCHCELL` 变真实（地址不可用回 pending）；扩展前端参数语法与 `MATCHCELL`
  catalog；行列增删/数据格式/样式/边距仍 pending。
- **D. 命名页面设置库（Rust+TS）**：`.ymodel` → `variables.page_setups`（name/paper/width/height/rotation + 非默认 margins/scale/plot_type/
  paper_units；opt-in、旧档空、严格、容量 32、不升 minor）；`PageSetupLibrary` 会话 owner + header-only 脏标记 + save/open/new 清空；
  `PAGESETUP SAVE|RENAME|DELETE` 三种首词形式与 `cad_page_setups` 读取；Manager New/Rename/Delete 真实（Import 跨图形 pending）；
  Plot 对话框 Page setup 下拉与前端 `PAGESETUP SAVE` 准入**仍 pending**（停手边界）。
- **E. Hatch 编辑对话框（Rust+TS）**：`cad_status.hatchEdit`（仅恰 1 个直接顶层 Hatch：entity/layer/fill/patternType/pattern/scale/angle(度)/
  style/color(含 canonical ACI 或 null)/transparency(percent)/gradient/loopCount/associative=false）；HatchEditDialog 真实字段
  Type/Pattern/Angle/Scale/Color/Transparency/Layer/Island（按依赖顺序组装 `HATCHEDIT …`，本地全量校验，失败不半应用）；渐变/边界增删/
  关联/预览/继承 pending；裸 `HATCHEDIT` surface 打开，带参不拦截。
- **F/G/H. 调研 20/21/22（仓库外）**：视口对象化（伪实体方案 B、minor 63、夹点/MVIEW/VPCLIP 分层）；HATCH 关联性（`HatchAssociativity`、
  `assoc.paths` minor 63、DXF 97/330 post-pass、S2 事务依赖重建、降级矩阵）；Grips P1（GripSet、Shift 多夹点、index 精确 Stretch、Copy/
  Base point、ghost 预算、Mirror 需 `mirror_geometry_with_options`、11 条风险）。
- **数据/证据**：新增 `.ymodel` header 块 `page_setups`（无 minor）；本轮无新截图；`vendor_views` 仍为既有失败；文档行 HatchEdit 旧表述
  已 stale 待收口。

### 第九十轮验证（已运行）

| 命令 / 工具 | 结果 |
|---|---|
| `(cd apps/desktop-ui && npm test)` | exit 0；**3266 passed / 0 failed** |
| `cargo test -p cad-db --lib -- --test-threads=1` | **570 passed** |
| `cargo test -p cad-app --lib -- --test-threads=1` | **4172 passed / 3 ignored** |
| `cargo test -p cad-ui-core --lib -- --test-threads=1` | **1183 passed / 1 ignored** |
| `cargo test -p cad-host --lib -- --test-threads=1` | **596 passed / 1 failed**（既有 `vendor_views`） |
| `cargo check --workspace --all-targets --locked` / `cargo fmt --all -- --check` | 通过 |
| `npm run build` / app-linux 构建 | exit 0 |
| DOM 探针暗（重跑）/浅 | **19/19、19/19**（暗首轮 capture 退出 2，重跑通过） |
| OS 探针暗/浅 | **9/9、9/9** |
| 静态门禁：i18n **8191** / file-size **5905** / naming / architecture / command-docs / tauri-capabilities / fixture-manifest / capture-full / baseline / diff --check | 全部通过；i18n `AutoCAD`/`2024` 命中 0 |

边界：动态输入仅 P0（无浮层输入/7 键/标注输入）；MTEXT 仅只读双视图（无写回/背景/列/字段）；表格单元格选择仅会话态（无行列增删/格式引擎）；
命名页面设置 Plot 下拉与命令行准入 pending、Import/PSETUPIN pending；HatchEdit 渐变/边界/关联 pending；调研未改仓库。其它载体运行时
NOT VERIFIED；逐像素 baseline NOT RUN。磁盘曾近满，删除 incremental 后恢复。

## 94. 第九十一轮（2026-12-19，本轮后暂停）：Plot 命名库下拉、Grips 会话 P0、动态输入浮层只读字段、选择循环徽标、文档收口、Table/标注输入/视口 P0 调研

- **A. Plot Page setup 下拉（TS）**：`plotPageSetupModel`（`<None>` + 命名库真实条目；库不可用/空/陈旧选择分别取真实状态）；
  `PlotDialog` 的 Page setup 改为真实 `<select>`，选中把存储 paper/width/height/scale/rotation 载入可编辑字段（选择不写盘，写入仍走
  `Apply to/Layout`/OK 的 `PAGESETUP`）；`Add...` 内联表单提交 `PAGESETUP SAVE <name> <layout>` 并重读；`PAGESETUP SAVE|RENAME|DELETE`
  前端准入真实（带引号名规则），Import/PSETUPIN 仍 pending。
- **B. Grips 会话 P0（Rust+TS）**：`GripSession`/`GripSet`/能力表（Stretch/Move wired，Rotate/Scale/Mirror 具名 pending）；点击夹点变为 hot
  （零移动不写、不改变选择），拖动仍按现有提交；Space/Enter 循环模式、Esc 两级（先退会话再取消工具）；Move 走 `MoveEntities` 一条事务/
  一步撤销；`cad_status.gripSession`（mode/availableModes/copy/base/hotCount）；状态栏只读模式徽标 + 右键 grip 段（Next mode 真实、
  未接模式 pending）；Copy/Base point/多夹点/ghost 预览/热夹点颜色未接。
- **C. Dynamic Input 浮层只读字段（TS）**：`dynFieldRows` 按 status.fields 渲染 X/Y 或距离/角度；`pickOnly`/无块不渲染；焦点/锁/非法/
  source 属性可显示（entry 生产者尚未接，真实运行 pending 只读）；不建 DOM input，键所有权/命令行镜像未改。
- **D. 选择循环徽标（TS）**：`selectionCyclingBadge` 仅在 enabled 且 candidates≥2 显示真实 `SC i/n`（无循环步骤显示 `SC –/n`），
  title/aria 说明只读；未实现点击/列表盒（shell 输入通道未暴露）。
- **E. 文档收口（docs）**：`compatibility.md`、`autocad-2026-command-coverage.md`、`shortcuts.md`、`ymodel/data-model.md`（zh/en）同步
  HATCHEDIT 对话框/HATCH Pick points/PAGESETUP 命名库/TABLE 单元格选择/LAYERSTATE/MLSTYLE/UCS file-level 持久化/GRIPSIZE/GRIPOBJLIMIT/
  极轴/MEASURE/动态输入/选择循环；修正 stale “无对话框/会话级”表述；仍未实现项如实 pending；门禁通过。
- **F/G/H. 调研 23/24/25（仓库外）**：Table 格式引擎（DXF 90/91/300 与 CellState 8 位、行/列 op/合并重映射、minor 63 方案）；动态输入
  标注输入（DYNMODE=2 语义错误、wire 缺 angle、polar-by-construction、提交矩阵）；布局视口对象化 P0 实施清单（frame Option<EntityId>、
  4 字段、导入顺序、LAYOUT COPY 克隆、打印窄规则、minor 63 档位竞争）。

### 第九十一轮验证（已运行）

| 命令 / 工具 | 结果 |
|---|---|
| `(cd apps/desktop-ui && npm test)` | exit 0；**3297 passed / 0 failed** |
| `cargo test -p cad-db --lib -- --test-threads=1` | **570 passed** |
| `cargo test -p cad-app --lib -- --test-threads=1` | **4178 passed / 3 ignored** |
| `cargo test -p cad-ui-core --lib -- --test-threads=1` | **1185 passed / 1 ignored** |
| `cargo test -p cad-host --lib -- --test-threads=1` | **602 passed / 1 failed**（既有 `vendor_views`） |
| `cargo check --workspace --all-targets --locked` / `cargo fmt --all -- --check` | 通过 |
| `npm run build` / app-linux 构建 | exit 0 |
| DOM 探针暗（157s）/浅 | 19/19、19/19 |
| OS 探针暗/浅 | 9/9、9/9 |
| 静态门禁：i18n **8221** / file-size **5944** / naming / architecture / command-docs / tauri-capabilities / fixture-manifest / capture-full / baseline / diff --check | 全部通过；i18n `AutoCAD`/`2024` 命中 0 |

边界：Plot 选择不写“名字→布局”绑定（图只存值），Import/PSETUPIN pending；Grips Rotate/Scale/Mirror 仅循环不可提交，Copy/Base point/
多夹点/ghost 未接；动态输入浮层只读、entry 生产者未接、无 7 键/标注输入；选择徽标不可点击、无列表盒；调研未改仓库。其它载体运行时
NOT VERIFIED；逐像素 baseline NOT RUN。按要求本轮结束后暂停。

### 第九十一轮文档补充（docs-sync2，2026-12-19）

- **文档同步（只改内部 docs，不改代码/测试/i18n/UI）**：
  - `docs/compatibility.md`：新增「2026-12-19 第九十一轮交互层同步」小节，覆盖 Grips 会话 P0（click→hot/`Space`·`Enter` 循环/两级 `Esc`/`Move` 提交/`gripSession` 状态投影/状态栏只读徽标/右键 `grip` 段，Copy/Base point/多夹点/ghost/热夹点颜色仍 pending）、
    动态输入浮层只读字段（`dynFieldRows`；entry 生产者未接、无 DOM input）、选择循环 `SC i/n` 徽标（只读、点击/列表盒未接）、Plot Page setup 下拉/`Add...`/`PAGESETUP SAVE|RENAME|DELETE` 前端准入（选择不写盘、无名字→布局绑定；`Import…`/跨文件 `PSETUPIN` 仍 pending）；
    修正 stale：`PAGESETUP`/`-PAGESETUP` 与第九十轮表「Plot 对话框 Page setup 下拉仍 pending」、`GRIPSTRETCH` 行「松开提交一次命令 / Enter 仍只认活动工具 / 夹点右键菜单不存在」、早期夹点段落「弧端点/椭圆/样条/多段线顶点未实现」、第九十轮表「动态输入浮层只显示提示与只读世界坐标」等表述。
  - `docs/autocad-2026-command-coverage.md`：新增「第九十一轮交互层同步（不改变 980 已实现计数）」增补段；修正 `PAGESETUP` 行（两处）的 Plot 下拉/Add pending 表述。
  - `docs/shortcuts.md`：§3 补充 `F10` 极轴、`Ctrl+W` 选择循环、热夹点会话的 `Enter`/`Space`→`CONFIRM` 与两级 `Esc`；§4 从未接线清单移除 `F10`/`Ctrl+W`，修正 HATCH「先选闭合边界实体」与「`76=2`/`.pat` 仍缺失」的历史表述。
- **文档收口门禁（本次运行）**：`python3 scripts/check-command-docs.py` → `OK: 0 mismatches`；`python3 scripts/check-file-size.py` → `file-size OK: 5956 code file(s), limit 1000 lines`；`python3 scripts/check-file-naming.py` → `file-naming OK`；`git diff --check` → exit 0。
- **证据边界**：本次仅文档同步，未运行新的 GUI/GPU/逐像素/真机验收；逐像素 baseline NOT RUN，其它载体运行时 NOT VERIFIED。代码层测试与构建结果仍以本节上方「第九十一轮验证」表为准。

## 95. 第九十二轮（2026-12-20）：动态输入标注输入、Grips Copy/Base point、Table 格式/行列纯模型、文本属性 5 行、文档与调研

- **A. 动态输入标注输入 P0（Rust+TS）**：修正 DYNMODE 语义（0 off/1 pointer/2 dimensional/3 both；DYNPROMPT 独立）；wire `dynamicInput`
  增 `angle` 字段，宿主按步骤声明 `[x,y]`/`[distance,angle]`/`[distance]`（RECTANG 等排除、有 base 的自由点才给 angle）；
  `dyn-field` 支持 distance/angle 标注形态、Tab 锁、`<`/`,`、提交恒为 `distance<angle`（永不 `5,45`）；`tool-input`/take-gate 接纳；
  未做 DynLock/7 键/浮层 DOM/夹点维度。
- **B. Grips Copy/Base point（Rust+TS）**：Move 模式 Copy 走 `CopyEntities`（源保留、一条事务/撤销；Stretch+Copy 具名拒绝）；`B`/菜单
  Base point 拾取/取消/恢复，Move 用 `target-base`、Stretch 忽略；`C`/`B` 捕获键路由、状态 `copy/base/basePicking`、徽标/菜单真实；
  Rotate/Scale/Mirror/多夹点/ghost 仍未接。
- **C. Table 格式/行列纯模型（Rust）**：新 `table_entity`（format/visibility/grid/ops）：`TableCellFormat` 三元组 verbatim、Decimal/Whole/
  General/Text 渲染子集、其它类型显式拒绝 `tabledit.format_conflict`、9×15 可见性矩阵；6 个行列纯算子含 Table Direction Up/Down、
  合并 Shifted/Expanded/Shrunk/Reanchored/Removed、边距/宽高重映射与越界/1×1 拒绝；未接 wire/命令/UI，不升 minor。
- **D. 文本属性 5 行（Rust+TS）**：属性面板新增只读 `rotation`/`attachment`/`width_factor`/`line_spacing`/`wrap_width`（真实 Text 字段，
  `wrap_width=None` 显示 `none`，多选 mixed 沿用既有语义）+ 标签/i18n/测试。
- **E. 文档收口 2**：内部 docs 同步 Grips 会话 P0、动态输入浮层只读、选择循环徽标、Plot Page setup 下拉/Add/前端准入；修正 stale；
  仍 pending 项如实保留。
- **F/G/H. 调研 26/27/28**：HATCH 边界集/Remove/Add 实施清单（边界集只限 Pick Points，Remove 从边界定义移除对象、面积变大）；
  PSETUPIN/Import 跨图形页面设置与 PC3/PDF/DWF 方案（更正 DWF 可经 PLOT 选 DWF6 ePlot；当前 PSETUPIN 为同图复制、Import pending）；
  BATTMAN/ATTDEF/EATTEDIT 编辑 P2 清单（host 已支持 ATTDEF LOCK/ANNOTATIVE/WIDTH/WRAP/OBLIQUE，connector lock_position 丢等）。

### 第九十二轮验证（已运行）

| 命令 / 工具 | 结果 |
|---|---|
| `cargo test --workspace --locked --no-fail-fast -- --test-threads=1` | **EXIT 0**（清理 target/debug 后从零重建） |
| `(cd apps/desktop-ui && npm test)` | exit 0；**3307 passed / 0 failed**（save-gate 断言更新为捕获监听也可 defer） |
| `cargo fmt --all -- --check` | 通过 |
| 静态门禁：i18n **8227** / file-size **5956** / naming / architecture / command-docs / tauri-capabilities / fixture-manifest / capture-full / baseline / diff --check | 全部通过；i18n `AutoCAD`/`2024` 命中 0 |

边界：见各 lane 报告；本轮无新截图；`DYNMODE` 负值仍不可表示；Copy 单落点不吃多夹点；Table 格式引擎未接命令/写回；调研未改仓库。

## 96. 第九十三轮（2026-12-20）：HATCH 边界集、ATTDEF/BATTMAN、PSETUPIN 导入、表格行列命令、选择候选列表、MTEXT 写回纯模型、调研

- **HATCH 边界集/Remove/Add（Rust）**：`CandidateBoundary.sources`/`PlanarEdge.source`/`FaceLoop.sources`；`HatchPickOptions
  {boundary_set,excluded,additions}` 接创建管线；边界集只限 Pick Points；Remove 重新发现（不删源实体、移岛面积变大、移外框/无界拒绝）；
  Add 合并 loop（新岛/外框/冲突/非法 ref 具名拒绝）；一事务/一步 undo；未做前端/关联性/视口默认集。
- **ATTDEF/BATTMAN（Rust+TS）**：ATTDEF 对话框接 Lock/Annotative/Width/Oblique/Boundary width；BATTMAN Move Up/Down 走真实
  `BATTORDER`（constant 禁用/`attribute.constant_order`，一条事务）；connector `lock_position`（DXF 280）与 flags 分开读写并合并
  到 domain `locked_position`，roundtrip 测试；Edit/Remove 仍 pending。
- **PSETUPIN/Import（Rust+TS）**：新增 `PSETUPIN LIST <path>` / `PSETUPIN FROM <path> <name>... [REDEFINE]`（`-PSETUPIN` 同）；
  宿主经 PlatformFiles 有界读取+`DocumentArchive::read` 解码源 `.ymodel`（≤128MiB、仅 .ymodel、取消/陈旧/失败拒绝、不写当前库）；
  `PageSetupLibrary::import_from` 整批原子、同名冲突/redefine、容量/重复拒绝；Manager Import 真实（路径输入+名称勾选+Redefine/
  Cancel，无原生文件选择器）；保留旧同图复制；无 FORMAT_MINOR 变化。
- **Table 行列命令（Rust+TS）**：`TABLEDIT INSERTROW ABOVE|BELOW`、`DELETEROW`、`INSERTCOL LEFT|RIGHT`、`DELETECOL`；用
  `table_entity::ops` 重建 `TableGeometry`（保留 text/style/font/alignment/rotation/borders/colors/合并/边距/宽高），一条事务/undo；
  无 cell/越界/最后行列/空表/ragged/too_large 具名拒绝；contextual-table 6 项在有 cell 时真实，无 cell 仍 pending。
- **选择循环候选列表（Rust+TS）**：`selectionCycling.candidateRows`（index/kind/layer/handle/instance/sub_element，同 pick_candidates，
  最多16，全有或全无）；`SELECTIONCYCLING` 徽标为按钮、`SelectionCycleList` 真实标签+高亮+点击循环（无通道只读）；值2对话框未做。
- **MTEXT 格式写回 P1（TS 纯模型）**：新 `text-format-edit.ts`：Bold/Italic/Underline/Color 可逆编辑（`\f…|b1|i1;`/`\L`/`\C`/`\c`，
  `{}` 组），全文/区间（UTF-16 解码文本偏移），未知码原样保留、畸形拒绝；未接 UI（raw textarea 选区不是解码区间，不伪造）。
- **调研 29/30**：Grips R/S/M/ghost 清单（Mirror 默认替换/Copy 保留、selection 回写、marker 门控、ghost 预算）；HATCH 关联性 P0
  清单（assoc.paths minor 63、DXF 97/330、构造器/事务重建风险；minor 63 三路竞争建议 HATCH 63/视口 64/Table 65）。

### 第九十三轮验证（已运行）

| 命令 / 工具 | 结果 |
|---|---|
| `cargo test --workspace --locked --no-fail-fast -- --test-threads=1` | **EXIT 0**（清理 target/debug 192G 后从零重建） |
| `(cd apps/desktop-ui && npm test)` | exit 0；**3338 passed / 0 failed** |
| `cargo fmt --all -- --check` | 通过 |
| 静态门禁：i18n **8257** / file-size **5966** / naming / architecture / command-docs / tauri-capabilities / fixture-manifest / capture-full / baseline / diff --check | 全部通过；i18n `AutoCAD`/`2024` 命中 0 |

边界：见各 lane 报告；PSETUPIN 仅 `.ymodel` 路径输入、无原生文件选择器/进度分包；MTEXT 写回未接 UI；选择循环无值2对话框；
HATCH 无前端/关联性；Table 无 per-table direction 与 format 写回；本轮无新截图。

### 第九十三轮文档收口补记（2026-12-20，docs-only）

本节只记录文档同步与门禁；不新增运行/像素/真机证据。同步范围以 HEAD `2f5ce5ea` 的已提交实现为准：

- `docs/compatibility.md`、`docs/autocad-2026-command-coverage.md`：同步 HATCH 创建期
  `HatchPickOptions { boundary_set, excluded, additions }`（Rust 管线真实；前端捕获仍发送默认空选项，
  Ribbon 创建面板的 Remove boundaries/边界集仍 pending；`HATCHEDIT ADDBOUNDARIES`/`REMOVEBOUNDARIES`
  命令级真实、Hatch Edit 对话框内边界增删仍 pending；关联性仍仅调研）；ATTDEF/BATTMAN（ATTDEF 对话框
  Lock/Annotative/Width/Oblique/Boundary width 真实；BATTMAN Move Up/Down 走真实 `BATTORDER`，
  constant 拒绝 `attribute.constant_order`；connector 分开读写 DXF group 70/280 锁位并合并到域
  `locked_position`）；PSETUPIN（`LIST <path>` / `FROM <path> <name>... [REDEFINE]` 跨源 `.ymodel`
  导入 + Page Setup Manager `Import...`；保留旧同图纸复制；仅 `.ymodel`、无原生文件选择器、无进度分包）；
  Table 行列命令（`TABLEDIT INSERTROW ABOVE|BELOW`/`DELETEROW`/`INSERTCOL LEFT|RIGHT`/`DELETECOL` 真实，
  contextual-table 6 项在有 cell 时真实、无 cell 仍 pending）；选择循环 `candidateRows` +
  `SelectionCycleList` + 徽标按钮/无通道只读（值 2 选择对话框仍 pending）；MTEXT 格式写回纯模型
  `text-format-edit.ts`（未接 UI）。同时修正 BLOCK/TORIENT/TCASE/EXPLODE、ATTEXT/EATTEXT/ATTIN/ATTOUT
  的「无属性模型」等 stale 表述；历史轮次小节保留原文并注明以当前行/第九十三轮小节为准。
- `docs/shortcuts.md`：固定键位表补 `Shift+Space` 选择循环行（与 `SC` 徽标/候选列表点击共用同一
  `cycle_selection` 输入；文本/工具/夹点期间不接管）。
- 仍 pending：HATCH 前端交互 Remove/Add 与当前视口默认边界集、关联性；ATTDEF Multiple lines/Justification/
  Text style/Pick point/Help 与 BATTMAN Select block/Edit/Remove/Apply/Settings/Help；PSETUPIN 源仅
  `.ymodel`/无原生文件选择器/无进度分包；Table 数据格式/样式对话框、逐行边距、per-table direction/format
  写回；选择循环值 2 对话框与像素呈现；MTEXT 格式写回 UI 接线。

| 命令 / 工具 | 结果 |
|---|---|
| `python3 scripts/check-command-docs.py` | **EXIT 0**：`OK: 0 mismatches` |
| `python3 scripts/check-file-size.py` | **EXIT 0**：`file-size OK: 5979 code file(s), limit 1000 lines` |
| `python3 scripts/check-file-naming.py` | **EXIT 0**：`file-naming OK` |
| `git diff --check` | **EXIT 0** |

边界：文档收口只核对 HEAD `2f5ce5ea` 的已提交契约与前端接线；未运行 `cargo test`/`npm test`（NOT RUN，本轮未改代码/测试/UI/i18n）；
无真机/GPU/像素/性能结论；Windows/macOS/Android/Web 运行时 NOT VERIFIED。

## 97. 第九十四轮（2026-12-20）：Grips R/S/M、布局视口对象化 P0（minor 63）、HATCH 边界集前端、DynLock、选择循环值2、MTEXT 调研、文档

- **Grips Rotate/Scale/Mirror P0（Rust+TS）**：`GRIP_MODE_WIRED` 五模式；Rotate angle=atan2(target-base)-atan2(from-base)（wrap）、Scale factor=|target-base|（单位长度，参考 1）、Mirror base→target 轴线；
  Mirror 默认替换源（`erase_source=!copy`）、Copy 保留源、selection 回写新 id、不可镜像实体提交前具名拒绝；Rotate/Scale Copy 与 Stretch Copy 具名
  `grip.copy_pending`；零值 no-op；marker 仅 Stretch/Move 移动；无 ghost；菜单/状态/i18n 五模式真实。
- **布局视口对象化 P0（Rust+TS，minor 63）**：`PaperViewport` 增 `frame/source_handle/locked/hide_plot`（仅非默认写）；1:1 帧链接校验
  （`viewport.frame_missing/wrong_type/wrong_space/duplicate`）；`FORMAT_MINOR=63` + `has_viewport_frames`/`FORMAT_MINOR_LAYOUT_VIEWPORT_FRAMES`，
  旧档 `frame=None` 字节不变；导入 `link_layout_viewport_frames` 回填；MVIEW/VPORTS 一次 combined write 建帧、LAYOUT COPY 克隆、ERASE/LAYOUT DELETE
  级联；帧选择编辑命令拒绝 `viewport.not_a_polyline`、属性只读 4 行；打印窄规则（hide_plot/Plot 列，headless SVG 断言）；
  DXF/DWG 导出帧链接/夹点/MVIEW 选项/剪裁/着色/MAXACTVP 留后。
- **HATCH 边界集前端 P1（Rust+TS）**：DrawTool `apply_hatch_pick_option`（BoundarySet/Remove/Add 去重、具名拒绝）；`DrawIntent::HatchPoints`
  携带选项；session selectors `HATCHBOUNDARYSET/HATCHREMOVEBOUNDARIES/HATCHADDBOUNDARIES`；`cad_status.tool.hatchPick` 摘要；
  Ribbon 三行真实、提示行摘要；Select Objects/视口默认边界集/关联性/Gap/live preview 仍 pending。
- **DynLock P1（Rust+TS）**：`DynInputHint.locked`（x/y/distance/angle）；锁经 `ToolParameter` 瞬态 `dynLock*` 通道；`constrained_point` 统一
  cursor→grid→polar/ORTHO→锁，preview/提交/dyn_distance 同源；锁在步进/undo/cancel/complete/切模式清除；`dynField`/`DynamicInput` 挂锁
  只信宿主回传；未做 7 键/持久化/其它 DYNMODE。
- **选择循环值 2（TS）**：`selectionCyclingModal` 仅 value=2+enabled+candidates≥2+真实 rows 显示浮动对话框；真实标签/高亮/点击按宿主
  step 语义逐步 `cycle_selection`；Enter 前进一步、Esc/关闭只本地关闭；无 rows 回退不显示；值 0/1 保持原列表盒。
- **调研 31/32**：BATTMAN Edit/Remove、EATTEDIT Text Options/Properties、ATTDEF 完整字段 P1 清单（tag 改名迁移、payload/状态/UI 缺口）；
  MTEXT 写回 UI 解码选区映射（raw 映射/Plain 只读 textarea、无选区 typing-state、Clear 三分语义、报告/风险）。
- **文档收口 3**：docs 同步 round 27 的 HATCH 边界集/ATTDEF/BATTMAN/PSETUPIN/Table 行列/选择候选/MTEXT 写回；修复 TABLE 行表格结构等。

### 第九十四轮验证（已运行）

| 命令 / 工具 | 结果 |
|---|---|
| `cargo test --workspace --locked --no-fail-fast -- --test-threads=1` | **EXIT 0**（修复 archive FORMAT_MINOR pin 62→63 后重跑） |
| `(cd apps/desktop-ui && npm test)` | **3355 passed / 0 failed**（移除 tool-prompt-shape 叶子 re-export，改由 use-command-line 直接导入） |
| `cargo fmt --all -- --check` | 通过 |
| 静态门禁：i18n **8269** / file-size **5979** / naming / architecture / command-docs / tauri-capabilities / fixture-manifest / capture-full / baseline / diff --check | 全部通过；i18n `AutoCAD`/`2024` 命中 0 |

边界：见各 lane 报告；本轮无新截图；viewport DXF/DWG 导出帧链接、MVIEW 选项、夹点/剪裁/着色 pending；Grips R/S Copy、ghost、多夹点 pending；
HATCH 前端 Select Objects/视口默认边界集/关联性 pending；DynLock 浮层 x/y 步骤 `<` 极坐标无距离/角度行可挂锁；选择值2 为浮动列表非 Windows
模态；MTEXT 调研未改仓库。清理 target 后重建，`/home` 42G 可用。

### 第九十四轮文档收口补记（2026-12-20，docs-only）

本节只记录文档同步与门禁；不新增运行/像素/真机证据。同步范围以 HEAD `bd1a8cd4` 的已提交实现为准：

- `docs/ymodel/README.md`、`versioning.md`、`reference.md`、`data-model.md` 及 `zh-CN/` 对应四页：同步
  `FORMAT_MINOR = 63`（`FORMAT_MINOR_LAYOUT_VIEWPORT_FRAMES`）；补 minor 63 条目（`PaperViewport` 的
  `frame`/`source_handle`/`locked`/`hide_plot`，旧默认省略、旧档字节不变、旧读取器拒绝未知字段）；更新
  `tables/layouts.json` minor 标注与布局行说明；顺带修正中文 data-model 的几何 class 数 21→22 并补
  `PointCloud`（minor 62）。
- `docs/compatibility.md`、`docs/autocad-2026-command-coverage.md`：新增「第九十四轮能力同步」小节，记录
  Grips R/S/M（五模式全 wired；Rotate/Scale/Mirror 提交、Mirror 默认替换/Copy 保留、selection 回写、
  Rotate/Scale/Stretch Copy 拒绝 `grip.copy_pending`、无 ghost）、布局视口对象化 P0（minor 63、帧链接
  1:1 校验、MVIEW/VPORTS 建帧、LAYOUT COPY 克隆重指、ERASE/LAYOUT DELETE 级联、属性只读 4 行与
  `viewport.read_only`/`viewport.not_a_polyline`、打印窄规则；`locked` 仅存储）、HATCH 边界集前端
  （捕获选项从当前真实选择写入、会话选择子、Ribbon 三行、`tool.hatchPick` 摘要）、DynLock（`locked[]`
  投影 + `dynLock*` 瞬态通道 + `constrained_point` 预览=提交 + 挂锁只认宿主回传）、选择循环值 2
  （浮动候选对话框，非 Windows 模态）、MTEXT 写回现状（纯模型仍在但未接 UI；第九十四轮仅调研）。
  同时修正当前行的 stale：HATCH 前端「默认空选项」、Grips R/S/M 与 Copy/Base point pending 的当前行
  表述、LAYOUT/VPORTS/MVIEW 的旧「无写 API/边框不复制/按名拒绝」、选择循环值 2 pending、动态输入
  「无标注输入」等；历史轮次小节保留原文并注明以当前行/第九十四轮小节为准。
- `docs/shortcuts.md`：更新 LAYOUT/LAYOUTMERGE/LAYOUTWIZARD/VPORTS/VPCLIP/VPSCALE/LAYVPI 的过期
  「无写 API 按名拒绝」描述；`Shift+Space` 行补值 2 浮动对话框 Enter/Esc 行为；补动态输入锁（Tab →
  `dynLock*` 瞬态通道、浮层挂锁只认宿主）说明。
- `docs/layouts.md`：修正 `PaperViewport` 字段清单（补 `layer_overrides` 与 minor 63 的四个字段）。
- 仍 pending（本轮未写成已完成）：Grips 多夹点/多实体、3D 夹点编辑、ghost、热夹点颜色、
  `GRIPMULTIFUNCTIONAL`；视口 DXF/DWG 帧导出/夹点、MVIEW 选项、剪裁/着色/MAXACTVP/交互视口锁；
  HATCH 画布内对象点选式 Remove/Add、当前视口默认边界集、Select Objects、HPGAPTOL、关联性、实时预览；
  DynLock 7 键/持久化/其它 DYNMODE、浮层可编辑输入与 entry 发布；选择循环像素/真机证据；
  MTEXT 格式写回 UI 接线；以及既有命令覆盖缺口（不属本轮）。

| 命令 / 工具 | 结果 |
|---|---|
| `python3 scripts/check-command-docs.py` | **EXIT 0**：`OK: 0 mismatches`（785 canonical selectors / 72 aliases） |
| `python3 scripts/check-file-size.py` | **EXIT 0**：`file-size OK: 5993 code file(s), limit 1000 lines` |
| `python3 scripts/check-file-naming.py` | **EXIT 0**：`file-naming OK` |
| `git diff --check` | **EXIT 0** |

边界：文档收口只核对 HEAD `bd1a8cd4` 的已提交契约与前端接线；未运行 `cargo test`/`npm test`（NOT RUN，
本轮未改代码/测试/UI/i18n）；无真机/GPU/像素/性能结论；Windows/macOS/Android/Web 运行时 NOT VERIFIED。

## 98. 第九十五轮（2026-12-20）：HATCH 关联性 P0（minor 64）、BATTMAN Edit/Remove、MTEXT 写回 UI P0、DYN 7 键、视口 P1、调研

- **HATCH 关联性 P0（Rust+TS）**：`HatchAssociativity`（paths: loop_index/boundaries，严格校验）挂 `HatchGeometry.assoc`，5 个构造器同步；`.ymodel`
  仅关联写 `assoc.paths`、非关联/旧档不抬 minor；`FORMAT_MINOR=64`、`has_hatch_assoc()`、store-zip 档位；DXF 读 71/97/330 后置绑定 handle
  （缺 handle 诊断、不伪造），导出有效 handle 写 71/97/330；创建（拾点/选对象）按最终成环源记录 assoc；HATCHEDIT ADD/REMOVE、SEPARATE、
  HATCHSETBOUNDARY 保留/重排；`hatchEdit.associative` 真实；规则明确仅记录、不自动重建/降级（S5 未做），`DISASSOCIATE/ASSOCIATE` 仍拒绝。
- **BATTMAN Edit/Remove（Rust+TS）**：`BATTMAN EDIT <block> <tag> [TAG/PROMPT/DEFAULT/MODES]`、`BATTMAN REMOVE <block> <tag>`；定义级 patch
  一条事务/undo；tag 改名迁移所有引用 value.tag（保留值；未匹配报告）；constant/最后属性/未知/重复/空编辑拒绝；constant tag 不可改；
  Manager Edit 对话框（Tag/Prompt/Default/6 modes，constant 锁定）+ Remove 二次确认；Apply changes to existing references/Select block/
  Settings/Help 仍 pending；Viewer typed 写入拒绝；tag 改名语义官方核实。
- **MTEXT 写回 UI P0（TS）**：新 `text-format-map.ts`（raw/plain token 源映射、禁止切控制码/转义/堆叠/opaque/代理对）+ `text-format-dialog.ts`
  （选区格式化模型/1024 上限/明文不变/选区还原）；TextEditDialog Plain 改只读可选 textarea，Bold/Italic/Underline/Color/Clear 作用于真实选区
  （无选区禁用 typing pending、单行 TEXT 禁用、mixed、Clear 仅清 B/I/U/Color）；`text-format-edit.ts` 未改；Ribbon 仍 pending（无在位会话）。
- **DYN 7 键（Rust+TS）**：DYNPIVIS(1,0..2)/DYNPICOORDS(0,0..1)/DYNPIFORMAT(0,0..1)/DYNDIGRIP(31,0..31)/DYNDIVIS(1,0..2)/DYNTOOLTIPS(1,0..1)/
  DYNINFOTIPS(1,0..1) 入 ViewerConfig 持久化、CadSettingKey 50 键、MODELLED_SYSTEM_VARIABLES 39、SETVAR/SYSVDLG/SYSVARMONITOR、前端元数据；
  DYNPIVIS/DYNPICOORDS/DYNPIFORMAT 接真实显示/输入语义；其余 4 键仅真实读写、行为 pending；`DYNMODE` 0..3 未动。
- **布局视口 P1（Rust+TS）**：`MVIEW LOCK|UNLOCK`、`HIDEPLOT ON|OFF`（当前/显式索引，真实写 row、一条事务/undo）、`MVIEW POLY`；`MVIEW ON|OFF/
  SHADEPLOT/FIT/RESTORE/LAyer/OBJECT` 具名拒绝；`VPCLIP OBJECT`（单个闭合直段 polyline 作为 clip，同步 frame 几何）、`VPCLIP POLY` 接线、
  `VPCLIP DELETE` 具名拒绝（无 pre-clip 字段）；`SETENTITYPROPERTY` 可写 `viewport_locked/viewport_hide_plot`，其余只读；locked 参与
  VPSCALE/ALIGNSPACE/VPSYNC 拒绝；MVSETUP/LAYOUTWIZARD 建帧；打印窄规则随 hide_plot 变化；不升 minor。
- **调研 33/34**：Table Cell Format/CellState/minor 65 清单（官方无 TABLEDIT LOCK，锁入口 ribbon；格式锁不影响解锁）；Plot PC3/PDF Options/DWF/
  CTB-STB 清单（PlotDialog 979 行需拆组件、PDF OCG 设计、minor 64 已被 HATCH 占用的协调）。
- **文档收口 4**：docs 同步视口 P0/minor63、Grips RSM、HATCH 边界集前端、DynLock、选择循环 value2、MTEXT 现状；ymodel 文档 minor 62→63。

### 第九十五轮验证（已运行）

| 命令 / 工具 | 结果 |
|---|---|
| `cargo test --workspace --locked --no-fail-fast -- --test-threads=1` | **EXIT 0**（修复 archive minor pin 63→64、重新生成 wire goldens） |
| `(cd apps/desktop-ui && npm test)` | **3398 passed / 0 failed**（更新 BATTMAN argument selector 三处钉表） |
| `cargo fmt --all -- --check` | 通过 |
| 静态门禁：i18n **8318** / file-size **5993** / naming / architecture / command-docs / tauri-capabilities / fixture-manifest / capture-full / baseline / diff --check | 全部通过；i18n `AutoCAD`/`2024` 命中 0 |

边界：见各 lane 报告；HATCH 关联仅记录不自动重建；BATTMAN Apply/Select block/Settings pending；MTEXT Ribbon 仍 pending、Undo/Redo 未做；
DYN 4 键行为 pending；viewport ON/OFF、剪裁删除、着色/MAXACTVP pending；本轮无新截图。


### 第九十五轮文档收口补记（2026-12-20，docs-only）

本节只记录文档同步与只读门禁；不新增运行/像素/真机证据。同步范围以 HEAD `02ec3ad5` 的已提交实现为准；
上节「第九十五轮验证（已运行）」的 cargo/npm 数字来自实现 lane 的执行记录，**本 docs-only lane 未重跑
`cargo`/`npm`/`tsc`（NOT RUN，按任务约束）**。

- `docs/ymodel/README.md`、`reference.md`、`versioning.md`、`data-model.md` 及 `zh-CN/` 对应四页：同步
  `FORMAT_MINOR = 64`；补 minor 64 条目（`cad:Hatch` 可选 `assoc` 的 `paths`：逐环 `loop_index` +
  来源实体 `boundaries`，严格升序/在界/非空不重复；非关联/旧档省略该键，pre-64 字段集逐字节不变；
  `FieldKind::HatchAssoc` → `hatch_assoc`）；说明该记录仅为来源记录（边界编辑不自动重建/降级）。
- `docs/compatibility.md`：新增「第九十五轮能力同步」小节（HATCH 关联性 P0/minor 64：assoc.paths、
  DXF 71/97/330、创建/编辑保留/重排、仅记录不重建；BATTMAN EDIT/REMOVE：tag 改名迁移值、constant/
  最后属性/未知/重复/空编辑拒绝、Manager Edit/Remove、Apply/Select block/Settings/Help pending；
  MTEXT 写回 UI P0：raw/plain 源映射、只读可选 textarea、B/I/U/Color（ACI）/Clear 真实选区、Ribbon
  pending；DYN 7 键：持久化/SETVAR/SYSVDLG/SYSVARMONITOR、DYNPIVIS/DYNPICOORDS/DYNPIFORMAT 行为、
  其余 4 键仅读写下行为 pending；布局视口 P1：MVIEW LOCK/HIDEPLOT/POLY、VPCLIP OBJECT/POLY、属性写
  `viewport_locked`/`viewport_hide_plot`、MVSETUP/LAYOUTWIZARD 建帧、`ON/OFF`/`VPCLIP DELETE` 等具名拒绝）。
  同时修正当前行/旧轮次行的 stale：HATCH 关联性「仅调研/未建模」、BATTMAN「Edit/Remove 无写」、
  MTEXT「未接 UI」、DYN「7 键未做」、MVIEW/VPCLIP/MVSETUP/LAYOUTWIZARD 的旧选项/属性只读表述、
  SYSVDLG「仅 15 个变量」（现闭集 39）；第 94 轮小节中已被落地的 pending 表述由第九十五轮小节显式取代。
- `docs/autocad-2026-command-coverage.md`：新增「第九十五轮增补」（不改变 980 已实现计数），并更新
  `HATCH`/`-HATCH`/`HATCHEDIT`、`BATTMAN`、`MTEXT`、`MVIEW`、`MVSETUP`、`VPCLIP`、`LAYOUTWIZARD`、
  `SYSVDLG` 主行与索引行；修正 HATCH 关联性未来工作项（自动重建/失效规则仍缺）与旧审计行的过期表述。
- `docs/shortcuts.md`：`VPCLIP` 行补 `POLY`/`OBJECT`/`DELETE` 拒绝；新增 `MVIEW` 行（创建 + LOCK/
  HIDEPLOT + 具名拒绝选项）；修正 §4「HATCH 仍未实现：关联性」为「仅自动重建/降级仍缺（来源记录已实现，
  minor 64）」；动态输入锁段补 7 键持久化/SETVAR 说明。
- 仍 pending（本轮未写成已完成）：HATCH 边界编辑后的自动重建/降级（S5）、反应器、`ASSOCIATE`/
  `DISASSOCIATE`、`DRAWORDER BOUNDARY`、实时预览、图案选择对话框、`HPGAPTOL`；BATTMAN `Apply changes
  to existing references`/`Select block`/`Settings`/`Help`；MTEXT Ribbon 格式开关、对话框 Undo/Redo、
  背景/分栏/字段；DYN 4 键行为与 `DYNMODE` 负值语义；视口显示 `ON/OFF`、`SHADEPLOT`、`MAXACTVP`、
  `VPCLIP DELETE`（pre-clip 字段）、交互视口锁/拖拽；以上无真机/GPU/像素证据。

| 命令 / 工具 | 结果 |
|---|---|
| `python3 scripts/check-command-docs.py` | **EXIT 0**：`OK: 0 mismatches`（778/5/2/216 selectors, 72 aliases, 785 canonical selectors；§2 rows 91） |
| `python3 scripts/check-file-size.py` | **EXIT 0**：`file-size OK: 6013 code file(s), limit 1000 lines` |
| `python3 scripts/check-file-naming.py` | **EXIT 0**：`file-naming OK` |
| `git diff --check` | **EXIT 0** |

边界：文档收口只核对 HEAD `02ec3ad5` 的已提交契约与前端接线；未运行 `cargo test`/`npm test`/`tsc`（NOT RUN，
本轮未改代码/测试/UI/i18n）；无真机/GPU/像素/性能结论；Windows/macOS/Android/Web 运行时 NOT VERIFIED。

## 99. 第九十六轮（2026-12-20，git worktree 并行）：Table 格式/锁 minor65、HATCH 关联编辑、Plot/PDF 选项、EATTEDIT 选项、Grips ghost、MTEXT UI P1

本轮按新协作方式：8 个 subagent 在独立 git worktree 只编辑文件/测试（不运行构建测试），lead 合并、验收、派发修复。

- **Table 单元格格式/锁 P0（minor 65）**：TableCellFormat 下沉 cad-domain、`TableCellState(u8)`（content/format lock/read-only/linked）、cell format/state 只在非默认写出、`FORMAT_MINOR=65`/`has_table_cell_format_state`/store-zip 读档门禁；DXF state/format 往返；`TABLEDIT LOCK/UNLOCK [CONTENT|FORMAT|ALL]`、`TABLEDIT FORMAT DATATYPE/UNIT/FMT`、内容/格式锁保护、MATCHCELL 复制 format 不复制 state、行列保留 format/state、`cad_status.tableCell.state`；未接显示渲染/完整对话框。
- **HATCH 关联编辑（Rust+TS）**：`HPASSOC` sysvar/root preference（默认 1，0/1，SETVAR/SYSVDLG，MODELLED_SYSTEM_VARIABLES 40；创建关联尊重 0/1）；`HATCHEDIT DISASSOCIATE`（清 assoc/undo/不变拒绝）、`HATCHEDIT ASSOCIATE`（预选 hatch+闭合边界对象，按已存环重建，不匹配/多 hatch/无源/块成员拒绝，内部点形式未建模）；HatchEdit 对话框/上下文真实关联行；仍不自动重建（S5）。
- **Plot Options/PDF Options（TS）**：Plot Options 真值/pending 原因（object lineweights/transparency true、plot styles/background false、其余 null 说明），Printer/Plotter 只读真实说明（无 device，不伪造 PC3）；新 `PdfOptionsDialog` + `cad/pdf-options.ts` 9 项只读真值/原因，Plot 对话框 PDF Options... 入口；DWF/DWFx 拒绝测试钉住；未改输出器/PC3/CTB/STB。
- **EATTEDIT Text Options/Properties（Rust+TS）**：payload/语法支持 style/justify/width/oblique/wrap/annotative/layer/color/linetype/lineweight；写入一事务/undo；locked_position 仅锁位置；保留 value-level annotative；value.layer 锁检查；未知 style/justify 拒绝；ATTSYNC 重置实例覆盖；状态值行 text/properties 投影；Enhanced Attribute Editor Text Options/Properties 真实可编辑；ATTDEF STYLE/JUSTIFY 真实；未建模项 pending。
- **Grips ghost 预览 P1（Rust+TS）**：`ghost_transform`（Move/Rotate/Scale/Mirror；Stretch 走热夹点几何预览；Mirror 交换三角 winding）；`grip_ghost` overlay 用显示表示构建批（实体/批/顶点预算 64/256/20k），超限/缺字体/不支持表示 → 不画 + 单条诊断；OverlayInputs/fingerprint/prepare_publish 接线；仅 2D 热会话拖动、Copy 被拒不出 ghost；只读无事务；每帧重建显示表示（未驻留缓存），3D/多夹点跳过。
- **MTEXT 写回 UI P1（TS）**：对话框本地 Undo/Redo（内容+格式，IME 安全、最多 100 步、独立于图纸撤销）；Strikethrough/Overline；字符级 Clear 6 属性（保留字体/字高/段落）；ColorChooser ACI/ByLayer/ByBlock/真彩色；Ribbon 仍 pending（无选区通道），文案修正；`text-format-edit.ts` 999 行。
- **调研 35**：Layer States `.las` 导入/导出清单（官方 Help 无 .las 文本规范；社区样例 2022+ 结构、290 语义冲突、编码/夹具需求；P0 模型字段/严格编解码/命令/UI；`.las` 与点云扩展名冲突需嗅探）。
- **文档收口**：docs-sync5 同步第九十五轮能力与 ymodel minor 64。

### 第九十六轮验证（已运行）

| 命令 / 工具 | 结果 |
|---|---|
| `cargo check --workspace --all-targets --locked` | **EXIT 0**（修复 eattedit noChange、grip_session Ref、hatch 测试借用、table/hatch 测试与 archive pin 65） |
| `cargo test --workspace --locked --no-fail-fast -- --test-threads=1` | **EXIT 0** |
| `(cd apps/desktop-ui && npx tsc --noEmit && npm test)` | TSC 0；**3432 passed / 0 failed**（修 PDF_OPTION_* 单数导出、mtext 测试括号、BATTMAN selector 钉表等） |
| `cargo fmt --all -- --check` | 通过（lead 合并后 `cargo fmt --all` 一次） |
| 静态门禁：i18n **8415** / file-size **6038** / naming / architecture / command-docs / tauri-capabilities / fixture-manifest / capture-full / baseline / diff --check | 全部通过；i18n `AutoCAD`/`2024` 命中 0 |

边界：见各 lane 报告；本轮无新截图；所有子智能体未运行构建/测试，验证均由 lead 执行；合并冲突仅 i18n（union + 保留双方新值）与测试钉表；清理 target/debug 后重建，`/home` 约 100G 可用。

### 第九十六轮文档收口补记（2026-12-20，docs-only）

本节只记录文档同步与只读门禁；不新增运行/像素/真机证据。同步范围以 HEAD `3e3c83b5` 的已提交实现为准；
上节「第九十六轮验证（已运行）」的 cargo/npm 数字来自实现/lead 的执行记录，**本 docs-only lane 未重跑
`cargo`/`npm`/`tsc`（NOT RUN，按任务约束）**。

- `docs/ymodel/README.md`、`reference.md`、`versioning.md`、`data-model.md` 及 `zh-CN/` 对应四页：同步
  `FORMAT_MINOR = 65`；补 minor 65 条目（`cad:Table` 单元行可选 `format` 对象 `data_type`/`unit_type`/
  `format_string` 与可选 `state` 整数 `0..=255` 位掩码；默认 General/0 省略键、pre-65 字段集逐字节一致；
  锁定状态显示渲染未接）。minor 66/67 不写（当前 HEAD 仅到 65）。
- `docs/compatibility.md`：新增「2026-12-20 第九十六轮能力同步」小节，覆盖 Table 单元格格式/锁 P0（minor 65：
  `TableCellFormat`/`TableCellState`、稀疏编码、`TABLEDIT LOCK/UNLOCK`、`FORMAT DATATYPE/UNIT/FMT`、
  内容/格式锁保护、`MATCHCELL` 不复制 state、行列保留、`cad_status.tableCell.state`、显示渲染未接）、
  HATCH 关联编辑（`HPASSOC` 偏好/SETVAR/SYSVDLG、`HATCHEDIT ASSOCIATE`/`DISASSOCIATE`、对话框/上下文关联行、
  不自动重建）、Plot Options/PDF Options（真值/pending、Printer 只读、9 项只读、DWF 拒绝、无 PC3/CTB/STB）、
  EATTEDIT Text Options/Properties（真实写入、`locked_position` 仅锁位置、ATTSYNC 重置、状态/UI、ATTDEF
  STYLE/JUSTIFY、未建模项 pending）、Grips ghost（`ghost_transform`、overlay 预算/诊断、仅 2D 热会话、无驻留
  缓存、只读无事务）、MTEXT UI P1（本地 Undo/Redo、Strike/Overline、Clear 6 属性、ColorChooser、Ribbon
  pending）、调研 35（`.las` 只调研不实现）。同步修正当前行/旧轮次 stale：HATCH 关联编辑不再按名拒绝、
  MTEXT 对话框 Undo/Redo 与 ColorChooser、Grips ghost 预览、EATTEDIT 对话框、Table 数据格式无模型、
  ATTDEF Justification/Text style pending、MATCHCELL 格式/状态规则。
- `docs/autocad-2026-command-coverage.md`：新增「第九十六轮增补」（不改变 980 已实现计数：289 完整 + 691
  部分 / 1 未实现），并更新 `ATTDEF`/`ATTSYNC`/`EATTEDIT`/`HATCH`/`-HATCH`/`HATCHEDIT`/`-HATCHEDIT`/
  `MATCHCELL`/`MTEXT`/`PLOT`/`TABLE`/`TABLEDIT`/`LAYERSTATE`/`LAYERSTATESAVE` 主行与索引行；修正旧轮次
  增补中的 stale pending 表述。
- `docs/shortcuts.md`：§2 新增 `TABLEDIT`/`MATCHCELL`/`HATCHEDIT`/`EATTEDIT` 行，`PLOT` 行补 Plot/PDF
  Options 只读边界与 DWF 拒绝；§3 补 MTEXT 对话框本地 Undo/Redo 键（仅草稿，不是图纸撤销）与 Grips ghost
  预览边界；§4 更新 HATCH/MTEXT 仍 pending 清单。
- 仍 pending（本轮未写成完成）：Table 锁定状态显示渲染、数据格式/样式对话框、per-table direction/format
  写回、逐行边距；HATCH 自动重建/降级（S5）、反应器、`DRAWORDER BOUNDARY`、实时预览、`HPGAPTOL`、创建面板
  关联开关、内部点式 `ASSOCIATE`；Plot PC3/CTB/STB、PDF 字体/图像/OCG/链接/书签、Plot Options 可编辑；
  EATTEDIT `Select block`/`Backwards`/`Upside down`/`Plot style`/`Help`、ATTDEF `Multiple lines`/`Pick
  point`/`Help`；Grips 热夹点颜色、多夹点/多实体、3D 夹点、`GRIPMULTIFUNCTIONAL`；MTEXT Ribbon、段落清除/
  背景/分栏/字段；`.las` 全部实现。以上无真机/GPU/像素证据。

| 命令 / 工具 | 结果 |
|---|---|
| `python3 scripts/check-command-docs.py` | **EXIT 0**：`OK: 0 mismatches`（778/5/2/216 selectors, 72 aliases, 785 canonical selectors；§2 rows 94） |
| `python3 scripts/check-file-size.py` | **EXIT 0**：`file-size OK: 6038 code file(s), limit 1000 lines` |
| `python3 scripts/check-file-naming.py` | **EXIT 0**：`file-naming OK` |
| `git diff --check` | **EXIT 0** |

边界：文档收口只核对 HEAD `3e3c83b5` 的已提交契约与前端接线；未运行 `cargo test`/`npm test`/`tsc`（NOT RUN，
本轮未改代码/测试/UI/i18n）；无真机/GPU/像素/性能结论；Windows/macOS/Android/Web 运行时 NOT VERIFIED。

## 100. 第九十七轮（2026-12-20，worktree 并行）：Table 格式渲染、HATCH 自动重建 S5、BATTMAN Apply、.las 导入导出、Plot 设备名 minor66、Grips 多夹点

- **Table 单元格格式渲染 P1**：`cell_format_display::render_cell_display_text`/`TableCellGeometry::display_text` 对已支持类型（General/Text/Decimal/Whole）输出格式化显示；
  不支持/非法/非数字回退原文并在 representation 诊断 `representation.table_cell_format_fallback`（Completeness::Partial）；原值/属性/编辑/FIND/CSV/DXF 不变；显示缓存随 revision 重建；`TABLEDIT FORMAT` 失效边界缓存。
- **HATCH 关联自动重建 S5 P0**：cad-db 统一 NewWrite 入口 `append_hatch_updates` 对边界变化重建关联 hatch（闭合更新保持关联/失联保留旧几何+诊断）；HATCH 自身 locked/frozen 层跳过、边界层 off/frozen 仍重建；同 batch/同 revision/一步 undo（app 追加 undo patches 与 `hatch.rebuilt`/`hatch.association_lost` 诊断）；未覆盖 parametric 直写路径；S5 仅 MOVE/ERASE/EXPLODE/TRIM/拼接测试覆盖。
- **BATTMAN APPLY / Select block / Settings**：`BATTMAN APPLY <block>` 定义传播到现有 INSERT（值保留/缺失默认/constant 默认/locked_position 保留/陈旧值报告/一事务 undo）；`BATTMAN SETTINGS APPLY ON|OFF` 会话开关（OFF 拒绝 APPLY，ATTSYNC 不受限；不落盘）；`blockAttributes.applyChangesToExistingReferences` 状态；UI Apply/Select block/Settings 真实（Select block 取当前单个顶层 INSERT 的真实块）；其余 Settings/Help pending。
- **Layer States `.las` P0**：layer state 行可选 description/restore_mask/space_raw（仅非默认写，不升 minor）；严格单状态 2022+ `.las` 编解码（行号错误、未知/畸形/多状态/非 UTF-8 拒绝、`LASF` 嗅探、290 原样、440 仅 0、4096 层上限）；`LAYERSTATE EXPORT/IMPORT [REPLACE]`（HostResources 原子/失败无写、全量校验后一次写、未知层/线型拒绝、不创建缺失层）；Manager Import/Export 真实（路径/REPLACE/读回确认）；Rename 仍 pending。
- **Plot 设备名/Plot Style 只读（minor 66）**：`PlotSettingsRecord` 可选 `device_name`/`plot_style_sheet`（仅非默认写、旧档 None、FORMAT_MINOR 66 推导/读档门禁、普通文档不抬）；DXF/DWG 导入 acadrust printer/plot style 映射；导出不写回（测试钉住）；`layouts[].paper.plotDevice/plotStyle` 状态严格 parse；Plot 对话框只读显示真实值/No device/None 并标注 not applied；不改输出器/PC3/CTB。
- **Grips 多夹点 P1**：`GripSet` 多 hot（Shift+点击添加/移除，不实现窗口选夹点）；hot markers 橙色 overlay 全显示；多夹点 Stretch 按 index 精确顶点移动（重合不同 index 不动、一事务/预检/undo）；多夹点 Move 整选择（Copy 复制）；多 hot Rotate/Scale/Mirror 具名 `grip.multi_mode_pending`；Stretch+Copy 拒绝；热夹点多模式不发布 ghost（Move 保留）；状态 hotCount/徽标/菜单/i18n。
- **调研 36**：视口 P2 清单（ON/OFF、MAXACTVP 为 drawing-saved 且不影响出图、OFF 隐藏 model 内容但边框仍可见、Shade plot、VPCLIP 无官方多环规范、VPLAYER 可覆盖属性无 VP On/Off/Plot、VPLAYEROVERRIDES/MODE；建议视口 P2 用 minor 67；导入 is_off/组68 当前忽略是真 bug）。
- **文档收口 6**：docs-sync6 同步第九十六轮能力；ymodel 文档 minor65。

### 第九十七轮验证（已运行）

| 命令 / 工具 | 结果 |
|---|---|
| `cargo check --workspace --all-targets --locked` | **EXIT 0**（回派修复 plot-device/layerstate/battman 测试编译错误） |
| `cargo test --workspace --locked --no-fail-fast -- --test-threads=1` | **EXIT 0** |
| `(cd apps/desktop-ui && npx tsc --noEmit && npm test)` | TSC 0；**3437 passed / 0 failed** |
| `cargo fmt --all -- --check` | 通过（lead 合并后格式化） |
| 静态门禁：i18n **8442** / file-size **6052** / naming / architecture / command-docs / tauri-capabilities / fixture-manifest / capture-full / baseline / diff --check | 全部通过；i18n `AutoCAD`/`2024` 命中 0 |

边界：见各 lane 报告；本轮无新截图；子智能体未运行构建/测试，验证均由 lead 执行；合并冲突仅 i18n（union + 新值优先）与测试/类型钉点；未碰 `plugin/tch`。

## 101. 第九十八轮（2026-12-20，worktree 广度轮）：视口 P2、Layer States P1、Table Cell Format 对话框、MLEADER 文本编辑、PDF OCG、MTEXT 段落清除

- **视口 P2 P0（minor 67）**：导入修复：paper_viewport 不再因 off 丢视口，识别 `0x20000`/组 68（0 off/-1 on non-active/正值 active）；shade plot 非默认发诊断
  `import.viewport_shade_plot_unsupported`；导入 `header.max_active_viewports`（1..=256，默认 64，越界诊断）。`PaperViewport.off` 仅非默认写；
  `MAXACTVP` 作为 drawing header（setter/header patch/import，`variables.maxactvp` 仅非默认写），`FORMAT_MINOR=67`/`has_viewport_p2`/读档门禁。
  `MVIEW ON|OFF [index]` 真写/undo；`viewport_off` 属性可写；显示按布局顺序限制 active 视口并诊断 `representation.viewport_inactive_maxactvp`，
  **打印不应用上限**；`render_plot_svg/pdf` 改走 `build_paper_space_plot` 防绕过打印窄规则；`MAXACTVP` SETVAR/SYSVDLG/状态/元数据 41 项。
- **Layer States P1**：`LAYERSTATE RENAME <old> <new>`（原位/冲突/空/控制字符拒绝/大小写重命名/同名 unchanged/无 undo 报告）；Manager Rename 真实
  内联+读回；`LAYERSTATE SAVE/UPDATE ... DESCRIPTION ... MASK ...`；`cad_layer_states` 增 description/restoreMask/spaceRaw/layers；Manager 显示
  Description/Space(raw) 列 + 11 属性 mask 复选（未知高位保留，Restore 仍整份、逐属性门控未建模）；Edit 只读层表对话框；前端 LAYERSTATE 准入
  SAVE/UPDATE/RENAME/EXPORT/IMPORT 与大小写保留。
- **Table Cell Format 对话框 P1**：`cad_status.tableCell.format` 真实投影 dataType/unitType/formatString（默认也显式，旧 host 缺省兼容）；新
  `TableCellFormatDialog`（9 类型/单位/Format/Precision/List Separator/Decimal Separator/Zero Suppression/Conversion Factor/前后缀/Examples 预览；
  未支持明确禁用/说明）；OK/Apply 组装真实 `TABLEDIT FORMAT ... DATATYPE ... UNIT ... FMT ...`；contextual Data Format 开对话框；锁/只读/旧 host 禁用。
- **MLEADER 编辑 P1**：`MLEADEREDIT TEXT <text>` 真实文本替换（换行策略/空/超长/非 MText 内容拒绝/no-op/一事务 undo/全选原子/Viewer 拒绝）；
  `MLeader` 属性补只读 content；前端语法补 PATHTYPE/ARROWSIZE/BYSTYLE/TEXT；command-text 保留 TEXT 尾大小写；修正 MLEADERALIGN/EDIT/COLLECT
  过期拒绝文案；ADD/REMOVE leader 已有；landing/多顶点/块内容未做。
- **PDF Options 真写 P1**：`VectorPath.layer` + `build_vector_document_with_layers`（effective layer，含块 0 层继承）；PDF writer 在 layer 信息存在时写
  PDF 1.5 `/OCProperties` OCG/`/OC /L<n> BDC`；无 layer 保持 1.4 字节回退；`ExportConfig.pdf_include_layers`（`ui.export.pdfIncludeLayers`）+
  `CadSettingKey::PdfIncludeLayers`（50→51）；`export_ymodel` 仅 PDF 开设置时走 layer-aware；PdfOptionsDialog Include layer information 真实可编辑
  并经宿主设置读回确认，其余 8 项只读；SVG 忽略；不升 minor、不改 PC3/CTB/DWF。
- **MTEXT Paragraph Formatting P1**：新 `text-format-paragraph.ts` 解析官方 `\p...;`（对齐/缩进/段落间距/行距/制表位/前导 x 列表），未知保持
  opaque；`clearMtextParagraphFormatting`/`clearMtextAllFormatting`；Clear 三分下拉 Character/Paragraph/All；保留字符格式/文本/换行；选区/1024/Undo/
  无选区禁用；Ribbon 仍 pending；`text-format-edit.ts` 未增行。
- **调研 37**：XREF/External References 面板、DesignCenter、Tool Palettes、LayerWalk、Purge 缺口与 P0（Purge 候选清单、INSERT 比例/旋转、
  XREF 命令收敛到现有面板、LayerWalk restoreOnExit 默认 true）。
- **调研 38**：Options/Properties/Quick Properties/DimStyle/TextStyle/MLeader Style/Layer Filters 剩余 pending；P0 建议（DimStyle 官方对齐/派生开关、
  Options Color theme、TextStyle 顺序/条件化、Styles in Use 计数）。

### 第九十八轮验证（已运行）

| 命令 / 工具 | 结果 |
|---|---|
| `cargo check --workspace --all-targets --locked` | **EXIT 0**（回派修复 viewport StoreError、table status 借用） |
| `cargo test --workspace --locked --no-fail-fast -- --test-threads=1` | **EXIT 0**（回派修复 mleader undo 基线、layerstate 大小写断言） |
| `(cd apps/desktop-ui && npx tsc --noEmit && npm test)` | TSC 0；**3477 passed / 0 failed**（回派修复 PDF catalog 死键、wave9 hint 分组、LAYERSTATESAVE 大小写期望） |
| `cargo fmt --all -- --check` | 通过（lead 合并后格式化） |
| 静态门禁：i18n **8581** / file-size **6067** / naming / architecture / command-docs / tauri-capabilities / fixture-manifest / capture-full / baseline / diff --check | 全部通过；i18n `AutoCAD`/`2024` 命中 0 |

边界：见各 lane 报告；本轮无新截图；子智能体未运行构建/测试，验证均由 lead 执行；合并冲突仅 i18n（union + 新值优先）；清理 target/debug 后重建。

## 102. 第九十九轮（2026-12-20，worktree 广度轮）：Purge v2、INSERT 变换、XREF 面板、DimStyle、Options 主题、TextStyle、LayerWalk

- **Purge v2（Rust+TS）**：host read `purgeCandidates`（四类 layer/block/style/linetype 真实候选、purgeable、原因码，稳定排序，未实现 11 类不伪造）；
  `PURGE <KIND> <name>...` 逐名清理（保留整类语法；quote-aware；不存在/歧义/在用/默认不可删拒绝；block/style/linetype 一事务/一步 undo；layer 沿既有不可撤销路径）；
  新 `cad_purge_candidates` 只读行；Purge 对话框候选树逐项勾选/Check All/Clear All/Find Non-Purgeable 真实原因；11 类/嵌套/未命名 pending；PURGE case-preserving。
- **INSERT 变换（Rust+TS）**：`InsertBlock` 扩 `scale:[f64;3]` + `rotation_deg`（默认 1/0，不改 .ymodel minor）；矩阵 `T(insertion)·Rz·S·T(-base)`；
  拒绝零/负/非有限/过大/奇异；`-INSERT <name> <x> <y> [SCALE s] [ROTATE deg]` 真入口（裸 INSERT 不变；`-INSERT` 转发保留块名大小写）；
  反射未实现（按名拒绝）、块单位换算无元数据未做。
- **XREF/External References 收敛（Rust+TS）**：`XREF`/`EXTERNALREFERENCES` 打开现有 References 面板（同 `RESOURCES`/`CLASSICXREF` 数据源），`EXTERNALREFERENCESCLOSE` 关闭；
  移除 `externalreferences.palette_not_implemented` 矛盾诊断；References 面板显示 name/kind/status/path/resolvedPath/reason/depth（size 仅 host 给时显示）；
  Attach/Detach/Reload/Unload/Bind/Change Path 仍 disabled 并说明 xref 表 builder-only（无写 API，不伪造）。
- **DimStyle Modify 对齐（Rust+TS）**：字段标签去 `(DIMxxx)`；Text/Fit 去重（派生 radio/选项唯一）；`DIMPOST` Prefix/Suffix（`<>` round-trip；自定义不可解析只读报告）；
  `DIMZIN` 四零抑制复选（leading=4/trailing=8/0 feet-inch 低两位 0..3，保留未知高位）；`Apply to layout` ↔ 负 DIMLFAC、`Draw frame` ↔ 负 DIMGAP（宿主 DIMGAP 校验放宽 finite）；
  Text Style `...` 入口；负值渲染语义/英制格式未实现报告。
- **Options Color theme + 诚实提示（TS）**：Display Color theme（`theme` 设置读/写/回读确认后 applyConfirmedTheme，失败不乐观切换）；六页新增“官方组/字段未建模”
  可见提示（Plot and Publish 等；不误标真实字段）；System/3D/Profiles 整页 pending 原因；Files 保持混合页。
- **TextStyle Font 组（TS）**：顺序 Font Name → Use Big Font → Font Style；Use Big Font 开启显示 Big Font Name（`text_style.field.big_font_name`）；
  取消勾选清草稿 bigFont；字体 token 自由文本诚实说明（不伪造下拉）；Styles in use/Preview/Help pending。
- **LayerWalk P1（TS）**：`restoreOnExit` 默认 true；关闭前真实 `LAYUNISO` 恢复（失败保持打开+诊断，确认 overridden=0 才关闭）；Apply 前按需先恢复再 `LAYWALK`；
  点击即时显示偏差保留并说明（宿主无原子替换命令）；移除非官方 Inspect 对象计数/目录键；Select Objects/纸空间 VP 冻结 pending；Filter/Purge 保持。
- **调研 39**：mechanical/bim/concept 域广度盘点（三域已有真实功能；过时 pending 文案：bim kernel、mechanical constraint/assembly、massprop hint；
  建议 P0：mechanical Primitives 面板、三域 pending 真值清理、concept Tags 面板、BIM 明细表导出）。

### 第九十九轮验证（已运行）

| 命令 / 工具 | 结果 |
|---|---|
| `cargo check --workspace --all-targets --locked` | **EXIT 0**（回派修复 purge test `codes` 遮蔽） |
| `cargo test --workspace --locked --no-fail-fast -- --test-threads=1` | **EXIT 0** |
| `(cd apps/desktop-ui && npx tsc --noEmit && npm test)` | TSC 0；**3511 passed / 0 failed**（回派修复 DIMZIN 期望、LayerWalk 残留键、Options 文案/断言、Purge 切片、xref/insert i18n 恢复） |
| `cargo fmt --all -- --check` | 通过（lead 合并后格式化） |
| 静态门禁：i18n **8728** / file-size **6077** / naming / architecture / command-docs / tauri-capabilities / fixture-manifest / capture-full / baseline / diff --check | 全部通过；i18n `AutoCAD`/`2024` 命中 0 |

边界：见各 lane 报告；本轮无新截图；子智能体未运行构建/测试，验证均由 lead 执行；合并冲突主要为 i18n（union + 分支新值优先，事后恢复被旧分支覆盖的 xref/dash-insert 键）；`command_payload.rs` 通过精简注释回到 1000 行以内。

## 103. 第一百轮（2026-12-20，worktree 广度轮 + 补任务板 96/97）：域广度、PICKADD、Styles in Use、属性生成标志、任务板两项收口

- **Mechanical Primitives 面板（TS）**：Mechanical 域 Features 加 `mechanical.feature.primitives` 面板（BOX/CONE/CYLINDER/SPHERE/TORUS/WEDGE/PYRAMID 7 真实命令，
  catalog 标签/icon/hint 对齐，无 pending/mock）；fixture/契约/测试/双语。
- **三域 pending 真值清理（TS/i18n/docs）**：`mechanical.menu.slot` 改真实 SLOT 面板入口、concept `MATCHPHOTO` 改真实面板 action（fixture pending 4→3）；
  修正 `bim.pending.kernel`（列出真正未实现项，38 条 pending 保留）、`mechanical.pending.constraint/assembly`（求解器/装配已落地，仅 pierce/new_part 未做）、
  `draw.kind.massprop.hint`（精确 Body3d 质量属性已实现）；docs/application-domains、concept-sketchup、mechanical-command-target 同步。
- **Concept Tags 面板（TS）**：独立 `conceptTags` body 复用 layers store（cad_layers 读、setVisible→cad_set_layer_visible、读回确认）；显示真实层/标签、
  可见性/当前层；loading/waiting/empty/read_failed/无文档；与 Layers 面板独立、不改 BIM TagsBody；入口改开新面板；测试/双语。
- **BIMEXPORT（Rust+TS）**：`BIMEXPORT <path.csv>` 经 `CadSession::bim_query`（cad_bim_query 语义）分页读完所有 BIM 构件（不稳定/总数不符不截断）；
  固定列 Category/Name/Level/Type/Material/EntityIds；RFC4180/UTF-8 无 BOM；HostResources 原子写/无 FS `unsupported-runtime: bim-export`；
  空结果只写表头；不改图纸/不进 undo；Schedules 面板路径+Export 真实；BIM 域独占/大小写保留/快照/i18n；无 `-BIMEXPORT`；文档未改。
- **PICKADD（Rust+TS）**：官方值域 0..=3、默认 2、User-settings（session-only，按现有机制未落 preference；报告）；SETVAR/SYSVDLG/MODELLED_SYSTEM_VARIABLES 42；
  idle 点击按 PICKADD 选 SelectAdd(1/2)/SelectReplace(0/3)，Shift 在两种模式分别移除/加入；框选/全部/Command 预选不变；Properties 顶栏 PICKADD 真实可编辑
  （读回无本地镜像），Select Objects 仍 disabled 并说明；`cad-status-parse.ts` 精简回 996 行。
- **Styles in Use（Rust+TS）**：新 `style_usage.rs` 单次遍历统计 TEXT/MTEXT、DIMENSION（dim+text style）、MULTILEADER（mleader+text style）使用计数
  （模型/布局/块定义，不按 INSERT 展开；dangling 不归其它行）；`Cad*StyleStatus` 加 inUse/usageCount（含 MLeader），旧 host 缺省兼容；三对话框
  Styles in Use 过滤真实/旧 host pending/空结果提示；严格 parse 拆分。
- **Attribute Backwards/Upside Down（Rust+TS，minor 68）**：语义为整段生成标志（DXF group 71 bit2/bit4），字段放 `AttributeText`（非 AttributeFlags）；
  仅 true 写 `backwards`/`upside_down`，旧档 false；`FORMAT_MINOR=68` + `has_attribute_text_generation`/读档门禁；DXF/DWG 导入导出 text_generation_flags
  （未知位具名诊断）；ATTDEF/-ATTDEF/ATTREDEF/EATTEDIT 语法 `BACKWARDS`/`UPSIDE_DOWN`；ATTSYNC/BATTMAN APPLY 传播/重置；状态/UI Text Options 双复选框；
  ATTDEF 对话框按官方不加；BURST `upside_down` 具名诊断；渲染镜像未接线（报告）。
- **调研 40**：Materials/Visual Styles/Fields/DataExtraction/Sheet Set/Publish/Annotation Scale 缺口与 P0（Annotation scale CANNOSCALE/场景接线、
  Materials Browser/Editor、DATAEXTRACTION 最小版、多布局多页 PDF；Sheet Set/Fields/VisualStyles 需模型/minor）。
- **任务板补收口**：`task-96`（GRIPSIZE）审计确认 main 已完整实现，补 3 个测试（PICKBOX 不扩大夹点命中、扩大方框拖拽 1 事务/undo、默认策略未授权路径拒绝），
  已 complete；`task-97`（选择循环 P1）审计确认核心已实现，补真实 bug 修复（移出 aperture/改图/Esc/关闭后旧 selectionCycling step/stack 清理），
  严格 parse 拒绝 value≤0 带 candidates 等，文案与值2浮动对话框对齐，新增 host/TS 测试，已 complete。
- **插件镜像**：`plugins/ai-agent` 本地提交 `0121116` 镜像 `BIMEXPORT` ownership（superproject gitlink 同步；未 push）；`plugins/tch` 指针在并行期间更新到
  42baabe（merge plugin snapshot history into main），需按子模块推送契约处理。

### 第一百轮验证（已运行）

| 命令 / 工具 | 结果 |
|---|---|
| `cargo check --workspace --all-targets --locked` | **EXIT 0**（回派修复 styles-in-use MLeader 字段/测试遮蔽、attdef minor pin、grip_size fixture） |
| `cargo test --workspace --locked --no-fail-fast -- --test-threads=1` | **EXIT 0**（修 archive pin 68、viewport p2 minor 断言、grip_size 夹具后重跑） |
| `(cd apps/desktop-ui && npx tsc --noEmit && npm test)` | TSC 0；**3545 passed / 0 failed**（回派修复 BIMEXPORT ownership 镜像、MLEADER 扫描列表、pickadd 状态行数） |
| `cargo fmt --all -- --check` | 通过（lead 合并后格式化） |
| 静态门禁：i18n **8755** / file-size **6096** / naming / architecture / command-docs / tauri-capabilities / fixture-manifest / capture-full / baseline / diff --check | 全部通过；i18n `AutoCAD`/`2024` 命中 0 |

边界：见各 lane 报告；本轮无新截图；子智能体未运行构建/测试，验证均由 lead 执行；合并冲突仅 i18n（union + 新值优先）；task-96/97 已按用户要求在本轮分配、审计并 complete；`plugins/ai-agent` 新提交未 push。

## 104. 第一百零一轮（2026-12-20/21，worktree 广度轮）：Annotation Scale、Materials Browser、DATAEXTRACTION、EXPORTPDF、Purge 扩展、Layer Filters、TextStyle 字体清单

- **Annotation Scale（Rust+TS）**：`DrawingDatabase::set_active_annotation_scale`（只接受比例表已有比例，大小写回退；空/未知拒绝；同值 no-op；header-only 修订、
  no undo）；`CANNOSCALE` 命令与 `SETVAR CANNOSCALE`/SYSVDLG（MODELLED 43、前端元数据 43 含 `system_variables.desc.cannoscale`）；build_scene 仅在模型空间把
  `database.annotation_scale()` 送入 `RepresentationContext::with_annotation_scale`（paper None）；状态栏比例真实 `<select>` 读 host status 读回/失败不伪造；
  纸空间 per-layout/ANNOALLVISIBLE/ANNOAUTOSCALE 未做；`ids.rs`/`command_payload.rs` 精简回 ≤1000。
- **Materials Browser/Editor（Rust+TS）**：`MATERIAL <name> NEW r g b [transparency]`、`MATERIAL <name> COPY <new>`（重名/表满/非法名/透明度拒绝，一条事务/undo）；
  `MATBROWSEROPEN`/`MATEDITOROPEN` 变本地对话框入口（裸 IPC 返回只读材质报告，不再称无模型）；共享 Browser（All/Applied/Selected/Unused、搜索、Create/
  Duplicate/Edit/Apply/Delete、PC 真值）与 Editor（Appearance/Information，真实 name/color/transparency/texture，PBR/UV/缩略图 pending）；`Selected` 面选择
  修正为精确面涂刷优先、仅回退整实体涂刷；concept Materials tray 可打开；无文档/空库/失败状态。
- **DATAEXTRACTION 最小版（Rust+TS）**：`DATAEXTRACTION <path.csv>` 导出顶层 INSERT 宽表（固定 EntityId/Block/Layer + 动态 tag 列，重复 tag `#2`、缺值空、
  未注册块/层留空、RFC4180/UTF-8 无 BOM、空仅表头）；HostResources 原子写/无 FS `unsupported-runtime: data-extraction`；不改图/不进 undo；最小对话框
  路径+Export；DXE/BLK/向导/非块对象/图内表格 pending；`-DATAEXTRACTION` 保持拒绝；RefusalId 计数同步 305/303。
- **EXPORTPDF 多布局多页 PDF（Rust+TS）**：`render_pdf_pages` 多页 writer（页树/每页 MediaBox/资源/OCG；单页字节回归）；`EXPORTPDF <path.pdf>` 导出所有
  非空纸空间 layout（模型行/空布局排除并报告；每布局纸张/比例/旋转；HostResources 原子；无 FS `unsupported-runtime: exportpdf`；不改图/不进 undo；
  成功状态页数/字节/布局/跳过）；裸 EXPORTPDF 保持只读报告但指向路径；chrome 最小 ExportPdfDialog；PUBLISH 仍具名拒绝；同步无进度/取消为风险。
- **Purge 更多类别（Rust+TS）**：新增 DIMSTYLE / MLEADERSTYLE / MATERIAL 三类真实候选/逐名与整类 PURGE（默认 Standard、在用、session 当前拒绝；
  MATERIAL 无实体/面无涂刷才可清；表类一步 undo，MATERIAL 独立一步，裸 PURGE 两步并测试）；对话框三类从 pending→真实，其余仍 pending；fixture/测试/i18n。
- **Layer Filters 预定义（Rust+TS）**：`CadLayer` 投影 `xrefDependent`（xref_dependent）与 `viewportOverridden`（PaperViewport.layer_overrides 真实 true）；
  Xref 与 Viewport Overrides 预定义过滤器真实、All non-Xref 改为真正过滤；Xref Overrides/Unreconciled New Layers 保持 disabled+pending 并说明（无模型）；
  旧 host 缺字段兼容；测试/双语。
- **TextStyle 字体清单（Rust+TS）**：`cad_status.fonts` 复用真实字体加载报告 `faces`（严格 parse/旧 host 兼容）；Font Name 与 SHX Big Font Name 在有已加载
  face 时变真实下拉（当前存储值不在清单保留选项、`(none)` 项），清单不可用/空回退自由文本；Font Style 无真实清单保持自由文本；选择走既有 `STYLE SET`/
  依赖校验/读回；只含已加载字体（非完整目录）已报告。
- **调研 41**：MLeader Style 26 pending 拆分（22 需新字段+minor 69 原子落地、2 无 minor、1 缺 DXF 证据）；TableStyle 已有字段可无 minor 接入；
  DimStyle 49 pending 独立 minor；建议 P0（verticalLandingGap/textStyleButton/Create New/Delete 保护/TableStyle/删除保护）与 P1 minor69 清单。

### 第一百零一轮验证（已运行）

| 命令 / 工具 | 结果 |
|---|---|
| `cargo check --workspace --all-targets --locked` | **EXIT 0**（回派修复 annot ScaleId、data-extraction 借用、layer-filters LayerId、materials/测试） |
| `cargo test --workspace --locked --no-fail-fast -- --test-threads=1` | **EXIT 0**（最终重跑；修 exportpdf/data-extraction fixture 缺 layer、snap_grid golden） |
| `(cd apps/desktop-ui && npx tsc --noEmit && npm test)` | TSC 0；**3579 passed / 0 failed**（回派修复 materials Selected/view3d、annot 43 变量、purge MLEADER 扫描列表） |
| `cargo fmt --all -- --check` | 通过（lead 合并后格式化） |
| 静态门禁：i18n **8892** / file-size **6120** / naming / architecture / command-docs / tauri-capabilities / fixture-manifest / capture-full / baseline / diff --check | 全部通过；i18n `AutoCAD`/`2024` 命中 0 |

边界：见各 lane 报告；本轮无新截图；子智能体未运行构建/测试，验证均由 lead 执行；合并冲突较多（materials 的 refusal/catalog/测试计数、exportpdf 的命令表/测试数组、annot 的变量元数据），均按两 lane 真实语义合并并复核；`command_id/ids.rs`/`command_payload.rs` 通过精简注释回到 ≤1000。

## 105. 第一百零二轮（2026-12-21，worktree 广度轮）：MLeader P0、TableStyle 已有模型、Layer State Restore mask、HATCH 参数化重建、Plot 180/270、Purge GROUP/TextStyle

- **MLeader Style P0（Rust+TS，未升 minor）**：`verticalLandingGap` 绑定现有 `landingGap`（与水平行共用一个存储字段并说明）；`textStyleButton` 成为真实
  action 打开 TextStyleDialog（沿用共享 surface 互斥，草稿不保留）；Create New 移除官方没有的 `Use for` pending；Manager Delete 增加保护
  （Standard→standard_undeletable、current→current_undeletable、真实 inUse 才 in_use_undeletable；旧 host 缺 usage 不猜）；宿主 `MLEADERSTYLE DELETE` 增加
  current 保护并保持 Standard 优先。22 字段 minor 69 未做（按回退规则保留 P0；缺 NOTES-41 可访问清单/导出路径从实体快照生成，需专项设计）。
- **TableStyle 已有模型（Rust+TS，无 minor）**：`cad_status.tableStyle` 行集补真实 `textColor`/`fillColor`/`borders`（visible/doubleSpacing/color/lineweightHundredths；
  ACI↔RGB 校验，旧 host 兼容严格 parse）；`TABLESTYLE` plan 支持 COLOR/FILL/BORDERCOLOR/LINEWEIGHT/BORDER edge SINGLE|DOUBLE|OFF，真彩色/四边不一致/非规范
  线宽未改动原样保留，改名不可表达时本地拒绝不静默丢；General/Text/Borders 真编辑，6 个边框按钮真实切换选中行集，outside/inside/format/type/textAngle/linetype/
  tableDirection/cellStyles 仍 pending；Rust `BORDER ALL/ON/OFF` 不再跨边复制/清双线间距；测试/双语。
- **Layer State Restore mask（Rust+TS，无 minor）**：官方 11 位 `LayerStateMask`（0x001 On/Off … 0x400 Transparency，ALL=0x7FF）；RESTORE 按 mask 逐属性合并
  （未勾选保留当前值；xref_dependent 无位保持；CurrentVP 保留位但快照未捕获→报告不生效）；缺层跳过并诊断（不再整份拒绝）；active 缺失不变；合并后 active
  被隐藏则不变更并报告；新增 `LAYERSTATE RESTORE "<name>" MASK <mask>` 显式 mask 并写回（未知高位保留）；TS 复选框位映射修正为官方位、发送 RESTORE 并
  用实时 `cad_layers` 读回核对，旧 host 无 restoreMask 回退普通 RESTORE 或报告不支持；undo 单步。
- **HATCH 参数化/约束边界重建（Rust）**：`apply_parametric_update` 与 `set_active_configuration` 在预检后把 geometry_writes 交同一 `hatch_rebind::append_hatch_updates`
  （不复制规则），并入同一 ChangeSet/scope/事务；闭合保持关联，开放/失败失联保形+诊断，locked/frozen 跳过，非关联不变，预检零写入，undo/redo 一步；
  约束命令本经 combined 路径已有 hook，本轮补测试；新增 732 行测试。
- **Plot 旋转 180°/270°/倒置（Rust+TS）**：确认 acadrust 只有单 PlotRotation（group 73），upside-down 落为 180° 偏移（Portrait 0↔180、Landscape 90↔270）；
  修正 `mm_per_inch` 旋转仿射（真 CCW + y 翻转，旧 0° 纵向镜像/90·180·270 镜像修复）；PlotDialog 复选框真实可编辑并由 rotation 推导；PAGESETUP 写 180/270；
  SVG/PDF/PNG/CLI 与多页 PDF 回归、codec 标签、拒绝非法角度；不改 minor；视觉 golden 若依赖旧镜像需更新（已报告）。
- **Purge GROUP/TextStyle（Rust+TS）**：新增 GROUP 真实类别（仅空组可清，有成员拒绝 group.in_use，独立表一步 undo，裸 PURGE 现表批+material+group 最多 3 步）；
  TEXTSTYLE 当前样式保护（style.current_undeletable；Standard 优先），候选/逐名/整类一致；LAYERSTATE/MLSTYLE 无可靠删除/引用语义保持 pending；
  对话框 GROUP 从 pending→真实（Modeled 7→8），i18n 2 键。
- **调研 42**：XREF 可写模型（Detach 无需新 minor、REFEDIT 缺 xref 守卫 P0）、Fields（acadrust 有 fields/sheet_set 引擎）、Tool Palettes/DesignCenter/Sheet Set/Publish
  缺口与 N1/N2/N3 最小切片；文档漂移清单。
- **调研 43**：VPLAYER 仅 6 项覆盖（无 On/Off/Plot）、VPLAYEROVERRIDES/MODE、导入 DXF 331 现状、PLOT/EXPORTPDF 全局 off/frozen 层未过滤的既有缺口、Shade/CTB-STB/PC3
  模型与 minor 69/70 取号冲突；P0（VPLAYEROVERRIDES/MODE + 真实门控、RESET/REMOVEOVERRIDES+导入 frozen_layers、修出图层过滤）、P1（新 minor）。

### 第一百零二轮验证（已运行）

| 命令 / 工具 | 结果 |
|---|---|
| `cargo check --workspace --all-targets --locked` | **EXIT 0** |
| `cargo test --workspace --locked --no-fail-fast -- --test-threads=1` | **EXIT 0**（回派修复 layerstate 诊断/占位符、mleader current/Standard 优先级、purge current 测试、plot/tablestyle 测试） |
| `(cd apps/desktop-ui && npx tsc --noEmit && npm test)` | TSC 0；**3585 passed / 0 failed**（回派修复 plot 旋转测试、tablestyle 真彩色期望） |
| `cargo fmt --all -- --check` | 通过（lead 合并后格式化） |
| 静态门禁：i18n **8912** / file-size **6122** / naming / architecture / command-docs / tauri-capabilities / fixture-manifest / capture-full / baseline / diff --check | 全部通过；i18n `AutoCAD`/`2024` 命中 0 |

边界：见各 lane 报告；本轮无新截图；子智能体未运行构建/测试，验证均由 lead 执行；无新格式 minor（保持 68）；`MLeader Style` 22 字段 minor 69 未落地（P0 仅）；plot 旋转修复改变旧镜像出图方向。

## 106. 第一百零三轮（2026-12-21，worktree 广度轮）：VPLAYER 变量/Reset/导入、出图层过滤、XREF Detach、PUBLISH PDF

- **VPLAYEROVERRIDES / VPLAYEROVERRIDESMODE（Rust+TS，无 minor）**：`VPLAYEROVERRIDES` 只读 0/1（当前 paper layout 当前视口是否有 override；VPMAX 优先否则 CVPORT marker；
  模型/无文档/越界返回 0；SETVAR/SYSVDLG 具名只读拒绝）；`VPLAYEROVERRIDESMODE` 0/1 偏好（preference.json 根级 `vplayerOverridesMode`，初值 1，host validated root-preference
  路径，失败回滚；MODELLED 45 变量）。display 与 PLOT/EXPORTPDF/CLI 真实门控：mode 0 忽略视口 freeze override（不删除存储），mode 1 生效；切换布局/视口读回真实；
  系统变量元数据/TS 严格 parse/旧 host 兼容；未新增专门状态栏入口（走系统变量行）。
- **VPLAYER RESET/REMOVEOVERRIDES + 导入（Rust，无 minor）**：`VPLAYER RESET <layer,...> [index]`、`REMOVEOVERRIDES [ALL|[index]]`（默认当前视口、ALL 当前布局全部视口、
  单索引；一次 layout patch/一步 undo；保留 FREEZE/THAW；display lock 下允许）；DXF/DWG 导入 `Viewport.frozen_layers`（DXF 331）→ `layer_overrides` 真实 VP Freeze；
  悬空 handle 不写并 `import.viewport_frozen_layer_unresolved`；`Viewport.style_sheet` 非空→`import.viewport_style_sheet_unsupported` 降 Partial；xrecord 颜色/线型/线宽/
  透明度覆盖分别稳定诊断并降 Partial；DWG hidden override layer record 诊断；多 reason 逐个诊断；不覆盖已导入 331 freeze。
- **出图全局 off/frozen 图层过滤修复（Rust）**：新增共享 `cad-representation::visibility`（layer_is_visible/entity_effectively_visible/块成员有效层含 layer 0 继承/
  layer 0 跟随 INSERT 层）；display 与 picking 复用同一 helper（规则不变）；出图 PLOT/EXPORTPDF/render_plot_svg/pdf/CLI PNG·SVG·PDF 统一按有效可见性过滤；
  视口 freeze/plottable/off/hide_plot/MAXACTVP 现有行为不变；顺带修复 SVG writer 重复元素标签（`<polyline <polyline`）真实 bug；不升 minor。
- **XREF 运行时 Detach + REFEDIT 守卫（Rust，无 minor）**：`REFEDIT` 对 xref 块具名拒绝 `refedit.xref_block_unsupported`（在克隆/建 session 前）；
  `XrefPatch`/`plan_xref_detach`/combined apply（xref_changes 批，单 revision/ChangeSet/scope，行形状不变；undo 回放允许恢复既有 xref 层名含 `|`，普通新建仍拒绝；
  dangling provenance/unknown delete 在写入前拒绝零写入；空表保留为空表）；`-XREF DETACH <name...>`（逐名/去重/一步 undo/级联删除实例·owned 块·仅该 xref 层；共享/被视口
  使用层保留、锁定/嵌套/未知/歧义拒绝零写；重开持久）；XREF 裸报告保持；Attach/Reload/Unload/Bind/Change Path 仍拒绝；同步 cad-history step（xref_patches 独占）。
- **References/Classic XREF 面板 Detach（TS）**：Detach 对可拆离行启用（有文档/非 busy/depth 0/attached|overlay/可引号名）→确认对话框（说明级联/共享层保留/显示命令）→
  `-XREF DETACH "<name>"` 经命令漏斗→成功后按宿主 references 刷新（目标行消失才成功）、失败保留行显示宿主原话；Attach/Reload/Unload/Bind/Change Path 仍 disabled；
  `-XREF` TS 语法（`DETACH|D <quoted/token name...>`，大小写保留，非法拒绝）；双语/测试。
- **PUBLISH PDF 子集（Rust+TS，无 minor）**：`PUBLISH PDF <path.pdf> [layout...]`（quote-aware；`.pdf`；布局精确优先/唯一大小写回退；未知/歧义/空/重复/模型/空布局/选项 token 拒绝；
  无布局参数=全部非空；复用 export_pdf_layouts → 多页 PDF/原子写/无 FS `unsupported-runtime: publish`/写失败/不改图/不进 undo；成功状态页数/字节/顺序/跳过空布局；
  DSD/BP3/DWF/DWFx/多文档/后台/日志/绘图仪/裸 PUBLISH/-PUBLISH/AUTOPUBLISH 保持准确拒绝）；chrome Publish Sheets 对话框（真实 layouts 列表/过滤 model/勾选顺序/上下移/全选/清空/
  路径/发布/失败显示宿主原话）；ARGUMENT_COMMANDS/快照同步；PUBLISH 大小写保留。
- **调研 44**：XREF Attach/Reload/Unload/Change Path/Bind 计划（最小写路径无需新 minor，阻塞在合并入口；`XrefPatch` 已完成 Detach）；Fields 静态化需模型+新 minor（acadrust
  fields 引擎可用）；REFPATHTYPE/XREFLAYER/VISRETAINMODE 等；建议 X1/X2/X3/X4。
- **调研 45**：Quick Properties 调板偏好 P0（无 minor）、DimStyle DELETE current 保护 P0（现缺）、TableStyle Direction/行 Format 需新 minor；DimStyle 49 pending 明细（40 可映射
  acadrust、8 缺字段/证据、scaleToLayout 派生不可假实现）；Options 剩余页/TableStyle 余项清单。

### 第一百零三轮验证（已运行）

| 命令 / 工具 | 结果 |
|---|---|
| `cargo check --workspace --all-targets --locked` | **EXIT 0**（回派修复 plot 测试 move、xref 导入、CLI 合并等） |
| `cargo test --workspace --locked --no-fail-fast -- --test-threads=1` | **EXIT 0**（最终重跑；回派修复 xref 4、plot 2、connector 1、host/ui-core 3、publish 3） |
| `(cd apps/desktop-ui && npx tsc --noEmit && npm test)` | TSC 0；**3603 passed / 0 failed**（回派修复 xref-ui TS 比较/文案快照、publish 测试） |
| `cargo fmt --all -- --check` | 通过（lead 合并后格式化） |
| 静态门禁：i18n **8948** / file-size **6146** / naming / architecture / command-docs / tauri-capabilities / fixture-manifest / capture-full / baseline / diff --check | 全部通过；i18n `AutoCAD`/`2024` 命中 0 |

边界：见各 lane 报告；本轮无新截图；子智能体未运行构建/测试，验证均由 lead 执行；无新格式 minor（保持 68）；plot SVG writer 真实 bug 修复改变 SVG 元素输出（旧重复标签）；
XREF Attach/Reload/Unload/Bind/Change Path 仍拒绝/disabled。

## 107. 第一百零四轮（2026-12-21，worktree 广度轮）：Quick Properties 偏好、DimStyle current、TableStyle minor 69、XREF Unload、Options ZOOMWHEEL、Plot Style 只读检视

- **Quick Properties 调板偏好（Rust+TS，无 minor）**：`QPMODE`/`QPLOCATION` 持久化到 preference.json 根（`qpMode` 初值 -1、`qpLocation` 0；host 启动/文档替换播种、
  SETVAR/SYSVDLG 单/多赋值写回、失败回滚、清除回落默认）；新增 `ui.quickProperties`（quadrant 默认 top-right、distancePx 0–400 默认 50、autoCollapse 默认 false、
  minRows 1–30 默认 3）4 个 `CadSettingKey`（ALL 56 与 ZOOMWHEEL 合并后）、ViewerConfig 校验、`cad_status.uiConfig.quickProperties` additive 投影/严格 parse/旧 host；
  调板真实四象限定位+clamp、折叠/悬停展开、QPMODE=2 不再按“所有对象”自动显示（需 CUI 对象列表 pending）；Drafting Settings 四控件+QPMODE/QPLOCATION 真编辑；
  CUI/Customize/PICKFIRST 仍 pending。
- **DimStyle DELETE current 保护 + 元数据（Rust+TS，无 minor）**：Standard→current→in_use 顺序，`dimstyle.current_undeletable` 拒绝零写（revision/undo/current 不变），
  整类/逐名/`-DIMSTYLE DELETE` 一致；Manager Delete/确认按原因禁用+提示；Purge DIMSTYLE 候选/逐名同序；元数据 `DIMALUNIT`→`DIMALTU`、`DIMALTPRE/POST`→单模板 `DIMAPOST`
  （pending 49→48）。
- **TableStyle Direction + 行级 Format（Rust+TS，minor 69 唯一占用）**：`TableDirection{Down(default),Up}` 与 `TableRowStyle.format`（data/title/header 行集格式，
  title/header 默认继承 data）；稀疏写（Up/非默认 format 才写）、严格解码、`FORMAT_MINOR=69` + `has_table_style_fields` + document_minor/store-zip gate（旧档 68 可开、
  低档带新键拒读）；Direction 真实消费（显示 row0 顶/底含合并跨行、拾取行映射、行/列操作、预览）；格式优先级 content>cell style>entity row>base style>TABLESTYLE row>默认；
  TABLESTYLE 70 与行 90/91/1 DXF 读写；`TABLESTYLE DIRECTION`/`[ROW k] FORMAT` 命令；General Direction/行 Format 真实内联字段，Text Angle/边框 Linetype/Annotative/
  图纸级样式表仍 pending；默认 Down 改变旧显示/拾取断言（已同步）。
- **XREF Unload（Rust，无 minor）**：`-XREF UNLOAD <name...>`（U 缩写、引号、多名字、去重）只把 xref 行状态改 unloaded、保留行/owned 块/依赖层/成员/INSERT；
  实例显示经 `entity_hidden` 对非 loaded xref 的 INSERT 隐藏（不改实体/不伪造加载）；未知/歧义/已卸载/嵌套/锁定/在用例拒绝零写；一步事务/undo/redo/重开持久；
  清理选择/隐藏陈旧引用；报告不再称 unload 未实现；**Change Path 未做**（缺 NeedsReload 状态/合并入口，仍拒绝）；Attach/Reload/Bind 仍拒绝；UI Unload 按钮仍 disabled（待后续 UI lane 同步）。
- **Options 3D Modeling ZOOMWHEEL（Rust+TS，无 minor）**：官方 ZOOMWHEEL 为 Registry 初值 0；preference.json 根 `zoomWheel` bool + session 镜像；SETVAR/SYSVDLG（单/多/RESTORE）
  真写/回滚；滚轮缩放方向真实翻转（默认与既有一致，1 反转；不影响 pinch/按钮）；MODELLED 46 变量、前端元数据/严格 parse；3D Modeling 页变混合页：ZOOMWHEEL 真控件 +
  其余 omitted 诚实说明；System/Profiles 仍 pending。
- **Plot Style Table 只读检视（Rust+TS，无 minor）**：acadrust `plot_style` 真实解析 CTB/STB（metadata + 255 CTB entries / STB named entries：aci/color/lineweight/screening/
  colorPolicy/grayscale/pen/fill/end/join；dithering 无字段未伪造）；host read `plotStyleTable`（native 读文件；缺失/不可读/格式/无 FS 稳定拒绝；响应固定 readOnly/applied:false）；
  不改图不进 undo；`STYLESMANAGER` chrome-local 只读对话框（General/TableView、路径输入、真实 entries、明确仅检视不应用、失败宿主原话、无假保存/应用按钮），
  PlotDialog 命名表行可打开检视（不启用应用）；命令准入/快照同步。
- **调研 46**：QP CUI 自定义（需新 host 偏好对象/无 minor）、Tool Palettes View Options 持久化（无 minor）、DesignCenter Folders/History 只读最小片（需新 host 目录能力，
  无 minor）；palette/group/tool、ATC/XTP/XPG、DesignCenter 内容索引/多文档另案。
- **调研 47**：MLeaderStyle 22 字段（minor 70 首选，acadrust 全支持；extendLeader pending；默认 top/bottom 冲突需 golden）、DimStyle Batch A1（minor 71，12 控件）、
  A2（minor 72，25 控件）；TableStyle 剩余仅 Direction/行 Format 有可靠 DXF；相邻缺口 dim_line_linetype/leader_arrow_block DXF 不往返。

### 第一百零四轮验证（已运行）

| 命令 / 工具 | 结果 |
|---|---|
| `cargo check --workspace --all-targets --locked` | **EXIT 0**（回派修复 tablestyle 语法/导入、qp 合并、xref 等） |
| `cargo test --workspace --locked --no-fail-fast -- --test-threads=1` | **EXIT 0**（最终重跑；回派修复 table_cell/domain row format/archive/attribute minor、classicxref 文案） |
| `(cd apps/desktop-ui && npx tsc --noEmit && npm test)` | TSC 0；**3622 passed / 0 failed**（回派修复 commands/options/system-vars/qp-position 测试） |
| `cargo fmt --all -- --check` | 通过（lead 合并后格式化） |
| 静态门禁：i18n **8985** / file-size **6164** / naming / architecture / command-docs / tauri-capabilities / fixture-manifest / capture-full / baseline / diff --check | 全部通过；i18n `AutoCAD`/`2024` 命中 0 |

边界：见各 lane 报告；本轮无新截图；子智能体未运行构建/测试，验证均由 lead 执行；**FORMAT_MINOR 由 68 升到 69（TableStyle Direction/行 Format）**；XREF Change Path、UI Unload、
plot style 应用/编辑、QP CUI/PICKFIRST 仍 pending/拒绝。

## 108. 第一百零五轮（2026-12-21，worktree 广度轮）：MLeader Style minor 70、QP 本地自定义、Tool Palettes 偏好、DesignCenter 只读、XREF Unload UI

- **MLeader Style 22 扩展字段（Rust+TS，FORMAT_MINOR 69→70）**：`MLeaderStyle` 增 22 列（leader color/linetype/lineweight、arrowhead block、break size、max leader points、
  first/second segment angle、enable_landing、annotative、scale_factor、default_text、text_color、always_left、frame_text、right/top/bottom attachment、block name/connection/
  color/scale）；默认/`resolved()`；稀疏 codec 仅非默认写、旧档缺键默认、低档带新键拒读；`FORMAT_MINOR=70` + `has_mleader_style_extended` + document_minor/store-zip gate
  （69 可开）；status 全字段 + TS 严格 parse（拆 `cad-status-parse-mleader-style.ts`）/旧 host 兼容；`MLEADERSTYLE MODIFY` 22 变量/DXF 码别名、严格拒绝、NEW 复制扩展列；
  Modify 三页控件真实（仅 scaleToLayout/extendLeader pending；按 contentType/annotative 条件禁用）；Create New 去假 Annotative；DXF/DWG 导入映射 + 未解析句柄/未建模源字段诊断，
  导出全表 pass（含未引用样式，ByBlock 默认修正）；真彩+ACI 同时存在时 acadrust 只能写一种→输出 `export.mleader_style_color_index_dropped` 诊断（不静默丢）。
  `top/bottom attachment` 默认采用 acadrust `0/4`（官方视觉 9/10 冲突未用样图钉死，报告）。
- **Quick Properties 本地自定义 + QPMODE=2（Rust+TS，无 minor）**：host 根偏好 `quickPropertiesCustomization`（24 key、5 General、28 真实类型；默认全启用/全属性；
  严格 validate/parse、非法 leaf 整份拒绝回退默认+诊断；ROOT keys 13、CadSettingKey 合并后 58）；`cad_status.uiConfig.quickPropertiesCustomization` 投影；QPMODE=2 仅当
  选中类型受支持且启用且有效 key 非空自动显示（混合/不支持/旧 host 不显示；PICKFIRST 未建模说明）；调板按每类型 key/General 过滤，无配置保持默认 24-key/8 行；
  Customize 按钮打开本构建配置对话框（类型/属性/General/Reset Overrides/Restore Default 两步确认/保存读回/失败保留宿主原话）；Block Reference Custom/Attributes、
  Rollover Tooltips 同步、CUI/CUIx 仍 pending/拒绝；Drafting Settings QPMODE=2 真实写。
- **Tool Palettes View Options 持久化（Rust+TS，无 minor）**：host 根 preference `toolPalettesView`（`{style,size,applyTo}` 严格键集/闭集，未知/缺字段/非法整份拒绝→默认）；
  `CadSettingKey::ToolPalettesView`（ALL 合并后 58）、`HostSettings`/`CadSettings` additive、启动/文档替换播种、失败回滚 `settings.not_persisted`、清除回落默认；
  View Options 打开读 host、OK 成功才关闭、失败保留草稿显示宿主原话、取消/ESC 不写；旧 host 只走 session 不写；TPSTATE/系统变量/palette/group/tool、ATC/XTP/XPG、CUSTOMIZE 仍 pending/拒绝。
- **DesignCenter Folders/History 只读（Rust+TS，无 minor）**：`cad-platform::directory` 有界只读目录（4096 上限、不递归/不读内容/不跟随 symlink、目录优先排序、稳定错误）；
  `HostReadRequest::DesignCenterFolder`（native 读；no-seam `unsupported-runtime: designCenterFolder`；路径校验/URL·UNC 拒绝/缺失/非目录/权限/截断）；
  `ADCENTER`/`ADCCLOSE`/`ADCNAVIGATE <path>` 变 chrome-local 浮窗（Folders/History 本次会话最多 20、路径输入/上级/刷新/下钻、错误宿主原话）；Insert/Redefine/Search/Favorites/
  Open Drawings 等 disabled+pending；`ADCSTATE` 不伪造；wire 行 `cad_designcenter_folder` + registered_commands fixture；旧 host 拒绝。
- **References/Classic XREF Unload UI（TS，无 minor）**：Unload 对 loaded 直接引用启用（非 busy/可引号名）→确认对话框（保留行/块/层、隐藏实例、可 undo、显示命令）→
  `-XREF UNLOAD "<name>"`→成功按宿主行状态刷新为 unloaded（行不消失；消失不算成功）、失败保留行显示宿主原话；Attach/Reload/Bind/Change Path 仍 disabled；`-XREF` 语法
  扩展 `UNLOAD|U`（保留 DETACH/D）；清除 UI 旧 unload 拒绝/旧 key；`classicxref.unload_unsupported` 不再引用。
- **调研 48**：XREF Attach/Reload/Change Path/Bind 计划（现有 8 键/9 状态足够，无需 minor；阻塞是运行时 splice 合并入口+宿主读取/路径/后台任务）；Fields 最小模型
  （建议 minor 71/72）；受限 Bind 子集；NeedsReload/XREFLAYER 等按需 minor 72。
- **调研 49**：Sheet Set DST 只读检视首选（acadrust sheet_set；仿 STYLESMANAGER；无 minor）；DSD 只读解析→`PUBLISH DSD` 当前图子集；PC3 只读 P2（无官方格式/无 acadrust 支持）；
  PUBLISH DWF/DWFx/多文档/后台/日志 P2；文档漂移清单。
- **调研 50**：三域下一波（P0 无 minor）：`INTERFERENCECHECK` 精确 B-Rep 干涉体积（内核 seam 已备，注意后台/精度/不建临时实体）、BIM `OPENING` 矩形洞口、
  mechanical Symbols 面板补齐 SURFACEFINISH/HOLECALLOUT、concept Components Replace Selected；另 7 条文档/注释真值滞后（baseline 108→115、target 208→215 等）。

### 第一百零五轮验证（已运行）

| 命令 / 工具 | 结果 |
|---|---|
| `cargo check --workspace --all-targets --locked` | **EXIT 0**（回派修复 mleader connector 类型/导入、toolpalettes HostSettings 序列化、designcenter host_read 穷尽、mleader 颜色/线型测试） |
| `cargo test --workspace --locked --no-fail-fast -- --test-threads=1` | **EXIT 0**（最终重跑；并验证拆分后的 classic_status_mleader） |
| `(cd apps/desktop-ui && npx tsc --noEmit && npm test)` | TSC 0；**3648 passed / 0 failed**（回派修复 designcenter/toolpalettes/xref/ mleader 测试） |
| `cargo fmt --all -- --check` | 通过（lead 合并后格式化） |
| 静态门禁：i18n **9125** / file-size **6189** / naming / architecture / command-docs / tauri-capabilities / fixture-manifest / capture-full / baseline / diff --check | 全部通过；i18n `AutoCAD`/`2024` 命中 0 |

边界：见各 lane 报告；本轮无新截图；子智能体未运行构建/测试，验证均由 lead 执行；**FORMAT_MINOR 由 69 升到 70（MLeader Style 扩展字段）**；heights/attachment 默认与官方视觉冲突未用样图钉死；
DesignCenter 仅目录浏览（无内容索引/写图）；QP CUIx/PICKFIRST/Rollover 仍 pending；Tool Palettes 仅 View Options 持久化。

## 109. 第一百零六轮（2026-12-21，worktree 5 并发）：Sheet Set 只读、DSD/PUBLISH DSD、精确干涉体积、BIM OPENING、域 P0 批量

- **Sheet Set DST 只读检视（Rust+TS，无 minor）**：connector `sheet_set` 用 acadrust `SheetSetDatabase` 解析用户指定 `.dst`：名称/描述/版本、项目名/编号/阶段/里程碑、
  自定义属性（flags）、PublishOptions 原始行、view categories、递归 subset/sheet 树（PromptForDwt/DefDwtLayout/编号/标题/修订/分类/自定义属性/SheetViews）、
  layout/命名视图引用（仅存储字段，不打开引用图纸）；host read kind `sheetSet`（native 读文件；无 FS/缺失/不可读/格式/损坏稳定 `sheetset.*`，readOnly:true）；
  新增 wire 行 `cad_sheet_set`；`SHEETSET` 裸命令开 chrome-local 只读对话框（路径输入/树/属性/仅检视不打开不发布/失败宿主原话/无假写按钮）；其余 SHEETSET 族保持拒绝。
  真实 2024 DST 兼容 NOT VERIFIED（测试用 acadrust 合成 DST）。
- **DSD 只读解析 + PUBLISH DSD 当前图纸子集（Rust+TS，无 minor）**：`cad-app::dsd` INI 风格解析（保留未知段/键、PWD 只 hasPwd、大小/行数/段数上限、
  稳定 `publish.dsd.*` 拒绝、路径归一化）；host read kind `dsd`/`cad_dsd`；`PUBLISH DSD <path.dsd> PDF <path.pdf>` 仅当所有条目 DWG 精确匹配当前打开的本地 `.dwg`
  source、Layout 存在/非空/非 Model、Setup 空、无 3D DWF 选项时按 DSD 页序复用 `export_pdf_layouts_selected` 原子写 PDF（否则稳定拒绝不猜）；
  `PUBLISH PDF` 既有行为不变；DSD/BP3/DWF/多文档/后台/日志仍拒绝；PublishDialog 增 Load Sheet List 只读预览（真实解析/未知项/hasPwd/失败宿主原话/无假 BP3·DWF）。
- **INTERFERENCECHECK 精确 B-Rep 干涉体积（Rust，无 minor）**：AABB 分离仍直接 `interference.none` 不调内核；AABB 相交且两体为精确闭合 Body3d 时
  `SolidOperation::Boolean{Intersect}` + `MassProperties`（density 1）报体积/表面积/形心 + 请求精度估计（非证明界，不创建临时实体）；空交/零体积→`interference.none`；
  mesh/非精确/非闭合/无 modeler/内核 Unsupported/Failed/质量属性拒绝→`interference.candidate`+具名原因；内核忙→`interference.kernel_busy`+candidate；
  只读/不改图/不留 undo；按铁律 10 采用与 MASSPROP 相同受限同步 carve-out（无批处理进度/内核内取消，已写清）；新增诊断码 `interference.volume`/`interference.kernel_busy`。
- **BIM OPENING 矩形宿主洞口（Rust+TS，无 minor）**：`OpeningKind::Opening` 无叶板；复用墙宿主的矩形 cutter/Subtract 真实开洞，插入闭合 AcDbPolyline 边界标记
  （近中面，宽×高）BIM category `opening` + `Opening Data`（Width/Height/Sill/Offset/HostId）+ `Identity Data` + 从宿主复制的 `Level` pset；同事务/undo/ChangeSet/重开持久；
  typed 语法 `OPENING <offset> <width> <height> <sill>`，裸命令默认居中 1×1 sill 0.9；非墙宿主/负尺寸/越界/非矩形 payload/无 modeler/布尔忙稳定 `opening.*` 拒绝零写；
  `BIM_COMMANDS`/ribbon `bim.opening` 真实入口；fixture pendingTools 63→62；`bim.pending.kernel` 文案移除 opening（保留非矩形/独立/锚定洞口 pending）；
  ai-agent ownership mirror 同步 OPENING/REPLACECOMPONENT（子模块新提交）。
- **域 P0 小切片批量（Rust+TS/docs，无 minor）**：drawing Symbols 面板补 `SURFACEFINISH`/`HOLECALLOUT`（真实 builders/字段/按钮/命令/失败/字节上限；paper-only；
  `SHELL_ACTIONS.drawingSymbols` + mechanical Annotate 入口；`drawing.symbols.hint` 修正不再称 no leader；仍静态纸面/无关联/无符号库/无孔图）；concept Components
  Replace Selected 复用 `REPLACECOMPONENT`（CONCEPT_COMMANDS 双属 concept+mechanical；每块定义行按钮，无选择/不可用禁用，失败宿主原话；不是 BREPLACE 全图/External File）；
  `CASE_PRESERVING_ARGUMENTS` 加 REPLACECOMPONENT 保留块名大小写；7 条真值/docs 清理（mechanical baseline 108→115、target 208→215、concept-sketchup Tags、
  application-domains round34 补记、ribbon 头注释、bim.pending.kernel schedules、concept shortcuts 注释）。
- **未做本轮研究**：5 并发上限用于实现；调研 48/49/50 已在上轮完成。

### 第一百零六轮验证（已运行）

| 命令 / 工具 | 结果 |
|---|---|
| `cargo check --workspace --all-targets --locked` | **EXIT 0**（回派修复 bim test app 遮蔽/CommandPayload Debug） |
| `cargo test --workspace --locked --no-fail-fast -- --test-threads=1` | **EXIT 0**（最终重跑；回派修复 opening 测试 history 访问） |
| `(cd apps/desktop-ui && npx tsc --noEmit && npm test)` | TSC 0；**3682 passed / 0 failed**（回派修复 plugin mirror、REPLACECOMPONENT 大小写、dsd_note 误扫） |
| `cargo fmt --all -- --check` | 通过（lead 合并后格式化） |
| 静态门禁：i18n **9215** / file-size **6206** / naming / architecture / command-docs / tauri-capabilities / fixture-manifest / capture-full / baseline / diff --check | 全部通过；i18n `AutoCAD`/`2024` 命中 0 |

边界：见各 lane 报告；本轮无新截图；子智能体未运行构建/测试，验证均由 lead 执行；无新 minor（保持 70）；真实 2024 DST/DSD 样本未验证（合成/acadrust 解析）；
`plugins/ai-agent` 子模块新提交 `9b6ae9a` 需先推送再推主仓（已按契约执行）。

## 110. 第一百零七轮（2026-12-21，worktree 5 并发）：XREF Reload/Change Path、DimStyle A1 minor 71、BIMTABLE、XREF Reload UI、Fields 导入诊断

- **XREF 运行时 Reload / Change Path（Rust，无 minor）**：connector 抽出共享命名规则（`prefix|Layer`/`prefix$0$Name`）与运行时合并入口 `plan_xref_merge`/`load_runtime_xref`
  （复用现有 importer/XrefOptions；词法路径策略、canonical containment、64MiB 文件/128MiB 树/20 万实体预算、cycle/depth 检查、缺失/拒绝路径/不可读/不支持等稳定 `xref.<op>_*`）；
  cad-db `XrefReplacePlan`（删除旧成员/namespaced blocks/未共享 xref 层/嵌套 xref 行；顶层 placement INSERT 保留并对目标 block 原地替换；嵌套/共享/锁定/缺块零写拒绝）；
  `-XREF RELOAD <name...>`（逐名/去重/任一失败整体零写/一次 combined batch 单 revision/ChangeSet/scope/XrefPatch/一步 undo+redo/重开持久；成功 loaded、resolved_path 更新）；`-XREF PATH <name> <newpath>`
  （先解析新源成功再原子更新 raw_path/resolved_path/内容/状态，失败保留原值）；报告/CLI 诊断更新（`xref.reloaded`/`xref.reload_summary`/`xref.path_changed`/`xref.path_summary`）；
  有界同步 carve-out（无后台 worker/进度/取消，已报告待后续）；`-XREF ATTACH`/Bind 仍拒绝；动态块定义被参照图拒绝、styles/dimstyles/linetypes 不合并（`xref.merge_tables_not_merged`）、source-hidden 丢失诊断已报告。
- **DimStyle Batch A1（Rust+TS，**FORMAT_MINOR 70→71**，12 字段原子）**：新增 12 列 stored-only：`fixed_length_ext`、`fixed_length_ext_length`、`radius_jog_angle`、`text_fill`、`text_fill_color`、
  `text_direction`、`suppress_outside_arrows`、`text_move`、`place_text_manually`、`angular_unit_format`、`angular_decimals`、`angular_zero_suppression`；
  `resolved()`/`DimensionStyleValues` 不消费（显式 stored-only 测试）；稀疏 codec/`FORMAT_MINOR=71`/`has_dim_style_a1`/gate（旧档 70 可开、低档带新键拒读）；
  DXF/DWG 导入导出 12 字段（DIMJOGANG 弧度↔角度、越界默认+诊断、DIMTFILL=0 丢色诊断、DWG-only 真彩诊断；实体引用 DIMSTYLE 从表行携带 stored-only 值）；
  `DIMSTYLE MODIFY` 12 变量名/字段名/DXF 组码别名严格写入；`CadDimStyleStatus` 12 字段 + TS 严格 parse（拆 `cad-status-parse-dim-style.ts`，主文件 930 行）/旧 host；
  Modify 栏 12 控件真实（DIMTFILL 非 Custom 时禁用颜色、DIMSOXD/DIMTMOVE/DIMUPT/角度单位/精度/消零等）；其余 36 pending 保留。
- **BIM 静态纸面明细表 `BIMTABLE <x> <y>`（Rust+TS，无 minor）**：`cad_query::bim::BimIndex` 全量读取（同 `cad_bim_query`，不按页截断）；活动图纸纸空间写
  `CATEGORY/NAME/LEVEL/TYPE/MATERIAL` 五列静态 LINE+TEXT 表（缺值空、表头+行、`draw_order=930` 独立带、重跑只替换自己旧表、一步事务/undo、空结果拒绝、>24 行 `drawing.tables.cap` 拒绝）；
  只读查询不改 BIM 行/定义；BIM-only 命令；Schedules 面板 X/Y 输入+「写纸面表格」真实按钮（禁用条件/失败宿主原话）；静态快照无自动更新/无表对象/无视图联动已说明。
- **References/Classic XREF Reload UI（TS，无 minor）**：Reload 对直接引用行启用（有文档/非 busy/depth 0/可引号名；状态不设门槛，按宿主拒绝）；确认框（重读源文件、错误整体回滚、可 undo、显示命令）；
  成功判定要求本次命令 accepted + 新 status 快照 + 目标行仍存在且 `loaded`（避免 loaded→loaded 旧行误判）；失败保留行显示宿主原话；Attach/Bind/Change Path 仍 disabled（Change Path 未接入面板）；
  `-XREF` TS 语法扩展 `RELOAD|R`（保留 DETACH/D、UNLOAD/U）；清理旧 reload 拒绝 key；Host 报告同步移除 reload/change_path 未实现（`classicxref.reload_command`/`change_path_command`）。
- **Fields 导入静态化显式诊断（Rust，无 minor）**：connector `fields_static` 建立 `document.fields`/`ObjectType::Field` 宿主索引；TEXT/MTEXT/ATTRIB/ATTDEF/TABLE 单元格实际字段检测，
  保留缓存显示文本（TABLE 从字段树缓存子值按 `_text` 模板恢复，不求值）；聚合输出 `import.field_static`（含宿主/字段/单元格计数与样本句柄），未知 evaluator `import.field_unknown`、
  畸形 wiring `import.field_malformed`，报告/对象 `Partial`；无字段不诊断；FIELD/UPDATEFIELD/COUNTFIELD 拒绝保留稳定 `.unsupported:` 码并说明静态边界；无字段模型/无 minor。
- **插件镜像**：`plugins/ai-agent` 本地提交 `35e0312` 镜像 `BIMTABLE` ownership（需先推送再推主仓）。

### 第一百零七轮验证（已运行）

| 命令 / 工具 | 结果 |
|---|---|
| `cargo check --workspace --all-targets --locked` | **EXIT 0**（回派修复 xref naming 类型导入） |
| `cargo test --workspace --locked --no-fail-fast -- --test-threads=1` | **EXIT 0**（最终重跑；回派修复 xref reload plan placement 引用/cycle 夹具、fields ATTRIB fixture） |
| `(cd apps/desktop-ui && npx tsc --noEmit && npm test)` | TSC 0；**3701 passed / 0 failed**（回派修复 dimstyle A1 渲染分支、fields 稳定码、xref change_path 文案、plugin mirror） |
| `cargo fmt --all -- --check` | 通过（lead 合并后格式化） |
| 静态门禁：i18n **9283** / file-size **6227** / naming / architecture / command-docs / tauri-capabilities / fixture-manifest / capture-full / baseline / diff --check | 全部通过；i18n `AutoCAD`/`2024` 命中 0 |

边界：见各 lane 报告；本轮无新截图；子智能体未运行构建/测试，验证均由 lead 执行；**FORMAT_MINOR 70→71（DimStyle A1）**；XREF ATTACH/Bind/后台进度仍 pending；DimStyle A1 为 stored-only（不改变尺寸渲染）；
真实 2024 字段/DXF 样本未验证（合成 fixture）。

## 111. 第一百零八轮（2026-12-21，worktree 5 并发）：Fields minor 72、XREF Change Path UI、DesignCenter 内容索引、BIM 楼板/屋顶洞口、pending 盘点

- **Fields 最小模型（Rust+TS，**FORMAT_MINOR 71→72**）**：`cad_domain::field`（`FieldRow`/`FieldSpan`）；`tables/fields.json` 行形状 entity/template/mtext/fields[{start,end,evaluator,code,
  format,evaluation_option,display}]；严格 JSON（未知键/类型/marker 顺序/span-display 一致/64 字段上限拒读）；`DrawingDatabase.fields` + builder；保存时按当前文本 reconcile（陈旧行不写）、
  读档校验 entity 存在且为 TEXT/MTEXT、缓存能重构文本；`TableKind::Fields`（TABLE_ENTRIES 46）、`has_fields`、`FORMAT_MINOR=72`、gate（旧 71 可开、低档带表拒读）。
  DXF/DWG 导入 TEXT/MTEXT 单 `_text` 容器字段 → 建表行（保留缓存/span/evaluator/code/format/evaluation；`import.field_modeled` + Partial；未知 evaluator 保留原串 + 诊断；ATTRIB/TABLE 仍 static-only）；
  导出用 acadrust `set_text_field` 写回 FIELD/FIELDLIST/xdictionary（无法往返逐条诊断 dropped）；`UPDATEFIELD` 新 app：选中 TEXT/MTEXT 字段主机，一条事务/一个 undo；支持 AcVar Date（宿主时钟 Julian）+ Document 摘要
  （Title/Author/Subject/Keywords/Comments/CustomDP）acadrust 求值；不支持 evaluator 保留缓存 + `updatefield.unsupported`；陈旧 `updatefield.stale`；无选择/无字段稳定拒绝；Viewer 拒绝；
  `FIELD` 仍拒绝（新建/Field 对话框/自动 FIELDEVAL/FIELDDISPLAY/灰底显示/嵌套公式/ATTRIB·TABLE 字段未建模）；测试（domain/codec/store/connector/field_eval/app wave13）；未补独立 app 日期/摘要测试（已报告）。
- **References/Classic XREF Change Path UI（TS，无 minor）**：Change Path 对直接引用行启用（有文档/非 busy/depth 0/可 quote 名）；弹窗显示当前 raw/resolved + 新路径输入（空/控制字符/引号本地拒绝）；
  确认发 `-XREF PATH "<name>" "<newpath>"`（大小写/空格保留）；成功要求 accepted + 新 host status + 行仍在/loaded/raw path 等于新路径；失败保留原值显示宿主原话；Attach/Bind 仍 disabled；
  `-XREF` TS 语法扩展 PATH/P（恰好两 token、quote-aware、保留 DETACH/D、UNLOAD/U、RELOAD/R）；清理旧 change_path 拒绝 key/矛盾；两面板测试/双语。
- **DesignCenter 只读内容索引（Rust+TS，无 minor）**：connector `design_center` 用现有 AcadrustImporter 把选定 DXF/DWG 解析为临时 ImportedDrawing（不读 xref、不改当前图/不建库/不入 undo），
  投影真实 blocks（name/memberCount）、layers（name/visible/off/frozen/locked/plottable/color/linetype）、linetypes（pattern/cycle/complex）、text styles、dim styles；每类 200 行截断；
  host read additive kind `designCenterContent`（native `read_named_drawing_file` 16 MiB 上限；无 FS/缺失/不可读/格式/过大稳定 `designcenter.*`）；新增 wire 行 `cad_designcenter_content` + fixture；
  DesignCenter 面板选文件/路径 → “Inspect content” 只读表格/数量/截断/loading/empty/error 宿主原话；Insert/Redefine/Search/Favorites/Open Drawings 仍 pending；解析为同步受限（16 MiB/200 行，未加后台，已报告）。
- **BIM OPENING 楼板/屋顶宿主（Rust+TS，无 minor）**：`OPENING FLOOR|ROOF <x> <y> <width> <depth>` 与墙语法保留；读取选中 floor/roof 的 Thickness/Area + 精确 B-Rep 范围，垂直棱柱 cutter（全板厚+0.05 边距）
  ExtrudeProfile + BooleanOp::Subtract；插入顶面水平闭合 AcDbPolyline 边界标记 + BIM `opening` category + `Opening Data`（Width/Depth/CenterX/CenterY/HostId）+ Identity + 宿主 Level；
  同事务/undo/ChangeSet/重开持久；裸 OPENING 在 slab 上居中默认 1×1；非宿主/非 floor-roof/非矩形楼板/厚度不符/负零非有限/越界/无 modeler/布尔忙/锁定零写；非矩形楼板、独立/锚定、坡屋顶仍 pending；
  `bim.pending.kernel`/hint 文案更新；命令/语法/测试/双语。
- **调研 52（仓库外）**：全局 pending/disabled 盘点（data-pending 319 次/50 文件，TSX disabled 1010；i18n pending 键 561）；按对话框/面板计数（DimStyle 36、MLeaderStyle 2、TableStyle 12+、Options 3 页 66 字段、
  Drafting Settings、Layer 家族、Plot 17 等）；发现真值漂移（孤儿 NewPageSetupDialog、XREF attach 旧文案、VP freeze 文案、ATTDEF 旧 pending、bim.pending.* 孤儿）；下轮建议：DimStyle A2（minor 73）、
  XREF ATTACH、View Manager 实测读回、Change Path UI（本轮已做）、ATTDEF 多行（minor 73+）、Fields F1（本轮已做 72）、Plot/PageSetup 扩展、Named Views 投影等。

### 第一百零八轮验证（已运行）

| 命令 / 工具 | 结果 |
|---|---|
| `cargo check --workspace --all-targets --locked` | **EXIT 0**（回派修复 fields Option/导入/导出、bim slab 借用/测试模型） |
| `cargo test --workspace --locked --no-fail-fast -- --test-threads=1` | **EXIT 0**（最终重跑；回派修复 fields wave13 文案/UPDATEFIELD 测试、designcenter LTYPE/只读断言） |
| `(cd apps/desktop-ui && npx tsc --noEmit && npm test)` | TSC 0；**3713 passed / 0 failed** |
| `cargo fmt --all -- --check` | 通过（lead 合并后格式化） |
| 静态门禁：i18n **9341** / file-size **6245** / naming / architecture / command-docs / tauri-capabilities / fixture-manifest / capture-full / baseline / diff --check | 全部通过；i18n `AutoCAD`/`2024` 命中 0 |

边界：见各 lane 报告；本轮无新截图；子智能体未运行构建/测试，验证均由 lead 执行；**FORMAT_MINOR 71→72（Fields 表）**；FIELD 新建/字段对话框/自动更新/ATTRIB·TABLE 字段/FIELDEVAL/FIELDDISPLAY 仍 pending；
XREF Attach/Bind 仍 disabled/拒绝；DesignCenter 内容解析同步受限（16 MiB/200 行）；BIM 楼板/屋顶仅平面矩形宿主。用户已指示下一轮派 subagent 更新上游 acadrust 依赖并评估此前缺失特性能否解决。

## 112. 第一百零九轮（2026-12-21，worktree 5 并发）：acadrust 升级评估、XREF ATTACH、View Manager 读回、Layer VP 行、DimStyle A2 minor 73

- **acadrust 依赖升级评估（按用户要求；未改依赖）**：crates.io/GitHub Releases/tags 最新均为 **0.6.9**（tag `468b9d8e`）；上游 main HEAD `c5af96ad` 相对 0.6.9 领先 1567 提交/806 文件/+173k 行且版本号仍写 0.6.9。
  静态确认破坏点：`ObjectType` 14 变体载荷改 Box（本仓 66 处）、`AssociativeData` 11 变体装箱（9 处）、AttributeDefinition/Entity 新增 `single_line_value`、Tolerance/DimStyle::new 默认值/ShxFont API 变更；
  因本轮禁编译，无法验证 `--locked`，且 git 源会引入 GitHub fetch 依赖，**决定保持 registry 0.6.9、未改 Cargo.toml/Cargo.lock**。能力审计写入 `docs/acadrust-upgrade-round43.md`：
  0.6.9 已有 Fields 引擎/set_text_field、SheetSet DST 编解码（无锁/密码）、CTB/STB 解析、PSTYLEMODE、DimStyle A2、MLeader 22 字段、TableStyle annotative、nested_copy::Bind 等；
  main 才有 ATTDEF 多行 `single_line_value`+预 R2018 合并/写回、`add_xref_layer/linetype`、`DimStyle::with_overrides`、`current_plotstyle_handle`、下存注释性对象重建、部分 DXF/DWG 修复；PC3/DWF、AFLAGS bit32、TableStyle Text Angle/边框 Linetype、extendLeader 仍需自研。
  推荐若未来升级：单列“升级+编译适配”轮，之后可做 ATTDEF 多行（下一空闲 minor）、XREF 依赖层/线型辅助、CPSNID/维度覆盖保真。
- **`-XREF ATTACH`（Rust，无 minor）**：`-XREF ATTACH <name> <path> [ATTACH|OVERLAY] [SCALE s] [ROTATE deg] [INSERT x y]`（quote-aware、关键字大小写不敏感、A 缩写；默认 ATTACH/1/0/0,0；
  SCALE 单值统一并诊断 `xref.attach_scale_uniform`；基点原点默认诊断；缺失/损坏/refused-path/cycle/depth/预算/名字·块碰撞/锁定层/Viewer 稳定拒绝零写）；复用 `load_runtime_xref`+`plan_xref_merge`（抽 `plan_merge_core`，新增 `plan_xref_attach`）；
  新增 xref 行（loaded/depth0/raw·resolved path/overlay/block）+ namespaced block/层/成员 + placement INSERT（T(insertion)·Rz·R(scale) 进 Insert.transform，落 active layer）+ XrefPatch(None→Some)；
  单 revision/ChangeSet/scope、一步 undo/redo、重开持久；Attach 后 Reload/Change Path/Unload/Reload/Detach+undo 交互测试；行形状未变；`-XREF` 报告 Attach 真实（Bind 仍 NOT IMPLEMENTED）；i18n note 更新为 Change Path 已可用、面板 Attach/Bind 未接通；多轴 scale/单位换算未做（已报告）。
- **View Manager 读回（Rust+TS，无 minor）**：`CadViewStatus` 移入 `view_status.rs`，additive 投影 camera（eye/target/up/projection/orthoScale/perspectiveFovRadians，按投影二选一）、workPlane（origin/u/v）、
  viewRange（复用 CadViewRange）；缺项省略；TS `cad-status-parse-views.ts` 严格校验（三点有限/up 非零/投影互斥/范围/裁剪）；View Manager 50 行布局不变，camera/target/FOV 等显示真实读回值，
  新增只读 Stored camera and view data 分组；pending 区分 not_stored/not_projected/not_applicable（透视 39/50、正交 40/50、旧 host 47/50 pending）；Apply/Update Layers/Edit Boundaries 仍 pending；未投影 hidden/2D camera。
- **Layer Properties Manager 逐视口行（TS，无 minor）**：行菜单 VP Freeze Layer → `VPLAYER FREEZE <layer> [cvport-1]`；VP Thaw in All Viewports → 活动布局每个视口逐条 `VPLAYER THAW <layer> [i]`；
  Remove Viewport Overrides For → 确认框，当前视口 `VPLAYER REMOVEOVERRIDES [index]` / 活动布局全部 `VPLAYER REMOVEOVERRIDES ALL`（明确清除范围内所有图层覆盖，不限于右键图层、不改全局表）；
  写后重读 `cad_layers` 确认 viewportOverridden 达到期望且 visible/frozen/off 不变，未确认且无宿主错误报 `vp.unconfirmed`，失败显示宿主原话；无文档/模型空间/无视口/名称不可 token 禁用并给原因；
  文案更新（freeze 覆盖已有 vs 其他 VP 属性列未建模）、清 stale key（attdef text settings、bim.pending.project_browser/schedules、filter pending isolate/viewport_overrides）、NewPageSetupDialog 修正为“未挂载旧对话框；命名页面设置已由 PAGESETUP/Page Setup Manager 交付”。
  边界：VPLAYER 语法按空白切词不解引号，含空白/会当索引的名称禁用；VP Thaw All 非原子（每视口一事务）；viewportOverridden 是全图任一视口冻结布尔，跨布局仍冻结时如实 unconfirmed。
- **DimStyle Batch A2（Rust+TS，**FORMAT_MINOR 72→73**，16 字段原子）**：Alternate Units + Tolerances 16 列 stored-only：display_alternate_units、alt_unit_format、alt_decimals、alt_multiplier、alt_round、alt_post、
  alt_zero_suppression、tolerance_generate、tolerance_limits、tolerance_decimals、tolerance_upper/lower、tolerance_vertical、tolerance_zero_suppression、alt_tolerance_decimals、alt_tolerance_zero_suppression；
  metric 默认固定（DIMALTD/DIMALTTD=3、DIMALTF=0.0394、DIMTDEC=2、DIMTOLJ=1、DIMTZIN=8，与 acadrust 差异记录）；resolved()/DimensionStyleValues 不消费；稀疏 codec、`FORMAT_MINOR=73`、`has_dim_style_a2`、gate（旧 72 可开、低档拒读）；
  DXF/DWG 16 组码映射（越界诊断回落、DIMTOL+DIMLIM 同置诊断、未建模 DIMTMZF/DIMTMZS/DIMALTMZF/DIMALTMZS 诊断；实体引用 DIMSTYLE 携带 A2 值）；语法 16 变量/字段名/DXF 码别名严格；
  status 16 字段 + TS 严格 parse/旧 host；Modify Alt/Tol 行 pending→真实（Alt 关时禁用、Tol 按 Method 禁用），剩余 12 pending；Tolerance Method 由 DIMTOL/DIMLIM/DIMGAP 符号与 DIMTP==DIMTM 派生（Symmetrical 与 Deviation 等值有损）；i18n 57 键。
- **调研/文档**：`docs/acadrust-upgrade-round43.md`（250 行）；无新调研 lane（能力审计含在升级 lane）。

### 第一百零九轮验证（已运行）

| 命令 / 工具 | 结果 |
|---|---|
| `cargo check --workspace --all-targets --locked` | **EXIT 0** |
| `cargo test --workspace --locked --no-fail-fast -- --test-threads=1` | **EXIT 0**（最终重跑；回派修复 dimstyle DIMBOGUS/DIMALT bool 拒绝测试） |
| `(cd apps/desktop-ui && npx tsc --noEmit && npm test)` | TSC 0；**3745 passed / 0 failed**（回派修复 dimstyle 字段计数、layer-vp stale keys、xref Change Path 文案） |
| `cargo fmt --all -- --check` | 通过（lead 合并后格式化） |
| 静态门禁：i18n **9425** / file-size **6261** / naming / architecture / command-docs / tauri-capabilities / fixture-manifest / capture-full / baseline / diff --check | 全部通过；i18n `AutoCAD`/`2024` 命中 0 |

边界：见各 lane 报告；本轮无新截图；子智能体未运行构建/测试，验证均由 lead 执行；**FORMAT_MINOR 72→73（DimStyle A2）**；acadrust 仍为 0.6.9 registry（上游 main 未发布大改未升级，需单独“升级+编译适配”轮）；
XREF ATTACH UI 未接（仅 host/文法）；XREF Bind 仍 pending；View Manager 未投影 hidden/2D camera；VP Thaw All 非原子。

## 113. 第一百一十轮（2026-12-21，worktree 5 并发）：XREF Attach UI、ATTDEF 多行 minor 74、XREF BIND、View Manager 动作、UI pixel parity 审计

- **XREF Attach UI（TS，无 minor）**：References/Classic Attach 按钮启用（无文档/忙碌禁用+原因）；最小对话框：Reference Name（路径 stem 预填可改）、Path、Reference Type（Attachment/Overlay）、
  Uniform Scale、Rotation、Insertion X/Y；本地校验；预览命令；确认发 `-XREF ATTACH "<name>" "<path>" ...`（默认省略，名称/路径 quote，大小写/空格保留）；成功要求 accepted + 新 status + 新行（name/loaded/原不存在），
  成功后关闭重置，失败保留输入显示宿主原话；Bind 仍 disabled（面板无写 API，`-XREF BIND <name>` 命令可用）；`-XREF` TS 语法扩展 `ATTACH|A`（quote-aware、选项顺序灵活、重复/未知/缺值/非有限拒绝）；
  删除旧 attach refusal key；文案中性化（去 “not modeled in this build” 等开发口吻；scale_hint 改 “Uniform scale: applies to X, Y and Z.”）；测试/双语。
  边界：单值 scale（多轴未建模）、无 Preview/Browse/Path type/Block Unit/插入点 Z（按 NOTES-ROUND53 留待 parity）。
- **ATTDEF/ATTRIB 多行属性（Rust+TS，**FORMAT_MINOR 73→74**）**：`AttributeFlags.multiple_lines: bool`（多行内容复用 default_value/value，布局复用 AttributeText：wrap_width→嵌入 MTEXT 宽度/字高/样式/行距）；
  flags codec 仅 true 写 `multiple_lines: true`、旧档缺键 false、严格 reader；`has_attdef_multiline`/`FORMAT_MINOR_ATTRIBUTE_MULTILINE=74`/document_minor 最高档/gate（旧 73 可开、低档带新键拒读）；
  DXF/DWG 导入映射 `mtext_flag`/`is_multiline`/`embedded_mtext`（ATTDEF 与 INSERT ATTRIB；嵌入 MTEXT 字高/宽度/样式/行距→AttributeText，其余字段 `attribute.multiline_layout_unmodelled`/行距退化诊断）；
  导出写回 `mtext_flag`/`is_multiline`/`line_count`/`embedded_mtext`（R2018 直写；R2010/R2013 由 acadrust `ACAD_MLATT` down-save）；单行属性路径不变；
  `ATTDEF`/`-ATTDEF`/`ATTREDEF` 支持 `MULTILINE ON|OFF` 与裸 `MULTI`；`BATTMAN MODES` 接受 MULTILINE/MULTIPLE/MULTI；ATTSYNC/BATTMAN APPLY/ATTREDEF 传播；BURST 多行诊断 `burst.multiline_unmodelled`；
  `cad_status.blockAttributes` flags 投影 `multipleLines`（TS 严格 parse/旧 host）；AttributeDefinitionDialog Multiple lines 真实复选框（发 MULTILINE ON）+ EditAttributeDialog/EATTEDIT 多行 textarea（换行↔`\P` 转换）；移除过时 pending 文案；测试/双语。
- **XREF `-XREF BIND` 受限子集（Rust，无 minor）**：`-XREF BIND <name...>`（BIND/B 语法）；仅 loaded 顶层直接引用；namespaced `<prefix>$0$X` 块→`X`、`<prefix>|L` 层→`L` 并清 xref_dependent；
  冲突 `_<n>` 后缀（非 AutoCAD `$0$` 冲突命名）；保持 block/layer id（引用自动跟随，未重写实体行）；移除 xref 行；样式/dimstyle/mleader style/linetype 不重命名且要求已解析；
  拒绝码 name_empty/unknown/ambiguous/not_loaded/nested/block_missing/dynamic_block/in_use/opaque/unresolved_style/linetype/block/locked/invalid_name 零写；同一 combined apply 单 revision/ChangeSet + record_drawing_with_xrefs 一步 undo/重做/重开持久；
  `-XREF INSERT` 明示未实现；`classicxref.bind_command` 报告保留 `-XREF INSERT is NOT IMPLEMENTED`；前端 Bind 仍 disabled（下一轮接）；i18n 中性化（`references.refusal.bind` 面板无 write API + `-XREF BIND` 命令可用）；测试（成功/冲突/多引用一次 undo/各类拒绝/与 Detach+Unload 交互/重开）。
- **View Manager 真实动作（TS，无 minor）**：`Set Current` → `VIEW RESTORE "<name>"`（成功要求新鲜 status、刷新列表/选择保持/提示当前视图、失败宿主原话）；`Delete` → 内联确认后 `VIEW DELETE "<name>"`；`Save current view`/New… OK → `VIEW SAVE "<name>`；
  名称 quote/大小写保留（`VIEW`/`VIEWGO`/`NEWVIEW` 加入 case-preserving tail；Rust `parse_view_argument` 支持双引号名称）；`Apply` 不映射 VIEW RESTORE（对照官方审计修正：无属性编辑时保持 disabled+中性原因）；Update Layers/Edit Boundaries/Help 仍 pending；
  双向文案中性化（去“未建模/通过 VIEW SAVE/宿主没有 model”等）；测试/双语。
- **调研 53（像素/控件 parity 审计，仓库外）**：全局 pending 机制本身是最大差异（dev-note 长文/虚线卡片/禁用参考占位；命中 drafting_settings 30、plot_dialog 19、options.pending 13 等）；
  Options System/Profiles 控件形状抄反（System pointing device 应下拉、Accept input from 应单选、Balloon Notifications 应按钮；Profiles 列布局）；Drafting Settings Snap/Grid 重复错位/多 Apply/Grid snap 时 Polar distance 应灰；
  View Manager 多出搜索/长 hint/Current 值/行 badge/Stored camera 组/底部保存表单/ok_note，尺寸 760×460 vs 587×388；XREF Attach 缺 Preview/Browse/三轴 Scale/Uniform/插入点 Z/Path type/Block Unit/Found in/Saved path；ATTDEF 版式差异；
  TextStyle/TableStyle/MLeaderStyle 宽度偏差（700 vs 616、780 vs 521、820 vs 463）；Layer Settings/Purge/Tool Palettes/Plot 小项；下轮 P0：Options System/Profiles 形状、Drafting Snap/Grid 版式、View Manager shell 精简、ATTDEF 版式、Text/Table/MLeader 管理器宽度。

### 第一百一十轮验证（已运行）

| 命令 / 工具 | 结果 |
|---|---|
| `cargo check --workspace --all-targets --locked` | **EXIT 0** |
| `cargo test --workspace --locked --no-fail-fast -- --test-threads=1` | **EXIT 0**（最终重跑；回派修复 xref 报告短语、attdef false 重编码测试） |
| `(cd apps/desktop-ui && npx tsc --noEmit && npm test)` | TSC 0；**3754 passed / 0 failed**（回派修复 xref 文案/测试、Apply 语义与开发口吻） |
| `cargo fmt --all -- --check` | 通过（lead 合并后格式化） |
| 静态门禁：i18n **9460** / file-size **6272** / naming / architecture / command-docs / tauri-capabilities / fixture-manifest / capture-full / baseline / diff --check | 全部通过；i18n `AutoCAD`/`2024` 命中 0 |

边界：见各 lane 报告；本轮无新截图；子智能体未运行构建/测试，验证均由 lead 执行；**FORMAT_MINOR 73→74（ATTDEF 多行）**；XREF Attach UI 为最小表单（无 Preview/多轴 scale/Path type/Block Unit）；XREF BIND 仅 loaded 直接引用、冲突 `_n`、`-XREF INSERT` 未实现、面板未接；
View Manager Apply 仍 disabled；ATTDEF 多行 R2010 依赖 acadrust ACAD_MLATT 往返；UI parity 多项（Options/Drafting/View Manager shell/ATTDEF 版式/管理器宽度）列入下轮。

## 114. 第一百一十一轮（2026-12-21，worktree 5 并发）：UI 像素/控件 parity 五赛道（Options、Drafting、View Manager、ATTDEF、样式管理器）

- **Options System/Profiles/Files 版式（TS，无 minor）**：新增 `OptionsPendingView.tsx`；System 改为官方两列 group box（左 Hardware Acceleration/Current Pointing Device/Layout Regen Options，右 General Options/Help/InfoCenter/Security/dbConnect Options）；
  `Current System Pointing Device` 改下拉、`Accept input from:` 改单选组、`Balloon Notifications` 改按钮（按官方截图）；Profiles 去掉页内 Current profile，改 Available profiles + 右侧竖排 7 个禁用动作（不伪造 profile）；
  Files 保留 28 组顺序、按钮右侧竖排 6 个（去重复 Browse）、保留真实 fonts 行；移除 PendingReference 徽标/“Official reference default”/虚线参考卡片/长开发说明；其它 7 页 omitted 提示中性化；头部 profile 显示 Unavailable/当前不可用（不伪造 `<<Unnamed Profile>>`）；
  i18n 清 21 旧键/中性化；测试更新（System 两列/控件 kind/Profiles/Files 无开发口吻）。
- **Drafting Settings Snap/Grid 版式（TS，无 minor）**：官方两列（顶行 Snap On 左/Grid On 右；左 Snap spacing/Polar spacing/Snap type；右 Grid style/Grid spacing/Grid behavior）；删除重复 Snap spacing X/Y/Equal 与错写 “Snap style” 组；
  移除页面 Apply（OK 唯一提交 SETVAR SNAPUNIT/POLARDIST）；Polar distance 在已知 SNAPTYPE=0 时真实禁用（`polarDistanceLockedByGridSnap`），写入门禁保持原逻辑；
  Snap X 真实可编辑、Y 只读镜像同值、Equal 禁用并短中性说明（SNAPUNIT X/Y 独立值未建模，不伪造）；未建模 Grid 项 disabled+短 “Currently unavailable”；去掉顶部 hint/boundary；
  宽度 620→500；i18n 增 3 键/删 8 旧键；测试更新。
- **View Manager shell 精简（TS，无 minor）**：按官方 587×388 重排：`Current View: Current` + Views fieldset 左树/中属性表/右动作列（Set Current/New.../Update Layers/Edit Boundaries/Delete），底部 OK/Cancel/Apply/Help；
  移除搜索框、长 hint、Current—Model space 值、行 2D/3D·空间 badge、Stored camera and view data 12 行组、底部 View name/Save current view 表单、ok_note/“Changes apply immediately.”；保存走 New...（已接 VIEW SAVE）；Set Current/Delete/New 真实动作保留；
  Apply 仍 disabled+中性原因；Update Layers/Edit Boundaries/Help 短中性 pending；CSS width min(587px)、max-height 388；i18n 删 14 旧键/中性化；测试更新。
- **Attribute Definition 对话版式（TS，无 minor）**：官方两列：左 Mode（Invisible/Constant/Verify/Preset/Lock position/Multiple lines 6 真实开关）+ Insertion Point；右 Attribute（Tag/Prompt/Default + Block 目标保留在组末）+ Text Settings；
  Justification 合并为单个 12 项下拉（hAlign×vAlign → `JUSTIFY h v`），移除水平/垂直两个下拉；Boundary width 仅 Multiple lines 勾选时可用（未勾选不校验/不发 WRAP；勾选后真实发 WRAP+MULTILINE ON）；
  移除 Width factor/Oblique/命令预览/host_verdict 长说明/pending.insertion 等开发口吻；Height 改 Text height；`Specify on-screen`/`Align below` 为 disabled 保守占位（无拾取流程不伪造）；删除 11 旧 i18n 键/新增合并选项键；测试更新（两列/Justification 映射/宽度联动/真实提交）。
- **Text/Table/MLeader Style Manager 版式（TS，无 minor）**：宽度 700/780/820 → 616/521/463（MLeader min-height 316；TableStyle Modify 595/Create 360；MLeader Modify 595）；TextStyle 两栏 216→176、动作列 92→88；移除 hint、行 Current/N keys badge、preview/pending note 等；
  TextStyle Rename（真实 STYLE RENAME）保留并移到动作列（Set Current/New/Delete/Rename...），Font resource keys 保留折叠 `<details>`，字体下拉/Big Font fallback/Styles in Use 保持；TableStyle 预览改真实 draft 绘制的表格（direction/title-header-data/对齐/颜色/填充/四边）；
  MLeader 预览改真实 draft 的 SVG 引线示意（pathType/leaderColor/arrowhead/content/defaultText/textColor/textHeight）；保留 Delete 保护与扩展字段；i18n 中性化 64 键、无参考产品名；测试更新（宽度/移除项/Rename/预览/无开发口吻）。
- **备注**：本轮无新调研；全部为 UI parity/中性化；无 FORMAT_MINOR 变化（保持 74）。

### 第一百一十一轮验证（已运行）

| 命令 / 工具 | 结果 |
|---|---|
| `cargo check --workspace --all-targets --locked` | **EXIT 0** |
| `cargo test --workspace --locked --no-fail-fast -- --test-threads=1` | **EXIT 0** |
| `(cd apps/desktop-ui && npx tsc --noEmit && npm test)` | TSC 0；**3759 passed / 0 failed**（回派修复 attdef/justification/dev key、viewmanager 属性断言/stale key、options profile dev-note key） |
| `cargo fmt --all -- --check` | 通过 |
| 静态门禁：i18n **9433** / file-size **6273** / naming / architecture / command-docs / tauri-capabilities / fixture-manifest / capture-full / baseline / diff --check | 全部通过；i18n `AutoCAD`/`2024` 命中 0 |

边界：见各 lane 报告；本轮无新截图；子智能体未运行构建/测试，验证均由 lead 执行；ATTDEF Block 目标仍保留（host 命令需要）；`Specify on-screen` 保守 disabled；Drafting SNAPUNIT X/Y 共享标量；View Manager 移除 stored 数据可见组（数据仍保留在 cad_status）；
管理器预览为真实 draft 的近似示意（非官方精确渲染）；Options System 去掉 User Name/Touch Experience 两个官方截图未显示组（官方文本仍列，需后续确认）。

## 115. 第一百一十二轮（2026-12-21，worktree 5 并发）：UI parity 续（Options 六页、Drafting 其余页、Layer Settings、Plot/Page Setup、XREF Attach 多轴 + Bind UI）

- **XREF Attach 官方版式 + 多轴/Z + Bind UI（Rust+TS，无 minor）**：`-XREF ATTACH` 支持 `SCALE s`（旧单值兼容）、`SCALE sx sy sz`（三轴）、`INSERT x y [z]`；变换 `T(x,y,z)·Rz(rotation)·S(sx,sy,sz)`；
  统一比例仍报 `xref.attach_scale_uniform`，非均匀报 `xref.attach_scale_axes`；两值 SCALE 非法；非有限文法拒绝/零负超限应用层拒绝零写。Attach 对话框按官方约 568px 三列：Name、Path+Browse（disabled 占位）、Preview、Reference Type 单选（Attachment/Overlay）、
  Locate using Geographic Data（disabled）、Scale X/Y/Z + Uniform Scale（真实联动：勾选时 Y/Z 跟随 X 并禁用，取消保留当前值）、Insertion Point X/Y/Z、Path type、Rotation+Angle、Block Unit、Found in/Saved path、Hide Details（真实切换）；
  未建模控件官方形状 disabled + 短中性 title；去掉 scale_hint/confirm 长文/开发口吻；命令预览随多轴/Uniform/Z 更新；真实提交/成功判定（accepted+fresh status+新 loaded 行）/失败原话保留。
  Bind UI：References/Classic 每行 Bind 启用（loaded/depth0/顶层直接引用/可 quote；overlay 顶层允许，以宿主最终判定）；确认对话框说明绑定重命名 namespaced 块/图层（`_<n>` 冲突）、移除 xref 行、可 undo、显示 `-XREF BIND "<name>"`（不承诺 `$0$`；Bind Type Insert 为 disabled 占位）；
  成功要求 accepted+新 status+目标行消失，失败保留行显示宿主原话；六动作全部 live（disabled 列表清空/无禁用占位列表）；移除 `references.refusal.bind`/`classicxref.refusal.bind`/`classicxref.action.bind` 及旧 Attach 旧 key；`-XREF` TS 语法支持 `BIND|B`、多轴 SCALE、可选 INSERT z，全部动作；i18n 中性化；测试更新。
- **Options 六页官方布局（TS，无 minor）**：Display/Open and Save/Plot and Publish/User Preferences/Drafting/Selection 改为官方两列 group box，通过 real 槽位保留现有真实字段（theme/zoomWheel/gripSize 等）与原 staged 读写回读；
  未建模字段改官方形状 disabled 控件 + 短 `Unavailable/当前不可用`；去掉长段 omitted notice（删除 86 旧 key）；新增 `options-pending-display-plot.ts`/`options-pending-preferences.ts`，`options-pending.ts` 合并 9 布局页，`options-omitted.ts` 仅保留 3D Modeling notice；
  Painter/Plot 字段按官方分组（Printer/Plotter、Paper size、Copies、Plot area、Plot offset、Plot scale、Plot style table、Shaded viewport options、Plot options、Drawing orientation）标签对齐（含 `Plot and Publish Log File`、`Plot Stamp Settings...`、`Drafting Tooltip Settings...` 等）；测试重写/更新。
- **Drafting Settings 其余页签（TS，无 minor）**：Object Snap（F3/F11 顶行 + 官方两列 14 模式 + Select All/Clear All + tracking 提示；6 真实模式保留 OSMODE，8 未建模 disabled）、3D Object Snap（6+8 两 group）、
  Dynamic Input（真实 DYNMODE/DYNPROMPT、预览与 Settings...，附加提示 disabled）、Quick Properties（三 group；round38 真实控件保留，QP 关闭时 Palette Display 禁用）、Selection Cycling（真实 Allow selection cycling + 官方 group 内未建模 disabled）、
  Polar Tracking（两列 group，真实极轴控件保留）；删除 DraftingSettingsBoundary/pending tag/长 hint；禁用项统一短中性 title；对话框宽度 476/589/678 按页；测试更新。
- **Layer Settings dialog（TS，无 minor）**：删除 pending_note/color_hint 长文与 dev 说明；按官方 729×593（max 690 滚动）两列布局；保留官方分组/字段顺序/控件形状（New Layer Notification/Isolate/External References/Override/Dialog Settings）；全部未建模 disabled + 短 `Currently unavailable`；
  修正中文“外部参照”相关译文/标签；Help disabled 短中性；测试更新；无新增写入。
- **Plot / Page Setup（TS，无 minor）**：新增共享 `PlotLayoutSections.tsx`（Printer/plotter、Paper size、Plot area、Plot offset、Plot scale、Shaded viewport options、Drawing orientation）；Plot 两列官方分区（左 Page setup/Printer/Paper/Copies/Plot area/Plot offset/Plot scale；右 Plot style table/Shaded viewport options/Plot options/Drawing orientation），
  移除 pending note/tag/长说明；未建模控件 disabled + `Currently unavailable`；保留真实纸张/尺寸/比例（两输入框 mm/unit 拼 num:den）/旋转/方向/命名页面设置/Add/PDF Options/PAGESETUP/PLOT 与失败原话；宽度 745；
  Page Setup 复用同一布局/组件，标题 `Page Setup - <layout>`、页脚 OK/Cancel/Help、Name 为真实布局选择、保留真实 PAGESETUP 读写；宽度 700；删除 22 旧 key、更新 29 键、新增 9 键；测试更新。
- **备注**：本轮无新调研；全部 UI parity + XREF 功能；无 FORMAT_MINOR 变化（保持 74）。

### 第一百一十二轮验证（已运行）

| 命令 / 工具 | 结果 |
|---|---|
| `cargo check --workspace --all-targets --locked` | **EXIT 0** |
| `cargo test --workspace --locked --no-fail-fast -- --test-threads=1` | **EXIT 0** |
| `(cd apps/desktop-ui && npx tsc --noEmit && npm test)` | TSC 0；**3772 passed / 0 failed**（回派修复 Xref 多轴 props、旧 key 回流、Options/P lot 标签等） |
| `cargo fmt --all -- --check` | 通过（lead 合并后格式化） |
| 静态门禁：i18n **9573** / file-size **6285** / naming / architecture / command-docs / tauri-capabilities / fixture-manifest / capture-full / baseline / diff --check | 全部通过；i18n `AutoCAD`/`2024` 命中 0 |

边界：见各 lane 报告；本轮无新截图；子智能体未运行构建/测试，验证均由 lead 执行；XREF Bind 仅 Bind（Insert disabled 占位/`-XREF INSERT` 未实现）；Attach SCALE 三轴/INSERT Z 新文法（旧 SCALE s 兼容）、Path type/Block Unit/Preview/Browse 为 disabled 占位；
Options 六页未建模字段为 disabled 官方形状占位；Page Setup Name 用真实布局 select（官方为文本框）；无新 minor。

## 116. 第一百一十三轮（2026-12-21，worktree 5 实现 + 2 只读调研）：XREF INSERT/Bind 正确语义、Purge、Tool Palettes View、Options 3D、Page Setup Manager

- **XREF Bind/Insert 语义修正（Rust+TS，无 minor；research55 核对官方 Help）**：官方 Bind Type 语义为 **Bind** 把 xref 命名对象改为 `blockname$n$definitionname`（`FLOOR1|WALL`→`FLOOR1$0$WALL`，冲突递增 `$1$`），**Insert** 剥掉 xref 名（`FLOOR1|WALL`→`WALL`，同名本地对象存在不递增、绑定对象采用本地对象属性）。
  - `-XREF BIND`：层 `prefix|Layer`→`prefix$0$Layer`（冲突 `$1$`…）、块 `prefix$0$Block` 保持/冲突递增 `$n$`；移除 `_<n>` 后缀；不剥前缀；保留目标 xref 块/顶层 INSERT/移除行/一次 undo/重开与拒绝规则。
  - `-XREF INSERT`：层 `prefix|Layer`→`Layer`，同名本地层复用本地层 id/属性并重定向实体 layer 引用；块 `prefix$0$Block`→`Block`，同名本地块保留本地身份并重定向 INSERT；非冲突原地改名；成员实体清除、引用重定向、层/块/实体/xref 行单 revision/ChangeSet/undo；报告 `xref.inserted`/`xref.insert_shared_layers`/`xref.insert_summary`；会话选择/隐藏集合清理与活动层重映射。
  - Bind 对话框 Bind/Insert 两类型均可选；确认/成功文案、`references.actions.note`/classicxref/`-XREF` hint 按正确语义重写（Bind 保留/递增 `$n$` 命名空间；Insert 剥离/复用本地、不递增）；`-XREF` TS grammar 支持 `BIND|B`、`INSERT|I`；测试：Bind 官方例子、Insert 剥离/复用/重定向/一步 undo/重开、拒绝拆 `xref_insert_refusals.rs`；`cad-db/src/xref_bind.rs` 994 行、`xref_insert.rs` 699 行。
- **Purge 对话框 parity（TS，无 minor）**：宽 584；左树 Named Items Not Used/All Items + 分类/候选勾选；右 Preview + Options；`Purge Nested Items`/`Confirm each item` 保留 Options，`Purge Unnamed Objects` 作为 Options 内嵌套子组（3 行 disabled 占位）；移除 Check All/Clear All 与相关导出；移除每类型 Not modelled tag/长 hint；未建模 7 类 + Options/Unnamed 5 项 + 非可清理页统一短中性 title；保留 8 类真实 purge 候选/逐项·分类选择/原因/Find Non-Purgeable/命令构造/失败原话；旧 key 清理/新增 `purge.unavailable`；测试更新。
- **Tool Palettes View Options parity（TS，无 minor）**：按官方布局：左侧深色 Image size 预览（纯 CSS，随 style/size 变化：iconOnly/iconWithText/list 三种形态）+ 右侧 Image size 滑条、View style 三单选（Icon only/Icon with text/List view）、Apply to 下拉、OK/Cancel；删除两行 note 与旧 key，旧 host 不保存提示改 OK tooltip；真实持久化/回读/失败保留/取消不写不变；宽 236；测试更新。
- **Options 3D Modeling 页 parity（TS，无 minor）**：新增 `options-pending-modeling3d.ts` 官方两列五组（左 3D Crosshairs/Display Tools in Viewport；右 3D Objects/3D Navigation/Dynamic Input）；真实 `zoomWheel` 位于 3D Navigation 组内第一项，其余官方形状 disabled + `Unavailable/当前不可用`；
  删除 `options-omitted.ts`/OmittedNotice 与全部 `options.omitted.*` 键（16 旧键，新增 36 键）；`options-pending.ts` 注册 modeling3d；测试改七页 parity（含列/组/真实槽位/占位顺序/双语/旧 omitted 不存在）。
- **Page Setup Manager parity（TS，无 minor）**：约 460×469；单一 Page setups 列表（布局 `*Layout*` + 命名项）；右侧纵列 Set Current/New.../Modify.../Import...，底部 Close/Help + 左侧 Display when creating a new layout（disabled 短中性）；命名项 Rename/Delete 移入右键菜单（真实 `PAGESETUP RENAME|DELETE`）；布局行 Set Current 走 `SPACE`，命名项 Set Current 走真实 `PAGESETUP <layout> <paper> <w> <h> <scale> <rot>`；
  New... 保留真实内联名称输入 + `PAGESETUP SAVE <name> <layout>`；Modify... 打开真实 PageSetupDialog；Import... 嵌套真实 `PSETUPIN LIST|FROM` 对话框；Selected page setup details 仅官方 5 行（Device name/Plotter/Plot size/Where/Description，真实纸张/设备或官方 None/Not applicable）；移除长 note/徽标/自定义表单；仍有差异：named Modify/New Page Setup（Base setup）/display-when-new-layout/Import 仅 `.ymodel`（报告）。
- **调研 54（上下文功能区盘点，仓库外 `/tmp/opencode/autocad-2024-ref/NOTES-ROUND54.md`）**：运行时计数 Table（无 cell）7 panel live4/pending28、有 tableCell 7 panel live80/pending10；Text Editor 8/27/35；Hatch Creation 7/8/20；Hatch Editor 6/18/17；Dimension 2/12/6；MLeader/Block/Image/Solid pending 0；常驻 ribbon 352 项 pending 21、6 个整面板 pending、Visual styles 5 卡片；BIM 62/BIM viewbar 3/mechanical 2/concept 3；References/ClassicXref 0 pending；
  可接线（无 minor）：Table cell（`TABLEDIT FORMAT … MARGIN`、`TABLESTYLE <name> ROW <kind> TEXTSTYLE/HEIGHT`、`DATAEXTRACTION`、`TABLEEXPORT` 路径弹窗）、Hatch Editor 8 行（`HATCHEDIT` 选项 + Origin/patternfile 字段）、Dimension 4 行（`DIMTEDIT MOVE/ANGLE`、`DIMEDIT TEXT/ROTATE`；OBLIQUE 为具名拒绝）、MLeader 入口（MLEADEREDIT/ALIGN/COLLECT）、Hatch Creation Associative（`SETVAR HPASSOC` 仅 provenance）；Text Editor/Hatch Creation 其余/Table Insert/Parametric/Visual styles 需模型。
- **调研 55（parity 二轮，`NOTES-ROUND55.md`）**：核对 round47 五项；指出 XREF Bind/Insert 语义相反（已在本轮修正）；其余 P0：DimStyle Manager/Modify 开发口吻/宽度/预览/12 pending；Options 头尾 `Current profile/Unapplied changes` 与 build-only 行、Files 单列表单；Hatch/Text/Table 上下文 panel 归属与开发口吻；Page Setup 剩余（Name/Preview/New Page Setup/named Modify）；QP Customize/LayerWalk/Layer Filter Properties 开发口吻；Field 对话框缺失、Layer Settings 无写入模型、DesignCenter/TP/Sheet Set/Publish 模型 backlog。

### 第一百一十三轮验证（已运行）

| 命令 / 工具 | 结果 |
|---|---|
| `cargo check --workspace --all-targets --locked` | **EXIT 0** |
| `cargo test --workspace --locked --no-fail-fast -- --test-threads=1` | **EXIT 0**（最终重跑） |
| `(cd apps/desktop-ui && npx tsc --noEmit && npm test)` | TSC 0；**3770 passed / 0 failed** |
| `(cd apps/desktop-ui && npm run build)` | 通过（修复 `PublishDialog.tsx` 导入大小写 `./PublishDialog.css` 后本地通过） |
| `cargo fmt --all -- --check` | 通过（lead 合并后格式化见后续） |
| 静态门禁：i18n / file-size / naming / architecture / command-docs / tauri-capabilities / fixture-manifest / capture-full / baseline / diff --check | 通过（见后续记录） |

边界：见各 lane 报告；本轮无新截图；子智能体未运行构建/测试，验证均由 lead 执行；**FORMAT_MINOR 保持 74**；CI 修复：`PublishDialog.tsx` 大小写导入（此前 main CI 所有前端构建 job 失败）；XREF Bind/Insert 已按官方语义修正（Insert 同名复用本地对象；Bind `$n$` 递增）。

## 117. 第一百一十四轮（2026-12-22，worktree 6 实现 + 2 只读调研）：DimStyle/Options/Contextual/Page Setup/QP/LayerWalk 对话框 parity 收尾

- **DimStyle Manager/Modify parity（TS，无 minor）**：Manager 宽 660→521、Modify 780→566（Compare 580）；移除全部可见长说明/字段注记/pending 徽标与列表 `(Not modelled)` 后缀；pending 行只留 disabled + `—`（有真实参考值时保留如 `ByBlock`）+ 短 `Unavailable` title；Current 徽标移除但保留 `aria-current` 与 `Current dimension style:` 行；Rename/Delete 移到行右键菜单（共享 ContextMenu / Shift+F10，真实 `DIMSTYLE RENAME`/`DIMSTYLE DELETE` 与 Standard/current/in-use 保护原因，Delete 原因作为 disabled 菜单项）；Set Current/New/Modify/Delete/Compare 能力保留；Preview 仍为只读摘要（删除 “Static read-only summary” 文案）。删除 25 个 `dim_style.*` 旧 key。
- **Options 头尾/额外设置组（TS，无 minor）**：头部去掉 Current profile 旁 `Unavailable` 徽标，只留单个中性值 `—`；footer 去 “No changes yet / Unapplied changes: N” 与 restart 提示（`plugins.restartShort` 移入 Plugins 页内容区），保留错误/保存中/按钮；为 `PendingPage` 增加 `additionalGroups`，把 Display/Open and Save/Plot/User Preferences/Drafting/Selection 各页中 build 自有真实设置从官方 group 移到页末 `Additional Settings`/`附加设置` 组，官方 group 顺序与真实控件/偏好语义不变；删 8 旧 key、增 6 个 additional key。
- **Hatch/Text/Table 上下文功能区（TS，无 minor）**：`RibbonPanel` 新增 `subgroups`（`Ribbon.tsx` 渲染小标题子组；`ribbon-menu.ts`/mobile 抽屉经 `panelItems()` 扁平化，入口不丢）；Hatch Creation 从 7 panel 合并为官方 6 panel（Boundaries 内含 `Specify Boundary Set` 子组；Add Boundaries 进 Additional）；Text 保持官方 8 panel 顺序，自有真实命令 TEXTMASK/TEXTUNMASK/SCALETEXT、TEXTFIT、TEXTALIGN、TEXTEDIT/PROPERTIES/TEXTTOFRONT 分别进对应面板末尾 Additional 子组；Table 保持官方 7 panel，Alignment/Table Cell Background Color 归 Cell Styles、Cell Locking 归 Cell Format、Insert 为 Block/Field/Formula/Manage Cell Contents（Symbol 移出）、Data 保留 Link Cell/Download from Source（TABLEEXPORT/Data Extraction 进 Additional），并补齐官方 disabled 占位；真实 `cad_status.tableCell` 命令全部保持；pending 统一短中性（`ribbon.pending.unavailable` 等），删 43 旧 key、增 41 key。
- **Page Setup / Manager / New Page Setup（TS，无 minor）**：PageSetupDialog 700px，标题 `Page Setup - <setup name>`；Name 去掉布局 `<select>`，改只读名称 + DWG 图标（宿主无 name-to-layout binding，布局页设置显示 `<None>`，命名新建显示所填名称，不伪造绑定）；Preview 保留为官方左下角 disabled 按钮；Manager `Current page setup:` 不再显示纸尺寸（无绑定恒 `<None>`），named Modify 仍 disabled + 短中性；New... 接入 `NewPageSetupDialog`（真实名称校验/重名检查、Start With `<None>`/`*layout*`/命名库条目，`<Default output device>`/`<Previous Plot>` disabled），OK 进入 PageSetupDialog 预填并按序提交既有 `PAGESETUP <layout> ...` + `PAGESETUP SAVE <name> <layout>`；删除 inner create 旧表单；删 15 旧 key、增 5 key。
- **QP 自定义 + 调板头部（TS，无 minor）**：删除正文 4 段实现说明（preference.json/CUIx/未建模）与 data-pending 标记；disabled 项短中性 title；新增 `Edit Object Type List` 286px 复选列表对话框（真实 supportedTypes，OK/Cancel）；Restore Default 改官方两选一确认（Restore default / Keep custom），`Always restore default settings` 无持久化模型保持 disabled；QP 头部 Customize 改为 `launcher` 图标按钮，`Open Properties` 移到属性区下方额外入口；`system_variables.desc.qpmode/qplocation` 从中英文“本构建仅会话级/reference implementation”改为“随用户偏好保存”的用户语义；删 7 旧 key、增 5 key。
- **LayerWalk / Layer Filter Properties（TS，无 minor）**：LayerWalk 删除正文 `hint`/`pending_placeholders`/`inspect_hint`/`filter_hint` 长段（短 tooltip 保留）；`select_objects_pending` 短中性；等待层数据改用中性加载文案；保留全部 12 项真实右键菜单、Apply/Purge/状态/恢复逻辑；Layer Filter Properties 删除 `semantics` 正文，`session_note` 改 `sr-only` 短语义（Filters apply to this session only），Help 短中性；Filter 菜单/工具栏相关长提示与 “本构建/host/未建模” 清理；删 14 旧 key。
- **调研 56/57（只读，仓库外 `/tmp/opencode/autocad-2024-ref/NOTES-ROUND56.md`、`NOTES-ROUND57.md`）**：56 补 11 张官方图（Field 602×528、Layer Settings 729×593、Options Profiles 706×576、Hatch and Gradient 506×637、ATTDEF 458×419、XREF Attach 568×503 等），给出 Field/Layer Settings/Files/Profiles/Hatch Edit/ATTDEF+XREF 缺口与 lane 计划；57 审计 DimStyle A3（12 pending 中 7 个可 stored-only、1 个 DIMSCALE 0 派生、4 个无源字段继续 pending）、Page Setup 绑定、DesignCenter Insert、XREF path type/block unit、FIELD 子集，并标注 1000 行文件约束（`cad_status.rs`/`command_id/extended.rs`/`command_id/ids.rs` 已满、`page-setup.ts` 990 等），为第 49 轮规划 6 lane。
- **i18n 总计**：9584 → 9529 key（净 -55），两语言 key 集与 `{placeholder}` 一致。
- **边界**：本轮无新截图、无真实渲染/像素/真机验证（全部为源码/CSS/纯函数/契约断言）；**FORMAT_MINOR 保持 74**；Ribbon 子组在 92px 带内的实际布局、Page Setup 两条命令的宿主顺序应用与失败判定、New Page Setup 端到端、QP 新模态焦点管理均未运行应用验收；DimStyle 预览仍为只读摘要而非真实绘制预览；Named page setup Modify、Base setup 设备项、Page Setup binding 仍 pending。

### 第一百一十四轮验证（已运行）

| 命令 / 工具 | 结果 |
|---|---|
| `cargo check --workspace --all-targets --locked` | **EXIT 0** |
| `cargo test --workspace --locked --no-fail-fast -- --test-threads=1` | 首次因磁盘满（`rustc-LLVM ERROR: No space left on device` / `ld signal 7`）编译失败；清理 `target/debug/deps` 旧测试可执行文件（393 个，约 171 GB）与 `target/debug/incremental`（约 12 GB）后以 `CARGO_INCREMENTAL=0` 重跑 **EXIT 0**（244 个 test result ok，**12106 passed / 0 failed**） |
| `(cd apps/desktop-ui && npx tsc --noEmit && npm test)` | TSC 0；**3777 passed / 0 failed**（合并后回派修 2 个测试断言：TABLEDATAEXTRACTION 保留短专用 key；`RibbonItemGroups` rows prop 断言） |
| `cargo fmt --all -- --check` | 通过 |
| `python3 scripts/check-i18n.py` | OK：9529 keys，两份 catalog 一致，Rust + React 静态引用可解析，无硬编码 CJK |
| `python3 scripts/check-file-size.py` / `check-file-naming.py` / `test-check-file-naming.py` | OK（6287 code files ≤1000 行；无 part<数字>） |
| `python3 scripts/check-architecture.py` / `check-tauri-capabilities.py` / `check-fixture-manifest.py` | OK（42 packages；5 Tauri hosts；50 fixtures） |
| `python3 scripts/check-command-docs.py` / `test-check-command-docs.py` | OK（0 mismatches） |
| `python3 scripts/check-workflows.py` / `test-release-workflows.py` / `test-landing-site.py` | OK |
| `git diff --check` | 通过 |

边界：见各 lane 报告；本轮无新截图；子智能体未运行构建/测试，验证均由 lead 执行；`FORMAT_MINOR` 保持 74；测试期间磁盘一度 100% 满（target 205 GB），清理旧测试可执行文件与 incremental 后恢复，当前约 180 GB used / 90 GB free。

## 118. 第一百一十五轮（2026-12-22，worktree 9 实现 lane 两波 + 2 只读调研）：DimStyle A3(minor75)、FIELD、Options Files、Hatch Edit、ATTDEF、Page Setup 绑定、XREF path type/单位、DesignCenter Insert

- **DimStyle Batch A3（Rust+TS，minor 75 owner）**：7 个 stored-only 字段（`annotative`、`ext_line1_linetype`、`ext_line2_linetype`、`sub_units_factor`、`sub_unit_suffix`、`alt_sub_units_factor`、`alt_sub_unit_suffix`）全链路 codec/默认省略/严格校验；`FORMAT_MINOR` 74→75，`FORMAT_MINOR_DIM_STYLE_A3=75`，低 minor 带 A3 key 拒绝；命令 `DIMANNO`/`DIMLTEX1|2`/`DIMTMZF`/`DIMTMZS`/`DIMALTMZF`/`DIMALTMZS`、`DIMSCALE 0`；annotative ON 强制 DIMSCALE 0、冲突拒绝零写；connector 导入 346/347 线型句柄解析、sub-unit 映射与诊断、DXF 导出 346/347 + `AcadAnnotative`、sub-unit 声明 drop、实体 DIMSTYLE 保留 A3；状态投影 camelCase 7 字段；TS 解析旧 host 缺省默认、draft/plan 发射、UI Lines/Primary/Alternate 真实字段 + Fit 派生 Annotative/Scale to layout 控件，pending 12→4（breakSize/linearJogHeight/altPlacement/toleranceAlignment，删 `DIMBREAK` 误导标注）。
- **FIELD 创建 + Field 对话框（Rust+TS，无 minor）**：typed 语法 `FIELD <DATE|DOCUMENT> <name> [FORMAT <fmt>] AT <x> <y> [HEIGHT <h>]`（`cad-ui-core` 解析、前端准入、大小写保留）；`FIELD` 从拒绝改为真实创建 MTEXT + `FieldRow`（缓存显示、`ChangeScope` 覆盖实体与 Fields 表、一步 undo/redo、保存重开）；支持 AcVar Date 8 种日期 picture 与 Document Title/Author/Subject/Keywords/Comments（`%tc1..4`），不支持 category/evaluator/format、缺 AT、非法高度稳定拒绝零写；`UPDATEFIELD` 可更新新建字段；新增 602px `FieldDialog`（All/Date & Time/Document、字段/格式/Field Value 真实预览、Field Expression、额外 X/Y/Height 输入区、Help disabled）；裸 FIELD 由 chrome 拦截开对话框；更新 `draw.kind.field` 文案。未做 FIELDEVAL/FIELDDISPLAY/其它类别/嵌套/表格/ATTDEF 字段/点拾取。
- **Options > Files 真实搜索路径（Rust+TS，无 minor）**：host root preference `supportFileSearchPaths` + `CadSettingValue::TextList` wire（`CadSettingKey::SupportFileSearchPaths`，ALL 58→59，ROOT_PREFERENCE_KEYS 后续与 refPathType 合计 15）；严格路径校验（trim/空/控制字符拒绝、顺序与重复保留）；Files 页改官方左侧 `role=tree` 28 类目，仅 Support File Search Path 展开真实路径子行，右侧 Browse/Add/Remove/Move Up/Move Down/Set Current 顺序与启用规则真实（目录选择/整表原子写+读回确认/失败原话）；其余 27 类目 disabled 短中性；fontsDir 真实行保留在页末 Additional Settings；删 `options.pending.files.note`，增 8 key。
- **Hatch Edit 对话框（TS + additive status，无 minor）**：改为 Hatch/Gradient 两页签（官方分组：Type and pattern、Angle and scale、Hatch origin、Boundaries、Options、More Options、Gradient），宽 580；真实写 `PATTERNTYPE/PATTERN/ANGLE/SCALE/COLOR/TRANSPARENCY/LAYER/STYLE` 之外，暴露 `ORIGIN x y`、`DRAWORDER FRONT|BEHIND`、`SEPARATE`、`RECREATEBOUNDARY`、`SOLID`/`GRADIENT`；`cad_status.hatchEdit` 增 optional `patternOrigin`（旧 host 缺失 origin 组禁用）；清除 hint/长 pending 文案；不伪造 swatch/渐变预览，PATTERNFILE/ADDBOUNDARIES/REMOVEBOUNDARIES/ASSOCIATE 仍 disabled（需多选/文件选择）。
- **ATTDEF 对话框（TS，无 minor）**：官方 458px 两列布局；Default/Text height/Rotation/Boundary width 右侧官方图标按钮（disabled 短中性 title）；Specify on-screen 诚实 disabled、Align below/Help disabled；保留 Block 目标行/全部真实输入与命令生成；清 `ok_hint` 等开发口吻；增 5 key。
- **Page Setup 名称绑定（Rust+TS，共享 minor 75）**：`PlotSettingsRecord.page_setup_name` + `NamedPageSetup.device_name/plot_style_sheet` 严格 codec/默认省略；`FORMAT_MINOR_PAGE_SETUP_BINDING=75`、谓词与低 minor gate；`PAGESETUP APPLY <name> <layout>`（全量应用+绑定，一步 undo）、`PAGESETUP MODIFY <name> ...`（更新命名行并传播所有绑定布局，一步 undo）、`PAGESETUP RENAME` 更新绑定、`PAGESETUP DELETE` 绑定时拒绝 `pagesetup.in_use`、typed `PAGESETUP` 清绑定、`SAVE` 捕获 device/style 且不传播；`cad_page_setups` 响应增 `bindings` 与命名行 `deviceName/plotStyleSheet`（旧 host 缺失兼容）；connector 导入 `Layout.plot_page_name`/`PlotSettings.page_name` 为绑定（非法名诊断、删除显示名 fallback）。前端新建 `cad/page-setup-binding.ts`（`page-setup.ts` 保持 1000 行未改），Manager 绑定行标签 `*Layout (Name)*`、当前页设置名称/current 标记、命名项 Set Current 走 `PAGESETUP APPLY`、命名项 Modify 启用（PageSetupDialog 命名目标模式只提交 MODIFY）；布局模式/New 保持 round48 语义。
- **XREF Path Type + Block Unit（Rust+TS，共享 minor 75）**：`ExternalReference.path_type: Option<XrefPathType{FULL,RELATIVE,NONE}>`（省略=Full 兼容旧档）、`FORMAT_MINOR_XREF_PATH_TYPE=75`、谓词与 gate；root preference `refPathType`（默认 relative，旧 leaf 严格回退）并投影 `uiConfig.refPathType`；`-XREF ATTACH/PATH ... PATHTYPE FULL|RELATIVE|NONE`；Relative 按宿主图纸目录解析/存储相对拼写（无宿主目录/越界拒绝）、None 仅存 `unloaded/xref.path_type_none` 不读取（reload/PATH 拒绝）、Full 现状；Block Unit 按源图单位/当前图单位 factor 乘入 attach scale 并报告 `xref.attach_unit_factor`/`xref.attach_unit_unknown`（未知 factor=1）；reload/PATH 保留/改变 path_type；`-XREF` 前端准入支持 PATHTYPE。XrefAttachDialog 启用 Path type 下拉（默认 REFPATHTYPE、命令带 PATHTYPE）、Found in/Saved path 静态派生、删命令预览、Name 下拉外观；Block Unit 仍为只读 `—` 禁用占位（未做 host read）、Preview 保持中性占位、Browse 仍 disabled（无 pick_file）；删 `path_type_reason/details_reason/command_label`，增 4 key。
- **DesignCenter Insert（Rust+TS，无 minor，首片 BLOCK）**：新命令 `ADCINSERT <path> BLOCK <name>`（引号感知；其它 kind 拒绝 `adcinsert.kind_unsupported`）；connector 新增 `design_center_insert.rs` 从源 DXF/DWG 提取普通块+嵌套块+LAYER/LTYPE/STYLE/DIMSTYLE 依赖（动态/匿名/xref/隐藏/不可映射实体按名拒绝）；`HostResources::design_center_insert_source()` 共享文件源（默认 None → `adcinsert.no-file-access`；DesktopResources 有界本地读取）；cad-app 合并到候选 DB 后一次事务/一步 undo/完整 `ChangeSet.scope`（新块/实体/表/header 水位），同名表行复用并报 `adcinsert.dependency_reused`，同名块拒绝 `adcinsert.block_exists` 零写；拆解 1000 行限制：`ExtendedCommandId` 的 7 个 action-recorder 变体移入 `extended/action_recorder.rs`、`command_payload.rs` 的 4 个 paper-table payload 归并为 `PaperTable(PaperTablePayload)` 腾出 `DesignCenterInsert`；cad-ui-core 命令表/参数选择器/quoted grammar；UI DesignCenter Blocks 行与顶部 Insert 真实启用（仅命令/内容/选择可用时），成功重新索引保留选择、失败显示 host 原话；Redefine/Search/Favorites 等仍 disabled。
- **调研 58/59（只读，仓库外 `NOTES-ROUND58.md`/`NOTES-ROUND59.md`）**：58 为第50轮给出 Layer Settings 写入模型（A 组 sysvar/偏好映射、stored-only 与 DXF 边界、命令/SETVAR/UI/测试）、Options Profiles 两档模型、共享 `pick_file` 契约与 id 拆分建议；59 审计 Plot/Publish/Sheet Set/Tool Palettes/DesignCenter 等未覆盖界面，推荐下轮 Units/Edit Drawing Scales/Layer States（需先拆 998 行文件）/Start 页，并列出可见开发口吻 top 项（PublishDialog、SheetSetInspector、LayerStates、ScaleList、Units 等）。
- **i18n**：9529 → 9622 key（净 +93），两语言 key/占位符一致。**FORMAT_MINOR = 75**（三组特性共享 75：DimStyle A3、Page Setup binding、XREF path type；各自独立常量与 gate）。
- **边界**：本轮无新截图/无真实渲染/像素/真机验收；所有验证为源码/纯函数/契约/合成 fixture；Field 仅支持 Date + Document 摘要子集，无自动更新/FIELDDISPLAY；XREF Block Unit 对话框值仍 disabled（只有命令层换算）、Preview/Browse 未做；DesignCenter 首片仅 Blocks，无 Redefine/其它类别/缩略图/多文档，动态/xref/匿名块按名拒绝；Page Setup 命名库行本身不在 undo 栈（RENAME/MODIFY 的布局传播可 undo，命名库行不可）；Hatch Edit 无官方专属截图，按 Hatch and Gradient 截图与 Help 文本对齐，不宣称像素；ATTDEF 的 Field/拾取按钮仅 disabled 占位；Files 页除 Support File Search Path 外 27 类目 disabled；`page-setup.ts`/`cad_status.rs`/`extended.rs` 保持 1000 行未增。

### 第一百一十五轮验证（已运行）

| 命令 / 工具 | 结果 |
|---|---|
| `cargo check --workspace --all-targets --locked` | **EXIT 0**（合并各波后多次运行；修复合并引入的若干编译/借用错误后通过） |
| `cargo test --workspace --locked --no-fail-fast -- --test-threads=1` | **EXIT 0**（最终重跑；247 个 test result ok，**12206 passed / 0 failed**） |
| `(cd apps/desktop-ui && npx tsc --noEmit && npm test)` | TSC 0；**3820 passed / 0 failed**（修复 PageSetupManager 同名标识符、view3d doc-scoped 列表、FIELD 参数大小写保留、两条子 agent 测试断言） |
| `cargo clippy --workspace --exclude app-android --exclude app-web --all-targets --locked -- -D warnings` | **EXIT 0**（修复 `for_kv_map`/`manual_contains`/`map_entry`/`single_element_loop`） |
| `cargo check --workspace --lib --target wasm32-unknown-unknown --locked` | **EXIT 0**（仅 app-web 一条既有 dead_code warning） |
| `cargo check -p app-web --target wasm32-unknown-unknown --locked` | **EXIT 0** |
| `cargo fmt --all -- --check` | 通过 |
| `python3 scripts/check-i18n.py` | OK：9622 keys，两语言一致，Rust/React 静态引用可解析，无硬编码 CJK |
| `python3 scripts/check-file-size.py` / `check-file-naming.py` / `check-architecture.py` / `check-command-docs.py` / `check-tauri-capabilities.py` / `check-fixture-manifest.py` / `check-workflows.py` | 全部 OK（6331 code files ≤1000 行；42 packages；0 command-docs mismatch） |
| `git diff --check` | 通过 |

边界：见各 lane 报告；子智能体未运行构建/测试（按要求），验证均由 lead 执行；测试前清空 `target/debug/deps` 旧测试可执行文件以控制磁盘，最终约 190 GB used / 81 GB free。

## 119. 第一百一十六轮（2026-12-22，worktree 9 实现 lane 两波 + 无调研）：Layer Settings 真实写入(minor76)、pick_file、Profiles Tier B、Units/ScaleList、Plot、Layer States、Start、文案清理

- **Layer Settings 真实写入与 minor 76（Rust+TS）**：`DocumentFileSettings` 增 `layereval`(0..=2)、`layernotify`(0..=63)、`visretain`(默认 true)、`xrefoverride`（默认 false），`.ymodel variables.file_settings` 只写非默认键、严格校验/范围拒写；`FORMAT_MINOR` 75→76、`FORMAT_MINOR_LAYER_SETTINGS=76`、谓词与低 minor gate（75 无键可开、带键拒绝）；会话 `LayerDrawingSettings`/偏好镜像与保存重开；`MODELLED_SYSTEM_VARIABLES` 46→52（尾部 `LAYEREVAL`/`LAYERNOTIFY`/`VISRETAIN`/`XREFOVERRIDE`/`LAYEREVALCTL`/`SHOWLAYERUSAGE`）及 `MODELLED_VARIABLES`；SETVAR/SYSVDLG 读写（严格范围、Viewer 拒绝、SETVAR 写入 `layer.settings.value`；root prefs `layerEvalCtl` 默认 true、`showLayerUsage` 默认 false，`ROOT_PREFERENCE_KEYS` 15→17）；connector VISRETAIN ↔ acadrust `retain_xref_visibility` 双向映射，其余 3 项 DXF/DWG 不写不读并发 `export.layer_settings.not_written` Note。前端 `layers/layer-settings.ts` 纯模型（缺行/非法→missing 不造默认、lastEval/lastMask、6 bit 掩码、固定顺序命令只发变化项）；`LayerSettingsDialog` 启用 LAYEREVALCTL 组标题、Evaluate+radios、Notify+6 事件、Retain/Don't retain、XREFOVERRIDE、SHOWLAYERUSAGE 真实控件，缺 sysvar/busy disabled 短中性，OK 逐条 `SETVAR` 提交、失败 role=alert 保留对话框；Isolate/override 颜色/VISRETAINMODE+11 属性/Apply filter toolbar/Help 仍 disabled；`LayerRowItem` 按 SHOWLAYERUSAGE 显示空图层指示（未改 990 行 `LayersPalette.tsx`）；6 个 sysvar 元数据/描述（stored-only 边界用用户语言短句）。**边界**：stored-only，不产生新图层通知/不改 xref reload/不消费 ByLayer 覆盖；LAYEREVALCTL 映射为推断。
- **host `pick_file` + XREF Browse（Rust+TS）**：共享 `PICK_FILE_COMMAND="cad_pick_file"`/`UNSUPPORTED_PICK_FILE="unsupported-runtime: pick_file"`/busy/lost/failed/invalid_filter；registry tauri_only 行（title/extensions→path|null）与 `registered_commands.txt`；`cad-desktop-shell/src/file_pick.rs` 单飞 worker/容量 1/drain/过滤与标题校验、`cad_pick_file` Tauri 命令；Linux `apps/app-linux/src/platform/file_pick.rs` ashpd 文件选择 + `file_host.rs` 仅 NativeBelow 注入 + tick drain；Web direct/viewer 显式 `unsupported-runtime: pick_file`；TS `files/pick-file.ts`（native-below gate、参数校验、取消 null vs 失败 throw）；`XrefAttachDialog` Browse 真实启用（dwg/dxf 过滤、取消不改路径、失败显示 host 错误原话、dom-canvas 禁用短中性）。**边界**：Windows/macOS/Android/iOS 未注入 picker（返回稳定拒绝）；portal 真实交互未运行验证。
- **Options > Profiles Tier B（Rust+TS，无 minor）**：新 `crates/cad-host/src/profiles.rs`（默认 `<<Unnamed Profile>>`、1..32 条、名称大小写不敏感唯一/trim/拒绝控制字符/≤64、description ≤256、严格 preferences 解析/启动拒绝诊断/回退默认）；`PROFILE_SETTING_KEYS` 44 项 + `PROFILE_EXCLUDED_SETTING_KEYS` 16 项（排除 drawing-scoped/机器/路径/Profiles 自身）并测试白名单∪排除==`CadSettingKey::ALL`(60)；root `profiles` 叶（`ROOT_PREFERENCE_KEYS` 17→18）；`settings_root.rs` 拆出 `settings_root/merge.rs`（988→862 行）后接入；`CadSettingKey::Profiles`（wire `"profiles"`，ALL 59→60，action JSON 严格 validate）；`ProfilesView` wire 只含 current/entries(name,description)，旧 host 缺省兼容。Actions：`setCurrent`（同 current no-op；否则校验后逐键 apply；中途失败不回滚已应用键、不切 current，返回 `profiles.apply_failed: <key>: <reason>`，测试钉住诚实的部分应用语义）、`add`（捕获当前白名单设置）、`rename`（current 跟随）、`delete`（拒绝 current/最后一条）、`reset`（current 应用默认快照，失败保留部分应用/条目不切）；Export/Import/未知 action → `profiles.invalid_action`；持久化失败回滚内存叶。前端 `options/profiles.ts` + `ProfilesPage.tsx`（listbox/option、只读描述、7 按钮真实 Set Current/Add/Rename/Delete/Reset，Add/Rename 小模态；Export/Import disabled 短中性；dirty 草稿时禁用并短提示；失败显示 host 错误码/原话并重读）；`OptionsDialog` profiles self-rendered 分支、header Current profile 读真实 `settings.profiles.current`（缺失回退 `—`，catalog 不硬编码 profile 名）；删除旧 profiles pending 数据/8 key，新增 `options.profiles.*` 31 key。**边界**：setCurrent 非原子（部分应用诚实报告）；Export/Import 不实现 `.arg`；Reset 无确认弹窗；存储解析允许白名单子集。
- **Units + Edit Drawing Scales parity（TS）**：Units 宽 500→350、官方两列/通栏；删除 hint/lengthUnit 扩展行/ext note/Insertion・Lighting pending 正文与 “Not modelled” 选项文本（disabled 中性 `—` + 短 title）；去 footer Reset（OK/Cancel/Direction.../Help）；真实 UNITS 提交保留（无变化关闭）。ScaleList 宽 720→352、legend “Scale List”、紧凑列表 + 官方按钮列、保留选中项换算状态行；删除 hint/两信息卡/CANNOSCALE 徽标/pending 正文；typed_unavailable 改短 title；Move Up/Move Down/Reset/Help 仍 disabled；Edit Scale 294 宽去长说明；真实 Add/Rename/Delete 逻辑不变。
- **Plot 对话框纯 UI parity（TS）**：新增 `cad/plot-paper-catalog.ts`（ISO A0–A4/ANSI A–E 目录 + label 格式 + 未知/Custom 选项 + 预览几何）；Paper size 改真正 `<select>`（目录选择一次写 name/width/height；未知/Custom 保留三输入；Model/只读显禁用 select）；Number of copies 自绘 disabled spinbox；Printer Name 图标；纸张预览内联 SVG 按比例 + 尺寸箭头 + 可选红色可打印边界（无真实 inset 不画）；Plot to file 按官方 None 设备未勾+disabled（`plot_dialog.plot_to_file_unavailable`），PDF Options 改仅依 `hasDocument` 保留真实输出入口；去掉 body 消息块，成功/错误改 footer 单行 status/alert；Plot style 改 table 图标/中性 tooltip；保持 PAGESETUP/PLOT 命令语义。**模型缺口保留**：Model 页可编辑性、Plot area/offset/Fit/Shade/Plot options 勾选仍 disabled。
- **Layer States Manager parity（TS，拆分）**：`LayerStatesDialog.tsx` 998 行拆为 `LayerStatesDialog.tsx`(846)、`LayerStatesPropertiesPanel.tsx`、`LayerStateNamingDialog.tsx`、`LayerStatesFileDialog.tsx`、`layers/layer-states-view.ts`、`LayerStateEditDialog.tsx`(213)；列改官方 Name/Space/Same as DWG/Description（Space 显示 Model/Layout/`—`，Same as DWG 无数据 `—`+短 title）；右栏属性默认展开；删除 hint/columns_omitted/pending_note/mask_note/space_raw_note/current_state 长段，`Current layer state: —`（不伪造 UNSAVED）；New/Rename/Update/Import/Export 改小模态（真实 LAYERSTATE 写入/读回/确认不变；Update 模态保留 Description 编辑为与官方差异）；Xref/restore options/Help/Select layers 仍 disabled 短 title。
- **Start 页面（TS）**：左栏品牌 + 真实 Open/New + Recent/Recovery 导航；中列 Recent 表格 Name/File Type/Last Opened（`recentFileType`/`recentLastOpened` 纯函数，真实数据派生）+ 本地搜索过滤；Recovery 改独立导航视图（真实 hook/打开/状态保留）；删除 `start.intro`/`start.product` 营销句，不支持状态改短中性；不显示无模型的 Pinned/Announcements/Connect/Learning/Projects；viewer 分支只读 Open 提示；未改 host recent/recovery 协议。
- **Publish / Sheet Set / Tool Palettes / DesignCenter 文案清理（TS）**：PublishDialog 长说明短化，DSD 只读预览默认折叠 `<details>`，状态短句；SheetSetInspector read_only 短句，Raw flags/Scope bits 折叠进 Details；ToolPalettes 标题/页签/禁用菜单说明移 title、删除 subtitle/TPSTATE/only_blocks/flyout note 正文；DesignCenter 删除 footer pending note/content hint/History session_only 正文并移 title；保留 round49 Blocks Insert 与全部真实能力/禁用状态；删除 3 个 i18n key、新增 `sheet_set.custom_properties.details`。
- **i18n 总变化**：9622 → **9631** key（净 +9），两语言 key/占位符一致。**FORMAT_MINOR = 76**（Layer Settings 单独占 76；75 仍为 DimStyle A3/Page Setup binding/XREF path type）。
- **边界**：本轮无新截图/真实渲染/像素/真机验收；全部为源码/纯函数/契约/合成 fixture。Layer Settings 行为未消费（stored-only）；pick_file 仅 Linux 实装；Profiles setCurrent 非原子/无 `.arg` 导入导出；Plot/Units/ScaleList/Layer States/Start 仍有各自模型缺口（方向/比例默认模板/当前层状态/Pinned/在线能力/Plot 设置模型等）；Publish/SheetSet/ToolPalettes/DesignCenter 仍为现有自定义形态而非官方完整对话框/调板。

### 第一百一十六轮验证（已运行）

| 命令 / 工具 | 结果 |
|---|---|
| `cargo check --workspace --all-targets --locked` | **EXIT 0** |
| `cargo test --workspace --locked --no-fail-fast -- --test-threads=1` | **最终 EXIT 0：248 个 test result ok，12265 passed / 0 failed**（期间修复 manifest minor 76 断言；一次运行中 `cad-kernel-solidcore` 的 `probe_in_flight_cancellation_stops_a_long_boolean` 因负载时序阈值 flaky 失败，单独重跑与最终全量重跑均通过） |
| `(cd apps/desktop-ui && npx tsc --noEmit && npm test)` | TSC 0；**3861 passed / 0 failed**（修复 Plot paper view 类型、DesignCenter count 类名、plot footer 断言、layer-settings 测试 source 断言、Profiles 错误前缀等） |
| `cargo clippy --workspace --exclude app-android --exclude app-web --all-targets --locked -- -D warnings` | **EXIT 0**（修复 connector 测试 unused import 等） |
| `cargo check --workspace --lib --target wasm32-unknown-unknown --locked` | **EXIT 0**（仅 app-web 既有 dead_code warning） |
| `cargo check -p app-web --target wasm32-unknown-unknown --locked` | **EXIT 0** |
| `cargo fmt --all -- --check` | 通过 |
| `python3 scripts/check-i18n.py` | OK：9631 keys，两语言一致，静态引用可解析，无硬编码 CJK |
| `python3 scripts/check-file-size.py` / `check-file-naming.py` / `test-check-file-naming.py` / `check-architecture.py` / `check-command-docs.py` / `check-tauri-capabilities.py` / `check-fixture-manifest.py` / `check-workflows.py` | 全部 OK（6369 code files ≤1000 行；42 packages；0 command-docs mismatch） |
| `git diff --check` | 通过 |

边界：见各 lane 报告；子智能体未运行构建/测试（按要求），验证均由 lead 执行；全量测试前清空旧测试可执行文件以控制磁盘，最终约 194 GB used / 76 GB free。

## 120. 第一百一十七轮（2026-12-22，worktree 4 实现 lane，最多 4 并发）：XREF Attach 源单位读取、DesignCenter Redefine、VISRETAIN 行为、剩余对话框文案清理

- **XREF Attach 源文件信息（Rust+TS，无 minor）**：新增共享 host read `cad_xref_attach_info`（`kind: "xrefAttachInfo"`，参数 path/pathType；响应 `readOnly/path/pathType/resolvedPath/foundIn/savedPath/format/sourceUnit/hostUnit/factor/factorKnown`），经 `HostResources::xref_options` 同一文件源/路径策略（`check_xref_path`、64 MiB/tree budget）只读源 DWG/DXF header 的 `$INSUNITS` 并与当前文档单位计算 factor（未知单位 factor=null/factorKnown=false，不猜；None 不读文件/不解析）；稳定拒绝 `xref.attach_info_*` 与无文件源 `unsupported-runtime: xrefAttachInfo`；connector 抽出共享路径解析与单位上下文映射。UI：新增 `references/xref-attach-info.ts` + `XrefAttachDialog` 去抖读取/序列/只读状态；Block Unit 的 Unit/Factor 显示真实值（unknown/旧 host/读取中禁用或占位，不猜），Found in/Saved path 优先 host 真实解析（回退现有词法）；顶行改官方 Name + Browse…（沿用 pick_file，保留 Saved path 可编辑输入路径），删除独立 Path 行；Preview 仍诚实占位、不做缩略图；i18n +2/-2。
- **DesignCenter Redefine（Rust+TS，无 minor，首片块重定义）**：`ADCINSERT <path> <kind> <name> [REDEFINE]`（保持引号感知/3 token Insert 兼容，新增可选末尾 REDEFINE；payload `redefine: bool`；无新 command id）；新 `crates/cad-app/src/design_center_redefine.rs` 复用 connector 提取器：目标块必须存在（否则 `adcinsert.block_missing` 零写）、动态/匿名/xref 目标拒绝、保留目标 BlockId/名称/现有 INSERT 引用，旧成员删除、新成员新建 EntityId 并装入目标块空间，base point 取源定义，层/线型/文字/尺寸样式/嵌套块 id 重映射；嵌套块本地不存在则复制、同名冲突拒绝 `adcinsert.block_exists`；依赖层/线型/样式沿用同名复用规则；候选 DB 一次 combined write、一次 revision/ChangeScope/一步 undo（redo 恢复），保存重开块与成员保留。UI `tools/design-center.ts` 新增 `designCenterRedefineCommand` 与 `cad_status.blocks` 同名块判断（缺失/畸形返回未知保守禁用）；`DesignCenterPanel` 顶部与块行 Redefine 真实按钮，仅在内容就绪+选中块+当前图确认同名块+canCommand 时启用，`target_unknown`/`target_missing` 短中性原因；成功以 host `blocks` 成员数变化确认，失败显示 host 原话；Search/Favorites 仍 disabled；Insert 语义/round50 文案保持；i18n +9 key。
- **VISRETAIN 行为消费（Rust，无 minor）**：attach/reload（含 `-XREF PATH`）读取会话 `visretain` 传入 `XrefAttachJob`/`XrefMergeJob`，open-time splice 读宿主 `$VISRETAIN`；`VISRETAIN=1` 保留宿主 xref 依赖层行/属性/LayerId（并对复用 emit `import.xref_layer_collision` 与 runtime 对齐），新源层新增；`VISRETAIN=0` 原地用源层可见性与完整 LayerAttributes 覆盖宿主 xref 依赖层（保留 LayerId/名称/实体与视口引用），`import.xref_layer_replaced`；非 xref 同名宿主层两种模式均不覆盖（open-time 诊断 collision，runtime 稳定拒绝）；源中不再出现的旧 xref 层：仍被引用则保留并报 `xref.layer_stale_retained`，无引用则清理并报 `xref.layer_stale_removed`；每次 reload/attach 仍单事务/单 revision/单 undo；更新 `system_variables.desc.visretain` 中英文为“随图形保存，在附着或重载外部参照时生效”。**边界**：XREFOVERRIDE/LAYEREVAL/LAYERNOTIFY 仍未消费；锁定 xref 层 reload 仍整体拒绝；嵌套文件自身首次导入单位/设置不额外传递宿主值。
- **剩余对话框文案清理（TS/i18n）**：QuickCalc（Variables 面板去 pending 长正文，几何函数/organize/retrieve 短中性）；Materials Browser/Editor（删除 scope_note/browser.hint/builtin_note 三段正文，PBR/预览短中性，保留真实材质/内置色块/命令）；Insert Table（去 pending.note 正文与悬空 aria-describedby）；Find/Replace（去两条正文 note，选项短中性）；System Variables（Saved In 只显示实际 Drawing/Session 分类，去 reference 后缀/Initial reference 注；52 个 `system_variables.desc.*` 清除 reference implementation/this build/host/registry/未建模 说法，按实际持久化行为写用户语义；`hint`/`monitor_note`/`reference_note` 短中性）；删除 4 个旧 key（materials.scope_note、materials.browser.hint、materials.browser.builtin_note、insert_table_dialog.pending.note），无新增 key。
- **i18n**：9631 → **9636** key（净 +5），两语言一致。**FORMAT_MINOR 保持 76**（本轮无新持久格式/行 key）。
- **边界**：本轮无新截图/真实渲染/像素/真机验收；全部为源码/纯函数/契约/合成 fixture。XREF Preview 仍无缩略图；源单位 host read 为同步有界解析（64MiB/tree budget，owner 线程，无进度 UI）；DesignCenter Redefine 不支持动态块/非 BLOCK 类别/多文档/缩略图，嵌套同名块按拒绝冲突处理，目标 base point 仅更新块元数据不重写既有 INSERT 变换；VISRETAIN 只消费图层属性保留/重载，XREFOVERRIDE/LAYEREVAL/LAYERNOTIFY 仍未消费；命令补全 hint 中仍有 `NOT IMPLEMENTED` 等全域文案与 Rust 侧 `absent` 原因未在本轮清理。

### 第一百一十七轮验证（已运行）

| 命令 / 工具 | 结果 |
|---|---|
| `cargo check --workspace --all-targets --locked` | **EXIT 0**（修复 visretain/ ui-core 测试编译错误后通过） |
| `cargo test --workspace --locked --no-fail-fast -- --test-threads=1` | **EXIT 0：248 个 test result ok，12311 passed / 0 failed** |
| `(cd apps/desktop-ui && npx tsc --noEmit && npm test)` | TSC 0；**3879 passed / 0 failed**（修复 XrefAttachDialog helper 导入与 compile 问题） |
| `cargo clippy --workspace --exclude app-android --exclude app-web --all-targets --locked -- -D warnings` | **EXIT 0** |
| `cargo check --workspace --lib --target wasm32-unknown-unknown --locked` | **EXIT 0**（仅 app-web 既有 dead_code warning） |
| `cargo check -p app-web --target wasm32-unknown-unknown --locked` | **EXIT 0** |
| `cargo fmt --all -- --check` | 通过 |
| `python3 scripts/check-i18n.py` | OK：9636 keys，两语言一致，静态引用可解析，无硬编码 CJK |
| `python3 scripts/check-file-size.py` / `check-file-naming.py` / `test-check-file-naming.py` / `check-architecture.py` / `check-command-docs.py` / `check-tauri-capabilities.py` / `check-fixture-manifest.py` / `check-workflows.py` | 全部 OK（6380 code files ≤1000 行；42 packages；0 command-docs mismatch） |
| `git diff --check` | 通过 |

边界：见各 lane 报告；子智能体未运行构建/测试（按要求），验证均由 lead 执行；全量测试前清空旧测试可执行文件以控制磁盘，最终约 193 GB used / 78 GB free。

## 122. 第一百二十轮（2026-12-22，worktree 4 实现 lane，最多 4 并发）：DesignCenter 非块 Insert、XREF 线框预览、XREFOVERRIDE 行为、Start Pinned

- **DesignCenter 非块 Insert（Rust+TS，无 minor）**：`ADCINSERT <path> <kind> <name>` 现支持 `LAYER`、`LINETYPE`、`STYLE`（文字样式；`TEXTSTYLE`/`TEXT_STYLE` 别名、大小写不敏感、trim）；BLOCK Insert/Redefine 保持。非 BLOCK + REDEFINE 稳定 `adcinsert.redefine_unsupported` 零写；DIMSTYLE 等其它 kind `adcinsert.kind_unsupported`。源提取新 `design_center_definition.rs`：层行+属性与其 linetype 依赖（本地同名复用并报 `adcinsert.dependency_reused`；本地无则从源复制；两端均无 `adcinsert.dependency_missing` 零写；Continuous/ByLayer/ByBlock 隐式默认不复制；xref-dependent 层 `adcinsert.definition_unsupported`）；线型完整模式行；文字样式 Style/StyleAttributes（字体名 token，不复制字体文件/嵌入资源）。本地同名选中项 `adcinsert.item_exists` 零写；源缺失 `adcinsert.definition_missing`。新 `crates/cad-app/src/design_center_definition.rs` 合并/分配 id/combined write：一次 revision、一个 ChangeSet、一步 undo/redo、保存重开保留。UI 新 `DesignCenterDefinitionSections.tsx` 承接 Layers/Linetypes/Text Styles/Dim Styles 区块；非块行选择+顶部/行内 Insert 真实启用（Dim Styles disabled 短中性），命令 `ADCINSERT "<path>" LAYER|LINETYPE|STYLE "<name>"`；失败显示 host 原话，无本地同名前置禁用。i18n +8 key。
- **XREF Attach 真实几何线框预览（Rust+TS/CSS，无 minor）**：`xrefAttachInfo` 增可选 `preview`：`{entityCount, segmentCount, truncated, bounds:[minX,minY,maxX,maxY], paths:[{closed, points:[[x,y]...]}]}`；bounds 为真实世界坐标，点归一化 0..1（X 左→右、Y 上→下 CAD up，TS 渲染时翻转），数值 6 位小数；路径 ≤256、点总数 ≤4096，达到 cap 置 `truncated`；`pathType:none` 不读无预览，无几何/失败无预览。新 connector `xref/preview.rs` 做有界只读源导入（64MiB/tree、200k entity 上限），绘制 LINE、LWPOLYLINE/POLYLINE（含 bulge 真实弧采样）、CIRCLE、ARC、ELLIPSE 及模型空间 INSERT 展开（深度 16/环切割）；跳过 TEXT/POINT/HATCH/DIM/不可见/off/frozen 层/零长度；SPLINE 未采样、嵌套 XREF 不跟随。TS `references/xref-preview.ts` 纯 helper + 严格解析（畸形答案拒绝、旧 host 缺省 null）；`XrefAttachDialog` Preview 区渲染内联 `<svg>`（真实 paths、viewBox、preserveAspectRatio、role=img、currentColor），loading/no-preview/truncated 短中性，无 `<img>`/假缩略图；i18n +4/-2 key。预览是矢量线框，不是官方 raster 缩略图。
- **XREFOVERRIDE 行为消费（Rust，无 minor）**：核对官方 2024 Help（0 保留对象特性；1 外部参照对象的视觉属性视为 ByLayer；Saved in Drawing，初始 0；仅 DWG xref）。新 `crates/cad-db/src/xref_override.rs` 纯函数：enabled 时把 xref 成员实体显示属性 color→ByLayer、linetype→ByLayer、lineweight→ByLayer、transparency→ByLayer；保留图层归属/几何/ID/draw_order/linetype_scale/clip/annotative/geometry_source/soften；plot style 实体级无字段不改；宿主实体与 xref 图层行不变。`XrefOptions` 增 `xref_override: bool`（默认 false，`nested()` 继承）；open-time splash 与 runtime `XrefMergeJob`/`XrefAttachJob` 共用 helper；cad-app attach/reload 从 `session.xrefoverride()` 经 `with_xref_override` 传入并覆盖嵌套加载；`SETVAR XREFOVERRIDE 0/1` 驱动。**限制**：acadrust 0.6.9 header 无 XREFOVERRIDE，open-time 生产路径 `xref_override=false`（splice 已可消费，未来 header 接线即生效）；切换变量不立即重写已合并成员，需 RELOAD/ATTACH。`system_variables.desc.xrefoverride` 中英更新。
- **Start 页面 Pinned 最近文件（Rust+TS，无 minor）**：`recentFiles` 行增 `pinned: bool`（旧缺省 false；存在但非 bool 按严格策略整表不可信返回空；写回显式 false/true；去重/上限/openedAt 顺序不变，重开已有行保留 pin 并移至队首）。新 host 命令 `cad_set_recent_pinned`（registry tauri_only host；参数 `{opaque, displayName, pinned}`，返回更新后的 `CadRecentFiles`；空 handle→`recent.invalid_payload`，未知目标→`recent.unknown` 零写；无 seam/dom-canvas/未启动会话→`unsupported-runtime: cad_set_recent_pinned`）；5 个平台 host seam 接线；Web adapter 显式拒绝；`registered_commands.txt` 更新。Host 只改标记不改顺序/时间戳；写失败回滚并返回 `settings.not_persisted`。TS `RecentFileEntry.pinned`（旧 host 缺省 false、非 bool 拒）、`sortRecentEntries`（pinned 在前稳定）、`StartPanel` Recent 表新增 **Pinned** 列（Name/File Type/Last Opened/Pinned，真实按钮 aria-label/aria-pressed、无乐观翻转、失败 role=alert 原话）；i18n +4 key（`start.column_pinned`/`pin`/`unpin`/`recent_pin_failed`）。
- **i18n**：9679 → **9693** key（净 +14），两语言一致。**FORMAT_MINOR 保持 76**（本轮无新持久格式/行 key）。
- **边界**：无本构建截图、真实渲染、像素/真机验收。DesignCenter 不支持 DIMSTYLE、非块 REDEFINE、字体资源复制、UI 本地同名前置禁用；DXF 导入路径不落 StyleAttributes（DB 级测试覆盖）；Continuous 直接插入且本地缺行拒绝。XREF 预览为矢量线框（非 raster 缩略图）；SPLINE/嵌套 XREF 不绘制；DWG 仅合成 fixture，真实 vendor DWG NOT VERIFIED；源文件解析两次（header 单位 + preview import）。XREFOVERRIDE open-time 生产值暂 false、切换不即时重写已合并成员、underlay 不经过、嵌套继承宿主布尔。Start Pinned 旧 host 无 capability 预判，缺命令时按钮仍显示真实错误；Web 不显示行/按钮。

### 第一百二十轮验证（已运行）

| 命令 / 工具 | 结果 |
|---|---|
| `cargo check --workspace --all-targets --locked` | **EXIT 0**（修复 dc-kinds linetype 借用冲突后通过） |
| `cargo test --workspace --locked --no-fail-fast -- --test-threads=1` | **EXIT 0：248 个 test result ok，12389 passed / 0 failed** |
| `(cd apps/desktop-ui && npx tsc --noEmit && npm test)` | TSC 0；**3911 passed / 0 failed**（修复 xref preview 测试 async/舍入/类名断言） |
| `cargo clippy --workspace --exclude app-android --exclude app-web --all-targets --locked -- -D warnings` | **EXIT 0**（移除 dc-kinds 测试未使用 import） |
| `cargo check --workspace --lib --target wasm32-unknown-unknown --locked` | **EXIT 0**（仅 app-web 既有 dead_code warning） |
| `cargo check -p app-web --target wasm32-unknown-unknown --locked` | **EXIT 0** |
| `cargo fmt --all -- --check` | 通过 |
| `python3 scripts/check-i18n.py` | OK：9693 keys，两语言一致，静态引用可解析，无硬编码 CJK |
| `python3 scripts/check-file-size.py` / `check-file-naming.py` / `test-check-file-naming.py` / `check-architecture.py` / `check-command-docs.py` / `check-tauri-capabilities.py` / `check-fixture-manifest.py` / `check-workflows.py` | 全部 OK（6399 code files ≤1000 行；42 packages；0 command-docs mismatch） |
| `git diff --check` | 通过 |

边界：见各 lane 报告；子智能体未运行构建/测试（按要求），验证均由 lead 执行；全量测试前清空旧测试可执行文件以控制磁盘，最终约 193 GB used / 78 GB free。

## 121. 第一百一十九轮（2026-12-22，worktree 4 实现 lane，最多 4 并发）：Materials Browser/Editor、Plot area/预览、Find/InsertTable/QuickCalc、VISRETAINMODE

- **Materials Browser/Editor 官方版式（TS/CSS/i18n，无 minor）**：对照官方 r39/r40 截图（Browser 647×897、Editor 554×684）。Browser 改竖向调色板：左竖排标题、顶部搜索（真实过滤文档材质名/派生类型/内置名与类别）、库树显隐 toggle、`Document Materials: All` 行（动态真实筛选）、Name/Type/Category 列（Name 真实排序按钮 asc/desc；Type 真实派生 Flat/Textured；Category 无模型显示 `—`+短 title）、文档材质列表保留选择/删除确认/错误原话与 MATERIAL/PAINT 命令、库区仅展示真实 Built-in palette（不伪造 Autodesk Library/Favorites；分类由真实透明度派生 Opaque/Transparent，点击联动）、真实 12 个内置材质 CSS 球体网格（存储 sRGB+transparency 的 radial-gradient，无图片/假纹理）、底部真实 Create/Duplicate/Edit/Apply/Delete 图标动作；Manage library/New library/List view disabled 短中性。Editor 改竖向 palette：Appearance/Information 真实页签、顶部真实颜色/透明度球体预览、Generic（Color 真实编辑、Texture 真实文档纹理键下拉、Color by Object/Image/Fade/Glossiness/Highlights 无模型 disabled 短中性）、后续折叠段 Reflectivity(disabled)/Transparency(真实 0..1)/Cutouts/Self Illumination/Bump/Tint(disabled) 按官方顺序；Information 真实 Name 编辑与颜色/透明度/贴图回显，Description/Keywords 等 pending disabled；保留提交/校验/重读 cad_materials/失败保留/作用域短注。i18n +23 / -2 key。
- **Plot area + 可打印预览（Rust+TS，无新 minor；复用已有 plot_type/margins）**：`PAGESETUP`/`-PAGESETUP` 增可选尾参数 `AREA <display|extents|limits|view|window|layout>`（大小写不敏感、末尾唯一；非法/缺值/重复/非尾 → `pagesetup.invalid_area` 零写；旧语法兼容）；`LayoutPayload::PageSetup` 增 `plot_type: Option<PlotType>`；带 AREA 写该值，不带保留已有 plot_type（新记录默认 Layout），保留已有 margins（不再被 authored 重置）、device/style 与清绑定语义；SAVE/APPLY/MODIFY 保留/传播 plot_type 与 margins（补测试）。状态 `CadLayoutPaperStatus` 增可选 `plotType`（display/extents/limits/view/window/layout）与 `margins{left,top,right,bottom}`（旧 host 缺省兼容、严格解析）；TS 新 `cad/plot-area.ts` + `plot-dialog.ts` model `plotType/printableInset` + `PlotPlotAreaSection` 真实下拉（启用 Display/Extents/Limits/Layout；View/Window disabled 短中性；Model/named MODIFY/旧 host 禁用并显示真实存储值）；PlotDialog/PageSetupDialog layout/new 的 PAGESETUP 命令在 area 变化时追加 `AREA <kind>`（未变不追加；`page-setup.ts` 保持 1000 行未改；新 `commands/page-setup-argument.ts` 承接本地准入）；纸张预览将真实 margins 作为 printableInset 绘制红色可打印边界（零/无/非法 margins 不画）。i18n +4 key。
- **Find/Replace、Insert Table、QuickCalc 官方版式（TS/CSS/i18n，无 minor；新抓官方图 r53-*）**：新增官方截图 `r53-find-replace-dialog.png`(617×417)、`r53-insert-table-dialog.png`(695×479)、`r53-quickcalc-dialog.png`(558×754)/`r53-quickcalc-toolbar.png`(200×26) 与 `NOTES-R53-SMALL-DIALOGS.md`。Find/Replace 改官方两列：左 Find what/Replace with，右 Find where(+Select Objects) 与 List results，按钮 Replace/Replace All/Find/Done/Help，底部 Search Options(8)+Text Types(6) 两栏；保留真实 FIND/FIND … => …/FINDMATCH/FINDINCLUDE 驱动与错误；Find where 仅显示 Entire drawing 且 disabled；其余未建模项 disabled 短 title；去命令预览与长 hint。Insert Table 宽 695 官方两列：左 Table style/Insert options/Preview，右 Insertion behavior/Column & row settings/Set cell styles，底部 OK/Cancel/Help；保留真实 Columns/Column width/Data rows/Row height/插入点 X/Y/预览开关与校验提交；未建模项（table style 下拉/新建、data link、Specify window、cell styles、Help）disabled 中性。QuickCalc 改 280×720 单宽 palette：官方工具栏顺序 Clear/Clear History/Paste value to command line/Get Coordinates/Distance/Angle/Two Lines/Help（几何工具与 Help disabled），History 上/Input 下，Basic Calculator Mode 与 Number Pad(5×6)/Scientific(5×3)/Units Conversion/Variables 四可折叠面板；新增真实 `MS` memory store、`x³`、`Paste value to command line`；Organize/Retrieve 图标 disabled 中性；PENDING_SAMPLE_VARIABLES 对齐官方。保留 round50/51 文案清理。
- **VISRETAINMODE 系统变量与逐属性重载（Rust+TS，无 minor）**：核对官方 AutoCAD 2024 Help（VISRETAINMODE 为 Bitcode、Saved in Registry、Initial 0、0..=2047；11 位：On/Off 1、Freeze/Thaw 2、Lock/Unlock 4、Plot 8、Color 16、Linetype 32、Lineweight 64、Transparency 128、Plot style 256、New VP Freeze 512、Description 1024；VISRETAIN=1 时置位属性从源同步，VISRETAIN=0 时变量不生效全量重载）。实现 root pref `visRetainMode`（ROOT_PREFERENCE_KEYS 18→19，严格 0..=2047，写失败回滚，clear 恢复 0）、SessionState u16、`MODELLED_SYSTEM_VARIABLES` 52→53 尾部 `VISRETAINMODE`、`MODELLED_VARIABLES`、SETVAR/SYSVDLG 读写（Viewer 拒绝、非法零写）、状态投影与描述；新 `crates/cad-db/src/xref_visretain_mode.rs` 位常量/严格解析/`merge_xref_layer_attributes`（置位属性取源、其余保留宿主，xref_dependent 恒 true；On/Off 或 Freeze/Thaw 影响 `Layer.visible`；Description 无字段无行为），open-time splice 与 runtime merge/reload/attach 共用（XrefOptions/XrefMergeJob/XrefAttachJob 传 `visretain_mode`），保留 LayerId/名称/实体/视口引用、新源层新增、非 xref 同名层不覆盖、锁定/stale 保持 round51 语义、单事务/一步 undo；新诊断 `import.xref_layer_reloaded`（mode 0 仍 collision；VISRETAIN=0 仍 replaced）。Layer Settings 对话框启用 “Xref layer properties to reload (except overrides)” 10 个真实 checkbox（Description disabled 短中性）+ 组复选框，按 status 读值写 bitmask，OK 经固定顺序命令发 `SETVAR VISRETAINMODE <mask>`；VISRETAIN=Don't retain 时该组禁用并有短提示（草稿保留）；旧 host 缺行 disabled 不造默认。系统变量元数据 + 描述；i18n +2 key。
- **i18n**：9636 → **9679** key（净 +43），两语言一致。**FORMAT_MINOR 保持 76**（本轮无新持久格式/行 key）。
- **边界**：本轮无本构建截图/真实渲染/像素 diff；官方图仅作版式参考（Help 内嵌图）。Materials 仅真实 Built-in palette（12 项）与 CSS 球体，无 Autodesk Library/Favorites/库管理、无纹理缩略图/PBR 可编辑段（对应 disabled）；Plot View/Window 仅存储不可选、named MODIFY 不支持 AREA、预览按未旋转纸尺寸且 paperUnits 未进状态（英寸/像素 inset 比例未验证）；Insert Table 保留官方没有的插入点 X/Y 字段与网格预览；QuickCalc palette 280px（官方约 264px）且无左侧竖排标签/单位返回输入框图标；Find where 仅 Entire drawing 且禁用。VISRETAINMODE 的 “except overrides” 逐属性 override 跟踪未建模（XREFOVERRIDE 仍仅存储）：置位即从源重载该属性；Description 位 1024 接受但无字段/无行为；旧图 2018.1 前例外不适用。

### 第一百一十九轮验证（已运行）

| 命令 / 工具 | 结果 |
|---|---|
| `cargo check --workspace --all-targets --locked` | **EXIT 0**（修复 plot-area/visretain_mode 测试编译错误后通过） |
| `cargo test --workspace --locked --no-fail-fast -- --test-threads=1` | **EXIT 0：248 个 test result ok，12335 passed / 0 failed** |
| `(cd apps/desktop-ui && npx tsc --noEmit && npm test)` | TSC 0；**3894 passed / 0 failed**（修复材料/QuickCalc/Find/Insert 合并后测试断言与注释） |
| `cargo clippy --workspace --exclude app-android --exclude app-web --all-targets --locked -- -D warnings` | **EXIT 0**（修复 explicit_auto_deref/needless_return） |
| `cargo check --workspace --lib --target wasm32-unknown-unknown --locked` | **EXIT 0**（仅 app-web 既有 dead_code warning） |
| `cargo check -p app-web --target wasm32-unknown-unknown --locked` | **EXIT 0** |
| `cargo fmt --all -- --check` | 通过 |
| `python3 scripts/check-i18n.py` | OK：9679 keys，两语言一致，静态引用可解析，无硬编码 CJK |
| `python3 scripts/check-file-size.py` / `check-file-naming.py` / `test-check-file-naming.py` / `check-architecture.py` / `check-command-docs.py` / `check-tauri-capabilities.py` / `check-fixture-manifest.py` / `check-workflows.py` | 全部 OK（6386 code files ≤1000 行；42 packages；0 command-docs mismatch） |
| `git diff --check` | 通过 |

边界：见各 lane 报告；子智能体未运行构建/测试（按要求），验证均由 lead 执行；全量测试前清空旧测试可执行文件以控制磁盘，最终约 193 GB used / 78 GB free。
