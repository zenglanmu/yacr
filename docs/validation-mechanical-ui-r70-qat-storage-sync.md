# 机械设计域 UI 第 70 轮：Quick Access Toolbar 位置的跨窗口 storage 同步

本轮让多个同源窗口对既有 QAT 位置偏好（`yacr.mechanical.qatLocation`）的
`localStorage` 变更同步，模式与第 67 轮 Context Toolbar、第 62 轮 CommandManager
浮动偏好的跨窗口同步一致：沿用 `qat-location-store.ts` 的单一 versioned key 与既有
`hydrateQatLocation()` 入口，不新增存储、命令、IPC、i18n key、样式或
keydown/pointer/resize 监听；Rust/Corner 未改。

## 1. 改动的文件

| 文件 | 内容 |
|---|---|
| `apps/desktop-ui/src/domains/ui/QatLocationStorageSync.tsx` | 新增；始终挂载的渲染空组件，`useEffect(..., [])` 中只注册一个 mounted-only `window.addEventListener('storage', onStorage)`：仅当 `event.key === QAT_LOCATION_STORAGE_KEY`（从 store 导入的既有常量）或 `event.key === null`（clear）时调用既有 `hydrateQatLocation()` 重新读取并发布；不写回、不轮询、不触发 setter/Reset 或任何命令；清理中 `window.removeEventListener('storage', onStorage)`；不按 QAT 可见性、位置、域、viewer、ribbon 或文档状态门控；未新增 keydown/pointer/resize 监听；未重复 key 字面量 |
| `apps/desktop-ui/src/components/Workspace.tsx` | 在始终渲染的 Workspace 中无条件挂载一次 `<QatLocationStorageSync />`（与既有 `<ContextToolbarStorageSync />` 并列，渲染为空，不改变布局/分区）；挂载点位于所有 QAT 可见性/位置/域/viewer 门控之外，因此 QAT 隐藏（`toolbarVisible=false`）或位于标题行 / CommandManager 任一宿主时同步组件仍挂载；Workspace 自身不新增 window 监听；既有 Context Toolbar 同步挂载与行为保留 |
| `apps/desktop-ui/src/domains/ui/qat-location-store.ts` | 未改（键、写入格式、hydration 不写回语义沿既有实现；store 自身仍无 window/storage 监听） |
| `apps/desktop-ui/test/qat-location-storage-sync.test.ts` | 新增：直接导入 store 验证另一窗口写入后 `hydrateQatLocation()` 只在真实变化时发布一次并更新快照、无关 key 不影响快照且不被改写、不写回/不额外 remove；清空（空存储）回默认 `menuBar` 且不写回；位置变化后标题行与 CommandManager 的既有判定互斥切换；源码契约验证组件导入既有 key 常量/hydration 入口而不重复字面量、handler 仅匹配本 key 或 `null`、mounted-only 空依赖、注册/清理成对、不按可见性/位置/域/viewer 等门控、不触发 setter/Reset、无轮询/命令/IPC；window 总监听数 1（add/remove 各 1，仅 storage），无 key/pointer/resize/document 监听；Workspace 仅挂载一次且无三元/与门控、自身 window 监听 0，既有 Context Toolbar 同步与其它常驻 chrome 保留；QuickAccessToolbar/TitleBar 无监听，DomainRibbonBand 保持既有 5 个 window 监听且不拥有 QAT 位置同步，Customize 对话框无 storage 监听；store 仍为唯一 key 所有者且无监听；无新命令/IPC/i18n/CSS；文件 ≤1000 行 |
| `apps/desktop-ui/test/qat-location.test.ts` | 更新旧“无新 window 监听 / 仅 store 拥有 key”断言为真实新语义：QAT/TitleBar 仍无监听、band 仍恰有 5 个既有监听，新增常驻同步组件持有唯一 storage 监听并复用 key 常量、Workspace 单次挂载同步且自身无监听；保留全部位置判定、回退、TitleBar/band 按位置渲染、QAT 项顺序/分组/canCommand/自定义菜单、Toolbars radio、Reset、i18n、CSS、≤1000 行断言 |
| `apps/desktop-ui/test/qat-location-persist.test.ts` | 更新旧“无 storage event 断言”为真实新语义：store 自身仍无 React/DOM/window/storage 监听，常驻同步组件持有唯一 storage 监听并复用 key 常量、Workspace 单次挂载；持久化/解析/hydrate/reset/失败路径断言全部保留；文件大小清单纳入新组件与 Workspace |
| `docs/validation-mechanical-ui-r70-qat-storage-sync.md` | 本文件 |

