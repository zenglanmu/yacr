# Validation — mechanical UI reference r5（2026-12-25）

本记录只覆盖第 5 轮“官方界面参考包”文档 lane，不是应用界面/像素/GPU 验收。
本轮只新增参考图与文档；**未修改应用源码/测试/i18n/依赖**，未运行任何测试或构建，
未使用系统截图工具。

## 已执行

1. 用浏览器 UA curl 抓取 `help.solidworks.com/2026/english/SolidWorks/` 下的页面（全部返回
   正文，非 ErrorTitle 页）：
   - `sldworks/c_accepting_features.htm`（Accepting Features）
   - `sldworks/HIDD_OPTIONS_SYSTEM_GENERAL.htm`（System Options - General）
   - `sldworks/c_rollback_bar.htm`（Rollback Bar）
   - `sldworks/r_task_pane.htm`（Task Pane）
   - `sldworks/t_controlling_appearance_task_pane.htm`
   - `sldworks/t_customize_task_pane_tab.htm`
   - `sldworks/c_simplified_interface.htm`（Simplified Interface）
   - `acadhelp/c_moving2d3d_screen_layout.htm`
   - `acadhelp/r_task_pane_2D_to_3D.htm`（与 `r_task_pane.htm` 同正文）
   - `acadhelp/c_moving2d3d_management_panel.htm`
   - `sldworks/c_user_interface_overview.htm`、`c_graphics_area_solidworks.htm`、
     `t_Exiting_Sketches.htm`（查 Confirmation Corner 相关图）
   - `https://help.solidworks.com/2026/english/swtutorialonline/t_saving_note_to_design_library.htm`
   - `https://help.solidworks.com/2026/English/api/swconst/SO_General.htm`
   失败候选：`sldworks/r_task_pane_2D_to_3D.htm`、`sldworks/c_task_pane.htm` 返回
   `ErrorTitle/ErrorMessage`（页面不存在）；Task Pane 页在 `acadhelp/` 下。
2. 按现有参考文档的方法解析 `__NEXT_DATA__` 的 `props.pageProps.helpContentData.helpText`，
   从正文 `<img src="*.image">` 找到图片，下载到 `/tmp` 后挑选，再**原字节复制** 6 张到
   `docs/reference/solidworks-2026/`（未裁剪/未重编码）：
   - `confirmation-corner-feature.png` ← `cgw1465923833831.image`（106×96）
   - `confirmation-corner-at-pointer.png` ← `nxq1498654495362.image`（139×241）
   - `rollback-bar-tree.png` ← `ibw1467220756666.image`（345×283）
   - `rollback-bar-context-menu.png` ← `tne1706910177206.image`（425×277）
   - `taskpane-simplified-interface.png` ← `nss1728574219225.image`（253×175）
   - `taskpane-default-interface.png` ← `xkt1728576980242.image`（253×294）
   并写入 `manifest.json`（原有 12 条未改，总 18 条）与 `ui-spec.json` 新顶层 section
   （`r5Reference`、`confirmationCorner`、`rollbackBar`、`taskPane`、`r5Unverified`）。
3. 用 `read_image` 直接看图（多模态）：上述 6 张全部看过；另看过但未收录：
   `kgm1465923858241`（草图 Exit/Cancel 角，106×97）、`nac7703678367524`（Task Pane 主图
   3DEXPERIENCE 页签，188×386）、`xwp1752002409634`（Simplified Interface 全窗口 640×360，
   状态栏含 `Simplified Interface` 且含 `SOLIDWORKS Premium 2025 SP1.0`）、
   `eyr1706910672618`（回滚条在树底端，307×88）、`pvo1509725212459`（悬停指针，21×16）、
   以及 Task Pane 表格的一批 20×20 页签图标（用拼图对比确认：`naw`=Appearances、
   `vov`=File Explorer、`rkp`=Design Library、`esp`=3DEXPERIENCE Files on This PC、
   `kml`=Custom Properties、`wfu`=SOLIDWORKS Resources、`ita`=View Palette）。
4. 用 Python/PIL 对新增图与第 1 轮 `ui-overview-taskpane-search.png` 做像素测量（尺寸、
   bbox、颜色、行带、图标计数）；数字写入文档 §8 与 `ui-spec.json`。关键断言可复现：

