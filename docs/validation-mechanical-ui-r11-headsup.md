# 机械设计域 UI 复刻第 11 轮：Heads-up 真实 Appearance 入口与定向下拉语义（2026-12-25）

第 11 轮按 SolidWorks 2026 Heads-up View Toolbar 补上真实 Appearance 入口，并修正
第 10 轮改为下拉菜单的定向按钮语义：

- Heads-up 新增 `mechanical.headsup.appearance` 行，命令 `MATERIALS`（Options 选项卡
  已在使用的成熟命令），labelKey `mechanical.item.appearance`，icon `palette`，
  独立 `appearance` 分组，位于 orientation（isometric/style）之后、navigation 之前。
  分组顺序变为 `zoom, section, orientation, appearance, navigation`，共 10 行。
- 定向菜单按钮 `mechanical.headsup.isometric` 的 labelKey 改为既有 `view.standard_label`
  （中文目录值为“标准视图”），不再伪装成“等轴测”直点按钮；并增加
  `aria-haspopup="menu"` 与随菜单 anchor 变化的 `aria-expanded`。
- 不新增命令、IPC、存储或 i18n key；不修改 Rust/TaskPane/Copy/Ribbon/Corner。
  未实现的 Hide/Show、Scene、View Settings 仍不摆假按钮。

## 1. 实现

### 1.1 `apps/desktop-ui/src/domains/mechanical/headsup.ts`

- `HeadsUpGroup` 与 `MECHANICAL_HEADSUP_GROUPS` 增加 `'appearance'`，顺序为
  `zoom, section, orientation, appearance, navigation`。
- `MECHANICAL_HEADSUP_ITEMS` 新增
  `{ id: 'mechanical.headsup.appearance', labelKey: 'mechanical.item.appearance',
  icon: 'palette', group: 'appearance', command: 'MATERIALS' }`，位于 `style` 之后、
  `orbit` 之前；走既有 `shell.canCommand` / `shell.runCommand` 通用 command 分支，
  组件不做特殊处理。
- 定向行 `MECHANICAL_HEADSUP_ORIENTATION_ID` 的 labelKey 改为
  `view.standard_label`；id、icon、group、`standardView: 'isometric'` 保持，点击仍只开
  七标准视图菜单，不直接切等轴测。
- 更新注释：10 行、Appearance 为真实 `MATERIALS` 命令，缺失的参考行保持缺席。

### 1.2 `apps/desktop-ui/src/domains/mechanical/HeadsUpToolbar.tsx`

- 按钮 `title`/`aria-label` 仍取 `t(button.labelKey)`，因此定向按钮中文实际显示
  “标准视图”。
- 仅定向按钮增加 `aria-haspopup={isOrientation ? 'menu' : undefined}` 与
  `aria-expanded={isOrientation ? orientationAnchor !== null : undefined}`；其它按钮
  不带这些属性。
- Appearance 走通用 command 分支（`shell.canCommand(button.command)` /
  `shell.runCommand(button.command)`），无专门分支。
- 菜单仍为 portal 到 `document.body` 的共享 `ContextMenu`（七标准视图、
  `shell.runStandardView(view)`、Escape/outside/keyboard 归共享菜单）；hooks 位于
  可见性早退之前；ConfirmationCorner 单次挂载保持。

### 1.3 测试

- `mechanical-headsup.test.ts`：10 项、新分组顺序 `zoom, section, orientation,
  appearance, navigation`、EXPANDED 分隔序列、Appearance 的
  id/command/labelKey/icon/group 与相邻位置、MATERIALS 通用分支（工具栏无
  `'MATERIALS'` 特殊分支）、定向 labelKey 为 `view.standard_label`、两目录键存在且
  中文分别为“标准视图”/“外观”、`aria-haspopup`/`aria-expanded` 源码断言；保留原有
  唯一 token、分组连续、CSS 范围、无 IPC/存储与 ≤1000 行断言。
- `mechanical-headsup-orientation.test.ts`：定向按钮 aria 属性与 `title` 断言；
  菜单七行、portal/shared ContextMenu、onRun 走 `runStandardView` 且不碰
  `runCommand`、无新增监听器/命令/IPC/存储/硬编码中文、≤1000 行保持。
- `mechanical-domain.test.ts`：Heads-up 10 项、Appearance 为 `MATERIALS` 且分组
  `appearance`、定向 labelKey `view.standard_label`；labels 两目录解析仍覆盖全部行。
- `mechanical-entrypoints.test.ts`：新增 Heads-up Appearance 派发 `MATERIALS`、非
  pending、在 mechanical 域准入的断言；既有 100 真实命令与表面命令准入不变。

## 2. 主控最小验证命令（本 lane 未运行）

```text
(cd apps/desktop-ui && node --test test/mechanical-headsup.test.ts test/mechanical-headsup-orientation.test.ts test/mechanical-domain.test.ts test/mechanical-entrypoints.test.ts)
(cd apps/desktop-ui && npx tsc --noEmit)
python3 scripts/check-i18n.py
python3 scripts/check-file-size.py
```

## 3. 证据边界

- 本 lane 按分工未运行任何测试、构建或门禁命令；以上均为 **NOT RUN**。
- 未做真实宿主/GUI/浏览器或截图验证：未验证 Appearance 按钮在真实宿主上触发
  `MATERIALS` 的界面结果、定向按钮 aria 在真实辅助技术下的朗读、tooltip 实际显示
  与菜单定位；均为 NOT VERIFIED。
- 仅做静态核对：确认测试断言与实现文本一致、两个 i18n 目录键已存在；未新增键。
