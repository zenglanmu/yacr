# 机械设计域 UI 复刻第 52 轮：Heads-up View Settings 增加真实 Shadows / Fog 开关（2026-12-25）

第 52 轮在机械设计域 floating Heads-up View Settings 齿轮菜单中保留既有
`GRID` / `UCSICON TOGGLE` 两行，新增 `SHADOWS` / `FOG` 两行。两行读取真实的
文档显示记录（既有 `cad_display` 读取与 `domains/concept/display.ts` 的
`readDisplay`/`DisplayAnswer`），并派发现有命令 `SHADOWS ON|OFF` /
`FOG ON|OFF`；不新增命令名、IPC、存储或 i18n key。

## 1. 实现

### 1.1 `apps/desktop-ui/src/domains/mechanical/headsup-view-settings.ts`（纯菜单模型）

- 保留 `HEADSUP_GRID_ID` / `HEADSUP_UCSICON_ID` 与既有 `GRID`、`UCSICON TOGGLE`
  行语义；新增稳定 id `headsup.shadows` / `headsup.fog`，labelKey 复用
  `concept.panel.shadows` / `concept.panel.fog`，icon 复用现有 `sun` / `view`
  字形；行顺序固定为 Grid → UCSICON → Shadows → Fog。
- `headsupViewSettingsMenu(availability, status?, display?)` 新增可选
  `DisplayAnswer | null` 参数：Shadows/Fog 的 `checked` 来自
  `display.shadows.enabled` / `display.fog.enabled`（仅接受真实 boolean，
  未知保持 `undefined`）；命令由当前状态取反方向（`shadowsToggleCommand(!enabled)` /
  `fogToggleCommand(!enabled)`，即 `SHADOWS OFF`/`SHADOWS ON`、
  `FOG OFF`/`FOG ON`）。没有 display 答案时两行 `command: null`、
  `checked: undefined`、`enabled: false`，不猜方向也不伪造成功。
- `headsupViewSettingsEnabled(availability, display?)` 与
  `headsupViewSettingsCommandForMenuId(id, display?)` 同步接受 display 状态；
  `enabled` 仍完全由 caller 的 `shell.canCommand` 准入决定，禁用行保留
  command/icon/已知 checked。
- 模型仍为纯函数：无 DOM、无 IPC、无存储；不新增 `readDisplay` 直接调用，
  只复用 `display-panels.ts` 既有 toggle 命令构造器。

### 1.2 `apps/desktop-ui/src/domains/mechanical/HeadsUpToolbar.tsx`

- 在组件内用 `readDisplay(invoke)` 读取真实显示状态，生命周期与既有
  `DisplayBody` 一致：`documentLabel` / `entityCount` / `commandLog.length`
  变化时重新读取，不轮询、不写盘。读到的答案带文档 label 绑定，文档切换后
  旧答案不会串用；读取失败或没有文档时答案保持 `null`。
- view-settings 菜单与齿轮按钮准入均接收该 display 状态；打开菜单仍走共享
  `ContextMenu` + `createPortal(..., document.body)`，行点击仍经
  `headsupViewSettingsCommandForMenuId(item.id, display)` 映射后走唯一
  `shell.runCommand` 路径，没有第二套派发。
- 工具栏不硬编码 `GRID`/`UCSICON`/`SHADOWS`/`FOG` 命令 token，仅将共享
  `invoke` 传给既有 `readDisplay` 读取；不新增 `cad_command`、存储或其它 IPC。

### 1.3 测试

- 更新 `apps/desktop-ui/test/mechanical-headsup-view-settings.test.ts`：
  四行顺序/ids/labels/icons；Shadows/Fog 的 checked/enabled/disabled 与
  禁用时保留命令/图标/真实 check；true/false/unknown/无 display/无文档降级；
  `SHADOWS OFF↔SHADOWS ON` / `FOG OFF↔FOG ON` 方向；真实 admission 被询问
  对应动态命令；机械域允许 `SHADOWS`/`FOG` 且各 ON/OFF 形式可准入；
  `shell.runCommand` 单派发；工具栏只读真实 display、不轮询、无新 IPC/命令/
  存储/i18n；模型纯函数与 ≤1000 行约束。
- 更新 `apps/desktop-ui/test/mechanical-headsup.test.ts` 的工具栏菜单行断言与
  source 契约；更新 `mechanical-domain.test.ts`、`mechanical-entrypoints.test.ts`
  的四行期望。保留既有 Grid/UCS 测试语义不放宽。
- 未修改 `Help Center`、Rust、Corner 或其它域组件；未新增 i18n key。

## 2. 主控最小验证命令（本 lane 未运行）

```text
(cd apps/desktop-ui && node --test test/mechanical-headsup-view-settings.test.ts)
(cd apps/desktop-ui && node --test test/mechanical-headsup.test.ts)
(cd apps/desktop-ui && node --test test/mechanical-domain.test.ts test/mechanical-entrypoints.test.ts)
(cd apps/desktop-ui && npx tsc --noEmit)
python3 scripts/check-i18n.py
python3 scripts/check-file-size.py
```

可选扩展：`(cd apps/desktop-ui && npm test)`。

## 3. 证据边界

- 本 lane 按分工**未运行**任何测试或构建命令；上述命令输出待主控补录，当前全部
  **NOT RUN**。
- 未修改两份 i18n 目录；`concept.panel.shadows` / `concept.panel.fog` 为既有 key。
- 未做真实宿主/GUI/浏览器或截图验证：真实 `cad_display` 读取、菜单渲染、
  Shadows/Fog 命令执行后的渲染结果、禁用项/勾选状态和跨文档刷新均为
  **NOT VERIFIED**；仅做静态源码与测试文本核对。
