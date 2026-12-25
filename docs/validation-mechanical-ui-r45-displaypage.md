# 机械设计域 DisplayManager 当前页签持久化（第 45 轮）

本轮让机械设计域 DisplayManager 的当前页签（Appearances / Scenes / Shadows / Fog）
跨重启保留，与既有 Manager Pane 页签、active manager 等机械 UI 偏好的做法一致；
范围仅限前端 chrome-local 状态。不新增命令、IPC、文档字段、React 依赖或 i18n key，
不改 Rust / Corner / Task Pane。

## 1. 存储键与形状

- **唯一 localStorage 键**：`yacr.mechanical.displayPage`
  （`DISPLAY_MANAGER_PAGE_STORAGE_KEY`）。
- **版本化 JSON**：`{"version":1,"tab":"appearance"}`，
  `version` 固定为 `1`（`DISPLAY_MANAGER_PAGE_STORAGE_VERSION`）。
- `tab` 只允许 `display-manager.ts` 声明的四个页签
  （`appearance` / `scenes` / `shadows` / `fog`），默认 `appearance`。
- 不与 `yacr.mechanical.managerActive`（当前 active manager，`manager-store.ts`）
  混用：两个键各有独立的 store、独立的 payload，互不写入、互不清理。
- 读写只经 `display-manager-store.ts`；`MechanicalDisplayManager.tsx`、`display-manager.ts`
  与 shell 调用方都不直接接触 localStorage，不新增 sessionStorage/indexedDB、IPC 或
  CAD 命令。

## 2. 语义与边界

- **模块加载 hydrate**：`hydrateDisplayManagerTab()` 在模块加载时调用一次，读取该键。
  缺失键、坏 JSON、非对象、版本不符、非字符串/未知 `tab`、超过 4096 字符的负载都
  回退 `appearance`，且 hydrate 不写回、不删除存储。
- **不因隐藏/切域/无文档而清除**：组件挂载/卸载、Manager 初始隐藏、切换应用域或没有
  打开文档都不调用 reset，也不触碰该键；仅有用户操作或显式 reset 才变化。
- **set 写入时机**：`setDisplayManagerTab` 只有真实页签变化才写唯一键并通知订阅者；
  未知页签、重复选择当前页都是无通知、无写入的 no-op。
- **reset**：`resetDisplayManagerTab()` 先 `removeItem` 清理该键，再恢复默认
  `appearance`；只有内存页签确实变化时才通知监听者。键中残留的坏版本/旧数据也会被清掉。
- **损坏存储安全**：`localStorage` 属性访问抛错（private mode）、`getItem`/`setItem`/
  `removeItem` 抛错（quota/拒绝）均被 try/catch 吞掉；内存态仍可切换/重置，不崩溃。
- **不可变快照**：发布生成新的冻结快照，旧快照不被修改；snapshot/subscribe/set/reset
  API 名与既有调用方（`MechanicalDisplayManager`、`shell-value.ts` 的 `sceneManager`）
  保持不变。
- **四页面保持**：`MechanicalDisplayManager` 仍用 `useSyncExternalStore` 读该 store；
  点击、`ArrowLeft/ArrowRight/Home/End` 切换都经 `setDisplayManagerTab` 写入；四个页面
  仍分别渲染既有 `MaterialsBody` / `ScenesBody` / `DisplayBody` 部件。

## 3. 改动文件

- `apps/desktop-ui/src/domains/mechanical/display-manager-store.ts`：单一 versioned 键
  读写、模块加载安全 hydrate、未知页签忽略、set 变化写、reset 清键、try/catch、
  测试注入/重载 hook（`setDisplayManagerTabStorageForTests`、
  `reloadDisplayManagerTabForTests`、`parseDisplayManagerTabStorage`）。
- `apps/desktop-ui/src/domains/mechanical/MechanicalDisplayManager.tsx`：仅更新头注释，
  说明持久化归 store 所有（无行为改动）。
- `apps/desktop-ui/src/domains/mechanical/display-manager.ts`：仅更新头注释（无行为改动）。
- `apps/desktop-ui/test/mechanical-display-manager.test.ts`：原“store 不得使用
  localStorage”断言改为精确约束（仅此键、仅一个 `localStorage` 句柄、无 sessionStorage/
  其它 `yacr.*` 键、无 IPC/命令/React/document/window）；新增默认值、四合法页签 hydrate、
  坏/缺/错版本/未知负载回退、set 变化写/重复不写、重启再 hydrate、reset 清键、抛错存储、
  与 managerActive 键互不覆盖、模块加载 hydrate 与 API 名、组件键盘与不 reset 断言；
  既有 4 tab / DisplayBody / Manager / 无新命令断言全部保留。
- `apps/desktop-ui/test/mechanical-scene-manager-action.test.ts`：精确放开 DisplayManager
  store 自己的 `yacr.mechanical.displayPage` 键（仍禁止其它存储面与非 manager/display
  store 的 localStorage），并断言 display store 只命名自己的键、不触碰 managerActive。
- 本文件。

## 4. 验证状态（**NOT RUN**）

按本轮分工要求，**没有运行任何测试或构建命令**；以下全部为 **NOT RUN**，需由主控在合入前
执行：

```text
(cd apps/desktop-ui && node --test test/mechanical-display-manager.test.ts test/mechanical-scene-manager-action.test.ts)
(cd apps/desktop-ui && npm test)          # 主控最小门禁（tsc --noEmit + 全部前端测试）
(cd apps/desktop-ui && npm run build)     # 仅当主控需要验收前端构建
```

主控最小测试命令：`(cd apps/desktop-ui && node --test
test/mechanical-display-manager.test.ts test/mechanical-scene-manager-action.test.ts)`。

未验证点：

- 上述 Node 单测与 `npm test`（tsc + 全部前端测试）**NOT RUN**。
- 真实浏览器/WebView 中 `localStorage` 的跨重启 hydrate、private mode、quota 行为
  **NOT RUN**；单测只注入内存 fake。
- 真实宿主截图/交互证据 **NOT RUN**（本轮要求不使用系统截图工具）。
- Windows/macOS/Android/Web 运行时 **NOT VERIFIED**；结论仅限源码与合成契约层。
- 未改 Rust / Corner / Task Pane / i18n key；未新增命令或 IPC。
