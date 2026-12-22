# 概念域 SketchUp 风格 UI 第三轮（2026-12-23）

本轮 4 个并发 worktree lane：Manage Trays + Window 菜单、Scene Tabs 场景标签栏、
Shadows/Fog/Soften 面板、顶部工具栏变体下拉 + 官方面向用户术语。主控合并、运行测试与
构建，并在真实 Linux 宿主截图审阅新窗口/面板。

**证据边界**：运行了 `npm test`（tsc 多 tsconfig + Node 契约）、`npm run build`、i18n /
file-size / file-naming 门禁、`cargo build -p app-linux --bin yacr --features
tauri/custom-protocol --locked`，以及真实 Linux Wayland + Quadro P620 的 1920×1011 合成
整窗截图人工审阅（截图不入库）。没有许可参考截图的逐像素 diff、真实 OS 鼠标/键盘、
DPI 缩放或其它平台运行时验收；Windows/macOS/Android/Web **NOT VERIFIED**。

## 1. Lane 1：Manage Trays 窗口 + Window 菜单（traymanage）

- 新增 `manage-trays-dialog.ts`（`openManageTraysDialog`/`closeManageTraysDialog`/
  `manageTraysDialogOpen`/`subscribeManageTraysDialog` + 纯函数 `manageTraysPanelRows`）、
  自门控 `ManageTraysDialog.tsx`（fixed 覆盖层，不 portal；标题“管理托盘/Manage Trays”；
  左列仅真实 `Default Tray`；右列按 `CONCEPT_TRAY` 顺序的 14 个面板复选框，读写
  `tray-layout.ts` 真实可见性 store；New/Rename/Delete 全部 disabled 中性提示；关闭 X /
  Close/Escape/遮罩关闭；焦点进入恢复）、`concept-manage-trays.css`（504×518，白标题栏
  30px、左/右 184px 列表、选中行 #dbedfa、24px 行高、13px checkbox、80×25 按钮、禁用色
  #d1d1d1/#eeeeee/#8f939c；阴影用 `--shadow-rgb` token）。
- 集成：`ConceptDialogs` 宿主新增 `<ManageTraysDialog />`；`SHELL_ACTIONS.conceptManageTrays`
  + `PANEL_ACTIONS` 映射；Window 菜单 `concept.window.preferences` 顺序改为
  `DEFAULTTRAY → MANAGETRAYS → MODELINFO → PREFERENCES`；托盘/面板标题右键菜单底部新增
  “管理托盘…”项（先关菜单再开窗口，键盘/role 兼容已有 menu）。
- 新增 10 个 `concept.trays.*` 中英 key。**边界**：只管理一个默认托盘；自定义多托盘/
  New Tray/Rename/Delete/Make Tray/拖拽/浮动面板未实现（按钮 honest disabled）。

## 2. Lane 2：Scene Tabs 场景标签栏（scenetabs）

- 新增 `scene-tabs.ts`（可见性门控、`SCENE SAVE/RESTORE <name>` 构造、自动命名避重、
  `cad_scenes` 解析、提交/确认状态机与失败文案）、自门控 `ConceptSceneTabs.tsx`、
  `concept-scene-tabs.css`（白底 strip 高 34px、tab 高 30px 活跃 32px + 顶部 2px accent、
  min 88/max 220px、13px、灰底 #e0e1ea、#acacb0 边框、hover #e4f2fb、26×26 `+` 按钮；
  量测值在 fixture `sketchup-2026-scene-tabs.json`）。
- `ShellChrome.tsx` 仅在 DocTabs 后、Workspace 前加 `<ConceptSceneTabs />`；组件自门控：
  concept + 桌面 + 非 cleanScreen + fileTabs 可见 + 非 viewer + 有文档。读
  `cad_scenes`；点击 tab `SCENE RESTORE <name>`、点 `+` 自动命名（`场景 n`/`Scene n`）
  发 `SCENE SAVE <name>`，全部通过 `shell.submitCommand` 唯一命令漏斗，无新增 IPC；命令
  被拒绝/无法确认时显示真实原因，不假成功；场景面板的命令也会通过 commandLog 变化触发
  重读。激活态为 chrome-local，只在确认后点亮；文档切换重置。
