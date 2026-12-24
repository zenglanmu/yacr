# 概念域 SketchUp 风格 UI 第八十六轮（2026-12-24）

本轮 1 个 worktree lane：文档切换时重置面板本地搜索。Materials 新增文档切换 effect 清空
`query`（不影响 selected/edit/tab/entries）；Scenes 经核实当前基线在 `documentLabel`
effect 中已经清空 query 并关闭 transient，无需源码改动，仅补强契约测试。主控合并、运行
前端测试/构建/门禁与 cargo build；无可见布局变化，未另拍截图/探针。

**证据边界**：运行了 `npm test`（tsc 多 tsconfig + Node 契约）、`npm run build`、i18n /
file-size / file-naming 门禁、`cargo build -p app-linux --bin yacr --features
tauri/custom-protocol --locked`。没有参考截图逐像素 diff、真实 OS 鼠标/键盘/拖拽、DPI
缩放或其它平台运行时验收；Windows/macOS/Android/Web **NOT VERIFIED**；无真实 WebView
重启；本轮无 Rust/i18n/CSS/Rust 改动，未运行 Rust 定向测试；无真实 DOM/文档切换运行时
验收（仅 Node 源码/纯状态契约）。

## 1. 搜索随文档切换重置（search-reset）

- `MaterialsPanel.tsx`：新增 `useEffect(() => { setQuery(''); }, [documentLabel]);`（置于既有
  读取 effect 之后）；只清空本地搜索词；不触碰 `selectedName`、Edit 草稿、tab、
  paletteSource、modeMenu、entries 或读取状态；初始 query 已是 `''`，挂载时 setter
  no-op；MaterialsPanel 432 行（band 更新 ≤430→≤440）。
- Scenes：检查 `ConceptScenesPanel.tsx` 基线 `documentLabel` effect 已经包含 `setQuery('')`、
  `setConfirmDelete(null)`、`resetEditors()`、`setMenu(null)`，即切换文档时清空搜索并关闭
  rename/删除确认/菜单，不依赖 `changeQuery` 闭包；**本轮未改 Scenes 源码**，只补强
  `concept-scenes-search.test.ts` 契约断言（effect 存在且依赖 [documentLabel]、关闭隐藏行
  transient、setQuery('') 仅文档切换处直接调用、不依赖 changeQuery/filteredSceneRows）。
- 测试：`concept-materials-search.test.ts` 新增文档切换重置测试（`[documentLabel]` effect
  存在、面板共 3 个 useEffect、effect 只调用 `setQuery('')` 且无其它状态/命令/存储写入、
  setQuery('') 面板内仅此一处）；更新 materials 拆分类测试 effect 计数 2→3（resources
  合计 3→4）与行数 band ≤430→≤440；`concept-scenes-search.test.ts` 扩展重置断言；不删/
  放宽其它断言。无新命令/IPC/存储/i18n/CSS/宿主/Rust。
- **边界**：文档切换后 query 在新文档首帧渲染到 effect 执行之间有一次旧 query 瞬时状态，
  随后清空（React effect 正常时序）；未真实 React/DOM 文档切换验收。

## 2. 最终验证

```text
(cd apps/desktop-ui && npm test)
  PASS: tsc（多 tsconfig）+ Node tests 5122 passed / 0 failed

(cd apps/desktop-ui && npm run build)
  PASS: vite build（dist/assets/index-Cux6oL7i.css 710,201 B；index-CMKF5pfr.js 4,455,292 B）

python3 scripts/check-i18n.py       PASS: 10564 keys（2 catalogs，键/占位符一致）
python3 scripts/check-file-size.py  PASS: 6706 code files, limit 1000 lines
python3 scripts/check-file-naming.py PASS
cargo build -p app-linux --bin yacr --features tauri/custom-protocol --locked  EXIT 0
```

合并后首次全量 `npm test` 即 5122/0。新增/更新测试：`concept-materials-search.test.ts`、
`concept-scenes-search.test.ts`、materials edit/header/split 的 effect 计数与行数 band。

**NOT VERIFIED / 未实现边界**：无参考截图逐像素 diff；无真实 OS 鼠标/键盘/拖拽、DPI/
缩放或其它平台运行时验收；无真实 WebView 重启；文档切换后首帧可能短暂保留旧 query 直到
effect 执行；无真实 React DOM 文档切换验收；本轮无 Rust/i18n/CSS 改动，未运行全量
Rust/clippy/wasm 门禁。
