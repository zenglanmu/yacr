# 概念域 SketchUp 风格 UI 第五轮（2026-12-23）

本轮 4 个并发 worktree lane：Styles 面板、Instructor + Match Photo/Overlays/Make2D 实用
面板、官方菜单完整性、托盘面板拖拽重排与拖出浮动。主控合并、修复集成问题、运行测试/
构建/门禁，并在真实 Linux 宿主截图人工审阅。

**证据边界**：运行了 `npm test`（tsc 多 tsconfig + Node 契约）、`npm run build`、i18n /
file-size / file-naming 门禁、`cargo build -p app-linux --bin yacr --features
tauri/custom-protocol --locked`，以及真实 Linux Wayland + Quadro P620 的 1920×1011 合成
整窗截图人工审阅（截图不入库）。拖拽/浮动审阅使用合成 DOM DragEvent（非 OS 鼠标）。
没有许可参考截图的逐像素 diff、真实 OS 鼠标/键盘、DPI 缩放或其它平台运行时验收；
Windows/macOS/Android/Web **NOT VERIFIED**。

## 1. Styles（样式面板）

- 新增 `StylesPanel.tsx`、`styles-panel.ts`、`concept-styles.css`；`StylesBody` 薄包装。
- Select 页：当前样式预览块（自绘 CSS/SVG 立方体，非复制素材）、样式名/事实描述/当前
  徽标、Select/Edit 页签、“模型中”分组（真实数量 2）、5 列网格中仅两个真实样式
  `WIREFRAME`/`SHADED`，当前 `visualStyle` 命中高亮（aria-pressed），点击真发
  `VSCURRENT <token>`，不可用/无文档真实禁用/空态。
- Edit 页：官方类别条（边线/面/背景/水印/建模），只启用有真实能力的边线与建模：EDGES
  开关、EDGECOLOR 颜色/DEFAULT、参考线颜色（GUIDE STYLE COLOR）与虚线开关
  （GUIDE STYLE DASH）；额外保留“界面外观”分组与 ThemeToggle；面/背景/水印等官方类别
  禁用并中性 title，不造值/不造假样式库/缩略图/保存或更新样式按钮。
- 新增 23 个 `concept.styles.panel.*` 中英 key；保留 `styles.ts` 与全部既有命令语义，
  未新增 IPC/Rust。**边界**：只有两个真实模式；无材质/贴图样式、profiles、depth cue、
  endpoints、background/watermark；缩略图为自绘；Mix 页签省略。

## 2. Instructor 与实用面板

- Instructor：新增 `InstructorPanel.tsx`、`instructor-panel.ts`、`concept-utility-panels.css`；
  `InstructorBody` 薄包装。版面为 header（工具图标 + 真实 toolLabelKey 名称）、真实一句话
  hint（`CONCEPT_TOOL_HINTS`）、Tool Operation 分节 + `toolStepPromptKey` 当前步骤、Keys
  分节（回车/Esc）、媒体占位框（“演示动画不可用”，无 img/video/iframe/URL）、禁用
  上/下一步与“了解更多…”按钮；无文档/无活动工具/未知工具有真实空态；无 onClick、无
  invoke、无新状态/IPC。仅读取唯一 `useShell()` snapshot。
- Match Photo / Overlays：统一为 `.concept-utility` 分组/状态框/空态/动作行；保留
  `readMatchPhoto`/`readOverlays`、错误原话、MatchPhoto `modeled:false` host reason 原样
  显示、Overlays 只读真实通道列表（不造假开关）、真实 `MATCHPHOTO`/`OVERLAYS` 拒绝命令。
- Make 2D：容器统一为 `.make2d.concept-utility`，保留 `make2dCommand` 构造、真实命令入口、
  进度/错误/无文档语义；按钮改用共享 `.concept-panel__action`。
- 新增 16 个中英 key（instructor/match_photo/overlays/make2d）。**边界**：Instructor 只读、
  无动画/帮助链接/步骤切换/搜索；Match Photo 的原始技术 reason 按真实能力声明保留；
  Overlays 无用户可管理定义。

## 3. 菜单完整性

