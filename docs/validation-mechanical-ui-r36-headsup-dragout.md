# 机械设计域 UI 复刻第 36 轮：Heads-up 按钮拖出隐藏（2026-12-25）

第 36 轮按官方 Heads-up“drag in/out”的 drag out 部分扩展浮动视图工具栏：
在既有 13 个真实按钮的拖动重排之外，把按钮拖出 `.sw-headsup` 工具栏区域松手
即隐藏该行。隐藏复用既有 `headsup-hidden-store` 的一个版本化 localStorage key，
不新增隐藏存储；隐藏后的行保留在持久化 order 中，仍可由既有 Customize 对话框
重新勾选显示，且至少保留一个可见行。不做从外部拖入。

## 1. 实现

### 1.1 `apps/desktop-ui/src/domains/mechanical/headsup-drag-out.ts`（纯判定）

- 新增纯逻辑，不读/写 DOM、React、storage、IPC 或命令：
  - `headsupDragPoint(clientX, clientY)`：非有限坐标返回 `null`。
  - `headsupDragMoved(start, end)`：起点/终点都有效且不同才算移动。
  - `headsupPointInRect(point, rect)`：闭区间 rect 判定，非有限输入视为区域外。
  - `headsupDragOutId(session)`：只有未 handled（未在工具栏按钮上 drop）、未
    取消（Escape）、确实移动、来源是 13 个真实 id 之一、且指针在工具栏 rect
    之外时返回该 id；其余（点击/无拖动、未知 id、区域边缘与内部、无坐标或
    工具栏无法测量）返回 `null`。
  - `isHeadsUpDragId(id)`：仅接受 `MECHANICAL_HEADSUP_ITEMS` 注册的 13 个 id。

### 1.2 `apps/desktop-ui/src/domains/mechanical/HeadsUpToolbar.tsx`

- 保留既有 HTML5 拖动重排与 13 项渲染、order/hidden/visible 订阅、菜单、
  Customize 对话框、Confirmation Corner 与 click 抑制。
- 拖动开始（`onDragStart`）用 ref 记录来源 id、起点坐标并清除上轮 handled/
  cancelled；`onDrop` 在有效按钮上按既有 `moveHeadsUpItem` 重排后标记
  `dragHandledRef = true`，所以工具栏内的有效 drop 只重排、不隐藏。
- 拖动期间挂载 window `keydown` 捕获监听：Escape 标记取消，取消不隐藏。
- 拖动结束（`onDragEnd`）先由 `onDragEndCapture` 记录释放指针，再读取
  `.sw-headsup` 的 `getBoundingClientRect()` 调 `headsupDragOutId`；判定为拖出
  时仅调用既有 hidden store 的 `setHeadsUpItemVisible(sourceId, false)`。
  最后可见行由该 store 拒绝；未知 id 由纯判定与 store 双重拒绝。
- 保留既有 click 抑制（拖拽后 150ms）及 `clearDrag()` 两处清理点；不新增
  CAD 命令、IPC、i18n key 或第二套隐藏存储。

## 2. 测试

新增 `apps/desktop-ui/test/headsup-drag-out.test.ts`（纯逻辑 + 真实 store +
源码契约）：

- 指针/rect 闭区间、非有限坐标、移动判定。
- 拖出判定矩阵：有效拖出、区域内/边缘、handled drop、Escape 取消、无移动、
  无拖动来源、未知 id、缺失坐标/rect；13 个真实 id 都可拖出；菜单型/动作型/
  标准视图按钮在点击（无拖动来源）下不隐藏。
- 真实 `headsup-hidden-store`：拖出隐藏后可见 12 项、分隔符重算、order 不变、
  只写既有 `yacr.mechanical.headsupHidden` key、可由同一 setter 恢复为 13 项。
- 有效按钮 drop 只写 order key、不改 hidden 状态；最后可见行隐藏被拒且不发布/
  不写存储；取消/无移动/未知/点击类会话不改 hidden store。
- 源码契约：工具栏经 ref/捕获坐标接线、valid drop 先重排后标记 handled、
  click 抑制在菜单/标准视图/命令/动作分支之前、无新命令/IPC/storage/i18n，
  13 项/order/hidden/Corner/Customize 不变量保持，文件 ≤1000 行。
- 未放宽现有 `headsup-reorder` / `headsup-customize` / `mechanical-headsup`
  系列断言；未改 Rust、TaskPaneFloat、Corner 或其它组件。

## 3. 主控最小验证命令（本 lane 未运行）

```text
(cd apps/desktop-ui && node --test test/headsup-drag-out.test.ts)
(cd apps/desktop-ui && node --test test/headsup-reorder.test.ts test/headsup-customize.test.ts)
(cd apps/desktop-ui && npx tsc --noEmit)
python3 scripts/check-i18n.py
python3 scripts/check-file-size.py
```

## 4. 证据边界

- 本 lane 按分工**未运行任何测试、tsc 或构建命令**，以上命令均为 NOT RUN。
- 未使用系统截图工具，未做真实桌面/WebView/触摸拖放验收；拖动指针坐标来自
  HTML5 `DragEvent.clientX/clientY`，Escape 取消依赖拖动期间的 keydown 监听。
- 本改动为前端 chrome-local 交互与契约测试；无 Rust、命令、IPC、i18n 或
  存储 key 变化。真实鼠标/触摸拖出、浏览器跨实现 dragend 坐标差异仍为
  NOT VERIFIED。
