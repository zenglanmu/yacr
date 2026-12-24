# Mechanical UI round 8 — design-tree selection and scroll

本轮为机械 FeatureManager 设计树增加选中行高亮与随选择滚动：

- 新增纯模块 `apps/desktop-ui/src/domains/mechanical/tree-selection.ts`：稳定 row key、
  row target ids（`row.id` + `members`）与 `selectedTreeRowKey`。选中实体 id 只从
  `selection.rows` 的真实 `id` 值解析；没有选择或 id 行混合（多选）时不匹配。
- 匹配优先级为 `component → body → sketch → mate → weldment`；feature 行不会因与
  body 共享 target id 而自动匹配，只有本地点击/键盘激活的 `localKey` 在目标仍属于
  当前选择时优先保留。
- `MechanicalTree.tsx` 为所有可交互行增加稳定 `data-row-key` 与 `is-selected`，并维护
  本地选择 key；选择变化、文档切换、行集刷新时清理失效 key。有效 key 变化时把对应行
  `scrollIntoView({ block: 'nearest' })`，不抢焦点；过滤隐藏该行时不滚动。
- `mechanical-manager.css` 新增机械域作用域的浅蓝选中行样式，覆盖 hover、focus、
  suppressed、rolled-back 组合。
- 新增 `apps/desktop-ui/test/mechanical-tree-selection.test.ts` 覆盖纯 helper、组件源码
  契约、滚动/不抢焦点、无新命令/IPC/存储、CSS 作用域与无品牌外部资源。

## Validation

- 测试/构建/浏览器截图：**NOT RUN**（本轮按任务约束不运行测试、构建或系统截图工具，
  由主控运行最小前端测试）。
- 建议主控最小验证：
  `cd apps/desktop-ui && node --test test/mechanical-tree-selection.test.ts test/mechanical-tree-filter.test.ts test/mechanical-rollback-bar.test.ts test/mechanical-tree-structure.test.ts test/selection-breadcrumbs.test.ts`
- 未验证点：真实 GUI 中点击/键盘/图形区选择的实际高亮与滚动观感（headless/DOM 契约
  与源码断言不等同于真实窗口验收）。
