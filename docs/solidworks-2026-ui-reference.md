# SolidWorks 2026 官方界面参考包（内部）

> **内部参考文档，不是用户可见文案。** 本文允许出现参考产品名；这些名称与官方英文
> 标签只用于记录界面结构，不得复制到 UI 文案、landing、发行说明或 README。
> 本 lane 只新增文档与参考图，未修改应用源码、测试或依赖，未运行构建/测试。

## 1. 来源与采集

- 来源：`https://help.solidworks.com/2026/english/SolidWorks/sldworks/`（2026 英文帮助）。
- 采集日期：2026-12-25（Asia/Shanghai）。
- 采集方法：用
  `curl -L --max-time 25 -A 'Mozilla/5.0 (X11; Linux x86_64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0 Safari/537.36'`
  抓取帮助页；页面 `__NEXT_DATA__` 的 `props.pageProps.helpContentData.helpText` 是正文
  HTML，图片 `src` 是相对文件名（如 `tuq1753817643191.image`），实际 URL 为
  `https://help.solidworks.com/2026/english/SolidWorks/sldworks/<name>.image`。
- 仓库只保留官方图片原始字节 + `docs/reference/solidworks-2026/manifest.json` +
  本摘录/分析；**没有**把帮助页 HTML 存进仓库。图片没有重新编码或裁剪。
- 图片完整来源（本地路径、原始 URL、帮助页 URL、日期、尺寸、SHA-256）见
  `docs/reference/solidworks-2026/manifest.json`。

### 1.1 收录的官方图片（12 张）

| 本地文件 | 帮助页 | 官方图说明 |
|---|---|---|
| `docs/reference/solidworks-2026/ui-overview.png` | `c_user_interface_overview.htm` | UI Overview 主图（421×512；含蓝色编号标注） |
| `docs/reference/solidworks-2026/ui-overview-taskpane-search.png` | `c_user_interface_overview.htm` | Task Pane / Search / Help 图（790×387） |
| `docs/reference/solidworks-2026/commandmanager-features-sketch-tabs.png` | `c_commandmanager.htm` | 零件 CommandManager（Features / Sketch 页签在下方，499×113） |
| `docs/reference/solidworks-2026/commandmanager-assembly-predictor.png` | `c_commandmanager.htm` | 装配 CommandManager（含 Command Predictor (Beta)、SOLIDWORKS Add-Ins，678×212） |
| `docs/reference/solidworks-2026/menu-bar-quick-access-tools.png` | `c_menu_bar.htm` | Menu Bar 的 Quick Access Tools 行（485×42） |
| `docs/reference/solidworks-2026/help-menu.png` | `c_menu_bar.htm` | Menu Bar 的 Help 菜单（302×456） |
| `docs/reference/solidworks-2026/featuremanager-design-tree.png` | `c_featuremanager_design_tree.htm` | FeatureManager Design Tree（779×678） |
| `docs/reference/solidworks-2026/featuremanager-filter.png` | `t_filtering_the_featuremanager_design_tree.htm` | FeatureManager 过滤框（591×359） |
| `docs/reference/solidworks-2026/propertymanager-boss-extrude.png` | `r_pm_overview.htm` | PropertyManager（Boss-Extrude，238×427） |
| `docs/reference/solidworks-2026/configurationmanager.png` | `r_ConfigurationManager_configurations.htm` | ConfigurationManager（445×359） |
| `docs/reference/solidworks-2026/heads-up-view-toolbar.png` | `c_heads_up_view_toolbar.htm` | Heads-up View Toolbar（373×20） |
| `docs/reference/solidworks-2026/selection-breadcrumbs.png` | `c_selection_breadcrumbs.htm` | Selection Breadcrumbs（442×396） |

所有 12 张图都用多模态能力直接查看过原图；下面的结构判断以看图 + 像素测量为准，官方
文字只补充行为说明。`ui-overview.png` 里的蓝色编号圆圈/边框是官方插图自身的标注
（采样色 `#005686`），不是应用 UI 的主题色。

### 1.2 另读取但未收图的官方页

- `https://help.solidworks.com/2026/english/SolidWorks/acadhelp/c_moving2d3d_screen_layout.htm`
  （Screen Layout）：正文可用，**页面没有图片**。正文列出的元素顺序是：Task Pane、
  Standard toolbar（New/Open/Save 等）、Heads-up View toolbar、Menu Bar、FeatureManager
  design tree panel；零件文档另有 CommandManager（Features + Sketch）和参考三元轴；
  装配为 Assemblies + Sketch；工程图为 Drawings + Sketch + Annotations。
- `c_task_pane.htm`、`c_toolbars.htm`、`c_graphics_area_solidworks.htm`、`c_search.htm`：
  只读了正文，未收图（避免超过 12 张）。
- 未采集：帮助站其他语言、其它年份、整页 HTML、20×20 级别的小图标、3DEXPERIENCE 专属页。

## 2. 从 2026 UI Overview 实测的整体布局

`ui-overview.png` 是 421×512 的官方插图。坐标原点在左上角，x 向右、y 向下；测量值来自
PIL 像素采样，**同时已直接看图确认**（图中标注编号 1–9）。

### 2.1 自上而下顺序（像素带）

| 顺序 | 区域 | y 范围（像素） | 高度 | x 范围 | 说明 |
|---|---|---|---|---|---|
| 1 | Menu Bar | 0–34 | 35 | 0–420 | logo + `File Edit View Insert Tools Window`；分隔线在 y=35（`#c0c0c0`） |
| 2 | Quick Access Tools / 标准工具行（图例编号 2“Toolbars”） | 36–66 | 31 | 0–420 | 一排图标（home/new/open/save/print/…）；上下边线 y=35 / 67 |
| 3 | CommandManager 工具按钮区 | 68–148 | 81 | 0–420 | 大按钮 + 文字（Extruded Boss/Base、Revolved Boss/Base、Swept Boss/Base…）；上边线 y=67 |
| 4 | **CommandManager 选项卡带** | 149–171 | 23 | 0–420 | **位于按钮区下方**；上边线 149、下边线 171（`#838383`），中间为 `#d4d4d4` 底的页签 |
| 5 | 管理器窗格分隔/拖拽带 | 172–197 | 26 | 0–183 | 像素中可见 y=178、193 两条浅灰线；`featuremanager-design-tree.png` 同一结构位置可见小圆形拖拽点（官方 PropertyManager 文字称水平 split bar） |
| 6 | 左侧管理器图标页签 | 198–223 | 26 | 0–183 | FeatureManager / PropertyManager / ConfigurationManager 图标页签 + `…` 溢出 + `>` 箭头；选中页签底 `#f7f7f7`，未选 `#d4d4d4` |
| 7 | FeatureManager 过滤框 | 224–249 | 26 | 0–183 | 漏斗图标在 x≈14–38、y≈227–243；输入区为空；框底/树框顶在 y=250 |
| 8 | FeatureManager Design Tree | 250–511 | 262 | 0–183 | 根行 `Pressure Plate (Default) <…`，随后 `History`、`Sensors`、`Annotations`、`Solid Bodies(1)`、`Material <not specified>`、`Front/Top/Right Plane`、`Origin`、`Boss-Extrude1/2`… |
| — | 图形区 | 172–511 | 340 | 185–420 | 浅灰渐变，顶部左上有选择面包屑（`Fillet4` 高亮）；左侧与树之间 1px 分隔线在 x=184（`#838383`） |

顺序结论：**Menu Bar → Quick Access/工具行 → CommandManager 按钮区 → CommandManager
选项卡（在下方）→ 管理器窗格 → 过滤器 → 设计树**。图形区从 CommandManager 页签带的
下边缘（y=172）开始，与左侧管理器并排。

### 2.2 CommandManager 页签的横向几何

在 y=150–167 的页签底色上，纵向分隔线位于 x=62、118、175、235、342。可见顺序与宽度：

| 页签 | x 范围 | 宽度 | 说明 |
|---|---|---|---|
| Features | 0–61 | 62 | 活动页签，底 `#f7f7f7`，与上方按钮区连成一体 |
| Sketch | 62–117 | 56 | 未选，底 `#d4d4d4` |
| Markup | 118–174 | 57 | 未选 |
| Evaluate | 175–234 | 60 | 未选 |
| MBD Dimensions | 235–341 | 107 | 未选 |
| Lifecycle and … | 342–420 | 79（右侧被截断） | 只可见 `Lifecycle and`，**完整名称不可见，不能臆造** |

同一张图在 421px 宽处把最后一个页签截断；这是插图尺寸导致的，不能据此推断官方只有这些
页签。官方 `c_commandmanager.htm` 明确说页签集合随文档类型变化、可显示/隐藏。

### 2.3 颜色采样（可复现）

| 语义 | 采样点 | 值 |
|---|---|---|
| 菜单栏背景 | (100, 2) | `#f7f7f7` |
| 工具行背景 | (300, 45) | `#f7f7f7` |
| CommandManager 背景 | (300, 90) | `#f7f7f7` |
| 工具行上/下分隔线 | (300, 35) | `#c0c0c0` |
| 页签带未选底色 | (100, 160) | `#d4d4d4` |
| 活动页签底色 | (30, 160) | `#f7f7f7` |
| 页签边线 / 面板分隔线 | (100, 149) / (184, 300) | `#838383` |
| 树背景 | (20, 300) | `#f7f7f7` |
| 过滤输入区背景 | (100, 235) | `#f7f7f7` |
| 过滤框上边线 | (100, 224) | `#c5c5c5` |
| 图形区左上 | (190, 175) | `#d5d5d5` |
| 图形区右下 | (415, 505) | `#e2e2e2` |
| 面包屑选中块背景 | (300, 210) | `#b7cede` |
| 面包屑前序块背景 | (240, 210) | `#e9e9e9` |
| 官方标注蓝（非 UI 主题） | 多个标注边框 | `#005686` |

一键复现（在本仓库根目录执行）：

```python
from PIL import Image
im = Image.open("docs/reference/solidworks-2026/ui-overview.png").convert("RGB")
assert im.size == (421, 512)
assert im.getpixel((300, 35)) == (192, 192, 192)   # #c0c0c0
assert im.getpixel((100, 160)) == (212, 212, 212)  # #d4d4d4
assert im.getpixel((30, 160)) == (247, 247, 247)   # #f7f7f7
assert im.getpixel((100, 235)) == (247, 247, 247)  # filter field
assert im.getpixel((415, 505)) == (226, 226, 226)  # #e2e2e2
print("ok")
```

CommandManager 插图 `commandmanager-features-sketch-tabs.png`（499×113）同样实测到页签带
位于底部：y=90 为页签上边线，y=91–112 为页签内容；装配图
`commandmanager-assembly-predictor.png`（678×212）的页签带在 y=115–137，管理器页签行从
y=163 开始。两张图都对“页签在按钮下方”给了独立证据。

### 2.4 Selection Breadcrumbs（主图与单页图）

- 主图中测得蓝色调像素包围盒为 x=200–349、y=182–216（150×35），位于图形区左上；
  看图可见内容为 **零件图标 → 体图标 → `Fillet4`**（`Fillet4` 为蓝色高亮块）。
- `selection-breadcrumbs.png`（442×396）里可见两根面包屑：零件（`basic blade shape` /
  `top blade profile`）与装配（含配合）。与官方文字“图形区左上角”一致。
- 官方文字（`c_selection_breadcrumbs.htm`）：默认启用；在图形区选中实体或选中树节点时
  出现；打开 PropertyManager、选中注释/尺寸、或同时选中多个实体时不出现；点击图形区空白
  或按 Esc 移除；可在 `Tools > Options > System Options > Display` 关闭
  `Show breadcrumbs on selection`；可启用 `Show breadcrumbs at mouse pointer`；按 `D` 把
  面包屑/确认角移到指针处。

## 3. CommandManager 的官方面板行为

以下来自 `c_commandmanager.htm` 正文（官方文字），不是应用实测：

- **上下文相关**：`The CommandManager is a context-sensitive toolbar that dynamically updates
  based on the toolbar you want to access.` 默认内嵌该文档类型对应的工具条。
- **页签在下方**：`When you click a tab below the CommandManager, it updates to show that
  toolbar.`；按 `Ctrl+Page Up` / `Ctrl+Page Down` 在页签间滚动。
- **大按钮 + 文字**：右键 CommandManager 勾选/清除 `Use Large Buttons with Text`；也可在
  `Tools > Customize > Toolbars` 设置。零件图里 Extruded Boss/Base 等即此显示方式。
- **启用/展开**：打开文档时默认启用并展开；重新启用：`Tools > Customize > Toolbars >
  Enable CommandManager`，或右键窗口边框勾选 `Enable CommandManager`。
- **浮动**：拖动 CommandManager 的页签，会成为独立浮动窗口，可在窗口内/外移动。
- **停靠**：拖动浮动窗到停靠图标（Dock above / Dock left / Dock right）；双击浮动
  CommandManager 回到上次停靠位置。
- **自定义页签**：右键页签 → `Customize` → 出现 `New Tab` → 右键 `Rename Tab` 输入名称。
- **添加按钮**：右键页签 → `Customize` → `Commands` 选类别 → 拖到页签；可混合多个类别。
- **按钮标签**：右键按钮可选 `Show Text`、`Text Below`（文字在按钮下方；清除后文字在旁）、
  `Begin a Group`、`Delete`。
- **显示/隐藏页签**：右键页签 → `Tabs` → 勾选/清除。
- **Command Predictor**：根据当前会话使用的工具预测下一步最相关工具；点击
  `Command Predictor` 页签后选工具，也可 `Search Commands`。装配插图中该页签带
  `(Beta)`，是插图中实际出现的官方标签。
- **SOLIDWORKS Add-Ins**：该页签加载/卸载已安装附加功能；某些版本才可用。

### 3.1 官方插图中观察到的页签顺序

- 零件（`ui-overview.png` / `commandmanager-features-sketch-tabs.png`）：
  **Features → Sketch → Markup → Evaluate → MBD Dimensions → Lifecycle and …（截断）**。
- 装配（`commandmanager-assembly-predictor.png`）：
  **Assembly → Layout → Sketch → Markup → Evaluate → SOLIDWORKS Add-Ins →
  Command Predictor (Beta)**。

这些顺序来自截图，官方正文没有给出全局固定顺序；文档明确说页签集合上下文相关。
`Lifecycle and …` 的完整名称、工程图/其他文档类型的顺序**未验证**。

## 4. 管理器、菜单、过滤与选择面包屑的官方职责

### 4.1 FeatureManager Design Tree

`c_featuremanager_design_tree.htm`：

- `The FeatureManager design tree on the left side of the SOLIDWORKS Design window provides an
  outline view of the active part, assembly, or drawing.` 它让用户看到模型/装配如何构建，
  或查看工程图中的图纸和视图。
- 选中图形区项目时树会展开并滚动到该项；在图形区点击但不选中任何项会恢复树的滚动状态。
- 树支持：折叠/展开、回滚棒、隐藏/显示项目、查找、文件夹/收藏夹、支持右键菜单、拖拽分组、
  在 History 文件夹中访问最近特征、搜索树文本。
