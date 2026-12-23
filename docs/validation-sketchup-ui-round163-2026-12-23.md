# 概念域 SketchUp 风格 UI 第四十三轮（2026-12-23）

本轮 2 个并发 worktree lane：拆分 MaterialsPanel（预览/网格组件）、拆分
preferences-draft.ts 设置词汇 helper（行为/API 不变，释放 1000 行上限压力）。主控合并、
运行前端测试/构建/门禁；本轮无可见布局变化，未另拍整窗截图。

**证据边界**：运行了 `npm test`（tsc 多 tsconfig + Node 契约）、`npm run build`、i18n /
file-size / file-naming 门禁、`cargo build -p app-linux --bin yacr --features
tauri/custom-protocol --locked`。没有参考截图逐像素 diff、真实 OS 鼠标/键盘/拖拽、DPI
缩放或其它平台运行时验收；Windows/macOS/Android/Web **NOT VERIFIED**；无真实 WebView
重启；本轮无 Rust/i18n/CSS 改动，未运行 Rust 定向测试；未做真实 DOM/视觉验收。

## 1. MaterialsPanel 拆分（materials-split）

- 新增 `MaterialsPreview.tsx`（88 行）：具名导出 `MaterialsPreview` + renderCube；只渲染
  预览框/立方体/平面/纹理徽标，收 entry/faces/shape；无 state/ref/effect/store/shell/
  invoke/命令/存储。
- 新增 `MaterialsGallery.tsx`（208 行）：具名导出 `MaterialsGallery`；承载 Select tab
  工具栏/来源下拉/空态/5 列 tile 网格；只接 props 回调，无 hooks/命令/IPC/存储。
- `MaterialsPanel.tsx` 851→699 行：保留全部共享状态/逻辑（state/tab/paletteSource/
  selectedName/editor/modeMenu、tileRefs、useMemo 派生、load/error effect、mode-menu
  dismissal、updateDraft/commitEdit/removeSelectedMaterial/createMaterial/
  copySelectedMaterial/paintSelected/paintEntry、toggleModeMenu/onGridContextMenu、
  唯一 onGridKeyDown、Name 行/tabs/Edit 表单+MaterialOpacityField/错误空态 notice/底部
  actions/mode menu）；仅将 Preview JSX 与 Select 工具栏/网格渲染委派子组件；tile
  click 逻辑移入 Panel paintEntry（Gallery 仅 onPaintEntry），网格键盘 handler 仍在
  Panel、Gallery 转发 `onKeyDown={onGridKeyDown}`；Edit 表单仍留 Panel（useState 仍 7/
  useEffect 3/useRef 1），新组件零 hooks；无新 state/命令/IPC/存储/文案/CSS/循环；
  `materials.ts`/`materials-panel.ts`/CSS/i18n/Rust 未改。
- 测试更新 `concept-materials-keys.test.ts`（grid slice/唯一 onKeyDown 读 Gallery；
  Panel 保留唯一 handler；tile click 断言改为 Gallery onPaintEntry + Panel paintEntry
  内原 shell.runCommand(paintCommand) + setSelectedName/setEditor；未删/放宽）、
  `concept-materials-panel.test.ts`（预览 class 读 Preview；Panel 断言渲染顺序；i18n
  扫描组合读取）、`concept-materials-persistence.test.ts`（Preview 读 flat--preview、
  Gallery 读 tile shape、二者无 storage/品牌）；新增 278 行
  `concept-materials-split.test.ts`（具名导出/Panel import+render/tray 导出链/props 绑定/
  DOM-aria-data-class 保留/import 集/无循环/display-only 禁止项/状态所有权与 hook 计数/
  唯一 onGridKeyDown/新组件 0 hooks/行数 band）。**边界**：纯表现拆分，行为/文案/aria/
  class/CSS 零变更；Edit 表单仍留 Panel（如需再抽 Panel 约 440 行，本轮未做）；未真实
  DOM/键盘/截图验收。

## 2. preferences-draft.ts 拆分（prefs-draft-split）

- 新增 `preferences-draft-defaults.ts`（277 行）：迁移设置词汇（所有 setting key 常量/
  边界/默认值、WGPU token 类型与 isWgpuBackend/WGPU_BACKEND_CHOICES、
  ConceptPreferences* 接口/联合类型、parseRecoverySeconds/parseCrosshairSize/
  parsePickboxSize，以及 settingsRecoverySeconds/settingsBoundedInteger/
  frozenSupportPaths/optionalSupportPathsEqual 抽取 helper）；仅 import options/fonts/
  format-notice 三个模块，无 React/hook/shell/invoke/state/存储。
- `preferences-draft.ts` 867→669 行：显式 import + 具名 re-export 保持原有 58 个具名
  导出（脚本比对 original 58/new 58）；settingsFrom/draftFrom/withSettings/全部 with.../
  support paths/writes/dirty/apply/reset 原实现未改（writes 顺序、wire 映射、errorKey、
  Reset 保留 staged root/fonts 语义均原样）；无重复定义；无循环（defaults 仅依赖 options/
  cad 模块，main 单向依赖 defaults）。
- 测试更新 settings/workspace-navigation/files/drawing/graphics 的 draftSource 改
  main+defaults 拼接；dialog 品牌/开发词扫描加入 defaults；split 加入 defaults 循环与
  <1000 行断言；新增 163 行 `concept-preferences-draft-split.test.ts`（defaults 具名
  导出/main import-re-export 名单/无重复/精确 import 集/无循环/无 UI-hook-shell-invoke-
  state-存储/transitions-writes-reset 留在 main/行数 main 550–700、defaults<1000）。
  **边界**：纯词汇/类型/解析与 coercion 拆分，行为零变更、API 兼容；测试仅源码扫描改为
  拼接读取，无断言删除/放宽；未真实 DOM/视觉验收。

## 3. 最终验证

```text
(cd apps/desktop-ui && npm test)
  PASS: tsc（多 tsconfig）+ Node tests 4707 passed / 0 failed

(cd apps/desktop-ui && npm run build)
  PASS: vite build（dist/assets/index-BTqGsYug.css 707,097 B；index-DMD6lYIQ.js 4,367,958 B）

python3 scripts/check-i18n.py       PASS: 10532 keys（2 catalogs，键/占位符一致）
python3 scripts/check-file-size.py  PASS: 6570 code files, limit 1000 lines
python3 scripts/check-file-naming.py PASS
cargo build -p app-linux --bin yacr --features tauri/custom-protocol --locked  EXIT 0
```

合并无失败/无测试修复（两 lane 合并后首次全量 `npm test` 即 4707/0）。新增/更新测试：
`concept-materials-keys.test.ts`、`concept-materials-panel.test.ts`、
`concept-materials-persistence.test.ts`、`concept-materials-split.test.ts`、
`concept-preferences-settings/workspace-navigation/files/drawing/graphics/dialog/split
.test.ts`、`concept-preferences-draft-split.test.ts`。

**NOT VERIFIED / 未实现边界**：无参考截图逐像素 diff；无真实 OS 鼠标/键盘/拖拽、
DPI/缩放或其它平台运行时验收；无真实 WebView 重启验收；两 lane 均为行为不变拆分
（未新增用户功能/命令/IPC/i18n/CSS）；未做真实 DOM/视觉验收；本轮无可见布局变化未另拍
截图；本轮无 Rust 改动，未运行全量 Rust/clippy/wasm 门禁。
