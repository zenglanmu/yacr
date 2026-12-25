# 机械设计域 UI 复刻第 63 轮：锁定浮动 CommandManager 的窗口 resize 自动夹取

本轮修正锁定浮动 CommandManager 时的窗口缩小夹取：自动保持可见的 clamp 在
`floating` 且有文档时始终生效（无论是否锁定），而 Lock 仍只阻止 float/dock 与
手动拖动/键盘移动。沿用既有 `yacr.mechanical.ribbonFloat` 键、既有
`resizeRibbonFloatPosition` 几何与既有 `setRibbonFloatClampedPosition` 夹取专用写入；
不新增 window 监听/轮询/IPC、命令、存储键、i18n key、样式或 Rust/Corner 改动。

## 1. 改动的文件

| 文件 | 内容 |
|---|---|
| `apps/desktop-ui/src/domains/ui/DomainRibbonBand.tsx` | 既有 `window` `resize` listener 注册条件从 `floating && !locked` 改为 `floating && shell.documentOpen`（缺省为 `if (!floating || !shell.documentOpen) return undefined;`，依赖 `[floating, shell.documentOpen]`），锁定不再注销监听；handler 仍测量真实 `rootRef` band 矩形与 `window.innerWidth/innerHeight`，调用 `resizeRibbonFloatPosition` 只在位置真实变化时用 `setRibbonFloatClampedPosition(next.x, next.y)` 写入（保留 `floating`/`locked` 不变，重复位置 no-op）；停靠或无文档时不注册监听、不写。初始 clamp/storage sync/chord/菜单/手柄渲染条件/拖动与键盘的 `locked` no-op 均保持；注释同步 |
| `apps/desktop-ui/src/domains/ui/ribbon-float-store.ts` | 未改（`setRibbonFloatClampedPosition` 既有语义：仅 `floating` 时写、非有限/重复 no-op、保留两个 flag、锁定不阻止；普通 `setRibbonFloatPosition` 锁定仍 no-op） |
| `apps/desktop-ui/src/domains/ui/ribbon-float-drag.ts` | 未改（沿用既有 `resizeRibbonFloatPosition`；不新增监听/几何） |
| `apps/desktop-ui/test/commandmanager-float-resize-lock.test.ts` | 新增：store 直接验证锁定浮动 resize 夹取位置变化只发布一次且 `locked`/`floating` 不变、旧快照不变、重复夹取 no-op、锁定下普通位置写入与 toggle/set float 仍 no-op、解锁保留位置；docked 夹取写入 no-op、非有限坐标忽略；注入 storage 验证锁定夹取只写既有 versioned key 且 payload 保留 flags、重复夹取不重写、不新建第二键；band 源码契约验证 resize effect 仅 `floating && shell.documentOpen`、不含 `ribbonFloat.locked`、使用真实 root/viewport 与 `setRibbonFloatClampedPosition`、依赖 `[floating, shell.documentOpen]`、不新增 timer/命令、无明文 storage key；锁定下手动拖动/键盘/float 菜单行仍 disabled/no-op、手柄仍仅 `floating && !locked` 渲染；window 监听仍 keydown 1/resize 1/storage 1（add/remove 各 3）；无新命令/IPC/storage/i18n/CSS；文件 ≤1000 行 |
| `apps/desktop-ui/test/commandmanager-float-keyboard.test.ts` | 更新 resize 源码契约：guard 改为 `!floating || !shell.documentOpen`，断言不含 `ribbonFloat.locked`、写入改为 `setRibbonFloatClampedPosition`、依赖改为 `[floating, shell.documentOpen]`；标题/描述同步；window 监听计数保持 3；手柄键盘与锁定 guard 断言保留；文件大小门禁列表加入新 suite |
| `apps/desktop-ui/test/commandmanager-float-initial-clamp.test.ts` | 更新 resize 源码契约（guard/写入/无 lock）；保留初始 clamp `floating && documentOpen` 与锁定夹取 store 断言；window 监听标题改为 floating resize clamp，计数保持 3；旧 wiring 保留 token 改为锁定 no-op + clamp 写入 |
| `apps/desktop-ui/test/commandmanager-float-storage-sync.test.ts` | 更新旧 resize 断言为 floating/document 门禁 + `setRibbonFloatClampedPosition`，保留初始 clamp 与 storage 同步断言 |
| `docs/validation-mechanical-ui-r63-resize-lock.md` | 本文件 |

