# 机械设计域 UI 复刻第 5 轮：Rollback Bar（回滚条）

本轮在机械 FeatureManager 设计树中显示真实回滚条，并实现官方文档的键盘交互：点击回滚条
聚焦后，用 Up/Down 在当前回滚状态前后移动。拖动本轮未实现，也未伪装成可拖动。

## 1. 官方依据

- 官方页：<https://help.solidworks.com/2026/english/SolidWorks/sldworks/c_rollback_bar.htm>
  （本 lane 直接抓取返回 HTTP 403；行为依据来自任务说明与该页的搜索结果摘要：
  “click the rollback bar and use the up and down arrow keys … to move the rollback bar up or
  down”，拖动同样移动回滚条）。
- 本仓库数据语义（主控已核对 `cad_host::HostCore::mechanical_tree`）：feature 行的 `order`
  是真实求值顺序，`status === "rolled_back"` 对应 host 条件 `feature.order > mark.order`，
  未 rolled_back 的 feature 位于回滚条之上。回滚条置于最后一个非 rolled_back feature 之后、
  第一个 rolled_back feature 之前；无 rolled_back 时在全部 feature 之后；无 feature 行时不显示。

## 2. 实现

- 新增纯模块 `apps/desktop-ui/src/domains/mechanical/rollback-bar.ts`（无 DOM/IPC/存储）：
  - `rollbackBarAfter(features)`：无 feature → `null`；要求 host 求值顺序（非负安全整数
    `order` 严格递增、非 rolled_back 不排在 rolled_back 之后，否则 `null`）；返回条前应显示
    的 feature 数。
  - `rollbackBarCommand(features, barAfter, direction)`：
    - `up`：`barAfter <= 1` 返回 `null`（base feature 保留）；否则对 `features[barAfter - 2].order`
      走既有 `featureRollbackCommand` 生成 `ROLLBACK <order>`。
    - `down`：`barAfter >= features.length` 返回 `null`；到末尾时走既有
      `featureRollforwardCommand()` 生成 `ROLLFORWARD`；否则对 `features[barAfter].order`
      生成 `ROLLBACK <order>`。
    - 所有 feature 的 order 都必须是有效非负安全整数，否则 `null`；不修改输入。
  - `rollbackBarVisibleIndex(features, visible, barAfter)`：只有过滤后的可见 feature 与完整
    feature 行逐项一致时才返回可见插入下标；否则 `null`（过滤隐藏任一 feature 即不显示回滚条，
    避免伪造位置）。
- `MechanicalTree.tsx`：
  - 用未过滤的 `allFeatures` 计算位置/命令；被过滤隐藏时按上述 helper 不渲染条。
  - 在 feature 列表的 `rollbackIndex` 位置插入
    `<li className="sw-tree__rollback" role="separator" aria-orientation="horizontal" tabIndex={0}
    aria-label/title={t('mechanical.tree.rollback_bar')} aria-valuemin/max/now aria-busy …>`。
  - `onMouseDown` 聚焦；`ArrowUp`/`ArrowDown` 调 helper，经既有
    `invoke('cad_command', { command })` 发送；仅 `accepted === true` 后 `setNonce` 重新读树；
    失败写入既有 `editError`；`rollbackBusyRef` + `aria-busy` 防重复发送。
  - 树被 host 截断（`tree.truncated === true`）时不显示条，不用不完整页推位置。
  - feature 行的单击选择、双击编辑、右键菜单、过滤、更多菜单、manager store、PropertyManager
    流程不变。
- `mechanical-manager.css`：仅 `:root[data-domain="mechanical"] .sw-tree__rollback` 等作用域的
  水平蓝线 + 抓取点、hover/focus-visible、`ns-resize` 光标、`aria-busy` 变淡；未改共享
  `style.css`，无外部资源/品牌文案。
- 新 i18n key（zh-CN/en 双目录）：
  - `mechanical.tree.rollback_bar`：`回滚条` / `Rollback bar`
  - 动作命令复用既有 `featureRollbackCommand` / `featureRollforwardCommand`；未动其它 lane key。
- 测试：
  - 新增 `apps/desktop-ui/test/mechanical-rollback-bar.test.ts`：helper 边界（无 feature、全
    applied、rolled_back 后缀、末尾、上/下边界、真实 order 非下标、非法 order/barAfter、不可变）
    与组件/样式/文案源码契约（位置、ArrowUp/Down、`cad_command`、accepted→nonce、错误路径、
    busy、过滤/截断不伪造、role/aria/tabIndex、无新 IPC/存储、CSS 作用域/无外部资源、i18n 一致、
    ≤1000 行）。
  - 更新 `apps/desktop-ui/test/mechanical-tree-filter.test.ts`：原先禁止任何 `rows.filter(`
    的断言改为只允许唯一的完整 feature 列表读取（回滚条定位），其余分组仍必须使用过滤后的行。
    未放宽其它约束。

## 3. 验证状态（本 lane）

本 lane 按任务要求**未运行任何测试/构建命令**，未使用系统截图工具：

- `node --test test/mechanical-rollback-bar.test.ts`：**NOT RUN**
- `node --test test/mechanical-tree-filter.test.ts test/mechanical-manager-chrome.test.ts test/feature-tree-menu.test.ts`：**NOT RUN**
- `(cd apps/desktop-ui && npm test)`（tsc + 全部前端测试）：**NOT RUN**
- `python3 scripts/check-i18n.py`：**NOT RUN**
- `python3 scripts/check-file-size.py`：**NOT RUN**
- 真实宿主/浏览器键盘与鼠标聚焦、视觉截图：**NOT RUN / NOT VERIFIED**

## 4. 主控最小验证命令

```bash
(cd apps/desktop-ui && node --test test/mechanical-rollback-bar.test.ts test/mechanical-tree-filter.test.ts test/mechanical-manager-chrome.test.ts test/feature-tree-menu.test.ts)
(cd apps/desktop-ui && npm test)
python3 scripts/check-i18n.py
python3 scripts/check-file-size.py
```

## 5. 未实现 / 未验证点

- 拖动回滚条未实现；本轮只提供点击/聚焦 + Up/Down 键盘移动。官方“Arrow key navigation”
  选项页签未新增（本仓库无该设置项，按任务要求直接启用方向键行为）。
- 未做真实宿主操作（点击聚焦、键盘事件、焦点样式）与截图证据；仅契约测试覆盖源码接线。
- 多 target / 混入 schema_only 定义且 order 不严格递增，或树被截断时，按保守策略不显示回滚条；
  不猜测位置、不发送可能漏回滚的命令。
- 其它平台运行时与真实 GPU 渲染 **NOT VERIFIED**。
