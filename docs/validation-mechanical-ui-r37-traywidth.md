# 机械设计域左侧 Manager 宽度跨重启持久化（第 37 轮）

本轮把既有机械左侧 Manager 的拖动/键盘宽度（默认 286、范围 220–520、步进 16）从
组件内 mount-local 状态改为 chrome-local 持久化：重启后仍以保存的宽度打开，工具栏/隐藏/
分隔条拖动/键盘/Menu/DisplayManager 等既有行为不变。范围限定在机械 left manager；
不改 Rust、FilterPersist、Corner、IPC、命令路由器、文档、i18n key 或 CSS。

## 1. 存储键与形状

- **唯一 localStorage 键**：`yacr.mechanical.managerWidth`（`MANAGER_WIDTH_STORAGE_KEY`）。
- **版本化 JSON**：`{"version":1,"width":402}`，`version` 固定为 `1`
  （`MANAGER_WIDTH_STORAGE_VERSION`）。
- 读写只经 `manager-width-store.ts`；`DomainTray` 不直接接触 storage 或该键，不新增
  sessionStorage/indexedDB、IPC、CAD 命令、`@tauri-apps` 调用、i18n 或样式表。
- 该键与既有 `yacr.mechanical.managerActive`、`yacr.mechanical.managerPaneTabs` 相互独立，
  不混写。

## 2. 语义与边界

- **默认**：`TRAY_WIDTH_DEFAULT` = 286；快照形状 `{ readonly width: number }`，
  `managerWidthSnapshot` / `subscribeManagerWidth` / `setManagerWidth` /
  `resetManagerWidth` 为模块导出契约。
- **hydrate**：模块首次读取快照/订阅/set 时懒加载一次。缺失键、坏 JSON、非对象、
  版本不符、`width` 缺失/非数值、非有限值、超过 4096 字符的负载都回退默认 286。
  **有限但越界的存储值按共享 `clampTrayWidth` clamp**（如 0/100 → 220、9999 → 520，
  小数四舍五入），与指针/键盘路径使用同一规则，保证任何存储内容都不能把布局带出 220–520。
  hydrate 不写回存储，也不清键。
- **写入时机**：`setManagerWidth(width)` 先经 `clampTrayWidth`（非有限 → 默认 286），
  只有与当前快照真正不同才发布冻结快照、写唯一键并通知订阅者；重复值、clamp 后无变化
  都是无写入/无通知的 no-op。
- **pointer/键盘**：从 hydrate 后的宽度开始；pointer move 以 pointer-down 捕获的
  `startWidth` 加 delta 经 `resizeTrayWidth` 后写 store；ArrowLeft/ArrowRight 以 16px
  `stepTrayWidth` 写 store；Home/End 写 clamp 到 220/520。pointer capture、分隔条
  `aria-valuemin/max/now`、aside 的 `width/flexBasis` 保持不变，`aria-valuenow` 与
  inline width 来自 store 快照。
- **重启**：同一存储再次 hydrate 后回到已保存宽度；不触发额外写入。
- **reset**：`resetManagerWidth()` 先 `removeItem` 清键，再恢复默认 286；只有宽度真正
  变化时才通知监听者；键中残留的旧版本/坏数据/默认值在默认态 reset 时也会被清掉。
- **损坏存储安全**：`localStorage` 属性访问抛错（private mode）、`getItem`/`setItem`/
  `removeItem` 抛错（quota/拒绝）均被 try/catch 吞掉；内存态仍可拖动/按键/重置，不崩溃。
- **不可变快照**：真实变化生成新的冻结快照，旧快照不被修改。
- **测试 seam**：`setManagerWidthStorageForTests(null | undefined | fake)` 注入/禁用/
  恢复宿主存储；`reloadManagerWidthForTests()` 模拟新一次启动的 hydrate（不通知）。
- **tray-resize.ts 纯算术**：常量 286/220/520/16 与 `clampTrayWidth`/`resizeTrayWidth`/
  `stepTrayWidth` 的既有契约与测试保持不变；该模块仍无 DOM/storage/IPC。

## 3. 改动文件

- `apps/desktop-ui/src/domains/mechanical/manager-width-store.ts`：新增。单一 versioned 键、
  安全 hydrate（有限越界 clamp、非有限/坏数据默认 286）、set 变更写存储、reset 清键、
  try/catch、测试注入/重载 seam。
