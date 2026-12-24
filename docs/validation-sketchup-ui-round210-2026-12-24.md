# 概念域 SketchUp 风格 UI 第九十轮（2026-12-24）

本轮 1 个 worktree lane：Outliner 面板切换文档时重置本地搜索/折叠/选择/重命名/分组/
菜单/拖拽/错误等 transient，避免上一文档的本地 UI 状态带入新文档。主控合并、运行前端
测试/构建/门禁与 cargo build；无可见布局变化，未另拍截图/探针。

**证据边界**：运行了 `npm test`（tsc 多 tsconfig + Node 契约）、`npm run build`、i18n /
file-size / file-naming 门禁、`cargo build -p app-linux --bin yacr --features
tauri/custom-protocol --locked`。没有参考截图逐像素 diff、真实 OS 鼠标/键盘/拖拽、DPI
缩放或其它平台运行时验收；Windows/macOS/Android/Web **NOT VERIFIED**；无真实 WebView
重启；本轮无 Rust/i18n/CSS 改动，未运行 Rust 定向测试；无真实 DOM/文档切换运行时验收。

## 1. Outliner transient 随文档切换重置（outliner-reset）

- `apps/desktop-ui/src/domains/ui/outliner-body.tsx` 644→661 行：在 `state` 声明后、
  现有 focus/read effects 前新增 `useEffect(..., [documentLabel])`（无条件、在 no-document
  early return 前，hooks 稳定）：
  * 重置：`query`→''、`collapsed`/`selected`/`dragKeys`→空 Set、`renaming`→null、
    `renameValue`→''、`groupName`→''、`rowMenu`→null、`selectionError`/`zoomError`/
    `eraseError`→''；
  * **不重置 `state`**（读取 effect 仍负责 loading/answer，不额外闪空）；
  * **故意不重置 `nonce`**：避免 `[documentLabel, entityCount, commandCount, nonce]` 读取
    effect 在同一文档多触发一次 `readOutliner`；
  * **首挂载 no-op**：集合用 `previous => previous.size === 0 ? previous : new Set()`
    空时保引用（React bailout）；字符串/null 置为当前默认值 same-value 不重渲染；未新增
    useRef（既有测试钉死 useRef 恰为 1 的 rename input）。
- 未触碰 shell/blocks/rows/命令/权重/host/IPC/存储/i18n/CSS/Rust；import 未变；除文档
  切换重置外，Outliner 搜索/选择/折叠/重命名/分组/删除/菜单/拖拽/ARIA/键盘/DOM 行为
  保持。
- 测试：新增 `concept-outliner-document-reset.test.ts`（133 行：reset effect 存在/唯一
  `[documentLabel]` 依赖/effect 总数 4/11 个 transient 精确各重置一次且顺序固定/effect
  体不含 shell/readOutliner/invoke/runCommand/submitCommand/canCommand/rows/blocks/host/
  command/存储/useState/useRef/useI18n/t(/css/window/fetch/setState/setNonce/documentLabel
  条件/无条件无 return；state 读取 effect 依赖与 loading 保留、readOutliner(invoke) 仍
  1 处、stale-menu effect 保留；13 useState/1 useRef 不变；三集合 previous-reference
  guard 无裸 new Set 挂载重渲染；reset 位于所有 state 声明后、focus/read effect 与
  early return 前）；`concept-outliner-chrome.test.ts`/`concept-outliner-panel.test.ts`
  行数 band 500–650→500–680（body 661 行；其余断言未删/放宽）。
- **边界**：文档切换后 effect 执行前首帧可能短暂保留旧本地 transient；未取消切换前已
  发出的 `selectBimEntities`/`submitCommand` 在途 promise，若旧文档请求晚到 rejection
  可能在 reset 之后重新写入 error/nonce（既有路径无文档 token，本轮未扩展范围）；未真实
  React/DOM 文档切换验收。

## 2. 最终验证

```text
(cd apps/desktop-ui && npm test)
  PASS: tsc（多 tsconfig）+ Node tests 5130 passed / 0 failed

(cd apps/desktop-ui && npm run build)
  PASS: vite build（dist/assets/index-Cux6oL7i.css 710,201 B；index-C3z0G3gW.js 4,455,909 B）

python3 scripts/check-i18n.py       PASS: 10564 keys（2 catalogs，键/占位符一致）
python3 scripts/check-file-size.py  PASS: 6710 code files, limit 1000 lines
python3 scripts/check-file-naming.py PASS
cargo build -p app-linux --bin yacr --features tauri/custom-protocol --locked  EXIT 0
```

合并后首次全量 `npm test` 即 5130/0。新增测试：`concept-outliner-document-reset.test.ts`；
更新 outliner chrome/panel 行数 band。

**NOT VERIFIED / 未实现边界**：无参考截图逐像素 diff；无真实 OS 鼠标/键盘/拖拽、DPI/
缩放或其它平台运行时验收；无真实 WebView 重启；文档切换后首帧可能短暂保留旧 transient；
在途旧文档 promise 无 token 取消；无真实 React DOM 文档切换验收；本轮无 Rust/i18n/CSS
改动，未运行全量 Rust/clippy/wasm 门禁。
