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
