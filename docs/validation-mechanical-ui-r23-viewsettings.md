# 机械设计域 UI 第 23 轮 View Settings 下拉（2026-12-25）

本轮仅改 `apps/desktop-ui` 的机械 Heads-up 视图工具栏、相关前端契约测试与
`crates/cad-ui-core/i18n` 的两份目录，不涉及 Rust、RowGate、MenuChecked 或
Corner。按本轮子智能体约定，**没有运行测试或构建命令**，也没有使用系统截图工具。

## 1. 改动

| 文件 | 内容 |
|---|---|
| `apps/desktop-ui/src/domains/mechanical/headsup.ts` | `HeadsUpGroup` 新增 `viewSettings`，位于 `appearance` 之后、`navigation` 之前；新增稳定 id `MECHANICAL_HEADSUP_VIEW_SETTINGS_ID` 与 item `mechanical.headsup.view_settings`（`labelKey: mechanical.headsup.view_settings`、icon `settings`、group `viewSettings`、menu `viewSettings`，无命令/无 standardView）；总行数 12。Scene 等无真实命令项仍不伪造。 |
| `apps/desktop-ui/src/domains/mechanical/headsup-view-settings.ts` | 新纯模型：section `headsup.view_settings`；两行 `headsup.grid`（`overlay.grid`/`grid`/`GRID`）与 `headsup.ucsicon`（`draw.kind.ucsicon`/`axes`/`UCSICON TOGGLE`）；`headsupViewSettingsMenu(availability)`、`headsupViewSettingsEnabled(availability)`、`headsupViewSettingsCommandForMenuId(id)`。无 DOM/IPC/存储/React/新命令。 |
| `apps/desktop-ui/src/domains/mechanical/HeadsUpToolbar.tsx` | `view_settings` 按钮复用 orientation/hideShow 的 shared `ContextMenu` + portal + anchor + `aria-haspopup`/`aria-expanded` + 再次点击抑制模式；打开与按钮 enabled 都经 `shell.canCommand`；选中行关闭菜单后经 helper → `shell.runCommand(command)`；禁用行不可运行；hooks 保持在早退前；其余 11 项/菜单/aria/Corner 未改。 |
| `crates/cad-ui-core/i18n/zh-CN.json`、`en.json` | 仅新增 `mechanical.headsup.view_settings`：zh `视图设置` / en `View Settings`；复用既有 `overlay.grid`、`draw.kind.ucsicon`，未改其它 prefix。 |
| `apps/desktop-ui/test/mechanical-headsup-view-settings.test.ts` | 新增：两行顺序/命令/id/key/icon/enabled、availability、禁用项保留、按钮 gate、helper 映射、条目定义与 Scene 不伪造、GRID/UCSICON 命令行准入、portal/onRun/aria/再次点击/Escape/outside 归 shared menu、无新命令 IPC 存储、i18n、≤1000 行。 |
| `apps/desktop-ui/test/mechanical-headsup.test.ts` | 更新 12 项/组顺序/分隔符、view-settings 菜单断言、menu 项 id 约束、toolbar 源码断言与 i18n；保留 orientation/hideShow/Appearance/Corner 断言。 |
| `apps/desktop-ui/test/mechanical-domain.test.ts` | 12 项、view-settings 行与菜单位置断言、两命令行断言；保留既有 heads-up 断言。 |
| `apps/desktop-ui/test/mechanical-entrypoints.test.ts` | 新增 view-settings 菜单的 `GRID`/`UCSICON TOGGLE` 机械域准入与条目标记断言。 |
| `apps/desktop-ui/test/mechanical-headsup-hide-show.test.ts`、`mechanical-headsup-orientation.test.ts` | 仅将 `aria-haspopup`/`aria-expanded` 与 `menuOpen` 的源码断言同步到新的 `isMenu` 共享变量；保留原 hide/show、orientation 行为断言。 |

## 2. 行为说明

- **按钮**：`mechanical.headsup.view_settings` 是齿轮菜单入口，不直接运行命令；
  `aria-haspopup="menu"`，至少一个行被 `shell.canCommand` 准入时按钮可用，否则禁用。
- **菜单行**：`GRID` 与 `UCSICON TOGGLE` 是既有命令行能力，不是本轮新增命令；两行都按
  实时准入渲染，未准入时保留为禁用行（不隐藏、不伪造 toggle、不写 `checked`）。
  `UCSICON TOGGLE` 走既有 `UCSICON` 参数文法（`TOGGLE` 为其允许选项词）；若真实宿主
  `shell.canCommand('UCSICON TOGGLE')` 返回 false，该行保持禁用，不改写为假开关。
- **交互**：菜单由共享 `ContextMenu` 渲染到 `document.body`；Escape、外部点击、键盘遍历由
  共享菜单负责；再次点击齿轮按钮不会立刻重开；选中行先关闭菜单，再由
  `headsupViewSettingsCommandForMenuId(item.id)` 解析并经 `shell.runCommand` 运行。
- **未改动**：Rust、RowGate、MenuChecked、Corner 及既有其它 11 个 heads-up 项/菜单行为。

## 3. 主控最小验证命令（本轮未运行，NOT RUN）

```bash
cd apps/desktop-ui
node --test test/mechanical-headsup-view-settings.test.ts
node --test test/mechanical-headsup.test.ts
node --test test/mechanical-domain.test.ts
node --test test/mechanical-entrypoints.test.ts
node --test test/mechanical-headsup-hide-show.test.ts
node --test test/mechanical-headsup-orientation.test.ts
npm test
```

或按工作区约定执行前端单测/构建；本轮没有运行任何测试/构建命令，因此所有测试结果均为
**NOT RUN**。

## 4. 未验证点

- 真实宿主页面内点击齿轮按钮、真实 `shell.canCommand('GRID')` /
  `shell.canCommand('UCSICON TOGGLE')` 返回值、菜单打开/定位/再次点击抑制均未运行；仅做纯模型
  与源码断言。
- `UCSICON TOGGLE` 在真实宿主的运行时准入未验证；只有前端准入文法与测试镜像证据。
- 真实界面视觉（按钮、图标、菜单、分隔符）与 12 项布局未在界面中截图验证。
- Windows/macOS/Android/Web 运行时、真实 GPU/像素均 NOT VERIFIED。
