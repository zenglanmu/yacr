# 机械设计域 UI 第 89 轮：Task Pane 最近文件“清除筛选”（2026-12-25）

第 89 轮给 Task Pane 最近文件面板增加真实“清除筛选”按钮：当本地 search query 非空或
“仅固定”过滤开启时，在既有 search/refresh/pinned-only 头部渲染一个真实 `type="button"`；
点击只清空本地 query 与 pinnedOnly 两项，恢复完整的真实 supported 最近文件列表。不新增命令、
IPC、存储或假数据；不改 host 数据、Task Pane 的 10 个入口、Simplified 子集、pending 入口、
Corner 或其它面板。

## 实现

- `apps/desktop-ui/src/domains/mechanical/RecentFilesBody.tsx`
  - 在头部 pinned-only 开关之后、错误/列表区域之前增加真实按钮：
    `type="button"`、类名 `sw-taskpane__recent-clear-filters`、`title`/`aria-label` 使用新 key
    `mechanical.taskpane.recent_clear_filters`（zh-CN “清除筛选” / en “Clear filters”）、
    `disabled={searchDisabled}`（列表状态非 supported 时禁用，与 search/clear-search/pinned-only
    的真实状态一致）、复用既有 `close` glyph（14px）。
  - 仅在 `query !== '' || pinnedOnly` 时渲染；两项都为空时不渲染该按钮。
  - `onClick` 只调用 `onQueryChange('')` 与 `onPinnedOnlyChange(false)`；外层仍把两个 prop
    接到 `setQuery` / `setPinnedOnly`，因此点击同时清掉两项本地筛选并恢复完整真实列表，
    不发起 IPC/命令，不写存储，不伪造行。
  - 保留既有 clear-search、pinned-only、refresh、search、pin、Open、loading/unsupported/failed/
    empty/10 行/错误/跨刷新 query+pinnedOnly 语义；外层状态与 `key={refreshNonce}` 不变。
- `apps/desktop-ui/src/domains/mechanical/mechanical-taskpane-recent.css`
  - 新增机械域作用域规则 `:root[data-domain="mechanical"] .sw-taskpane__recent-clear-filters`
    及 `:hover:not(:disabled)` / `:focus-visible` / `:disabled` 变体；复用共享 theme token
    （`--row-hover`、`--line-soft`、`--accent-text`、`--focus`、`--text-muted`、`--text-disabled`、
    `--radius`、`--t-fast`），不引入外部资源、动画或全局选择器。
- i18n：`crates/cad-ui-core/i18n/zh-CN.json` 与 `en.json` 同步新增
  `mechanical.taskpane.recent_clear_filters`（zh-CN “清除筛选” / en “Clear filters”）；
  两份目录键集保持一致。
- 测试：`apps/desktop-ui/test/mechanical-taskpane-recent.test.ts`
  - 新增按钮源码契约：仅在 query 非空或 pinnedOnly 开启时渲染、真实按钮/类名、新 title 与
    aria-label、close 图标、`disabled={searchDisabled}`、位于 pinned-only 之后、唯一渲染点、
    点击同时清两项且只清两项、外层 setter 接线、无新命令/IPC/storage、保留 Open/pin 路径。
  - 新增筛选语义验证：只有 query、只有 pinned-only、两者组合时按钮可见；两项都关时隐藏；
    清除后恢复完整真实列表与 host 顺序；空列表/无匹配仍解析为空；不伪造额外行。
  - i18n 断言补新 key 值并沿用无品牌/无 pending 检查；CSS 断言补新类与 hover/focus/disabled
    变体及 scope 检查；既有 search/clear/pinned/refresh/Open/pin 断言全部保留，≤1000 行门禁保留。
- 未改 Rust、Corner、Workspace、Task Pane 入口模型或其它面板。

## 验证状态

- 本轮未运行任何测试或构建命令（父级任务约束）：**NOT RUN**。
- 主控最小测试命令：
  `(cd apps/desktop-ui && node --test test/mechanical-taskpane-recent.test.ts)`
- 相关门禁（主控按需运行）：
  `python3 scripts/check-file-size.py`、`python3 scripts/check-i18n.py`。
- 浏览器/真实宿主视觉验证：**NOT RUN**；本记录只声明源码与契约测试改动，不声明运行时验收。
