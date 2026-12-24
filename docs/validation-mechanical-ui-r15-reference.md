# Validation — mechanical UI reference r15（2026-12-25）

本记录只覆盖第 15 轮“官方界面参考包”文档 lane，不是应用界面/像素/GPU 验收。
本轮只新增参考图与文档；**未修改应用源码/测试/i18n/依赖**，未运行任何测试或构建，
未使用系统截图工具（仅用 `read_image` 查看下载的官方帮助插图）。改动：

- `docs/reference/solidworks-2026/featuremanager-context-toolbar.png`（新增）
- `docs/reference/solidworks-2026/graphics-area-context-toolbar.png`（新增）
- `docs/reference/solidworks-2026/manifest.json`（末尾追加 2 条，共 31 条；旧 29 条未改）
- `docs/solidworks-2026-ui-reference.md`（追加 §11）
- 本文件

## 已执行

1. 用浏览器 UA curl 抓取 `help.solidworks.com/2026/english/` 页面，并解析 `__NEXT_DATA__` 的
   `props.pageProps.helpContentData.helpText`。本轮读取的有效页面：
   - `sldworks/c_context_toolbars.htm`（**有效，非 404**；2 张图 `iis1512585264348.image`、
     `xrz1512585589764.image`，本轮收录）
   - `sldworks/t_Editing_Features.htm`（3 张 20×20 图标，未收）
   - `sldworks/c_Suppress_and_Unsuppress_Features.htm`（3 张功能图标，未收）
   - `sldworks/c_reordering_features_dragging.htm`（2 个指针图标 + 1 个 GIF + 1 个 404 候选，未收）
   - `sldworks/t_delete.htm`（1 张 20×20 图标，未收）
   - `sldworks/c_fmdt_favorites.htm`（1 张 20×20 图标，未收）
   - `sldworks/c_featuremanager_design_tree_overview.htm`（多为 20×20 图标，未收）
   - `sldworks/c_viewing_feature_relationships.htm`、`sldworks/t_Configure_Feature_Command.htm`、
     `sldworks/t_purge_unused_features.htm`（仅正文/图标，未收图）
   - `sldworks/c_commandmanager.htm`（5 张图，仍为 2 张已收 PNG + 3 个 29×29 GIF 图标）
   - `sldworks/c_user_interface_customization.htm`、`sldworks/c_managing_toolbars.htm`、
     `sldworks/c_toolbars.htm`（无相关新图）
   - `swtutorialonline/c_tut_CommandManager.htm`（1 张已收 PNG + 3 个动画 GIF）
   - `WhatsNew/c_wn_ui.htm`（User Interface 7 个主题，无 CommandManager Reset/Enable/Tabs 专题）、
     `WhatsNew/c_wn2026_ui_tab_control.htm`、`WhatsNew/c_wn2026_ui_usability.htm`、
     `WhatsNew/c_wn2026_ui_selection_filter.htm`、`WhatsNew/c_wn2026_sim_user_interface.htm`。
2. 失败/空页（HTTP 200 但 `helpContentData.ErrorTitle`）：
   - `sldworks/t_featuremanager_design_tree.htm`
   - `sldworks/t_commandmanager.htm`
   - `sldworks/c_customizing_commandmanager.htm`
   - `sldworks/c_Editing_Features.htm`、`t_suppressing_features.htm`、`t_rolling_back_features.htm`、
     `t_deleting_features.htm`、`t_reordering_features.htm`（本轮探测）
   均为 `This page cannot be found.`，未采用。
3. 从 `c_context_toolbars.htm` 对应的官方 `*.image` 下载原字节到 `/tmp`，用 `read_image` 实际
   看图后选 2 张，**原字节复制**到 `docs/reference/solidworks-2026/`（未裁剪/未重编码）：
   - `featuremanager-context-toolbar.png` ← `xrz1512585589764.image`（417×430，PNG）
   - `graphics-area-context-toolbar.png` ← `iis1512585264348.image`（615×351，PNG）
   并在 `manifest.json` 尾部追加 2 条（字段：file、originalUrl、helpPageUrl、helpPageTitle、
   downloaded、width、height、format、sha256、bytes）；原有 29 条未改。