- 设计树在左侧；与图形区之间有可拖动分隔；可分成多个面板（见 PropertyManager 的
  split bar 描述）。

### 4.2 设计树过滤

`t_filtering_the_featuremanager_design_tree.htm`：

- 过滤输入框在 FeatureManager 设计树顶部；输入关键字过滤要显示的项。
- 可按：特征类型、特征名、草图、文件夹、配合、标签（Tags 对 3DEXPERIENCE 用户不可用）。
- 装配过滤时还可选择是否过滤图形视图、是否过滤隐藏/抑制的零部件。
- 清空输入框恢复全部特征；示例：`extr` 匹配所有含 `extr` 的项，`sens` 匹配 Sensors 文件夹，
  `ske` 匹配草图。

### 4.3 PropertyManager

`r_pm_overview.htm`：

- 用于为许多命令指定属性和选项；位于图形区左侧面板的 PropertyManager 页签；选中实体或
  命令时打开；`Tools > Options > System Options > General` 可控制是否在其他情况下打开。
- 标题栏：特征图标和只读特征名（如 `Boss_Extrude1`）；按钮 OK（接受选择、执行命令并关闭）、
  Cancel（忽略选择并关闭）、Detailed Preview、Help、Keep Visible；向导有 Back / Next / Undo；
  Message 框提示下一步。
- Group Boxes 可展开/折叠；Selection Boxes 接受图形区/设计树选择，**激活时为粉色**；右键
  `Delete`/`Clear Selections`；框可拖拽拉长，右键 `Autosize` 或双击恢复；双列表可调整。
- 键盘：Tab 遍历控件；空格切换复选框/调用命令；方向键在选项组间移动。
- 点击标题栏显示浮动 FeatureManager 树；拖动分隔线调整 PropertyManager 宽度；水平
  split bar 可把左面板分成任意组合（PropertyManager、设计树、配置视图、第三方页签）；
  双击 split bar 或拖到顶部恢复单面板。
- 可浮动/停靠：拖标题栏浮动；拖动到停靠图标可停靠为左上页签、图形区左上、左下、右下；
  双击标题栏回到上次位置。

### 4.4 ConfigurationManager

`r_ConfigurationManager_configurations.htm`：

- 用配置视图创建、选择、查看零件/装配的多个配置；3DEXPERIENCE 模型使用
  `ConfigurationManager: CAD Family` 页签，其他模型使用 `ConfigurationManager` 页签；入口在
  Manager Pane 顶部的页签。
- 配置视图控制显示状态；可拆分视图（两个配置视图，或配置视图 + FeatureManager /
  PropertyManager）。
- 图标区分手动配置、设计表配置、带爆炸/派生状态的配置、数据是否完整等；有 Excel 设计表时
  出现 Design Table 图标；两个以上配置时出现 Configuration Table；配置发布器可生成
  PropertyManager。
- 右键配置 `Show Preview` 在 PropertyManager 中预览；右键顶层配置 `Tree Order` 可选
  Numeric / Literal / Manual (Drag and Drop) / History-Based / Design Table 排序。

### 4.5 Menu Bar、Quick Access、Heads-up、Task Pane

- `c_menu_bar.htm`：菜单栏包含 menus、一组 **Quick Access Tools**、Search、Help。
  Quick Access Tools 带下拉箭头（可展开 flyout），**不能关闭**，但可设置在 Menu Bar 或
  CommandManager 中显示；菜单可在悬停/点击 logo 时出现并固定；搜索可找文件/模型、命令、
  帮助、MySOLIDWORKS（3DEXPERIENCE 安装只能搜命令）；Help 选项随安装方式不同。
  Quick Access 图（`menu-bar-quick-access-tools.png`）把 logo 与图标行放同一行。
- `c_heads_up_view_toolbar.htm`：每个视口内的**透明工具条**，提供操纵视图的常用工具；自定义/
  相机视图出现在 View Orientation flyout；替代参考三元轴上的视图弹出菜单。可在
  `Tools > Customize > Toolbars` 勾选 `View (Heads-Up)`，或在
  `View > Toolbars > View (Heads-Up)` 显隐；可添加/重排/移除按钮。
- `r_task_pane.htm`：Task Pane 提供 SOLIDWORKS 资源、可复用设计元素库、拖到图纸的视图等；
  页签包括 SOLIDWORKS Resources、Design Library、File Explorer、View Palette、
  Appearances/Scenes/Decals、Custom Properties 等（部分仅 3DEXPERIENCE 可用）；可重排、
  显示、隐藏页签并设默认页签；从 Design Library 拖入图形区/从图形区或树拖入库（3DEXPERIENCE
  用户不可从图形区拖入库）。
- `c_heads_up_view_toolbar.htm` 无逐图标文字；`heads-up-view-toolbar.png` 实测为 373×20、约
  10 组图标，与当前 `headsup.ts` 的 9 项顺序不同（见 §5）。

## 5. 当前 mechanical 域与参考的差距清单（文件/类级别）

> 本节表格记录第 1 轮采集时的基线差距；后续轮次已落地 PropertyManager、
> Selection Breadcrumbs、Heads-up 分组、Task Pane 等，当前状态以各轮
> `docs/validation-mechanical-ui-*` 为准。个别行保留为历史基线，不代表今天仍未实现。

检查的是本分支工作树（`solidworks/r1-reference`，基于 `main`）的代码；本轮未改动这些文件。

| 参考要求（§2–§4） | 当前实现 | 差距与可执行下一步 |
|---|---|---|
| CommandManager 页签在工具按钮**下方** | `apps/desktop-ui/src/domains/ui/DomainRibbonBand.tsx` 先渲染 `.ribbon__tabs`（`role="tablist"`），后渲染 `.ribbon__band`；`apps/desktop-ui/src/style.css` 的 `.ribbon__tabs` 是带 `border-bottom` 的顶条 | **布局翻转**：先渲染工具区再渲染页签；页签条改为贴底，活动页签与上方工具区连通；按 2026 参考把未选底改为 `#d4d4d4`、活动 `#f7f7f7`，并去掉 AutoCAD 式顶部 accent（或只在非 mechanical/domain-ribbon 保留） |
| 页签随文档类型上下文变化 | `apps/desktop-ui/src/domains/mechanical/ribbon.ts` 的 `MECHANICAL_RIBBON_TABS` 是固定 8 项：`file`、`features`、`sketch`、`assembly`、`drawing`、`evaluate`、`view`、`options`；`DomainRibbonBand` 只用局部 `activeId` 选页签 | 把页签表按文档类型/能力派生（零件、装配、工程图三套），并补 `Markup`；`MBD Dimensions`、`Lifecycle`、`Layout`、`Add-Ins`、`Command Predictor` 当前没有对应真实命令，按 AGENTS 规则**不得**做成看似可点的假按钮：先建 `RibbonPendingItem`/页面级显式未支持，或等真实命令落地后再接 |
| File 在 Menu Bar，不在 CommandManager 页签 | `ribbon.ts` 把 `mechanical.file` 作为带 accent 的页签；`menu.ts` 已有 File 菜单 | 把 File 从 CommandManager 页签表移除（或仅保留 menu slot），与官方“File 在菜单栏”一致；确认既有测试 fixture `test/fixtures/mechanical-2024.json` 契约后再改 |
| Menu Bar 含 Quick Access Tools + Search + Help | `apps/desktop-ui/src/domains/mechanical/menu.ts` 有 File/Edit/View/Insert/Tools/Window/Help 菜单；`DomainMenuBar.tsx` 只渲染 `RibbonMenuBar`（菜单触发项） | 增加 Quick Access 工具行（用真实命令：home/new/open/save/print/undo/file properties/options…，按能力禁用）；Search 只有真实命令搜索存在时才做，不要假搜索框 |
| 左侧管理器页签（FeatureManager/PropertyManager/ConfigurationManager） | `apps/desktop-ui/src/domains/ui/DomainTray.tsx` 的 mechanical 分支已渲染 `sw-tray__tabs`，`managers` = tree / properties / configurations / mates / drawing / appearance；CSS 在 `style.css` 的 `.sw-tray__tabs`、`.sw-tray__tab`；i18n 标签 `mechanical.manager.feature/property/configuration` | 已有页签结构，但顺序/成员与参考不同（参考只列前三个管理器 + 溢出；装配/图纸/外观是否该占据管理器页签需决策）；页签高度 27px vs 参考 26px，可在 CSS 对齐；把 `…` 溢出和 `>` 折叠补上，移除/收纳额外的 mates/drawing/appearance 管理器（或改为对应上下文出现） |
| 管理器窗格上方 split bar / 拖拽带 | `DomainTray` 没有 split bar 元素；`style.css` 无 `.sw-tray__split` 之类规则 | 在页签上方加 26px 拖拽带（含小圆形 grip）；先做到视觉/可键盘访问，真实拆分行为需按现有布局模型评估，没做前不要在文案里声称可拆分 |
| FeatureManager 过滤框 | `apps/desktop-ui/src/domains/mechanical/MechanicalTree.tsx` 只在 JS 里按 `row.kind` 分组（`components/mates/sketches/features/weldments/cutlists/bodies`）；没有用户可见的过滤输入框；`tree.ts` 只有读取与解析 | 在树顶部加过滤输入（漏斗图标 + 可输入）；对 `parseMechanicalTreeAnswer` 的已投影行做客户端过滤（特征名/类型/草图/配合/标签），保留 `total`/`truncated` 语义；清空恢复；装配过滤选项需宿主能力，未接线前不要显示假开关 |
| 树根/目录结构 | 当前按 kind 分组渲染；参考是根模型 + History / Sensors / Annotations / Solid Bodies / Material / 基准面 / Origin / 特征 | 按参考结构重组视觉分组；数据没有的节点不要伪造，可用显式空/未支持行；`History`/`Annotations` 等若宿主无数据，先不加 |
| 选中图形区时树展开/滚动到选中项 | 未验证；`MechanicalTree` 有行选择到 `cad_select_entities` 的接线 | 补 UI 契约：根据 `cad_status.selection` 计算可见选中行并滚动；已有选择来源不需动内核 |
| PropertyManager 作为命令编辑面板（OK/Cancel/Preview/Keep Visible、选择框粉色、可折叠组） | `tray.ts` 的 `mechanical.properties` 是 `entityInfo` 只读属性体；特征编辑在 `MechanicalTreeToolbars.tsx` 的 `sw-tree__edit` 输入条（`FEATUREEDIT` 等真实命令）；`FeatureOpsPanel.tsx` 是独立托盘 | 视觉上补齐 PropertyManager shell：标题栏（特征名/图标只读）、OK/Cancel/Keep Visible 等按钮、分组可折叠；但只能用真实命令。`MechanicalTreeToolbars` 的编辑条可迁入 PM；没有命令的 Preview/Help 保持 pending/不可点 |
| ConfigurationManager 可激活/创建/重命名/删除配置 | `ConfigurationManager.tsx`（313 行）已接线真实 `cad_param_list` 与 `-PARAMETERS CONFIG` 写路径 | 参考还有拆分视图、Show Preview、Tree Order（Numeric/Literal/Manual/History/Design Table）、Display States；这些依赖模型，未实现前不要做假控件。下一步可加入排序展示（保持真实数据）与配置预览的显式 pending |
| Selection Breadcrumbs（图形区左上、层级链、配合/草图入口） | 全仓 `apps/desktop-ui/src` 与 `crates/cad-ui-core/src` grep 无 `breadcrumb` 实现 | 新下一轮独立改造：在 `Workspace`/图形区角落加只读面包屑，数据来自 `cad_status.selection` 的层级/实体信息；无层级数据时显式不显示而不是造 `Fillet4`；先做视觉/契约，再谈拖动选择。与 `MechanicalHeadsUpToolbar` 的叠放要避让 |
| Heads-up View Toolbar：透明浮层、每视口、10 组图标顺序 | `headsup.ts` 的 `MECHANICAL_HEADSUP_ITEMS` 9 项（isometric/style/section/fit/previous/orbit/pan/zoomin/zoomout）；`HeadsUpToolbar.tsx` 经 `Workspace.tsx` 渲染 | 参考图（`heads-up-view-toolbar.png`，373×20）图标顺序与当前明显不同且为 10 组（fit、zoom-to-area、previous、section、view orientation、display style、hide/show、appearance、scene、view settings 的读图判断）。把顺序/分组对齐，保留真实命令；orbit/pan/zoomin/zoomout 若不属于参考条，应确认是别处/快捷键而非强行塞进条；逐图标语义未由官方文字命名，标注 UNVERIFIED |
| 透明背景/叠在视口上 | `MechanicalHeadsUpToolbar` 由 Workspace 渲染；未验证是否透明/随视口 | 检查 `HeadsUpToolbar.tsx` 与 `Workspace.tsx` 的定位；用真实界面检查（本轮不允许构建，故 NOT RUN） |
| Task Pane | 第 5 轮已实现机械域右侧 Task Pane 窄栏：视图调色板 / 外观 / 属性 / 文件信息 4 个真实入口（`domains/mechanical/MechanicalTaskPane.tsx`）；未做官方全部 8 页签、资源/设计库/文件探索器/自定义属性 | 参考图显示官方图标栏约 33–34px、带蓝头内容区；后续若要展开内容，只在有真实后端时增加，不伪造列表 |

### 5.1 建议的下一轮改造顺序

1. **先翻转机械域 CommandManager 页签到下方**（`DomainRibbonBand.tsx` + `style.css`）并复刻
   `#f7f7f7 / #d4d4d4` 页签、23px 高度、底部贴靠；这是 421×512 主图最醒目的差异，改动小、
   可视觉验证。
2. **对齐机械域页签集合**：从 `ribbon.ts` 移除 File 页签，保留 Features/Sketch，增加
   Markup（若有真实命令）或显式 pending；装配/工程图上下文页签按文档类型切换。
3. **左侧管理器补过滤器 + split bar**（`MechanicalTree.tsx` / `DomainTray.tsx` / `style.css`）：
   输入框、过滤、清空；split bar 只做视觉与键盘，不声称真实拆分。
4. **Head-ups 顺序对齐**（`headsup.ts`/`HeadsUpToolbar.tsx`）；**Menu Bar Quick Access**
   （真实命令行 + 禁用逻辑）。
5. **Selection Breadcrumbs**：先读 `cad_status.selection` 的现有数据建模，不要新建第二份
   文档状态；如果没有层级数据，在实现前补一份共享 read contract（需改内核的 lane，而不是
   本 lane）。
6. **PropertyManager shell**：把 `MechanicalTreeToolbars` 的真实编辑输入迁到 PM 样式分组，
   OK/Cancel 仅映射已有 `FEATUREEDIT`/`FEATURESUPPRESS` 等真实命令；Preview/Help 未实现前
   不出现可点假按钮。

## 6. 证据分类与边界

### 6.1 来自官方文档正文（可引用）

- CommandManager 上下文相关、页签在按钮下方、大按钮文字、浮动/停靠/双击回位、Tabs 显隐、
  Customize 页签、按钮标签菜单、Command Predictor、Add-Ins（§3）。
