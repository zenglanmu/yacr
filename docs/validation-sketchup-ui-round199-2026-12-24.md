# 概念域 SketchUp 风格 UI 第七十九轮（2026-12-24）

本轮 1 个 worktree lane：Preferences > Drawing 新增真实 `orbitPoleMode`（环绕极点行为）
选择。主控合并、修复 draft-split 测试的 import 清单、运行前端测试/构建/门禁与 cargo
build，并在真实 Linux 宿主截图审阅 Pointer & Navigation 组。

**证据边界**：运行了 `npm test`（tsc 多 tsconfig + Node 契约）、`npm run build`、i18n /
file-size / file-naming 门禁、`cargo build -p app-linux --bin yacr --features
tauri/custom-protocol --locked`，以及真实 Linux Wayland + P620 的 1920×1011 合成整窗截图
人工审阅（截图不入库）。没有参考截图逐像素 diff、真实 OS 鼠标/键盘/拖拽、DPI 缩放或其它
平台运行时验收；Windows/macOS/Android/Web **NOT VERIFIED**；无真实 WebView 重启；本轮
无 Rust/i18n/CSS/用户行为改动（复用 Options 文案），未运行 Rust 定向测试；无真实 DOM
视觉验收。

## 1. Drawing 环绕极点模式（orbit-pole）

- 仓库已有真实 host setting `orbitPoleMode`（`options/orbit-fields.ts`：
  `ORBIT_POLE_MODES=['clamp','free','roll']`、id/wire/key `orbitPoleMode`、
  `options.orbitPoleMode.*`/`options.field.orbitPoleMode`/`options.help.orbitPoleMode`；
  `CadSettings` snapshot `orbitPoleMode`，写 `cad_set_setting('orbitPoleMode')`）。
- `DrawingPreferencesPointer.tsx` 在 Pointer & Navigation 组、orbit-sensitivity 后/
  pinch deadzone 前新增真实 select（id `concept-preferences-orbit-pole-mode`），选项来自
  `ORBIT_POLE_MODE_CHOICES`（`ORBIT_POLE_MODES.filter(isOrbitPoleMode)`，闭集
  clamp/free/roll）；label/aria 复用 `options.field.orbitPoleMode`，help/title 复用
  `options.help.orbitPoleMode`，选项文案复用 `options.orbitPoleMode.${choice}`；缺失/
  非法 snapshot 显示既有 `concept.preferences.unavailable` 禁用 option，不猜默认 clamp；
  `draft.orbitPoleMode === null || !settingsReady || busy` 时 disabled。
- Draft 词汇（`preferences-draft-defaults.ts`）：`ORBIT_POLE_MODE_SETTING='orbitPoleMode'`、
  `ConceptOrbitPoleMode`、`isOrbitPoleMode`、`ORBIT_POLE_MODE_CHOICES`，加入 Settings/
  Draft/StagedSettings/ConceptPreferenceWrite union。`preferences-draft-pointer.ts`：
  `pointerSettingsFrom` 严格读 `snapshot?.[ORBIT_POLE_MODE_SETTING]`（仅三 token），
  pointerDraftFields/KeepFields/same 纳入该字段，新增 `withConceptPreferencesOrbitPoleMode`
  （未知/不可用/相同值返回原 draft）。`preferences-draft.ts` 仅 re-export 新常量/类型/
  helper，adopt/Reset 走既有 pointer spread/keep。
- `preferences-draft-transitions.ts`：write plan 在 orbitSensitivity 后、pinchPan 前仅当
  baseline/draft 均非 null 且不同写 `{field,key:'orbitPoleMode', value: token}`；
  `preferences-settings.ts` writeVisible 新增精确字符串 case；`useConceptPreferencesDialog`
  EMPTY_SETTINGS/controls onOrbitPoleMode；`ConceptPreferencesPageContent`/DrawingPage/
  DrawingPointer 转发；沿用唯一 writeSetting/settle/失败保留/取消丢弃/Reset Workspace
  保留；busy 禁用；无新 host/IPC/存储 key/i18n key/CSS；Options 表/helper 语义未改。
