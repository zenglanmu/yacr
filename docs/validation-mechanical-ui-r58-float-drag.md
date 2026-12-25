# 机械设计域 UI 复刻第 58 轮验收（2026-12-25）

本轮落地：浮动的 mechanical CommandManager 可在视口内真实拖动（session-only）。
上一轮只提供“固定 24px/120px 浮动 ↔ 停靠”的二态切换；本轮在共享 float store
中加入会话位置 `{x, y}`，浮动态通过一个真实可聚焦的拖动把手接收 pointer capture，
按指针 delta 更新位置并夹取到视口。位置不写文档、不发 CAD 命令、不写 storage、
不走 IPC，关闭/重置会话回到默认。停靠、锁定、右键菜单、六个 section、页签切换、
滚动和 Customize 行为保持不变。

**边界**：位置是本会话展示状态，不记忆、不跨会话恢复；没有多显示器/窗口外框
完整行为。锁定（`ribbon.lock_commandmanager`）时把手不渲染，store 也拒绝位置写入。
本轮未改 Rust、Corner、Help Center。

## 1. 改动的文件

| 文件 | 内容 |
|---|---|
| `apps/desktop-ui/src/domains/ui/ribbon-float-store.ts` | `RibbonFloatSnapshot` 增加冻结的 `position`（默认 `{x:24,y:120}`）；新增 `setRibbonFloatPosition(x,y)`：仅接受有限数、同值/锁定 no-op；toggle/set 保留位置；reset 恢复默认；原有 float/lock API 语义保持；无 storage/DOM/IPC/React/命令 |
| `apps/desktop-ui/src/domains/ui/ribbon-float-drag.ts` | 新增纯几何模块：`clampRibbonFloatPosition` 与 `dragRibbonFloatPosition`（delta、视口夹取、非有限值回退、冻结结果）；无 DOM/React/IPC/storage |
| `apps/desktop-ui/src/domains/ui/DomainRibbonBand.tsx` | 浮动态 root 内联 `left`/`top`；仅 `floating && !locked` 渲染 `button.ribbon-float-handle`（icon `move`、`ribbon.move_commandmanager` aria-label/title）；handle 上 pointerdown 捕获指针、pointermove 用 store 位置 + delta 夹取写 store、pointerup/cancel/lostpointercapture 结束；不新增 window pointer 监听、不触发 tab 切换、不新增命令/IPC/storage |
| `apps/desktop-ui/src/domains/ui/commandmanager-float.css` | 机械域 scope + floating class 的把手样式：`cursor: move`、`touch-action: none`、`user-select: none`、hover/focus-visible；保留原 fixed、z-index、max-height、滚动与 docked 布局 |
| `crates/cad-ui-core/i18n/zh-CN.json` / `en.json` | 仅新增 `ribbon.move_commandmanager`（zh“移动 CommandManager” / en“Move CommandManager”） |
| `apps/desktop-ui/test/commandmanager-float.test.ts` | 更新/新增：position 默认/有限数/重复/锁定/reset/不可变；纯几何 delta/clamp/坏采样；浮动态 inline left/top、把手仅浮动态且未锁定显示；pointer capture、up/cancel/lost、无 window 监听、不切 tab；无新命令/IPC/storage；菜单六 section/锁定/浮动保持；CSS 机械域与 ≤1000 行 |
| `docs/validation-mechanical-ui-r58-float-drag.md` | 本文件 |

## 2. 行为变化

- 默认仍是停靠。右键 CommandManager 页签 → `浮动 CommandManager` 后，root 按
  store 位置内联 `left`/`top`；默认仍为 24px/120px。
- 浮动且未锁定时，右上角出现 `ribbon-float-handle` 按钮（focusable，
  `aria-label`/`title` 来自 `ribbon.move_commandmanager`）。按住拖动期间由该
  button 持有 pointer capture，移动量按 delta 应用到 store 位置，并以视口尺寸减
  band 实测尺寸夹取，保证整块 band 留在视口内。
- 松手（pointerup）、pointercancel 或丢失 capture 结束拖动；视口外/非有限指针
  采样不会把位置写坏。拖动不会触发页签 click、不会切换 active tab，也不会切换
  float/dock 或排队 CAD 命令。
- 停靠、锁定时不渲染把手，也不能拖动；锁定期间 store 的位置写入同样是 no-op。
  解锁后仍保留当前会话位置；reset 恢复停靠、未锁定、24/120。
- 右键菜单仍保持原六个 section 与行顺序；页签右键菜单、标签点击、ARIA、
  Ctrl+PageUp/PageDown、Customize、Reset、启用开关、隐藏/顺序/大按钮、滚动均不变。

## 3. 主控最小验证命令（本轮未运行，NOT RUN）

```bash
(cd apps/desktop-ui && node --test test/commandmanager-float.test.ts)
(cd apps/desktop-ui && node --test test/mechanical-commandmanager-customize.test.ts test/mechanical-commandmanager-toggle.test.ts test/commandmanager-commands-tab.test.ts test/ribbon-tab-reset.test.ts test/domain-ribbon-placement.test.ts test/domain-ribbon-tab-visibility.test.ts test/ribbon-tab-order.test.ts test/mechanical-cm-buttons.test.ts)
(cd apps/desktop-ui && npm test)
(cd apps/desktop-ui && npm run build)
python3 scripts/check-i18n.py
python3 scripts/check-file-size.py
```

## 4. 未验证点

- **NOT RUN**：上述测试、`tsc --noEmit`、前端构建、`check-i18n.py`、`check-file-size.py`
  本轮均未执行（本轮约束禁止运行测试/构建）。
- 未运行 DOM/浏览器行为测试，因此 pointer capture、真实拖动 delta/clamp、触摸
  `touch-action: none`、拖动不触发 tab click 只由源码契约与纯函数测试覆盖，未在
  真实 WebKitGTK/WebView2 中验证。
- 未做真实宿主截图/探针；浮动位置、把手可见性、层级、滚动、右键菜单的实际渲染
  与点击未验证。
- 未在真实 GPU/物理显示器、Windows/macOS/Android/Web 运行时验证；移动端窄视口、
  高 DPI 下的把手尺寸/位置与夹取观感未验证。
- 未验证同时开启 Customize 对话框、禁用 CommandManager、切换应用域或视口 resize
  后位置的实际视觉叠加（位置只在拖动时夹取，未新增 resize 监听）。
