# 机械设计域 UI 复刻第 28 轮：Task Pane 页签设置持久化（2026-12-25）

按官方 `t_customize_task_pane_tab.htm` / `t_controlling_appearance_task_pane.htm`
“设置跨重启保留”，本轮把 Task Pane 页签的显示/隐藏选择从一个 session hidden set 提升为
一个版本化 `localStorage` 偏好。**只持久化 hidden ids**：当前打开内容（`openContent`）与
折叠标志（`collapsed`）仍留在 `taskpane-ui-store.ts` 的 session 状态，关闭/重启后回到默认
（抽屉未打开、未折叠）。

## 1. 实现

- `apps/desktop-ui/src/domains/mechanical/taskpane-tabs-store.ts`
  - 单一 key：`yacr.mechanical.taskPaneTabs`（`TASK_PANE_TABS_STORAGE_KEY`），
    JSON `{ version: 1, hidden: [...] }`（`TASK_PANE_TABS_STORAGE_VERSION = 1`）。
  - `hidden` 只包含真实 `MECHANICAL_TASKPANE_ENTRIES` id，按入口表顺序去重写出；
    未知 id 在 hydrate 和写入时都不保留。
  - 模块加载时调用 `hydrateTaskPaneTabs()`；同时导出同名函数作为注入 `localStorage` 的
    重启/测试 seam。无 `localStorage`、属性读取抛错（private mode）、storage 方法抛错、
    坏 JSON、version 不匹配、`hidden` 非数组、元素非字符串 → 回退默认全可见，不抛异常。
  - 若持久化 `hidden` 覆盖全部 8 项（零可见），回退默认全可见（明确策略；不会保留空 rail）。
  - 真实可见性变化先持久化再发布冻结快照；重复状态、未知 id、隐藏最后一项都 `return false`
    且不写 storage。隐藏当前打开内容仍调用既有 `setOpenContent(null)` 关闭抽屉。
  - `resetTaskPaneTabsState()` 删除此 key 并恢复默认全可见，仍通知订阅者一次。
  - 所有 storage 访问 try/catch；不写文档、不发 IPC/命令、不碰 `sessionStorage`/`indexedDB`、
    不访问其它 key、不写 React/DOM 状态。
- 未改 `taskpane-ui-store.ts`（`openContent`/`collapsed` 仍为 session）；未改
  `MechanicalTaskPane.tsx` / `TaskPaneTabsDialog.tsx` / CSS / i18n；未改 Rust、
  ManagerPersist、ConfirmationCorner；未新增或修改 i18n key。
- 测试：
  - `apps/desktop-ui/test/mechanical-taskpane-customize.test.ts`：原“session-only / no storage”
    断言改为精确约束（只一个 key 字面量、所有 get/set/remove 走 key 常量、无其它 key
    的 `clear`/`key`、无 `sessionStorage`/`indexedDB`/IPC/命令/React/DOM）；新增注入
    `globalThis.localStorage` 的测试：写入精确 JSON、hydrate（未知 id/重复/非字符串忽略）、
    重启再 hydrate、坏 JSON/错 version/错 shape/缺 storage/方法抛错/属性 getter 抛错回退、
    全隐藏回退全可见、reset 清 key、最后可见项拒绝不写 storage、`openContent`/`collapsed`
    不写 storage。
  - `apps/desktop-ui/test/mechanical-taskpane.test.ts`：仅更新一条断言说明文字
    “session-visible” → “visible”；`taskpane-ui-store` 的 no-storage 断言保持不放宽。
  - 其它既有断言（至少一个可见、隐藏当前内容关闭抽屉、不可变快照、对话框/CSS/i18n）原样保留。

## 2. 边界与证据

- **NOT RUN（本 lane 按分工不执行任何测试/构建/截图命令）**：以下均未运行：
  - `node --test test/mechanical-taskpane-customize.test.ts`
  - `node --test test/mechanical-taskpane.test.ts`
  - `node --test test/mechanical-taskpane-toggle.test.ts`
  - `npm test`（含 tsc 多 tsconfig）、`npm run build`
  - `python3 scripts/check-file-size.py` / `check-i18n.py` / `check-file-naming.py`
- **NOT VERIFIED**：真实 WebKitGTK/Tauri 宿主中 `localStorage` 实际跨重启读写、private mode/
  配额满时的真实行为、重启后隐藏页签的视觉呈现与截图；Node 测试只注入
  `globalThis.localStorage` 假实现，不等于真实 WebView 证据；Windows/macOS/Android/Web
  载体未验证。
- 本轮没有运行任何系统截图工具；没有 Rust 改动。

## 3. 主控最小验证命令

```bash
(cd apps/desktop-ui && node --test test/mechanical-taskpane-customize.test.ts)
(cd apps/desktop-ui && node --test test/mechanical-taskpane.test.ts)
(cd apps/desktop-ui && node --test test/mechanical-taskpane-toggle.test.ts)
(cd apps/desktop-ui && npx tsc --noEmit)
(cd apps/desktop-ui && npm test)
python3 scripts/check-file-size.py
python3 scripts/check-i18n.py
```