- FeatureManager 的左窗格大纲视图职责、选中响应、过滤字段与按类型/名称/草图/文件夹/配合/
  标签过滤、装配过滤选项（§4.1–4.2）。
- PropertyManager 的标题栏/OK/Cancel/Preview/Help/Keep Visible、组框、粉色激活选择框、键盘、
  浮动树、split bar、浮动/停靠（§4.3）。
- ConfigurationManager 的配置视图、拆分、显示状态、图标、预览、排序（§4.4）。
- Menu Bar 的 Quick Access/Search/Help；Heads-up 透明工具条与自定义；Task Pane 职责（§4.5）。
- Selection Breadcrumbs 的出现/消失时机与设置（§2.4）。

### 6.2 来自截图测量（必须按图复现）

- `ui-overview.png` 的 421×512 尺寸、各带 y 范围、页签在 y=149–171（按钮区下方）、左侧
  管理器页签 198–223、过滤框 224–249、树 250–511、x=184 分隔线、图形区从 x=185/y=172
  开始、面包屑 bbox x=200–349/y=182–216、各色采样（§2.1–2.4）。
- 页签横向分隔线 x=62/118/175/235/342 与可见宽度（§2.2）。
- `commandmanager-features-sketch-tabs.png` 页签带 y=90–112；
  `commandmanager-assembly-predictor.png` 页签带 y=115–137、管理器页签从 y=163 开始。
- 其余 10 张图的尺寸与内容已在 §1.1/§2 描述，但除上述外没有逐像素断言。

### 6.3 未验证 / NOT RUN

- **NOT RUN**：没有运行 `cargo test`、`cargo build`、`npm test`、`npm run build` 或任何
  应用；没有任何应用界面/GPU/像素验收结论。本 lane 只做文档与参考图。
- 未验证 `Lifecycle and …` 的完整标签；未验证工程图和其他文档类型的完整页签顺序。
- 未验证 `heads-up-view-toolbar.png` 中每个图标在官方文字里的确切命令名；§5 的图标顺序
  是对截图的读图判断。
- 未验证当前 mechanical 域选择面包屑、树滚动联动、PropertyManager 浮动/停靠等行为（代码
  检查只说明“没有实现/未找到”，不等于做了真实界面验收）。
- 官方 421×512 插图含标注覆盖层；精确像素带以未被标注覆盖的行/列采样为准；标注本身会
  污染局部颜色（如 y=168–170 的 `#005686`）。
- 这些截图来自 2026 英文帮助的插图像素，不是本机 2026 应用运行截图；DPI、缩放、Windows
  主题差异未验证。

## 7. 机器可读参考

- `docs/reference/solidworks-2026/manifest.json`：12 张图的来源、尺寸、SHA-256。
- `docs/reference/solidworks-2026/ui-spec.json`：`imageWidth/imageHeight`、`layoutPx`、
  `tabsPosition: "below"`、`tabOrder`、`tabOrderByContext`、`tabGeometryPx`、颜色采样、
  来源 URL 和未验证项。
- 采集与看图证据记录见 `docs/validation-mechanical-ui-r1-reference.md`。

## 8. 第 5 轮补充参考：Confirmation Corner / Rollback Bar / Task Pane（2026-12-25）

> **本节是第 5 轮追加。** §1–§7 仍描述第 1 轮的 12 张图与结论（其中“12 张”指第 1 轮
> 集合）；本轮再追加 6 张，参考库现共 **18 张**。原有 12 张文件与其 manifest 条目**未改动**。
> 本节所有像素值都来自官方 2026 英文帮助插图（含官方标注覆盖层的已注明），**不是**本机
> 应用运行截图。`docs/validation-mechanical-ui-r5-reference.md` 记录本轮采集与测量命令。

### 8.1 新增图片与帮助页（6 张）

来源均为 `https://help.solidworks.com/2026/english/SolidWorks/`；采集日期 2026-12-25
（Asia/Shanghai）；方法同 §1（浏览器 UA curl → `__NEXT_DATA__` →
`props.pageProps.helpContentData.helpText` → 下载 `*.image` 原始字节，未裁剪/未重编码）。
完整 URL、尺寸、SHA-256、bytes 见 `manifest.json` 末尾 6 条。

| 本地文件 | 帮助页（sldworks/） | 官方图片 URL（末尾） | 尺寸 | 画面内容（看图） |
|---|---|---|---|---|
| `confirmation-corner-feature.png` | `c_accepting_features.htm` | `cgw1465923833831.image` | 106×96 | 窗口右上角：窗口控制按钮行 + 图形区右上角的绿色勾/红色叉 |
| `confirmation-corner-at-pointer.png` | `c_accepting_features.htm` | `nxq1498654495362.image` | 139×241 | 操纵器修改特征时按 `D`，确认/取消移到指针处的弹框 |
| `rollback-bar-tree.png` | `c_rollback_bar.htm` | `ibw1467220756666.image` | 345×283 | FeatureManager 树中的蓝色回滚条；条下 Boss-Extrude1/2 为灰色 |
| `rollback-bar-context-menu.png` | `c_rollback_bar.htm` | `tne1706910177206.image` | 425×277 | 回滚条旁的右键菜单：Roll Forward / Roll to Previous / Roll to End / Delete… |
| `taskpane-simplified-interface.png` | `c_simplified_interface.htm` | `nss1728574219225.image` | 253×175 | Simplified Interface 的 Task Pane（4 个图标页签） |
| `taskpane-default-interface.png` | `c_simplified_interface.htm` | `xkt1728576980242.image` | 253×294 | Default interface 的 Task Pane（8 个图标页签） |

同轮读取并用于文字的官方页（正文，不是本机行为）：

- `c_accepting_features.htm`（Accepting Features）
- `HIDD_OPTIONS_SYSTEM_GENERAL.htm`（System Options - General）
- `c_rollback_bar.htm`（Rollback Bar）
- `r_task_pane.htm`、`t_controlling_appearance_task_pane.htm`、`t_customize_task_pane_tab.htm`
- `c_simplified_interface.htm`（Simplified Interface）
- `acadhelp/c_moving2d3d_screen_layout.htm`、`acadhelp/r_task_pane_2D_to_3D.htm`
- `https://help.solidworks.com/2026/english/swtutorialonline/t_saving_note_to_design_library.htm`
- `https://help.solidworks.com/2026/English/api/swconst/SO_General.htm`

### 8.2 Confirmation Corner（确认角）

**官方文字**（`c_accepting_features.htm`，2026 英文帮助）：

- "Another way to accept features is to use the Confirmation Corner. You can:
  Click the OK or Cancel icons that appear in the Confirmation Corner of the
  SOLIDWORKS Design graphics area. Click the Exit Sketch icon in the Confirmation
  Corner to finish the sketch or click the Cancel Sketch icon to discard changes to the sketch."
- "To turn off the Confirmation Corner, click Options. On the General tab of the System
  Options, clear **Enable Confirmation Corner**."
- PropertyManager 内："Click OK or press Enter." / "Click Cancel or press Esc."
- "Moving the Confirmation Corner Options to the Pointer"：打开工具 → 用操纵器修改特征 →
  在图形区点击后按 `D`，"The buttons from the Confirmation Corner move to the pointer
  position"；"To move the buttons back to the Confirmation Corner, press D again."
- `HIDD_OPTIONS_SYSTEM_GENERAL.htm`：`Enable Confirmation Corner` —
  "Displays the Confirmation Corner in the upper right corner of the graphics area."
- API 帮助 `SO_General.htm`：`swEnableConfirmationCorner` —
  "Specifies whether to display Confirmation Corner in the upper-right corner of the graphics area."

**截图测量**（PIL 颜色阈值 + `read_image` 看图，坐标为原图像素、原点左上）：

| 图 | 测量 |
|---|---|
| `confirmation-corner-feature.png` (106×96) | 窗口控制按钮行在 y=0–26，红色 Close 按钮 x=65–95 / y=10–26；窗口下方白色图形区里 OK 勾 bbox x=18–43 / y=38–59（浅绿填充 `#d8e8d8`），Cancel 叉 bbox x=64–83 / y=68–87（浅红填充 `#e3d2d3`）；两按钮斜向排列，勾在左上、叉在右下；右缘 x≈98–105 是浅蓝窗口框。图只截了窗口右上角，**不能据此量出完整图形区宽度**。 |
| `confirmation-corner-at-pointer.png` (139×241) | OK 勾 bbox x=58–73 / y=197–209（亮绿 `#05df00`）；Cancel 叉 bbox x=88–97 / y=198–207（红 `#fb3c04`）；弹框附近（含指针/边框）蓝灰像素 bbox x=45–111 / y=183–221。画面上部是特征操纵器（红箭头），下部是随指针出现的确认角；按钮并排（勾左、叉右）。 |

**看图**：两张都来自同一页面；前者是特征状态的角，后者是 `D` 键把同一组按钮移到指针。
同页还有一张草图状态 `kgm1465923858241.image`（106×97，Exit Sketch 图标 + Cancel 叉），
本轮**已看图未收录**（受 6 张上限）。

### 8.3 Rollback Bar（回滚条）

**官方文字**（`c_rollback_bar.htm`）：

- "You can use the FeatureManager rollback bar or shortcut menu to temporarily roll back to an
  earlier state. You can also: Roll back to absorbed features. Roll forward. Roll to previous.
  Roll to the end of the FeatureManager design tree. Delete rolled-back features and their
  dependent items."
- "Drag the bar up or down the FeatureManager design tree to step forward or backward
  through the regeneration sequence. You can also click the rollback bar and use the up and
  down arrow keys on the keyboard to move the rollback bar up or down. To enable this use of
  the arrow keys, click Tools > Options > System Options > FeatureManager, and select
  **Arrow key navigation**."
- "Icons in the FeatureManager design tree are gray and unavailable when they are rolled back."
- "You can add new features or edit existing features while the model is in the rolled-back
  state. You can save models with the rollback bar placed anywhere. When you open the document
  again, you can use rollback commands and drag the bar from the saved position."
- "In touch devices, handles make it easier to interact with the rollback bar."
- 具体步骤：Rolling Back to an Earlier State（指针悬停 → 拖动到要回滚的特征之上）；
  Rolling Back to Absorbed Features（展开父特征 → 右键吸收特征 → `Rollback` → 确认提示 →
  把回滚条拖到该特征下方；也可用 Flat Tree Mode）；Rolling a Model Forward（右键已回滚
  特征 → `Roll Forward`）；Roll to Previous（在设计树空白处右键）；Roll to End（在设计树
  空白处右键）；Deleting Rolled-Back Features（回滚 → 右键条下特征 → `Delete` → Confirm
  Delete → Yes，最后把条拖到设计树底部退出回滚状态）。

**截图测量**（PIL + 看图）：

| 图 | 测量 |
|---|---|
| `rollback-bar-tree.png` (345×283) | 蓝色回滚条是 3px 高横线 y=240–242、x=0–341，主色 `#368dc3`、高光 `#7ccef7`；条形抓取点（圆形握把）bbox x=228–247 / y=233–248，靠近条右端。条上方特征文字为深色；条下方 `Boss-Extrude1`（文字带 y=243–256）与 `Boss-Extrude2`（y=272–280）文字为灰色 `#828282`，与官方“rolled back 图标变灰不可用”一致。 |
| `rollback-bar-context-menu.png` (425×277) | 回滚条在 y=49–52、x=1–287；右键菜单矩形 x=149–416 / y=63–272（268×210），背景 `#f7f7f7`、边框 `#a0a0a0`；8 行菜单文字带 y≈73–83、98–108、123–133、146–163、175–185、200–210、225–235、252–262，行距约 25px。菜单内容（看图）：`Roll Forward`、`Roll to Previous`、`Roll to End`、`Delete...`、`Document Properties...`、`Hide/Show Tree Items...`、`Collapse Items`、`Customize Menu`；`Delete...` 行悬停底色白色（y=142–164），左侧红色叉 `#dc2800`。 |

**注意**：截图里的菜单还带 `Document Properties...` 等非回滚项；官方正文只描述了
`Roll Forward` / `Roll to Previous` / `Roll to End` / `Rollback` / `Delete` 的入口，
`Delete...` 在正文里是“右键条下特征”，截图里出现在回滚条菜单上——两者都记录，不合并推断。

同页其他图已看图未收录：`eyr1706910672618.image`（307×88，条在树底端、带手形光标）、
`pvo1509725212459.image`（21×16，悬停指针形状）、`uuc1495028328656.image` /
`qle1494936998198.image`（20×20 图标）。

### 8.4 Task Pane（任务窗格）

**官方文字**：

- `t_controlling_appearance_task_pane.htm`：显示/隐藏 = `View > User Interface > Task Pane`，
  或在图形区上/下边框右键勾选/清除 `Task Pane`（部分 3DEXPERIENCE 用户不能隐藏）；展开 =
  点击任一页签；折叠 = 点击图形区或 FeatureManager，**固定（pinned）时不折叠**；标题栏可
  固定/取消固定；未固定时把文档/库特征/注解拖入图形区或打开新文档会折叠；拖动标题栏可
  浮动，浮动时点击标题栏图标停靠；拖动未停靠的边可调整大小。
- `t_customize_task_pane_tab.htm`：右键任一页签或标题 → `Customize`；勾选/清除显示隐藏；
  拖动页签标题重排；`Default` 下点按钮设默认页签；点击图形区关闭对话框；设置跨重启保留。
- `r_task_pane.htm`：Task Pane 提供 SOLIDWORKS 资源、可复用设计元素库、可拖到图纸的视图等；
  "The Task Pane appears when you open SOLIDWORKS Design."；"This image displays the tabs shown
  to users connected to the 3D EXPERIENCE platform. Non-3D EXPERIENCE users can refer to the
  table below for an accurate overview of the tabs they see..."。页面表格列出的页签（含
  `Content`、`3DEXPERIENCE`、`3DEXPERIENCE Files on This PC`、`SOLIDWORKS Resources`、
  `Design Library`、`File Explorer`、`View Palette`、`Appearances, Scenes, and Decals`、
  `Custom Properties`、`3DEXPERIENCE Marketplace`、`Import Model`、`SOLIDWORKS Labs`、
  `Compare`、`SOLIDWORKS User Forum`、`Search`），并标注哪些仅 3DEXPERIENCE 可用。
- `c_simplified_interface.htm`：Simplified Interface 是 "an abridged user interface"，
  入口有文档时 `View > Workspace > Simplified Interface`、无文档时
  `View > Simplified Interface`；选中时状态栏显示 `Simplified Interface`。
  Task Pane 在简化界面的页签是：**3DEXPERIENCE、Design Library、View Palette、
  Appearances, Scenes, and Decals**。对照图分别标 `Simplified interface` 与
  `Default interface`。
- 位置：`t_saving_note_to_design_library.htm`（2026 tutorials）明确写
  "The Task Pane is on the right side of the SOLIDWORKS Design window."，并说点击
  "in the upper-right corner to turn off Auto Show"。2026 帮助插图
  `ui-overview-taskpane-search.png` 也把 Task Pane 画在窗口右缘。**注意**：`r_task_pane.htm`
  正文本身没有 "right side" 字样。

