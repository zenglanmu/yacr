# 机械设计域 UI 复刻第 13 轮：Heads-up 隐藏/显示合并为下拉菜单（2026-12-25）

第 13 轮按 SolidWorks 2026 Heads-up View Toolbar 的 Hide/Show 组，把上一轮的两个独立
“隐藏对象 / 显示对象”按钮合并为一个官方 `eye + dropdown` 菜单按钮。复用既有会话命令，
不新增命令、IPC 或存储：

- Heads-up 共 11 行，分组顺序仍为
  `zoom, section, orientation, hideShow, appearance, navigation`；`hideShow` 分组只有
  `mechanical.headsup.hide_show` 一项（icon `eye`，labelKey 新增 `toolbar.hide_show`）。
- 点击该项由按钮 rect 计算 anchor，打开 portal 到 `document.body` 的 shared
  `ContextMenu`，两行：
  - `headsup.hideobjects`：labelKey `draw.kind.hideobjects`，command `HIDEOBJECTS`；
  - `headsup.showobjects`：labelKey `draw.kind.showobjects`，command `SHOWOBJECTS`。
- 行 `enabled` 由真实 `shell.canCommand(command)` 计算；按钮 `enabled` 由
  `headsupHideShowEnabled` 在两条命令至少一条准入时成立；无选择时 hide 行禁用，
  show 行按真实准入，不做本地状态猜测。
- 选择后关闭菜单并经 `shell.runCommand(command)` 派发；禁用行由 shared
  `ContextMenu` 拦截，不调用 `onRun`。
- 菜单打开时再次点击按钮：沿用定向菜单的 pointer 抑制模式（`hideShowOpenRef` /
  `suppressHideShowClickRef`，键盘 `detail === 0` 不受影响）。Escape、外部点击、
  键盘遍历与焦点仍由 shared `ContextMenu` 负责。
- `toolbar.hide_show` 两个 i18n 目录新增（zh-CN“隐藏/显示”、en“Hide/Show”）；未新增
  `draw.kind.showobjects`（main 已存在），未修改 `draw.kind.*` labels/hints。
- 其它 10 项中的 zoom/section/orientation/appearance/navigation 按钮、定向菜单、
  aria、Confirmation Corner 与 CSS 保持；Scene/View Settings 仍缺真实命令并缺席。

## 1. 实现

### 1.1 `apps/desktop-ui/src/domains/mechanical/headsup.ts`

- `ViewButton` 增加可选 `menu?: 'hideShow'` 激活分支；新增
  `MECHANICAL_HEADSUP_HIDE_SHOW_ID = 'mechanical.headsup.hide_show'`。
- `MECHANICAL_HEADSUP_ITEMS` 移除
  `mechanical.headsup.hide` / `mechanical.headsup.show`，在 `style` 之后、
  `appearance` 之前加入 `hide_show` 菜单项；项数 12 → 11。
- 更新注释：hide/show 为单一眼下拉，菜单暴露真实 `HIDEOBJECTS`/`SHOWOBJECTS`；
  Scene/View Settings 仍缺真实命令。

### 1.2 `apps/desktop-ui/src/domains/mechanical/headsup-hide-show.ts`（新增）

- 纯菜单 helper：`HEADSUP_HIDE_SHOW_SECTION_ID`、两行稳定 id、
  `HEADSUP_HIDE_SHOW_COMMANDS`、`headsupHideShowMenu(availability)`、
  `headsupHideShowEnabled(availability)`、`headsupHideShowCommandForMenuId(id)`。
- 无 DOM、无 IPC、无存储、无 React、无派发。

### 1.3 `apps/desktop-ui/src/domains/mechanical/HeadsUpToolbar.tsx`

- 新增 hide/show anchor/ref 状态与 portal 渲染；按钮 `aria-haspopup="menu"`、
  `aria-expanded` 反映对应 anchor。
- `isHideShow` 分支只打开菜单；`onRun` 关闭菜单后按 item id 映射命令并走
  `shell.runCommand(command)`；工具栏不含命令名字面量。
- 可见性 gate 关闭时同时清空两个菜单 anchor。

### 1.4 i18n

- `crates/cad-ui-core/i18n/zh-CN.json`：`toolbar.hide_show` = “隐藏/显示”。
- `crates/cad-ui-core/i18n/en.json`：`toolbar.hide_show` = “Hide/Show”。

### 1.5 测试

- `mechanical-headsup.test.ts`：11 项与分组顺序、`hide_show` 项
  id/labelKey/icon/group/menu、两菜单行、命令映射、mechanical 域准入、
  真实共享准入、`toolbar.hide_show` 双目录值、每行唯一激活、分隔序列、
  工具栏源码（无命令特判、无 IPC/存储/CJK、≤1000 行）、CSS/定向菜单断言保留。
- `mechanical-headsup-hide-show.test.ts`（新增）：菜单两行顺序/id/key/command/
  enabled、按命令的真实 availability、按钮 `headsupHideShowEnabled`、id→command 映射、
  旧两个独立项不存在、portal/shared ContextMenu/onRun/aria、禁用行拦截由 shared
  ContextMenu、再次点击抑制、Escape/外部/键盘/焦点仍由 shared menu、
  纯模型无 DOM/IPC/存储、i18n、≤1000 行。
- `mechanical-headsup-orientation.test.ts`：仅把共用 aria 断言改为
  `isOrientation || isHideShow` 形式；七标准视图菜单、`runStandardView` 路径等其它断言保留。
- `mechanical-domain.test.ts`：Heads-up 行数 11、`hide_show` 项属性、旧 hide/show 不再
  存在、每行唯一激活；其余断言保留。
- `mechanical-entrypoints.test.ts`：hide/show 菜单两行命令的 mechanical 域准入与已知
  命令断言改为从 helper 读取，并检查单一 `hide_show` 项与旧项移除；100 命令预算不变。

## 2. 主控最小验证命令（本 lane 未运行）

```text
(cd apps/desktop-ui && node --test test/mechanical-headsup.test.ts test/mechanical-headsup-hide-show.test.ts test/mechanical-headsup-orientation.test.ts test/mechanical-domain.test.ts test/mechanical-entrypoints.test.ts)
(cd apps/desktop-ui && npx tsc --noEmit)
python3 scripts/check-i18n.py
python3 scripts/check-file-size.py
```

## 3. 证据边界

- 本 lane 按分工未运行任何测试、构建或门禁命令；以上均为 **NOT RUN**。
- 未做真实宿主/GUI/浏览器或截图验证：未验证 eye 按钮在真实宿主上的打开、两行禁用/
  启用状态、选择后实际隐藏/显示结果、菜单定位与再次点击行为；均为 NOT VERIFIED。
- 仅做静态核对：菜单行命令与既有 `HIDEOBJECTS`/`SHOWOBJECTS` 一致，两 i18n 目录
  `draw.kind.*` 未改，shared `ContextMenu` 的禁用拦截/Escape/外部点击/键盘路径未改动。
