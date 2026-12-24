# 概念域 SketchUp 风格 UI 第九十四轮（2026-12-24）

本轮 1 个 worktree lane：TagsPanel 异步写动作在切换文档后忽略旧文档本地状态/错误写回。
主控合并、运行前端测试/构建/门禁与 cargo build；无可见布局变化，未另拍截图/探针。

**证据边界**：运行了 `npm test`（tsc 多 tsconfig + Node 契约）、`npm run build`、i18n /
file-size / file-naming 门禁、`cargo build -p app-linux --bin yacr --features
tauri/custom-protocol --locked`。没有参考截图逐像素 diff、真实 OS 鼠标/键盘/拖拽、DPI
缩放或其它平台运行时验收；Windows/macOS/Android/Web **NOT VERIFIED**；无真实 WebView
重启；本轮无 Rust/i18n/CSS 改动，未运行 Rust 定向测试；无真实 DOM/文档切换运行时验收。

## 1. Tags 旧文档异步结果守卫（tags-stale-guard）

- `ConceptTagsPanel.tsx` 438 行（band 330–440）：
  * 无条件 `useRef` 新增 `documentRef`，每渲染同步 `documentRef.current = documentLabel;`
    （位于 store/state、四个 effect、early return 与所有 async handler 之前，src 85–87 行）；
  * 5 个 async 写动作 handler 顶部捕获 `const documentAtStart = documentRef.current;`，并在
    `await` 后、任何 form/colorDraft/endRename/cancelRemove/clearCreate/错误写入前 guard
    `if (documentRef.current !== documentAtStart) return;`：
    - `submitLinetype`（await 后 guard；`finally` 仍释放 `applyingLinetype`）
    - `submitCreate`（guard 后 clearCreate）
    - `submitRename`（guard 后 endRename）
    - `confirmRemove`（guard 后 cancelRemove）
    - `submitColor`（guard 后 close/color_apply_failed；`finally` 仍释放 `applyingColor`）
  * store 写动作仍照常执行（不取消 host/store 写）；未改 store/命令/aria/DOM/i18n/CSS/
    宿主/Rust；未引入 AbortController/Signal/fetch/storage；同步本地校验/当前文档行为不变。
  * `submitLinetype` 无独立错误 setter；错误由 store 发布，面板仅显示 `state.error`。
- 测试：4 个既有 Tags 测试（arrow/list-split/split/toolbar-split）精确 `useRef` 计数 6→7、
  3 个 split 测试行数上限 430→440（未删除/放宽其它断言）；新增
  `concept-tags-stale-guard.test.ts`（225 行：documentRef 唯一声明/渲染同步在 reset
  effect/early return/async handler 前；reset 不读写 guard；capture/guard 各 5 处；逐
  handler await→guard→成功/错误/结束写入顺序；同文档路径保留；store 调用计数不变；无
  取消/IPC/存储路径）；Python 静态核对新测试 49 条字符串/正则断言通过。
- **边界**：仅保护面板本地结果的迟到写回；旧文档写完成后仍由 store 自身刷新/报错语义
  处理；guard 的 `return` 位于 try 内，`finally` 仍清 applying 标志，不会永久锁死编辑；
  未真实 React/WebView 文档切换验收。

## 2. 最终验证

```text
(cd apps/desktop-ui && npm test)
  PASS: tsc（多 tsconfig）+ Node tests 5135 passed / 0 failed

(cd apps/desktop-ui && npm run build)
  PASS: vite build（dist/assets/index-Cux6oL7i.css 710,201 B；index--9JbnBsK.js 4,456,662 B）

python3 scripts/check-i18n.py       PASS: 10564 keys（2 catalogs，键/占位符一致）
python3 scripts/check-file-size.py  PASS: 6711 code files, limit 1000 lines
python3 scripts/check-file-naming.py PASS
cargo build -p app-linux --bin yacr --features tauri/custom-protocol --locked  EXIT 0
```

合并后首次全量 `npm test` 即 5135/0。新增/更新测试：`concept-tags-stale-guard.test.ts`、
tags arrow/list-split/split/toolbar-split 的 useRef 计数 6→7/行数 band。

**NOT VERIFIED / 未实现边界**：无参考截图逐像素 diff；无真实 OS 鼠标/键盘/拖拽、DPI/
缩放或其它平台运行时验收；无真实 WebView 重启；仅保护面板本地迟到写回，不取消
host/store 写；未真实 React/WebView 文档切换验收；本轮无 Rust/i18n/CSS 改动，未运行
全量 Rust/clippy/wasm 门禁。
