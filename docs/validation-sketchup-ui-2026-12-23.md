# 概念域（`concept`）SketchUp 风格 UI 复刻第一轮（2026-12-23）

本轮把 `concept` 应用域的界面外观与交互按 SketchUp 2026 桌面界面复刻，参考官方 Help
页面与 2026.0 Release Notes 的界面截图/说明。工作由 4 个并发 worktree lane 完成
（shell / tray / status / dialogs），主控合并、运行契约测试与构建并修复集成问题。

**证据边界**：本轮运行了前端 `npm test`（tsc + Node 契约测试）、`npm run build`、
i18n / file-size / file-naming 静态门禁。**没有**做许可参考截图的逐像素 diff、截图
像素验收、原生宿主 UI 点击或其它平台运行时验收；Windows/macOS/Android/Web 运行时
本轮的 UI 改动一律 **NOT VERIFIED**。真实 Linux 宿主只用于下文第 5 节的文件打开探针，
不当作 UI 视觉验收。

## 1. 官方参考（仅作行为/版式基准，参考素材不入库）

本轮查阅的 Help 页面：

| 主题 | URL |
|---|---|
| Navigating the SketchUp Interface | <https://help.sketchup.com/en/sketchup/user-interface> |
| Toolbars | <https://help.sketchup.com/en/sketchup/toolbars> |
| Dialog Boxes and Trays | <https://help.sketchup.com/en/sketchup/dialog-boxes-and-trays> |
| Managing Dialog Boxes in Windows | <https://help.sketchup.com/en/sketchup/managing-dialog-boxes-windows> |
| Using the Measurements Box | <https://help.sketchup.com/en/sketchup/using-measurements-box> |
| Shortcuts / Default Keyboard Shortcuts | <https://help.sketchup.com/en/sketchup/shortcuts> |
| SketchUp Desktop 2026.0 Release Notes | <https://help.sketchup.com/en/release-notes/sketchup-desktop-20260> |

官方参考图（`image-sketchup-user-interface.png`、`image-sketchup-interface-toolbars.png`、
`image-sketchup-interface-statusbar.png`、`image_sketchup_toolbar.png`、
`SketchUp_GettingStarted_Interface_Toolbars2.png`、`windows-trays-panels-visibility.png`、
`image_dialog_boxes_trays.png`、`image_manage_tray_dialog.png` 等）只放在仓库外
（`/tmp/sketchup-ref/`），没有复制图标、截图或帮助正文进仓库。当前 Help 页面部分内容
已更新为统一界面的 2027 版本；本轮以 2026.0 Release Notes 与 2026 更新的页面文字/图为
2026 事实来源，未加入 2027 独有的 Procedures 菜单、Environments/Hatch Patterns 面板。

## 2. 四个 lane 的改动

### 2.1 shell（顶部 chrome）

- 新增 `ConceptTopToolbar`：在菜单栏下方、文档标签上方渲染横向 Getting Started 工具栏
  （Select、Eraser、Line、Arc、Rectangle、Push/Pull、Offset、Move、Rotate、Scale、Mirror、
  Tape Measure、Paint Bucket、Orbit、Pan、Zoom In、Zoom Out、Zoom Extents）。所有项复用
  既有真实 `CONCEPT_TOOLBAR` 对象和共享 `itemEnabled`/`runItem`/`unavailable` 路径；ORBIT
  仍按既有手势拒绝（`view.orbit.gesture`）显示为不可点命令，不是 pending。
- 左侧 Large Tool Set 重做成 SketchUp 外观：70px 列宽、两列 31px 按钮、图标 20/24px
  （由 9 行的 Toolbars 窗口开关控制）、1px 分组分隔线、淡蓝 hover/active。
- 菜单栏 concept 作用域样式：26px 行高保持共享契约；背景 `#f1f1f7`、文字
  `#252a2e`、12.5px；下拉白底、`#9a9da3` 边框、使用 `--shadow-rgb` 的阴影、行高 24px、
  隐藏面板标题 caption 和大写命令 token 列。其它域菜单渲染不变。
- concept 色彩 token 调整为量图值：`--chrome #f1f1f7`、`--chrome-2 #e0e1ea`、
  `--panel/--field #ffffff`、`--hover #e4f2fb`、`--line #c4c8d0`、`--text #252a2e`、
  `--accent #007ec0` 等。
- 工具栏偏好由 `toolbar-prefs.ts` 驱动（`gettingStarted` / `largeToolSet` / 7 个分组 id），
  非 concept 域仍保持原 18px 图标、原规则。

### 2.2 tray（默认面板）

- 新增 `ConceptTray`（仅 concept + right 侧）：托盘宽 359px；标题行高 29px，背景
  `rgb(241,241,246)`；面板头高 26px，背景 `rgb(224,225,233)`，标题 13px；chevron 在左；
  右侧 21×21 关闭按钮（点面板 × 从面板列表隐藏该面板）。
