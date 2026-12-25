# 机械设计域 UI 复刻第 62 轮：浮动 CommandManager 偏好的多窗口 storage 同步

本轮只让多个同源窗口对既有 `yacr.mechanical.ribbonFloat` 偏好的 localStorage
变更同步。沿用现有 `ribbon-float-store.ts` 的单一 versioned key 与
`hydrateRibbonFloat()` 入口；不新增存储、命令、IPC、i18n key、样式或 window
keydown/pointer/resize 监听，不改 store 的写入格式/键，Rust/Corner 未改。

## 1. 改动的文件

| 文件 | 内容 |
|---|---|
| `apps/desktop-ui/src/domains/ui/DomainRibbonBand.tsx` | 新增 mounted-only `useEffect(..., [])`：`window.addEventListener('storage', onStorage)`，仅当 `event.key === RIBBON_FLOAT_STORAGE_KEY`（从 store 导入的既有常量）或 `event.key === null`（clear）时调用既有 `hydrateRibbonFloat()` 重新读取并发布；不写回、不轮询、不触发 `toggleRibbonFloat`/`setRibbonFloatLock` 或任何命令；`window.removeEventListener` 在清理中移除。未新增 window keydown/pointer/resize 监听（现为 chord keydown 1 + resize 1 + storage 1，共 3 个 add/remove）；既有 chord/resize/初始 clamp/float handle 行为保持不变 |
| `apps/desktop-ui/src/domains/ui/ribbon-float-store.ts` | 未改（键、写入格式、hydration 不写回语义均沿用现有实现） |
| `apps/desktop-ui/test/commandmanager-float-storage-sync.test.ts` | 新增：直接导入 store 验证另一窗口写入后 `hydrateRibbonFloat()` 只在真实变化时发布一次、无关 key 不影响快照且不被改写、不写回/不额外 remove；清空（空存储）回 docked 默认且不写回；源码契约验证 band 导入既有 key 常量/hydration 入口而不重复字面量、handler 仅匹配本 key 或 `null`、helper 调用在监听注册前、mounted-only 空依赖、注册/清理成对、不触发 toggle/lock/position/reset、无轮询/命令/IPC；window 总监听数 3 且 keydown 1、resize 1、storage 1，handle 的 keydown 仍是本元素 `onKeyDown` 而非 window；无新命令/IPC/storage key/i18n/CSS；文件 ≤1000 行 |
| `apps/desktop-ui/test/commandmanager-float.test.ts` | 更新 band 源码契约的 window add 计数 2→3（chord/resize/storage），新增 storage add 1 断言；其余既有断言保留 |
| `apps/desktop-ui/test/commandmanager-float-keyboard.test.ts` | 更新 window add/remove 计数 2→3，新增 storage add 1 断言，注释/描述同步；resize 仍仅 `floating && !locked` 等既有断言保留 |
| `apps/desktop-ui/test/commandmanager-float-initial-clamp.test.ts` | 更新 window add/remove 计数 2→3，新增 storage add 1 断言，测试标题同步；初始 clamp 仍仅 `floating && documentOpen` 等既有断言保留 |
| `docs/validation-mechanical-ui-r62-storage-sync.md` | 本文件 |

未改：`ribbon-float-drag.ts`、`ribbon-tab-float.ts`、`commandmanager-float.css`、
i18n 目录、其它 store、Rust/Corner、旧测试的其它断言。

## 2. 行为变化

- 同源另一窗口写入或清除 `yacr.mechanical.ribbonFloat` 时，浏览器在本窗口触发
  `storage` 事件；本窗口 band 的 `onStorage` 只在事件 key 为该常量或 `null`
  （`localStorage.clear()`）时调用 `hydrateRibbonFloat()`，从现有 localStorage
  键重新读取并发布快照。无关 key 的事件直接忽略。
- `hydrateRibbonFloat()` 的既有语义保证：只有真实状态变化才通知订阅者；缺失、
  非法、版本不符等回落到 docked 默认；从不写回、不删除；因此 storage 同步不会
  反向写入 localStorage，也不会因重复事件产生冗余发布。
- 同步不调用 toggle/set/lock/position/reset 等 store 写入口，不触发任何浮动/停靠
  或锁定动作，不发送命令/IPC。
- 监听在 band 挂载期间常驻（空依赖 `[]`），与 floating/locked 无关，卸载时移除；
  无轮询。既有 `storage` 事件不会使初始 clamp 或 resize 监听重新注册；初始
  clamp 仍只在 `floating && shell.documentOpen` 且尺寸可测量时运行，resize 仍只在
  `floating && !locked` 时注册。
- 既有拖拽、键盘移动、锁定、持久化、停靠、右键六 section 菜单、浮动/停靠行、
  i18n、CSS 行为全部保留。

## 3. 主控最小验证命令（本轮未运行，NOT RUN）

```bash
(cd apps/desktop-ui && node --test test/commandmanager-float-storage-sync.test.ts test/commandmanager-float.test.ts test/commandmanager-float-persist.test.ts test/commandmanager-float-keyboard.test.ts test/commandmanager-float-initial-clamp.test.ts)
(cd apps/desktop-ui && npm test)
(cd apps/desktop-ui && npm run build)
python3 scripts/check-file-size.py
python3 scripts/check-i18n.py
```

## 4. 未验证点

- **NOT RUN**：上述 node 测试、`npm test`（tsc + 全部前端测试）、`npm run build`、
  `check-file-size.py`、`check-i18n.py` 本轮均未执行（本轮约束禁止运行测试/构建命令）。
- 未运行浏览器/宿主；真实 WebView 中两个窗口之间 `storage` 事件的实际派发、
  `event.key === null` 的 clear 事件、跨窗口锁定/浮动/位置同步的运行时表现
  NOT VERIFIED。Node 测试直接导入 store 验证 hydration 语义，React 接线由源码契约
  覆盖（Node 测试无 JSX loader）。
- `storage` 事件是浏览器同源窗口机制；Tauri/WebView 多窗口是否共享同一
  localStorage 并派发该事件、各载体（Windows/macOS/Android/Web）的实际行为
  NOT VERIFIED。
- 同步后浮动位置若落在当前视口外，仍由既有初始 clamp / resize clamp 在各自
  条件下处理；本轮未新增 storage 事件后的额外夹取逻辑。storage 事件到达时 band
  未挂载（如其它域/隐藏状态）则不会注册监听，重新挂载后由初始 hydration/clamp
  读取；该时序未做运行时验证。

