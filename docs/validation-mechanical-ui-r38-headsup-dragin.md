# 机械设计域 UI 复刻第 38 轮：Heads-up 按钮拖入显示（2026-12-25）

第 38 轮按官方 Heads-up“drag in/out”的 drag in 部分补齐对称交互：在既有
Customize 对话框里把隐藏的 13 个真实按钮行之一拖出对话框、松手落在
`.sw-headsup` 浮动工具栏矩形内，即通过既有 `headsup-hidden-store` 重新显示
该行并恢复勾选。它不新增隐藏存储、命令、IPC、i18n key 或外部/其它来源的
拖入通道；隐藏行在持久化 order 中的位置保持不变，重新显示后回到原位置。
拖出隐藏（第 36 轮）保持不变。

## 1. 实现

### 1.1 `apps/desktop-ui/src/domains/mechanical/headsup-drag-in.ts`（纯判定）

- 新增纯逻辑，不读/写 DOM、React、storage、IPC 或命令，复用
  `headsup-drag-out.ts` 的闭区间 `headsupPointInRect` 与指针/rect 类型：
  - `HeadsUpDragInSession`：来源 id、当前 hidden id 集合、drop 指针坐标、
    已测量的 `.sw-headsup` 工具栏 rect。
  - `headsupDragInId(session)`：仅当来源是 `MECHANICAL_HEADSUP_ITEMS` 的
    真实 id、该 id 当前在 hidden 集合中、指针与 rect 都有限且落点在 rect
    闭区间内时返回该 id；否则返回 `null`（未知 id、已可见/未隐藏、空来源、
    缺失或非有限坐标/rect、rect 外均拒绝）。
- 仅做判定；显示与持久化仍由既有 `setHeadsUpItemVisible(id, true)` 负责。

### 1.2 `apps/desktop-ui/src/domains/mechanical/HeadsUpCustomizeDialog.tsx`

- 既有列表、checkbox、最后可见行禁用、关闭按钮、Escape、backdrop 点击关闭、
  焦点进入/归还全部保留。
- 隐藏行（`isHidden = !checked`）才是 drag 源：`draggable={isHidden}`；
  `onDragStart` 在 `isHidden` 守卫后写 `dataTransfer`（`text/plain` = 真实行
  id）、记入 `dragSourceIdRef` 并置 `suppressClickUntil`；可见行不写
  `dataTransfer`、不进入 drop 判定。
- `onDragEnd` 清来源/记录点并设置 150ms 尾随 click 抑制窗口。
- backdrop 的 `onDragOver` 仅在存在对话框拖源时 `preventDefault()`、设置
  `dropEffect = 'move'` 并记录当次 `headsupDragPoint` 坐标。
- backdrop 的 `onDrop` 仅在存在对话框拖源时处理：读取 `dataTransfer` id 与
  drop 坐标（坐标非有限时回退到 dragover 记录），用
  `document.querySelector('.sw-headsup')` 的 `getBoundingClientRect()` 测量
  真实工具栏，经 `headsupDragInId` 命中后调用既有
  `setHeadsUpItemVisible(id, true)`；drop 不调用 `onClose`，对话框保持打开，
  checkbox 随 store 发布更新。对外部/其它来源（无对话框拖源）的 drag 不
  preventDefault、不落 drop。
- 尾随 click 抑制：行 `onClick` 在抑制窗口内 `preventDefault/stopPropagation`，
  checkbox `onChange` 在调用既有 setter 之前再次检查抑制窗口，确保拖动后
  不会误切 checkbox；正常点击与键盘操作不受影响。

### 1.3 `apps/desktop-ui/src/domains/mechanical/mechanical-headsup-customize.css`

- 新增两条机械域作用域规则：隐藏行 `[draggable='true']` 显示 `cursor: grab`，
  `:active` 显示 `cursor: grabbing`。无外部资源、无 `display: none`、不改
  工具栏几何。

## 2. 测试

新增 `apps/desktop-ui/test/headsup-drag-in.test.ts`（纯逻辑 + 真实 store +
源码契约）：

- helper：命中、四个闭区间角点与四边外一点、矩形外、可见/未隐藏、未知 id、
  空来源、缺失/非有限坐标、缺失/非有限 rect；13 个真实 id 逐一可拖入。
- 真实 `headsup-hidden-store`：隐藏两行后拖入其中一行 → 仅该行显示、order
  不变、只写既有 `yacr.mechanical.headsupHidden` key、剩余 hidden 正确；
  再显示其余行恢复 13 项并重算分隔符；移动 order 后隐藏/拖入显示回原槽位。
- 可见行、未知、无来源、矩形外、无坐标、无 rect 等被拒会话不发布、
  不写存储、hidden 快照不变。
- 源码契约：对话框隐藏行 draggable 与 `isHidden` 守卫在 dragstart 内、
  `dataTransfer` 写入、backdrop dragover 的 preventDefault/记录、drop 的
  id/坐标读取、`.sw-headsup` 查询与 rect、helper 门槛后的 `setHeadsUpItemVisible(..., true)`、
  drop 不关闭对话框、click/onChange 抑制先于 setter；既有 checkbox/关闭/
  焦点/Escape/backdrop 行为不变；纯模块无 DOM/React/storage/IPC/命令/CJK；
  无新命令、IPC、storage key、i18n key；CSS 机械域作用域且无外部资源；
  13 行/order/hidden/拖出隐藏/Corner 不变量保持；全部文件 ≤1000 行。
- 同步既有 `headsup-customize.test.ts`：原先断言对话框无 `draggable` 改为
  断言只有隐藏行是 drag 源且仍不重排/不发命令，未放宽其它断言。

## 3. 主控最小验证命令（本 lane 未运行）

```text
(cd apps/desktop-ui && node --test test/headsup-drag-in.test.ts)
(cd apps/desktop-ui && node --test test/headsup-drag-out.test.ts test/headsup-customize.test.ts test/headsup-reorder.test.ts)
(cd apps/desktop-ui && npx tsc --noEmit)
python3 scripts/check-i18n.py
python3 scripts/check-file-size.py
```

## 4. 证据边界

- 本 lane 按分工**未运行任何测试、tsc 或构建命令**，以上命令均为 NOT RUN。
- 未使用系统截图工具，未做真实桌面/WebView/触摸拖放验收；drop 坐标来自
  HTML5 `DragEvent.clientX/clientY`，dragover 坐标作为回退记录，工具栏 rect
  来自当前 DOM 的 `getBoundingClientRect()`。真实鼠标/触摸拖入、跨浏览器
  拖放事件与 dialog 覆盖层下的指针命中仍为 NOT VERIFIED。
- 本改动为前端 chrome-local 交互与契约测试；无 Rust、命令、IPC、i18n 或
  存储 key 变化，未改 ManagerDialogDrag、Corner 或其它组件。
