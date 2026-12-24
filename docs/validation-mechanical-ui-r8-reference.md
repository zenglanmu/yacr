# Validation — mechanical UI reference r8（2026-12-25）

本记录只覆盖第 8 轮“官方界面参考包”文档 lane，不是应用界面/像素/GPU 验收。
本轮只新增参考图与文档；**未修改应用源码/测试/i18n/依赖**，未运行任何测试或构建，
未使用系统截图工具。仅新增/修改：

- `docs/reference/solidworks-2026/featuremanager-selection-before.png`
- `docs/reference/solidworks-2026/featuremanager-selection-after.png`
- `docs/reference/solidworks-2026/shortcut-menu-customize.png`
- `docs/reference/solidworks-2026/commandmanager-simplified-large-buttons.png`
- `docs/reference/solidworks-2026/commandmanager-default-tabs.png`
- `docs/reference/solidworks-2026/taskpane-view-palette-content.png`
- `docs/reference/solidworks-2026/manifest.json`（末尾追加 6 条，共 24 条；旧 18 条未改）
- `docs/solidworks-2026-ui-reference.md`（追加 §9）
- 本文件

## 已执行

1. 用浏览器 UA curl 抓取 `help.solidworks.com/2026/english/SolidWorks/` 下的页面，并读取
   `__NEXT_DATA__` 的 `props.pageProps.helpContentData.helpText`。本轮读取了：
   - `sldworks/c_commandmanager.htm`、`c_toolbars.htm`、`c_context_toolbars.htm`、
     `c_shortcut_menus.htm`、`t_Customizing_Context-Sensitive_Toolbars.htm`、
     `c_managing_toolbars.htm`、`c_user_interface_customization.htm`、
     `c_flyout_tool_buttons.htm`、`c_shortcut_bars.htm`、`c_menus.htm`；
   - `sldworks/r_task_pane.htm`、`acadhelp/r_task_pane_2D_to_3D.htm`、
     `t_controlling_appearance_task_pane.htm`、`t_customize_task_pane_tab.htm`、
     `c_simplified_interface.htm`、`c_view_palette.htm`、`r_solidworks_resources.htm`、
     `r_design_library.htm`；
   - `sldworks/c_featuremanager_design_tree.htm`、`c_featuremanager_design_tree_overview.htm`、
     `c_featuremanager_design_tree_response_selections.htm`、
     `t_selecting_from_featuremanager.htm`、
     `r_featuremanager_design_tree_arrow_navigation.htm`、`c_selection_breadcrumbs.htm`、
     `c_accepting_features.htm`。
   - 失败候选：`sldworks/c_task_pane.htm` 与 `sldworks/t_selecting_features.htm` 虽返回 200，
     但 `helpContentData` 为 `{ErrorTitle, ErrorMessage, errorDetails}`、`helpText` 为空；
     未采用，改用 `r_task_pane.htm` 与 `t_selecting_from_featuremanager.htm`。
2. 从正文 `<img src="*.image">` 下载候选图片到 `/tmp`，用 `read_image` 实际看图后选 6 张，
   **原字节复制**到 `docs/reference/solidworks-2026/`（未裁剪/未重编码）：
   - `featuremanager-selection-before.png` ← `kuf1467219895839.image`（267×679）
   - `featuremanager-selection-after.png` ← `ryc1467220358276.image`（267×679）
   - `shortcut-menu-customize.png` ← `ydd1467313075618.image`（260×523）
   - `commandmanager-simplified-large-buttons.png` ← `vwn1752001663947.image`（309×105）
   - `commandmanager-default-tabs.png` ← `fhz1752001618022.image`（361×105）
   - `taskpane-view-palette-content.png` ← `oko1494427228081.image`（537×439）
   并在 `manifest.json` 尾部追加 6 条（字段：file、originalUrl、helpPageUrl、helpPageTitle、
   downloaded、width、height、format、sha256、bytes）；原有 18 条未改。
3. 同轮已用 `read_image` 看过但**未收录**的候选包括：
   `xrz1512585589764`（417×430，FeatureManager 选中行 + context toolbar）、
   `iis1512585264348`（615×351，图形区 context toolbar）、
   `oil1466177608647` / `pdm1466178087395`（Selection Breadcrumbs 零件/装配）、
   `aat1707098059685`（395×360，Design Library 内容区与图标条）、
   `huz1736278097315` / `ipo1728493090337`（230×209 / 230×252，简化/默认 FeatureManager 树）、
   `nac7703678367524`（188×386，3DEXPERIENCE 页签栏 Task Pane 主图）、
   `c_cmd` 页的 29×29 docking 图标等。
4. 用 Python/PIL 对新增图做尺寸/颜色/行带/bbox 测量，数字写入 §9 与 `manifest.json`；
   关键断言如下（在仓库根目录可复现）：

