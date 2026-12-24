# 概念域 SketchUp 风格 UI 第八十九轮（2026-12-24）

本轮 1 个 worktree lane：Components 面板在切换文档时重置本地组件名/搜索/错误草稿，避免
上一文档的草稿带入新文档。主控合并、运行前端测试/构建/门禁与 cargo build；无可见布局
变化，未另拍截图/探针。

**证据边界**：运行了 `npm test`（tsc 多 tsconfig + Node 契约）、`npm run build`、i18n /
file-size / file-naming 门禁、`cargo build -p app-linux --bin yacr --features
tauri/custom-protocol --locked`。没有参考截图逐像素 diff、真实 OS 鼠标/键盘/拖拽、DPI
缩放或其它平台运行时验收；Windows/macOS/Android/Web **NOT VERIFIED**；无真实 WebView
重启；本轮无 Rust/i18n/CSS 改动，未运行 Rust 定向测试；无真实 DOM/文档切换运行时验收。

## 1. Components 草稿随文档切换重置（components-reset）

- `ComponentsPanel.tsx` 386→397 行：`import React, { useEffect, useMemo, useState }`
  （补 `useEffect`）；在 useMemo 之后、`if (documentLabel === null)` early return 之前
  新增：
  ```tsx
  useEffect(() => {
    setName('');
    setQuery('');
    setInsertError('');
    setReplaceError('');
    setExplodeError('');
  }, [documentLabel]);
  ```
  只清五个本地草稿/错误 state；不触碰 shell/blocks/selection/命令/列表/aria/DOM/i18n/
  CSS/宿主/Rust；初始挂载 setter 对 '' 赋值 no-op；effect 无条件、位于 early return 之前
  （hooks 顺序稳定）。
- 测试：`concept-components-panel.test.ts` 新增 `switching documents resets only the
  local component drafts and errors`（react import 精确 `useEffect, useMemo, useState`；
  五 setter 顺序重置 + `[documentLabel]` 依赖的 effect 文本；`useEffect(` 精确计数 1；
  effect 内每个 setter 一次、不含 blocks/selection/shell/invoke/runCommand/submitCommand/
  canCommand/store/localStorage/sessionStorage/useState/setState；五个 `useState('')`
  存在；effect 在 no-document early return 前且不以 documentLabel 条件门控）；未删除/
  放宽任何既有断言；其它测试的 useState 计数仍 5（无 `useEffect` 计数/import 集/行数
  band 断言需改）。无新命令/IPC/存储/i18n/CSS/宿主/Rust。
- **边界**：文档切换后新文档首帧渲染到 effect 执行之间可能短暂保留旧草稿，随后清空
  （React effect 正常时序）；未真实 React/DOM 文档切换验收。

## 2. 最终验证

```text
(cd apps/desktop-ui && npm test)
  PASS: tsc（多 tsconfig）+ Node tests 5129 passed / 0 failed

(cd apps/desktop-ui && npm run build)
  PASS: vite build（dist/assets/index-Cux6oL7i.css 710,201 B；index--VLGMj_i.js 4,455,749 B）

python3 scripts/check-i18n.py       PASS: 10564 keys（2 catalogs，键/占位符一致）
python3 scripts/check-file-size.py  PASS: 6709 code files, limit 1000 lines
python3 scripts/check-file-naming.py PASS
cargo build -p app-linux --bin yacr --features tauri/custom-protocol --locked  EXIT 0
```

合并后首次全量 `npm test` 即 5129/0。新增测试：`concept-components-panel.test.ts` 新契约
测试；无既有测试放宽。

**NOT VERIFIED / 未实现边界**：无参考截图逐像素 diff；无真实 OS 鼠标/键盘/拖拽、DPI/
缩放或其它平台运行时验收；无真实 WebView 重启；文档切换后首帧可能短暂保留旧组件草稿
直到 effect 执行；无真实 React DOM 文档切换验收；本轮无 Rust/i18n/CSS 改动，未运行全量
Rust/clippy/wasm 门禁。
