# 机械设计域 UI 第 88 轮：Task Pane 最近文件“仅固定”过滤（2026-12-25）

第 88 轮给 Task Pane 最近文件面板增加本地“仅固定”过滤：在既有 search/refresh 头部渲染一个真实
`type="button"` 开关（`aria-pressed`），点击只在本地 `pinnedOnly` 与真实 supported 列表之间
过滤 `entry.pinned === true` 的行，并与既有本地 search 组合。不新增命令、IPC、存储或假数据；
不改 host 数据、Task Pane 的 10 个入口、Simplified 子集、pending 入口、Corner 或其它面板。

## 实现

- `apps/desktop-ui/src/domains/mechanical/RecentFilesBody.tsx`
  - 外层 `RecentFilesBody` 增加本地 `const [pinnedOnly, setPinnedOnly] = useState(false);`，通过
    `pinnedOnly` / `onPinnedOnlyChange` 传给内层 `RecentFilesContent`；状态在外层，因此 refresh
    通过 `key={refreshNonce}` 重挂载内层后仍保留。
  - 内层先保留既有查询过滤 `matchedEntries = filterRecentEntries(sortedEntries, query)`，再在
    `pinnedOnly` 为真时 `.filter(entry => entry.pinned === true)`；两个顺序都不改写 host 列表。
  - 头部在刷新按钮之后增加真实按钮：`type="button"`、类名
    `sw-taskpane__recent-pinned-only`（激活时附加 `is-active`）、`title`/`aria-label` 使用新 key
    `mechanical.taskpane.recent_pinned_only`（zh-CN “仅固定” / en “Pinned only”）、
    `aria-pressed={pinnedOnly}`、`disabled={searchDisabled}`（列表状态非 supported 时禁用）、
    `onClick={() => onPinnedOnlyChange(!pinnedOnly)}`、复用既有 `pin` glyph（14px）并显示可见文案。
  - 空态：`sortedEntries.length === 0` 仍显示 `start.recent_empty`；`pinnedOnly && !hasPinnedEntries`
    显示新 key `mechanical.taskpane.recent_pinned_empty`（zh-CN “没有固定的图纸” /
    en “No pinned drawings”）；其余无匹配仍显示 `start.recent_no_match`。`hasPinnedEntries` 由
    `sortedEntries.some(entry => entry.pinned === true)` 从真实 supported 行派生。
  - 保留既有 clear/search/refresh/pin/Open/loading/unsupported/failed/supported/10 行/错误/
    disabled/query-across-refresh 语义，未新增 IPC/命令/存储/假数据。
- `apps/desktop-ui/src/domains/mechanical/mechanical-taskpane-recent.css`
  - 新增机械域作用域规则 `:root[data-domain="mechanical"] .sw-taskpane__recent-pinned-only` 及其
    `:hover:not(:disabled)` / `:focus-visible` / `:disabled` / `.is-active` 变体；复用共享 theme
    token（`--row-hover`、`--line-soft`、`--accent-text`、`--focus`、`--text-muted`、
    `--text-disabled`、`--field`、`--radius`、`--t-fast`），不引入外部资源、动画或全局选择器。
- i18n：`crates/cad-ui-core/i18n/zh-CN.json` 与 `en.json` 同步新增
  `mechanical.taskpane.recent_pinned_only`（zh-CN “仅固定” / en “Pinned only”）与
  `mechanical.taskpane.recent_pinned_empty`（zh-CN “没有固定的图纸” / en “No pinned drawings”）；
  两份目录键集保持一致。
- 测试：`apps/desktop-ui/test/mechanical-taskpane-recent.test.ts`
  - 新增按钮源码契约：外层默认 false 状态、props/onChange、真实按钮、类名/激活类、新 title 与
    aria-label、`aria-pressed={pinnedOnly}`、`disabled={searchDisabled}`、pin 图标、唯一渲染点、
    位于既有 search/refresh 头部、点击只翻转本地标志、无新命令/IPC/storage。
  - 新增过滤语义验证：pinned-only 只保留 `entry.pinned === true` 的行；关闭恢复原列表；
    与 `filterRecentEntries` 组合；清空 query 保留 pinned-only；无 pinned 时为空；不改写 host 列表。
  - 新增空态 key 断言与 CSS 类/变体/scope 断言；i18n 断言补两个新 key 的值，并沿用无品牌/
    无 pending 文案检查；既有 search/clear/refresh/Open/pin 断言保留，≤1000 行门禁保留。
- 未改 Rust、Corner、Workspace、Task Pane 入口模型或其它面板。

## 验证状态

- 本轮未运行任何测试或构建命令（父级任务约束）：**NOT RUN**。
- 主控最小测试命令：
  `(cd apps/desktop-ui && node --test test/mechanical-taskpane-recent.test.ts)`
- 相关门禁（主控按需运行）：
  `python3 scripts/check-file-size.py`、`python3 scripts/check-i18n.py`。
- 浏览器/真实宿主视觉验证：**NOT RUN**；本记录只声明源码与契约测试改动，不声明运行时验收。
