# 机械设计域 UI 复刻第 36 轮：Task Pane 浮动/停靠（2026-12-25）

本轮按官方 Task Pane 的浮动/停靠语义，为机械 Task Pane 增加真实浮动子集：拖动抽屉标题栏
越过 5px 阈值后从右侧停靠列浮出，浮动时拖动标题栏移动，点击标题栏停靠按钮（或双击标题栏）
回到默认右侧停靠。既有折叠/展开、pin、关闭抽屉、宽度调整、顺序拖动、默认页签、自定义菜单、
View 菜单开关、350px 抽屉、26px rail、停靠时 52px 顶距全部保留，不新增命令、IPC 或持久化键。

**浮动会话 store（`taskpane-float-store.ts`）**：

- session 快照 `{ floating: boolean, x: number, y: number }`，默认 `{ floating: false, x: 0, y: 0 }`
- `setTaskPaneFloating(boolean)`：false 等同停靠并清零坐标；true 保留已有坐标
- `toggleTaskPaneFloating()`：翻转；停靠方向清零坐标
- `dockTaskPane()`：回到默认停靠并清零坐标
- `setTaskPaneFloatPosition(x, y)`：整像素取整；非有限坐标忽略；相同位置 no-op
- `resetTaskPaneFloatState()`：测试/reset 入口，恢复默认并通知订阅者
- 变更发布冻结快照；无 storage、DOM、IPC、命令或 React；不写任何 key

**纯几何（`taskpane-float.ts`）**：

- `TASK_PANE_DRAG_THRESHOLD = 5`，`TASK_PANE_FLOAT_EDGE = 8`，
  `TASK_PANE_FLOAT_MIN_VISIBLE = 48`，`TASK_PANE_FLOAT_WIDTH_DEFAULT = 381`
- `taskPaneDragExceeded(startX, startY, currentX, currentY)`：像素欧氏距离 `>= 5`；
  非有限坐标永不视为拖动
- `clampTaskPaneFloatPosition(position, viewport, width, height)`：x 夹在
  `[8, viewportW - paneW - 8]`（窄视口先收窄 pane 宽度），y 夹在
  `[8, viewportH - max(paneH, 48) - 8]`；非有限坐标回退 0；结果取整并冻结
- `dragTaskPaneFloatPosition(origin, start, current, viewport, width, height)`：
  `origin + (current - start)` 后 clamp；非有限指针样本保持 origin

**组件（`MechanicalTaskPane.tsx`）**：

- `useSyncExternalStore(subscribeTaskPaneFloat, taskPaneFloatSnapshot, ...)` 读取
  `floating/x/y`，所有新增 hook/ref 都在既有 early-return gate 之前
- dock 根：`is-floating` class 只在浮动时加入；浮动时内联
  `style={{ left: \`${floatX}px\`, top: \`${floatY}px\` }}`，停靠时 style 为 undefined；
  抽屉既有 `style={{ flex: 0 0 ${width}px, width: ${width}px }}` 不变
- 标题栏 `.sw-taskpane__drawer-head`：pointerdown（左键、忽略按钮 target）记录
  pointerId、startX/Y、dockRect.left/headRect.top 作为 origin、当前宽度，
  `setPointerCapture`；pointermove 越过 5px 阈值才首次写位置并 `setTaskPaneFloating(true)`，
  后续拖动按 `dragTaskPaneFloatPosition` 移动并 clamp 到 `window.innerWidth/innerHeight`；
  pointerup/cancel 释放 capture，lost capture 清空 ref；无 window 级监听
- 浮动时标题栏显示 `.sw-taskpane__drawer-dock` 按钮，`title`/`aria-label` 使用新增
  `mechanical.taskpane.dock`，onClick 调 `dockTaskPane()`；按钮不触发拖动
- 双击标题栏（忽略按钮 target、拖动后 250ms 内）在浮动/停靠间切换；停靠→浮动用当前
  dock/head 位置 clamp 后设置位置
- `visible` 变为 false（隐藏/域切换）时清空拖动 ref 与抑制计时器并 `dockTaskPane()`；
  卸载 cleanup 同样清空并回到默认 dock
- 图标集新增最小 `dock` glyph（窗口轮廓 + 右侧停靠列）
- 不新增命令/IPC/storage 访问；pin/close/折叠/宽度/排序/默认页签/自定义/View 菜单路径未动

