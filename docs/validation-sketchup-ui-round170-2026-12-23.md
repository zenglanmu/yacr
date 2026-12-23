# 概念域 SketchUp 风格 UI 第五十轮（2026-12-23）

本轮 1 个 worktree lane：Preferences > Drawing 新增真实“指针与导航”设置（左键拖动平移、
环绕灵敏度、双指死区、双指切换通道）。主控合并、运行前端测试/构建/门禁，并在真实 Linux
宿主截图审阅（滚动到新组）。

**证据边界**：运行了 `npm test`（tsc 多 tsconfig + Node 契约）、`npm run build`、i18n /
file-size / file-naming 门禁、`cargo build -p app-linux --bin yacr --features
tauri/custom-protocol --locked`，以及真实 Linux Wayland + Quadro P620 的 1920×1011 合成
整窗截图人工审阅（截图不入库）。没有参考截图逐像素 diff、真实 OS 鼠标/键盘/拖拽、DPI
缩放或其它平台运行时验收；Windows/macOS/Android/Web **NOT VERIFIED**；无真实 WebView
重启；本轮无 Rust/CSS 改动，未运行 Rust 定向测试。

## 1. Drawing 指针与导航设置（drawing-pointer）

- `ConceptPreferencesDrawingPage.tsx` 435→588 行：在“选择、夹点与捕捉”后、禁用官方
  控件前新增“指针与导航 / Pointer & Navigation”组：
  * `leftDragPans`、`pinchSwitchChannel` 两个复选；
  * `orbitSensitivityPercent` 数值 real 25..200、step="any"、单位 %；
  * `pinchPanDeadzonePx`、`pinchZoomDeadzonePx` 整数 2..48、step=1、单位 px；
  标签/help/单位全部复用 Options 键；缺失/非法 snapshot 或 busy 时禁用 + `unavailable(t)`
  中性 title；页面无 invoke/状态/存储/新 IPC。
- `preferences-draft-defaults.ts` 504→598 行：5 个 camelCase key 常量、范围常量、
  Settings/Draft/Staged/Write union 字段、3 个本地错误码；`parseOrbitSensitivity` 复用
  Options `parseRealText`（接受小数/合法科学计数，25..200）；parsePinchPan/ZoomDeadzone
  严格整数；`settingsOrbitSensitivity` 仅接受有限 number 25..200，布尔与 deadzone 严格
  校验。`preferences-draft-pointer.ts`（新 162 行）：5 字段 snapshot→settings 映射、draft
  seed、Reset keep、相等比较、5 个 withX staging helper（不可用/相同值返回原 draft）；
  仅 import defaults 与 SettingsSnapshot 类型，无 shell/host/storage/react。
- `preferences-draft.ts` 728→785 行（<800 band）：接入 pointer helper、新增 API 具名
  重导出；settingsFrom/draftFrom/withSettings/resetConceptWorkspace 覆盖 5 字段。
  `preferences-draft-transitions.ts` 289→352 行：新 5 keys 放在既有 keys 之后（顺序
  leftDragPans → orbitSensitivityPercent → pinchPanDeadzonePx → pinchZoomDeadzonePx →
  pinchSwitchChannel）；仅变化写、值类型 bool/number；非法文本返回 {writes:[],error}
  不发送写。`preferences-settings.ts` 174→193 行：writeVisible 新增 5 cases，bool 严格
  `typeof === 'boolean' && ===`；orbit/deadzone 用 strict 读取后精确 `===`（不归一化）。
- `ConceptPreferencesDialog.tsx` 728→756 行（最小）：EMPTY_SETTINGS 5 null、props/
  controls 5 个 onX、3 个 invalid 错误码→i18n 映射；沿用唯一 writeSetting/仅变化/
  settle 重试失败陈旧/失败保留草稿/Cancel-X-遮罩-Esc 丢弃/busy/Reset 保留。i18n +4
  （组标题 pointer_navigation + 3 invalid）中英，共 10549；未改 Options 表/标签键/CSS/
  Rust。