- **面板默认全部折叠**（focusedPanel 请求仍自动展开并滚动到该面板）；body 背景
  `rgb(244,247,252)`、左右 24px/上 16px 内边距。托盘标题行与面板标题行右键打开原位
  面板清单（✓ / 空白，支持 Escape、点击外部、方向键、Home/End、Enter/Space），点击切换
  显示状态，匹配 2026.0 Release Notes 的右键可见性说明。
- 新增纯 store `tray-layout.ts`（稳定快照 + subscribe；默认全可见，仅 chrome 本地，不写
  文档、不持久化；不伪造 Manage Trays / Make Tray / 拖拽面板）。
- Materials 面板改为 Select/Edit 两个页签，保留原有全部真实命令；清理了 `Styles` 面板的
  开发口吻段落及面板/材质/场景/阴影/雾/柔化等中英 key 的“未建模/pending”措辞。

### 2.3 status（状态栏与 Measurements）

- 新增 `ConceptStatusBar`；`StatusBarRegion` 对 concept 域渲染它，其它域仍用原
  `StatusBar`/`DomainStatusBar`。
- 尺寸：状态栏高 34px、白底、上边框 `#e3e4e6`；提示 13px `#454b53` 单行省略；
  Measurements 框 200×28px、填充 `#f1f1f7`、边框 `#acacb0`、圆角 4px、右边距 8px、无可见
  标签。保留真实错误横幅（可点击报告）与导入/Make2D/点云/恢复进度。**没有伪造**
  Geo-location pin / Model Info “i” 按钮（没有真实目标时不做假按钮）。
- Measurements 复用共享 `toolParameterViews` + `ParameterControls`（`shell.stepToolParameter`
  / `toggleToolParameter`），无本地参数状态、无直接 IPC；typed 参数以内联 input 显示，
  保留回车/blur 提交、Escape、方向键与焦点；无参数时为空框。
- 工具提示经 `concept/status-hints.ts`：步骤提示 > 工具默认提示 > Select 默认提示；新增
  22 个 `concept.status.*` 中英 key（含 Select 官方修饰键提示与主要工具简明提示）。移除了
  旧 `concept.measurements.*` 开发口吻 key；同步清理共享
  `status.tool_parameter.circle_sides.hint` 的 SketchUp/实现措辞。
- 核对官方 Default Keyboard Shortcuts：现有 `CONCEPT_SHORTCUTS` 表与官方默认一致
  （Space 选择、E/L/R/C/A/M/P/Q/S/F/T/O/H/Z/B/G、Shift+Z 缩放范围），未强行添加
  本仓库没有真实命令的 Shift+Space/I/K/Shift+S。

### 2.4 dialogs（Toolbars 窗口）

- 新增 `toolbar-prefs.ts`：9 行真实工具栏项（Getting Started、Large Tool Set、Camera、
  Construction、Drawing、Edit、Solid Tools、Standard、Views），默认全部可见；
  `largeIcons` / `tooltips` 两项显示偏好；快照稳定；纯 chrome-local。
- 新增 `ConceptToolbarsDialog`，按官方图还原 408×343 窗口：标题栏、Toolbars/Options
  两页签、checkboxes 列表、右侧 Reset/Reset All/New…/Rename…/Delete…、底部 Close；
  Reset/Reset All 真实作用于显示状态，New/Rename/Delete 因未支持自定义工具栏而禁用
  （中性 title，不假装成功）；Options 页的大/小图标与显示工具提示真实写 store。
  支持键盘切换页签、选中行、Escape 关闭、焦点进入与恢复。
- `View > Interface > Toolbars` 改为 shell action `conceptToolbars` 打开该窗口；
  命令行 `TOOLBAR` 仍保留（全局额外功能），Standard 工具栏按钮仍走原命令。
- 新 CSS 前缀 `concept-toolbars*`、`concept-toolbars-layer`，不改共享 `style.css` 的
  tray/toolbar/status 区域；`ShellChrome` 仅新增 `<ConceptDialogs />` 挂载。

## 3. 契约测试与构建结果

```text
(cd apps/desktop-ui && npm test)
  PASS: tsc（多 tsconfig）+ Node tests 3947 passed / 0 failed

(cd apps/desktop-ui && npm run build)
  PASS: vite build（dist/assets/index-DzbAvtmR.css 573.65 kB，index-BpqA9F1h.js 3.93 MB）

python3 scripts/check-i18n.py
  PASS: 9731 keys, 2 catalogs, keys/placeholders consistent, static references resolve

python3 scripts/check-file-size.py
  PASS: 6411 code files, limit 1000 lines

python3 scripts/check-file-naming.py
  PASS: no part<digits> path segments
```

新增的契约测试文件：

- `apps/desktop-ui/test/concept-chrome-parity.test.ts`
- `apps/desktop-ui/test/concept-tray-parity.test.ts`
- `apps/desktop-ui/test/concept-statusbar.test.ts`
- `apps/desktop-ui/test/concept-toolbars-dialog.test.ts`
- 对应 fixtures：`sketchup-2026-toolbars-dialog.json`、`sketchup-2026-tray.json`、
  `concept-statusbar-metrics.json`

