# 机械设计域 UI 复刻第 61 轮：浮动 CommandManager 初始/浮出位置夹取

本轮只补浮动 CommandManager 在首次浮动/挂载时把离屏位置夹回当前视口。沿用现有
`yacr.mechanical.ribbonFloat` 单一 versioned key、session store 与
`ribbon-float-drag.ts` 的纯几何 helper；不新增命令、IPC、storage key 或 i18n key，
不新增 window 监听，Rust/Corner 未改。

## 1. 改动的文件

| 文件 | 内容 |
|---|---|
| `apps/desktop-ui/src/domains/ui/ribbon-float-store.ts` | 新增 `setRibbonFloatClampedPosition(x, y)`：只接受 floating 状态，忽略非有限坐标与重复位置；**锁定时仍可写入**以让恢复到离屏的浮动条保持可达，但只改 position，不改 `floating`/`locked`；仍复用原有 `commit` 与单一存储 key。原 `setRibbonFloatPosition` 在锁定时仍为 no-op，原有 toggle/set/lock（不改变锁定状态）/reset/persist 行为不变 |
| `apps/desktop-ui/src/domains/ui/DomainRibbonBand.tsx` | 新增初始/浮出 clamp `useEffect`：仅当 `floating && shell.documentOpen` 时运行（锁定不跳过），root 存在且实测宽高 > 0、视口宽高 > 0 时，用真实 root 尺寸和 `resizeRibbonFloatPosition` 夹取 store 位置；仅 helper 返回新点（真实变化）时调用 `setRibbonFloatClampedPosition`。依赖显式为 `[floating, shell.documentOpen, ribbonFloat.position.x, ribbonFloat.position.y]`；不因 `locked` 变化重跑，不新增 listener/轮询，不在 render 中同步 IPC，不改变 active tab 或运行 ribbon 命令。原有 resize listener 仍仅 `floating && !locked`，其余拖拽/键盘/锁定/菜单/自定义/ARIA 行为保留 |
| `apps/desktop-ui/test/commandmanager-float-initial-clamp.test.ts` | 新增：离屏位置用真实 band 尺寸夹取的纯 helper 行为；锁定时 clamp 只改位置且不改 floating/locked，重复/非有限/docked 写入 no-op；源码契约验证初始 effect 仅 floating（无 locked guard）、有 document/尺寸可测量门禁、只在真实变化时写、依赖明确、无新 window 监听（仍为既有 keydown 1 + resize 1，resize 仍仅 floating&&!locked）；无新命令/IPC/storage/i18n；旧 drag/keyboard/persist/lock/menu 接线保留；文件 ≤1000 行 |
| `docs/validation-mechanical-ui-r61-initial-clamp.md` | 本文件 |

未改：`ribbon-float-drag.ts`（沿用现有 `resizeRibbonFloatPosition` /
`clampRibbonFloatPosition`）、`ribbon-tab-float.ts`、`commandmanager-float.css`、
i18n 目录、其它 store、Rust/Corner、旧测试文件。

## 2. 行为变化

- 持久化/remount 得到 `floating: true` 且位置在视口外时（无论是否 `locked`）：
  首次 render/float 后，band 用真实 root 宽高与 `window.innerWidth/innerHeight`
  调用 `resizeRibbonFloatPosition`；只有位置真实变化才写 store，写入后位置已在视口内，
  effect 重跑得到 `null`，不会循环写。
- 锁定状态只夹位置：`locked` 与 `floating` 均保持原值；锁定不阻止初始可达性夹取，
  但普通拖动/键盘移动仍被锁拒绝，`setRibbonFloatPosition` 在锁定时仍为 no-op。
- 停靠（floating=false）或没有文档（`shell.documentOpen=false`）不写位置；root 或
  视口尺寸不可测量（≤0 / 不存在）时不写。
- 仍不注册新 window 监听：既有 resize 监听只在 `floating && !locked` 时注册，
  初始 clamp 是一次性 effect，无轮询、无新 pointer/mouse/keydown/resize 监听。
- 旧有拖拽、键盘移动、锁定、持久化、停靠、右键六 section 菜单、浮动/停靠行、
  i18n、CSS 行为全部保留。

## 3. 主控最小验证命令（本轮未运行，NOT RUN）

```bash
(cd apps/desktop-ui && node --test test/commandmanager-float.test.ts test/commandmanager-float-persist.test.ts test/commandmanager-float-keyboard.test.ts test/commandmanager-float-initial-clamp.test.ts)
(cd apps/desktop-ui && npm test)
(cd apps/desktop-ui && npm run build)
python3 scripts/check-file-size.py
python3 scripts/check-i18n.py
```

## 4. 未验证点

- **NOT RUN**：上述 node 测试、`npm test`（tsc + 全部前端测试）、`npm run build`、
  `check-file-size.py`、`check-i18n.py` 本轮均未执行（本轮约束禁止运行测试/构建命令）。
- 未运行浏览器/宿主；真实 WebView 中初始/浮出时 root 的测量时序、锁定状态下的首次渲染
  位置、文档打开/关闭切换、持久化恢复到离屏坐标后的实际可见位置未做运行时验证。
  Node 测试没有 JSX loader，React 接线由源码契约覆盖，纯 helper/store 由直接导入测试覆盖。
- 跨载体（Windows/macOS/Android/Web）的初始 clamp 行为仅由共享 TS 契约覆盖，运行时
  NOT VERIFIED。
- 初始 clamp 后若 band 自身尺寸随后变化（非窗口 resize）而位置再次越界，本轮未新增
  observer/listener；该场景未覆盖。
