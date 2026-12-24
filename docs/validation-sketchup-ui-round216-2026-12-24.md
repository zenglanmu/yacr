# 概念域 SketchUp 风格 UI 第九十六轮（2026-12-24）

本轮 1 个 worktree lane：Help Center `runSelected` 在切换文档后忽略旧文档失败/成功（不写
错误、不关闭新文档 Help，只释放本地 busy），补上跨文档 Help 打开的异步边界。主控合并、
修复 Help center 测试对 close 位置断言受 Escape 监听中更早 close 调用影响，运行前端测试/
构建/门禁与 cargo build；无可见布局变化，未另拍截图/探针。

**证据边界**：运行了 `npm test`（tsc 多 tsconfig + Node 契约）、`npm run build`、i18n /
file-size / file-naming 门禁、`cargo build -p app-linux --bin yacr --features
tauri/custom-protocol --locked`。没有参考截图逐像素 diff、真实 OS 鼠标/键盘/拖拽、DPI
缩放或其它平台运行时验收；Windows/macOS/Android/Web **NOT VERIFIED**；无真实 WebView
重启；本轮无 Rust/i18n/CSS 改动，未运行 Rust 定向测试；无真实 DOM/文档切换运行时验收。

## 1. Help Center 旧文档运行结果守卫（help-stale-guard）

- `useConceptHelpDialog.ts`（247 行）：
  * 顶部新增 `const documentLabel = shell.status?.documentLabel ?? null;`、
    `const documentRef = useRef<string | null>(documentLabel);`、每渲染无条件
    `documentRef.current = documentLabel;`（位于 effects 与 `runSelected` 之前）；
  * `runSelected` 开头捕获 `const documentAtStart = documentRef.current;`；
  * catch 与成功路径都加 stale guard：
    - 旧文档失败：不写 `setError`、不关闭，仅 `setBusy(false); return;`
    - 旧文档成功：不 `closeConceptHelpDialog()`，仅 `setBusy(false); return;`
    - 同文档失败/成功/错误/关闭/Escape/aria/键盘行为不变；
  * busy 策略：Help 的 `busy` 是始终挂载窗口的本地状态，旧命令晚到若不释放会锁住新文档
    Run Tool；旧命令在途期间 busy=true 会阻止新文档启动新命令，故 stale 释放 busy 不会
    误清新命令状态；不取消 host 命令。
  * `useRef` 计数 5→6；`setBusy(false)` 在 runSelected 内 2→4 处（catch 同文档/stale、
    成功 stale/同文档）。
- 测试：`concept-help-keys.test.ts` useRef 5→6；`concept-help-state-hook.test.ts` 补
  documentRef 声明/同步/禁止窗口持有/计数 5→6/setBusy(false) 2→4；`concept-help-center.
  test.ts` 将原松散距离断言替换为精确 `await`→同文档 guard→`setBusy(false)`→
  `closeConceptHelpDialog()`；新增 `concept-help-stale-guard.test.ts`（documentLabel/
  documentRef 声明与渲染同步位置/无 effects 读写/捕获在 runSelected 最前/catch+success
  两处 stale guard/stale 不写 error 不 close/同文档路径保留/busy 释放策略/无
  AbortController fetch storage timeout/命令提交仍1处/hook 行数与 help.ts 未引入身份
  状态）。**主控测试修复**：首跑 FAIL 1：`concept-help-center.test.ts` 的 close-follows-
  await 断言用 `hook.indexOf('closeConceptHelpDialog();')` 命中 Escape 监听中更早的
  close 调用；改用 `indexOf(..., awaitIndex)` 从 await 后查找 close；未放宽其它断言；
  复跑 5139/0。
- **边界**：守卫以 documentLabel 为身份，同 label 文档不区分；不取消 host 命令；stale
  仍释放 busy；未真实 React/WebView 文档切换验收。

## 2. 最终验证

```text
(cd apps/desktop-ui && npm test)
  首跑 FAIL 1（help-center close 位置断言命中 Escape 监听）→ 修正后 PASS:
  tsc（多 tsconfig）+ Node tests 5139 passed / 0 failed

(cd apps/desktop-ui && npm run build)
  PASS: vite build（dist/assets/index-Cux6oL7i.css 710,201 B；index-CAXeGoGN.js 4,456,797 B）

python3 scripts/check-i18n.py       PASS: 10564 keys（2 catalogs，键/占位符一致）
python3 scripts/check-file-size.py  PASS: 6712 code files, limit 1000 lines
python3 scripts/check-file-naming.py PASS
cargo build -p app-linux --bin yacr --features tauri/custom-protocol --locked  EXIT 0
```

修正后全量 `npm test` 5139/0。新增/更新测试：`concept-help-stale-guard.test.ts` 及 help
keys/state-hook/center 断言更新。

**NOT VERIFIED / 未实现边界**：无参考截图逐像素 diff；无真实 OS 鼠标/键盘/拖拽、DPI/
缩放或其它平台运行时验收；无真实 WebView 重启；守卫以 documentLabel 为身份，同 label
文档不区分；不取消 host 命令；未真实 React/WebView 文档切换验收；本轮无 Rust/i18n/CSS
改动，未运行全量 Rust/clippy/wasm 门禁。