```python
from PIL import Image
D = "docs/reference/solidworks-2026/"
assert Image.open(D + "confirmation-corner-feature.png").size == (106, 96)
assert Image.open(D + "confirmation-corner-at-pointer.png").size == (139, 241)
assert Image.open(D + "rollback-bar-tree.png").size == (345, 283)
assert Image.open(D + "rollback-bar-context-menu.png").size == (425, 277)
assert Image.open(D + "taskpane-simplified-interface.png").size == (253, 175)
assert Image.open(D + "taskpane-default-interface.png").size == (253, 294)

im = Image.open(D + "rollback-bar-tree.png").convert("RGB")
assert im.getpixel((100, 241)) == (54, 141, 195)        # rollback bar
assert im.getpixel((100, 250)) != (54, 141, 195)

im = Image.open(D + "taskpane-simplified-interface.png").convert("RGB")
assert im.getpixel((150, 30)) == (0, 86, 133)           # blue header
assert im.getpixel((2, 100)) == (212, 212, 212)         # inactive tab strip
assert im.getpixel((2, 60)) == (247, 247, 247)          # active tab highlight

im = Image.open(D + "taskpane-default-interface.png").convert("RGB")
assert im.getpixel((150, 30)) == (0, 86, 133)
assert im.getpixel((2, 200)) == (212, 212, 212)

im = Image.open(D + "rollback-bar-context-menu.png").convert("RGB")
assert im.getpixel((300, 100)) == (247, 247, 247)       # menu background
print("ok")
```

   - Confirmation Corner 绿/红阈值（脚本）：`green = g > r+10 and g > b+10`，
     `red = r > g+20 and r > b+20`；在 `confirmation-corner-feature.png` 的 y≥28 区域得到
     check bbox (18,38,43,59)、X bbox (64,68,83,87)；在 `confirmation-corner-at-pointer.png`
     的 y≥170 区域得到 check (58,197,73,209)、X (88,198,97,207)。
   - 回滚条：`rollback-bar-tree.png` 蓝色行 y=240–242、x=0–341，抓取点 bbox
     (228,233,247,248)；回滚特征文字灰色 `#828282`（y=243–256、272–280）。
   - 菜单：`rollback-bar-context-menu.png` 蓝色行 y=49–52、x=1–287，菜单矩形
     (149,63)-(416,272)，8 行文字带见文档 §8.3。
   - Task Pane：图标带/头部/标题行/激活高亮值见文档 §8.4；图标数由每条带内
     non-background 扫描 + 并排看图确认（nss=4、xkt=8）。
   - `ui-overview-taskpane-search.png`（790×387）：图标条 x=517–543、面板 x=544–786、
     标题灰带 y=70–91；蓝色 `#005686` 框是官方标注。
5. 读并核对并行 lane 工作树状态（只读，未改动）：`sw26-r5-corner`（未提交的确认角实现）、
   `sw26-r5-rollback`（未提交的回滚条实现）、`sw26-r5-taskpane`（提交 `929d25070` 的
   Task Pane 图标栏）；事实写入文档 §8.5。本 lane 未运行它们的测试。
6. `git status --porcelain` 与显式路径 `git add`（仅 `docs/reference/solidworks-2026/`
   下 6 张新图 + `manifest.json` + `ui-spec.json`、`docs/solidworks-2026-ui-reference.md`、
   本文件）。

## 未执行（NOT RUN）

- `cargo test` / `cargo build` / `cargo check`：NOT RUN。
- `npm test` / `npm run build`（含 `tsc --noEmit`）：NOT RUN。
- 任何应用启动、真实界面截图、GPU/像素/性能验收：NOT RUN。
- 未验证本机或其它平台真实 SOLIDWORKS 2026 的行为；所有行为来自 2026 英文帮助文字或插图。
- 未验证 `xwp1752002409634` 中 `SOLIDWORKS Premium 2025 SP1.0` 与 2026 实际界面的差异。
- 未验证 `taskpane-default-interface.png` 中第 8 个图标之外的图标官方命名（前 7 个由并排
  比对/官方表格确认，第 8 个与 `esp` 图标并排一致，官方文字未直接给该截图逐图标标签）。
- 未验证 Task Pane 默认界面在非 3DEXPERIENCE 用户下的完整页签集。
- 未验证并行 lane 的运行时/焦点/拖拽/真实托盘行为；它们的 validation 文档也全部写 NOT RUN。

## 证据边界

- 参考图是官方 2026 英文帮助插图，不是本机应用运行截图；DPI、缩放、Windows 主题差异未验证。
- `ui-overview-taskpane-search.png` 含官方蓝色编号标注（`#005686`）；Task Pane 测量已避开
  标注或注明其位置。
- 官方帮助没有给出控件像素尺寸；文档 §8 的像素值只用于内部设计对齐，不是验收标准。
- 本轮新增图片的 SHA-256 与 bytes 以 `manifest.json` 为准；它们与 `/tmp` 下载的原始
  `*.image` 字节相同（`cp` 不重编码）。
