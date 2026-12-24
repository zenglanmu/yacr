# 机械设计域 UI 复刻第 12 轮：Heads-up 真实 Hide/Show 入口（2026-12-25）

第 12 轮按 SolidWorks 2026 Heads-up View Toolbar 补上真实 Hide/Show 分组，沿用既有
会话命令，不新增命令、IPC 或存储：

- Heads-up 新增 `hideShow` 分组（位于 orientation 与 appearance 之间）：分组顺序变为
  `zoom, section, orientation, hideShow, appearance, navigation`，共 12 行。
- 新增 `mechanical.headsup.hide`（labelKey 复用 `draw.kind.hideobjects`，icon `eyeOff`，
  命令 `HIDEOBJECTS`）与 `mechanical.headsup.show`（labelKey 新增
  `draw.kind.showobjects`，icon `eye`，命令 `SHOWOBJECTS`）。
- 两行均走通用 `shell.canCommand` / `shell.runCommand` command 分支；工具栏没有
  按命令名特判。`HIDEOBJECTS` 的“至少选一个对象”门控与 `SHOWOBJECTS` 的既有准入
  仍由共享前端准入给出。
- i18n 两个目录新增 `draw.kind.showobjects`：zh-CN “显示对象”、en “Show Objects”；
  未改 `layers.*`/`properties.*`/`drawing.*`。
- 未实现的 Scene、View Settings 仍没有真实命令，继续缺席而不是假按钮；Appearance、
  定向菜单、aria、其它 Heads-up 按钮/分组与 Confirmation Corner 保持。

## 1. 实现

### 1.1 `apps/desktop-ui/src/domains/mechanical/headsup.ts`

- `HeadsUpGroup` 与 `MECHANICAL_HEADSUP_GROUPS` 增加 `'hideShow'`，顺序为
  `zoom, section, orientation, hideShow, appearance, navigation`。
- `MECHANICAL_HEADSUP_ITEMS` 在 `style` 之后、`appearance` 之前新增两行：
  `{ id: 'mechanical.headsup.hide', labelKey: 'draw.kind.hideobjects', icon: 'eyeOff',
  group: 'hideShow', command: 'HIDEOBJECTS' }` 与
  `{ id: 'mechanical.headsup.show', labelKey: 'draw.kind.showobjects', icon: 'eye',
  group: 'hideShow', command: 'SHOWOBJECTS' }`。
- 更新注释：12 行；hide/show 为真实会话可见性命令；Scene/View Settings 仍缺真实
  命令并保持缺席。

### 1.2 `apps/desktop-ui/src/domains/mechanical/HeadsUpToolbar.tsx`

- 仅更新顶部注释中的缺失行列表（移除已实现的 hide/show，保留 Scene/View Settings）；
  组件逻辑、通用 command 分支、定向菜单 portal、aria 属性与
  `MechanicalConfirmationCorner` 均未改动。

### 1.3 i18n

- `crates/cad-ui-core/i18n/zh-CN.json`：`draw.kind.showobjects` = “显示对象”。
- `crates/cad-ui-core/i18n/en.json`：`draw.kind.showobjects` = “Show Objects”。
- 两目录键集与占位符保持一致；`draw.kind.hideobjects` 已存在并直接复用。

### 1.4 测试

- `mechanical-headsup.test.ts`：
  - 12 项、分组顺序含 `hideShow`、分隔序列含 `|` 于隐藏/显示组两侧、Appearance 仍为
    真实 `MATERIALS` 且位于 show 之后/navigation 之前。
  - 新增 hide/show 的 id/labelKey/icon/group/command、mechanical 域准入断言。
  - 新增共享准入测试：`admitCommandText('HIDEOBJECTS', ...)` 无选择时按
    `draw.kind.hideobjects.hint` 不可用、选一个对象时 admitted；
    `admitCommandText('SHOWOBJECTS', ...)` 选一个对象时在 mechanical 域 admitted。
  - i18n 断言四条 key 在两目录存在且 zh/en 值精确为“隐藏对象”/“显示对象”与
    “Hide Objects”/“Show Objects”。
  - 工具栏源码断言不含 `HIDEOBJECTS`/`SHOWOBJECTS` 字面量（通用分支无特判）、
    hide/show 与 Appearance 同样不新增 IPC/存储；数据与工具栏无硬编码 CJK、≤1000 行。
  - `SHOWOBJECTS` 是 ADR-0091 的真实会话命令，当前没有显示目录行；测试把它显式列入
    “无 catalog 行的真实 host 命令”，并用 `HOST_NAMES` 镜像证明宿主词表包含该名。
    未把它当作新命令，也未放宽其它行的已知命令检查。
- `mechanical-headsup-orientation.test.ts`：未改动；七标准视图菜单、portal、aria、
  `runStandardView` 路径、无 IPC/存储/CJK 与 ≤1000 行断言全部保留。
- `mechanical-domain.test.ts`：Heads-up 行数更新为 12，新增 hide/show 的
  id/command/group 断言；`SHOWOBJECTS` 按“无显示目录行的真实 host 命令”纳入已知集合。
- `mechanical-entrypoints.test.ts`：`PRE_CATALOG_COMMANDS` 增加 `SHOWOBJECTS`，并新增
  hide/show 派发 `HIDEOBJECTS`/`SHOWOBJECTS`、非 pending、mechanical 域准入与已知
  命令断言；100 真实命令与表面命令准入测试保持不变。

## 2. 主控最小验证命令（本 lane 未运行）

```text
(cd apps/desktop-ui && node --test test/mechanical-headsup.test.ts test/mechanical-headsup-orientation.test.ts test/mechanical-domain.test.ts test/mechanical-entrypoints.test.ts)
(cd apps/desktop-ui && npx tsc --noEmit)
python3 scripts/check-i18n.py
python3 scripts/check-file-size.py
```

## 3. 证据边界

- 本 lane 按分工未运行任何测试、构建或门禁命令；以上均为 **NOT RUN**。
- 未做真实宿主/GUI/浏览器或截图验证：未验证 Hide/Show 按钮在真实宿主上的点击结果、
  无选择时的禁用/提示、隐藏后显示的实际会话态、tooltip 与布局；均为 NOT VERIFIED。
- 仅做静态核对：确认命令名与 outliner-body 既有用法一致（`HIDEOBJECTS`/
  `SHOWOBJECTS` 均走 `shell.canCommand`/`shell.runCommand`），确认两 i18n 目录键已
  存在，测试源码断言与实现文本一致。
