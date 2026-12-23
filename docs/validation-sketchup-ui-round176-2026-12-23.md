# 概念域 SketchUp 风格 UI 第五十六轮（2026-12-23）

本轮 2 个并发 worktree lane，均为行为不变的结构拆分：ScenesPanel 展示块拆分、
preferences-draft 严格 snapshot 映射/seed helper 拆分。主控合并、运行前端测试/构建/
门禁。

**证据边界**：运行了 `npm test`（tsc 多 tsconfig + Node 契约）、`npm run build`、i18n /
file-size / file-naming 门禁、`cargo build -p app-linux --bin yacr --features
tauri/custom-protocol --locked`。没有参考截图逐像素 diff、真实 OS 鼠标/键盘/拖拽、DPI
缩放或其它平台运行时验收；Windows/macOS/Android/Web **NOT VERIFIED**；无真实 WebView
重启；本轮无 Rust/i18n/CSS/用户行为改动，未运行 Rust 定向测试；无可见布局变化，未另拍
整窗截图。

## 1. ScenesPanel 展示块拆分（scenes-panel-split）

- `ConceptScenesPanel.tsx` 847→720 行：保留实际具名导出 `ScenesBody`、props/import 路径
  与全部共享 state/refs/effects/actions/命令（readScenes、submitAction、播放 timer/queue、
  菜单模型/dispatch、选择/重命名/确认/键盘）；仅渲染改为挂载三个展示组件。
- 新增 `ScenesPanelHeader.tsx`（62 行）：错误/问题 alert + Add 工具条；
  `ScenesPanelList.tsx`（98 行）：空/加载态 + `ScenePanelRows` + truncated note；
  `ScenesPanelActions.tsx`（123 行）：名称保存 + Play/ScenePlayInterval/Update/Rename +
  hint。三者仅 props/回调 + useI18n，无 state/命令/IPC/存储/CSS/循环 import。
- 未触碰 `ScenePanelRow.tsx`/`ScenePanelContextMenu.tsx`/`ScenePlayInterval.tsx`/
  `scenes-panel.ts`/CSS/i18n/Rust；行为/DOM 顺序/class/aria/disabled/title/onClick 语义
  逐项保留（errorReason 由 state.phase==='error' 派生原条件；truncated 传 total；list 原样
  转发 row 回调）；导出名历来是 `ScenesBody`（不是 ConceptScenesPanel），
  `tray-display-bodies.tsx`/`tray-body.tsx` 链未变。
- 测试：更新 panel-split/play/play-delay/row-arrows/row-split/active 读真实新组件或切片
  （组合断言未放宽）；新增 439 行 `concept-scenes-panel-chrome.test.ts`（具名导出/旧
  文件 import+render/挂载顺序/DOM-aria-class 契约/精确 import 集与显式扩展名/无循环/
  display-only/state 所有权/行数 band main 600–720/双语 key 与无品牌开发口吻）。
- **边界**：纯表现层拆分，行为预期零变更；lane 未运行 tsc/测试，主控首跑 4820/0 确认；
  未真实 DOM/键盘/WebView。

## 2. preferences-draft helper 拆分（prefs-draft-split）

- `preferences-draft.ts` 808→637 行；新增 `preferences-draft-settings.ts`（190 行）独占
  严格 snapshot 映射 `conceptPreferencesSettingsFrom`、fresh draft seed
  `conceptPreferencesDraftFrom`，以及字体目录草稿字段 helper
  `draftFontsDirOverride`/`draftFontsDirEffective`（由 draft 的 adopt 流程单向 import 供
  `withConceptPreferencesSettings` 复用；无回指/无循环）。
- draft 保留 `withConceptPreferencesSettings`、全部 `withConceptPreferences*` staging、
  support paths、dirty/apply/reset，并通过 `export { ... } from
  './preferences-draft-settings.ts'` 重导出两函数；全部公开具名导出/类型/
  `conceptPreferencesWrites` 重导出保留（脚本比对原/新导出集合无缺失）；搬出函数体逐字
  保留；settings 字段严格读取、缺失/非法→null、seed/adopt、same-value 返回原 draft、
  reset keep 语义未改。
- 未改 defaults/transitions/pointer/background/settings/Dialog/其它页/CSS/i18n/Rust；
  无新 state/命令/IPC/存储/文案。
- 测试：所有 draftSource 扫描/切片补入真实新 helper；直接扫描 draft 的 snapshot 断言改指
  新 helper；品牌/纯度/无循环扫描加入新 helper；`concept-preferences-draft-split.test`
  按所有权更新，draft 行数 band 收紧为 550–700、helper <1000；drawing-pointer 亦收紧至
  <700；新增 151 行 `concept-preferences-draft-settings.test.ts`（helper 4 个具名
  export function、无值/类型/星号导出、所有权、单向 import、无循环、draft 精确重导出
  集合、无 UI/hook/shell/invoke/state/存储、显式 .ts、行数预算）；未删/放宽行为断言。
- **边界**：纯结构拆分，行为预期零变更；未做真实 DOM/WebView/视觉/跨平台验收。

## 3. 最终验证

```text
(cd apps/desktop-ui && npm test)
  PASS: tsc（多 tsconfig）+ Node tests 4820 passed / 0 failed

(cd apps/desktop-ui && npm run build)
  PASS: vite build（dist/assets/index-BmxNSZtV.css 707,580 B；index-CDShvtVY.js 4,408,895 B）

python3 scripts/check-i18n.py       PASS: 10551 keys（2 catalogs，键/占位符一致）
python3 scripts/check-file-size.py  PASS: 6600 code files, limit 1000 lines
python3 scripts/check-file-naming.py PASS
cargo build -p app-linux --bin yacr --features tauri/custom-protocol --locked  EXIT 0
```

合并无失败/无测试修复（两 lane 合并后首次全量 `npm test` 即 4820/0）。新增/更新测试：
`concept-scenes-panel-chrome.test.ts`、`concept-preferences-draft-settings.test.ts` 及
上述既有测试的读取路径/所有权/行数 band 更新。

**NOT VERIFIED / 未实现边界**：无参考截图逐像素 diff；无真实 OS 鼠标/键盘/拖拽、
DPI/缩放或其它平台运行时验收；无真实 WebView 重启验收；两 lane 均为行为不变结构拆分
（未新增用户功能/命令/IPC/i18n/CSS）；未做真实 DOM/视觉验收；无可见布局变化未另拍截图；
本轮无 Rust 改动，未运行全量 Rust/clippy/wasm 门禁。