- 新增 762 行 `concept-preferences-drawing-pointer.test.ts`（strict 读 5 字段/类型/范围/
  缺失禁用、解析边界、only-changed/顺序/值类型、无变化不写、readback 精确===、settle
  waiting-ok-stale-failed、失败保留/Cancel 丢弃、Reset 保留、页面 aria/控件与组位置、
  源码无直接 invoke/新 IPC/假状态、原 Drawing 全部控件与其它页不回归、i18n/CSS 无品牌
  开发词、行数上限/band）；更新 draft-split（新导出/pointer helper 所有权/单向 import/
  band）、settings（保持 992 行、对象字面量追加）、dialog（548）、drawing（917）、
  workspace-prefs 的对象字面量与 i18n/控件清单；dialog 品牌扫描加入 pointer 模块。
  **边界**：回读严格精确===（若 host 归一化会按 stale 不伪成功）；snapshot 缺字段/类型
  不符/越界一律 null 禁用不猜 0/100；orbit 文本走 parseRealText（拒绝 0/负/非法格式/
  超界，接受小数/合法科学计数），deadzone 仅整数；Node 纯逻辑/源码断言，无真实 DOM/宿主
  状态验收。

## 2. 最终验证

```text
(cd apps/desktop-ui && npm test)
  PASS: tsc（多 tsconfig）+ Node tests 4768 passed / 0 failed

(cd apps/desktop-ui && npm run build)
  PASS: vite build（dist/assets/index-DbKSNHGN.css 707,238 B；index-C-NKF884.js 4,397,776 B）

python3 scripts/check-i18n.py       PASS: 10549 keys（2 catalogs，键/占位符一致）
python3 scripts/check-file-size.py  PASS: 6581 code files, limit 1000 lines
python3 scripts/check-file-naming.py PASS
cargo build -p app-linux --bin yacr --features tauri/custom-protocol --locked  EXIT 0
```

合并无失败/无测试修复（lane 合并后首次全量 `npm test` 即 4768/0）。新增/更新测试：
`concept-preferences-drawing-pointer.test.ts`、`concept-preferences-drawing.test.ts`、
`concept-preferences-draft-split.test.ts`、`concept-preferences-settings.test.ts`、
`concept-preferences-dialog.test.ts`、`concept-workspace-prefs.test.ts`。

## 3. 真实 Linux 宿主截图审阅

用内嵌当前 dist 的 `app-linux` debug `yacr`（Wayland native-below、Quadro P620 / Vulkan /
Mailbox），合成 DOM 脚本打开 Preferences 绘图页并滚动内容到底部；`YACR_PROBE_CAPTURE
_FULL` 产出 1920×1011 合成整窗截图并人工查看（不提交）：

- **Preferences > 绘图（滚动底部）**：“指针与导航”组底部显示“双指平移死区 8 px”“双指
  缩放死区 8 px”“允许双指手势中途切换”（未勾选）；其下原禁用官方控件（点击样式/继续
  绘制直线/套索方向/其他）保留；确定/取消正常，布局未溢出。左键拖动平移/环绕灵敏度位于
  同组上方（滚动区域未在首屏露出完整）。
- 新字段实际点击/输入/写入/滚动完整视图未做真实 DOM 验收，仍 NOT VERIFIED；前几轮界面
  回归正常，无 AI 插件失败模态。

**NOT VERIFIED / 未实现边界**：无参考截图逐像素 diff；无真实 OS 鼠标/键盘/拖拽、
DPI/缩放或其它平台运行时验收；无真实 WebView 重启验收；5 个指针/导航设置读/写同名
camelCase root setting、严格类型/范围、缺失禁用不猜、仅变化/回读精确===；orbit 文本
parseRealText、deadzone 严格整数；未做真实 DOM 点击/滚动验收；本轮无 Rust 改动，未运行
全量 Rust/clippy/wasm 门禁。
