# 概念域 SketchUp 风格 UI 第二十六轮（2026-12-23）

本轮 2 个并发 worktree lane：Preferences > Workspace 真实导航栏/ViewCube 开关、Getting
Started 顶栏真实扩展管理器按钮。主控合并、修复一处测试期望、运行前端测试/构建/门禁，并在
真实 Linux 宿主截图审阅。

**证据边界**：运行了 `npm test`（tsc 多 tsconfig + Node 契约）、`npm run build`、i18n /
file-size / file-naming 门禁、`cargo build -p app-linux --bin yacr --features
tauri/custom-protocol --locked`，以及真实 Linux Wayland + Quadro P620 的 1920×1011 合成
整窗截图人工审阅（截图不入库）。没有参考截图逐像素 diff、真实 OS 鼠标/键盘/拖拽、DPI
缩放或其它平台运行时验收；Windows/macOS/Android/Web **NOT VERIFIED**；无真实 WebView
重启；本轮无 Rust 改动，未运行 Rust 定向测试。

## 1. Preferences > Workspace 导航栏/ViewCube 开关（workspace-nav）

- `ConceptWorkspacePage.tsx` 在 Options 与 Toolbars 之间新增“导航/Navigation”分组：
  真实复选框 `#concept-preferences-show-navbar`（`navbarVisible`）、
  `#concept-preferences-show-viewcube-2d`（`viewCubeIn2d`）、
  `#concept-preferences-show-viewcube-3d`（`viewCubeIn3d`）；`checked={draft.x===true}`，
  `disabled={!xAvailable || busy}`（`xAvailable=settingsReady && draft.x!==null`），不可用
  时 title 为既有中性 `concept.preferences.unavailable`。
- 读取走现有 `readSettings(invoke)`（唯一 `cad_settings` 读路径）：`CadSettings` 实际字段
  `navbarVisible`/`viewCubeIn2d`/`viewCubeIn3d`，严格 boolean；缺失/类型不符（0/1/字符串）
  映射 null，不把 undefined 当 false；未用 `cad_status.navigation` 作读源。写入唯一经
  `writeSetting(invoke,key,value)` → `cad_set_setting`，只对 baseline/draft 严格不等字段
  写 bool；`conceptPreferencesWrites` 顺序在 pickboxSize 后依次三键；回读
  `conceptPreferenceWriteVisible` 新增三键严格 boolean 比较，沿用 settle 重试/failed/stale。
  未读写 `navvcubeDisplay` bitmask（只编辑两个真实 gate boolean；若 bitmask 对视图类为 0，
  仅设 gate 不会使 ViewCube 显示，遵守既有语义不碰 bitmask）。
- Dialog 仅下发最小 dispatch/state（busy/settingsReady/3 selector callback、EMPTY_SETTINGS
  扩 3 字段）；read→baseline/draft→OK 只写变化→settle→成功才 close；失败 setError/保留
  草稿不关窗；Cancel/X/遮罩/Esc 丢弃草稿不写；`settingsReady=loadPhase==='ready' &&
  baseline!==null`，读取失败控件禁用并显示真实加载错误。Reset Workspace 仍只重置
  toolbar/tray stores，保留 staged 设置（含新三键），不重置 root 设置；现有 Workspace/
  Toolbars 即时开关与其它 Preferences 页不回归。i18n +4（navigation_section/show_navbar/
  show_viewcube_2d/show_viewcube_3d）中英；无 CSS 改动（复用现有 row/check/label 样式）。
- 新增 `concept-preferences-workspace-navigation.test.ts`（390 行）覆盖真实读值/严格
  boolean/缺失禁用/dirty 仅变化/写入 key bool/无变化不写/回读可见性/settle 成功 stale
  failed/Reset 保留/控件 aria/源码无直接 invoke/localStorage/useState/cad_status/bitmask/
  现有开关不回归/i18n 无品牌开发词；更新 settings/dialog/workspace tests 的 draft 字段与
  props 期望。**边界**：测试为 Node 无 DOM 纯 helper+源码断言；未做真实 WebView 点击/截图
  验收（主控合成截图见 §4）。

## 2. Getting Started 顶栏扩展管理器按钮（topbar-ext）

- `toolbar.ts` 新增 `CONCEPT_TOP_EXTENSIONS_ID='concept.extensions'` 与 top-only
  `TOP_EXTENSIONS`（labelKey 复用 `concept.tool.extension_manager`、icon `plugins`、
  action 复用现有 `SHELL_ACTIONS.conceptExtensionManager`）；`CONCEPT_TOP_TOOLBAR` 末尾
  新增独立 `extensions` group（位于 navigate/FIT 之后）；未改 `CONCEPT_TOOLBAR` 左栏/
  命令目录/快捷键表。`ConceptTopToolbar` 仅注释更新，复用现有 TopToolButton/
  itemEnabled/runItem（action 恒可用，应用级，无文档也可用）。