**未运行 / 边界**：

- 未运行 Rust workspace 测试、`cargo clippy`、wasm 检查与全量门禁；本轮 UI 改动只涉及
  `apps/desktop-ui`、`crates/cad-ui-core/i18n` 与
  `scripts/web-ui-concept-case.cjs`，没有改动 Rust 行为。按仓库“日常只验证自己的改动
  范围”执行；全量门禁 **NOT RUN**。
- 未做真实窗口/原生宿主点击与截图像素对照；Windows/macOS/Android/Web 运行时
  **NOT VERIFIED**。参考截图的尺寸/色值来自官方图的人工量取并锁定进前端 fixture 与
  CSS 断言，不是许可截图的自动 diff。
- 面板宽度从 286px 变为 359px 会改变宿主 CAD 分区宽度；只验证了前端契约与构建，真实
  宿主分区 rect/渲染未在本轮做专项验收（Linux 真实宿主后续可补）。
- 尚未实现：Manage Trays / Make Tray / 托盘拖拽与浮动面板；自定义工具栏的新建/重命名/
  删除；状态栏 geo-location/Model Info 按钮；材质缩略图立方体/平面切换（下一轮候选）。

## 4. 本轮测试修复

合并后首次 `npm test` 出现 3 个失败，均已修复后重跑通过：

1. `concept-toolbars-dialog.test.ts`：非 async 测试函数中使用 `await readCatalog(...)` →
   改为 `async`。
2. `concept-menu-toolbar-admission.test.ts`：View > Interface > Toolbars 行改为 shell
   action 后，工具栏上的 `TOOLBAR` 命令不再有对应 menubar command 行 → 为 `TOOLBAR`
   明确例外并新增断言锁定该行为 `action === SHELL_ACTIONS.conceptToolbars`。
3. `theme.test.ts`：concept 菜单下拉与托盘菜单新增了裸 `rgba(0, 0, 0, …)` 阴影 →
   分别改为 `rgba(var(--shadow-rgb), …)`；托盘 CSS 同时把新增的 `#ffffff` 字面量改用
   `var(--field)`。

## 5. 真实 Linux 宿主文件打开探针（发现的独立问题）

在合并后的前端上，用真实 Linux `app-linux` debug `yacr`（Wayland `native-below`，
Quadro P620 / Vulkan / Mailbox，`YACR_PROBE_CAD_LOG=1`，Vite 开发服务器提供 React 前端）
对 `fixtures/unpublic/test-tangent-real.dwg` 做了打开探针：

- `--open` 与开始页 `cad_open_recent`（opaque = `fixtures/unpublic/test-tangent-real.dwg`）
  两条路径，宿主都返回 `entityCount = 87299`、`loading=false`、`error=null`，并真实呈现
  帧（`cad-frame presented ... Quadro P620`）。
- 但 React 前端随后报 `Error: CAD_STATUS_INVALID` 并停留在开始页。定位到
  `parseCadStatus` 的 `textStyles` 行校验：该 DWG 的 STYLE 表包含一条
  `name: ""`、`inUse:false`、`usageCount:0` 的未使用文本样式（资源键为一个 DWG 路径），
  而前端契约明确拒绝空名样式行。
- 根因在 `crates/cad-connector-acadrust/src/builder/new.rs` 的 `read_styles()` 把空名
  STYLE 行也写入了文档库。修复（commit `fc7bb50ea`）：`read_styles()` 跳过空/纯空白名称
  的 STYLE 行，不写 `style_ids`/`style_fonts`，仍按源索引继续（后续样式 `StyleId` 不
  重排），并记录 `import.text_style_unnamed` 诊断；新增合成 DXF 回归测试
  `unnamed_style_row_is_skipped_without_renumbering_the_following_style`。前端严格校验
  未放宽，状态投影也未隐藏非法行。
- **修复后复测**（同一 Linux 宿主，重新构建 `app-linux` debug `yacr` 后用 Vite 开发
  前端运行 `cad_open_recent` 探针）：`cad_open_recent` 返回 `accepted:true`，宿主
  `entityCount=87299`、`loading=false`、`error=null`；React 界面离开开始页（
  `hasStart=false`），`bodyText` 为文档界面，`role=alert` 为空，不再出现
  `Error: CAD_STATUS_INVALID`。该探针仍使用合成 DOM/IPC 驱动，**不是**真实 OS 鼠标或
  像素验收。
- **DWG 修复验证命令**：
  `cargo test -p cad-connector-acadrust --lib unnamed_style_row_is_skipped_without_renumbering_the_following_style --locked`
  → 1 passed；`cargo test -p cad-connector-acadrust --lib dxf --locked` → 71 passed；
  `cargo build -p app-linux --bin yacr --locked` → EXIT 0。
- 该探针只证明宿主打开/呈现与前端状态解析路径；**不是** UI 像素/点击验收，也不是
  真实 OS 鼠标或 Windows/macOS 结论。
