# 机械设计域 Manager Pane 页签持久化（第 28 轮）

本轮只把 Manager Pane 的**隐藏主管理器集合**做 chrome-local 持久化，使重启后仍保留
Manager Pane 的页签显示/隐藏选择。范围严格限定在 Manager Pane；不改 Task Pane、
Corner、Rust 宿主、IPC、命令路由器、文档或 i18n key。

## 1. 存储键与形状

- **唯一 localStorage 键**：`yacr.mechanical.managerPaneTabs`（`MANAGER_PANE_TABS_STORAGE_KEY`）。
- **版本化 JSON**：`{"version":1,"hidden":["mechanical.tree", ...]}`，
  `version` 固定为 `1`（`MANAGER_PANE_TABS_STORAGE_VERSION`）。
- **只保存 hidden primary ids**：`hidden` 只允许 `manager-tabs.ts` 的 4 个真实 primary id
  （`mechanical.tree`、`mechanical.properties`、`mechanical.configurations`、
  `mechanical.display`），按页签注册顺序写出；不写当前 active manager，不写 secondary
  manager（`mechanical.mates`/`__drawing`）、不写 Instructor 或文档状态。
- 读写只经 `manager-tabs-store.ts`；`DomainTray`、`ManagerPaneTabsDialog`、`manager-tabs.ts`
  不直接接触 localStorage，不新增 sessionStorage/indexedDB，不新增 IPC、CAD 命令或
  `@tauri-apps` 调用。

## 2. 语义与边界

- **写入时机**：`setManagerTabVisible`/`toggleManagerTab` 只有在可见性真正改变时才发布并写
  存储；未知 id、重复设置、隐藏最后一个可见主管理器都是无发布、无写入的 no-op。
- **hydrate**：模块首次读取快照/订阅时懒加载一次。缺失键、坏 JSON、非对象、版本不符、
  `hidden` 缺失或非数组、超过 4096 字符的负载都回退默认（四项全可见）。
- **未知/非 primary id**：存储里的未知 id、secondary id、非字符串项、重复项一律忽略，
  只保留 4 个真实 primary id（按注册顺序）。
- **全部隐藏的回退策略**：若存储内容会隐藏全部 4 个 primary manager，视为不可用负载并
  **回退默认全可见**（不采用“保留一个可见”的另一种方案）；hydrate 不写回存储。
- **至少一个可见**：内存态继续拒绝隐藏最后一个可见主管理器（`false` + 不发布 + 不写存储）；
  隐藏 active primary 时仍按注册顺序切到首个可见 primary；active secondary 不被抢占。
- **active 不持久化**：active manager 只在内存中（`manager-store`），重启后由既有默认逻辑
  决定，不从本键恢复。
- **reset**：`resetManagerTabs()` 先 `removeItem` 清理该键，再恢复默认全可见快照；只有隐藏
  集合非空时才通知监听者。键里残留的旧版本/坏数据也会被清掉。
- **损坏存储安全**：`localStorage` 属性访问抛错（private mode）、`getItem`/`setItem`/
  `removeItem` 抛错（quota/拒绝）均被 try/catch 吞掉；内存态仍可切换/重置，不崩溃。
- **不可变快照**：每次发布生成新的 `hidden` Set 和新冻结快照，旧快照不被修改；订阅/退订
  语义与第 27 轮一致。

## 3. 改动文件

- `apps/desktop-ui/src/domains/mechanical/manager-tabs-store.ts`：单一 versioned 键读写、
  安全 hydrate、未知 id 过滤、全隐藏回退、set/toggle 持久化、reset 清键、try/catch、
  测试注入/重载 hook。
- `apps/desktop-ui/test/mechanical-manager-pane-tabs.test.ts`：原“store 不得使用
  localStorage”断言改为精确约束（仅此键、仅一个 `localStorage` 句柄、无 sessionStorage/
  其它 `yacr.*` 键、无 IPC/命令/React/document/window）；新增持久化写入、hydrate、坏数据、
  未知 id、全隐藏回退、reset 清键、重启再 hydrate、至少一项可见、阻塞存储不崩溃测试。
- `apps/desktop-ui/test/mechanical-manager-chrome.test.ts`：补精确约束——tray chrome 不
  直接触碰 localStorage/sessionStorage/indexedDB 或该存储键。
- `apps/desktop-ui/src/domains/mechanical/ManagerPaneTabsDialog.tsx`：仅更新头注释，说明
  持久化归 store 所有（无行为/无 i18n 改动）。
- 本文件。

## 4. 验证状态（**NOT RUN**）

按本轮分工要求，**没有运行任何测试或构建命令**；以下全部为 **NOT RUN**，需由主控在合入前
执行：

```text
(cd apps/desktop-ui && node --test test/mechanical-manager-pane-tabs.test.ts)
(cd apps/desktop-ui && node --test test/mechanical-manager-chrome.test.ts)
(cd apps/desktop-ui && npm test)          # 主控最小门禁
(cd apps/desktop-ui && npm run build)     # 仅当主控需要验收前端构建
```

主控最小测试命令：`(cd apps/desktop-ui && node --test
test/mechanical-manager-pane-tabs.test.ts test/mechanical-manager-chrome.test.ts)`。

未验证点：

- 上述 Node 单测与 `npm test`（tsc + 全部前端测试）**NOT RUN**。
- 真实浏览器/WebView 中 `localStorage` 的跨重启 hydrate、private mode、quota 行为
  **NOT RUN**；单测只注入内存 fake。
- 真实宿主截图/交互证据 **NOT RUN**（本轮要求不使用系统截图工具，也未跑截图基础设施）。
- Windows/macOS/Android/Web 运行时 **NOT VERIFIED**；结论仅限源码与合成契约层。
- 未改 Rust/TaskPanePersist/Corner/i18n key，也未触碰 Task Pane 的 session 可见性语义。

## 5. 与上一轮的差异

第 27 轮 Manager Pane 页签可见性是 session-only（无持久化）。本轮新增唯一
`yacr.mechanical.managerPaneTabs` 键的隐藏集合持久化；Task Pane 仍为 session-only（不在
本轮范围）；active manager 仍不持久化。
