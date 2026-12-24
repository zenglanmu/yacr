# 概念域 SketchUp 风格 UI 第八十七轮（2026-12-24）

本轮 1 个 worktree lane：拆分 Preferences > Files 页的“导出默认值/导入默认值”组为展示
组件，行为/DOM 不变。主控合并、运行前端测试/构建/门禁与 cargo build；无可见布局变化，
未另拍截图/探针。

**证据边界**：运行了 `npm test`（tsc 多 tsconfig + Node 契约）、`npm run build`、i18n /
file-size / file-naming 门禁、`cargo build -p app-linux --bin yacr --features
tauri/custom-protocol --locked`。没有参考截图逐像素 diff、真实 OS 鼠标/键盘/拖拽、DPI
缩放或其它平台运行时验收；Windows/macOS/Android/Web **NOT VERIFIED**；无真实 WebView
重启；本轮无 Rust/i18n/CSS/用户行为改动，未运行 Rust 定向测试；无真实 DOM/视觉验收。

## 1. Files 导出/导入组展示组件拆分（files-groups-split）

- `ConceptPreferencesFilesPage.tsx` 509→360 行：仅移除 Export defaults / Import defaults
  两段 JSX 及对应 availability/title 常量/选择项 import，改为挂载
  `<FilesExportDefaultsGroup .../>`、`<FilesImportDefaultsGroup .../>`；其余 support
  paths/fonts/locations/ref-path 组、state/handlers/props 原样保留。
- 新增 `FilesExportDefaultsGroup.tsx`（163 行）：props = t/draft/busy/settingsReady/
  onPlotFormat/onDxfVersion/onAcisVersion/onPdfIncludeLayers；保留 plotFormat/DXF/ACIS
  select 与 PDF checkbox 的原 id/htmlFor/aria/title/value/disabled/onChange/class/
  options/help 顺序。
- 新增 `FilesImportDefaultsGroup.tsx`（66 行）：props = t/draft/busy/settingsReady/
  onImportMaxMeshEdgesText；保留 number input 的 id/htmlFor/aria/min/max/step/unit/
  value/disabled/title/onChange/help 顺序。
- 两新组件仅 import react、i18n 类型、preferences-draft（类型）、preferences-draft-io-
  defaults（类型/常量）、ConceptPreferencesStaticPages（共享 unavailable）；无 state/
  ref/effect/store/shell/IPC/storage/command/DOM 事件/window/document/fetch/Blob；
  Python 对比原两段 section 去缩进后逐行文本 100% 一致（DOM 不变）；无新 i18n/CSS/
  命令/IPC/存储/Rust；未改 helpers/preferences-draft*/CSS/PageContent/其它 lane。
- 测试：更新 `concept-preferences-export-defaults.test.ts`、`concept-preferences-files-
  io-defaults.test.ts`、`concept-preferences-files.test.ts`、`concept-preferences-dialog.
  test.ts`、`concept-preferences-dialog-hook.test.ts` 读取新组件/真实切片（page 保留
  ref-path/其余组与实际 state；新组件拥有三 select/PDF/import 选项、可用性、顺序与 props；
  BANNED/行数清单加新组件；未删/放宽行为断言）；新增 493 行
  `concept-files-io-groups-split.test.ts`（具名导出/props 契约/旧文件 import+单次 render/
  顺序/精确 import/显式扩展/依赖无环/display-only 禁项/hooks shell IPC storage command
  document window fetch Blob/page 保持 4 useState/0 新 state/DOM aria disabled 文案/
  行数 band page 300–380 实测 360、export 163、import 66/i18n key/BANNED）。

## 2. 最终验证

```text
(cd apps/desktop-ui && npm test)
  PASS: tsc（多 tsconfig）+ Node tests 5128 passed / 0 failed

(cd apps/desktop-ui && npm run build)
  PASS: vite build（dist/assets/index-Cux6oL7i.css 710,201 B；index-BBBR9h4P.js 4,455,692 B）

python3 scripts/check-i18n.py       PASS: 10564 keys（2 catalogs，键/占位符一致）
python3 scripts/check-file-size.py  PASS: 6709 code files, limit 1000 lines
python3 scripts/check-file-naming.py PASS
cargo build -p app-linux --bin yacr --features tauri/custom-protocol --locked  EXIT 0
```

合并后首次全量 `npm test` 即 5128/0。新增/更新测试：`concept-files-io-groups-split.test.ts`
及上述既有 Files/Preferences 测试的组件归属/import/BANNED/行数断言更新。

**NOT VERIFIED / 未实现边界**：无参考截图逐像素 diff；无真实 OS 鼠标/键盘/拖拽、DPI/
缩放或其它平台运行时验收；无真实 WebView 重启；纯展示组件拆分（未新增功能/命令/IPC/
i18n/CSS/行为）；未做真实 DOM/视觉验收；无可见布局变化未另拍截图/探针；本轮无 Rust 改动，
未运行全量 Rust/clippy/wasm 门禁。