**截图测量**（PIL + 看图）：

| 图 | 测量 |
|---|---|
| `taskpane-simplified-interface.png` (253×175) | 图标竖条 x=0–33（与内容的分隔线在 x=33），图标 20×20 位于 x=7–26；内容从 x=34 开始。顶部标题栏 y=0–24（灰 `#ababac` 系，文字 `3DEXPERIENCE`）；蓝色品牌头 y=25–78（`#005685`，含 MySession）；"Component Name" 行 y=81–119；白色内容区从 y=120。图标带 y=60–79、92–109、122–137、151–169，**4 个**：3DEXPERIENCE、Design Library、View Palette、Appearances, Scenes, and Decals。首个页签激活底色 `#f7f7f7`（高亮块 y=56–83），其余 `#d4d4d4`。 |
| `taskpane-default-interface.png` (253×294) | 同样的图标条/头部几何；图标带 y=60–79、92–108、121–138、151–167、182–197、211–227、241–258、272–288，**8 个**：3DEXPERIENCE、SOLIDWORKS Resources（房屋）、Design Library（书）、File Explorer（文件夹）、View Palette（图纸+箭头）、Appearances, Scenes, and Decals（彩球）、Custom Properties（表格）、3DEXPERIENCE Files on This PC（显示器+箭头）。第 8 个图标与 `r_task_pane.htm` 表格中 `esp1651784167409.image`（3DEXPERIENCE Files on This PC）并排比对一致。 |
| 对比 | 简化界面 4 个页签；默认界面 8 个，**多出** SOLIDWORKS Resources、File Explorer、Custom Properties、3DEXPERIENCE Files on This PC。两图头部都是 `3DEXPERIENCE` / `MySession`，即 **3DEXPERIENCE 已连接用户**的截图；简化页签列表与简化界面正文完全一致。 |
| `ui-overview-taskpane-search.png`（第 1 轮图，重测 790×387） | 展开的 Task Pane 在窗口右侧：图标条 x=517–543（分隔线 x=517），面板 x=544–786；标题栏灰带 y=70–91（`#ababac` 系）文字 `SOLIDWORKS Resources`，右侧有齿轮与图钉图标；内容区为 SOLIDWORKS Resources 列表（Welcome to SOLIDWORKS Design、SOLIDWORKS Tools 组等）。蓝色 `#005686` 框（y=67–69、x=787–789 等）是官方编号 4 的标注框，**不是 UI**。此图是未连接 3DEXPERIENCE 的默认 Task Pane 展开态（与 §8.4 的 3DEXPERIENCE 截图互补）。 |

**看图未收录**：`nac7703678367524.image`（188×386，`r_task_pane.htm` 主图，3DEXPERIENCE 页签
栏）；`xwp1752002409634.image`（640×360，Simplified Interface 全窗口，状态栏显示
`Simplified Interface`，Task Pane 折叠在右缘；**图中状态栏还写有 `SOLIDWORKS Premium 2025
SP1.0`**，是官方复用的旧版截图素材，需注意）；`cbc1450448336181.image` 等
`t_controlling_appearance_task_pane.htm` 的 20×20 固定/图钉小图标。

### 8.5 当前仓库与本轮并行 lane 的差距（只写事实，未改源码）

基线 = 本分支 `solidworks/r5-reference` 的 `fee021918`。并行 lane 状态读取于
2026-12-25 02:2x（各自工作树；**本 lane 未运行它们的测试/构建，也未合并它们**）。

| 主题 | 基线（本分支）事实 | 并行 lane 事实（读取时快照） | 仍缺（对照官方） |
|---|---|---|---|
| Confirmation Corner | 机械域无 `Confirmation` 组件/样式/i18n；`MechanicalPropertyManager.tsx` 只在 PropertyManager 标题栏放绿色确认勾与红色取消叉（`Icon name="check"` / `"close"`），不在图形区。 | `sw26-r5-corner`（未提交）：新增 `MechanicalConfirmationCorner.tsx`、`confirmation-corner.ts`、`feature-edit-actions.ts`、`mechanical-confirmation.css`；仅在 `feature-edit-store` 有当前文档活动编辑时显示；与 PM 共用提交/取消动作；位置在图形区右上（`top:8px; right: calc(--navrail-w + 150px)`，≤1200px 时 `top:44px` 避让 Heads-up）。 | 草图态 Exit Sketch / Cancel Sketch 图标；`Enable Confirmation Corner` 系统选项；`D` 键移到指针再按移回；PropertyManager 的 Enter/Esc 快捷键；真实窗口像素/交互证据一律 NOT RUN。 |
| Rollback Bar | 有 `ROLLBACK` / `ROLLFORWARD` 命令与 `feature-menu.ts` 右键菜单项（`tree.ts` 的 `featureRollbackCommand` / `featureRollforwardCommand`）；树里**没有**回滚条元素/CSS。 | `sw26-r5-rollback`（未提交）：新增 `rollback-bar.ts` 与 `MechanicalTree.tsx` 的回滚条 `<li role="separator">`；点击/聚焦后 `ArrowUp`/`ArrowDown` 经 `cad_command` 发 `ROLLBACK <order>` / `ROLLFORWARD`；条在最后一个非 rolled_back 特征之后；过滤隐藏特征或树截断时不显示；新增 i18n `mechanical.tree.rollback_bar`。 | 拖动（drag）未实现；“Arrow key navigation”系统选项未提供；右键菜单 `Roll to Previous` / `Roll to End` / `Delete...` 未接线到条；触摸 handles；真实鼠标/键盘/视觉证据 NOT RUN。 |
| Task Pane | 机械域无 Task Pane 组件或右侧图标栏；仅图纸域有独立的 `ViewPalette.tsx`；托盘是左侧管理器。 | `sw26-r5-taskpane`（分支 `solidworks/r5-taskpane`，提交 `929d25070`，未在本分支）：`MechanicalTaskPane.tsx` + `taskpane.ts` + CSS，图形区右侧 30px 覆盖条（`top:56px; right:0`），4 个真实入口按钮（View Palette / Appearance / Properties / File Info）；无文档/移动端/viewer/其它域不渲染。 | 不是官方 Task Pane：无标题栏/`Component Name`/品牌头，无固定/取消固定、折叠/浮动/停靠、缩放；页签集不是官方的 SOLIDWORKS Resources/Design Library/File Explorer/View Palette/Appearances/Custom Properties/Search；无简化/默认界面切换、无默认页签设置；无 3DEXPERIENCE 页签；真实布局/像素证据 NOT RUN。 |
| 总体 | 本轮只改文档与参考图。 | 三个 lane 均声明未运行测试/构建（corner/rollback/taskpane 的 validation 文档都写 NOT RUN）。 | 参考包不构成应用验收；需要在各 lane 合并后另做构建/测试/截图验证。 |

### 8.6 证据分类与未验证

**来自官方帮助正文（2026 英文）**：§8.2–§8.4 的所有引用行为（确认角的 OK/Cancel、草图的
Exit/Cancel Sketch、`Enable Confirmation Corner` 系统选项、`D` 键、PM 的 Enter/Esc；回滚条
拖动、点击+Up/Down（需 `Arrow key navigation`）、灰显、保存位置、触摸 handles 及各回滚
命令；Task Pane 的显示/隐藏、折叠/固定、浮动/停靠、调整大小、Customize、简化页签列表、
右缘位置来自 tutorial 一句）。

**来自截图测量（必须按图复现）**：§8.2–§8.4 表格中的所有 bbox/坐标/颜色/图标数；其中
`ui-overview-taskpane-search.png` 是第 1 轮已收录图，这里只新增了 Task Pane 区域的测量。
复现脚本见 `docs/validation-mechanical-ui-r5-reference.md`。

**未验证 / NOT RUN**：

- 未运行 `cargo test` / `cargo build` / `npm test` / `npm run build` / 任何应用；没有本机
  应用界面/GPU/像素验收结论。本轮也未运行并行 lane 的测试。
- 未验证 `r_task_pane.htm` 表格中每个页签图标与真实 2026 默认界面的逐一对应；`xkt` 图的
  第 8 个图标只做了与 `esp` 图标的并排比对。
- 未验证非 3DEXPERIENCE 用户的默认 Task Pane 完整页签集；`xkt` 图是 3DEXPERIENCE 已连接
  用户版本的 `Default interface`。
- 未验证 `xwp` 图中 `SOLIDWORKS Premium 2025 SP1.0` 标注与 2026 版实际界面的差异。
- 未验证回滚条截图菜单里的 `Document Properties...` / `Hide/Show Tree Items...` /
  `Collapse Items` / `Customize Menu` 的官方行为（正文未描述）。
- 未验证 `D` 键在真实应用中的完整前置条件（正文只说先开工具、用操纵器改特征、在图形区
  点击后按 `D`）。
- 官方 2026 帮助没有给出这些控件的像素尺寸；本文数字只用于内部设计对齐，不是验收标准。

### 8.7 机器可读新增

- `docs/reference/solidworks-2026/manifest.json`：末尾追加 6 条（本地文件、官方图片 URL、
  帮助页 URL、标题、日期、尺寸、格式、SHA-256、bytes），共 18 条；原有 12 条字段未改。
- `docs/reference/solidworks-2026/ui-spec.json`：追加顶层 `r5Reference`、`confirmationCorner`、
  `rollbackBar`、`taskPane`、`r5Unverified`；第 1 轮的 `imageWidth/imageHeight`、`layoutPx`、
  `tabGeometryPx`、`colors`、`illustrationMeasurements`、`unverified` 等旧值未改。

## 9. 第 8 轮补充参考：Task Pane 内容区 / CommandManager 大按钮与右键 / FeatureManager 选中高亮（2026-12-25）

> **本节是第 8 轮追加。** §1–§7 是第 1 轮的 12 张图，§8 再追加 6 张共 18 张；本轮再追加
> 6 张，参考库现共 **24 张**。原有 18 条 manifest 条目与图片字节未改动。本轮只读官方
> 2026 英文帮助页、只新增参考图/文档，**未改应用源码、测试、i18n 或依赖**，未运行任何
> 测试/构建，未使用系统截图工具。下文像素仍来自官方帮助插图，不是本机应用运行截图。

### 9.1 新增图片与帮助页（6 张）

来源均为 `https://help.solidworks.com/2026/english/SolidWorks/sldworks/`；采集日期 2026-12-25
（Asia/Shanghai）；方法同 §1（浏览器 UA curl → `__NEXT_DATA__` →
`props.pageProps.helpContentData.helpText` → 下载 `*.image` 原始字节，未裁剪/未重编码）。
完整 URL、尺寸、SHA-256、bytes 见 `manifest.json` 末尾 6 条。

| 本地文件 | 帮助页 | 官方图片（末尾） | 尺寸 | 画面内容（已用 `read_image` 看图） |
|---|---|---|---|---|
| `featuremanager-selection-before.png` | `c_featuremanager_design_tree_response_selections.htm` | `kuf1467219895839.image` | 267×679 | Before Selection：装配模型 + 左侧设计树（树滚动条在较上位置，树根/History 可见） |
| `featuremanager-selection-after.png` | 同上 | `ryc1467220358276.image` | 267×679 | After Selection：图形区选中组件后，设计树滚动到该组件，`chute lock<1>` 行高亮 |
| `shortcut-menu-customize.png` | `c_shortcut_menus.htm` | `ydd1467313075618.image` | 260×523 | 右键快捷菜单：顶部 context toolbar + 标题/分组/`Customize Menu`，右侧白区是官方编号 1–4 的引线 |
| `commandmanager-simplified-large-buttons.png` | `c_simplified_interface.htm` | `vwn1752001663947.image` | 309×105 | Simplified Interface 的 CommandManager：`Basic Modeling Tools` 活动页签 + 6 个大图标带文字按钮 |
| `commandmanager-default-tabs.png` | 同上 | `fhz1752001618022.image` | 361×105 | Default interface 的 CommandManager：更多页签，`Sketch` 活动；右端第 6 个页签被截断 |
| `taskpane-view-palette-content.png` | `c_view_palette.htm` | `oko1494427228081.image` | 537×439 | 展开的 Task Pane（View Palette 内容区）：左侧任务窗格图标条 + 标题栏 + 选项/视图缩略图 |

同轮读取并用于文字的官方页（正文，不是本机行为）：

- `c_task_pane.htm`、`t_selecting_features.htm`：服务器返回 200 但正文是 `ErrorTitle/ErrorMessage`
  （页面不存在），未采用。
- `r_task_pane.htm`、`acadhelp/r_task_pane_2D_to_3D.htm`（同正文）、
  `t_controlling_appearance_task_pane.htm`、`t_customize_task_pane_tab.htm`、
  `c_simplified_interface.htm`、`c_view_palette.htm`、`r_solidworks_resources.htm`、
  `r_design_library.htm`、`c_accepting_features.htm`。
- `c_commandmanager.htm`、`c_toolbars.htm`、`c_context_toolbars.htm`、`c_shortcut_menus.htm`、
  `t_Customizing_Context-Sensitive_Toolbars.htm`、`c_managing_toolbars.htm`、
  `c_user_interface_customization.htm`、`c_flyout_tool_buttons.htm`、`c_shortcut_bars.htm`、
  `c_menus.htm`。
- `c_featuremanager_design_tree.htm`、`c_featuremanager_design_tree_overview.htm`、
  `c_featuremanager_design_tree_response_selections.htm`、`t_selecting_from_featuremanager.htm`、
  `r_featuremanager_design_tree_arrow_navigation.htm`、`c_selection_breadcrumbs.htm`。

同轮已看图但**未收录**（受 6 张上限/主题取舍）：`xrz1512585589764.image`（417×430，FeatureManager
中 `Top_plate<1>` 蓝色选中行 + 右键 context toolbar + 上方下拉框）、`iis1512585264348.image`
（615×351，图形区 context toolbar）、`oil1466177608647.image` / `pdm1466178087395.image`
（263×307 / 301×344，零件与装配的 Selection Breadcrumbs）、`aat1707098059685.image`
（395×360，Design Library 内容区与图标条）、`huz1736278097315.image` / `ipo1728493090337.image`
（230×209 / 230×252，简化/默认 FeatureManager 树）。

### 9.2 Task Pane：内容区、图标栏、默认/简化界面

**官方文字**（2026 英文帮助）：

- `r_task_pane.htm`：Task Pane 提供 "SOLIDWORKS resources, libraries of reusable design elements,
  views to drag onto drawing sheets, and other useful items and information"；页面明确说主图
  "displays the tabs shown to users connected to the 3D EXPERIENCE platform"，非 3DEXPERIENCE
  用户应参考页面表格。表格中的 `Content` 页签说明为 "Organize and manage your SOLIDWORKS files
  using your preferred bookmark folder app."，并标明仅 3DEXPERIENCE 连接用户可用。
