# 概念域 SketchUp 风格 UI 第八十轮（2026-12-24）

本轮 1 个 worktree lane：Preferences > Graphics 新增真实 GPU 存储开关/GPU 内存预算设置。
主控合并、修复 GPU 测试两处基于错误依赖假设（隐藏的 budget 不写入）的期望、运行前端
测试/构建/门禁与 cargo build，并在真实 Linux 宿主用合成 DOM 事件/截图验证存储开关与
预算行显隐。

**证据边界**：运行了 `npm test`（tsc 多 tsconfig + Node 契约）、`npm run build`、i18n /
file-size / file-naming 门禁、`cargo build -p app-linux --bin yacr --features
tauri/custom-protocol --locked`，以及真实 Linux Wayland + P620 的 1920×1011 合成整窗截图
人工审阅（截图不入库）。没有参考截图逐像素 diff、真实 OS 鼠标/键盘/拖拽、DPI 缩放或其它
平台运行时验收；Windows/macOS/Android/Web **NOT VERIFIED**；无真实 WebView 重启；本轮
无 Rust/i18n/CSS 改动（复用 Options 文案/范围），未运行 Rust 定向测试；无真实 DOM 视觉
验收。

## 1. Graphics GPU 存储/预算设置（gpu-fields）

- 新增 `preferences-draft-gpu.ts`（159 行）：`gpuSettingsFrom` 严格读 snapshot
  `gpuStorageDisabled` boolean / `gpuBudgetPercent` 整数 10..80（缺失/非法→null）；
  `gpuBudgetRowVisible` 复用 Options `fieldVisible` 依赖规则（storage disabled=true 时预算
  行隐藏）；`gpuPreferenceWrites` 先 storage 再 budget；隐藏的 budget 不验证、不写入；
  无变化不写；提供 draft seed/keep/same/staging helpers。
- `preferences-draft-defaults.ts`：新增 `GPU_STORAGE_DISABLED_SETTING='gpuStorageDisabled'`、
  `GPU_BUDGET_PERCENT_SETTING='gpuBudgetPercent'`；范围 `GPU_BUDGET_PERCENT_MIN/MAX` 从
  Options `GPU_FIELDS` 派生；`parseGpuBudgetPercent` 复用 `parseIntegerText`；Settings/
  Draft/Write/Staged/Plan 类型纳入 GPU 字段与 `invalid_gpu_budget_percent` 错误。
- `ConceptPreferencesGraphicsPage.tsx`：MSAA 后、禁用官方控件前新增真实 GPU 组（组标题
  复用既有 `options.tab.display`）：
  * checkbox `concept-preferences-gpu-storage-disabled`（禁用 GPU 存储）：checked=
    `draft.gpuStorageDisabled===true`，busy 禁用，help 复用 Options（不承诺即时生效）；
  * 数值输入 `concept-preferences-gpu-budget-percent`：10..80、step 1、单位 %、aria-label、
    busy 禁用；`gpuStorageDisabled===true` 时隐藏 budget 行及提示（与 Options 一致，写
    计划也不验证/写入）；缺失/非法 snapshot 显示 `concept.preferences.unavailable` 并禁用；
  * 原有 wgpu/msaa 与全部禁用官方控件保留；不新增 i18n/CSS。
- `useConceptPreferencesDialog`：EMPTY_SETTINGS、两个 controls、错误映射
  `invalid_gpu_budget_percent → options.error.settings.invalid_value`（复用既有 key）；
  `ConceptPreferencesPageContent` controls interface+转发；`preferences-settings.ts`
  严格 bool/整数 readback case；`preferences-draft.ts` adopt/Reset 保留/re-export（677
  行）；transitions/settings helper 接线完成；沿用唯一 writeSetting/settle/失败保留/取消
  丢弃/Reset 保留；无新 host/Rust/IPC/存储 key/文案/CSS；Options 表/helper 语义未改。