- 真实入口复用：既有 `conceptExtensionManager` → `shell-value.ts`
  `openOptionsDialog(requestOpenPopup, 'plugins')`（与 Extensions 菜单 EXTENSIONMANAGER
  同一入口、打开真实 Plugins 页）；无新 i18n/CSS/IPC/命令/Rust。
- 新增 `concept-topbar-extensions.test.ts`（150 行）：最右独立 group/唯一 item/id/icon/
  label/action token、无 command/variants/pendingKey；不入左栏/命令目录/快捷键表；顶栏
  action 仅 Search+Extension Manager（另加既有 `select` active-tool action），无
  EXTENSIONWAREHOUSE/3DWAREHOUSE/WAREHOUSE/LAYOUT 假按钮；Ribbon action 分支先于 command
  且 itemEnabled action 恒真；shell-value 仅一个 conceptExtensionManager 分支调用真实
  Plugins 入口且无 invoke/submitCommand/runCommand；menus EXTENSIONMANAGER 共享 action/
  label/icon；i18n 复用无品牌。更新 `concept-chrome-parity`/`concept-topbar-search` 的
  顶栏 group/item 顺序期望。
- **主控修复**：合并后首次全量测试失败 1 项——`concept-topbar-extensions` 把顶栏所有
  action 仅期望为两个 top-only `concept*`，但既有 `select` 行本身也是 action；已把期望
  改为 `['conceptExtensionManager','conceptSearch','select']` 并注明 select 是既有
  active-tool action（仍断言两个 concept* top-only 与无仓库/布局假按钮），复跑 4574/0。
  **边界**：仅契约/静态检查；未做真实 WebView 点击/视觉验收（主控合成截图见 §4）。

## 3. 最终验证

```text
(cd apps/desktop-ui && npm test)
  首跑合并后 FAIL 1（上述 topbar-extensions 测试期望）→ 主控修正测试期望后 PASS:
  tsc（多 tsconfig）+ Node tests 4574 passed / 0 failed

(cd apps/desktop-ui && npm run build)
  PASS: vite build（dist/assets/index-D8Am2cW-.css 704,037 B；index-eoE9GbBF.js 4,336,660 B）

python3 scripts/check-i18n.py       PASS: 10502 keys（2 catalogs，键/占位符一致）
python3 scripts/check-file-size.py  PASS: 6534 code files, limit 1000 lines
python3 scripts/check-file-naming.py PASS
cargo build -p app-linux --bin yacr --features tauri/custom-protocol --locked  EXIT 0
```

新增/更新测试：`concept-preferences-workspace-navigation.test.ts`、
`concept-preferences-settings.test.ts`、`concept-preferences-dialog.test.ts`、
`concept-workspace-prefs.test.ts`、`concept-topbar-extensions.test.ts`、
`concept-topbar-search.test.ts`、`concept-chrome-parity.test.ts`。

## 4. 真实 Linux 宿主截图审阅

用内嵌当前 dist 的 `app-linux` debug `yacr`（Wayland native-below、Quadro P620 / Vulkan /
Mailbox），合成 DOM 脚本打开 Preferences Workspace 页；`YACR_PROBE_CAPTURE_FULL` 产出
1920×1011 合成整窗截图并人工查看（不提交）：

- **Preferences Workspace**：显示“使用大工具按钮”及新“导航”分组（显示导航栏、在 2D 视图
  中显示 ViewCube、在 3D 视图中显示 ViewCube 三个真实复选框，均为勾选）；“工具栏”分组
  （显示入门工具栏/显示大工具集）与“重置工作区”仍在；布局未溢出。
- **Getting Started 顶栏**：最左搜索 magnifier，最右 FIT 之后出现扩展管理器（plugins）
  图标，分组/高度/顺序正常。未点击新开关/扩展按钮做真实 DOM 交互验收（由 Node 测试/
  源码断言覆盖），仍 NOT VERIFIED；前几轮界面回归正常，无 AI 插件失败模态。

**NOT VERIFIED / 未实现边界**：无参考截图逐像素 diff；无真实 OS 鼠标/键盘/拖拽、
DPI/缩放或其它平台运行时验收；无真实 WebView 重启验收；导航/ViewCube 开关读取
`cad_settings` 根偏好，不编辑 `navvcubeDisplay` bitmask（bit=0 时 gate=true 不显示）；
扩展管理器为 top-only action，复用既有 Plugins 页入口，无仓库/布局假按钮；未做真实 DOM
点击验收；本轮无 Rust 改动，未运行全量 Rust/clippy/wasm 门禁。