未改：Rust、Corner、i18n key/catalog、CSS、命令词表、`TitleBar.tsx`、`DomainRibbonBand.tsx`、
`CommandManagerCustomizeDialog.tsx`、`QuickAccessToolbar.tsx`、`qat-location-store.ts` 行为；
QAT 位置的既有命令/自定义/复位断言全部保留。

## 2. 行为变化

- 同源另一窗口写入或清除 `yacr.mechanical.qatLocation` 时，本窗口 Workspace 中常驻的
  `QatLocationStorageSync` 收到 `storage` 事件；其 `onStorage` 只在事件 key 为该常量或
  `null`（`localStorage.clear()`）时调用 `hydrateQatLocation()`，从现有 localStorage 键
  重新读取并发布快照。无关 key 的事件直接忽略。
- `hydrateQatLocation()` 的既有语义保证：只有真实位置变化才通知订阅者；缺失、非法、
  版本不符等回落到默认 `menuBar`；从不写回、不删除；因此 storage 同步不会反向写入
  localStorage，也不会因重复事件产生冗余发布。
- `TitleBar`（菜单/标题行宿主）与 `DomainRibbonBand`（机械 CommandManager 宿主）均通过
  既有 `subscribeQatLocation` / `qatLocationSnapshot` 订阅接收新快照；位置变化后原有
  `qatShownInCommandManager` / `qatShownInTitleBar` 回退规则不变（其它 profile、禁用
  CommandManager、隐藏 ribbon、viewer 回退标题行）。
- 同步组件在 Workspace 挂载期间常驻（空依赖 `[]`），与 QAT 是否显示（`toolbarVisible`）、
  当前位于标题行还是 CommandManager、rendered domain、viewer、ribbon、文档状态均无关；
  卸载时移除监听；无轮询。
- 既有持久化、Reset、QAT 命令/自定义/复位、i18n、CSS 与 Context Toolbar 行为全部保留。

## 3. 主控最小验证命令（本轮未运行，NOT RUN）

```bash
(cd apps/desktop-ui && node --test test/qat-location-storage-sync.test.ts test/qat-location.test.ts test/qat-location-persist.test.ts test/qat-customize.test.ts test/mechanical-topbar.test.ts test/chrome-interface.test.ts test/infocenter.test.ts test/commandmanager-commands-tab.test.ts test/mechanical-commandmanager-customize.test.ts test/context-toolbar-preference.test.ts test/context-toolbar-storage-sync.test.ts)
(cd apps/desktop-ui && npm test)
(cd apps/desktop-ui && npm run build)
python3 scripts/check-i18n.py
python3 scripts/check-file-size.py
```

## 4. 未验证点

- **NOT RUN**：上述 node 测试、`npm test`（tsc + 全部前端测试）、`npm run build`、
  `check-i18n.py`、`check-file-size.py` 本轮均未执行（本轮约束禁止运行测试/构建命令）。
- 未运行浏览器/宿主；真实 WebView 中两个窗口之间 `storage` 事件的实际派发、
  `event.key === null` 的 clear 事件、跨窗口位置同步后 TitleBar / DomainRibbonBand 的
  运行时重新渲染、QAT 隐藏或位于任一宿主时的实际表现均 **NOT VERIFIED**。Node 测试直接
  导入 store 验证 hydration 语义，React 接线由源码契约覆盖（Node 测试无 JSX loader）。
- `storage` 事件是浏览器同源窗口机制；Tauri/WebView 多窗口是否共享同一 localStorage 并
  派发该事件、各载体（Windows/macOS/Android/Web）的实际行为 **NOT VERIFIED**。
- 监听只在 Workspace 挂载期间存在；若 Workspace 被卸下则无监听，重新挂载后只由既有
  hydration 读取当前存储，该时序未做运行时验证（当前壳始终渲染 Workspace）。
- QAT 位置变化后的 `toolbarVisible`/CommandManager 禁用/ribbon 隐藏/viewer 回退及既有
  命令、自定义、复位路径本轮未做运行时回归；仅保留并更新源码契约断言。