未改：`apps/desktop-ui/test/commandmanager-float.test.ts`（其中的 window 监听计数
3/keydown 1/resize 1/storage 1 与新语义仍一致，没有“resize 仅 floating && !locked”
的旧断言）、`ribbon-tab-float.ts`、`commandmanager-float.css`、i18n 目录、其它 store、
Rust/Corner。

## 2. 行为变化

- 锁定且浮动的 CommandManager 在窗口缩小后仍会重新夹取：真实 resize 事件读取
  store 当前位置与 root 实测尺寸、窗口视口尺寸，经既有 `resizeRibbonFloatPosition`
  计算；只有位置确实越界（helper 返回新点）才调用 `setRibbonFloatClampedPosition`，
  该写入保留 `floating`/`locked` 两个 flag，只改位置。若位置本来就在视口内则不发布、
  不写 storage。
- resize 监听不再随 `locked` 变化而注册/注销；它只在 `floating && shell.documentOpen`
  时注册，停靠、关闭文档或卸载时注销。窗口监听总数不变（chord keydown 1、resize 1、
  storage 1），无轮询、无新 pointer/mouse 监听、无 IPC/命令。
- Lock 语义不变：锁定时 `toggleRibbonFloat`/`setRibbonFloat` 仍是 no-op，右键 float/dock
  行仍禁用，移动手柄不渲染，`startRibbonFloatDrag`/`moveRibbonFloatDrag`/
  `keyRibbonFloatMove` 仍因 `ribbonFloat.locked` no-op；`setRibbonFloatPosition` 的
  锁定写入仍 no-op。自动保持可见不属于手动移动，故不阻止。
- 初始/浮出 clamp、跨窗口 storage 同步、tab chord（Ctrl+PageUp/PageDown）、
  六 section 菜单、自定义对话框、persist 格式均保持不变。

## 3. 主控最小验证命令（本轮未运行，NOT RUN）

```bash
(cd apps/desktop-ui && node --test test/commandmanager-float-resize-lock.test.ts test/commandmanager-float-keyboard.test.ts test/commandmanager-float-initial-clamp.test.ts test/commandmanager-float-storage-sync.test.ts test/commandmanager-float.test.ts test/commandmanager-float-persist.test.ts)
(cd apps/desktop-ui && npm test)
(cd apps/desktop-ui && npm run build)
python3 scripts/check-file-size.py
python3 scripts/check-i18n.py
```

## 4. 未验证点

- **NOT RUN**：上述 node 测试、`npm test`（tsc + 全部前端测试）、`npm run build`、
  `check-file-size.py`、`check-i18n.py` 本轮均未执行（本轮约束禁止运行测试/构建命令）。
- 未运行浏览器/宿主；真实 WebView 中窗口缩小触发 resize、锁定状态下 band 渲染位置
  更新、`setPointerCapture`/键盘 no-op 的运行时表现、真实像素/布局均 **NOT VERIFIED**。
  Node 测试直接导入 store/几何模块验证语义，React 接线由源码契约覆盖（Node 测试无
  JSX loader）。
- `resize` 事件在 band 已挂载但 root 尚未测量（`rootRef.current` 为空或尺寸为 0）时的
  时序未做运行时验证；该情形沿用既有 handler 行为（宽高按 0 计算），本轮未新增
  额外测量分支。
- 无文档时 resize 监听不注册的判定基于 `shell.documentOpen` 的 React 渲染值；宿主
  从无文档切到有文档时 effect 重跑注册监听的时序未做运行时验证。
- 跨载体（Windows/macOS/Android/Web）的窗口 resize 与锁定行为仅由共享 TS 契约覆盖，
  运行时行为 **NOT VERIFIED**。
