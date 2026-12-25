# 机械设计域 UI 复刻第 34 轮：Task Pane 固定状态持久化与新文档自动折叠（2026-12-25）

本轮延续 r33 的 pin/unpin 语义：

- 固定状态跨重启持久化（`taskpane-pin-store.ts`）；
- 未固定时打开新文档（`shell.status.documentLabel` 变化）自动折叠 Task Pane；
- 保留 r33 的 pin 按钮/ARIA、未固定点击画布自动折叠、26px rail、抽屉宽度、
  默认页签、文件夹/拖动/自定义/View/rail 等既有行为，不新增命令、IPC、i18n
  或其它持久化 key。

**状态存储（`taskpane-pin-store.ts`，单一 versioned localStorage key）**：

- key `yacr.mechanical.taskPanePinned`，payload `{ "version": 1, "pinned": <boolean> }`；
  默认 `pinned = true`
- 安全 hydrate（模块加载时调用 `hydrateTaskPanePin()`）：无 storage、private mode /
  storage 读取抛错、坏 JSON、错 version、`pinned` 非布尔全部回退 `true`；存储缺失或被
  阻断时内存态仍可 set/toggle，不抛错
- `setPinned`/`togglePinned` 仅在真实变化时写入该 key；重复值/同值 set 是 no-op，
  不写 storage、不通知订阅者；`resetTaskPanePinState()` 只删除该 key 并恢复
  `pinned=true`（测试/reset 入口）
- 所有 storage 访问包在 `try/catch` 内，且只通过 `TASK_PANE_PIN_STORAGE_KEY`
  常量访问，不调用 `clear()`/`key()` 触碰其它条目
- 保留 `TaskPanePinSnapshot { pinned }`、`taskPanePinSnapshot`、
  `subscribeTaskPanePin`、`setPinned`、`togglePinned`、`resetTaskPanePinState` 名称与
  session 快照/订阅形状；仍不可变、冻结快照

**新文档自动折叠（`taskpane-autocollapse.ts` + 组件 effect）**：

- 新增纯分类器 `shouldAutoCollapseTaskPaneForDocument(previous, current, visible,
  collapsed, pinned)`：仅当可见、未折叠、未固定，且前后 documentLabel 都是非空
  字符串且不相等时返回 `true`
- 初次挂载（prev 为 null）、文档标签缺失（任一侧 null/空串）、`pinned=true`、已折叠、
  不可见时均不触发
- 组件用 `previousDocumentLabel` ref 记住上次标签；隐藏/固定/折叠期间的标签变化也
  记录，之后不会补折叠；重渲染相同标签是 no-op，卸载重挂以“首次观察”开始
- 命中后复用既有 `setCollapsed(true)` 过渡（折叠 rail、清空 drawer、关闭已开内容），
  不触碰菜单/Customize 对话框/其它 store；钉住状态在折叠/展开间保留
- 组件只读取 `shell.status?.documentLabel`，不自行访问 storage

**组件（`MechanicalTaskPane.tsx`）**：

- 在既有 pin 订阅、默认页签 effect、画布自动折叠 effect 之后新增 documentLabel
  effect（依赖 `[documentLabel, visible, collapsed, pinned]`），位于 early-return
  gate 之前；全组件直接 `setCollapsed` 仅两处：画布按压与新文档变化，均为
  `setCollapsed(true)`，从不直接展开
- pin 按钮、`aria-pressed`、`title`/`aria-label`、26px rail、抽屉宽度/默认页签/
  拖动/自定义等既有断言保持不变

## 1. 本轮改动

| 文件 | 内容 |
|---|---|
| `apps/desktop-ui/src/domains/mechanical/taskpane-pin-store.ts` | 单一 versioned key 持久化、安全 hydrate、重复不写、reset 清键、try/catch；保留 snapshot/subscribe 形状 |
| `apps/desktop-ui/src/domains/mechanical/taskpane-autocollapse.ts` | 新增 `shouldAutoCollapseTaskPaneForDocument` 纯分类器 |
| `apps/desktop-ui/src/domains/mechanical/MechanicalTaskPane.tsx` | 增加 previous document ref + 新文档自动折叠 effect；更新头注释 |
| `apps/desktop-ui/test/mechanical-taskpane-pin-persist.test.ts` | 新增：持久化写入/重复不写、重启 hydrate、reset 只清此 key、坏数据/错 version/非布尔回退、无/抛错/属性抛错 storage、新文档折叠分类（首次/缺失/pinned/折叠/隐藏/相同）、组件接线与无 IPC/无自带 storage |
| `apps/desktop-ui/test/mechanical-taskpane-pin.test.ts` | pin store 约束改为“单一 versioned key、无其它 storage/IPC/命令/React”；setCollapsed 计数更新为两条自动折叠路径 |
| `apps/desktop-ui/test/mechanical-taskpane.test.ts` / `mechanical-taskpane-toggle.test.ts` | 同步直接 `setCollapsed` 计数断言（1 → 2），其它断言未放宽 |

## 2. 主控最小验证命令（本 lane 未运行）

```text
(cd apps/desktop-ui && node --test test/mechanical-taskpane-pin.test.ts \
  test/mechanical-taskpane-pin-persist.test.ts \
  test/mechanical-taskpane.test.ts \
  test/mechanical-taskpane-default.test.ts \
  test/mechanical-taskpane-customize.test.ts \
  test/mechanical-taskpane-toggle.test.ts \
  test/mechanical-taskpane-rail-drag.test.ts \
  test/mechanical-taskpane-resize.test.ts)
(cd apps/desktop-ui && npx tsc --noEmit)
python3 scripts/check-i18n.py
python3 scripts/check-file-size.py
```

## 3. 证据边界

- 按本轮分工要求，本 lane **没有运行任何测试、类型检查或构建命令**，也未使用
  系统截图工具；上述命令、`tsc`、打包与真实宿主渲染均为 **NOT RUN / NOT VERIFIED**。
- 未在真实 WebView 中验证持久化跨重启（localStorage 写入、重新加载恢复）、
  私密模式阻断、真实宿主 `documentLabel` 在 New/Open/关闭/保存等各操作中的
  变化时序，以及新文档折叠与原生 CAD 事件、菜单/对话框的并发表现：**NOT VERIFIED**。
- 本轮未新增浮动 Task Pane/拖动标题栏；Windows、macOS、Android、Web 载体运行时：
  **NOT VERIFIED**。
