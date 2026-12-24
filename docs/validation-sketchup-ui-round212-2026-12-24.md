# 概念域 SketchUp 风格 UI 第九十二轮（2026-12-24）

本轮 1 个 worktree lane：Outliner 异步动作在切换文档后忽略旧文档晚到结果，补上 round 210
明确标注的边界。主控合并、运行前端测试/构建/门禁与 cargo build；无可见布局变化，未另拍
截图/探针。

**证据边界**：运行了 `npm test`（tsc 多 tsconfig + Node 契约）、`npm run build`、i18n /
file-size / file-naming 门禁、`cargo build -p app-linux --bin yacr --features
tauri/custom-protocol --locked`。没有参考截图逐像素 diff、真实 OS 鼠标/键盘/拖拽、DPI
缩放或其它平台运行时验收；Windows/macOS/Android/Web **NOT VERIFIED**；无真实 WebView
重启；本轮无 Rust/i18n/CSS 改动，未运行 Rust 定向测试；无真实 DOM/文档切换运行时验收。

## 1. Outliner 旧文档异步结果守卫（outliner-stale-guard）

- `outliner-body.tsx` 661→678 行：在 `renameInputRef` 后新增
  `const documentRef = useRef<string | null>(documentLabel);`，每次渲染同步
  `documentRef.current = documentLabel;`（位于 reset effect / early return 之前）。
- 7 处异步动作全部加文档守卫：5 处 `selectBimEntities`（`select`/`reorder`/
  `groupSelected`/`hide`/`show`）与 2 处 `shell.submitCommand`（`zoomToSelection`/
  `eraseSelection`）：
  * 每处发请求前 `const documentAtStart = documentRef.current;`；
  * `.then`/`.catch` 回调首行 `if (documentRef.current !== documentAtStart) return;`；
  * 旧文档晚到结果不再 `setSelectionError`/`setZoomError`/`setEraseError`，不再
    `setNonce`；`reorder` 不再执行 `shell.runCommand(plan.command)`；
    `groupSelected`/`hide`/`show` 的 `shell.runCommand` 也不跑；
  * 同文档内成功/失败/重排/nonce 行为不变；未用 AbortController/Signal，未改 read effect
    自身 `live` cleanup 守卫；未改其他行为。
- 测试：`concept-outliner-document-reset.test.ts`（useRef 1→2，并新增 `late async
  completions from an earlier document are ignored`：去注释扫描 ref 声明/渲染同步在 reset
  与动作前、7 次 capture、7 次 guard、handler 切片 capture<call<guard<每个 effect/
  runCommand/nonce 顺序、7 个 `.then(result =>`/`.catch((reason: unknown) =>` 回调以
  guard 开头、无 AbortController/Signal、read live 保留）；`concept-outliner-chrome/
  panel/arrows/keymenu` 测试 useRef 计数 1→2 与 body needles 更新；未删/放宽语义断言；
  行数 band 500–680 不变（panel split('\n')=679、chrome physical=678）。
- **边界**：守卫身份取自 `documentLabel`（与 round 210 reset 同一身份源）；若两个不同
  文档断言同 label 则视为同文档；无 host 取消请求；未真实 React/WebView 文档切换验收。

## 2. 最终验证

```text
(cd apps/desktop-ui && npm test)
  PASS: tsc（多 tsconfig）+ Node tests 5131 passed / 0 failed

(cd apps/desktop-ui && npm run build)
  PASS: vite build（dist/assets/index-Cux6oL7i.css 710,201 B；index-BjYJsOmi.js 4,456,227 B）

python3 scripts/check-i18n.py       PASS: 10564 keys（2 catalogs，键/占位符一致）
python3 scripts/check-file-size.py  PASS: 6710 code files, limit 1000 lines
python3 scripts/check-file-naming.py PASS
cargo build -p app-linux --bin yacr --features tauri/custom-protocol --locked  EXIT 0
```

合并后首次全量 `npm test` 即 5131/0。新增/更新测试：`concept-outliner-document-reset.test.ts`
新迟到结果契约 + outliner chrome/panel/arrows/keymenu useRef 计数 1→2。

**NOT VERIFIED / 未实现边界**：无参考截图逐像素 diff；无真实 OS 鼠标/键盘/拖拽、DPI/
缩放或其它平台运行时验收；无真实 WebView 重启；守卫以 documentLabel 为身份，两个同 label
文档不区分；无 host 请求取消；未真实 React/WebView 文档切换验收；本轮无 Rust/i18n/CSS
改动，未运行全量 Rust/clippy/wasm 门禁。
