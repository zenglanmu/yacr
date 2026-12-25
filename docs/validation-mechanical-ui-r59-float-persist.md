# 机械设计域 UI 复刻第 59 轮验收（2026-12-25）

本轮落地：mechanical CommandManager 的浮动/锁定/位置从 session-only 升级为跨重启持久化，
与 TaskPane/DisplayManager 等机械域偏好的 `localStorage` 模式一致。全部状态仍只存于单一
versioned key `yacr.mechanical.ribbonFloat`，不写文档、不发 CAD 命令、不走 IPC，也不新增
任何其它 storage key。`DomainRibbonBand`/拖动/锁定/菜单/i18n/CSS 未改动。

**边界**：持久化的是 `{floating, locked, position}`，不持久化 band 尺寸、不绑定显示器；
坐标不做视口 clamp（由组件拖动时 clamp），恢复后仍由既有组件渲染路径展示。Rust/Corner 未改。

## 1. 改动的文件

| 文件 | 内容 |
|---|---|
| `apps/desktop-ui/src/domains/ui/ribbon-float-store.ts` | 单一 versioned key `yacr.mechanical.ribbonFloat` v1 `{version:1,floating,locked,position:{x,y}}`；默认 `{floating:false,locked:false,position:{x:24,y:120}}`；模块加载时安全 hydrate（无/坏 JSON/错 version/非对象/字段类型/非有限/缺字段回退默认；未知字段忽略；不 clamp、不写）；`toggleRibbonFloat`/`setRibbonFloat`/`setRibbonFloatLock`/`setRibbonFloatPosition` 行为保持且仅在真实变化时写入；重复/锁定 no-op 不写；`resetRibbonFloat` 恢复默认并 `removeItem` 清理 key（不写默认值；默认态也清理陈旧 key，仅状态变化时通知）；storage getter/getItem/setItem/removeItem 全部 try/catch；新增 `parseRibbonFloatStorage`、`hydrateRibbonFloat`、`setRibbonFloatStorageForTests`、`reloadRibbonFloatForTests`；无 IPC/命令/React/DOM/window |
| `apps/desktop-ui/test/commandmanager-float.test.ts` | 旧“无 storage”断言改为精确约束：store 只引用唯一 key，row/drag 仍无 storage；保留全部 float/drag/lock/menu/无 IPC/命令/CSS/i18n/文件大小断言；更新“session-only”措辞为持久化语义；文件大小门禁纳入新持久化测试 |
| `apps/desktop-ui/test/commandmanager-float-persist.test.ts` | 新增：v1 key/parser/未知字段/不 clamp；坏 JSON/错 version/非对象/错类型/缺字段/非有限回退默认且不写；hydrate 不写、仅在真实变化时通知；真实变化精确写唯一 key、字段顺序、重复/锁定 no-op 不写、非有限不写；reset 只删本 key、不写默认、清理陈旧 key、仅在变化时通知；重启/reload 恢复 floating/locked/position，停靠保留位置；storage 缺失/getter 抛错/方法抛错/部分失败；源码只引用唯一 key、无 IPC/命令/React/DOM/window；≤1000 行 |
| `docs/validation-mechanical-ui-r59-float-persist.md` | 本文件 |

未改：`DomainRibbonBand.tsx`、`ribbon-float-drag.ts`、`ribbon-tab-float.ts`、`commandmanager-float.css`、
i18n 目录、其它 store（DisplayManager/TaskPane/Manager）、Rust/Corner。

## 2. 行为变化

- CommandManager 浮动、锁定与拖动位置在关闭后重新打开（或页面重启）时自动恢复；
  之前这些值只存在于会话内存中。
- 默认仍为停靠、未锁定、位置 24/120；没有存储或存储损坏时行为与上一轮相同。
- 写操作仅在真实变化时落盘：重复 toggle/set/lock/position、锁定期间的 toggle/set/position
  都既不写入也不通知；唯一允许在锁定时改状态的是 `setRibbonFloatLock`。
- 停靠（`floating:false`）保留当前已存储的位置，下一次浮动继续使用；位置只在拖动时由
  组件对视口 clamp，store hydrate 不 clamp/不四舍五入。
- `resetRibbonFloat` 清除 `yacr.mechanical.ribbonFloat` 并回到默认（不写默认 payload）；
  即使当前已是默认也会清理陈旧条目，但只有状态实际变化才通知订阅者。
- storage 不存在/被禁用/属性 getter 抛错/读写删除方法抛错时，所有操作不抛出，
  会话内状态照常变化，只是跳过持久化；部分失败（读失败写成功、写失败读成功、删失败）
  也不破坏会话状态。
- 其余 UI 行为不变：停靠/锁定/拖动把手语义、右键六 section、菜单行、页签、ARIA、
  Customize、Reset、命令/文档/IPC 均保持原样。

## 3. 主控最小验证命令（本轮未运行，NOT RUN）

```bash
(cd apps/desktop-ui && node --test test/commandmanager-float.test.ts)
(cd apps/desktop-ui && node --test test/commandmanager-float-persist.test.ts)
(cd apps/desktop-ui && node --test test/mechanical-commandmanager-customize.test.ts test/mechanical-commandmanager-toggle.test.ts test/commandmanager-commands-tab.test.ts test/mechanical-taskpane-float.test.ts test/mechanical-display-manager.test.ts)
(cd apps/desktop-ui && npm test)
(cd apps/desktop-ui && npm run build)
python3 scripts/check-file-size.py
python3 scripts/check-i18n.py
```

## 4. 未验证点

- **NOT RUN**：上述 node 测试、`npm test`（tsc + 全部前端测试）、`npm run build`、
  `check-file-size.py`、`check-i18n.py` 本轮均未执行（本轮约束禁止运行测试/构建）。
- 未运行浏览器/宿主，因此真实 WebView 的 `localStorage` 读写、重启后恢复浮动位置的实际
  渲染、拖动后刷新恢复、锁定状态恢复、存储配额失败场景未做运行时验证。
- 未做跨载体验证；Windows/macOS/Android/Web 的持久化行为仅由共享 TS 契约覆盖，
  运行时 NOT VERIFIED。
- 未验证多窗口/多标签页并发写入同一 key 的最终值（无跨窗口同步监听，保持最后写入胜出）。
