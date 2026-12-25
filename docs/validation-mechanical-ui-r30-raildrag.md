# 机械设计域 UI 复刻第 30 轮：Task Pane 右侧 rail 拖动重排（2026-12-25）

第 29 轮已让自定义页签对话框支持拖动重排；本轮把同一 HTML5 拖放能力扩展到右侧
Task Pane 的可见 rail 页签本身。顺序仍只通过既有 `taskpane-tabs-store` 的
`moveTaskPaneTab(id, beforeId | null)` 变更并写入既有版本化 key
`yacr.mechanical.taskPaneTabs`（v2），不新增 CAD 命令、IPC、存储 key 或 i18n key；
不改 Rust、HeadsUp、Corner 或其它工作树。

## 1. 实现

- `apps/desktop-ui/src/domains/mechanical/MechanicalTaskPane.tsx`
  - 展开状态下的每个可见 rail 入口按钮增加 `draggable` 与
    `data-entry-id={entry.id}`，并接上
    `dragstart`/`dragover`/`dragleave`/`drop`/`dragend`。
  - `dragstart` 把真实 entry id 写入 `dataTransfer`（`text/plain`，`effectAllowed = 'move'`），
    记录 `draggingId` 并抑制后续 click；`dragover` 按目标按钮中点判定上/下半区并允许
    放置；`dragleave` 只清除真正离开该按钮的放置提示；`drop` 读取
    `dataTransfer`（缺失时回退 `draggingId`），校验为真实 entry id 后调用
    `moveTaskPaneTab(sourceId, dropBeforeId(entry.id, isBeforeMidpoint(event)))`；
    `dragend`/`drop` 清理拖动与放置状态。
  - `dropBeforeId` 与自定义对话框同规则：上半区放到目标之前，下半区放到完整持久顺序
    的下一个真实 id 之前，最后一个入口的下半区用 `null`（末尾）。同 id、未知 id、
    `beforeId === id` 与顺序不变均由 `moveTaskPaneTab` 返回 `false` 且不写 storage。
  - 拖动结束后 150ms 内的 click 在 `onEntryClick` 被抑制，不打开/切换内容抽屉；
    非拖动点击仍走原有 `taskPaneClick` 与共享 shell action。
  - `is-dragging`/`is-drop-before`/`is-drop-after` 与清除逻辑只在本地展示状态；
    hidden 过滤、持久顺序、抽屉门控、`aria-expanded`/`aria-pressed`、右键自定义菜单、
    焦点与 Esc 行为均保持原状。折叠时不渲染入口，因此也不产生拖动源。
- `apps/desktop-ui/src/domains/mechanical/mechanical-taskpane-raildrag.css`（新增）
  - 机械域作用域到 `.sw-taskpane__entries .sw-taskpane__button`：grab/grabbing 光标、
    拖拽源 `opacity: .55`、上下 2px `var(--focus)` 放置指示线；指示线
    `pointer-events: none`。
  - 不重定义 26px rail、350px drawer、52px 顶部内缩或 flex 布局；既有
    `mechanical-taskpane.css` 未改。
- 测试：新增 `apps/desktop-ui/test/mechanical-taskpane-rail-drag.test.ts`
  - rail 按钮 drag 属性与五个事件接线、真实 id 写入/读取、上下半区规则、调用真实
    `moveTaskPaneTab`、drop 与 dragend 清理、click 抑制、折叠/隐藏门控与顺序保留。
  - 行为断言使用现有 store：上半区前移、下半区移到下一真实 id 之前、最后一项移到末尾；
    自身/未知源/未知目标/顺序不变/已在末尾均 no-op 且不写 storage；隐藏项不进入可见
    rail、完整顺序仍含 8 项且 v2 持久化与重启恢复成立、只写既有单一 key。
  - CSS 机械作用域与指示线/光标/透明态、rail/drawer 几何未变；i18n
    `mechanical.taskpane.*` key 集不变；改动文件 ≤1000 行。
  - 既有 `mechanical-taskpane-customize.test.ts`（对话框拖动/顺序/自定义）、
    `mechanical-taskpane.test.ts`（携带既有 rail/drawer/View 行为）与
    `mechanical-taskpane-toggle.test.ts`（View 开关）未修改，断言未放宽。
- 未修改 `taskpane-tabs-store.ts`、`taskpane.ts`、`taskpane-ui-store.ts`、
  `TaskPaneTabsDialog.tsx`、`mechanical-taskpane-customize.css`、i18n 目录、Rust、
  HeadsUp、Corner。

## 2. 边界与证据

- **NOT RUN（本 lane 按分工不执行任何测试/构建/截图命令）**：
  - `node --test test/mechanical-taskpane-rail-drag.test.ts`
  - `node --test test/mechanical-taskpane-customize.test.ts`
  - `node --test test/mechanical-taskpane.test.ts`
  - `node --test test/mechanical-taskpane-toggle.test.ts`
  - `npm test`（含 tsc 多 tsconfig）、`npm run build`
  - `python3 scripts/check-file-size.py` / `check-i18n.py` / `check-file-naming.py`
- **NOT VERIFIED**：真实 WebKitGTK/Tauri 宿主中 rail 按钮的 HTML5 拖放手势、
  `dataTransfer` 跨 WebKit 版本行为、拖拽尾随 click 的真实事件序列、上下半区指示线的
  像素位置、拖动后 rail 重排布局与跨重启恢复的真实 localStorage 证据。Node 测试只
  注入 fake `localStorage` 并做源码接线扫描，不等于真实 WebView 验收。
  Windows/macOS/Android/Web 载体未验证；未运行系统截图工具。

## 3. 主控最小验证命令

```bash
(cd apps/desktop-ui && node --test test/mechanical-taskpane-rail-drag.test.ts)
(cd apps/desktop-ui && node --test test/mechanical-taskpane-customize.test.ts)
(cd apps/desktop-ui && node --test test/mechanical-taskpane.test.ts)
(cd apps/desktop-ui && node --test test/mechanical-taskpane-toggle.test.ts)
(cd apps/desktop-ui && npx tsc --noEmit)
(cd apps/desktop-ui && npm test)
python3 scripts/check-file-size.py
python3 scripts/check-i18n.py
```