- 同页：Task Pane "appears when you open SOLIDWORKS Design"；可从 Design Library 把文档/特征/
  注解拖入图形区，也可从图形区或 FeatureManager 拖入 Design Library；但 "Users who install
  SOLIDWORKS Design from the 3D EXPERIENCE platform cannot drag documents from the graphics
  area or FeatureManager design tree into the Design Library."
- `t_controlling_appearance_task_pane.htm`：显示/隐藏 = `View > User Interface > Task Pane`，或
  在图形区上/下边框右键勾选 `Task Pane`；点任一页签展开；固定时点击图形区/FeatureManager 不折叠；
  标题栏可固定/取消固定；标题栏可拖动为浮动窗，浮动时可停靠；拖动未停靠边可调整大小。
- `t_customize_task_pane_tab.htm`：右键任一页签或标题 → `Customize`；可显示/隐藏页签、拖动页签
  标题重排、在 `Default` 下用按钮设默认页签；点击图形区关闭对话框；设置保存到重启后。
- `c_simplified_interface.htm`：Simplified Interface 是 "an abridged user interface"；选中时
  状态栏显示 `Simplified Interface`。该页的 Task Pane 页签列为 **3DEXPERIENCE、Design Library、
  View Palette、Appearances, Scenes, and Decals**；两图分别标 `Simplified interface` 与
  `Default interface`。
- `c_view_palette.htm`：View Palette 提供标准视图、注解视图、剖面视图、钣金展开图等缩略图，
  可拖到图纸；这正是本页新图 `taskpane-view-palette-content.png` 的内容。
- 位置：`t_saving_note_to_design_library.htm`（2026 tutorials）写 "The Task Pane is on the right
  side of the SOLIDWORKS Design window."；`r_task_pane.htm` 正文本身没有 "right side" 字样。

**截图测量**（PIL + `read_image`；原点左上，坐标为官方插图原图像素）：

| 图 | 测量 |
|---|---|
| `taskpane-view-palette-content.png`（537×439，新） | 左侧绘图/图形区白色 x=0–139；竖向分隔/阴影 x=140–142；白色过渡带 x=143–153；**Task Pane 图标条 x=154–179（26px）**，可见 8 个约 18×18 的图标格，格间距约 24px，分隔线在 y=78/102/126/150/174/198/222；第 4 格（对应标题 `View Palette`）为白底活动态，其余格底 `#d4d4d4`。图标条在 y≈56–245。**内容面板 x=180–529（350px）**，右缘阴影/边线 x=530–536。标题栏 y=4–24（21px）、底色 `#ababac`（171,173,176），内有 `<<` 与标题 `View Palette`；面板主体底 `#f7f7f7`。黄色提示条 y=212–232（21px）、填充 `#ffff80`（255,255,128），文字以 `Drag views onto drawing...` 开头（右侧被裁）。下方 2×4 排列 8 个带 `*` 前缀的标准视图缩略图（读图：Front / Right / Top / Back；Left / Bottom / Isometric / Dimetric）。 |
| `taskpane-simplified-interface.png`（253×175，§8.4 旧图，复述） | 图标竖条 x=0–33（分隔线 x=33），20×20 图标位于 x=7–26；内容从 x=34 开始；顶部灰色标题栏 y=0–24；蓝色品牌头 y=25–78（`#005685`）；内容区白色从 y=120。图标带 y=60–79/92–109/122–137/151–169，**4 个**：3DEXPERIENCE、Design Library、View Palette、Appearances, Scenes, and Decals；首格激活底 `#f7f7f7`，其余 `#d4d4d4`。 |
| `taskpane-default-interface.png`（253×294，§8.4 旧图，复述） | 同样的图标条/头部几何；图标带 y=60–79/92–108/121–138/151–167/182–197/211–227/241–258/272–288，**8 个**。两图头部均为 `3DEXPERIENCE` / `MySession`，即 **3DEXPERIENCE 已连接用户**截图；简化页签列表与简化界面正文一致。 |
| `ui-overview-taskpane-search.png`（790×387，第 1 轮旧图，复述） | 展开的 Task Pane 在窗口右侧：图标条 x=517–543（分隔线 x=517），面板 x=544–786；标题灰带 y=70–91、文字 `SOLIDWORKS Resources`，右侧齿轮/图钉；内容区为 Resources 列表（Welcome to SOLIDWORKS Design、SOLIDWORKS Tools 组等）。蓝色 `#005686` 框是官方标注，不是 UI。 |

**结论（官方文字 + 截图）**：官方确实有 Task Pane 图标条 + 内容面板的结构，默认/简化界面的
页签数量不同（旧图 8 vs 4）；新图把“标题栏 + 图标条 + 内容区 + 可拖入图纸的视图缩略图”放在
同一画面，并给出 26px 图标条、350px 面板的实测宽度。**注意**：`taskpane-default-interface.png`
与 `taskpane-view-palette-content.png` 的页签/内容并不一一对应；`taskpane-view-palette-content.png`
只证明 View Palette 内容区，不能据此断言默认界面只有 8 个页签或全部页签的最终列表。

### 9.3 CommandManager：大按钮文字、简化/默认页签、右键菜单与自定义

**官方文字**：

- `c_commandmanager.htm`：
  - "To change the descriptions and size of the buttons, right-click in the CommandManager and
    select or clear **Use Large Buttons with Text**. This option is also available in
    Tools > Customize, on the Toolbars tab."
  - 页签上下文相关，点击下方页签切换工具条；`Ctrl+Page Up` / `Ctrl+Page Down` 在页签间滚动。
  - 拖动页签可浮动；拖到 `Dock above` / `Dock left` / `Dock right` 图标停靠；双击浮动
    CommandManager 回到上次停靠位置。
  - 添加自定义页签：右键页签 → `Customize` → 在新出现的 `New Tab` 上右键 → `Rename Tab` →
    输入名称 → `OK`。
  - 添加按钮：右键页签 → `Customize` → `Commands` 页签选类别 → 拖按钮到页签；可混用多个类别。
  - 改按钮标签：右键按钮 → `Show Text` / `Text Below` / `Begin a Group` / `Delete`；
    `Text Below` 把名称放在按钮下方，清除后放在按钮旁。
  - 显示/隐藏页签：右键页签 → `Tabs` → 勾选/清除。
  - Command Predictor 根据当前会话已用工具预测下一步；点 `Command Predictor` 页签后选工具，
    或点 `Search Commands`。`SOLIDWORKS Add-Ins` 页签加载/卸载已安装附加功能。
- `c_simplified_interface.htm`：Simplified Interface 的 CommandManager "displays different tabs
  per document type"，页签中有 **Basic Modeling Tools、Basic Assembly Tools、Basic Drawing
  Tools**，包含各文档类型的常用工具。
- `c_shortcut_menus.htm`：在模型几何、FeatureManager design tree、窗口边框上右键出现 shortcut
  menu；包含 "A context toolbar of frequently used commands"、标题、用户定义名称、相关菜单项分组、
  以及 "Means of customizing the menu"。菜单默认显示短版，点箭头显示含全部可用项的长版；
  可用 `Customize Menu` 隐藏/显示菜单项、显示全部、重置菜单。
- `t_Customizing_Context-Sensitive_Toolbars.htm`：选中图形区或 FeatureManager 中的特征 → 右键
  出现的 context toolbar → `Customize`；默认按钮不可移除/重排；可把类别中的按钮拖到 context
  toolbar，追加在默认按钮之后；超过 8 个会自动换行；框的标签会表明该 context toolbar 来自
  图形区还是 FeatureManager。

**无图说明**：`c_commandmanager.htm` 只有 5 张图——`gub1753729216777.image`（§1 已收）、
`ryc1450448376740.image` / `sue1450448377220.image` / `hbg1450448377795.image`（29×29 GIF 的
三个 docking 图标）、`dmn1753730126876.image`（§1 已收的 Command Predictor 页签）；
**没有** `Use Large Buttons with Text` 右键菜单、`Customize` 对话框或页签列表的截图。
`c_toolbars.htm` 只有 `fzd1627577936767.image`（651×86，Menu Bar + Quick Access 工具行），也不是
自定义对话框。因此本节对右键自定义只引用正文，不编造图片；新收的
`shortcut-menu-customize.png` 来自 `c_shortcut_menus.htm`，证明的是**右键快捷菜单**结构
（context toolbar / 标题 / 分组 / `Customize Menu`），不是 CommandManager 页签右键菜单。

**截图测量**（PIL + 看图）：

| 图 | 测量 |
|---|---|
| `commandmanager-simplified-large-buttons.png`（309×105） | 顶部边线 y=0 `#c0c0c0`；按钮区 y=1–81 底 `#f7f7f7`；页签带 y=83–103（21px），上边线 y=82、底边线 y=104 `#838383`。活动页签 `Basic Modeling Tools` 底 `#f7f7f7`，x≈0–128 并与按钮区连通；未选页签 `Features` x=130–188、`Sketch` x=190–244、`Evaluate` x=246–304，底 `#d4d4d4`（竖向分隔线 x=129/189/245）。按钮区可见 **6 个大图标带文字按钮**：Sketch、Line、Corner Rectangle、Circle、Polygon、Centerpoint Arc；部分按钮下方有下拉箭头。 |
| `commandmanager-default-tabs.png`（361×105） | 同样的 y 带几何（顶部线 y=0、按钮区 1–81、页签带 83–103、底边线 y=104）。活动页签 `Sketch` x=57–111（与按钮区连通）；未选 `Features` x=0–56、`Markup` x=113–168、`Evaluate` x=170–228、`MBD Dimensions` x=230–335；第 6 个页签只露出 x=337–360，文字在 `SO…` 左右被截断，**完整名称不可见**。按钮区除 `Sketch`、`Smart Dimension` 大按钮外，还有密集的小图标组（读图），与简化图的 6 个大按钮布局不同。 |
| `shortcut-menu-customize.png`（260×523） | 菜单主体 x=0–188（左右 1px 边框 `#838383`）；顶部 context toolbar y=1–66，底边线 y=67；下方菜单从 y=79 到 y=521，底边线 y=522，背景 `#f7f7f7`。菜单内横向分隔线（`#c6c6c6`）在 y=108/131/348/371。右侧白色 x=189–259 是官方编号 1–4 的引线与数字，不是菜单。看图可见：顶部 context toolbar；`Invert Selection`；标题 `Feature (Cut-Extrude1)`；`Comment`、`Parent/Child...`、`Configure Feature`、`Delete...`、`Add to Favorites`、`Save Selection`、`Add to New Folder`、`Feature Properties...`、`Change Transparency`；标题 `Body`；`Body Properties...`、`Go To...`、`Create New Folder`、`Hide/Show Tree Items...`、`Collapse Items`、`Customize Menu`。编号 1/2/3/4 分别对应正文里的 context toolbar、带用户定义名称的标题、相关菜单项分组、Customize（读图对照）。 |

**注意**：官方正文没有给出 CommandManager/Task Pane 控件的像素规范；上表数字只用于内部设计
对齐，不是验收标准。两图像素高度相同、页签带都在按钮区下方，和 §2 的“页签在下方”结论一致。

### 9.4 FeatureManager：选中高亮、自动滚动、右键与面包屑

**官方文字**：

- `c_featuremanager_design_tree_response_selections.htm`：
  "When you select an item in the graphics area, the FeatureManager design tree expands and
  scrolls to the selected item. Clicking in the graphics area without selecting an item restores
  the scroll state of the FeatureManager design tree."
  该行为默认开启；关闭路径：`Tools > Options > FeatureManager`，清除
  **Scroll selected item into view**。
- `t_selecting_from_featuremanager.htm`：可单选、多选、非连续选择；Shift 选连续项，Ctrl 选非连续项；
  在设计树空白区域按住拖动可框选/交叉选择；右键（Material 除外）→ `Go To` 按文本查找；
  可用 FeatureManager filter 缩短列表；"When you select items in the FeatureManager design tree,
  the items highlight in the graphics area."
- `r_featuremanager_design_tree_arrow_navigation.htm`：指针在树中时，上/下方向键滚动，左/右方向键
  在树顶折叠/展开或对条目折叠/展开；回滚条选中时上/下方向键移动回滚条。
- `c_featuremanager_design_tree.htm`：设计树是窗口左侧的 outline view；设计树与图形区动态联动。
- `c_selection_breadcrumbs.htm`：默认启用；在图形区选中实体或选中 FeatureManager 节点时出现于
  图形区左上角；打开 PropertyManager、选中注解/尺寸或选中多个实体时不出现；点击图形区空白或按
  `Esc` 移除；可在 `Tools > Options > System Options > Display` 清除
  `Show breadcrumbs on selection` / 启用 `Show breadcrumbs at mouse pointer`；点击面包屑项显示
  相关工具栏；右键显示 context toolbar 与快捷菜单；悬停显示 tooltip 并在图形区高亮对应特征；
  按 `D` 把面包屑/确认角移到指针处；可用 `Tools > Customize > Keyboard` 搜索
  `Move Selection Breadcrumbs, Confirmation Corner` 改键。
- `c_accepting_features.htm` 的确认角文字与 `nxq1498654495362.image` 已在 §8.2；本轮不重复收图。

**截图测量**（PIL + 看图）：

| 图 | 测量 |
|---|---|
| `featuremanager-selection-before.png`（267×679） | 图形区 y=0–213（白底）；分隔线 y=214；管理器图标页签带 y=215–238（24px，`#d4d4d4`）；过滤/树头区域从 y=241；树背景 y=266–660 `#f7f7f7`；底部水平滚动条约 y=662–678。竖向滚动条滑块（浅蓝）x=246–252、y=290–425（约 7×136）。图上两处红色空心圆是官方标注（bbox 约 x=234–263/y=260–289 与 x=234–263/y=415–444），不是 UI。树顶可见根行 `motor casing and switch top plate (ma...`（右侧截断）、History、Sensors、Annotations、Plane1–3、Origin 等。 |
| `featuremanager-selection-after.png`（267×679） | 图形区/分隔线/页签带/树区与 before 同尺寸；**滚动条滑块移到 x=246–252、y=460–597（约 7×138），比 before 下移 170px**。树已滚到下部，可见 `food bowl<1>` … `chute lock<1>`；`chute lock<1>` 行有选中高亮：填充 `#a6c8e3`（166,200,227），bbox x=31–151、y=640–659（121×20，视觉上覆盖图标/文字带）；行外红色椭圆标注 bbox 约 x=13–186/y=636–666，滚动条滑块上方另有红圈 y=443–472。图形区中对应组件呈蓝色高亮（读图）。 |

**看图结论**：Before/After 两图直接展示了正文的 "expands and scrolls to the selected item"：
选中图形区组件后，树的滚动位置改变、目标行进入视口并高亮；`Scroll selected item into view`
就是控制该行为的官方选项。新图只截取 267px 宽的局部，不能据此量出完整设计树/窗口尺寸。
另外同轮看过的 `xrz1512585589764.image`（417×430，未收录）显示 FeatureManager 中
`Top_plate<1>` 蓝色选中行以及右键 context toolbar/E1 下拉框，可作为后续右键菜单参考。

### 9.5 对当前机械 UI 的后续建议（只写建议，本轮不改源码）