- 新增 11 个 `concept.scene_tabs.*` key。**边界**：host 不报告 active scene，激活态无法
  跨重开恢复；无 tab 关闭 x；命令名不加引号，控制字符本地拒绝；若载体不推 status，
  动作会停在进行态（刻意不假成功）。

## 3. Lane 3：Shadows / Fog / Soften 面板（displaypanels）

- 重写 `tray-display-bodies.tsx` 的 `DisplayBody`/`SoftenBody`（`ScenesBody` 未动），新增
  `display-panels.ts`（范围校验 + 命令构造）、`concept-display-panels.css`（class 前缀
  `concept-displaypanels`）。
- **真实控件**：
  - Shadows：`SHADOWS ON|OFF`、`SHADOWS CAST ON|OFF`、`SHADOWS SUN <az> <el>`（方位角/
    高度角滑块 + 数值框，onChange 仅改草稿，blur/Enter/Apply 提交一次，值未变不写；
    `dom-canvas` 下 CAST 禁用）。
  - Fog：`FOG ON|OFF`、`FOG RANGE <start> <end>`、`FOG COLOR r g b`（color input 真实
    提交，显示真实 hex）。
  - Soften：`SOFTENEDGES <angle>`（0..180 滑块+数值，blur/Enter/Apply；无选择时 Apply
    禁用并显示 no_selection 提示）。
  - 读取失败原话、无文档空态、invalid 提示保留；未建模的官方控件（Shadows 的
    Time/Date/Light/Dark/Use sun for shading/On faces/On ground/From edges；Fog 的相机
    距离百分比/Use background color；Soften 的 Smooth normals/Soften coplanar）全部禁用
    并中性 title（此控件在当前版本不可用），不显示假数值。
- 新增 24 个中英 key，更新 `display.test.ts`/`soften.test.ts` 同步 helper 化断言。

## 4. Lane 4：工具栏变体下拉 + 官方术语（polish）

- 新增 `ConceptToolVariantMenu.tsx`：真实变体 caret + fixed 定位菜单，复用
  `placeContextMenu`、`itemEnabled`/`runItem`/`unavailable`，Escape/方向键/Home/End/
  Enter/Space/外点/blur/resize/scroll 关闭，遵守 `tooltips` 偏好。Line→[Line, Freehand]；
  Arc→[Arc, 2-Point Arc, 3-Point Arc, Pie]；Rectangle→[Rectangle, Rotated Rectangle]；
  Select/Eraser/PushPull/Offset/Move/Rotate/Scale/Mirror/Tape/Paint/Orbit/Pan/Zoom/Fit
  无箭头（本构建没有 Lasso 选择命令，不造假项）；左侧 Circle/Polygon 为单选。
- `toolbar.ts`：新增官方标签/变体映射；`ConceptTopToolbar.tsx`/`DomainToolbar.tsx` 仅当
  `item.variants` 存在时渲染 caret（顶部 13px、左侧 12px 角标）。`style.css` 仅追加
  concept topbar/toolbar/variant-menu 规则（34px 顶栏、31px 主按钮、菜单 24px 行/12.5px/
  白底 #ffffff/#9a9da3 边框/`rgba(var(--shadow-rgb), .24)`）。
- 官方术语更新：Getting Started→使用入门/Getting Started、Extensions→扩展程序、
  Entity Info→实体信息、Default Tray→默认面板、Tape Measure→卷尺、Eraser→橡皮擦、
  2/3-Point Arc→2/3 点弧形、Rotated Rectangle→旋转矩形；新增 5 个 concept 专用工具标签
  key（eraser/orbit/zoom_in/zoom_out/zoom_extents）。**边界**：未实现主按钮长按开菜单
  （caret 点击/ArrowDown 才开）；`menus.ts` 里 ERASE/ORBIT/Zoom 等仍用共享 key，菜单与
  工具栏标签可能不完全一致；Select 无 Lasso 项；Follow Me/Freehand/Look Around/3D Text/
  Extension Warehouse/Outliner 的中文译名未确定未改。

