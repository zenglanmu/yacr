# 机械设计域 UI 第 85 轮：Task Pane 最近文件本地搜索过滤（2026-12-25）

第 85 轮在机械 Task Pane 的「最近文件」内容面板头部增加本地搜索输入框，只对宿主已返回的
真实 supported 最近文件列表做客户端过滤。没有新增 IPC、命令、存储或假数据，不清空 host
数据，不改变 Task Pane 的 10 个入口、Simplified 子集、pending 入口或其它面板。

## 实现

- `apps/desktop-ui/src/domains/mechanical/RecentFilesBody.tsx`
  - 外层 `RecentFilesBody` 在 `refreshNonce` 之外新增本地 `query` 状态
    （`const [query, setQuery] = useState('')`），并通过 props 传入内层
    `RecentFilesContent`；查询词在点击刷新触发 `key={refreshNonce}` 重挂载后仍保留。
  - 内层先按既有 `sortRecentEntries(...).slice(0, MAX_RECENT_ENTRIES)` 得到真实的
    supported 列表，再用既有 `filterRecentEntries(sortedEntries, query)` 过滤
    （大小写不敏感匹配 `displayName` 与真实 `location`，null 位置不参与匹配）。
  - 头部新增 `<input type="search">`（`.sw-taskpane__recent-search-input`），placeholder 与
    `aria-label` 复用现有 key `start.recent_search`；`value={query}` 受控，输入只更新本地
    状态；列表状态非 supported 时禁用输入（`searchDisabled`）。
  - 原刷新按钮与 `refreshNonce` 重挂载逻辑不变，仍保留 loading / unsupported / failed /
    empty / supported 状态、Open 真实准入与拒绝文案、pin、10 行上限与错误 `role="alert"`。
  - 区分两种空态：宿主 supported 列表本身为空时继续显示 `start.recent_empty`；真实列表非空但
    过滤结果为空时显示 `start.recent_no_match`（existing key，「没有匹配的图纸」）。
  - 清除查询（空串或纯空白）时 `filterRecentEntries` 返回原数组顺序，恢复完整真实列表。
- `apps/desktop-ui/src/domains/mechanical/mechanical-taskpane-recent.css`
  - 新增规则全部以 `:root[data-domain="mechanical"] .sw-taskpane__recent...` 限定在机械域与
    最近文件作用域内：search 容器、focus-within、输入框、placeholder 与 disabled 样式，复用
    共享 theme token，不引入外部资源、动画或全局选择器。
- i18n：未新增键；复用现有 `start.recent_search` 与 `start.recent_no_match`
  （zh-CN/en 双目录均已存在且键集一致）。
- 测试：`apps/desktop-ui/test/mechanical-taskpane-recent.test.ts`
  - 新增搜索源码契约测试：query 状态位于外层、传入内层、复用 `filterRecentEntries`、过滤
    ten-row 真实列表、`type="search"`、placeholder/aria 复用 key、受控输入、disabled 语义、
    空结果/空列表文案切换、无新命令/IPC/存储，且保留 Open/pin 断言。
  - 新增纯函数执行测试：覆盖 displayName 与 location 匹配、大小写不敏感、无匹配为空、清除与
    纯空白恢复原顺序、不修改 host 输入数组。
  - 扩展 i18n 断言（两个复用键存在且中英文一致）与 CSS 断言（新类、focus-within、disabled、
    作用域、无外部资源）；既有全部断言与 ≤1000 行门禁保留。
- 未改 Rust、Task Pane 入口模型、Simplified、pending、Corner 或其它面板。

## 验证状态

- 本轮未运行任何测试或构建命令（父级任务约束）：**NOT RUN**。
- 主控最小测试命令：
  `(cd apps/desktop-ui && node --test test/mechanical-taskpane-recent.test.ts)`
- 相关门禁（主控按需运行）：
  `python3 scripts/check-file-size.py`、`python3 scripts/check-i18n.py`。
- 浏览器/真实宿主视觉验证：**NOT RUN**；本记录只声明源码与契约测试改动，不声明运行时验收。