- 测试：新增 `concept-preferences-gpu.test.ts`（756 行：Options 键/范围/单位、严格
  bool/int snapshot、解析、dirty only-changed、写 key/类型、无变化不写、隐藏依赖、
  readback 严格、settle waiting/ok/stale/failed、失败保留/Cancel、Reset 保留、页面
  aria/控件/顺序、与 wgpu/msaa 共存、i18n 复用、无新 IPC/存储、行数、品牌词）；更新
  dialog/settings/workspace/draft-split/draft-settings/graphics/pages-split/dialog-hook
  测试的字面量与源码扫描（未删/放宽）。**主控测试修复**：首跑 FAIL 2：settle/失败测试
  在 storageDisabled=true 时仍期望 budget 65 被写入（实际 budget 行隐藏、写计划只含
  storage，长度 1）；将测试场景改为 storageDisabled=false + 仅改 budget（writes.length
  1、settled.settings.gpuStorageDisabled=false），并同步断言；复跑 5097/0。**边界**：
  `gpuBudgetPercent` 依赖规则与 Options 一致（storage disabled=true 时隐藏且不写草稿
  budget）；readback 严格要求真实 boolean/整数，旧宿主缺字段/类型不同→null 禁用并
  stale 保留草稿，不猜默认；`gpuStorageDisabled` 生效时机由宿主决定，UI 不承诺即时；
  未真实 DOM/宿主写入验收。

## 2. 真实 Linux 宿主截图/探针

用内嵌当前 dist 的 `app-linux` debug `yacr`（Wayland native-below、Quadro P620）打开
四线夹具并切到 Preferences 图形页，合成 DOM 脚本/截图（不提交）：
- 初始状态：图形后端“自动”、多重采样抗锯齿 4x、“显示”组显示真实勾选的“禁用 GPU 存储”
  与 Options help 说明，**GPU 内存预算行隐藏**（依赖规则生效）；快速反馈/最大纹理/
  图形引擎等原禁用控件保留。
- 合成点击 checkbox 取消勾选后：GPU 内存预算行出现，显示真实输入“80 %”及 help
  “绘图可用的显存内存百分比，10-80。这是供 CAD 使用的预算，不是显卡的总内存。仅在
  启用 GPU 存储时显示该行。”；禁用 GPU 存储 unchecked；布局未溢出。
- 上述为合成 DOM 点击/截图；未点击确定、未写 host/持久化；真实鼠标键盘、实际 GPU
  存储/预算生效、重启保持均未验收，仍 NOT VERIFIED；未做细像素参考 diff。

## 3. 最终验证

```text
(cd apps/desktop-ui && npm test)
  首跑合并后 FAIL 2（GPU 测试在隐藏 budget 时仍期待写入 2 项）→ 修正后 PASS:
  tsc（多 tsconfig）+ Node tests 5097 passed / 0 failed

(cd apps/desktop-ui && npm run build)
  PASS: vite build（dist/assets/index-PiYo4WpQ.css 710,146 B；index-D2Ijknt2.js 4,446,104 B）

python3 scripts/check-i18n.py       PASS: 10562 keys（2 catalogs，键/占位符一致）
python3 scripts/check-file-size.py  PASS: 6702 code files, limit 1000 lines
python3 scripts/check-file-naming.py PASS
cargo build -p app-linux --bin yacr --features tauri/custom-protocol --locked  EXIT 0
```

修正后全量 `npm test` 5097/0。新增/更新测试：`concept-preferences-gpu.test.ts` 及上述
既有测试的字面量/源码扫描更新。

**NOT VERIFIED / 未实现边界**：无参考截图逐像素 diff；无真实 OS 鼠标/键盘/拖拽、
DPI/缩放或其它平台运行时验收；无真实 WebView 重启验收；无新 host/Rust/IPC/i18n/CSS；
gpuStorageDisabled=true 时 budget 行隐藏且不写；readback 严格要求 bool/int，旧宿主缺字段
会禁用并 stale；gpu 生效时机由宿主决定，不承诺即时；未做真实 DOM 确定写入/回读验收；
本轮无 Rust 改动，未运行全量 Rust/clippy/wasm 门禁。
