# 概念域 SketchUp 风格 UI 第四十八轮（2026-12-23）

本轮 1 个 worktree lane：Preferences > Drawing 新增 5 个真实显示辅助开关，并把
`conceptPreferencesWrites` 拆到 `preferences-draft-transitions.ts`（保持 API/顺序兼容）。
主控合并、运行前端测试/构建/门禁，并在真实 Linux 宿主截图审阅。

**证据边界**：运行了 `npm test`（tsc 多 tsconfig + Node 契约）、`npm run build`、i18n /
file-size / file-naming 门禁、`cargo build -p app-linux --bin yacr --features
tauri/custom-protocol --locked`，以及真实 Linux Wayland + Quadro P620 的 1920×1011 合成
整窗截图人工审阅（截图不入库）。没有参考截图逐像素 diff、真实 OS 鼠标/键盘/拖拽、DPI
缩放或其它平台运行时验收；Windows/macOS/Android/Web **NOT VERIFIED**；无真实 WebView
重启；本轮无 Rust/CSS 改动，未运行 Rust 定向测试。

## 1. Drawing 真实显示辅助开关（drawing-helpers）

- `ConceptPreferencesDrawingPage.tsx`：在“光标与网格”组之后、原禁用官方控件之前新增
  真实“显示辅助 / Display helpers”组，5 个严格 boolean 复选框：
  `axes`（UCS 图标/显示坐标轴，id `concept-preferences-axes`）、`selectionHighlight`
  （高亮选中对象，`-selection-highlight`）、`snapHints`（捕捉标记，`-snap-hints`）、
  `snapEnabled`（对象捕捉，`-snap-enabled`）、`hoverPreview`（悬停预览，`-hover-preview`）；
  label/help 复用 Options `options.field.*`/`options.help.*`；缺失/非法 snapshot → 禁用
  + 中性 title，不猜 false；busy 禁用；group title 新增 i18n
  `concept.preferences.drawing.display_helpers`（中英 +1，共 10540）。
- `preferences-draft-defaults.ts` 303→408 行：新增 `AXES_SETTING`/
  `SELECTION_HIGHLIGHT_SETTING`/`SNAP_HINTS_SETTING`/`SNAP_ENABLED_SETTING`/
  `HOVER_PREVIEW_SETTING`；Settings/Draft/StagedSettings/ConceptPreferenceWrite union 加
  5 字段。`preferences-draft.ts` 697→631 行：严格 snapshot 读取、seed/adopt/withX 5 个
  staging helper、Reset keep；`conceptPreferencesWrites` 移至
  `preferences-draft-transitions.ts`（237 行；仅 import defaults + options/cad key
  helpers；无 hook/shell/invoke/state/storage），draft import 并 re-export 保持全部具名
  导出/API；写顺序既有字段顺序 + 新 5 keys（theme 之后）。
- `preferences-settings.ts` writeVisible 新增 5 个严格 boolean case；
  `ConceptPreferencesDialog.tsx` EMPTY_SETTINGS 加 5 null、controls 接口/传参/onX 接线，
  沿用唯一 writeSetting/cad_set_setting/仅变化写入/回读确认 settle 重试-failed-stale/
  失败保留草稿/取消丢弃/Reset Workspace 保留 root；读取/写入 key 均 camelCase
  `axes`/`selectionHighlight`/`snapHints`/`snapEnabled`/`hoverPreview`；无新 host/Rust/
  IPC/命令/存储 key；原有 grid/crosshairSize/pickboxSize 与全部禁用官方控件保留；其它
  Preferences 页不回归。
- 测试扩展 `concept-preferences-drawing.test.ts`（约 455 行：严格读 5 bool/缺失禁用/
  dirty only-changed/写 keys bool/无变化不写/回读确认/settle waiting-ok-stale-failed/
  失败保留/Reset 保留/页面与 dialog aria 及接线/无直接 invoke 或新 IPC/无假状态/原
  grid-crosshair-pickbox/禁用控件保留/i18n/CSS）；`concept-preferences-draft-split.test`
  （新导出/transitions 所有权与单向 import/纯度/行数 band：draft 631、defaults 408、
  transitions 237）；settings/dialog/workspace-prefs/files/graphics/theme/
  workspace-navigation/split 的对象字面量与 draftSource 扫描加入 transitions（未删/
  放宽断言）。**边界**：Node 无 DOM 源码/纯逻辑断言；未做真实 DOM 点击/WebView/GPU 验收。

## 2. 最终验证

```text
(cd apps/desktop-ui && npm test)
  PASS: tsc（多 tsconfig）+ Node tests 4747 passed / 0 failed

(cd apps/desktop-ui && npm run build)
  PASS: vite build（dist/assets/index-DbKSNHGN.css 707,238 B；index-DcQ1Kge7.js 4,381,387 B）

python3 scripts/check-i18n.py       PASS: 10540 keys（2 catalogs，键/占位符一致）
python3 scripts/check-file-size.py  PASS: 6578 code files, limit 1000 lines
python3 scripts/check-file-naming.py PASS
cargo build -p app-linux --bin yacr --features tauri/custom-protocol --locked  EXIT 0
```

合并无失败/无测试修复（lane 合并后首次全量 `npm test` 即 4747/0）。新增/更新测试：
`concept-preferences-drawing.test.ts`、`concept-preferences-draft-split.test.ts`、
`concept-preferences-settings.test.ts`、`concept-preferences-dialog.test.ts`、
`concept-workspace-prefs.test.ts`、`concept-preferences-files.test.ts`、
`concept-preferences-graphics.test.ts`、`concept-preferences-theme.test.ts`、
`concept-preferences-workspace-navigation.test.ts`、`concept-preferences-split.test.ts`。

## 3. 真实 Linux 宿主截图审阅

用内嵌当前 dist 的 `app-linux` debug `yacr`（Wayland native-below、Quadro P620 / Vulkan /
Mailbox），合成 DOM 脚本打开 Preferences 的“绘图”页；`YACR_PROBE_CAPTURE_FULL` 产出
1920×1011 合成整窗截图并人工查看（不提交）：

- **Preferences > 绘图**：光标与网格（显示网格勾选、十字光标 100%、拾取框 10px、范围
  hint）；新增“显示辅助”组显示 5 个真实复选：UCS 图标、高亮选中对象、捕捉标记、对象
  捕捉、悬停预览（均勾选）；下方原禁用官方控件（点击样式/继续绘制直线/套索方向等）
  保持禁用；确定/取消正常，布局未溢出。
- 新开关实际点击/写入/宿主状态未做真实 DOM 验收，仍 NOT VERIFIED；前几轮界面回归
  正常，无 AI 插件失败模态。

**NOT VERIFIED / 未实现边界**：无参考截图逐像素 diff；无真实 OS 鼠标/键盘/拖拽、
DPI/缩放或其它平台运行时验收；无真实 WebView 重启验收；5 个显示辅助开关读/写同名
camelCase root setting、严格 boolean、缺失禁用不猜、仅变化写入/回读确认；`concept
PreferencesWrites` 拆分保持 API/顺序兼容；未做真实 DOM 点击验收；本轮无 Rust 改动，
未运行全量 Rust/clippy/wasm 门禁。
