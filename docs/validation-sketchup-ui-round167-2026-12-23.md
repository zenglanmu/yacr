# 概念域 SketchUp 风格 UI 第四十七轮（2026-12-23）

本轮 1 个 worktree lane：Preferences > Workspace 真实界面主题（`theme`）选择。主控合并、
运行前端测试/构建/门禁，并在真实 Linux 宿主截图审阅。

**证据边界**：运行了 `npm test`（tsc 多 tsconfig + Node 契约）、`npm run build`、i18n /
file-size / file-naming 门禁、`cargo build -p app-linux --bin yacr --features
tauri/custom-protocol --locked`，以及真实 Linux Wayland + Quadro P620 的 1920×1011 合成
整窗截图人工审阅（截图不入库）。没有参考截图逐像素 diff、真实 OS 鼠标/键盘/拖拽、DPI
缩放或其它平台运行时验收；Windows/macOS/Android/Web **NOT VERIFIED**；无真实 WebView
重启/主题剪切切换验收；本轮无 Rust/i18n/CSS 改动，未运行 Rust 定向测试。

## 1. Preferences Workspace 主题选择（workspace-theme）

- `ConceptWorkspacePage.tsx` 新增真实“界面外观 / 颜色主题”select：id
  `concept-preferences-theme`、htmlFor/aria-label、`THEME_SETTING_CHOICES`、
  `draft.theme ?? ''`、disabled `!themeAvailable || busy`、缺失时禁用占位；group 标题
  复用 `concept.styles.theme`，label 复用 `options.field.theme`，hint 复用
  `options.help.theme`；`onTheme` prop，无 host 调用/本地状态/DOM 主题写入。
- `preferences-draft-defaults.ts`：新增 `THEME_SETTING='theme'`、`ConceptTheme`、
  `isTheme`、`THEME_SETTING_CHOICES`（来自 Options `THEME_CHOICES`）；theme 加入
  Settings/Draft/StagedSettings/write union；`themeSettingFrom`、
  `themePreferenceWrite`、`withConceptPreferencesTheme`。`preferences-draft.ts`
  （约 697 行）：严格 snapshot 读（`themeSettingFrom`）、seed/adopt/write-plan/reset
  keep/theme re-export；仅压缩注释/等价 helper，无语义变化。`preferences-settings.ts`：
  `conceptPreferenceWriteVisible` 新增 `THEME_SETTING` 精确字符串比较。
- `ConceptPreferencesDialog.tsx`：EMPTY_SETTINGS theme:null；`onTheme` →
  `withConceptPreferencesTheme`；page prop 接线；settle ok 且仅当
  `planned.writes` 含 theme 时调用共享 `applyConfirmedTheme(settled.settings.theme)`
  （与 OptionsDialog 已确认回读模式一致；宿主 status/useTheme 仍拥有最终 DOM/cache；
  StylesPanel ThemeToggle 仍即时写同一 root `theme`，无冲突本地状态）。
- 读取 snapshot `theme`、写 `cad_set_setting('theme', dark|light)`；严格枚举，缺失/
  非法→null 禁用不猜；只变化字段写、回读确认、settle 重试/failed/stale、失败保留草稿、
  Cancel/X/遮罩/Esc 丢弃、Reset Workspace 保留 root 设置；不新增 host/Rust/IPC/存储
  key/i18n（复用现有 `concept.styles.theme`、`options.field.theme`、
  `options.help.theme`、`options.theme.dark/light`）或 CSS 改动。
- 新增 437 行 `concept-preferences-theme.test.ts`（真实 dark/light 读/枚举/缺失→null/
  无变化不写/fake invoke 写 key theme/readback 可见性/settle waiting-ok-stale-failed/
  失败保留/Reset 保留/页面与 dialog 接线/Options THEME_CHOICES 对齐/StylesPanel
  ThemeToggle+OptionsDialog 不回归/无品牌开发词/CSS）；更新 settings/dialog/
  draft-split/workspace-prefs 测试对象字面量/接线（无删减/放宽）。**边界**：仅 Node
  helper/源码断言；未做真实 DOM/主题切换/重启验收；StylesPanel 即时开关与 Preferences
  OK 写同一 root setting；未运行 lane 内 npm/cargo（主控全量通过）。

## 2. 最终验证

```text
(cd apps/desktop-ui && npm test)
  PASS: tsc（多 tsconfig）+ Node tests 4739 passed / 0 failed

(cd apps/desktop-ui && npm run build)
  PASS: vite build（dist/assets/index-DbKSNHGN.css 707,238 B；index-B5A_9qrq.js 4,375,603 B）

python3 scripts/check-i18n.py       PASS: 10539 keys（2 catalogs，键/占位符一致）
python3 scripts/check-file-size.py  PASS: 6577 code files, limit 1000 lines
python3 scripts/check-file-naming.py PASS
cargo build -p app-linux --bin yacr --features tauri/custom-protocol --locked  EXIT 0
```

合并无失败/无测试修复（lane 合并后首次全量 `npm test` 即 4739/0）。新增/更新测试：
`concept-preferences-theme.test.ts`、`concept-preferences-settings.test.ts`、
`concept-preferences-dialog.test.ts`、`concept-preferences-draft-split.test.ts`、
`concept-workspace-prefs.test.ts`。

## 3. 真实 Linux 宿主截图审阅

用内嵌当前 dist 的 `app-linux` debug `yacr`（Wayland native-below、Quadro P620 / Vulkan /
Mailbox），合成 DOM 脚本打开 Preferences Workspace 页；`YACR_PROBE_CAPTURE_FULL` 产出
1920×1011 合成整窗截图并人工查看（不提交）：

- **Preferences > 工作区**：顶部“界面外观”分组显示“颜色主题”下拉当前“浅色”及 hint
  “整个应用程序的界面主题；深色或浅色。更改主题还会把模型和图纸背景重置为该主题的颜色。
  所选主题由宿主保存，并在读回该设置确认后才会应用。”；其下工作区/导航（3 项勾选）/
  工具栏（2 项勾选）/重置工作区布局正常。
- 主题选择/确认/实际界面切换/重启后保持未做真实 DOM 验收，仍 NOT VERIFIED；前几轮界面
  回归正常，无 AI 插件失败模态。

**NOT VERIFIED / 未实现边界**：无参考截图逐像素 diff；无真实 OS 鼠标/键盘/拖拽、
DPI/缩放或其它平台运行时验收；无真实 WebView 重启/主题切换验收；主题读 `theme`、写
唯一 `cad_set_setting('theme')`、严格 dark/light、仅回读确认后 applyConfirmedTheme；
StylesPanel 即时主题开关与 Preferences OK 共用同一 root setting；未做真实 DOM 点击验收；
本轮无 Rust 改动，未运行全量 Rust/clippy/wasm 门禁。
