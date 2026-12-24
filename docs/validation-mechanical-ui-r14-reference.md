# Validation — mechanical UI reference r14（2026-12-25）

本记录只覆盖第 14 轮“官方界面参考包”文档 lane，不是应用界面/像素/GPU 验收。
本轮只新增参考图与文档；**未修改应用源码/测试/i18n/依赖**，未运行任何测试或构建，
未使用系统截图工具。仅新增/修改：

- `docs/reference/solidworks-2026/shortcut-menu-sketch-long.png`
- `docs/reference/solidworks-2026/context-toolbar-customize-commands.png`
- `docs/reference/solidworks-2026/heads-up-view-toolbar-default.png`
- `docs/reference/solidworks-2026/heads-up-view-toolbar-simplified.png`
- `docs/reference/solidworks-2026/manager-pane-customize-tabs.png`
- `docs/reference/solidworks-2026/manifest.json`（末尾追加 5 条，共 29 条；旧 24 条未改）
- `docs/solidworks-2026-ui-reference.md`（追加 §10）
- 本文件

## 已执行

1. 用浏览器 UA curl 抓取 `help.solidworks.com/2026/english/` 页面，并解析 `__NEXT_DATA__` 的
   `props.pageProps.helpContentData.helpText`。本轮读取并采用正文的页面：
   - `sldworks/c_commandmanager.htm`、`sldworks/HIDD_CUSTOMIZE_TOOLBARS.htm`、
     `sldworks/t_smartmates_access.htm`、`sldworks/t_tut_weldments_parts` 所在的
     `swtutorialonline/t_tut_weldments_parts.htm`、`swtutorialonline/c_tut_CommandManager.htm`；
   - `sldworks/c_shortcut_menus.htm`、`sldworks/c_context_toolbars.htm`、
     `sldworks/t_Customizing_Context-Sensitive_Toolbars.htm`；
   - `sldworks/c_heads_up_view_toolbar.htm`（及同正文别名
     `sldworks/c_heads_up_view_toolbar_display.htm`）、`sldworks/c_simplified_interface.htm`、
     `sldworks/t_assemblies_default_mate_types.htm`、
     `sldworks/t_changing_cartoon_settings.htm`、
     `sldworks/c_cartoon_rendering_in_RealView.htm`；
   - `sldworks/c_management_panel.htm`、`WhatsNew/c_wn2026_ui_hide_show_manager_pane_tabs.htm`。
2. 从正文 `<img src="*.image">` 下载候选图片到 `/tmp`，用 `read_image` 实际看图后选 5 张，
   **原字节复制**到 `docs/reference/solidworks-2026/`（未裁剪/未重编码）：
   - `shortcut-menu-sketch-long.png` ← `bys1467313901403.image`（252×811）
   - `context-toolbar-customize-commands.png` ← `phs1467378138279.image`（260×410）
   - `heads-up-view-toolbar-default.png` ← `jzc1728486413600.image`（338×20）
   - `heads-up-view-toolbar-simplified.png` ← `oop1728486008898.image`（337×19）
   - `manager-pane-customize-tabs.png` ← `WhatsNew/jog1751302670093.image`（640×360）
   并在 `manifest.json` 尾部追加 5 条（字段：file、originalUrl、helpPageUrl、helpPageTitle、
   downloaded、width、height、format、sha256、bytes）；原有 24 条未改。
3. 同轮已用 `read_image` 看过但**未收录**的候选：
   - `lvm1467313836372.image`（252×261，草图快捷菜单短版）；
   - `edw1467378375044.image`（260×290，Customize 对话框 + 拖入 context toolbar 的绿色加号）；
   - `pku1713551885220.image`（500×180，188 帧 GIF）、
     `hfq1713552831872.image`（500×300，205 帧 GIF）、
     `lbg1713553730369.image`（500×400，342 帧 GIF）：官方 CommandManager 教程动画；
   - `jei1495479650491.image`（20×20，View Orientation flyout 小图标）、
     `pzo1467908860958.image`（20×20，SmartMates 图标）；
   - `iis1512585264348` / `xrz1512585589764`（§9 已看过的 context toolbar 图）、
     `phs`/`edw` 之外的同页指针小图 `jdo1450448398673.image`（6×22）。
4. 用 Python/PIL 对新增图做尺寸/颜色/行带/聚类测量，数字写入 §10 与 `manifest.json`；
   关键断言如下（在仓库根目录可复现）：

