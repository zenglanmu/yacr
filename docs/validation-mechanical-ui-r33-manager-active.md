# 机械设计域左侧 Manager 当前 active 页签持久化（第 33 轮）

本轮把机械左侧 Manager 条带的**当前 active 管理器**做成 chrome-local 持久化，使重启后
打开的仍是同一管理器，并与第 28 轮已有的 Manager Pane 页签显隐/顺序持久化保持一致。
范围限定在机械 left manager；不改 Task Pane、Corner、Rust 宿主、IPC、命令路由器、文档、
i18n key 或 CSS。

## 1. 存储键与形状

- **唯一 localStorage 键**：`yacr.mechanical.managerActive`（`MECHANICAL_MANAGER_STORAGE_KEY`）。
- **版本化 JSON**：`{"version":1,"active":"mechanical.properties"}`，
  `version` 固定为 `1`（`MECHANICAL_MANAGER_STORAGE_VERSION`）。
- **允许的 active 集**：四个真实 primary manager（`manager-tabs.ts` 的
  `MECHANICAL_MANAGER_TABS`：`mechanical.tree`、`mechanical.properties`、
  `mechanical.configurations`、`mechanical.display`），加两个真实 secondary
  manager（`mechanical.mates`、`__drawing`）。primary 集合从真实 tab 数据派生，不另抄一份。
- 读写只经 `manager-store.ts`；`DomainTray`、`manager-tabs-store`、`MechanicalDisplayManager`
  不直接接触该键，不新增 sessionStorage/indexedDB，不新增 IPC、CAD 命令或
  `@tauri-apps` 调用。

## 2. 语义与边界

- **默认**：`mechanical.tree`；快照形状仍为 `{ readonly active: string }`，
  `mechanicalManagerSnapshot` / `subscribeMechanicalManager` / `setMechanicalManager`
  名称与导入契约保持不变。
- **hydrate**：模块首次读取快照/订阅/set 时懒加载一次。缺失键、坏 JSON、非对象、版本不符、
  `active` 缺失/非字符串/空串、未知 id（含 `mechanical.appearance`、`mechanical.instructor`
  等非 manager id）、超过 4096 字符的负载都回退默认。hydrate 不写回存储，也不清键。
- **写入时机**：`setMechanicalManager` 只有在 id trim 后非空且与当前 active 真正不同时才
  发布快照、写存储并通知订阅者；空 id、重复设置都是无写入的 no-op。
- **secondary manager**：`mechanical.mates` / `__drawing` 允许持久化；若对应面板当前不可用，
  既有 `DomainTray` 仍回退到首个可见 primary，未改其行为。
- **隐藏 active primary**：`manager-tabs-store` 隐藏当前 active primary 时仍通过
  `setMechanicalManager(next.id)` 切到首个可见 primary；该调用自然把新 active 写入本键。
  隐藏非 active primary 不改 active、不写本键。页签显隐/顺序仍由
  `yacr.mechanical.managerPaneTabs` 单独保存，两个键互不混写。
- **重启**：同一存储再次 hydrate 后回到已保存 active；若保存的是当前被隐藏的 primary，
  `DomainTray` 既有 `primaryManagers[0]` fallback 生效，本 store 不改写该值。
- **reset**：`resetMechanicalManager()` 先 `removeItem` 清键，再恢复默认 `mechanical.tree`；
  只有 active 真正变化时才通知监听者；键里残留的旧版本/坏数据在默认态 reset 时也会被清掉。
- **损坏存储安全**：`localStorage` 属性访问抛错（private mode）、`getItem`/`setItem`/
  `removeItem` 抛错（quota/拒绝）均被 try/catch 吞掉；内存态仍可切换/重置，不崩溃。
- **不可变快照**：真实变化生成新的冻结快照，旧快照不被修改。
- **测试 seam**：`setMechanicalManagerStorageForTests(null | undefined | fake)` 注入/禁用/
  恢复宿主存储；`reloadMechanicalManagerForTests()` 模拟新一次启动的 hydrate（不通知）。

