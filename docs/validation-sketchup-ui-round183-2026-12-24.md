# 概念域 SketchUp 风格 UI 第六十三轮（2026-12-24）

本轮 2 个并发 worktree lane，均为行为不变的结构拆分：Drawing 偏好页分组拆分、Model Info
Units 页拆分。主控合并并解决 chrome-polish 清单冲突，运行前端测试/构建/门禁与 cargo
build；无可见布局变化，未另拍截图/探针。

**证据边界**：运行了 `npm test`（tsc 多 tsconfig + Node 契约）、`npm run build`、i18n /
file-size / file-naming 门禁、`cargo build -p app-linux --bin yacr --features
tauri/custom-protocol --locked`。没有参考截图逐像素 diff、真实 OS 鼠标/键盘/拖拽、DPI
缩放或其它平台运行时验收；Windows/macOS/Android/Web **NOT VERIFIED**；无真实 WebView
重启；本轮无 Rust/i18n/CSS/用户行为改动，未运行 Rust 定向测试；无真实 DOM/视觉验收。

## 1. Drawing 偏好页拆分（drawing-page-split）

- `ConceptPreferencesDrawingPage.tsx` 588→169 行：保留具名导出
  `ConceptPreferencesDrawingPage` 与完全相同的 props（t/draft/busy/settingsReady + 17 个
  回调）、本地 unavailable/DisabledCheck、三个原禁用官方组（click style/lasso direction/
  miscellaneous）的 id/labelKey/checked/indent/name/type/readOnly/disabled/title；按原
  顺序挂载四个子组件；0 state/hooks/命令/IPC/存储/CSS/写操作，只转发 props。
- 新增（均具名导出、display-only、仅 props/回调 + 类型）：
  `DrawingPreferencesGrid.tsx`（125 行：Cursor & Grid 的 grid/crosshair/pickbox + hint）、
  `DrawingPreferencesHelpers.tsx`（142 行：5 个 Display helpers）、
  `DrawingPreferencesSelection.tsx`（156 行：aperture/grip/gripObjLimit/snapSpacing）、
  `DrawingPreferencesPointer.tsx`（178 行：leftDragPans/orbit/pinch pan+zoom deadzone/
  pinchSwitchChannel）。四文件保留与原页逐字节相同的 section/row/input/label 标记（仅
  缩进减 2 格；脚本比对去缩进后完全一致）；range 常量从 preferences-draft-defaults.ts
  直接导入，unavailable 复用 StaticPages 同实现导出；import 集固定 react/i18n type/
  draft type/defaults/StaticPages，显式 .ts/.tsx、type-only、无兄弟互 import、无循环。
- 测试：更新 drawing/selection/pointer/dialog 测试读真实新组件或切片（保留/补强断言），
  chrome-polish 清单加 4 新组件+page；新增 478 行
  `concept-preferences-drawing-split.test.ts`（具名导出/page import+单次 render/完整
  props 签名与转发/禁用官方行/挂载与控件 DOM 顺序/availability-title-value-disabled-
  onChange-label class/range 常量/精确 import/显式扩展名/type-only/无循环/display-only/
  dialog 唯一 state owner/行数带 page 120–300 实际 169、新文件<1000/无 CJK 品牌开发词/
  44 个 t() 键均在双语目录且非空）。**边界**：纯展示层拆分；未真实 DOM/视觉验收。

## 2. Model Info Units 页拆分（modelinfo-dialog-split）

- `ConceptModelInfoDialog.tsx` 583→428 行：保留 Units 的 draft/busy/error 三个 useState、
  `modelInfoUnits*` 计划、`shell.submitCommand` 提交漏斗、emptyKey/applyTitle 派生；
  只把页面 JSX 换成渲染 `ConceptModelInfoUnitsPage` 并传 props；窗口 store/键盘/
  deep-link/focus/Esc/关闭、renderPage、Statistics/Purge/Audit、Credits/Rendering 读取
  全部留主体；`ConceptModelInfoDialog` 具名导出不变。
- 新增 `ConceptModelInfoUnitsPage.tsx`（229 行，具名导出
  `ConceptModelInfoUnitsPage` + 类型 `ConceptModelInfoUnitsOption`）：Units 页展示组件，
  仅接 props/回调 + 只读 options/state，无 hooks/shell/命令/IPC/存储；保留原 DOM/class/
  aria/disabled/title/onClick/onChange/顺序、Unavailable/Area/Volume/禁用开关、错误与
  Apply 区。读源码确认 Components/File/Animation/Geo 已在独立模块，只有 UnitsPage 仍
  内联；未改 StaticPages/Controls/Sidebar/model-info*.ts/CSS/i18n/Rust。
- 测试：更新 model-info-split/units/pages/audit/test/credits/file 源码扫描与行数带
  （dialog 400–520）、chrome-polish 清单；新增
  `concept-model-info-units-split.test.ts`（导出/旧文件 import+render/props/import 集/
  无循环/display-only/state 所有权/DOM 顺序/空态/行数/无品牌 CJK）。**主控合并冲突**：
  chrome-polish MODIFIED_FILES 与 drawing 页 lane 同点追加，保留两组文件并集；全量
  4915/0。**边界**：纯展示层拆分；未真实 DOM/视觉验收。

## 3. 最终验证

```text
(cd apps/desktop-ui && npm test)
  PASS: tsc（多 tsconfig）+ Node tests 4915 passed / 0 failed

(cd apps/desktop-ui && npm run build)
  PASS: vite build（dist/assets/index-BmxNSZtV.css 707,580 B；index-BtNIRiO6.js 4,421,300 B）

python3 scripts/check-i18n.py       PASS: 10551 keys（2 catalogs，键/占位符一致）
python3 scripts/check-file-size.py  PASS: 6642 code files, limit 1000 lines
python3 scripts/check-file-naming.py PASS
cargo build -p app-linux --bin yacr --features tauri/custom-protocol --locked  EXIT 0
```

合并冲突按两组文件并集解决；首次全量 `npm test` 4915/0。新增/更新测试：
`concept-preferences-drawing-split.test.ts`、
`concept-model-info-units-split.test.ts` 及上述既有测试的读取路径/行数 band 更新。

**NOT VERIFIED / 未实现边界**：无参考截图逐像素 diff；无真实 OS 鼠标/键盘/拖拽、
DPI/缩放或其它平台运行时验收；无真实 WebView 重启验收；两 lane 均为行为不变结构拆分
（未新增用户功能/命令/IPC/i18n/CSS）；未做真实 DOM/视觉验收；无可见布局变化未另拍截图/
探针；本轮无 Rust 改动，未运行全量 Rust/clippy/wasm 门禁。