- `menus.ts`：Window 按官方 2026 顺序拆为 5 个 panel：trays
  （Default Tray / Manage Trays... / New Tray...）、preferences（Model Info /
  Preferences）、services（3D Warehouse... / Collaboration Bar）、components
  （Component Options / Component Attributes）、panels（Materials / Outliner）。原有真实
  action 入口全部保留；Default Tray 仍是直接切换的 live action row（未做逐面板子菜单：
  共享 renderer 带 variants 会变成不可点击的父菜单，且无逐面板 action token）。
- Edit 新增真实命令入口：Make Component→`BLOCK`、Hide→`HIDEOBJECTS`、
  Unhide All→`UNISOLATEOBJECTS`、Purge Unused→`PURGE`；GROUP 标签改 Make Group。Camera
  新增 `PROJECTION`（activeView perspective）；Tools 新增 `TOOLSERASE`（ERASE）。
- 新增 pending（禁用、中性 `concept.pending.kernel` 文案、不携带 dispatch token）：
  New Tray...（多托盘未实现）、3D Warehouse.../Collaboration Bar（无 host seam）、
  Component Options/Component Attributes（动态组件对话框未建模）、Extension Manager
  （plugins action 被共享 File 契约占用）、Help Center（无帮助 action）；连同原有
  Hidden Geometry/Extension Warehouse/Shortcuts 共 10 个 pending。Lock/Unhide Selected/
  Unhide Last/Paste in Place 因无安全命令/action 省略，未生成假项。
- 新增 17 个 `concept.section.*`/`concept.tool.*` key；fixture 与
  `concept-menu-completeness.test.ts` 锁定顶级菜单、Window/Edit 顺序、pending 集合、
  实际 command 过准入与 action 可解析。**边界**：Default Tray 子菜单未实现；pending
  菜单项不可用；没有 2027 独有 Procedures/Environments 等项。

## 4. 托盘拖拽重排与浮动面板

- 扩展 `tray-layout.ts` 同一 chrome-local snapshot：`hidden`、`order`（默认
  `CONCEPT_TRAY` 14 项）、`floating`、`positions`；新增 reorder/move/float/dock/
  close-floating/set-position/raise/floating 查询；未知 id 拒绝、无变化保持 snapshot
  身份；`visibleConceptTrayPanels` 按会话顺序排序并排除 hidden+floating；
  `conceptTrayMenuRows`/`manageTraysPanelRows` 跟随当前顺序并带 floating 字段。
- `ConceptTray.tsx`：面板标题行 HTML5 drag/drop 重排（拖拽高亮/插入指示、同槽 no-op）；
  拖出托盘外/画布松手用释放点浮动；键盘 `Alt+↑/↓` 移动并带 `aria-keyshortcuts`；隐藏
  面板不参与拖拽；`focusedPanel` 对浮动面板改为置顶（body 始终展开），非浮动仍展开
  滚动。
- 新增 `ConceptFloatingTrays.tsx`、`floating-panels.ts`、`concept-tray-drag.css`：由
  `ConceptDialogs` portal 常驻挂载，仅 concept 域；固定定位 340px（受视口限制）窗口，
  标题栏（面板名 + 停靠按钮 + 关闭 X）可 pointer 拖动并用视口 clamp；body 用共享 `Body`；
  停靠按钮/标题双击真实 dock 回默认槽并显示默认托盘（`setTrayHidden(false)`）；X 隐藏
  并取消浮动；恢复后回默认托盘；Esc（非表单控件）/关闭语义与焦点管理、role=dialog/
  aria-modal=false/aria-labelledby；默认托盘整体隐藏时浮动仍可用。
- 联动：浮动算可见（清单勾选）；任一隐藏路径会关闭浮动并丢位置；Reset Workspace 经
  `resetConceptTrayPanels()` 同时重置顺序/隐藏/浮动/位置。**边界**：顺序/浮动/位置为
  会话级不持久化；浮动是页面内 fixed 窗口而非 OS 独立窗口；body 始终展开；仅
  focused/新窗置顶，无点击任意处置顶；Make Tray/New Tray/多托盘/托盘间拖拽未实现。
- 新增 3 个 key（`concept.tray.drag_hint`、`concept.floating.dock`、
  `concept.floating.dock_name`）。

## 5. 集成修复与最终验证

