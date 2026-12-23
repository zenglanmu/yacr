# 概念域 SketchUp 风格 UI 第五十二轮（2026-12-23）

本轮 1 个 worktree lane：Preferences > Workspace 新增真实模型/图纸背景色设置（hex）。
主控合并、修复三处测试契约（Workspace props 正则、settings 测试拆分、pointer 测试
draft 行数 band）、运行前端测试/构建/门禁，并在真实 Linux 宿主截图审阅。

**证据边界**：运行了 `npm test`（tsc 多 tsconfig + Node 契约）、`npm run build`、i18n /
file-size / file-naming 门禁、`cargo build -p app-linux --bin yacr --features
tauri/custom-protocol --locked`，以及真实 Linux Wayland + Quadro P620 的合成整窗截图人工
审阅（截图不入库）。没有参考截图逐像素 diff、真实 OS 鼠标/键盘/拖拽、DPI 缩放或其它平台
运行时验收；Windows/macOS/Android/Web **NOT VERIFIED**；无真实 WebView 重启；本轮无
Rust 改动，未运行 Rust 定向测试。

## 1. Workspace 背景色（background-colors）

- 新 `preferences-draft-background.ts`：模型/图纸背景色 pure helper（严格 snapshot 读取
  HEX、canonical trim+lowercase、draft staging、仅变化写入、回读比较）。
- `ConceptWorkspacePage.tsx`：在“界面外观”组主题下方新增两组原生 `<input type="color">`
  + hex 文本框：模型空间背景色（`backgroundModel`）、图纸背景色（`backgroundPaper`）；
  aria-label/htmlFor；缺失/非法 snapshot 或 busy 禁用+中性 unavailable title；无效文本
  显示中性错误 role=alert 且不写；不直接改本地主题/DOM 假成功。
- `preferences-draft-defaults.ts`：`BACKGROUND_MODEL_SETTING`/`BACKGROUND_PAPER_SETTING`、
  settings/draft/staged 字段、write 变体、plan error；`preferences-draft.ts` 808 行
  （band 800→820）接入 background helper 导出；`preferences-draft-transitions.ts` 背景
  写入放在既有 keys 之后：在 pinchSwitchChannel 后、主题之后写 backgroundModel/
  backgroundPaper；`preferences-settings.ts` writeVisible 新增两个严格字符串比较（按
  Options normalize：trim+lowercase）。`ConceptPreferencesDialog.tsx` 770 行：
  EMPTY_SETTINGS/controls 传参/两个 invalid 错误码映射；沿用唯一 writeSetting/仅变化/
  settle 重试失败陈旧/失败保留/取消丢弃/Reset 保留；busy 禁用。
- i18n +2 `concept.preferences.error.invalid_background_model`/
  `invalid_background_paper`（复用 options.field/help.backgroundModel/Paper，共 10551）；
  CSS 新增 color/hex/error 样式（scope）；无新 host/Rust/IPC/命令/存储 key；Options 表
  语义未改。
- 主题交互：背景 keys 排在最后；主题单独改不写背景（host 重置后的背景由 settled
  snapshot 采纳为 baseline/draft，有测试）；主题+背景同时改按 theme→backgroundModel→
  backgroundPaper 顺序写，背景胜出；未改 theme 语义/applyConfirmedTheme。
- 新增 485 行 `concept-preferences-background.test.ts`（HEX 严格读取/规范化/缺失非法
  禁用/dirty only-changed/写 lowercase/回读/settle waiting-ok-stale-failed/取消/Reset
  保留/主题顺序与 host 重置背景采用/页面与 dialog 源码断言/i18n-CSS 无品牌开发词）；
  更新 draft-split（新 helper 导入导出/band 800→820）、settings/dialog/workspace-prefs
  的完整 draft/settings 字面量。**主控修复**：1) Workspace props 正则加入
  onBackgroundModelText/onBackgroundPaperText；2) `concept-preferences-settings.test.ts`
  1016 行超限，将末尾“new Preferences setting copy…”测试拆到
  `concept-preferences-copy.test.ts`（原文件 966 行，未删断言）；3) pointer 测试 draft
  <800 band 随新字段更新为 <820。**边界**：HEX 严格 `#RRGGBB`、snapshot 非法/缺失
  禁用不猜；写入 lowercase；主题+背景同写背景胜出；未做真实 DOM/宿主状态验收。

## 2. 最终验证

```text
(cd apps/desktop-ui && npm test)
  首跑合并后 FAIL 2（workspace props 正则/文件超行）→ 修正；二跑 FAIL 1（pointer draft
  band）→ 修正；三跑 PASS: tsc（多 tsconfig）+ Node tests 4781 passed / 0 failed

(cd apps/desktop-ui && npm run build)
  PASS: vite build（dist/assets/index-BmxNSZtV.css 707,580 B；index-Ckso4JFn.js 4,403,792 B）

python3 scripts/check-i18n.py       PASS: 10551 keys（2 catalogs，键/占位符一致）
python3 scripts/check-file-size.py  PASS: 6583 code files, limit 1000 lines
python3 scripts/check-file-naming.py PASS
cargo build -p app-linux --bin yacr --features tauri/custom-protocol --locked  EXIT 0
```

合并后新增/更新测试：`concept-preferences-background.test.ts`、
`concept-preferences-draft-split.test.ts`、`concept-preferences-settings.test.ts`、
`concept-preferences-copy.test.ts`、`concept-preferences-dialog.test.ts`、
`concept-workspace-prefs.test.ts`、`concept-preferences-drawing-pointer.test.ts`；主控另
提交 `test: update workspace props, split settings copy test, align draft band`。

## 3. 真实 Linux 宿主截图审阅

用内嵌当前 dist 的 `app-linux` debug `yacr`（Wayland native-below、Quadro P620 / Vulkan /
Mailbox），合成 DOM 脚本打开 Preferences Workspace 页；`YACR_PROBE_CAPTURE_FULL` 产出
合成整窗截图（1853×1011）并人工查看（不提交）：

- **Preferences > 工作区**：“界面外观”组显示颜色主题“浅色”+ hint；新增“模型背景”
  （color swatch + `#ffffff` + 说明“模型空间视图的背景色。”）与“图纸背景”（swatch +
  `#ffffff` + 说明“图纸空间视图的背景色。”）；下方工作区/导航/工具栏布局正常，未溢出。
- 新颜色输入/取色器/hex 校验/写入/主题重置交互未做真实 DOM 验收，仍 NOT VERIFIED；前
  几轮界面回归正常，无 AI 插件失败模态。

**NOT VERIFIED / 未实现边界**：无参考截图逐像素 diff；无真实 OS 鼠标/键盘/拖拽、
DPI/缩放或其它平台运行时验收；无真实 WebView 重启/颜色选择器验收；背景色读/写
`backgroundModel`/`backgroundPaper` hex、严格 `#RRGGBB`、缺失/非法禁用不猜、规范
lowercase、仅变化写入/回读确认；主题与背景同时变更时按 theme→backgroundModel→
backgroundPaper 顺序写（背景胜出，host 主题会重置背景）；未做真实 DOM 点击验收；本轮
无 Rust 改动，未运行全量 Rust/clippy/wasm 门禁。