## 3. 改动文件

- `apps/desktop-ui/src/domains/mechanical/manager-store.ts`：单一 versioned 键、安全 hydrate、
  真实 id 校验、set 变更写存储、reset 清键、try/catch、测试注入/重载 seam、头注释更新。
- `apps/desktop-ui/src/domains/mechanical/manager-tabs-store.ts`：仅更新头注释/JSDoc，
  说明 active 由 `manager-store` 自己的键持久化，本模块载荷仍不含 active；行为不变。
- `apps/desktop-ui/src/domains/ui/DomainTray.tsx`：仅更新 active manager 的头注释
  （不再是 session-only）；组件行为、回退逻辑、导入契约与样式不变。
- `apps/desktop-ui/test/mechanical-manager-active.test.ts`：新增。覆盖默认树、六个真实 id
  hydrate、坏/错版本/空/未知/超长负载回退、缺失 storage 与抛错 storage（含属性 getter 抛错）、
  set 写唯一键且重复/空不写、隐藏 active primary 后首个可见 primary 持久化、隐藏非 active
  不写、reset 清键/默认态清残留、重启再 hydrate、源码精确约束（仅此 key、无
  sessionStorage/其它 `yacr.*` 键、无 IPC/命令/React/DOM import、无 i18n/CSS）、
  tray 与 visibility store 导入契约、文件行数上限。
- `apps/desktop-ui/test/mechanical-scene-manager-action.test.ts`：更新既有“stores add no
  storage surface”源码断言——`manager-store.ts` 现在按设计只允许 `localStorage`；其余
  被禁 token（IPC、sessionStorage、indexedDB、命令、React）与另外两个 store 的 localStorage
  禁令保持不变，由新套件补精确单键约束。
- 本文件。

## 4. 保留的既有断言

未修改、未放宽以下套件：

- `mechanical-manager-pane-tabs.test.ts`：Manager Pane 页签显隐/顺序/自定义/重置、
  “visibility 载荷不含 active”、last-visible 守卫全部保留。
- `mechanical-manager-chrome.test.ts`：四个 primary 页签、More 菜单、tray chrome 不碰
  storage 等断言保留。
- `mechanical-display-manager.test.ts`：DisplayManager 页签与 session store 断言保留。

## 5. 验证状态（**NOT RUN**）

按本轮分工要求，**没有运行任何测试或构建命令**；以下全部为 **NOT RUN**，需由主控在合入前
执行：

```text
(cd apps/desktop-ui && node --test test/mechanical-manager-active.test.ts)
(cd apps/desktop-ui && node --test test/mechanical-manager-pane-tabs.test.ts)
(cd apps/desktop-ui && node --test test/mechanical-manager-chrome.test.ts)
(cd apps/desktop-ui && node --test test/mechanical-display-manager.test.ts)
(cd apps/desktop-ui && node --test test/mechanical-scene-manager-action.test.ts)
(cd apps/desktop-ui && npm test)          # 主控最小门禁（tsc + 全部前端测试）
```

主控最小测试命令：

```text
(cd apps/desktop-ui && node --test test/mechanical-manager-active.test.ts test/mechanical-manager-pane-tabs.test.ts test/mechanical-manager-chrome.test.ts test/mechanical-display-manager.test.ts test/mechanical-scene-manager-action.test.ts)
```

未验证点：

- 上述 Node 单测与 `npm test`（tsc + 全部前端测试）**NOT RUN**。
- 真实浏览器/WebView 中 `localStorage` 的跨重启 hydrate、private mode、quota 行为
  **NOT RUN**；单测只注入内存 fake，并模拟抛错对象/getter。
- 真实宿主交互与视觉证据 **NOT RUN**（本轮要求不使用系统截图工具）。
- Windows/macOS/Android/Web 运行时 **NOT VERIFIED**；结论仅限源码与合成契约层。
- 未改 Rust、Task Pane、Corner、i18n key、CSS，也未改变隐藏页签的 fallback 逻辑。
