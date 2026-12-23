# 概念域 SketchUp 风格 UI 第四十六轮（2026-12-23）

本轮 1 个 worktree lane：Preferences > Graphics 真实 MSAA 多重采样选择。主控合并、修复
一处测试扫描（页面注释中的 `cad_settings` 命中禁止主机调用检查）、运行前端测试/构建/
门禁，并在真实 Linux 宿主截图审阅。

**证据边界**：运行了 `npm test`（tsc 多 tsconfig + Node 契约）、`npm run build`、i18n /
file-size / file-naming 门禁、`cargo build -p app-linux --bin yacr --features
tauri/custom-protocol --locked`，以及真实 Linux Wayland + Quadro P620 的 1920×1011 合成
整窗截图人工审阅（截图不入库）。没有参考截图逐像素 diff、真实 OS 鼠标/键盘/拖拽、DPI
缩放或其它平台运行时验收；Windows/macOS/Android/Web **NOT VERIFIED**；无真实 WebView
重启/GPU 像素验收；本轮无 Rust/i18n/CSS 改动，未运行 Rust 定向测试。

## 1. Preferences Graphics MSAA（prefs-msaa）

- `ConceptPreferencesGraphicsPage.tsx` 124→156 行：把原禁用的“多重采样抗锯齿”行改为
  真实 select（id `concept-preferences-graphics-msaa`，label htmlFor/aria-label/value/
  disabled/onChange、缺失时 disabled 占位项），选项 `MSAA_MODE_CHOICES.map` →
  `options.msaaMode.${choice}`；label 保留 `concept.preferences.graphics.multisample`，
  title/hint 中性复用 `options.help.msaaMode`；其余 disabled 参考控件（快速反馈/最大
  纹理尺寸/图形引擎单选/GPU 选择/按钮/滑块）原样保留；页面无 invoke/writeSetting/存储。
- `preferences-draft.ts` 669→697 行：新增 `MSAA_MODE_SETTING='msaaMode'`、
  `MSAA_MODE_CHOICES`、`isMsaaMode` 再导出；`conceptPreferencesSettingsFrom` 严格读
  `snapshot?.msaaMode`，非法/缺失→null；draftFrom/withSettings 纳入 msaaMode；新增
  `withConceptPreferencesMsaaMode`（仅合法 token）；`conceptPreferencesWrites` 仅当
  baseline/draft 均非 null 且不同写 `{field:'msaaMode', key:'msaaMode', value}`；
  `resetConceptWorkspace` 保留 keep.msaaMode。`preferences-draft-defaults.ts`
  277→303 行放类型/常量/guard/choices（import `options/msaa-fields.ts` 的 `MSAA_MODES`，
  未改其语义）。
- `preferences-settings.ts`：writeVisible 新增 `case MSAA_MODE_SETTING` 精确字符串回读
  比对；`ConceptPreferencesDialog.tsx` 668 行：EMPTY_SETTINGS.msaaMode=null、
  onMsaaMode 最小传参、controls 调 withConceptPreferencesMsaaMode。沿用 OK 仅变化写入/
  settle 重试 stale failed/失败保留/取消丢弃/Reset 保留；不新增 host/Rust/IPC/命令/
  存储 key；无新 i18n（复用 options.msaaMode.*/field/help）。
- 测试扩展 `concept-preferences-graphics.test.ts`（新增 280 行：真实读/严格枚举/缺失
  禁用/仅变更写/组合写顺序/read-back/settle 重试-stale-failed/Reset 保留/read-back
  adoption/页面与 dialog 源码接线/其余控件仍禁用/i18n 双语/失败保留与取消）；更新
  settings/dialog/draft-split/split/workspace-navigation/workspace-prefs 测试（对象
  字面量与接线，无删/放宽）。**主控修复**：首跑失败 1 项——页面源码禁止 `cad_settings`/
  `cad_set_setting` 扫描命中文件头正确说明注释；已剥离块/行注释后扫描（保留合法注释，
  不放宽代码检查），复跑 4730/0。
- 契约核实：读取 `snapshot.msaaMode`、写 `cad_set_setting` key `msaaMode`（camelCase，
  非 `msaa_mode`/schema leaf），与 `options/msaa-fields.ts` id/wire/key 及 Rust
  `settings_msaa.rs` 一致；枚举严格 `off|2x|4x`，缺失/非法→null 且 select 禁用不猜
  默认 `4x`；host 解析后 sample count 进入下一帧 ViewSnapshot/next frame input；hint
  复用 Options help，不承诺重启/即时 GPU 生效；真实 GPU 降级/像素未验证。**边界**：
  未做真实 DOM/GPU 像素/Windows/macOS 等验证。

## 2. 最终验证

```text
(cd apps/desktop-ui && npm test)
  首跑合并后 FAIL 1（页面注释 cad_settings 扫描）→ 修正后 PASS:
  tsc（多 tsconfig）+ Node tests 4730 passed / 0 failed

(cd apps/desktop-ui && npm run build)
  PASS: vite build（dist/assets/index-DbKSNHGN.css 707,238 B；index-BBIl8MUT.js 4,373,963 B）

python3 scripts/check-i18n.py       PASS: 10539 keys（2 catalogs，键/占位符一致）
python3 scripts/check-file-size.py  PASS: 6576 code files, limit 1000 lines
python3 scripts/check-file-naming.py PASS
cargo build -p app-linux --bin yacr --features tauri/custom-protocol --locked  EXIT 0
```

合并后新增/更新测试：`concept-preferences-graphics.test.ts`、`concept-preferences-
settings.test.ts`、`concept-preferences-dialog.test.ts`、`concept-preferences-draft-split
.test.ts`、`concept-preferences-split.test.ts`、`concept-preferences-workspace-navigation
.test.ts`、`concept-workspace-prefs.test.ts`；主控另提交测试修正 `test: strip graphics
page comments in host-call scan`。

## 3. 真实 Linux 宿主截图审阅

用内嵌当前 dist 的 `app-linux` debug `yacr`（Wayland native-below、Quadro P620 / Vulkan /
Mailbox），合成 DOM 脚本打开 Preferences 的“图形”页；`YACR_PROBE_CAPTURE_FULL` 产出
1920×1011 合成整窗截图并人工查看（不提交）：

- **Preferences > 图形**：图形后端“自动”+ hint“更改将在下次启动时生效。”；新增真实
  “多重采样抗锯齿”下拉当前值“4x”及 Options help 说明；快速反馈/使用最大纹理尺寸/
  图形引擎单选/GPU 选择等仍禁用；确定/取消正常，布局未溢出。
- MSAA 切换/真实 GPU sample count/降级/像素未做真实 DOM/GPU 验收，仍 NOT VERIFIED；
  前几轮界面回归正常，无 AI 插件失败模态。

**NOT VERIFIED / 未实现边界**：无参考截图逐像素 diff；无真实 OS 鼠标/键盘/拖拽、
DPI/缩放或其它平台运行时验收；无真实 WebView 重启/GPU 像素验收；MSAA 读
`snapshot.msaaMode`、写唯一 `cad_set_setting` key `msaaMode`，严格 off/2x/4x，缺失/
非法禁用不猜；hint 不承诺重启/即时 GPU 生效；其余 Graphics 控件保持禁用占位；未做
真实 DOM 点击验收；本轮无 Rust 改动，未运行全量 Rust/clippy/wasm 门禁。
