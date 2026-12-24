# 机械设计域 UI 复刻第 9 轮：ViewCube 右键菜单补充七个标准视图（2026-12-25）

第 9 轮在 ViewCube 右键菜单既有的 Home（等轴测）/ 2D↔3D / Projection 之外，
新增 `viewcube.standard_views` 分区，按 `STANDARD_VIEWS` 的既有顺序
（top / bottom / front / back / left / right / isometric）列出七个真实标准视图。
所有标准视图行统一由 `ViewCubeContextMenu` 经既有 `shell.runStandardView(view)`
派发，菜单仍走共享 `ContextMenu`。不新增命令名、IPC、存储或 i18n key；不删除
既有 Home 行；不伪造不可用视图（不可用项保留并禁用）。

## 1. 实现

### 1.1 `apps/desktop-ui/src/cad/viewcube-menu.ts`（纯菜单模型）

- 保留既有 `VIEWCUBE_MENU_IDS`（`viewcube.home` / `viewcube.switch_2d_3d` /
  `viewcube.projection`）与 Home / 2D↔3D / Projection 行的 id、key、command、
  enabled 语义。
- 新增稳定常量：
  - `VIEWCUBE_SECTION_IDS`：`viewcube.views` / `viewcube.standard_views` /
    `viewcube.mode`。
  - `VIEWCUBE_STANDARD_VIEW_IDS`：每个标准视图的稳定 item id
    `viewcube.view.<name>`（top/bottom/front/back/left/right/isometric）。
- 新增 `StandardViewAvailability = (view) => boolean`：每视图可用性谓词；
  调用方从 shell 计算，模型本身不读 DOM/IPC/存储。
- `viewCubeMenu(canHome, canSwitch, canProjection, availability)`：第四个参数
  必填，由调用方计算可用性；模型不会猜可用性。分区顺序固定为
  Home（`viewcube.views`）→ 七个标准视图（`viewcube.standard_views`）→
  模式（`viewcube.mode`）。
- 七个标准视图行直接由 `STANDARD_VIEWS` 生成：`id` 取
  `VIEWCUBE_STANDARD_VIEW_IDS[entry.standardView]`，`key` 取
  `entry.labelKey`（已有 `view.standard.*`），`command: null`（标准视图是携带
  payload 的 typed 请求，不是 name-only 命令），`enabled` 取 availability
  （不可用时为 `false`，行仍保留）。
- 新增 `standardViewForMenuId(id)`：把菜单 item id 反向解析为
  `StandardViewName`，非标准视图 id 返回 `null`，供菜单宿主分发。

### 1.2 `apps/desktop-ui/src/components/ViewCubeContextMenu.tsx`

- 调用 `viewCubeMenu(..., view => standardViewAvailable(shell, view))`，把每个
  标准视图的宿主准入结果作为 availability 传入；Home 仍为
  `standardViewAvailable(shell, 'isometric')`，2D↔3D / Projection 仍为
  `shell.canCommand(...)`。
- `onRun`：先 `standardViewForMenuId(item.id)`，命中则
  `shell.runStandardView(view)` 并返回；Home 仍走
  `shell.runStandardView('isometric')`；其它行仅在 `item.command !== null` 时
  走 `shell.runCommand(item.command)`。标准视图不会进入 `runCommand`。
- 菜单仍经 `createPortal(..., document.body)` 渲染共享 `ContextMenu`；关闭、
  焦点、键盘与禁用项语义沿用该共享组件，未改动。

### 1.3 测试

- 更新 `apps/desktop-ui/test/viewcube-context-menu.test.ts`：
  - 分区顺序（`viewcube.views` / `viewcube.standard_views` / `viewcube.mode`）
    及 `VIEWCUBE_SECTION_IDS`、`VIEWCUBE_MENU_IDS` 常量契约。
  - 七个标准视图的顺序、item id、labelKey 来自 `STANDARD_VIEWS`、`command`
    全为 `null`、`enabled` 由 availability 谓词决定（并断言谓词按
    top→isometric 顺序被询问），禁用行保留且数量恒为 7。
  - 既有 Home / 2D↔3D / Projection 行的 id、key、command、enabled 语义保持不变。
  - 宿主静态契约：`standardViewForMenuId(item.id)` → `shell.runStandardView(view)`；
    Home → `runStandardView('isometric')`；`runCommand` 仅接收 `item.command`；
    `runStandardView` 仅接收 `view` 与 `'isometric'`；无 `STANDARDVIEW` 命令串、
    无 Tauri/IPC/storage 标识、无硬编码 CJK；模型无 DOM 标识。
  - i18n：菜单所有 labelKey 恰为既有 10 个 key，且 zh-CN / en 均有非空文案，
    未新增 key。
  - `viewcube-menu.ts` 与 `ViewCubeContextMenu.tsx` 均 ≤1000 行。
- 未放宽既有 disabled/调用路径断言；未改 Rust、TaskPane/ToolPM/Copy/Corner/
  Pointer 或其它域组件。

## 2. 主控最小验证命令（本 lane 未运行）

```text
(cd apps/desktop-ui && node --test test/viewcube-context-menu.test.ts)
(cd apps/desktop-ui && npx tsc --noEmit)
python3 scripts/check-i18n.py
python3 scripts/check-file-size.py
```

可选扩展：`(cd apps/desktop-ui && npm test)`（tsc + 全部前端测试）。

## 3. 证据边界

- 本 lane 按分工**未运行**任何测试或构建命令；上述命令输出待主控补录，当前全部
  **NOT RUN**。
- 未修改两份 i18n 目录（`crates/cad-ui-core/i18n/zh-CN.json` / `en.json`）。
- 未做真实宿主/GUI/浏览器或截图验证：未验证右键菜单实际渲染、七个标准视图在
  真实相机上的切换结果、禁用项 tooltip、键盘遍历/焦点与真实平台运行时；这些
  均为 NOT VERIFIED。
- 仅做静态核对：逐行检查改动、确认测试中的静态断言与实现文本一致。
