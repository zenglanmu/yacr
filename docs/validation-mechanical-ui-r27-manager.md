# 机械设计域 UI 复刻第 27 轮验收 — Manager Pane 页签自定义（2026-12-25）

本轮落地左侧 **Manager Pane** 的页签显示/隐藏：四个真实主管理器页签的数据源、
会话可见性 store、页签右键 `自定义…` 菜单与 `自定义管理器窗格选项卡` 对话框。
参考图：`docs/reference/solidworks-2026/manager-pane-customize-tabs.png`；参考正文：
`docs/solidworks-2026-ui-reference.md` §Manager Pane 页签（`c_management_panel.htm`
的 right-click tab → Customize 流程）。本构建只有四个真实主管理器，**没有
DimXpertManager，也不伪造第 5 项**。

## 1. 实现提交

| 提交 | 内容 |
|---|---|
| `64ee97a93` | `feat(mechanical): customize manager pane tabs` — 新增 `manager-tabs.ts`（4 个真实主管理器描述符 + 单选 `Customize…` 菜单模型）、`manager-tabs-store.ts`（会话 hidden set、至少保留 1 个可见、隐藏 active 时经 manager-store 切到首可见 primary）、`ManagerPaneTabsDialog.tsx` 与 `mechanical-manager-pane-tabs.css`；`DomainTray.tsx` 用共享数据渲染 primaryManagers、过滤不可见项、主管理器页签右键打开 shared `ContextMenu`（仅“自定义…”）、对话框打开/关闭与焦点恢复；i18n 仅新增 `mechanical.manager.customize` / `mechanical.manager.customize_tabs` |
| 本文件 | 验证记录（与实现分开提交） |

未改动 Rust 代码、TaskPane、ConfirmationCorner；未创建新 CAD 命令、IPC、storage 或文档写入路径。

## 2. 行为

- **数据**：`MECHANICAL_MANAGER_TABS` 顺序为
  `mechanical.tree`（`mechanical.manager.feature` / `view`）→
  `mechanical.properties`（`mechanical.manager.property` / `properties`）→
  `mechanical.configurations`（`mechanical.manager.configuration` / `layers`）→
  `mechanical.display`（`mechanical.manager.display` / `palette`）。
  数组与每项均 `Object.freeze`。
- **可见性**：默认全部可见；`setManagerTabVisible(id, visible)` 仅在状态变化时
  发布新的不可变冻结快照并通知订阅者；未知 id、重复状态和隐藏最后一个可见项均
  返回 `false` 且不发布。`toggleManagerTab` 复用同一守卫。`resetManagerTabs`
  恢复默认快照。
- **active 切换**：隐藏当前 active 的 primary manager 时，在发布 hidden set 后调用
  `setMechanicalManager(首个可见 primary)`；active 是 secondary（mates/drawing）
  时不被抢占。
- **DomainTray**：`primaryManagers` 来自 `visibleManagerTabs(hiddenManagerTabs)`；
  `activeId` 若指向不可见 primary 则回退首可见 primary。主管理器页签右键只打开
  shared `ContextMenu` 的单行“自定义…”（`icon: 'settings'`、`command: null`、
  `enabled: true`），点击后关闭菜单并打开对话框；打开 More 会关闭页签菜单，右键页签
  会关闭 More。Escape/Tab 关闭菜单时焦点回到触发页签；对话框自身记录并恢复
  opener 焦点。secondary 页签、More、drawing 页签、Instructor 区、宽度与 resize
  separator 保留。
- **对话框**：`role="dialog"`、`aria-modal="true"`、标题 key
  `mechanical.manager.customize_tabs`、头部 close（`layers.close`）IconButton、
  Escape 捕获关闭、backdrop 直接按下关闭、挂载聚焦/卸载恢复。4 个复选框直接读写
  可见性 store（勾选=显示）；仅剩 1 个可见时该项 checkbox `disabled`，同时
  store 仍作最终守卫。修改即时反映到左侧 manager strip，不写文档、不持久化。

## 3. 测试覆盖（本lane未执行）

新增 `apps/desktop-ui/test/mechanical-manager-pane-tabs.test.ts`（纯模块直接
导入 + 源码/样式契约）：

- 4 个页签的 id/顺序/labelKey/icon、冻结、无 DimXpertManager、`visibleManagerTabs`
  过滤与未知 id；
- 右键菜单单行 Customize 项（id/key/command null/enabled/icon/非 checked/非 pending）；
- store 默认/发布/不可变/重复与未知 id no-op、toggle、active 隐藏切换（含 secondary
  保持）、最后一个可见项拒绝、reset；
- DomainTray 渲染可见 primary、ContextMenu/Customize 接线、焦点恢复、More 互斥、
  active fallback、secondary/More/drawing/instructor/splitter 保留、无新命令/IPC；
- 对话框 4 行映射、勾选/禁用最后项、关闭/Escape/backdrop/焦点、无新命令/IPC/
  storage、无中文硬编码；
- 双目录 i18n 新 key 与四个 labelKey；CSS 机械域作用域/控件状态；文件 ≤1000 行。

更新：

- `mechanical-manager-chrome.test.ts`：primary 断言改读 `manager-tabs.ts` 数据，
  保留 secondary/More/aria/store/Escape/outside/active-secondary 断言；
- `mechanical-display-manager.test.ts`：DisplayManager 描述符改读数据模块，保留
  tray/slot/body/activeId 接线与全部画面断言；
- `mechanical-domain.test.ts`：新增 4 个页签与真实 tray panel 的对应断言；
- `mechanical-tree-filter.test.ts`：manager tab 可达性断言改按数据模块（primary）
  与 `DomainTray`（secondary）分别检查。

**NOT RUN（本lane按分工不执行任何测试/构建命令）**：以上测试、`tsc`、前端构建、
`check-i18n.py`、`check-file-size.py` 均未在本lane运行。主控可执行的最小集合：

```bash
(cd apps/desktop-ui && npx tsc --noEmit)
(cd apps/desktop-ui && node --test test/mechanical-manager-pane-tabs.test.ts test/mechanical-manager-chrome.test.ts test/mechanical-display-manager.test.ts test/mechanical-domain.test.ts test/mechanical-tree-filter.test.ts test/mechanical-tray-resize.test.ts test/mechanical-property-manager.test.ts)
python3 scripts/check-i18n.py
python3 scripts/check-file-size.py
```

若改动还需视觉证据，应在完成前端构建后由主控走现有截图基础设施；本lane未运行
截图或任何浏览器/宿主探针。

## 4. 未验证点 / 边界

- **NOT RUN**：所有 node 测试、`tsc`、Vite 构建、i18n/file-size 门禁。
- **NOT VERIFIED**：真实宿主的 DOM/焦点流程、右键菜单定位与 Escape 关闭、对话框
  视觉布局与 checkbox 禁用样式、隐藏页签后的 tray 宽度/布局、真实 WebKit/Linux
  运行与截图。以上目前仅有纯数据/store 行为代码与源码级契约测试。
- 其它平台（Windows/macOS/Android/Web 只读查看器）未验证；本轮无 Rust 改动。
- 未 push；工作树内仅本分支改动。
