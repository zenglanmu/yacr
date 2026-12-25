# 机械设计域 UI 第 67 轮：Context Toolbar 偏好的多窗口 storage 同步

本轮只让多个同源窗口对既有 `yacr.mechanical.contextToolbar` 偏好的 localStorage 变更同步，
模式与第 62 轮 CommandManager 浮动偏好的跨窗口同步一致。沿用现有
`context-toolbar-store.ts` 的单一 versioned key 与 `hydrateContextToolbar()` 入口；
不新增存储、命令、IPC、i18n key、样式或 window keydown/pointer/resize 监听，不改 store
的写入格式/键，Rust/Corner 未改。

## 1. 改动的文件

| 文件 | 内容 |
|---|---|
| `apps/desktop-ui/src/domains/mechanical/ContextToolbarStorageSync.tsx` | 新增；始终挂载的渲染空组件，`useEffect(..., [])` 中只注册一个 mounted-only `window.addEventListener('storage', onStorage)`：仅当 `event.key === CONTEXT_TOOLBAR_STORAGE_KEY`（从 store 导入的既有常量）或 `event.key === null`（clear）时调用既有 `hydrateContextToolbar()` 重新读取并发布；不写回、不轮询、不触发 setter/Reset 或任何命令；清理中 `window.removeEventListener('storage', onStorage)`；未新增 keydown/pointer/resize 监听；不订阅 shell/store，不按 selection、FeatureManager 展开、简化界面、域或 viewer 门控；未重复 key 字面量 |
| `apps/desktop-ui/src/components/Workspace.tsx` | 在始终渲染的 Workspace 中无条件挂载一次 `<ContextToolbarStorageSync />`（位于既有机械 chrome 旁，渲染为空，不改变布局/分区）；Workspace 自身不新增 window 监听 |
| `apps/desktop-ui/src/domains/mechanical/context-toolbar-store.ts` | 未改（键、写入格式、hydration 不写回语义均沿用现有实现） |
| `apps/desktop-ui/test/context-toolbar-storage-sync.test.ts` | 新增：直接导入 store 验证另一窗口写入后 `hydrateContextToolbar()` 只在真实变化时发布一次、无关 key 不影响快照且不被改写、不写回/不额外 remove；清空（空存储）回默认且不写回；源码契约验证组件导入既有 key 常量/hydration 入口而不重复字面量、handler 仅匹配本 key 或 `null`、helper 调用在监听注册前、mounted-only 空依赖、注册/清理成对、不按 selection/展开/简化/域门控、不触发 setter/Reset、无轮询/命令/IPC；window 总监听数 1（add/remove 各 1，仅 storage），无 key/pointer/resize/document 监听；Workspace 仅挂载一次且无三元/与门控、自身 window 监听 0；store 仍为唯一 key 所有者；文件 ≤1000 行 |
| `apps/desktop-ui/test/context-toolbar-persist.test.ts` | 新增：另一窗口写入/清除该 key 后 hydration 发布一次、相同状态静默、清除回默认、保留无关 key、不写回/不额外 remove；既有持久化断言全部保留 |
| `apps/desktop-ui/test/context-toolbar-preference.test.ts` | 更新 no-IPC/storage 模块清单，纳入 `ContextToolbarStorageSync` 与 `Workspace`：两者无 localStorage/sessionStorage/indexedDB/fetch/invoke/命令；同步组件复用 key 常量、注册/清理 storage 监听；Workspace 挂载该组件；文件大小清单纳入新组件/Workspace；既有偏好/Quick Configurations/Customize/无新命令 IPC 断言全部保留 |
| `apps/desktop-ui/test/mechanical-selection-quick-configurations.test.ts` | 更新无命令/IPC/storage 检查纳入同步组件；确认同步不读写 `showQuickConfigurations` 本身、不直接读 localStorage、注册/清理 storage 监听；文件大小清单纳入新组件；既有控件/模型断言全部保留 |
| `docs/validation-mechanical-ui-r67-ctx-storage-sync.md` | 本文件 |

未改：`selection-context-toolbar.ts`、`SelectionContextToolbar.tsx`、
`FeatureContextToolbar.tsx`、`SelectionQuickConfigurations.tsx`、`CommandManagerCustomizeDialog.tsx`、
`selection-breadcrumbs.css`、i18n 目录、Rust/Corner、其它 store、旧测试的其它断言。

## 2. 行为变化

- 同源另一窗口写入或清除 `yacr.mechanical.contextToolbar` 时，本窗口 Workspace 中常驻的
  `ContextToolbarStorageSync` 收到 `storage` 事件；其 `onStorage` 只在事件 key 为该常量或
  `null`（`localStorage.clear()`）时调用 `hydrateContextToolbar()`，从现有 localStorage 键
  重新读取并发布快照。无关 key 的事件直接忽略。
- `hydrateContextToolbar()` 的既有语义保证：只有真实状态变化才通知订阅者；缺失、非法、
  版本不符等回落到默认（`true`/`true`）；从不写回、不删除；因此 storage 同步不会反向写入
  localStorage，也不会因重复事件产生冗余发布。
- `SelectionContextToolbar`、`FeatureContextToolbar`、`SelectionQuickConfigurations` 与
  Customize Toolbar 对话框均通过既有 `subscribeContextToolbar` / `contextToolbarSnapshot`
  订阅接收新快照；不修改这些组件行为，不新增 IPC。保留 `showQuickConfigurations`
  隐藏/读取语义与 `showOnSelection`。
- 同步组件在 Workspace 挂载期间常驻（空依赖 `[]`），与 selection、FeatureManager 展开、
  简化界面、域切换、viewer 均无关；卸载时移除监听；无轮询。
- 既有持久化、Reset、QAT、i18n、CSS 与上下文工具栏/快速配置行为全部保留。

## 3. 主控最小验证命令（本轮未运行，NOT RUN）

```bash
(cd apps/desktop-ui && node --test test/context-toolbar-storage-sync.test.ts test/context-toolbar-persist.test.ts test/context-toolbar-preference.test.ts test/mechanical-selection-quick-configurations.test.ts test/selection-context-toolbar.test.ts test/mechanical-commandmanager-customize.test.ts test/commandmanager-commands-tab.test.ts)
(cd apps/desktop-ui && npm test)
(cd apps/desktop-ui && npm run build)
python3 scripts/check-file-size.py
python3 scripts/check-i18n.py
```

## 4. 未验证点

- **NOT RUN**：上述 node 测试、`npm test`（tsc + 全部前端测试）、`npm run build`、
  `check-file-size.py`、`check-i18n.py` 本轮均未执行（本轮约束禁止运行测试/构建命令）。
- 未运行浏览器/宿主；真实 WebView 中两个窗口之间 `storage` 事件的实际派发、
  `event.key === null` 的 clear 事件、跨窗口偏好同步后的 SelectionContextToolbar /
  FeatureContextToolbar / SelectionQuickConfigurations / Customize 对话框运行时表现
  **NOT VERIFIED**。Node 测试直接导入 store 验证 hydration 语义，React 接线由源码契约
  覆盖（Node 测试无 JSX loader）。
- `storage` 事件是浏览器同源窗口机制；Tauri/WebView 多窗口是否共享同一 localStorage 并
  派发该事件、各载体（Windows/macOS/Android/Web）的实际行为 **NOT VERIFIED**。
- 监听只在 Workspace 挂载期间存在；若 Workspace 被卸下则无监听，重新挂载后只由既有
  hydration 读取当前存储，该时序未做运行时验证（当前壳始终渲染 Workspace）。
