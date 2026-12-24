# 机械设计域 UI 复刻第 6 轮：Rollback Bar 拖动与右键菜单

本轮在第 5 轮回滚条（点击聚焦、ArrowUp/ArrowDown）基础上补齐官方 Rollback Bar 的
拖动与快捷菜单行为。所有移动仍落到真实 `ROLLBACK <order>` / `ROLLFORWARD` 命令，
没有新增命令名、IPC 或存储。

## 1. 官方依据

- 官方页：<https://help.solidworks.com/2026/english/SolidWorks/sldworks/c_rollback_bar.htm>
  （本 lane 直接抓取返回 HTTP 403；官方页面的检索摘要写明：可在 FeatureManager 中
  拖动回滚条逐步前进/后退，点击回滚条后用方向键移动，右键快捷菜单包含
  Roll Forward / Roll to Previous / Roll to End。）
- 官方行为映射到本仓库已有命令：
  - 向上一步 / Roll to Previous → `ROLLBACK <target order>`（保留 base feature）；
  - 向下一步 / Roll Forward → `ROLLBACK <next order>`，到达末尾用 `ROLLFORWARD`；
  - Roll to End → `ROLLFORWARD`。

## 2. 实现

### 2.1 纯逻辑 `apps/desktop-ui/src/domains/mechanical/rollback-bar.ts`

- `rollbackBarMoveCommand(features, currentAfter, targetAfter)`：
  - `targetAfter` 是回滚条之前应应用的 feature 数量，合法范围 `1..features.length`
    （base feature 始终保留）；
  - `targetAfter === currentAfter` → `null`；
  - `targetAfter === features.length` → 既有 `featureRollforwardCommand()`（`ROLLFORWARD`）；
  - 其余目标 → `features[targetAfter - 1].order` 经既有 `featureRollbackCommand(order)`；
  - 空列表、非法 `currentAfter`/`targetAfter`、任一 feature 的 order 不可用 → `null`；
  - 不修改输入。`rollbackBarCommand` 的 `up`/`down` 现在直接委托该 helper，
    把 `barAfter - 1` / `barAfter + 1` 作为目标，因此方向键、拖动和菜单共用同一套
    目标与边界规则。
- `rollbackBarTargetAfter(pointerY, bands)`：按真实 feature 行矩形（tree 顺序、每行
  `top`/`bottom`）计算插入目标。计入竖直中心在指针上方的行数，再钳制到
  `1..bands.length`；空 bands、非有限坐标、零高/倒置行、非严格从上到下的行序 → `null`。
- `buildRollbackBarMenu(features, currentAfter)` / `rollbackBarMenuCommand(...)`：
  生成 `rollback-bar` section 的三个稳定 item：`rollback`、`rollforward`、
  `rollforwardEnd`。命令分别来自 `rollbackBarMoveCommand` 的上/下一步与末尾目标；
  不可用项 `enabled: false`、`command: null`，不伪造命令。

### 2.2 `apps/desktop-ui/src/domains/mechanical/MechanicalTree.tsx`

- 每个 feature 行增加 `data-feature-index` 与 `data-feature-order`，拖动目标计算只读
  真实行矩形（`getBoundingClientRect`），不依赖文本标签。
- 指针拖动：
  - `onPointerDown`：仅主按钮、非 busy；记录 pointerId/startY/当前 barAfter，聚焦回滚条，
    `setPointerCapture`；
  - `onPointerMove`：越过 3px 阈值后调用 `rollbackBarTargetAfter` 计算 targetAfter，
    以 `.is-dragging`、`.is-rollback-dragging` 与行上的 `.is-rollback-target` /
    `.is-rollback-target-end` 展示目标；不发送命令；
  - `onPointerUp`：重新按松开位置计算目标；`targetAfter` 有效且不同于当前时，经
    `rollbackBarMoveCommand` + 既有 `invoke('cad_command', { command })` 提交；
    `accepted === true` 后 `setNonce` 重读树，失败写入既有 `editError`；
  - `onPointerCancel` / `onLostPointerCapture`：清理拖动、释放捕获、不提交；
  - busy 期间禁止开始/重复提交；不使用 HTML5 `draggable`，列表 `onDragStart`
    阻止默认拖拽，拖动时 CSS `user-select: none`。