```python
from PIL import Image
D = "docs/reference/solidworks-2026/"
assert Image.open(D + "featuremanager-selection-before.png").size == (267, 679)
assert Image.open(D + "featuremanager-selection-after.png").size == (267, 679)
assert Image.open(D + "shortcut-menu-customize.png").size == (260, 523)
assert Image.open(D + "commandmanager-simplified-large-buttons.png").size == (309, 105)
assert Image.open(D + "commandmanager-default-tabs.png").size == (361, 105)
assert Image.open(D + "taskpane-view-palette-content.png").size == (537, 439)

im = Image.open(D + "featuremanager-selection-after.png").convert("RGB")
assert im.getpixel((60, 641)) == (166, 200, 227)    # selected row highlight
im = Image.open(D + "commandmanager-simplified-large-buttons.png").convert("RGB")
assert im.getpixel((20, 100)) == (247, 247, 247)    # active tab
assert im.getpixel((150, 100)) == (212, 212, 212)   # inactive tab
im = Image.open(D + "commandmanager-default-tabs.png").convert("RGB")
assert im.getpixel((100, 100)) == (247, 247, 247)   # active Sketch tab
assert im.getpixel((20, 100)) == (212, 212, 212)    # inactive Features tab
assert im.getpixel((130, 100)) == (212, 212, 212)   # inactive Markup tab
im = Image.open(D + "taskpane-view-palette-content.png").convert("RGB")
assert im.getpixel((154, 70)) == (212, 212, 212)    # Task Pane icon strip
assert im.getpixel((154, 130)) == (247, 247, 247)   # active View Palette icon cell
assert im.getpixel((300, 220)) == (255, 255, 128)   # yellow drag hint
im = Image.open(D + "shortcut-menu-customize.png").convert("RGB")
assert im.getpixel((100, 200)) == (247, 247, 247)   # menu background
print("ok")
```

   测量细节：
   - FeatureManager before/after：图形区 y=0–213、管理器页签带 y=215–238、树区
     y=266–660；滚动条滑块 before x=246–252/y=290–425，after x=246–252/y=460–597
     （下移 170px）；after 选中行填充 `#a6c8e3` bbox x=31–151/y=640–659。红色空心圆/椭圆
     是官方插图标注，不是 UI；before 两个红圈约在 y=260–289 与 y=415–444，after 行外
     红椭圆约 x=13–186/y=636–666。
   - CommandManager：两图 y=0 顶线、按钮区 y=1–81、页签带 y=83–103、底线 y=104。
     simplified 页签 `Basic Modeling Tools`（活动，x≈0–128）、Features、Sketch、Evaluate；
     default 页签 `Sketch`（活动，x=57–111）、Features、Markup、Evaluate、MBD Dimensions，
     右侧第 6 个页签被截断。simplified 可见 6 个带文字大按钮（Sketch、Line、Corner
     Rectangle、Circle、Polygon、Centerpoint Arc）。
   - 快捷菜单：菜单主体 x=0–188；顶部 context toolbar y=1–66；下方菜单 y=79–521；
     横向分隔线 y=108/131/348/371；右侧 x=189–259 的白色区为官方编号 1–4 的引线。
     菜单项（读图）含 `Invert Selection`、`Feature (Cut-Extrude1)`、`Comment`、
     `Parent/Child...`、`Configure Feature`、`Delete...`、`Add to Favorites`、`Save Selection`、
     `Add to New Folder`、`Feature Properties...`、`Change Transparency`、`Body`、
     `Body Properties...`、`Go To...`、`Create New Folder`、`Hide/Show Tree Items...`、
     `Collapse Items`、`Customize Menu`。
   - View Palette / Task Pane：图标条 x=154–179（26px）、8 个图标格、活动第 4 格约
     y=126–150；内容面板 x=180–529（350px）；标题栏 y=4–24（`#ababac`）；黄色提示条
     y=212–232（`#ffff80`）；下方 2×4 个标准视图缩略图。官方 2026 帮助页没有控件像素规范，
     这些数字只用于内部设计对齐。
5. 确认 `c_commandmanager.htm` 的 5 张图分别为 1 张既有图、3 个 29×29 docking 图标、
   1 张既有 Command Predictor 图；**没有** `Use Large Buttons with Text` / `Customize` /
   页签列表截图，因此 §9.3 只引用正文并明确写“无图”；`shortcut-menu-customize.png` 证明的是
   `c_shortcut_menus.htm` 的右键快捷菜单，不是 CommandManager 页签右键菜单。
6. 结束前按显式路径 `git add` 上述 6 张新图 + `manifest.json` + 参考文档 + 本文件，并
   `git commit`；未 push。

## 未执行（NOT RUN）

- `cargo test` / `cargo build` / `cargo check`：NOT RUN。
- `npm test` / `npm run build`（含 `tsc --noEmit`）：NOT RUN。
- 任何应用启动、真实界面截图、GPU/像素/性能验收：NOT RUN。
- 未验证本机或其它平台真实 SOLIDWORKS 2026 的行为；所有行为来自 2026 英文帮助文字或插图。
- 未验证 `commandmanager-default-tabs.png` 右端被截断页签的完整名称。
- 未验证 `taskpane-view-palette-content.png` 的插图素材是否与 2026 实际界面一致（图中无版本
  水印，可能是官方复用的旧图）。
- 未验证非 3DEXPERIENCE 用户的默认 Task Pane 完整页签集；旧的两张 Task Pane 图是
  3DEXPERIENCE 已连接用户截图。
- 未核对当前机械域实现与官方行为的逐项差异；§9.5 只是后续建议。

## 证据边界

- 参考图是官方 2026 英文帮助插图，不是本机应用运行截图；DPI、缩放、Windows 主题差异未验证。
- 新图均为原始 `*.image` 字节直接复制（SHA-256 与 bytes 以 `manifest.json` 为准），未重编码。
- 官方帮助未给出控件像素尺寸；§9 的像素值只用于内部设计对齐，不是验收标准。
- 本轮未改 `ui-spec.json`；机器可读新增只有 `manifest.json` 的 6 条。
