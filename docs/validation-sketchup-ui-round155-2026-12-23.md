# 概念域 SketchUp 风格 UI 第三十五轮（2026-12-23）

本轮 1 个 worktree lane：Outliner 选中行 Delete 键触发既有真实 ERASE。主控合并、运行
前端测试/构建/门禁；本轮无可见布局变化，未另拍整窗截图。

**证据边界**：运行了 `npm test`（tsc 多 tsconfig + Node 契约）、`npm run build`、i18n /
file-size / file-naming 门禁、`cargo build -p app-linux --bin yacr --features
tauri/custom-protocol --locked`。没有参考截图逐像素 diff、真实 OS 鼠标/键盘/拖拽、DPI
缩放或其它平台运行时验收；Windows/macOS/Android/Web **NOT VERIFIED**；无真实 WebView
重启；本轮无 Rust 改动，未运行 Rust 定向测试；本轮未做真实 DOM/键盘探针。

## 1. Outliner 选中行 Delete 键（outliner-delete）

- `outliner.ts` 新增纯 helper `outlinerRowDeletable(row, selectedKeys, renaming,
  menuOpen)`：仅 `row.selectable && selectedKeys.has(key) && !renaming && !menuOpen` 为
  true。
- `outliner-body.tsx`（844 行）：新增 `rowDeleteKeyDown`，复用同一行 onKeyDown/
  `eraseSelection()`（既有 `outlinerEraseSelectionCommand`/`shell.submitCommand`
  bare ERASE），无新 state/IPC/命令/旁路；仅 Delete（Backspace 不改）；目标守卫沿用
  `renameKeyTargetAllowed`（input/textarea/select、嵌套按钮/toggle/eye/move/remove/
  rename 铅笔等不触发）；仅当行名/行聚焦、`selected.has(key)`、`row.selectable`、未
  renaming/menu、`eraseCommand !== null`（hostSelection>0 且 `shell.canCommand('ERASE')`）
  时 `preventDefault + stopPropagation` 并调用现有 `eraseSelection()`；未选中/不可用/
  输入/重命名/菜单/IME(`isComposing`/keyCode229)/Ctrl-Alt-Meta-Shift 修饰键时直接
  return、不拦截，回退原行为；无确认（与现有 Erase 按钮/右键一致）；不改全局/Outliner
  外 Delete 行为；不改 `outliner-row-menu.tsx`/CSS/Rust。
- `aria-keyshortcuts` 按可用性：可重命名行保留 F2；选中且当前可擦除（未 renaming/menu）
  追加 Delete（`F2 Delete` 或 `Delete`），否则 undefined；只挂在可选择行名称按钮上（沿用
  原位置）；新 i18n `concept.outliner.delete_hint`（中英 +1，共 10522）：“选中行后按
  Delete 可擦除所选对象。”，无品牌/开发词。
- 测试扩展 `outliner.test.ts`（helper：选中/未选中/选中的是别的行/不可选择 member/
  renaming/menu/null）与 `concept-outliner-panel.test.ts`（Delete 源码断言：门禁顺序、
  IME/四修饰键、目标守卫、eraseSelection 唯一调用、无重命名/菜单/不可用误触、无
  Backspace、无新命令/IPC/确认/状态、aria+提示；原 F2 aria 断言兼容 F2 Delete，原
  F2/双击/状态数量测试保留）。**边界**：选择语义依赖面板 selected 集合与 host 当前选择
  一致；若 host 选择被视口改变而 selected 未同步，仍需 selected.has(key)，不会删未选中
  行，但 ERASE 仍作用于 host 当前选择（与现有 Erase 按钮/右键同口径）；行菜单/重命名
  打开时 Delete 不触发（aria 临时去掉 Delete）；未做真实浏览器/OS 键盘验收。

## 2. 最终验证

```text
(cd apps/desktop-ui && npm test)
  PASS: tsc（多 tsconfig）+ Node tests 4640 passed / 0 failed

(cd apps/desktop-ui && npm run build)
  PASS: vite build（dist/assets/index-CmJSavGV.css 707,002 B；index-Bq0wpGVf.js 4,349,782 B）

python3 scripts/check-i18n.py       PASS: 10522 keys（2 catalogs，键/占位符一致）
python3 scripts/check-file-size.py  PASS: 6553 code files, limit 1000 lines
python3 scripts/check-file-naming.py PASS
cargo build -p app-linux --bin yacr --features tauri/custom-protocol --locked  EXIT 0
```

合并无失败/无测试修复（lane 合并后首次全量 `npm test` 即 4640/0）。新增/更新测试：
`outliner.test.ts`、`concept-outliner-panel.test.ts`。

**NOT VERIFIED / 未实现边界**：无参考截图逐像素 diff；无真实 OS 鼠标/键盘/拖拽、
DPI/缩放或其它平台运行时验收；无真实 WebView 重启验收；Delete 仅对面板选中的可选择
行、无确认（同现有 Erase）、无 Backspace、菜单/重命名打开时不触发；未做真实 DOM/键盘
验收；本轮无可见布局变化未另拍截图；本轮无 Rust 改动，未运行全量 Rust/clippy/wasm
门禁。
