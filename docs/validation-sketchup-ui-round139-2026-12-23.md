# 概念域 SketchUp 风格 UI 第十九轮（2026-12-23）

本轮 2 个并发 worktree lane：Component Attributes 菜单接入真实 Block Attribute Manager、
Preferences > Drawing 新增真实网格/光标/拾取框设置。主控合并、运行前端测试/构建/门禁，
并在真实 Linux 宿主截图审阅。

**证据边界**：运行了 `npm test`（tsc 多 tsconfig + Node 契约）、`npm run build`、i18n /
file-size / file-naming 门禁、`cargo build -p app-linux --bin yacr --features
tauri/custom-protocol --locked`，以及真实 Linux Wayland + Quadro P620 的 1920×1011 合成
整窗截图人工审阅（截图不入库）。没有参考截图逐像素 diff、真实 OS 鼠标/键盘/拖拽、DPI
缩放或其它平台运行时验收；Windows/macOS/Android/Web **NOT VERIFIED**；无真实 WebView
重启；本轮无 Rust 改动，未运行 Rust 定向测试。

## 1. Component Attributes 菜单 → 真实块属性管理器（component-attributes）

- concept `Window > Components` 的 `COMPONENTATTRIBUTES` 从 pending 改为真实入口：
  `{ id:'COMPONENTATTRIBUTES', labelKey:'concept.tool.component_attributes',
  icon:'properties', command:'BATTMAN', hintKey:'concept.tool.component_attributes.hint' }`，
  位置/顺序不变。`BATTMAN` 是共享基座命令（`commandAllowedInDomain('BATTMAN','concept')
  === true`，无需改 admission/command-domains）；有文档时 `admitCommandText` admitted、
  无文档按现有 DOCUMENT_SCOPED_COMMANDS 拒绝（菜单自动禁用，无假禁用）；点击走
  `runItem → shell.runCommand → submitCommand` 唯一 funnel，local selector
  `{kind:'blockAttributeManager'}` 打开真实 `openBlockAttributeManager()`/已挂载的
  BlockAttributeManagerDialog；未直接调用 open 函数、无新 action、无第二入口。
- fixture `pendingTools` 移除 `COMPONENTATTRIBUTES`，剩 5 个：HIDDENGEOMETRY /
  EXTENSIONWAREHOUSE / WAREHOUSE3D / COLLABORATIONBAR / COMPONENTOPTIONS；`COMPONENTOPTIONS`
  仍 pending（动态组件 options 无后端，不能映射同一块属性管理器以免混淆）。i18n +1 hint
  中英；BATTMAN 自动进入 Help Center（label=Component Attributes、hint=新 key、
  icon=properties、category=edit）与 Shortcuts 可绑定目录（与 Help 目录同集合）。
- 测试更新 `concept-menu-completeness.test.ts`（command/label/hint/非 pending/准入/
  无文档拒绝/local selector desktop+mobile/typed BATTMAN EDIT 不本地拦截/menus 无直接
  invoke 或 open 调用/本地 selector 与 surfaces 接线）、`concept-help-center.test.ts`
  （pending 5、BATTMAN Help entry）、`concept-shortcuts-edit.test.ts`
  （isBindableConceptCommand('BATTMAN')、label）、`domain-round50-truth.test.ts`。**边界**：
  Component Options 保留 pending；菜单位置不变；无文档沿用文档范围准入；未做真实 DOM
  点击/截图验收。

## 2. Preferences > Drawing 真实网格/光标/拾取框设置（drawing-prefs）

- 新 `ConceptPreferencesDrawingPage.tsx`（184 行）：Drawing 页顶部新增“光标与网格/Cursor
  & Grid”真实分组：`#concept-preferences-show-grid` checkbox（`grid`）、
  `#concept-preferences-crosshair-size` number（1..100 %）、
  `#concept-preferences-pickbox-size` number（1..50 px），aria-label/htmlFor、忙/不可用
  禁用中性 title；原禁用官方控件（点击样式/套索方向/显示十字光标/prepick/旋转夹点）
  id/label/checked/disabled/title 原样保留。
- `ConceptPreferencesDialog.tsx`（830 行）改用新页并扩展 controls/confirm 错误映射；
  其余 General/Compatibility/Files/Workspace/Shortcuts 行为不变。
