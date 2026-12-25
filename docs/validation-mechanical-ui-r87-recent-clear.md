# 机械设计域 UI 第 87 轮：Task Pane 最近文件搜索清除按钮（2026-12-25）

第 87 轮给第 85 轮的本地最近文件搜索补齐真实清除按钮：query 非空时在搜索输入框同组内渲染
一个 `type="button"` 按钮，点击只清空外层本地 `query`，恢复完整真实 recent 列表。不新增
IPC、命令、存储或假数据；不改 Task Pane 的 10 个入口、Simplified 子集、pending 入口、Corner
或其它面板。

## 实现

- `apps/desktop-ui/src/domains/mechanical/RecentFilesBody.tsx`
  - 搜索容器 `.sw-taskpane__recent-search` 内、输入框之后增加条件渲染
    `{query !== '' ? (<button type="button" className="sw-taskpane__recent-clear" ...>...) : null}`；
    query 为空时不渲染按钮，避免无效控件。
  - 按钮 `title` 与 `aria-label` 使用新 key `mechanical.taskpane.recent_clear_search`
    （zh-CN “清除搜索” / en “Clear search”）；glyph 复用现有 `close` 图标（12px）。
  - `disabled={searchDisabled}` 与搜索输入保持一致：列表状态非 supported 时禁用；supported 时可用。
  - `onClick={() => onQueryChange('')}` 只清空外层本地 query，走既有 `filterRecentEntries`
    空查询路径恢复完整真实列表；query 仍位于外层，刷新重挂载后保留（含跨刷新语义不变）。
  - 既有 search/refresh/pin/Open/loading/unsupported/failed/empty/supported/10 行/错误/disabled
    断言与行为均保留。
- `apps/desktop-ui/src/domains/mechanical/mechanical-taskpane-recent.css`
  - 新增机械域作用域规则
    `:root[data-domain="mechanical"] .sw-taskpane__recent-clear` 及其
    `:hover:not(:disabled)` / `:focus-visible` / `:disabled` 变体；复用共享 theme token
    （`--row-hover`、`--accent-text`、`--focus`、`--text-muted`、`--text-disabled`），不引入
    外部资源、动画或全局选择器。
- i18n：`crates/cad-ui-core/i18n/zh-CN.json` 与 `en.json` 同步新增
  `mechanical.taskpane.recent_clear_search`（zh-CN “清除搜索” / en “Clear search”）；两份目录
  键集保持一致。
- 测试：`apps/desktop-ui/test/mechanical-taskpane-recent.test.ts`
  - 新增清除按钮源码契约测试：仅在 query 非空条件内渲染、位于输入框与刷新按钮之间、唯一
    渲染点、`type="button"`、类名、新 title/aria-label、`close` 图标、点击只调用
    `onQueryChange('')`、`disabled={searchDisabled}`、无新命令/IPC/storage。
  - 新增纯函数验证：非空 query 缩小真实列表，空串清除恢复完整 host 顺序列表，不虚构行。
  - i18n 断言新增中英文 key 与值，并沿用无品牌/无 pending 文案检查。
  - CSS 断言新增 clear 类、hover/focus-visible/disabled 与机械域 scope 检查；既有规则数、
    禁止外部资源/中文、≤1000 行门禁保留。
- 未改 Rust、Corner、Workspace、Task Pane 入口模型或其它面板。

## 验证状态

- 本轮未运行任何测试或构建命令（父级任务约束）：**NOT RUN**。
- 主控最小测试命令：
  `(cd apps/desktop-ui && node --test test/mechanical-taskpane-recent.test.ts)`
- 相关门禁（主控按需运行）：
  `python3 scripts/check-file-size.py`、`python3 scripts/check-i18n.py`。
- 浏览器/真实宿主视觉验证：**NOT RUN**；本记录只声明源码与契约测试改动，不声明运行时验收。
