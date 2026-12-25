# 机械设计域 UI 第 82 轮：Task Pane 最近文件真实刷新按钮（2026-12-25）

第 82 轮在机械 Task Pane 的「最近文件」内容面板顶部增加一个真实刷新按钮。点击只递增
本地 refresh nonce，通过 `key` 重挂载内层组件，让既有 `useRecentFiles()` 的 mount
effect 重新读取 `cad_recent_files`；不新增命令、IPC、存储或假数据，不改变 Task Pane 的
10 个入口、Simplified 子集、pending 入口或其它面板。

## 实现

- `apps/desktop-ui/src/domains/mechanical/RecentFilesBody.tsx`
  - 外层 `RecentFilesBody` 只持有 `const [refreshNonce, setRefreshNonce] = useState(0)`，
    以内层 `RecentFilesContent` 的 `key={refreshNonce}` 重挂载；`onRefresh` 只执行
    `setRefreshNonce(value => value + 1)`。
  - 内层 `RecentFilesContent` 继续持有既有 `useRecentFiles()`（来源仍是
    `files/recent.ts`，内部读取 `cad_recent_files`）、`useShell()` 与 `useI18n()`；未新增
    IPC 名、命令、存储键或文件系统解析。
  - 面板顶部新增 `.sw-taskpane__recent-head` 与真实 `<button>`（`.sw-taskpane__recent-refresh`），
    使用现有 `refresh` 图标与 key `mechanical.taskpane.recent_refresh`。
  - 按钮 `disabled={refreshDisabled}`，其中 `refreshDisabled = loading || recent.pinBusy`：
    真实列表读取中（`state.kind === 'loading'`）或真实 pin 写入进行中禁用，避免重复/竞态请求。
  - 保留 loading / unsupported / failed / empty / supported 列表、Open 真实准入与拒绝文案、
    pin、10 行上限、数据源、错误 `role="alert"` 与刷新后重新显示 host 返回的真实列表。
- `apps/desktop-ui/src/domains/mechanical/mechanical-taskpane-recent.css`
  - 新增规则全部以 `:root[data-domain="mechanical"] .sw-taskpane__recent...` 限定在机械域与
    最近文件作用域内；新增 head、refresh、hover、focus-visible 与 disabled 样式，复用共享
    theme token，不引入外部资源、动画或全局选择器。
- i18n：`crates/cad-ui-core/i18n/zh-CN.json` 与 `crates/cad-ui-core/i18n/en.json` 同步新增
  `mechanical.taskpane.recent_refresh`（zh-CN「刷新最近文件」/ en「Refresh recent files」）。
- 测试：`apps/desktop-ui/test/mechanical-taskpane-recent.test.ts` 新增刷新按钮契约测试并补充
  body / i18n / CSS 断言；既有 recent 状态、Open、pin、10 行、无新命令/IPC/存储与 ≤1000 行
  断言全部保留。
- 未改 Rust、Task Pane 入口模型、Simplified、pending、Corner 或其它面板。

## 验证状态

- 本轮未运行任何测试或构建命令（父级任务约束）：**NOT RUN**。
- 主控最小测试命令：
  `(cd apps/desktop-ui && node --test test/mechanical-taskpane-recent.test.ts)`
- 相关门禁（主控按需运行）：
  `python3 scripts/check-file-size.py`、`python3 scripts/check-i18n.py`。
- 浏览器/真实宿主视觉验证：**NOT RUN**；本记录只声明源码与契约测试改动，不声明运行时验收。
