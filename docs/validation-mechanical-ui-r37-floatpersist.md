# 机械设计域 UI 复刻第 37 轮：Task Pane 浮动持久化与视口 clamp（2026-12-25）

本轮在第 36 轮浮动/停靠子集之上，只把机械 Task Pane 的浮动状态与位置跨重启保留，
并保证恢复后的位置始终在视口内可见。不新增命令、IPC、其它持久化键或 i18n；
未改动 Rust、TrayWidth 或 Corner。

**持久化 store（`taskpane-float-store.ts`）**：

- 单一 versioned localStorage key：`yacr.mechanical.taskPaneFloat`，v1 payload 为
  `{ "version": 1, "floating": <boolean>, "x": <number>, "y": <number> }`；
  默认 `{ floating: false, x: 0, y: 0 }`
- `hydrateTaskPaneFloat()`：模块加载时自动调用，并作为测试注入 seam 导出。
  无 storage / storage 抛错 / getter 抛错 / 坏 JSON / 错 version / 非对象 / 非布尔
  `floating` / 非数字或非有限 `x`、`y` 全部回退默认，读取不写入、不抛错
- `setTaskPaneFloating`、`toggleTaskPaneFloating`、`dockTaskPane`、
  `setTaskPaneFloatPosition` 只在状态真实变化时写入；重复值不写、不通知
- `floating=false` 的持久化位置允许为 0 或保留；`dockTaskPane` 仍清零坐标
- `resetTaskPaneFloatState()` 只移除该 key 并恢复默认；不碰其它 key
- snapshot/subscribe 形状与既有 API 名不变；值取整、快照冻结；所有 storage 访问
  在 try/catch 内，无 DOM、IPC、命令或 React

**组件（`MechanicalTaskPane.tsx`）**：

- 复用 `clampTaskPaneFloatPosition` 的 8px edge 与标题行可见规则
- 新建 `clampFloatingTaskPane()`：读取实时 store snapshot 与 dock rect，按
  `window.innerWidth/innerHeight` clamp，宽度取 `max(dockRect.width, 381)`，高度取
  dock rect 高度（缺失时为 0）；只经 `setTaskPaneFloatPosition` 写回，位置未变时
  store 本身不写
- `useEffect(..., [visible, floating])`：可见且浮动时在首帧/浮动切换后 clamp 一次，
  并挂 `window resize` 监听重新 clamp；卸载移除监听。依赖不含位置，因此普通 render
  不写 storage
- 初始隐藏挂载（欢迎页、其它域）不会把已 hydrate 的浮动偏好清成停靠；只有本轮
  会话中真正显示过的 pane 在隐藏/域切换时仍沿用既有清理（清 drag、回默认 dock）
- docked 350/26/52、pin、宽度、折叠、默认页签、顺序、自定义、View 菜单路径未改；
  组件仍不直接访问 `localStorage`，不新增命令/IPC/存储键/i18n

**测试（`test/mechanical-taskpane-float.test.ts`）**：

- 新增：真实变化写且只写一个 key、v1 字段顺序、重复值不写、reset 清键且不碰其它
  key、重启 hydrate、hydrate 不写、坏 JSON/错 version/错形状/字符串/非有限数字回退、
  docked 持久化不浮、无/抛错/getter 抛错 storage、恢复位置按视口 clamp 且 resize
  后再 clamp 写回、初始隐藏挂载保留 hydrate 偏好
- 组件源码契约：clamp helper 与 resize effect 在 render gate 之前、依赖仅
  `[visible, floating]`、仍无命令/IPC/storage 访问
- 保留既有纯几何、store 默认/切换/停靠/reset、pointer capture 拖动、5px 阈值、
  双击停靠、dock 按钮、样式与 i18n 断言；仅把「无任何 window 监听」收紧为
  「唯一 window 监听是 viewport resize」，并继续拒绝 pointer/mouse 级 window 监听

## 1. 本轮改动

| 文件 | 内容 |
|---|---|
| `apps/desktop-ui/src/domains/mechanical/taskpane-float-store.ts` | 单 key 版本化持久化、安全 hydrate、变更写入、reset 清键 |
| `apps/desktop-ui/src/domains/mechanical/MechanicalTaskPane.tsx` | hydrate 后视口 clamp、window resize 重 clamp、初始隐藏挂载保护 |
| `apps/desktop-ui/test/mechanical-taskpane-float.test.ts` | 持久化/hydrate/坏数据/storage 异常/reset/clamp/resize/组件契约测试 |
| `docs/validation-mechanical-ui-r37-floatpersist.md` | 本轮验证记录与证据边界 |

## 2. 主控最小验证命令（本 lane 未运行）

```text
(cd apps/desktop-ui && node --test test/mechanical-taskpane-float.test.ts \
  test/mechanical-taskpane.test.ts \
  test/mechanical-taskpane-resize.test.ts \
  test/mechanical-taskpane-pin.test.ts \
  test/mechanical-taskpane-pin-persist.test.ts \
  test/mechanical-taskpane-customize.test.ts \
  test/mechanical-taskpane-default.test.ts \
  test/mechanical-taskpane-rail-drag.test.ts \
  test/mechanical-taskpane-toggle.test.ts)
(cd apps/desktop-ui && npx tsc --noEmit)
python3 scripts/check-i18n.py
python3 scripts/check-file-size.py
```

## 3. 证据边界

- 按本轮分工要求，本 lane **没有运行任何测试、类型检查或构建命令**，也未使用系统
  截图工具；上述命令、`tsc`、打包与真实宿主渲染均为 **NOT RUN / NOT VERIFIED**。
- 未在真实浏览器/宿主中实际验证跨重启恢复、window resize 重 clamp、窄视口/小视口、
  初始欢迎页挂载后打开机械文档、拖动/双击与恢复位置的交互；目前只有 store 执行测试
  （新增用例同样 NOT RUN）与组件/样式源码契约断言，运行时 **NOT VERIFIED**。
- 未验证 Windows/macOS/Android/Web 载体的 localStorage 行为差异；Linux 真实宿主
  运行同样 **NOT VERIFIED**。
- 未运行全量门禁；未 push。