以下均为参考对照后的后续行动建议，**不是本轮实现，也不是已验收结论**：

1. Task Pane：若继续完善机械域右侧面板，至少区分“图标条（约 24–26px）+ 标题栏（约 21px）+
   内容区”三层；页签集合应按默认/简化界面区分，并保留官方的显示/隐藏、拖动重排、默认页签设置
   语义。不要把 3DEXPERIENCE 专属页签（如 `Content`）当成所有用户的默认页签。
2. CommandManager：右键菜单应提供官方同名入口 `Use Large Buttons with Text`、`Customize`、
   `Tabs` 的对应行为；自定义页签流程可照官方 `Customize → New Tab → Rename Tab` 与
   `Commands` 类别拖放建模。简化界面只展示 Basic Modeling/Assembly/Drawing Tools 等简化页签。
   没有实现的入口保持显式 pending/禁用，不摆假按钮。
3. 右键快捷菜单：官方菜单结构是 context toolbar + 带用户定义名称的标题 + 相关项分组 +
   `Customize Menu`；短版/长版切换与 `Customize Menu` 的显示/隐藏、重置是正文明确行为。
   若实现 CommandManager 页签右键，应把页签右键菜单与模型/树右键菜单分开建模。
4. FeatureManager：图形区选中应驱动树展开/滚动到目标并高亮目标行，空白点击恢复原滚动状态；
   同时支持 `Scroll selected item into view` 选项开关。设计树选中应在图形区高亮；右键 context
   toolbar、`Go To`、Shift/Ctrl 多选、框选/交叉选择、方向键导航均为官方行为。
5. 面包屑/确认角：保持“默认左上角、选中才出现、部分上下文隐藏、点击空白/Esc 移除”的规则；
   支持点击项显示工具栏、右键 context toolbar+快捷菜单、悬停高亮、`D` 移到指针与可改键；
   这些是 §8.2 与本节文字的共同要求，本轮未做运行验证。

### 9.6 证据分类与未验证

**来自官方帮助正文（2026 英文）**：§9.2–§9.4 所有引用行为（Task Pane 的出现/显示隐藏/
固定/浮动/自定义/简化页签列表/Content 仅 3DEXPERIENCE/拖放；CommandManager 的
`Use Large Buttons with Text`、浮动/停靠、自定义页签、按钮标签、Tabs 显示隐藏、Command
Predictor；快捷菜单与 context toolbar 结构、Customize Menu、默认按钮不可移除、超过 8 个换行；
FeatureManager 选中联动滚动、`Scroll selected item into view`、选择修饰键、方向键导航、
面包屑显示条件与 `D` 键）。

**来自截图测量（必须按图复现）**：§9.1–§9.4 表格中的所有尺寸、bbox、颜色、页签宽/位置、
滚动条滑块位置、选中行填充、红色标注位置、图标数量。复现断言见
`docs/validation-mechanical-ui-r8-reference.md`。

**未验证 / NOT RUN**：

- 未运行 `cargo test` / `cargo build` / `npm test` / `npm run build` / 任何应用；没有本机
  应用界面/GPU/像素验收结论。
- `c_commandmanager.htm` 没有 `Use Large Buttons with Text` 右键菜单、`Customize` 菜单或
  页签列表截图；本节只引用其正文，未验证真实 2026 应用的菜单文字/布局。
- `commandmanager-default-tabs.png` 右端第 6 个页签被裁断（只见 `SO…` 左右），完整名称未验证。
- `taskpane-view-palette-content.png` 来自 2026 帮助页，但图中无版本水印，可能是官方复用的
  旧版插图；不能据此断言 2026 实际界面的像素与图标集。
- `taskpane-default-interface.png` / `taskpane-simplified-interface.png` 是 3DEXPERIENCE
  已连接用户截图；非 3DEXPERIENCE 用户的完整默认页签集未验证。
- `kuf`/`ryc` 两图是局部截图，无法推出完整窗口/设计树尺寸；`after` 图中图形区蓝色高亮位置的
  精确 bbox 未逐像素测量，只作了读图确认。
- 未核对当前机械域实现与这些官方行为的逐项差异；§9.5 只是后续建议。官方帮助未给出控件
  像素规范，本文数字只用于内部设计对齐。

### 9.7 机器可读新增

- `docs/reference/solidworks-2026/manifest.json`：末尾追加 6 条（本地文件、官方图片 URL、
  帮助页 URL、标题、日期、尺寸、格式、SHA-256、bytes），共 **24 条**；原有 18 条字段未改。
- 本轮未修改 `docs/reference/solidworks-2026/ui-spec.json`；如需机器可读的 r8 切片，后续再
  追加（避免在未要求时改动旧参考结构）。
- `docs/validation-mechanical-ui-r8-reference.md`：本轮采集/测量/失败页/未运行记录。

## 10. 第 14 轮补充参考：CommandManager 页签自定义/顺序、快捷菜单图标、Heads-up 完整组（2026-12-25）

> **本节是第 14 轮追加。** 第 1 轮 12 张 + 第 5 轮 6 张 + 第 8 轮 6 张 = 24 张；本轮再追加
> **5 张**，参考库现共 **29 张**。原有 24 条 manifest 条目与图片字节未改动。本轮只读官方
> 2026 英文帮助页、只新增参考图/文档，**未改应用源码、测试、i18n 或依赖**，未运行任何
> 测试/构建，未使用系统截图工具。下文像素仍来自官方帮助插图，不是本机应用运行截图。

### 10.1 新增图片与帮助页（5 张）

来源均为 `https://help.solidworks.com/2026/english/`；采集日期 2026-12-25（Asia/Shanghai）；
方法同 §1（浏览器 UA curl → `__NEXT_DATA__` → `props.pageProps.helpContentData.helpText` →
下载 `*.image` 原始字节，未裁剪/未重编码）。完整 URL、尺寸、SHA-256、bytes 见 `manifest.json`
末尾 5 条。

| 本地文件 | 帮助页 | 官方图片（末尾） | 尺寸 | 画面内容（已用 `read_image` 看图） |
|---|---|---|---|---|
| `shortcut-menu-sketch-long.png` | `c_shortcut_menus.htm` | `bys1467313901403.image` | 252×811 | 草图快捷菜单的**长版**：每项左侧图标 + 名称，底部 `More Dimensions`（子菜单箭头）与 `Customize Menu` |
| `context-toolbar-customize-commands.png` | `t_Customizing_Context-Sensitive_Toolbars.htm` | `phs1467378138279.image` | 260×410 | Customize 对话框的 `Commands` 页：上方 `Buttons` 命令图标网格；下方 `Graphics Area` 框内是灰显的默认 context toolbar 按钮 |
| `heads-up-view-toolbar-default.png` | `c_simplified_interface.htm` | `jzc1728486413600.image` | 338×20 | Default interface 的 Heads-up View toolbar：10 个图标 + 5 个下拉箭头，末尾为彩色球/铅笔、彩色球+场景底板、显示器三组 |
| `heads-up-view-toolbar-simplified.png` | `c_simplified_interface.htm` | `oop1728486008898.image` | 337×19 | Simplified interface 的 Heads-up View toolbar：11 个图标簇 + 3 个下拉箭头；**没有** default 图的 appearance/scene/view settings 三组 |
| `manager-pane-customize-tabs.png` | `WhatsNew/c_wn2026_ui_hide_show_manager_pane_tabs.htm` | `WhatsNew/jog1751302670093.image` | 640×360 | 2026 What's New：左侧 Manager Pane 页签右键自定义弹窗 `Customize Manager Pane Tabs`，两个并排状态（5 个页签复选框，DimXpertManager 可取消勾选） |

同轮已看图但**未收录**的官方候选：

- `lvm1467313836372.image`（252×261，草图快捷菜单短版）与 `bys` 成对；受 5 张上限取舍。
- `edw1467378375044.image`（260×290，Customize 对话框 + 拖入 context toolbar 的绿色加号指针）；
  未收录，正文已说明“默认按钮不可移除/重排、追加在默认按钮之后”。
- `pku1713551885220.image`（500×180，188 帧）、`hfq1713552831872.image`（500×300，205 帧）、
  `lbg1713553730369.image`（500×400，342 帧）：`swtutorialonline/c_tut_CommandManager.htm`
  的官方**动画 GIF**，分别演示显示/隐藏 CommandManager、自定义 CommandManager、浮动/停靠。
  它们是 GIF 不是 PNG，未纳入 manifest；本轮只读取其帧作为文字/菜单项旁证（见 §10.2）。
- `jei1495479650491.image`（20×20，View Orientation flyout 小图标）、`pzo1467908860958.image`
  （20×20，SmartMates 图标）等 20×20 级小图标；不是界面截图，未收。

### 10.2 CommandManager：页签右键、自定义与顺序

**官方文字**（2026 英文帮助）：

- `c_commandmanager.htm`：
  - "The CommandManager is a context-sensitive toolbar that dynamically updates based on the toolbar
    you want to access. By default, it has toolbars embedded in it based on the document type."
  - "When you click a tab below the CommandManager, it updates to show that toolbar."
  - "To change the descriptions and size of the buttons, right-click in the CommandManager and
    select or clear **Use Large Buttons with Text**." 同一选项也在 `Tools > Customize > Toolbars`。
  - "Use Ctrl+Page Up and Ctrl+Page Down to scroll through the CommandManager tabs."
  - 浮动："Drag the CommandManager by its tab. It becomes a separate floating window."；停靠图标
    `Dock above` / `Dock left` / `Dock right`；"Double-click the floating CommandManager to revert
    to the last docking position."
  - 新建自定义页签："Right-click a CommandManager tab and click **Customize**." → "In the
    CommandManager, right-click the **New Tab** that appears **to the right of the current tabs**
    and click **Rename Tab**." → 输入名称 → `OK`。**新页签出现在现有页签右侧**，这是正文明确
    给出的唯一页签插入顺序。
  - 添加按钮："In the Customize dialog box, on the Commands tab, select a category that contains
    tool buttons to add." "You can combine tool buttons from multiple categories on one custom
    CommandManager tab." "Drag the buttons to the CommandManager tab." `OK`。
  - 改按钮标签：右键按钮 → `Show Text`、`Text Below`、`Begin a Group`、`Delete`；清除
    `Text Below` 时名称显示在按钮旁，勾选时显示在按钮下方。
  - 显示/隐藏页签："Right-click a CommandManager tab and click **Tabs**. Select a tab to display
    or clear a tab to hide the tab."
  - `Enable CommandManager`：`Tools > Customize > Toolbars` 勾选，或右键窗口边框勾选。
- `HIDD_CUSTOMIZE_TOOLBARS.htm`：
  - `Reset to Defaults` 可 "Reset all options on the Toolbars tab to the factory defaults"、
    "Reset the CommandManager to the factory defaults"、"Reset all customizations on all tabs to
    the factory defaults"。
  - `Enable CommandManager`、`Use large buttons with text`。
  - `Lock CommandManager and toolbars`：已停靠时勾选后不能取消停靠，未停靠时勾选后不能停靠。
  - `Quick Access Tools`：`Show in the Menu Bar` / `Show in the CommandManager`；后者把 Quick
    Access Tools 放在 CommandManager 左侧；Quick Access Tools 不能关闭。
- `t_smartmates_access.htm`：右键 CommandManager 选择 `Customize`；在 `Commands` 页选
  `Assembly` 类别，把 SmartMates 拖到 Assembly CommandManager，`OK`。
- `swtutorialonline/t_tut_weldments_parts.htm`：
  "To add the Weldments tab to the CommandManager, right-click a tab in the CommandManager and
  under **Tabs**, select Weldments from the list."
- `swtutorialonline/c_tut_CommandManager.htm`：
  - "The CommandManager appears at the top of the graphics window by default."
  - 显示/隐藏：`right-click anywhere above the graphics area and select Enable CommandManager`；
    其余正文为 "You can customize the CommandManager to meet your requirements." 与
    "You can float and dock the CommandManager in various locations."（均配官方动画）。

**教程动画帧的旁证（非 PNG，未收图）**：`hfq1713552831872.image` 的第 102 帧（500×300）可见
CommandManager 页签右键菜单，条目为 `Enable CommandManager`（勾选）、`Use Large Buttons with
Text`（勾选）、`Tabs ▸`、`Toolbars ▸`、`Customize...`；`Tabs` 子菜单可见 `Assembly`、
`Layout`、`Sketch`、`Sketch Ink`、`Markup`、`Evaluate`、`Render Tools` 等带勾选项（子菜单
可能被 500×300 画面截断，**不能视为完整列表**）。同页帧中装配文档页签可见
`Assembly`、`Layout`、`Sketch`、`Evaluate`、`Lifecycle and Collaboration`。这些是 2026 官方
教程动画画面，不是本轮新增图片；**未验证**动画帧与 2026 正式版 UI 的逐像素一致性。

**Manager Pane 页签（左侧管理器窗格，非 CommandManager）**：

- `c_management_panel.htm`：`Hiding and Showing Manager Pane Tabs` →
  "Right-click any Manager Pane tab and click Customize. In the dialog box, specify the tabs to
  hide or show."
- 2026 What's New `c_wn2026_ui_hide_show_manager_pane_tabs.htm` 重复同一操作，并配新图
  `manager-pane-customize-tabs.png`。图中弹窗标题为 `Customize Manager Pane Tabs`，复选框依次为
  `FeatureManager Design Tree`、`PropertyManager`、`ConfigurationManager`、`DimXpertManager`、
  `DisplayManager`；右图取消勾选 `DimXpertManager`。**这是左侧 Manager Pane，不是
  CommandManager 页签**；只能作为“页签右键 → Customize → 复选显示/隐藏”的官方 2026 新图对照。

**无 PNG 说明**：本轮没有找到 CommandManager 页签右键菜单或 Customize 对话框的官方 **PNG**
截图；`c_commandmanager.htm` 的 5 张图仍是 §1/§9 已收的 2 张 + 3 个 29×29 docking 图标；
`HIDD_CUSTOMIZE_TOOLBARS.htm` 只有 `kbv1484758290108`（20×20 Touch Mode 图标）与
`lgh1470851264466`（20×20 Options flyout 图标）。因此“Enable CommandManager / Use Large
Buttons with Text / Tabs / Toolbars / Customize...”右键菜单目前只有**教程 GIF 帧**旁证，未收 PNG。

**页签顺序结论**：官方正文只明确（a）新自定义页签出现在现有页签**右侧**；（b）可用 `Tabs`
勾选显示/隐藏；（c）`Ctrl+Page Up/Page Down` 滚动页签。**未找到**官方关于“拖动重排
CommandManager 页签”或固定页签排序规则的文字；本节能确认的只有上述三点，不推断其它顺序。

### 10.3 快捷菜单 / Context Toolbar：图标与自定义

**官方文字**：

