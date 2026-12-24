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