```python
from PIL import Image
import numpy as np

D = "docs/reference/solidworks-2026/"
assert Image.open(D + "shortcut-menu-sketch-long.png").size == (252, 811)
assert Image.open(D + "context-toolbar-customize-commands.png").size == (260, 410)
assert Image.open(D + "heads-up-view-toolbar-default.png").size == (338, 20)
assert Image.open(D + "heads-up-view-toolbar-simplified.png").size == (337, 19)
assert Image.open(D + "manager-pane-customize-tabs.png").size == (640, 360)

im = Image.open(D + "shortcut-menu-sketch-long.png").convert("RGB")
assert im.getpixel((0, 0)) == (131, 131, 131)       # 1px border
assert im.getpixel((100, 100)) == (247, 247, 247)   # menu background
assert im.getpixel((16, 10)) != (247, 247, 247)     # icon column

im = Image.open(D + "context-toolbar-customize-commands.png").convert("RGB")
assert im.getpixel((5, 5)) == (255, 255, 255)       # dialog background

im = Image.open(D + "heads-up-view-toolbar-default.png").convert("RGBA")
a = np.array(im)
assert im.getpixel((16, 10))[:3] != (255, 255, 255) # icon at x=8..25

im = Image.open(D + "heads-up-view-toolbar-simplified.png").convert("RGBA")
assert im.size == (337, 19)

im = Image.open(D + "manager-pane-customize-tabs.png").convert("RGB")
assert im.getpixel((5, 5)) == (255, 255, 255)       # canvas white
assert im.getpixel((200, 150)) == (240, 240, 240)   # popup background
assert im.getpixel((55, 270))[2] > im.getpixel((55, 270))[0]  # blue checked box
print("ok")
```

   测量细节：
   - 快捷菜单长版：四边 1px `#838383` 边框；内部 `#f7f7f7`；图标列 x≈5–28，文字从 x≈38；
     33 行文字带按约 24px 等距（y≈12–797）；底部为 `More Dimensions` 与 `Customize Menu`。
   - context toolbar 自定义图：白底；`Buttons` 下方为约 7 列命令图标网格；下部
     `Graphics Area` 框（约 y=300–400）内是灰显默认项，框内图标有浅蓝（约 210,232,254）
     高亮/悬停；与正文“默认按钮不可用/不可移除重排”一致。
   - Heads-up default（338×20，RGBA）：按列聚类 10 个图标簇 + 5 个下拉箭头；图标簇
     x≈(8–25),(33–51),(60–77),(86–103),(112–129),(153–169),(192–209),(232–250),(257–275),
     (298–315)；箭头 x≈(138–142),(178–182),(218–222),(284–288),(324–328)；末尾三组为
     彩色球+铅笔、彩色球+场景底板、显示器。
   - Heads-up simplified（337×19，RGBA）：11 个图标簇 + 3 个箭头；图标簇
     x≈(4–22),(33–44),(56–74),(81–99),(108–125),(133–151),(160–177),(201–217),(240–257),
     (266–283),(306–323)；箭头 x≈(186–190),(226–230),(292–296)；无 default 的末尾三组。
   - Manager Pane 页签弹窗：白底；弹窗底 `#f0f0f0`（240）；左右两个并排状态，弹窗主体
     x≈40–305 与 x≈337–602、y≈131–283（连同标题约 y=97–300）；蓝勾选框 y 带约
     142–152、173–185、201–216、235–247、263–278；标题 `Customize Manager Pane Tabs`，
     5 个复选框（FeatureManager Design Tree / PropertyManager / ConfigurationManager /
     DimXpertManager / DisplayManager），右图 DimXpertManager 未勾选。
5. 确认 `c_commandmanager.htm` 的图片仍是 5 张（2 张已收 + 3 个 29×29 docking 图标），没有
   CommandManager 右键菜单/Customize 对话框 PNG；右键菜单只有教程动画 GIF 帧旁证（未收图）。
   `c_heads_up_view_toolbar.htm`（下划线版）有效，连字符版 (`c_heads-up_view_toolbar.htm`)、
   `c_customizing_commandmanager.htm`、`c_context_menus.htm`、`t_using_heads-up_view_toolbar.htm`、
   `c_view_orientation_dialog.htm`、`c_hide_show_items.htm`、`c_commandmanager_tabs.htm`、
   `t_ordering_commandmanager_tabs.htm` 等候选页返回 HTTP 200 但 `helpContentData` 为
   `This page cannot be found`，未采用。
6. 结束前按显式路径 `git add` 上述 5 张新图 + `manifest.json` + 参考文档 + 本文件并
   `git commit`；未 push。提交 hash 见本轮交付报告。

## 未执行（NOT RUN）

- `cargo test` / `cargo build` / `cargo check`：NOT RUN。
- `npm test` / `npm run build`（含 `tsc --noEmit`）：NOT RUN。
- 任何应用启动、真实界面截图、GPU/像素/性能验收：NOT RUN。
- 未验证本机或其它平台真实 SOLIDWORKS 2026 的行为；所有行为来自 2026 英文帮助文字或插图。
- 未验证 CommandManager 页签右键菜单/Customize 对话框的真实像素布局（仅有教程 GIF 帧旁证）。
- 未验证“拖动重排 CommandManager 页签”的存在性（未找到官方文字/图）。
- 未验证 Heads-up appearance/scene 按钮的精确官方名称；正文只以 `appearances, scenes, or
  view settings` 成组提及。
- 未验证 `manager-pane-customize-tabs.png` 与 2026 正式版左侧管理器窗格的逐像素一致性。

## 证据边界

- 参考图是官方 2026 英文帮助插图（What's New 页 2026 新图除外，仍属官方 2026 帮助），
  不是本机应用运行截图；DPI、缩放、Windows 主题差异未验证。
- 新图均为原始 `*.image` 字节直接复制（SHA-256 与 bytes 以 `manifest.json` 为准），
  未重编码；教程动画 GIF 未收录。
- 官方帮助未给出控件像素尺寸；§10 的像素值只用于内部设计对齐，不是验收标准。
- 本轮未改 `ui-spec.json`；机器可读新增只有 `manifest.json` 的 5 条。