- `c_shortcut_menus.htm`：右键位置为 model geometry、FeatureManager design tree、window
  borders；快捷菜单包含 "A context toolbar of frequently used commands"、标题、用户自定义名称、
  相关菜单项分组与自定义入口。默认显示短版；点击箭头显示含全部可用项的**长版**。可自定义：
  "Hide and show menu items"、"Show all menu items"、"Reset menus to the system default"。
  Sketch Entities flyout 使用紧凑网格以避免多余鼠标移动，可单击中键滚轮滚动。
  该页 4 张图：`ydd1467313075618`（§8 已收的标注总图）、`puw1522078590940`（5×8 展开箭头）、
  `lvm1467313836372`（短版）、`bys1467313901403`（长版，本轮收录）。
- `c_context_toolbars.htm`：选中图形区或 FeatureManager 中的项时出现 context toolbar，工具是
  以前快捷菜单项的子集；context toolbar 显示时右键可看附加菜单项；键盘 `Shift+F10` 或菜单键
  打开快捷菜单，方向键导航，`Enter` 执行，`Esc` 关闭；context toolbar **单独**出现在图形区
  （无快捷菜单）时不支持键盘导航。该页 2 张图 `iis1512585264348` / `xrz1512585589764` 已在
  §9 看过、未收录。
- `t_Customizing_Context-Sensitive_Toolbars.htm`：选中特征 → 右键 context toolbar →
  `Customize`；对话框打开到 `Commands` 页；右侧 `Buttons` 区域下方出现一个框，显示默认
  context toolbar 按钮为不可用（`the default context toolbar buttons shown as unavailable`）；
  **不能移除或重排默认按钮**；框的标签说明它来自 FeatureManager design tree 还是 graphics
  area；从类别把按钮拖入后，软件把按钮放在默认按钮**之后**；超过 8 个自动换到下一行；
  拖出可移除已添加按钮；`OK`。
- `HIDD_CUSTOMIZE_TOOLBARS.htm` 的 `Context toolbar` 选项：`Show on selection`、
  `Show quick configurations`、`Show quick mates`、`Show flip alignment and lock rotation after
  quick mates`、`Show in shortcut menu`。

**截图测量**（PIL + `read_image`；原点左上，坐标为官方插图原图像素）：

| 图 | 测量 |
|---|---|
| `shortcut-menu-sketch-long.png`（252×811，新） | 四边 1px 边框 `#838383`（(131,131,131)）；内部底 `#f7f7f7`（247,247,247）。图标列约 x=5–28，文字从 x≈38 开始；正文行按约 **24px** 等距排列，共 33 行文字带（y≈12–797）；长版底部可见 `More Dimensions`（带子菜单箭头）与 `Customize Menu`。看图逐项可见 `Box Selection`、`Lasso Selection`、`Select`、`Extend Entities`、`Redraw`、`Line`、`Corner Rectangle`、`Center Rectangle`、`3 Point Corner Rectangle`、`3 Point Center Rectangle`、`Parallelogram`、`Straight Slot`、`Centerpoint Straight Slot`、`3 Point Arc Slot`、`Centerpoint Arc Slot`、`Polygon`、`Circle`、`Perimeter Circle`、`Centerpoint Arc`、`Tangent Arc`、`3 Point Arc`、`Ellipse`、`Partial Ellipse`、`Parabola`、`Conic`、`Spline`、`Style Spline`、`Equation Driven Curve`、`Point`、`Centerline`、`Midpoint Line`。 |
| `context-toolbar-customize-commands.png`（260×410，新） | 对话框局部，背景白；顶部 `Buttons` 标签下为约 7 列命令图标网格；下部 `Graphics Area` 框（约 y=300–400）内为灰显的默认 context toolbar 图标，框内图标被浅蓝（约 210,232,254）高亮/悬停；框标题 `Graphics Area` 与正文“标签说明来源是 graphics area 还是 FeatureManager”一致。 |

**结论**：快捷菜单的图标列 + 文字标签、短版/长版切换、底部 `Customize Menu` 都有 2026 官方
长版图直接展示；context toolbar 自定义的“默认按钮不可移除/重排、添加按钮追加在默认按钮后、
超过 8 个换行”由正文明确规定，图 `phs` 展示 `Commands` 页与 `Graphics Area` 不可用默认项框。

### 10.4 Heads-up View Toolbar：完整组与简化组

**官方文字**：

- `c_heads_up_view_toolbar.htm`（`c_heads_up_view_toolbar_display.htm` 为同正文别名）：
  - "A transparent toolbar in each viewport provides all the common tools required for manipulating
    the view."
  - 自定义视图/相机视图出现在 `View Orientation` flyout；该 toolbar 取代与 reference triad
    关联的 view pop-up menu。
  - 自定义：`Tools > Customize` → `Toolbars` 页 → 勾选/清除 `View (Heads-Up)`；`Commands` 页
    从类别拖按钮到 toolbar（正文建议搜索 `Flyout Toolbars` 与 `View` 类别）；**拖动按钮可重排**；
    把按钮拖离 toolbar 可移除；也可用 `View > Toolbars > View (Heads-Up)` 显示/隐藏。
  - 该页 2 张图：`pzf1467141930776`（373×20，§1 已收）与 `jei1495479650491`（20×20，View
    Orientation flyout 小图标，未收）。
- `c_simplified_interface.htm`：
  - "For parts and assemblies, the Heads-up View toolbar contains tools to manipulate views. It
    does not include appearances, scenes, or view settings."
  - 表格两张图：Simplified interface = `oop1728486008898`（337×19，本轮收录）；
    Default interface = `jzc1728486413600`（338×20，本轮收录）。
- `t_assemblies_default_mate_types.htm`：
  "To display temporary axes, expand **Hide/Show Items** (Heads-up View toolbar) and click
  **View Temporary Axes**."（确认 Hide/Show Items 是 Heads-up 上的可展开按钮）
- `t_changing_cartoon_settings.htm`：
  "In the Heads-up View toolbar, expand **View Settings** and click RealView and Cartoon."
- `c_cartoon_rendering_in_RealView.htm`：
  "In the Heads-up View toolbar, expand **View Settings** and click RealView." / "…click Cartoon."

**截图测量**（PIL + 看图）：

| 图 | 测量 |
|---|---|
| `heads-up-view-toolbar-default.png`（338×20，新） | 透明底 PNG（RGBA）；按列聚类得到 **10 个图标簇 + 5 个下拉箭头**。图标簇 x≈(8–25)、(33–51)、(60–77)、(86–103)、(112–129)、(153–169)、(192–209)、(232–250)、(257–275)、(298–315)；箭头在 x≈(138–142)、(178–182)、(218–222)、(284–288)、(324–328)。末尾三个图标在图上分别呈“彩色球+铅笔”“彩色球+场景底板”“显示器”，对应正文提到的 appearances、scenes、view settings 三组；`View Settings` 的按钮名由 `t_changing_cartoon_settings.htm` 与 `c_cartoon_rendering_in_RealView.htm` 确认。看图还可见前部放大镜（适合/区域）、上一视图、剖面、视图定向、显示样式、眼睛（Hide/Show）。 |
| `heads-up-view-toolbar-simplified.png`（337×19，新） | 透明底 PNG（RGBA）；**11 个图标簇 + 3 个下拉箭头**。图标簇 x≈(4–22)、(33–44)、(56–74)、(81–99)、(108–125)、(133–151)、(160–177)、(201–217)、(240–257)、(266–283)、(306–323)；箭头在 x≈(186–190)、(226–230)、(292–296)。图像中没有 default 图末尾的彩色球/铅笔、彩色球+场景底板、显示器三组，与正文“不包含 appearances, scenes, or view settings”一致。 |
| `heads-up-view-toolbar.png`（373×20，§1 旧图，复述） | 按列聚类得到 11 个图标簇 + 5 个下拉箭头；比 default 34px 版多出 `View Annotation` 类图标（看图：闪电+字母 A）；与 §9 的 CommandManager 图同属官方插图但不能互推文档类型/默认按钮集。 |

**结论**：2026 官方明确把 Heads-up 分成 Default 与 Simplified 两种；Simplified 对零件/装配
不含 appearances、scenes、view settings。Default 图的末尾三组在图像上与正文三词对应；
`Hide/Show Items` 与 `View Settings` 均可展开，且各自有独立页面正文佐证。Heads-up 的按钮
可拖入、拖出、重排；`View (Heads-Up)` 可整体显示/隐藏。官方未给出像素规范，上表尺寸仅作
内部设计对齐。

**未验证 / 无图**：

- `c_heads_up_view_toolbar.htm` 正文没有逐一列出全部按钮的官方名称；`Hide/Show Items` 与
  `View Settings` 由其它页面确认；**appearance / scene 两个按钮的精确官方名称**（例如是否带
  `Edit` 前缀）未在已读 2026 页面正文中确认，图上只按图标语义与 `appearances, scenes` 文字对应，
  标为未验证。
- 旧图 `heads-up-view-toolbar.png`（373×20）与 default 图（338×20）图标集不同（文档类型/上下文
  不同）；不能把任一图当作“所有文档类型的唯一完整按钮列表”。
- 未找到 `c_heads-up_view_toolbar.htm` 之外的独立 Heads-up 完整组带文字标注截图；本轮的
  default/simplified 条带本身无文字标签。

### 10.5 对后续轮次的参考要点（只写建议，本轮不改源码）

以下均为参考对照后的后续行动建议，**不是本轮实现，也不是已验收结论**：

1. CommandManager 页签右键菜单：官方教程动画可见 `Enable CommandManager`、
   `Use Large Buttons with Text`、`Tabs ▸`（带复选）、`Toolbars ▸`、`Customize...`；正文流程为
   `Customize → New Tab（出现在现有页签右侧）→ Rename Tab`、`Tabs` 显示/隐藏、`Commands`
   拖入按钮，以及 `Reset CommandManager to factory defaults`。后续实现应把页签右键菜单与
   模型/树右键菜单分开建模；没有实现的入口显式 pending/禁用。
2. 快捷菜单/context toolbar：快捷菜单是“context toolbar + 标题 + 分组 + Customize Menu”；
   短版默认、可展开长版；context toolbar 默认按钮不可移除/重排，新按钮追加在后，>8 个换行，
   对话框明确标注来源（graphics area / FeatureManager）。这可以作为后续右键菜单与自定义
   面板的官方参照。
3. Heads-up：Default 与 Simplified 的按钮集不同（Simplified 无 appearance/scene/view
   settings）；`Hide/Show Items` 与 `View Settings` 是可展开 flyout；toolbar 支持 `View
   (Heads-Up)` 整体开关、拖入/拖出/重排按钮。若后续实现 Heads-up，应保留这些语义，不要用
   同一套固定按钮冒充两种界面。
4. 页签顺序：只按官方已确认的“新自定义页签位于现有页签右侧”与 `Tabs` 显隐、`Ctrl+Page
   Up/Down` 滚动建模；**不要**把“可拖动重排页签”写成官方行为（未找到依据）。
5. 2026 Manager Pane 图（`manager-pane-customize-tabs.png`）展示的是左侧管理器页签复选弹窗，
   不是 CommandManager；后续若参考该弹窗，应注明其目标对象是 Manager Pane。

### 10.6 证据分类与未验证

**来自官方帮助正文（2026 英文）**：§10.2–§10.4 引用的所有行为（CommandManager 的右键
`Use Large Buttons with Text` / `Customize` / `Tabs` / `New Tab` 右侧插入 / `Rename Tab` /
`Commands` 拖放 / `Enable CommandManager` / 浮动停靠 / `Ctrl+Page Up/Down`；
`HIDD_CUSTOMIZE_TOOLBARS` 的 Reset / Lock / Quick Access 位置；`t_smartmates_access` 的
右键 CommandManager → Customize；`t_tut_weldments_parts` 的右键页签 → Tabs；
`c_shortcut_menus` 的短/长版与 Customize；`c_context_toolbars` 的键盘访问；context toolbar
自定义的默认按钮不可移除/重排、追加在后、>8 换行；Heads-up 的透明 toolbar / 自定义 / 重排 /
`View (Heads-Up)` 开关、`Hide/Show Items` 与 `View Settings` flyout；Simplified 不含
appearances/scenes/view settings；Manager Pane 页签隐藏/显示）。

**来自截图/动画帧（必须按图复现）**：§10.1–§10.4 的所有尺寸、行距、图标簇坐标、颜色、
页签/弹窗布局、菜单条目；`bys`/`phs`/`jzc`/`oop`/`jog` 的测量可复现断言见
`docs/validation-mechanical-ui-r14-reference.md`。教程 GIF 帧仅作旁证，**未纳入 manifest**。

**未验证 / NOT RUN**：

- 未运行 `cargo test` / `cargo build` / `cargo check` / `npm test` / `npm run build` / 任何应用；
  没有本机应用界面/GPU/像素验收结论。
- 没有 CommandManager 页签右键菜单或 Customize 对话框的官方 2026 **PNG**；只有教程 GIF
  帧（`hfq1713552831872.image` 等），未收图。
- 2026 普通帮助中 `c_customizing_commandmanager.htm`、`c_context_menus.htm`、
  `c_heads-up_view_toolbar.htm`（连字符版）、`t_using_heads-up_view_toolbar.htm`、
  `c_view_orientation_dialog.htm`、`c_hide_show_items.htm`、`c_commandmanager_tabs.htm`、
  `t_ordering_commandmanager_tabs.htm` 等候选页返回 `This page cannot be found`（HTTP 200 但
  `helpContentData` 为 ErrorTitle/ErrorMessage）；未采用。
- 未找到官方“拖动重排 CommandManager 页签”的文字或图；未验证页签排序规则。
- 未验证 Heads-up 的 appearance/scene 按钮精确官方名称（正文只以 `appearances, scenes, or
  view settings` 成组提及）；未验证不同文档类型/DPI 下的图标集差异。
- `manager-pane-customize-tabs.png` 是 Manager Pane 页签弹窗，不是 CommandManager 页签菜单。
- 未核对当前机械域实现与这些官方行为的逐项差异；§10.5 只是后续建议。

### 10.7 机器可读新增

- `docs/reference/solidworks-2026/manifest.json`：末尾追加 5 条（本地文件、官方图片 URL、
  帮助页 URL、标题、日期、尺寸、格式、SHA-256、bytes），共 **29 条**；原有 24 条字段未改。
- 本轮未修改 `docs/reference/solidworks-2026/ui-spec.json`。
- `docs/validation-mechanical-ui-r14-reference.md`：本轮采集/测量/失败页/未运行记录。

## 11. 第 15 轮补充参考：FeatureManager 右键/上下文工具栏与 CommandManager Reset/Enable/Tabs 复核（2026-12-25）

> **本节是第 15 轮追加。** 此前 29 张 + 本轮 **2 张** = 参考库现共 **31 张**。原有 29 条 manifest
> 条目与图片字节未改动。本轮只读官方 2026 英文帮助、只新增参考图/文档，**未改应用源码、测试、
> i18n 或依赖**，未运行任何测试/构建，未使用系统截图工具。下文像素来自官方帮助插图，不是本机
> 应用运行截图。

### 11.1 新增图片与帮助页（2 张）

