# 机械设计域 UI 复刻 R7：D 键移动 Confirmation Corner / Selection Breadcrumbs

本轮按 `docs/solidworks-2026-ui-reference.md` §2.4 / §8.2 的官方帮助行为实现：机械域有
Confirmation Corner 或 Selection Breadcrumbs 可见时，按 `D` 把该浮层移到当前指针附近；再按
`D` 回到固定位置（Confirmation Corner 右上、Selection Breadcrumbs 左上）。只改前端瞬时 UI
状态，不新增命令、IPC、存储或 i18n 文案。

## 1. 源码改动

- 新增 `apps/desktop-ui/src/domains/mechanical/pointer-placement.ts`
  - `clampPointerAnchor(clientX, clientY, viewport, size, offset = 12)`：纯 helper，按指针
    `+offset` 定位并把元素 clamp 进 viewport；考虑元素实际/估算尺寸，非有限输入回退安全值，
    不访问 DOM。
  - `isPointerPlacementKey(event)`：只接受无 Ctrl/Alt/Meta/Shift、非 repeat、非 composition、
    未被 `preventDefault` 的 `D`/`d`。
  - `nextPointerPlacement(...)`：纯状态转换；在指针位与固定位之间切换，固定位清空 anchor。
  - `usePointerPlacement({ enabled, blocked })`：在 `window` 上监听 `pointermove`（只把最新
    `clientX/clientY` 写入 ref，不逐帧 setState）和捕获阶段 `keydown`；`enabled && !blocked`
    时按 `D` 切换，文本输入/活动元素为文本输入时跳过；禁用或 blocked 时重置，监听成对 cleanup；
    `atPointer` 时用最新指针、根节点 `getBoundingClientRect()` 实测尺寸和
    `window.innerWidth/Height` 计算固定 `{ position: 'fixed', left, top, right: 'auto' }`。
- `MechanicalConfirmationCorner.tsx`：在已有 hooks 之后、early return 之前无条件调用 hook
  （`enabled: pattern !== 'none'`，`blocked: shell.popupOpen`），ref 挂根 `div`、style 覆盖
  定位；feature/tool、actions、busy、错误、ARIA 与 CSS 固定位保持不变。
- `SelectionBreadcrumbs.tsx`：在 early return 之前无条件调用 hook
  （`enabled: active && trail !== null`，`blocked: shell.popupOpen`），ref/style 挂 `<nav>`；
  manager store、annotation 隐藏、树 stale guard、点击选择与无树回退保持不变。
- CSS 未修改：固定定位由 inline style 覆盖，清除后回到现有 mechanical-scoped CSS。

## 2. 测试

新增 `apps/desktop-ui/test/mechanical-pointer-placement.test.ts`，覆盖：

- `clampPointerAnchor` 的默认 offset、自定义 offset、右/下边界、小 viewport、负坐标、负
  offset 与非有限输入；
- `nextPointerPlacement` 的指针位 ↔ 固定位切换与非有限点回退；
- `isPointerPlacementKey` 的 D/d 与修饰键、repeat、composition、defaultPrevented、非 D 键守卫；
- hook 源码契约：window 两监听与 cleanup、pointermove 只写 ref（不 setState）、D 键守卫、
  ref 测量与 `position: 'fixed'` inline style、无 IPC/存储/命令/i18n；
- 两个组件都在 early return 前调用 hook 并把 ref/style 挂根；现有 i18n key 与
  `cad_select_entities` 唯一选择 seam 不变。

更新 `mechanical-confirmation-corner.test.ts` 与 `selection-breadcrumbs.test.ts`，只新增
hook import、调用位置与 ref/style 绑定断言，未放宽 gate/action 断言。

## 3. 验证状态

**NOT RUN**：按本轮任务约定，未在 worktree 运行任何测试或构建命令，也未运行系统截图工具。
主控可运行：

```bash
cd apps/desktop-ui
node --test test/mechanical-pointer-placement.test.ts test/mechanical-confirmation-corner.test.ts test/selection-breadcrumbs.test.ts
npm test
```

未验证点：

- 浏览器中真实键盘/指针交互（D 键移动、再次 D 返回、文本输入聚焦时的不触发、popup 阻塞）仅
  有源码契约与纯函数测试准备，尚无真实宿主运行证据；Linux 以外平台运行时 **NOT VERIFIED**。
- 浮层实际 DOM 尺寸测量、指针附近的视觉位置与多显示器/Dpi 缩放未运行验证。
- 选择面包屑的 “Show breadcrumbs on selection” / “Show breadcrumbs at mouse pointer”
  选项仍未接线（无专用宿主标志），本轮未处理。
