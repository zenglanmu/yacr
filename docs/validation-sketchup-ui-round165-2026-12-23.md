# 概念域 SketchUp 风格 UI 第四十五轮（2026-12-23）

本轮 1 个 worktree lane：拆分 `outliner.ts` 纯逻辑（行为/API 不变，释放 1000 行上限压力）。
主控合并、运行前端测试/构建/门禁；本轮无可见布局变化，未另拍整窗截图。

**证据边界**：运行了 `npm test`（tsc 多 tsconfig + Node 契约）、`npm run build`、i18n /
file-size / file-naming 门禁、`cargo build -p app-linux --bin yacr --features
tauri/custom-protocol --locked`。没有参考截图逐像素 diff、真实 OS 鼠标/键盘/拖拽、DPI
缩放或其它平台运行时验收；Windows/macOS/Android/Web **NOT VERIFIED**；无真实 WebView
重启；本轮无 Rust/i18n/CSS 改动，未运行 Rust 定向测试；未做真实 DOM/视觉验收。

## 1. outliner.ts 纯逻辑拆分（outliner-ts-split）

- `outliner.ts` 813→525 行：保留 `OUTLINER_COMMAND`、`parseOutlinerAnswer`、
  `visibleOutlinerRows`/折叠展开、filter/panel、reorderPlan、菜单模型/构建、
  `outlinerRowIcon`、`readOutliner`；显式 import 并使用命令 helpers，同时用 export /
  export type 再导出全部搬出的具名导出；脚本比对原 43 个具名导出 vs 新 outliner.ts
  （本地声明 + re-export）43/43，无缺失/无多余；搬出代码逐块与原文件字节一致，命令
  字符串/错误理由/顺序/clamp/函数签名未改。
- 新增 `outliner-rows.ts`（43 行）：`OutlinerRow`、`OutlinerAnswer`、`outlinerRowKey`。
- 新增 `outliner-commands.ts`（219 行）：`groupRenameCommand`、`outlinerRowRenamable`、
  `selectedOutlinerIds`、`groupCreateCommand`、`groupEditCommand`、`ungroupCommands`、
  `OUTLINER_ZOOM_COMMAND`、`outlinerZoomSelectionCommand`、`OUTLINER_ERASE_COMMAND`、
  `outlinerEraseSelectionCommand`、`outlinerRowDeletable`；仅 import
  `./outliner-rows.ts`。
- 新增 `outliner-navigation.ts`（91 行）：`OutlinerRowNameKeyModifiers`/Guards/
  `OUTLINER_ROW_NAME_NAVIGATION_KEYS`/NavigationKey/`isOutlinerRowNameNavigationKey`/
  Navigation/`outlinerRowNameNavigation`。
- 新增 256 行 `concept-outliner-split.test.ts`：导出集合/所有权、runtime 同值 re-export、
  单向 import/无循环、无 UI-hook-shell-invoke-state/存储纯度、main 450–700 行、新文件
  <1000 行。现有 outliner.test/concept-outliner-panel/concept-outliner-arrows 均只
  import outliner.ts 或扫描 body/row/menu 源码，经再导出保持，未删减/放宽任何断言。
- 未改 `outliner-body.tsx`/`outliner-row.tsx`/`outliner-row-menu.tsx`/CSS/i18n/Rust/
  其它面板；无 UI/hook/shell/invoke/state/存储/循环 import。**边界**：纯逻辑/导出拆分，
  行为零变更；未做真实 DOM/视觉验收。

## 2. 最终验证

```text
(cd apps/desktop-ui && npm test)
  PASS: tsc（多 tsconfig）+ Node tests 4722 passed / 0 failed

(cd apps/desktop-ui && npm run build)
  PASS: vite build（dist/assets/index-DbKSNHGN.css 707,238 B；index-C_8K829l.js 4,372,840 B）

python3 scripts/check-i18n.py       PASS: 10539 keys（2 catalogs，键/占位符一致）
python3 scripts/check-file-size.py  PASS: 6576 code files, limit 1000 lines
python3 scripts/check-file-naming.py PASS
cargo build -p app-linux --bin yacr --features tauri/custom-protocol --locked  EXIT 0
```

合并无失败/无测试修复（lane 合并后首次全量 `npm test` 即 4722/0）。新增测试：
`concept-outliner-split.test.ts`。

**NOT VERIFIED / 未实现边界**：无参考截图逐像素 diff；无真实 OS 鼠标/键盘/拖拽、
DPI/缩放或其它平台运行时验收；无真实 WebView 重启验收；本轮仅纯逻辑拆分（未新增用户
功能/命令/IPC/i18n/CSS）；未做真实 DOM/视觉验收；本轮无可见布局变化未另拍截图；本轮
无 Rust 改动，未运行全量 Rust/clippy/wasm 门禁。