**CSS（`mechanical-taskpane.css`）**：

- 全部规则保持 `:root[data-domain="mechanical"]` 作用域且含 `.sw-taskpane`
- `.sw-taskpane-dock.is-floating`：`position: fixed`、`z-index: 30`、`height: auto`、
  `max-height: calc(100vh - 16px)`、`max-width: calc(100vw - 16px)`、`padding-top: 0`、
  1px 边框、4px 圆角、阴影、`overflow: hidden`
- 浮动 rail / drawer 设 `min-height: 0`、`max-height: calc(100vh - 18px)`，rail 自身
  `overflow-y: auto`，drawer body 仍为滚动区
- 停靠基础规则保持 `height: 100%`、`padding-top: 52px`、rail 26px、drawer 350px，且
  基础 dock/rail/drawer 不含 position/z-index
- 标题栏增加 `cursor: grab`、`:active` grabbing、`user-select: none`、`touch-action: none`
- `.sw-taskpane__drawer-dock` 22px 控件几何、hover 与 focus-visible 样式

**i18n**：

- 仅新增 `mechanical.taskpane.dock`：zh-CN `停靠任务窗格`，en `Dock Task Pane`
- 双目录同步；其它 key 未改

## 1. 本轮改动

| 文件 | 内容 |
|---|---|
| `apps/desktop-ui/src/domains/mechanical/taskpane-float.ts` | 新增纯几何：5px 阈值、视口 clamp、pointer delta 拖动 |
| `apps/desktop-ui/src/domains/mechanical/taskpane-float-store.ts` | 新增 session store：默认/设置/切换/停靠/位置/reset、冻结快照 |
| `apps/desktop-ui/src/domains/mechanical/MechanicalTaskPane.tsx` | 订阅浮动状态、标题栏 pointer capture 拖动/双击、停靠按钮、is-floating + 内联 left/top、隐藏/卸载回默认 |
| `apps/desktop-ui/src/domains/mechanical/mechanical-taskpane.css` | 浮动 fixed 定位/阴影/圆角/最大高度、内部滚动、标题栏拖动光标、停靠按钮样式 |
| `apps/desktop-ui/src/icons.tsx` | 新增最小 `dock` glyph |
| `crates/cad-ui-core/i18n/zh-CN.json` / `en.json` | 仅新增 `mechanical.taskpane.dock` |
| `apps/desktop-ui/test/mechanical-taskpane-float.test.ts` | 新增 store/几何/组件/样式/i18n/文件大小契约 |
| `apps/desktop-ui/test/mechanical-taskpane.test.ts` | key 集加入 `dock`；CSS 断言收紧为仅 `.is-floating` 可 fixed/z-index |
| `apps/desktop-ui/test/mechanical-taskpane-resize.test.ts` | key 集加入 `dock`；CSS 断言收紧；keyboard slice 终点改到 `const onDockTaskPane` |
| `apps/desktop-ui/test/mechanical-taskpane-pin.test.ts` | key 集加入 `dock`；两处 CSS 断言收紧为仅 `.is-floating` 可 fixed/z-index |
| `apps/desktop-ui/test/mechanical-taskpane-customize.test.ts` | 同一 key 集加入 `dock` |
| `apps/desktop-ui/test/mechanical-taskpane-default.test.ts` | 同一 key 集加入 `dock` |
| `apps/desktop-ui/test/mechanical-taskpane-rail-drag.test.ts` | 同一 key 集加入 `dock` |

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

- 按本轮分工要求，本 lane **没有运行任何测试、类型检查或构建命令**，也未使用系统截图
  工具；上述命令、`tsc`、打包与真实宿主渲染均为 **NOT RUN / NOT VERIFIED**。
- 未在真实浏览器/宿主中实际拖动标题栏验证 pointer capture、阈值切换、浮出瞬间位置、
  视口边缘 clamp、双击停靠按钮与文本选择抑制；目前只有纯几何/store 测试与组件/样式源码
  契约断言，运行时 **NOT VERIFIED**。
- 未验证窄窗口/小视口、窗口 resize 后浮动位置、多个载体（Windows/macOS/Android/Web）
  的运行时表现；**NOT VERIFIED**。
- 浮动时的折叠/展开、pin、关闭抽屉、宽度调整、顺序拖动、默认页签、自定义与 View 开关
  复用既有组件路径，但没有真实交互验收；**NOT VERIFIED**。