- `preferences-draft.ts`（596 行）扩展真实设置读写：`GRID_SETTING='grid'`、
  `CROSSHAIR_SIZE_SETTING='crosshairSize'`、`PICKBOX_SIZE_SETTING='pickboxSize'`、
  `CROSSHAIR_PERCENT_FIELD='crosshairPercent'`；read snapshot `crosshairPercent` →
  settings `crosshairSize` → draft `crosshairSizeText`（pickbox 同理）；`parseCrosshair/
  PickboxSize` 整数范围校验；`withConceptPreferencesGrid/CrosshairSizeText/
  PickboxSizeText`；`conceptPreferencesWrites` 仅变化字段逐 key 写（bool/number），非法值
  返回 `invalid_crosshair_size`/`invalid_pickbox_size` 且不发任何写；回读 adopt；
  override 保留新字段；Reset Workspace 只重置 toolbar/tray、保留新设置字段。
  `preferences-settings.ts` 的 `conceptPreferenceWriteVisible` 新增 grid（snapshot
  boolean 严格相等）、crosshairSize（经 crosshairPercent 比较）、pickboxSize case。
  CSS + `.concept-preferences__unit`；i18n +7（含 hint/error）中英。
- 新增 419 行 `concept-preferences-drawing.test.ts`（snapshot 种子/read-wire 错位/only-
  changed keys/types/范围/无效值/wire mismatch 可见性/settle 首次确认/失败/部分失败/
  不可用 key 不写/回读 adopt/源码真实控件/aria/disabled/无 invoke/无新存储/i18n/CSS）；
  更新 preferences-settings/dialog/workspace tests 的 draft 结构与扫描。
- **边界**：grid/crosshairSize/pickboxSize 是本应用自有的真实绘图辅助设置（并非官方
  Drawing 页既有字段；官方禁用控件保持不动）；读用 `crosshairPercent`、写用
  `crosshairSize`（测试钉死不写 crosshairPercent）；读取失败时控件禁用+真实错误；OK
  失败保留草稿且不关闭；Cancel/X/遮罩/Esc 丢弃草稿；无新 Rust/IPC/持久化；未做真实
  鼠标/键盘/DOM 交互与视觉截图验收。

## 3. 最终验证

```text
(cd apps/desktop-ui && npm test)
  PASS: tsc（多 tsconfig）+ Node tests 4495 passed / 0 failed

(cd apps/desktop-ui && npm run build)
  PASS: vite build（dist/assets/index-3XW6oDXG.css 697,354 B；index-DxVAhdQc.js 4,310,309 B）

python3 scripts/check-i18n.py       PASS: 10467 keys（2 catalogs，键/占位符一致）
python3 scripts/check-file-size.py  PASS: 6525 code files, limit 1000 lines
python3 scripts/check-file-naming.py PASS
cargo build -p app-linux --bin yacr --features tauri/custom-protocol --locked  EXIT 0
```

本轮合并无失败/无测试修复（两 lane 合并后首次全量 `npm test` 即 4495/0）。新增/更新
测试：`concept-preferences-drawing.test.ts`、`concept-preferences-settings.test.ts`、
`concept-preferences-dialog.test.ts`、`concept-workspace-prefs.test.ts`、
`concept-menu-completeness.test.ts`、`concept-help-center.test.ts`、
`concept-shortcuts-edit.test.ts`、`domain-round50-truth.test.ts`。

## 4. 真实 Linux 宿主截图审阅

用内嵌当前 dist 的 `app-linux` debug `yacr`（Wayland native-below、Quadro P620 / Vulkan /
Mailbox），合成 DOM 脚本打开 Preferences Drawing 页；`YACR_PROBE_CAPTURE_FULL` 产出
1920×1011 合成整窗截图并人工查看（不提交）：

- **Preferences Drawing 页**：顶部“光标与网格”显示真实“显示网格”已勾选、十字光标大小
  100 %、拾取框大小 10 px 及中性范围说明；下方原禁用官方控件（点击样式/继续绘制直线/
  套索方向/其他）保持禁用样式；确定/取消按钮正常，布局未溢出。
- Component Attributes 菜单打开真实 Block Attribute Manager 未做真实 DOM 点击/截图，
  由 Node 契约/源码断言覆盖，仍 NOT VERIFIED；前几轮界面回归正常，无 AI 插件失败模态。

**NOT VERIFIED / 未实现边界**：无参考截图自动像素 diff；无真实 OS 鼠标/键盘/拖拽、
DPI/缩放或其它平台运行时验收；无真实 WebView 重启验收；Component Options 仍 pending，
Component Attributes 指向真实 Block Attribute Manager（非动态组件属性）；Drawing 新
设置为应用自有真实设置（非官方 Drawing 页字段）；read/write wire 名差异依赖现有 host
映射；未运行全量 Rust/clippy/wasm 门禁。