- 行数：draft 654（<700）、defaults 684、pointer 184、transitions 385、settings 210、
  DrawingPointer 211、DrawingPage 172、PageContent 226、hook 353，均 <1000。
- 测试：新增 482 行 `concept-preferences-orbit-pole.test.ts`（token 闭集来自
  ORBIT_POLE_MODES/snapshot 严格三 token/非法缺失 null/只读根字段/Options 表唯一 row/
  draft 仅变化写入/无变化不写/不可用不写/非法不 staged/adopt 回读/Reset 保留/写
  cad_set_setting 一次 `{key:'orbitPoleMode',value:'free'}`/readback 精确含大小写空白类型
  嵌套负例/settle waiting-ok-partial stale-missing stale-malformed stale-read failed/
  失败保留取消丢弃 confirm 源扫描/页面 select id-aria-value-disabled-title-onChange/
  模板 key/unavailable option/页面与 hook 转发/无新 IPC 命令存储/旧 Drawing 控件回归/
  行数/i18n 仅复用 Options key/去注释后源码无品牌开发词）；更新 settings/dialog/
  workspace-prefs/drawing-split/pages-split/dialog-hook/drawing 测试对象字面量与源码
  断言（未删/放宽）。**主控测试修复**：首跑 FAIL 1：`concept-preferences-draft-split.
  test.ts` 的 defaults import 精确集合需加 `../../options/orbit-fields.ts`（真实新增
  import）；补入并复跑 5079/0。**边界**：纯 UI 用既有 setup；枚举类型固定三值需随 host
  更新；readback 严格字符串相等（旧 host 非字符串/缺字段会 stale 保留 draft）；未真实
  DOM/select 切换/宿主写入验收。

## 2. 真实 Linux 宿主截图

用内嵌当前 dist 的 `app-linux` debug `yacr`（Wayland native-below、Quadro P620）打开
四线夹具、切 concept、首选项→绘图并滚动内容到 Pointer & Navigation 附近，产出
1920×1011 合成整窗截图（不提交）：
- **Preferences > 绘图**：可见“指针与导航”组：左键拖动平移（未勾选）、三维旋转灵敏度
  100%、新增“三维旋转极点行为”下拉当前“1 - 保持视图…”（选项三 token 文案按 Options
  复用）、双指平移死区 8 px、双指缩放死区 8 px、允许双指手势中途切换（未勾选）；下方
  原禁用官方控件保留；确定/取消正常，布局未溢出。
- 新 select 实际切换/OK 写入/回读/重启未做真实 DOM 验收，仍 NOT VERIFIED；合成 DOM 事件/
  截图非真实键盘鼠标；未做细像素参考 diff。

## 3. 最终验证

```text
(cd apps/desktop-ui && npm test)
  首跑合并后 FAIL 1（draft-split defaults import 集合缺 orbit-fields）→ 修正后 PASS:
  tsc（多 tsconfig）+ Node tests 5079 passed / 0 failed

(cd apps/desktop-ui && npm run build)
  PASS: vite build（dist/assets/index-PiYo4WpQ.css 710,146 B；index-D0hRS8Xn.js 4,442,088 B）

python3 scripts/check-i18n.py       PASS: 10562 keys（2 catalogs，键/占位符一致）
python3 scripts/check-file-size.py  PASS: 6700 code files, limit 1000 lines
python3 scripts/check-file-naming.py PASS
cargo build -p app-linux --bin yacr --features tauri/custom-protocol --locked  EXIT 0
```

修正后全量 `npm test` 5079/0。新增/更新测试：`concept-preferences-orbit-pole.test.ts`
及上述既有 Preferences 测试的 import/字面量/转发断言更新。

**NOT VERIFIED / 未实现边界**：无参考截图逐像素 diff；无真实 OS 鼠标/键盘/拖拽、
DPI/缩放或其它平台运行时验收；无真实 WebView 重启验收；UI 复用既有 Options 文案/枚举，
未新增 i18n/CSS/命令/IPC/存储；readback 严格字符串相等，旧 host 缺字段/非字符串会导致
stale 保留 draft；未做真实 DOM select 切换/宿主写入验收；本轮无 Rust 改动，未运行全量
Rust/clippy/wasm 门禁。
