# 机械设计域 UI 复刻第 31 轮：Task Pane 默认页签（2026-12-25）

本轮按官方 Task Pane 手册的“Default 下点按钮设默认页签”补齐默认页签：
Customize Task Pane Tabs 对话框每行增加真实 **默认** 按钮，选择被保存到既有
Task Pane 页签 key；Task Pane 首次可见且抽屉为空时打开默认内容，从折叠展开且
抽屉为空时再打开一次，用户关闭抽屉后不会在后续渲染中反复重开。

**键与形状**：

- 唯一 key 仍是 `yacr.mechanical.taskPaneTabs`（无新 key）
- 值升到 v3：`{"version":3,"hidden":[...],"order":[...],"defaultId":null|"<content id>"}`
- 写入字段顺序固定为 `version`、`hidden`、`order`、`defaultId`
- `hidden`/`order` 语义与 v2 相同；v1（hidden-only）和 v2（hidden + order）
  仍可 hydrate，二者没有默认页签（`defaultId = null`）

**默认页签规则**：

- `defaultId` 只接受真实 content entry（七个内容页）；`options` action entry、
  未知 id、非字符串或其它无效值在 hydrate/set 时归一化为 `null`，不伪造默认
- 隐藏当前默认内容时，在同一次可见性切换里清空 `defaultId`
- `taskPaneDefaultContent()` 只在默认 id 是真实 content entry 且当前可见时
  返回 content id，否则返回 `null`
- `resetTaskPaneTabsState()` 删除 key 并清空 hidden/order/default
- Task Pane 首次可见挂载、`default content` 可见且无打开内容时打开一次；
  `collapsed → expanded` 且无打开内容时再打开一次；之后普通渲染（包括用户
  关闭抽屉）不再自动打开
- 首屏即 collapsed 时不打开，等用户展开时按展开规则处理；无默认内容时保持
  既有“默认展开、无打开内容”的 session 行为
- 隐藏默认项或清除默认后不打开

**边界**：

- 只读写/删除既有 key，所有 storage 访问在 `try/catch` 内；不触碰
  `sessionStorage`、`indexedDB`、其它 key，不调用 `storage.clear()`/`key()`
- 不新增 CAD 命令、shell action、IPC 或文档属性；默认展示只走既有
  `setOpenContent` session 过渡
- i18n 仅新增 `mechanical.taskpane.default`（zh-CN：`默认`，en：`Default`）；
  对话框 action 行默认按钮禁用，`title` 复用既有
  `options.pending.unavailable` 说明不可用
- 对话框保持 checkbox、最后可见保护、拖拽重排、Escape/背景/关闭按钮与焦点
  归还；默认按钮 `draggable={false}`，其指针按下会阻止行 dragstart，点击不会
  误触拖拽或 checkbox
- 不修改 Rust / HelpSearch / Confirmation Corner / 其它工作树

## 1. 本轮改动

| 文件 | 内容 |
|---|---|
| `apps/desktop-ui/src/domains/mechanical/taskpane-tabs-store.ts` | schema v3、v1/v2 兼容、`defaultId` 校验与持久化、`taskPaneDefaultIdSnapshot()` / `setTaskPaneDefault(id \| null)` / `taskPaneDefaultContent()`、隐藏默认清除、reset/坏数据回退保持 |
| `apps/desktop-ui/src/domains/mechanical/taskpane.ts` | 新增纯决策 `taskPaneDefaultOpenContent`（首见/展开一次性语义、collapsed/无默认/已有内容不打开） |
| `apps/desktop-ui/src/domains/mechanical/TaskPaneTabsDialog.tsx` | 每行真实默认按钮（`aria-pressed`、content 启用、action 禁用并说明）、点击切换/清默认、拖拽防误触 |
| `apps/desktop-ui/src/domains/mechanical/MechanicalTaskPane.tsx` | 首见挂载与折叠→展开时的一次性默认页签打开逻辑，复用既有 UI store |
| `apps/desktop-ui/src/domains/mechanical/mechanical-taskpane-customize.css` | 机械域限定的默认按钮/焦点/pressed/disabled 样式 |
| `crates/cad-ui-core/i18n/zh-CN.json` / `en.json` | 仅新增 `mechanical.taskpane.default` |
| `apps/desktop-ui/test/mechanical-taskpane-default.test.ts` | 新增默认页签契约测试：v3/v1/v2、校验/持久化/重启/reset、隐藏清除、对话框按钮/aria/禁用、组件一次性打开纯决策与源码接线、CSS/i18n/文件大小/无新 IPC/storage |
| `apps/desktop-ui/test/mechanical-taskpane-customize.test.ts` | 更新 v3 写入形状、默认 store 行为、隐藏默认清除、对话框/CSS/标签断言 |
| `apps/desktop-ui/test/mechanical-taskpane.test.ts` | 更新 Task Pane 标签 key 集（加入 default） |
| `apps/desktop-ui/test/mechanical-taskpane-toggle.test.ts` | 补充 View 菜单折叠/展开保持默认偏好、隐藏默认清除断言 |
| `apps/desktop-ui/test/mechanical-taskpane-rail-drag.test.ts` | 更新 v3 持久化形状与标签 key 集，拖拽断言保持 |

## 2. 主控最小验证命令（本 lane 未运行）

```text
(cd apps/desktop-ui && node --test test/mechanical-taskpane-customize.test.ts \
  test/mechanical-taskpane-default.test.ts \
  test/mechanical-taskpane.test.ts \
  test/mechanical-taskpane-toggle.test.ts \
  test/mechanical-taskpane-rail-drag.test.ts)
(cd apps/desktop-ui && npx tsc --noEmit)
python3 scripts/check-i18n.py
python3 scripts/check-file-size.py
```

## 3. 证据边界

- 按本轮分工要求，本 lane **没有运行任何测试、类型检查或构建命令**，也未
  使用系统截图工具；上述命令输出、`tsc`、打包与真实宿主渲染均为
  **NOT RUN / NOT VERIFIED**。
- 未在真实宿主中点击默认按钮验证：选择默认后重开应用仍保留、首次挂载自动
  打开、折叠/展开打开、关闭抽屉后不重开、隐藏默认不打开、action 行按钮禁用；
  这些目前只有 store/纯决策测试与源码契约断言，运行时 **NOT VERIFIED**。
- localStorage 在真实浏览器 private mode / 配额满 / 跨会话行为，以及
  Windows、macOS、Android、Web 载体运行时：**NOT VERIFIED**。
