# 概念域 SketchUp 风格 UI 第九十三轮（2026-12-24）

本轮 1 个 worktree lane：Components 面板异步动作在切换文档后忽略旧文档晚到结果，补上
round 209 文档切换重置的边界。主控合并、运行前端测试/构建/门禁与 cargo build；无可见
布局变化，未另拍截图/探针。

**证据边界**：运行了 `npm test`（tsc 多 tsconfig + Node 契约）、`npm run build`、i18n /
file-size / file-naming 门禁、`cargo build -p app-linux --bin yacr --features
tauri/custom-protocol --locked`。没有参考截图逐像素 diff、真实 OS 鼠标/键盘/拖拽、DPI
缩放或其它平台运行时验收；Windows/macOS/Android/Web **NOT VERIFIED**；无真实 WebView
重启；本轮无 Rust/i18n/CSS 改动，未运行 Rust 定向测试；无真实 DOM/文档切换运行时验收。

## 1. Components 旧文档异步结果守卫（components-stale-guard）

- `ComponentsPanel.tsx` 397→406 行：
  * react import 补 `useRef`：`import React, { useEffect, useMemo, useRef, useState }
    from 'react';`；
  * `documentLabel` 后新增 `const documentRef = useRef<string | null>(documentLabel);`
    并每渲染同步 `documentRef.current = documentLabel;`（位于 reset effect 与
    `if (documentLabel === null)` early return 之前，hook 无条件）；
  * `insertComponent`/`explodeSelected`：发起 `shell.submitCommand` 前捕获
    `documentAtStart`，`.catch` 首行 `if (documentRef.current !== documentAtStart)
    return;` 再写原错误；
  * `replaceSelected`：async 开头捕获 `documentAtStart`；`await invoke('cad_command',
    ...)` 后立即 stale return（在 refusal throw 前）；catch 首行再次 stale return 后才
    `setReplaceError`；
  * 同一文档内成功/失败/错误提示行为、shell/命令/gates/搜索/插入/替换/爆炸/aria/DOM/
    i18n/CSS/存储/宿主/Rust 均未改；未取消 host 请求。
- 测试：`concept-components-panel.test.ts` 543→698 行：既有 `switching documents...`
  精确 import 断言同步含 `useRef`（未删/放宽）；新增 `late component action failures
  from an earlier document are ignored`（去注释：import 集/useRef=1/useEffect=1/
  useState=5；documentRef 声明+渲染同步唯一且在 reset effect/early return/async handlers
  前，reset effect 不读写 documentRef；3 处 capture、4 处 guard（insert/explode 各1，
  replace await 后+catch 各1）；insert/explode rejection 回调以 guard 开头且 error setter
  在 guard 后；replace capture 在 async 首行且在同步 clear 前，await 后 guard 在 refusal
  throw 前，catch 以 guard 开头且 error setter 在 guard 后；同文档三处 error setter 各
  保留一次；replace_invalid 同步路径保留；`invoke('cad_command'`=1、`shell.submitCommand(`=2、
  无 queueCadCommand/fetch/localStorage/sessionStorage/AbortController/AbortSignal）；
  `concept-components-arrows.test.ts` useRef 计数 0→1 并 pin documentRef 声明；检索无
  ComponentsPanel 行数 band 断言；行数 406 <1000。
- **边界**：守卫以 `documentLabel` 为身份，两个同 label 文档不区分（同 round 212 Outliner
  模式）；不取消 host 请求；旧 promise 仍完成但不写三 error；未真实 React/WebView 文档
  切换验收。

## 2. 最终验证

```text
(cd apps/desktop-ui && npm test)
  PASS: tsc（多 tsconfig）+ Node tests 5132 passed / 0 failed

(cd apps/desktop-ui && npm run build)
  PASS: vite build（dist/assets/index-Cux6oL7i.css 710,201 B；index-C7-J4m2O.js 4,456,403 B）

python3 scripts/check-i18n.py       PASS: 10564 keys（2 catalogs，键/占位符一致）
python3 scripts/check-file-size.py  PASS: 6710 code files, limit 1000 lines
python3 scripts/check-file-naming.py PASS
cargo build -p app-linux --bin yacr --features tauri/custom-protocol --locked  EXIT 0
```

合并后首次全量 `npm test` 即 5132/0。新增/更新测试：`concept-components-panel.test.ts`
新增 stale failure 契约/既有 import 计数；`concept-components-arrows.test.ts` useRef 0→1。

**NOT VERIFIED / 未实现边界**：无参考截图逐像素 diff；无真实 OS 鼠标/键盘/拖拽、DPI/
缩放或其它平台运行时验收；无真实 WebView 重启；守卫以 documentLabel 为身份，同 label
文档不区分；无 host 请求取消；未真实 React/WebView 文档切换验收；本轮无 Rust/i18n/CSS
改动，未运行全量 Rust/clippy/wasm 门禁。