- 右键回滚条：`preventDefault` + `stopPropagation`，打开 shared `ContextMenu`
  （fixed overlay），模型来自 `buildRollbackBarMenu`；`onRun` 经
  `rollbackBarMenuCommand` 与同一命令分发函数提交，`onDismiss` 关闭。
- 过滤/截断保护：回滚条仍只在完整可见 feature 列表时渲染；拖动目标计算额外检查
  `state.tree.truncated`、`rollbackAfter/rollbackIndex`、`features.length ===
  allFeatures.length` 以及每个 `data-feature-index` 行存在，否则返回 `null` 不动作。
- 保留既有 ArrowUp/ArrowDown、点击聚焦、ARIA、蓝色样式、accepted 后重读。拖动中或
  回滚条菜单打开时，回滚条的 ArrowUp/ArrowDown 被吞掉而不移动，也不落到全局快捷键；
  菜单打开时由 shared `ContextMenu` 捕获 Esc/方向键/Home/End/Enter。

### 2.3 样式与文案

- `mechanical-manager.css`：仅在 `:root[data-domain="mechanical"]` 作用域内新增
  `.sw-tree.is-rollback-dragging`、`.sw-tree__rollback.is-dragging` 与两个行目标类；
  `cursor: grabbing`、透明/高亮与目标线；未改共享 `style.css`，无外部资源或品牌文案。
- i18n：复用既有 `mechanical.tree.rollback` / `mechanical.tree.rollforward`；
  为“前滚到末尾”新增一条 `mechanical.tree.rollforward_end`（zh-CN：`前滚到末尾`，
  en：`Roll to end`）。未改 Rust 代码。
- 测试：扩展 `apps/desktop-ui/test/mechanical-rollback-bar.test.ts`，覆盖
  `rollbackBarMoveCommand` 的所有目标/边界/非法输入/不修改、`rollbackBarTargetAfter`
  的行中心/非法行矩形、菜单项/禁用/onRun、Arrow 与拖动/菜单共用 helper、
  pointer capture/阈值/松开才提交/取消清理、右键 shared `ContextMenu`、
  data 属性/真实矩形/过滤截断保护、无新命令/IPC/存储、CSS 作用域/无品牌/外部资源、
  i18n key 一致性、文件 ≤1000 行。

## 3. 验证状态（本 lane）

按任务要求**未运行任何测试或构建命令**，未使用系统截图工具：

- `node --test test/mechanical-rollback-bar.test.ts`：**NOT RUN**
- `node --test test/mechanical-tree-filter.test.ts test/mechanical-manager-chrome.test.ts test/feature-tree-menu.test.ts test/mechanical-tray-resize.test.ts test/mechanical-property-manager.test.ts`：**NOT RUN**
- `(cd apps/desktop-ui && npm test)`（tsc + 前端测试）：**NOT RUN**
- `python3 scripts/check-i18n.py`：**NOT RUN**
- `python3 scripts/check-file-size.py`：**NOT RUN**
- 真实宿主/WebView 指针拖动、pointer capture、右键菜单焦点与视觉：**NOT RUN / NOT VERIFIED**

## 4. 主控最小验证命令

```bash
(cd apps/desktop-ui && node --test test/mechanical-rollback-bar.test.ts test/mechanical-tree-filter.test.ts test/mechanical-manager-chrome.test.ts test/feature-tree-menu.test.ts test/mechanical-tray-resize.test.ts test/mechanical-property-manager.test.ts)
(cd apps/desktop-ui && npm test)
python3 scripts/check-i18n.py
python3 scripts/check-file-size.py
```

## 5. 未验证点与保守边界

- 真实浏览器/WebView 中 pointer capture、`onLostPointerCapture` 与 `releasePointerCapture`
  的时序、拖动阈值手感、行矩形与目标线视觉未实测；仅源码契约覆盖。
- 行中心插入规则在 feature 行高度不等、滚动容器部分可见、树被过滤/截断或可见 feature
  与完整列表不一致时全部保守拒绝（返回 `null`/不渲染回滚条），不会猜测位置或发送命令。
- 菜单打开时由 shared `ContextMenu` 捕获键盘；菜单关闭后的焦点返回沿用共享组件回调，
  本 lane 未改变共享菜单的焦点策略。
- 多 target / 非严格递增 order / schema_only 混排等边界继续按既有保守策略不显示回滚条。
- 其它平台运行时与真实 GPU 渲染 **NOT VERIFIED**。
