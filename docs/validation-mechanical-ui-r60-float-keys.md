# 机械设计域 UI 复刻第 60 轮：浮动 CommandManager 键盘移动与窗口 resize 夹取

本轮只补浮动 CommandManager 的键盘移动与窗口 resize 位置夹取，沿用现有
`yacr.mechanical.ribbonFloat` 单一 versioned key 与 session store；不新增命令、IPC、
storage key 或 i18n key，Rust/Corner 未改。

## 1. 改动的文件

| 文件 | 内容 |
|---|---|
| `apps/desktop-ui/src/domains/ui/ribbon-float-drag.ts` | 新增纯 helper：`RIBBON_FLOAT_KEY_STEP=16`、`RIBBON_FLOAT_KEY_FAST_STEP=64`、`RIBBON_FLOAT_HOME_POSITION={x:24,y:120}`、`keyboardRibbonFloatPosition`（Arrow 四向、Shift×4、Home、视口 clamp、未知键返回 null、先夹取起点再步进）与 `resizeRibbonFloatPosition`（只在不 fit 时返回新点，否则 null）；仍无 DOM/window/storage/IPC/React |
| `apps/desktop-ui/src/domains/ui/DomainRibbonBand.tsx` | 真实 `ribbon-float-handle` 增加 `onKeyDown` 与 `aria-keyshortcuts`；处理键仅在 floating 且未锁定时运行，`preventDefault`/`stopPropagation` 后写 `setRibbonFloatPosition`，不切 tab、不运行 ribbon item；新增仅当 floating 且未锁定时注册的 `window` `resize` listener（清理时 remove），用 root 测量 + 纯 helper clamp，只有位置真实变化才写 store；原有拖动/锁定/chord/菜单/自定义/ARIA 保留 |
| `apps/desktop-ui/test/commandmanager-float.test.ts` | 原“唯一 window listener”断言更新为精确计数：2 个 `window.addEventListener`（既有 tab chord keydown 1 + 新增 resize 1），并保留原有 drag/lock/persist/menu/i18n/CSS/无命令/文件大小断言 |
| `apps/desktop-ui/test/commandmanager-float-keyboard.test.ts` | 新增纯 helper 行为测试（方向、16px、Shift 64px、Home、四边 clamp、离屏/非有限起点、resize 仅变化时返回）与源码契约测试（handle 仍 button/aria、本元素 keydown、guard、preventDefault/stopPropagation、不切 tab、resize 注册/清理/仅 clamp、无新 window keydown/pointer、无命令 IPC storage、目录键集一致、focus-visible、≤1000 行） |
| `docs/validation-mechanical-ui-r60-float-keys.md` | 本文件 |

未改：`ribbon-float-store.ts`（持久化/session 行为不变）、`ribbon-tab-float.ts`、
`commandmanager-float.css`、i18n 目录、其它 store、Rust/Corner。

## 2. 行为变化

- 浮动且未锁定时，聚焦的移动把手响应：
  - `ArrowLeft`/`ArrowRight`/`ArrowUp`/`ArrowDown` 每次 16px；
  - `Shift+Arrow` 每次 64px；
  - `Home` 回到默认浮动位置 24/120（仍按当前视口/band 尺寸 clamp）。
  所有移动先按当前视口/root 尺寸夹取，再步进并再次夹取；在边界继续按键不会越界。
  未处理键不调用 `preventDefault`，保持按钮/浏览器的原有行为。
- 键盘移动只走现有 `setRibbonFloatPosition(x,y)`（store 负责锁与持久化），不改变
  active tab，不触发 ribbon 按钮，不进入 window tab-cycle chord；`handle` 仍是
  `button`，`aria-label`/`title` 不变。
- 仅当 `floating && !locked` 时注册 `window.resize` listener：窗口缩小后把当前 store
  位置按视口与 root 测量重新 clamp，只有真实变化才写位置；停靠、锁定或卸载时清理
  listener。没有轮询，也没有新增 window pointer/mouse 或 window keydown listener。
- 已有拖动、锁定（锁定时 handle 不渲染且位置写入被 store 拒绝）、持久化、停靠、
  右键六 section 菜单、浮动/停靠行、tab chord、i18n、CSS 全部保留。

## 3. 主控最小验证命令（本轮未运行，NOT RUN）

```bash
(cd apps/desktop-ui && node --test test/commandmanager-float.test.ts test/commandmanager-float-persist.test.ts test/commandmanager-float-keyboard.test.ts)
(cd apps/desktop-ui && npm test)
(cd apps/desktop-ui && npm run build)
python3 scripts/check-file-size.py
python3 scripts/check-i18n.py
```

## 4. 未验证点

- **NOT RUN**：上述 node 测试、`npm test`（tsc + 全部前端测试）、`npm run build`、
  `check-file-size.py`、`check-i18n.py` 本轮均未执行（本轮约束禁止运行测试/构建）。
- 未运行浏览器/宿主；真实 WebView 的焦点到达 handle、物理/OS 键盘（含自动重复与
  Shift 组合）、resize 事件时序、窗口实际缩小后的渲染位置、focus-visible 外观未做
  运行时验证。Node 测试没有 JSX loader，React 接线由源码契约覆盖，纯 helper 由直接
  导入测试覆盖。
- 跨载体（Windows/macOS/Android/Web）的键盘与 resize 行为仅由共享 TS 契约覆盖，
  运行时 NOT VERIFIED。
- 初始加载/浮出时不会主动触发一次 clamp（保持既有行为，只在真实 `resize` 事件、
  拖动或键盘移动时夹取）；这一初始离屏场景未做运行时验证。
