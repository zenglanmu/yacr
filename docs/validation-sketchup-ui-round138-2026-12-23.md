# 概念域 SketchUp 风格 UI 第十八轮（2026-12-23）

本轮 3 个并发 worktree lane：Model Info Dimensions/Text 真实样式列表、View 菜单 UCSICON
真实切换、Default Tray 浮动/左右停靠。主控合并、运行前端测试/构建/门禁，并在真实 Linux
宿主做合成 DOM 探针/截图审阅。

**证据边界**：运行了 `npm test`（tsc 多 tsconfig + Node 契约）、`npm run build`、i18n /
file-size / file-naming 门禁、`cargo build -p app-linux --bin yacr --features
tauri/custom-protocol --locked`，以及真实 Linux Wayland + Quadro P620 的 1920×1011 合成
整窗截图与合成 DOM 探针（非真实鼠标/键盘）。没有参考截图逐像素 diff、真实 OS 鼠标/
键盘/拖拽、DPI 缩放或其它平台运行时验收；Windows/macOS/Android/Web **NOT VERIFIED**；
无真实 WebView 重启；本轮无 Rust 改动，未运行 Rust 定向测试。

## 1. Model Info Dimensions / Text 真实只读样式（modelinfo-styles）

- 新 `model-info-styles.ts`（209 行）：`modelInfoDimStyles`/`modelInfoTextStyles` 纯视图
  模型：状态 loading→no-document→unavailable（投影缺失/非数组）→empty→rows；保持 host
  顺序、无 cap；只复制真实字段。Dimensions 字段 textHeight/arrowSize/scale/decimals/
  textStyleName，`current` 仅 host boolean true 标记，`inUse` 缺失→null；Text 字段
  fontName/fontStyle/bigFont/useBigFont/height/widthFactor/annotative（无 current；
  inUse 缺失 null；boolean 用 text.yes/no）；数值 String() 真实格式化（保留 0/小数，
  非有限/空白→unavailable），不造默认值；不用 dimStylesOf/textStylesOf（它们把缺失
  强制为 []，无法区分空/不可用）。
- 新 `ConceptModelInfoDimensionsPage.tsx`（169 行）与 `ConceptModelInfoTextPage.tsx`
  （143 行）：真实列表/总数/只读说明；保留原禁用 Fonts/Color/Leader/对齐/引线控件与中性
  title；Text 无“当前”假标记。`ConceptModelInfoDialog` 870→812 行改为导入新页；其它
  页/导航/焦点/Escape/关闭不变；CSS 新增 `.concept-model-info__styles*`（列表
  max-height 168/overflow-y auto/2 列 field grid/badge/cursor:default 无 pointer）；
  i18n +37（dimensions 17、text 20）中英无品牌/开发词。
- 新增 414 行 `concept-model-info-styles.test.ts`（真实映射/顺序/不造假/数值/current
  仅真值/text 无 current/缺失 inUse/状态优先级/只读无 onClick/invoke/useState/CSS/a11y/
  双语键与占位）；更新 model-info/branding/actions/credits 测试的页面切分与扫描。
  **边界**：只读展示真实 host 投影，无写入/IPC/Rust；缺失投影显示不可用、空列表显示
  空态；未做真实鼠标/键盘/截图验收。

## 2. View 菜单 UCSICON 真实切换（ucsicon-menu）

- View > Interface 行保持 id `UCSICON`/icon axes/顺序 `TOOLBAR, GRID, UCSICON`，command
  由 `UCS` 改为真实 bare `UCSICON`（host 已有 Toggle，见 `argument-ucs-grammar.ts`
  `UCSICON ON|OFF|TOGGLE|T` 与 `app_ucs.rs`），labelKey 改用既有 `draw.kind.ucsicon`
  （“UCS 图标 (UCSICON)”/“UCS icon (UCSICON)”）并加 hintKey `draw.kind.ucsicon.hint`；
  无新 i18n key。menuChecked 仍读真实 `status.ucs.iconVisible`，点击后状态刷新/勾选联动；
  `UCSICON` 是共享基座命令（无需改 command-domains/grammar/HOST_NAMES）；点击仍经
  RibbonMenuBar→itemEnabled→runItem→shell.runCommand 唯一 funnel；无新 Rust/IPC。
- 工具栏 `UCS` 工具不变（仍 command `UCS`、label concept.tool.axes、Help label 不变），
  但 View 菜单不再有 `UCS` 行（原由 UCSICON 行承担图标开关）；Help Center 收集到
  `UCSICON`（label/hint/icon/category=view）且 `UCS` 仍是独立 Help 行；Shortcuts 可绑定
  `UCSICON`；更新 view-menu-checks/menu-toolbar-admission/help-center/shortcuts-edit 测试。
- **边界**：工具栏 UCS 此后无菜单副本（仍有 Left/Top Construction 工具栏、命令行、Help、
  快捷键）；这是有意的 UI 语义变化；未做真实 DOM 点击/勾选联动验证。

## 3. Default Tray 浮动/停靠（default-tray-float）