- `apps/desktop-ui/src/domains/ui/DomainTray.tsx`：`trayWidth` 由 mount-local `useState`
  改为 `useSyncExternalStore(subscribeManagerWidth, () => managerWidthSnapshot().width, ...)`
  （在早退分支之前，hook 顺序稳定）；pointer move/键盘 Step/Home/End 改为经
  `setManagerWidth` 写入；移除不再使用的 `TRAY_WIDTH_DEFAULT` 导入；保留既有的
  pointer capture、clamp、隐藏/domain/分隔条/拖动/Menu/DisplayManager 路径与样式。
- `apps/desktop-ui/test/mechanical-tray-resize.test.ts`：更新组件源码断言（trayWidth 来自
  store 快照、pointer/key 写 store、无本地 `setTrayWidth`），并新增“持久化宽度经 store
  快照进入 aria-valuenow/inline width”的断言；保留全部既有范围/纯算术/pointer capture/
  无 window listener/DOM 测量/无 IPC/i18n/CSS/行数断言。
- `apps/desktop-ui/test/manager-width-store.test.ts`：新增。覆盖默认 286、hydrate 有效与
  越界 clamp/小数取整、set 唯一键载荷 `{version,width}`、重复/无变化不写、非有限 set 回落、
  重启再 hydrate、坏 JSON/错版本/非数值/非有限/超长回退 286、无 storage 与抛错 storage
  （含 localStorage getter 抛错）、reset 清键/默认态清残留/重启、仅一个 key 与无其它
  storage 调用、源码无 IPC/命令/React/DOM/CSS/i18n、tray 导入契约、文件行数上限。
- 本文件。

## 4. 保留的既有断言

未放宽既有套件：

- `mechanical-tray-resize.test.ts`：286/220/520/16 常量、`clampTrayWidth`/`resizeTrayWidth`/
  `stepTrayWidth` 边界与不可变性、pointer capture（down/move/up/cancel/lost）、键盘
  Arrow/Home/End 与 4 次 preventDefault、无 `window.addEventListener` 指针监听、
  handler 不测量 DOM、domain 限定分隔条、机械样式表 scoped、i18n 中性文案、文件 ≤1000。
- `mechanical-manager-active.test.ts` / `mechanical-manager-pane-tabs.test.ts` /
  `mechanical-manager-chrome.test.ts` / `mechanical-manager-drag.test.ts`：tray 不直接碰
  storage/其它键、active/显隐/顺序持久化与回退、Manager 菜单与拖动重排断言保留。

## 5. 验证状态（**NOT RUN**）

按本轮分工要求，**没有运行任何测试或构建命令**，也未使用系统截图工具；以下全部为
**NOT RUN**，需由主控在合入前执行：

```text
(cd apps/desktop-ui && node --test test/mechanical-tray-resize.test.ts)
(cd apps/desktop-ui && node --test test/manager-width-store.test.ts)
(cd apps/desktop-ui && node --test test/mechanical-manager-active.test.ts)
(cd apps/desktop-ui && node --test test/mechanical-manager-pane-tabs.test.ts)
(cd apps/desktop-ui && node --test test/mechanical-manager-chrome.test.ts)
(cd apps/desktop-ui && node --test test/mechanical-manager-drag.test.ts)
(cd apps/desktop-ui && npm test)          # 主控最小门禁（tsc + 全部前端测试）
(cd apps/desktop-ui && npm run build)
```

主控最小测试命令：

```text
(cd apps/desktop-ui && node --test test/mechanical-tray-resize.test.ts test/manager-width-store.test.ts test/mechanical-manager-active.test.ts test/mechanical-manager-pane-tabs.test.ts test/mechanical-manager-chrome.test.ts test/mechanical-manager-drag.test.ts)
```

未验证点：

- 上述 Node 单测、`npm test`、`npm run build`、`check-i18n.py`、`check-file-size.py`
  **NOT RUN**。
- 真实浏览器/WebView 中 `localStorage` 跨重启 hydrate、private mode、quota 行为
  **NOT RUN**；单测只注入内存 fake，并模拟抛错对象/getter。
- 真实 pointer capture/拖动/键盘交互与视觉证据 **NOT RUN**（本轮不使用截图工具）；
  结论仅限源码与合成契约层。
- Windows/macOS/Android/Web 运行时 **NOT VERIFIED**。
- 未改 Rust、FilterPersist、Corner、i18n、CSS，未新增命令/IPC/其它 storage key。