## 5. 测试与修复

- 合并后 `npm test` 先因 `test/concept-scene-tabs.test.ts` 的非 async `await` 失败 →
  lane 修复为 async；随后源文案检查正则误命中 CSS 注释中的 fixture 名
  `sketchup-2026-scene-tabs.json` → lane 改为剥离注释后检查。其余 lane 合并无冲突。
- 最终结果：

```text
(cd apps/desktop-ui && npm test)
  PASS: tsc（多 tsconfig）+ Node tests 4023 passed / 0 failed

(cd apps/desktop-ui && npm run build)
  PASS: vite build（dist/assets/index-B-ZSsA4t.css 615.77 kB；index-dqYWwB3j.js 4.04 MB）

python3 scripts/check-i18n.py       PASS: 10028 keys（2 catalogs，键/占位符一致）
python3 scripts/check-file-size.py  PASS: 6434 code files, limit 1000 lines
python3 scripts/check-file-naming.py PASS
cargo build -p app-linux --bin yacr --features tauri/custom-protocol --locked  EXIT 0
```

新增测试/fixtures：`concept-manage-trays.test.ts` + `sketchup-2026-manage-trays-dialog.json`、
`concept-scene-tabs.test.ts` + `sketchup-2026-scene-tabs.json`、
`concept-display-panels.test.ts` + `concept-display-panels.json`、
`concept-toolbar-variants.test.ts`；既有 `concept-preferences-dialog.test.ts`、
`concept-menu-toolbar-admission.test.ts`、`concept-toolbars-dialog.test.ts`、
`display.test.ts`、`soften.test.ts` 等同步更新并通过。

## 6. 真实 Linux 宿主截图审阅

用内嵌 dist 的 `app-linux` debug `yacr`（Wayland native-below、Quadro P620 / Vulkan /
Mailbox），`--open fixtures/dwg/synthetic-four-lines.dwg` 切 `concept`，合成 DOM 脚本打开
各界面；`YACR_PROBE_CAPTURE_FULL` 产出 1920×1011 合成整窗截图并人工查看（不提交）：

- **Manage Trays**（Window > 管理托盘…）：504×520 左右窗口渲染正常；左列 `默认托盘`、
  右列 14 个真实面板全部勾选、New/Rename/Delete 灰色 disabled、Close 按钮正常；遮挡下
  概念界面正常。
- **Scene Tabs**：通过真实 `SCENE SAVE Overview` / `SCENE SAVE Street View` 命令后，文档
  标签下方场景标签栏显示 `Overview`、`Street View` 和 `+`；无场景时显示空态短语 + `+`。
- **Shadows/Fog 面板**：展开“阴影”后官方风格分组/真实滑块与数值（方位角 135、高度角 45、
  应用太阳）、禁用 Time/Date/Light/Dark/On faces 等控件正常；雾面板可见。
- **工具栏变体**：点击 Arc caret 后固定定位菜单显示 圆弧/2 点弧形/3 点弧形/扇形，未被
  toolbar 裁剪；顶部菜单/默认面板标签已显示“扩展程序”“实体信息”“标记”等官方术语。
- 生产内嵌模式无 AI 插件加载失败提示；第一、二轮功能回归正常。

**NOT VERIFIED / 未实现边界**：无参考图自动像素 diff；无真实 OS 鼠标/键盘/屏幕缩放，
其它平台运行时未测；Manage Trays 只支持默认托盘（New/Rename/Delete、Make Tray、拖拽、
多托盘未做）；Scene Tabs 无宿主 active scene 持久化同步、无 per-tab 关闭；Shadows/Fog/
Soften 多数官方控件为中性禁用；工具栏变体无长按打开、无 Lasso 选择；Preferences/Model
Info/Tags/Materials 等上一轮边界保持（见对应验证文档）。