- 合并时 `StylesBody`/`InstructorBody` 同时在 `tray-bodies.tsx` 改 import 产生冲突，
  主控保留两者：恢复 `StylesPanel` import + 新 `InstructorPanel` import。
- 合并后 `tsc` 失败 1 处：`ConceptFloatingTrays.tsx` 使用 React 事件
  `event.isComposing` → 改 `event.nativeEvent.isComposing`（lane 修复）。
- 合并后 `npm test` 失败 3 处：`concept-domain.test.ts` 旧 Instructor 断言改读新组件
  （lane 修复）；`mleader-tool.test.ts` owners 列表加入 `instructor-panel.ts`（仅工具
  图标映射，lane 更新并注释）；`concept-tray-drag.test.ts` 把 fog 之后的 no-op 断言改为
  真正末项 outliner/首项 entity_info（lane 修复）。修复后全量重跑通过。

```text
(cd apps/desktop-ui && npm test)
  PASS: tsc（多 tsconfig）+ Node tests 4103 passed / 0 failed

(cd apps/desktop-ui && npm run build)
  PASS: vite build（dist/assets/index-BqNk4cT8.css 657.67 kB；index-B9PNGDYi.js 4.09 MB）

python3 scripts/check-i18n.py       PASS: 10139 keys（2 catalogs，键/占位符一致）
python3 scripts/check-file-size.py  PASS: 6452 code files, limit 1000 lines
python3 scripts/check-file-naming.py PASS
cargo build -p app-linux --bin yacr --features tauri/custom-protocol --locked  EXIT 0
```

新增测试/fixtures：`concept-styles-panel.test.ts` + `sketchup-2026-styles-panel.json`、
`concept-utility-panels.test.ts` + `sketchup-2026-utility-panels.json`、
`concept-menu-completeness.test.ts`、`concept-tray-drag.test.ts` +
`concept-tray-drag-panel.json`；更新 `styles.test.ts`、`concept-domain.test.ts`、
`mleader-tool.test.ts`、`concept-manage-trays.test.ts`、`concept-preferences-dialog.test.ts`、
`domain-round50-truth.test.ts`、`sketchup-2024-concept.json` 等并通过。

## 6. 真实 Linux 宿主截图审阅

用内嵌 dist 的 `app-linux` debug `yacr`（Wayland native-below、Quadro P620 / Vulkan /
Mailbox），合成 DOM 脚本打开界面；`YACR_PROBE_CAPTURE_FULL` 产出 1920×1011 合成整窗
截图并人工查看（不提交）：

- **Styles 面板**：展开后显示当前“着色”、自绘立方体预览、Select/Edit 页签、“模型中 2”、
  线框/着色两个真实瓦片与说明；当前样式高亮。
- **Instructor 面板**（`RECTANG` 激活）：显示“矩形”、真实简短提示、Tool Operation/
  下一步、按键（回车确认 Esc 取消）、禁用上/下一步/了解更多与“演示动画不可用”占位框；
  布局完整无溢出。
- **托盘拖出浮动**：用合成 DOM DragEvent 从默认托盘拖动“材质”标题到画布
  (800,400) 释放，默认托盘“材质”行消失，出现独立浮动窗口（标题“材质”、停靠/关闭图标、
  真实材质面板内容）；证明拖出浮动与默认托盘过滤真实生效（合成事件，非 OS 拖拽）。
- 菜单结构/新增项由 `concept-menu-completeness.test.ts` 与实际截图顶栏确认（中文
  “扩展程序”等）。

**NOT VERIFIED / 未实现边界**：无参考截图自动像素 diff；无真实 OS 鼠标/键盘、真实
拖拽手势、DPI/缩放或其它平台运行时验收；Styles 仅两个真实模式且大部分官方 Edit
类别禁用；Instructor 只读且无媒体/帮助链接；Match Photo/Overlays/Make2D 仅外观统一，
未补后端能力；菜单新增项中 10 个为 honest pending（New Tray/3D Warehouse/
Collaboration Bar/Component Options/Component Attributes/Extension Manager/Help Center/
Hidden Geometry/Extension Warehouse/Shortcuts），Default Tray 子菜单未做；托盘拖拽
顺序/浮动为会话级不持久化、无 OS 级独立窗口、无 Make Tray/多托盘/托盘间拖拽；未运行
全量 Rust/clippy/wasm 门禁。
