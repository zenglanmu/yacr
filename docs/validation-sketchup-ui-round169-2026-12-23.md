# 概念域 SketchUp 风格 UI 第四十九轮（2026-12-23）

本轮 1 个 worktree lane：Preferences > Drawing 新增真实“选择、夹点与捕捉”数值设置
（apertureSize/gripSize/gripObjLimit/snapSpacing）。主控合并、运行前端测试/构建/门禁，并
在真实 Linux 宿主截图审阅。

**证据边界**：运行了 `npm test`（tsc 多 tsconfig + Node 契约）、`npm run build`、i18n /
file-size / file-naming 门禁、`cargo build -p app-linux --bin yacr --features
tauri/custom-protocol --locked`，以及真实 Linux Wayland + Quadro P620 的合成整窗截图人工
审阅（截图不入库）。没有参考截图逐像素 diff、真实 OS 鼠标/键盘/拖拽、DPI 缩放或其它平台
运行时验收；Windows/macOS/Android/Web **NOT VERIFIED**；无真实 WebView 重启；本轮无
Rust/CSS 改动，未运行 Rust 定向测试。

## 1. Drawing 选择/夹点/捕捉数值设置（drawing-selection）

- `ConceptPreferencesDrawingPage.tsx`：在“显示辅助”后、禁用官方控件前新增真实“选择、
  夹点与捕捉 / Selection, Grips & Snapping”组：apertureSize（1..50 px）、gripSize
  （1..255 px）、gripObjLimit（0..32767 objects）、snapSpacing（>0 且 ≤1,000,000，step
  any），label/help/unit 复用 Options 键；缺失/非法 snapshot 或 busy 禁用+中性 title；
  页面无 invoke/状态/存储。
- `preferences-draft-defaults.ts` 408→504 行：新增 4 个 camelCase key 常量、范围/边界、
  严格 snapshot 读取 helper（整数范围 / snapSpacing 有限正数且 ≤1e6）、
  parseApertureSize/parseGripSize/parseGripObjLimit/parseSnapSpacing（snapSpacing 复用
  Options `parseRealText`，接受小数及合法科学计数，拒绝空/0/负/NaN/Infinity/非法格式/
  超界），Settings/Draft/StagedSettings/Write union 字段与 4 个错误码；optionalNumberText
  精确文本化。`preferences-draft.ts` 629→728 行：4 字段严格读取、seed/adopt/withX
  staging（文本字段）、Reset keep 保留；新导出 API 兼容。`preferences-draft-transitions.ts`
  237→289 行：写入顺序保持既有字段顺序，新 4 keys 放在既有 5 个显示辅助之后；仅变化写，
  非法解析返回本地错误且不写；写值均 number。`preferences-settings.ts` 新 4 个严格数值
  case（`===`，snapSpacing 精确比较；不匹配/缺失/字符串/越界 false）。
- `ConceptPreferencesDialog.tsx`：EMPTY_SETTINGS/controls/onX/页面传参、错误码→i18n
  映射（4 个 invalid_*）；沿用唯一 writeSetting/仅变化/settle 重试-failed-stale/失败保留
  草稿/取消丢弃/Reset 保留；读取/写入 key 同名 camelCase `apertureSize`/`gripSize`/
  `gripObjLimit`/`snapSpacing`；无新 host/Rust/IPC/命令/存储 key；原 grid/crosshair/
  pickbox、5 显示辅助、所有禁用官方控件与其它 Preferences 页不回归。
- i18n +5（group title + 4 error）中英，共 10545；无 CSS/Rust 改动。
- 测试：新增 612 行 `concept-preferences-drawing-selection.test.ts`（严格读 4 字段/非法
  snapshot 不可用/解析边界/dirty only-changed/写 keys 数值类型/无变化不写/回读确认/
  settle waiting-ok-stale-failed/失败保留/Reset 保留/页面 aria/源码无 invoke 或新 IPC/
  无假状态/旧控件不回归）；扩展 `concept-preferences-drawing.test.ts`（906 行）、
  `concept-preferences-settings.test.ts`（992 行）、`concept-preferences-dialog.test.ts`、
  `concept-workspace-prefs.test.ts`、`concept-preferences-draft-split.test.ts`（新导出/
  所有权/行数 band draft<800；测试拆分避免 >1000 行）。**边界**：snapSpacing UI 按
  Options 表额外限制 ≤1e6（host 仅验 >0 finite），host 回读同值采用精确 === 比较；
  Node 纯逻辑/源码断言，无真实 DOM/宿主读写验收。

## 2. 最终验证

```text
(cd apps/desktop-ui && npm test)
  PASS: tsc（多 tsconfig）+ Node tests 4757 passed / 0 failed

(cd apps/desktop-ui && npm run build)
  PASS: vite build（dist/assets/index-DbKSNHGN.css 707,238 B；index-Bsr2hBQl.js 4,388,956 B）

python3 scripts/check-i18n.py       PASS: 10545 keys（2 catalogs，键/占位符一致）
python3 scripts/check-file-size.py  PASS: 6579 code files, limit 1000 lines
python3 scripts/check-file-naming.py PASS
cargo build -p app-linux --bin yacr --features tauri/custom-protocol --locked  EXIT 0
```

合并无失败/无测试修复（lane 合并后首次全量 `npm test` 即 4757/0）。新增/更新测试：
`concept-preferences-drawing-selection.test.ts`、`concept-preferences-drawing.test.ts`、
`concept-preferences-settings.test.ts`、`concept-preferences-dialog.test.ts`、
`concept-workspace-prefs.test.ts`、`concept-preferences-draft-split.test.ts`。

## 3. 真实 Linux 宿主截图审阅

用内嵌当前 dist 的 `app-linux` debug `yacr`（Wayland native-below、Quadro P620 / Vulkan /
Mailbox），合成 DOM 脚本打开 Preferences 的“绘图”页；`YACR_PROBE_CAPTURE_FULL` 产出合成
整窗截图并人工查看（不提交，本轮 1853×1011）：

- **Preferences > 绘图**：顶部光标与网格（显示网格/十字光标 100%/拾取框 10px）；“显示
  辅助”5 项勾选；“选择、夹点与捕捉”组可见 对象捕捉框 12px、夹点大小 5px、夹点显示上限
  100 个对象（第 4 项捕捉间距位于对话框可滚动内容下方，未在首屏截图中露出；模态内容
  区域可滚动）；布局未横向溢出。原禁用官方控件保留。
- 新字段实际点击/写入/滚动完整视图/宿主状态未做真实 DOM 验收，仍 NOT VERIFIED；前几轮
  界面回归正常，无 AI 插件失败模态。

**NOT VERIFIED / 未实现边界**：无参考截图逐像素 diff；无真实 OS 鼠标/键盘/拖拽、
DPI/缩放或其它平台运行时验收；无真实 WebView 重启验收；4 个数值设置读/写同名
camelCase root setting、严格类型/范围、缺失禁用不猜、仅变化/回读确认；snapSpacing UI
≤1e6/host →0 finite 且精确 ===；未做真实 DOM 点击/滚动验收；本轮无 Rust 改动，未运行
全量 Rust/clippy/wasm 门禁。
