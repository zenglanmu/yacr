# 概念域 SketchUp 风格 UI 第三十三轮（2026-12-23）

本轮 1 个 worktree lane：Preferences > Graphics 加入真实图形后端（`wgpu_backend`）选择。
主控合并、运行前端测试/构建/门禁，并在真实 Linux 宿主截图审阅。

**证据边界**：运行了 `npm test`（tsc 多 tsconfig + Node 契约）、`npm run build`、i18n /
file-size / file-naming 门禁、`cargo build -p app-linux --bin yacr --features
tauri/custom-protocol --locked`，以及真实 Linux Wayland + Quadro P620 的 1920×1011 合成
整窗截图人工审阅（截图不入库）。没有参考截图逐像素 diff、真实 OS 鼠标/键盘/拖拽、DPI
缩放或其它平台运行时验收；Windows/macOS/Android/Web **NOT VERIFIED**；无真实 WebView
重启/后端切换验收；本轮无 Rust 改动，未运行 Rust 定向测试。

## 1. Preferences > Graphics 真实图形后端（prefs-graphics）

- 新 `ConceptPreferencesGraphicsPage.tsx`（124 行）：在“图形设置”组加入真实 `<select
  id="concept-preferences-graphics-backend">`，选项复用 Options 表 `WGPU_BACKENDS`
  （`auto`/`vulkan`/`dx12`），文案复用 `options.wgpuBackend.{auto,vulkan,dx12}`，label/
  aria 使用新 key `concept.preferences.graphics.backend`，hint 为
  `concept.preferences.graphics.backend_hint`（“更改将在下次启动时生效。”）；缺失/未知
  值显示禁用占位 option“此设置不可用”，不显示 auto；其余 disabled 参考行保留。
- `ConceptPreferencesDialog.tsx` 648→661 行：仅最小扩展，导入/挂载新 Graphics 页，
  EMPTY_SETTINGS/PreferencesPageControls/controls 增加 `wgpuBackend`/`onWgpuBackend`；
  仍唯一走 `readSettings(invoke)`、`writeSetting(invoke, write.key, write.value)`、
  `settleConceptPreferencesSettings`；confirm/Cancel/X/遮罩/Esc 语义未改。
- `ConceptPreferencesStaticPages.tsx` 216→153 行：移除 GraphicsPage，仅保留
  Accessibility/Applications/Template + DisabledCheck/unavailable；import 仍只有
  react + Translator。
- `preferences-draft.ts` 713→773 行：新增 `WGPU_BACKEND_SETTING='wgpu_backend'`、
  `isWgpuBackend`、`WGPU_BACKEND_CHOICES`（从 Options WGPU_BACKENDS 派生）；
  settings/draft/staged 新增 `wgpuBackend`；snapshot 读 `snapshot?.['wgpu_backend']`
  严格枚举（非法→null）；`withConceptPreferencesWgpuBackend` 非法/缺失/相同保持原引用；
  writes 仅 baseline/draft 严格不等时追加 `{field/key:'wgpu_backend', value}`；Reset
  Workspace 保留该字段。`preferences-settings.ts` 110→115：writeVisible 新增
  `wgpu_backend` 严格 string 精确比较。
- 真实契约核实：`CadSettings` `wgpu_backend` 有 serde rename（`session/settings.rs:160`）；
  Options 表 wire/key 均 `wgpu_backend`，choices `['auto','vulkan','dx12']`；因此读取
  snapshot key 与写入 key 均为 `wgpu_backend`，不读 camelCase；生效时机为下次 presenter
  构造/重启，不承诺即时切换。未新增命令/IPC/字段，未改 host/Rust/Options 表/其它静态页。
- i18n +2（backend/backend_hint）中英（共 10519）；CSS 复用现有 preferences 样式（无新
  样式）；新增 345 行 `concept-preferences-graphics.test.ts`；更新 settings/dialog/
  workspace prefs/split 测试（Graphics 移出静态页、live page import/挂载、旧全量对象补
  `wgpuBackend`、Reset 保留、split 精确 import 集；其余禁用项断言保留）。**边界**：仅
  Node helper/源码断言；未做真实 DOM 点击/截图验收、未验证真实 WebView 重启后的后端切换
  效果，未运行 lane 内 tsc/npm；主控全量通过。

## 2. 最终验证

```text
(cd apps/desktop-ui && npm test)
  PASS: tsc（多 tsconfig）+ Node tests 4632 passed / 0 failed

(cd apps/desktop-ui && npm run build)
  PASS: vite build（dist/assets/index-CmJSavGV.css 707,002 B；index-B6wIqkex.js 4,348,288 B）

python3 scripts/check-i18n.py       PASS: 10519 keys（2 catalogs，键/占位符一致）
python3 scripts/check-file-size.py  PASS: 6552 code files, limit 1000 lines
python3 scripts/check-file-naming.py PASS
cargo build -p app-linux --bin yacr --features tauri/custom-protocol --locked  EXIT 0
```

合并无失败/无测试修复（lane 合并后首次全量 `npm test` 即 4632/0）。新增/更新测试：
`concept-preferences-graphics.test.ts`、`concept-preferences-settings.test.ts`、
`concept-preferences-dialog.test.ts`、`concept-workspace-prefs.test.ts`、
`concept-preferences-split.test.ts`。

## 3. 真实 Linux 宿主截图审阅

用内嵌当前 dist 的 `app-linux` debug `yacr`（Wayland native-below、Quadro P620 / Vulkan /
Mailbox），合成 DOM 脚本打开 Preferences 的“图形”页；`YACR_PROBE_CAPTURE_FULL` 产出
1920×1011 合成整窗截图并人工查看（不提交）：

- **Preferences > 图形**：“图形设置”组显示真实“图形后端”下拉当前值“自动”及 hint“更改
  将在下次启动时生效。”；其余官方参考控件（多重采样抗锯齿/使用快速反馈/使用最大纹理
  尺寸/图形引擎详细信息/显示日志文件/新图形引擎/经典图形引擎/GPU 选择）保持禁用；
  确定/取消按钮正常，布局未溢出。
- 图形后端切换/重启后实际 GPU 后端效果未做真实 DOM/重启验收，仍 NOT VERIFIED；前几轮
  界面回归正常，无 AI 插件失败模态。

**NOT VERIFIED / 未实现边界**：无参考截图逐像素 diff；无真实 OS 鼠标/键盘/拖拽、
DPI/缩放或其它平台运行时验收；无真实 WebView 重启/GPU 后端切换效果验收；图形后端设置
读取 `wgpu_backend`、写入经唯一 cad_set_setting，仅下次启动生效；其余 Graphics 控件
保持禁用占位；未做真实 DOM 点击验收；本轮无 Rust 改动，未运行全量 Rust/clippy/wasm
门禁。