- `tray-layout` snapshot 新增 `defaultDock:'left'|'right'|'floating'`（默认 right）与
  `defaultPosition:{x,y}|null`；新增 `conceptDefaultTrayDock/Position`、
  `setConceptDefaultTrayDock`、`floatConceptDefaultTray(position?)`、
  `dockConceptDefaultTray(side='right')`、`setConceptDefaultTrayPosition`；无变化/非法
  保持身份/不通知；reset 恢复 right/null；与 trayHidden、面板 hidden/floating、custom
  trays/dock 分离。`tray-storage` 保持 v1 兼容：serialize/parse 新字段，旧数据缺失默认
  right/null，非法 dock 回退 right，位置校验/0 clamp/roundtrip。
- `ConceptTray` 支持 side 与 floating 变体：浮动时渲染 fixed 对话框（role=dialog、
  aria-modal=false、aria-labelledby、tabIndex=-1、焦点、Escape 隐藏、标题栏拖动
  setPointerCapture、clamp、双击/pin 停靠右侧、X/关闭隐藏、右键面板菜单新增真实 Dock
  Left / Dock Right / Float Default Tray 菜单项；复用 14 面板折叠/重排/拖出/跨托盘/
  隐藏/Manage Trays）。`ConceptFloatingTrays` 仅在 concept + defaultDock==='floating' +
  !trayHidden + 非移动端挂载；`Workspace` 浮动时不渲染 DomainTray flex 列、defaultDock
  'left' 时挂左侧、'right' 回右列；`DomainTray` concept 分支传 side。
- 新 `concept-default-tray.css`（Default left dock 宽度/边框、浮动列表滚动、docked 菜单
  当前项）；i18n +2 `concept.tray.dock_default`/`float_default`；Window>Default Tray
  子菜单保持 Show/Hide 与面板勾选（未新增浮动行，由标题右键菜单提供停靠）。新增
  `concept-default-tray-float.test.ts`，更新 docked-trays/parity/persistence 测试。
- **边界**：移动端（shell.mobile）不渲染浮动 Default Tray（偏好保留，DomainTray 桌面
  专属）；Default 浮动宽度 340px clamp；Escape/X 通过 trayHidden 隐藏整个托盘，可从
  Window>Default Tray Show/Hide 恢复；未做真实 DOM/WebView 拖动/Escape/右键点击/截图
  验收；自定义 dock rail/浮动窗口/拖拽/Manage Trays 逻辑复用未改。

## 4. 最终验证

```text
(cd apps/desktop-ui && npm test)
  PASS: tsc（多 tsconfig）+ Node tests 4482 passed / 0 failed

(cd apps/desktop-ui && npm run build)
  PASS: vite build（dist/assets/index-lttMIMBB.css 697,274 B；index-4EErDAdR.js 4,303,005 B）

python3 scripts/check-i18n.py       PASS: 10459 keys（2 catalogs，键/占位符一致）
python3 scripts/check-file-size.py  PASS: 6523 code files, limit 1000 lines
python3 scripts/check-file-naming.py PASS
cargo build -p app-linux --bin yacr --features tauri/custom-protocol --locked  EXIT 0
```

本轮合并无失败/无测试修复（三 lane 合并后首次全量 `npm test` 即 4482/0）。新增/更新
测试与 fixtures：`concept-model-info-styles.test.ts`、`concept-model-info*` 相关、
`concept-view-menu-checks.test.ts`、`concept-menu-toolbar-admission.test.ts`、
`concept-help-center.test.ts`、`concept-shortcuts-edit.test.ts`、
`concept-default-tray-float.test.ts`、`concept-docked-trays.test.ts`、
`concept-tray-parity.test.ts`、`concept-tray-persistence.test.ts`。

## 5. 真实 Linux 宿主截图审阅

用内嵌当前 dist 的 `app-linux` debug `yacr`（Wayland native-below、Quadro P620 / Vulkan /
Mailbox），合成 DOM 脚本打开界面；`YACR_PROBE_CAPTURE_FULL` 产出 1920×1011 合成整窗
截图并人工查看（不提交）：

- **Default Tray 浮动端到端探针**：右击默认托盘标题打开包含“浮动默认面板”的菜单 → 点击
  浮动。截图确认：右侧 flex 托盘列消失（画布扩展），画布左上方出现标题“默认面板”的
  浮动窗口（含 pin 停靠按钮、关闭 X、14 个折叠面板行，如 实体信息/材质/组件/样式/标记/
  场景/阴影/雾/照片匹配/生成二维图/柔化边线/叠加/讲师/大纲），布局/阴影正常。探针后已
  清除 `yacr.concept.trayLayout` localStorage 恢复默认；证明右击→浮动→Workspace 布局
  链路真实生效（合成 DOM，非真实鼠标）。
- Model Info Dimensions/Text 新样式列表、View UCSICON 点击切换/勾选联动未做真实 DOM
  截图/点击验收，由 Node 契约/源码断言覆盖，仍 **NOT VERIFIED**；前几轮界面回归正常，
  无 AI 插件失败模态。

**NOT VERIFIED / 未实现边界**：无参考截图自动像素 diff；无真实 OS 鼠标/键盘/拖拽、
DPI/缩放或其它平台运行时验收；无真实 WebView 重启验收；Model Info Dimensions/Text
只读投影、缺失不可用；UCSICON 菜单行替代了原 UCS 报告菜单行、工具栏 UCS 暂无菜单副本；
Default Tray 浮动在移动端不显示（偏好保留）、宽度固定 340px、Escape/X 隐藏整个托盘；
未做真实拖拽 DOM 验证；本轮无 Rust 改动，未运行全量 Rust/clippy/wasm 门禁。