来源均为 `https://help.solidworks.com/2026/english/SolidWorks/sldworks/`；采集日期 2026-12-25
（Asia/Shanghai）；方法同 §1（浏览器 UA curl → `__NEXT_DATA__` →
`props.pageProps.helpContentData.helpText` → 下载 `*.image` 原始字节，未裁剪/未重编码）。
完整 URL、尺寸、SHA-256、bytes 见 `manifest.json` 末尾 2 条。两张图在 §9 曾看过但未收录
（见 §9.1 末尾），本轮补收；**不是**已有 manifest 图片的重复。

| 本地文件 | 帮助页 | 官方图片（末尾） | 尺寸 | 画面内容（已用 `read_image` 看图） |
|---|---|---|---|---|
| `featuremanager-context-toolbar.png` | `c_context_toolbars.htm` | `xrz1512585589764.image` | 417×430 | FeatureManager（装配）树局部：顶部管理器页签图标、过滤框；树根 `casting (Part1<Display State-1>)`，其下 History、Sensors、Annotations、Front/Top/Right、Origin；`Top_plate<1> -> (E1<<E1>_Displ...` 行为蓝色选中高亮；选中行右侧浮出 context toolbar（顶部 `E1` 下拉框 + 两行图标，右侧带下拉箭头）。 |
| `graphics-area-context-toolbar.png` | 同上 | `iis1512585264348.image` | 615×351 | 图形区局部：白色背景上的支架零件，顶面被选中呈青色高亮；选中处上方浮出 context toolbar（顶部 `E1` 下拉框 + 三行图标）。 |

同轮已读取正文、**未新增图片**的页面：

- `c_context_toolbars.htm` 有效（**非 404**），2 张图即上表两张。
- `t_Editing_Features.htm`、`c_Suppress_and_Unsuppress_Features.htm`、
  `c_reordering_features_dragging.htm`、`t_delete.htm`、`c_fmdt_favorites.htm`、
  `c_featuremanager_design_tree_overview.htm`、`c_viewing_feature_relationships.htm`、
  `t_Configure_Feature_Command.htm`、`t_purge_unused_features.htm` 均有效，见 §11.2。
- `t_featuremanager_design_tree.htm`、`t_commandmanager.htm`、
  `c_customizing_commandmanager.htm` 返回 HTTP 200 但 `helpContentData` 为
  `This page cannot be found.`，未采用。
- `c_commandmanager.htm`、`c_user_interface_customization.htm`、`c_managing_toolbars.htm`、
  `c_toolbars.htm` 有效；`c_commandmanager.htm` 图片仍为 §10 记录的 5 张，无新增见 §11.3。

### 11.2 FeatureManager 特征右键菜单与 context toolbar

**官方正文（2026 英文）**：

- `c_context_toolbars.htm`：
  - "When you select items in the graphics area or FeatureManager design tree, context toolbars
    appear and provide access to frequently performed actions for that context."
  - "The tools in the context toolbar are a subset of items previously found on the shortcut
    menus."
  - "You can right-click while the context toolbar is displayed and see the additional menu items
    that relate to the currently selected item."
  - "Context toolbars are available for parts, assemblies, and sketches."
  - 键盘：`Shift+F10` 或菜单键打开快捷菜单；方向键导航；`Enter` 执行；`Esc` 关闭；context toolbar
    **单独**出现在图形区（无快捷菜单）时不支持键盘导航。
  - `Tools > Customize`（或窗口边框右键 `Customize`）→ `Toolbars` → `Context toolbar` 选项：
    `Show on selection`（选中 feature 时显示）、`Show quick configurations`、`Show quick mates`、
    `Show flip alignment and lock rotation after quick mates`、`Show in shortcut menu`
    （"Displays the context toolbar when you right-click a feature to display a shortcut menu."）。
- `t_Editing_Features.htm`：
  - "Right-click a feature in the FeatureManager design tree or the graphics area and select
    **Edit Feature** from the context toolbar."
  - "You can also right-click a sketch and select **Edit Sketch** from the context toolbar."
  - 也可 `Edit > Definition`；"Depending on the selected feature type, the appropriate
    PropertyManager appears."；`OK` 接受修改。
  - 同页列出：改定义/草图/属性、查看父子关系、Instant3D、改重建顺序（Use Drag and Drop
    Features）、回滚到某特征之前。
- `c_Suppress_and_Unsuppress_Features.htm`：
  - 抑制后特征从模型消失、在 FeatureManager 树中显示为灰色；子特征一并抑制。
  - 右键树中特征 → `Suppress`（多配置时仅当前配置）；或 `Properties` → 勾选 `Suppressed`。
  - 解除抑制：选中被抑制特征 → 右键 `Unsuppress`，或 `Properties` → 清除 `Suppressed`；
    若选中特征为其它特征的子项，父特征也被解除抑制。
- `c_rollback_bar.htm`（§8.3 已记录，不重复收图）：可用 FeatureManager rollback bar 或快捷菜单
  临时回滚；命令含 `Roll forward`、`Roll to previous`、`Roll to the end of the FeatureManager
  design tree`、回滚到被吸收特征、删除回滚后特征及其依赖项。已有
  `rollback-bar-context-menu.png` 展示 `Roll Forward / Roll to Previous / Roll to End / Delete`。
- `c_reordering_features_dragging.htm`：
  - "You can change the order in which features are rebuilt by dragging them in the
    FeatureManager design tree."
  - 拖动时经过的项高亮，释放后落在当前高亮项的正下方；合法/非法时显示不同指针。
  - "A reorder operation is legal as long as the parent feature precedes its child feature."
  - 可创建文件夹并把特征拖入文件夹。
- `t_delete.htm` + `c_fmdt_favorites.htm`：
  - `t_delete.htm`：在图形区或 FeatureManager 树选中一个或多个项 → `Delete`（Standard 工具栏）、
    `Edit > Delete` 或按 `Delete` 键；有依赖特征时出现 `Confirm Delete` 对话框（可删全部
    absorbed/child 特征，或指定删/留）；遗留 dangling 特征在 FeatureManager 中以警告/错误高亮。
  - `c_fmdt_favorites.htm` 明确右键 `Delete`：右键 Favorites 文件夹中的项 → `Delete` 会从零件/
    装配中永久删除；右键项 → `Add to Favorites` / `Remove from Favorites`。
  - **注意**：`t_delete.htm` 没有把“右键特征 → Delete”作为步骤写出；右键 `Delete` 的明确正文
    证据来自 Favorites 文件夹上下文。
- 其它已确认的树右键项：
  - `c_featuremanager_design_tree_overview.htm`：右键特征 → `Parent/Child`；右键 `Equations` /
    `Annotations` / `Material` / `Origin` 等文件夹/项打开相应操作；拖动项可改创建顺序。
  - `t_Configure_Feature_Command.htm`：在 FeatureManager 树或图形区右键特征/草图/配合 →
    `Configure Feature`（打开 Modify Configurations 对话框）。
  - `t_purge_unused_features.htm`：在树顶或 ConfigurationManager 的页签右键文件名 →
    `Purge Unused Features`。
  - `c_viewing_feature_relationships.htm`：右键树中第一项（零件/装配）→ context toolbar 或
    `View > User Interface` → `Dynamic Reference Visualization (Parent)` / `(Child)`；
    悬停带引用特征时显示父子箭头。

**截图结论**：

- 本轮 2 张官方 PNG 直接展示 2026 帮助中 `Context Toolbars` 页的两种 context toolbar：
  FeatureManager 树选中项（`featuremanager-context-toolbar.png`，装配树 + 选中组件行）与图形区
  选中面（`graphics-area-context-toolbar.png`）。它们证明“选中即出现 context toolbar、右键可看
  附加菜单项”的官方图示，但**画面是图标工具条，不是带 `Edit Feature` / `Suppress` / `Rollback` /
  `Delete` / `Reorder` 文字的完整右键菜单**。
- `t_Editing_Features.htm` 的 `jkv1482505143989`（Edit Feature）、`syj1471357593016`（Edit
  Sketch）、`ghy1608673255360`（OK）均为 20×20 小图标，不是菜单截图，未收录。
- `c_Suppress_and_Unsuppress_Features.htm` 3 张图（`itc1496409661075`、`blm1497553908760`、
  `xir1450447660161`）均为功能图标，未收录。
- `c_reordering_features_dragging.htm` 的 4 张图为 `bin1470332939716`（14×14）、
  `vtx1450450943017`（32×32）合法/非法指针图标、`svq1450450944038`（121×137 GIF）示例与
  `tud1470332939716`（404）；无 PNG 右键菜单/截图，未收录。
- `c_featuremanager_design_tree_overview.htm` 的 `oml1450372963145`（20×20 Favorites 图标）、
  `iqo1753280200330` / `vfq1753279740327`（20×20 2026 生命周期 Lock/Unlock 图标）等均为小图标，
  未收录；没有右键菜单截图。

**无图 / 未验证**：

- **未找到**官方 2026 PNG 展示 Part 特征（如 `Cut-Extrude1`）的完整右键菜单条目列表；正文确认
  了 `Edit Feature`、`Edit Sketch`、`Suppress`、`Unsuppress`、`Properties`、`Parent/Child`、
  `Configure Feature`、`Add to Favorites` / `Remove from Favorites`、`Purge Unused Features`、
  `Delete`（Favorites 上下文及通用 Delete 命令）和拖拽重排；`Rollback` 由 §8 的 rollback bar
  快捷菜单图覆盖。**不能**据现有图断言特征右键菜单的完整条目、顺序或像素布局。
- `featuremanager-context-toolbar.png` 的选中项是装配组件 `Top_plate<1>`，不是零件特征；只能
  作为 FeatureManager context toolbar 的装配树示例，不是零件特征右键菜单证明。
- 未验证 `t_Editing_Features.htm` 等正文中的 “Edit Feature from the context toolbar” 与 2026
  正式版右键菜单的实际渲染逐像素一致。

### 11.3 CommandManager Enable / Reset / 自定义页签（本轮复核，不重复 §10）

§10.2 已记录 `c_commandmanager.htm`（`Enable CommandManager`、`Use Large Buttons with Text`、
`Customize`、`New Tab` / `Rename Tab`、`Tabs`、`Commands` 拖放、浮动/停靠、`Ctrl+Page Up/Down`）
与 `HIDD_CUSTOMIZE_TOOLBARS.htm`（`Reset to Defaults` 三种重置、`Enable CommandManager`、
`Use large buttons with text`、`Lock CommandManager and toolbars`、Quick Access 位置）的官方正文；
此处**不重复引用**。本轮复核补充：

- `c_commandmanager.htm` 仍有效（2026 英文），图片仍为 5 张：`gub1753729216777.image`（§10 已收的
  Features/Sketch 页签图）、`dmn1753730126876.image`（§10 已收的 Command Predictor 页签图）、
  `ryc1450448376740` / `sue1450448377220` / `hbg1450448377795`（3 个 29×29 GIF docking 图标）。
  **仍没有** `Reset to Defaults`、`Enable CommandManager`、`Tabs` 或 `Customize` 对话框的官方 PNG。
- `c_tut_CommandManager.htm`（3DEXPERIENCE tutorials 2026）仍为 1 张已收 PNG
  `gub1753729216777.image` + 3 个动画 `pku1713551885220`（188 帧）、`hfq1713552831872`
  （205 帧）、`lbg1713553730369`（342 帧）；动画不是 PNG，未收。
- 候选页 `t_commandmanager.htm`、`c_customizing_commandmanager.htm` 本轮再次确认 HTTP 200 但
  `helpContentData.ErrorTitle = This page cannot be found.`；`t_featuremanager_design_tree.htm` 同样。
- `c_user_interface_customization.htm` 有效、无图；目录列出 `Customize Menus`、`Shortcut Menus`、
  `Customizing Context-Sensitive Toolbars`、键盘快捷键等，**没有**独立的 CommandManager Reset/
  Enable/Tabs 主题。`c_managing_toolbars.htm` 有效、无图，只说明 Customize 对话框可把按钮加到
  CommandManager，未给出 Reset/Enable/Tabs 截图。
- 2026 What's New `WhatsNew/c_wn_ui.htm`（User Interface）目录 7 个主题：Content Tab、3DEXPERIENCE
  Dashboard Access、DS ISO Font、Hiding and Showing Manager Pane Tabs、Viewing Dismissed Messages、
  Usability、Selection Filters、Other User Interface Enhancements；**没有** CommandManager
  Reset/Enable/Tabs 专题。其中 `Hiding and Showing Manager Pane Tabs` 是左侧 Manager Pane 弹窗
  （§10 已收 `manager-pane-customize-tabs.png`），不是 CommandManager 页签菜单。
- 结论：**本轮无新增 CommandManager Reset/Enable/Tabs 官方图片**；§10 的正文引用仍为唯一依据，
  待后续若需可继续核对 2026 正式版界面或其它官方截图来源。

### 11.4 证据分类与未验证

**来自官方帮助正文（2026 英文）**：§11.2 的 context toolbar 出现/右键附加菜单项/键盘访问/
`Context toolbar` 五个选项；`Edit Feature` / `Edit Sketch` 从 context toolbar 进入；抑制/解除
抑制及其父子和多配置语义；拖拽重排及父子顺序约束；Delete 命令与 Confirm Delete；Favorites 右键
`Delete`/`Add to Favorites`/`Remove from Favorites`；`Parent/Child`、`Configure Feature`、
`Purge Unused Features`、`Dynamic Reference Visualization`；§11.3 的复核结论。

**来自截图/看图**：§11.1 两张图的尺寸、选中项、context toolbar 的 `E1` 下拉框与图标行数、颜色
（`featuremanager-context-toolbar.png` 左上角 `#838383`、底 `#f7f7f7`；
`graphics-area-context-toolbar.png` 白底 `#ffffff`）；复现断言见
`docs/validation-mechanical-ui-r15-reference.md`。

**未验证 / NOT RUN**：

- 未运行 `cargo test` / `cargo build` / `cargo check` / `npm test` / `npm run build` / 任何应用；
  没有本机应用界面/GPU/像素验收结论。
- 未找到 Part 特征完整右键菜单的官方 2026 PNG；菜单条目顺序、图标、像素布局未验证。
- `Delete` 的“右键特征 → Delete”只有 Favorites 上下文明确正文；普通特征树的该菜单项未验证。
- `Rollback` 只由 §8 的 rollback bar 快捷菜单覆盖；特征行右键是否有 `Rollback` 菜单项未在
  2026 正文中确认。
- 未验证 CommandManager Reset/Enable/Tabs 的真实界面；没有对应 2026 PNG。
- 两图均为局部截图，不能推出完整窗口/面板尺寸；图中选定对象分别是装配组件行与图形区选中面，
  不能互推为零件特征右键菜单。

### 11.5 机器可读新增

- `docs/reference/solidworks-2026/manifest.json`：末尾追加 2 条（本地文件、官方图片 URL、帮助页
  URL、标题、日期、尺寸、格式、SHA-256、bytes），共 **31 条**；原有 29 条字段未改。
- 本轮未修改 `docs/reference/solidworks-2026/ui-spec.json`。
- `docs/validation-mechanical-ui-r15-reference.md`：本轮采集/测量/失败页/未运行记录。