4. 用 Python/PIL 做尺寸、格式、颜色断言（仓库根目录可复现）：

```python
from PIL import Image
import hashlib

D = "docs/reference/solidworks-2026/"
for f, size, sha, n in [
    ("featuremanager-context-toolbar.png", (417, 430),
     "4bbb69fed4037e80aed3ec78563b94b05dd94685a42532d00b860326db783ea5", 29511),
    ("graphics-area-context-toolbar.png", (615, 351),
     "b80ab8b816799c78a6776c26f5d65f90776cb63d28e67f60c8945e86e344324f", 53026),
]:
    im = Image.open(D + f)
    assert im.size == size and im.format == "PNG"
    b = open(D + f, "rb").read()
    assert len(b) == n
    assert hashlib.sha256(b).hexdigest() == sha

im = Image.open(D + "featuremanager-context-toolbar.png").convert("RGB")
assert im.getpixel((0, 0)) == (131, 131, 131)   # 1px border
assert im.getpixel((5, 5)) == (247, 247, 247)   # pane background

im = Image.open(D + "graphics-area-context-toolbar.png").convert("RGB")
assert im.getpixel((0, 0)) == (255, 255, 255)   # white canvas
print("ok")
```

   另用 `json.load` 校验 `manifest.json`：共 31 条，末尾 2 条即上表文件，JSON 有效。

5. 看图记录：
   - `featuremanager-context-toolbar.png`（417×430）：FeatureManager 装配树局部；树根
     `casting (Part1<Display State-1>)`，可见 History、Sensors、Annotations、Front/Top/Right、
     Origin 等；`Top_plate<1>` 行蓝色选中高亮；选中行右侧为 context toolbar（`E1` 下拉框 + 两行
     图标）。
   - `graphics-area-context-toolbar.png`（615×351）：图形区支架零件，顶面青色高亮；上方为
     context toolbar（`E1` 下拉框 + 三行图标）。
   两图均为官方帮助插图，不是本机运行截图。
6. 结束前按显式路径 `git add` 上述 2 张新图 + `manifest.json` + `solidworks-2026-ui-reference.md`
   + 本文件并 `git commit`；未 push。提交 hash 见本轮交付报告。

## 未执行（NOT RUN）

- `cargo test` / `cargo build` / `cargo check`：NOT RUN。
- `npm test` / `npm run build`（含 `tsc --noEmit`）：NOT RUN。
- 任何应用启动、真实界面截图、GPU/像素/性能验收：NOT RUN。
- 未验证本机或其它平台真实 SOLIDWORKS 2026 行为；所有行为来自 2026 英文帮助文字或插图。

## 未拿到 / 未验证

- 未找到官方 2026 PNG 展示 Part 特征完整右键菜单（`Edit Feature` / `Suppress` / `Rollback` /
  `Delete` / `Reorder` 等条目列表）；只有正文 + 20×20 功能图标 + 两张 context toolbar 图。
- 右键 `Delete` 的明确正文证据仅来自 Favorites 文件夹上下文；普通特征树右键 `Delete` 未验证。
- 特征行右键是否含 `Rollback` 未在 2026 正文确认；`Rollback` 由 §8 的 rollback bar 快捷菜单图
  覆盖。
- 未找到 CommandManager `Reset to Defaults` / `Enable CommandManager` / `Tabs` / `Customize`
  对话框的官方 2026 PNG；本轮无新增图，§10 正文引用仍为唯一依据。
- 两图均为局部截图，无法推出完整窗口/面板尺寸；`featuremanager-context-toolbar.png` 的选中对象
  是装配组件行，不是零件特征，不能当作零件特征右键菜单证明。

## 证据边界

- 参考图是官方 2026 英文帮助插图，不是本机应用运行截图；DPI、缩放、Windows 主题差异未验证。
- 新图均为原始 `*.image` 字节直接复制（SHA-256 与 bytes 以 `manifest.json` 为准），未重编码。
- 官方帮助未给出控件像素尺寸；§11 的像素值只用于内部设计对齐，不是验收标准。
- 本轮未改 `ui-spec.json`；机器可读新增只有 `manifest.json` 的 2 条。
