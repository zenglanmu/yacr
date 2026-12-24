# 机械设计域 UI 复刻第 7 轮：Task Pane 八入口与折叠控制（2026-12-25）

第 7 轮在机械域右侧 Task Pane 现有六个真实入口之后，追加两个**已有真实入口**
（动作录制器、诊断），并加入会话内可折叠/展开的窄栏控制。不新增命令、IPC、
存储或假入口，不改变既有六个入口的顺序、映射与动作，不改变活动态来源、
定位、不占布局与不遮挡策略。

## 入口表（自上而下）

| 顺序 | 入口 | 标签 key | 图标 | 类型 | 真实动作 |
|---|---|---|---|---|---|
| 1 | 视图调色板 | `drawing.panel.view_palette` | `drawing` | manager | `setMechanicalManager('__drawing')` + `focusTrayPanel('drawing.view_palette')` |
| 2 | 外观 | `mechanical.manager.appearance` | `palette` | manager | `setMechanicalManager('mechanical.appearance')` + `setTrayHidden(false)` |
| 3 | 属性 | `properties.panel` | `properties` | manager | `setMechanicalManager('mechanical.properties')` + `setTrayHidden(false)` |
| 4 | 参数管理器 | `parameters.open` | `properties` | action | `shell.runAction(SHELL_ACTIONS.parameters)` |
| 5 | 文件信息 | `fileinfo.title` | `info` | action | `shell.runAction(SHELL_ACTIONS.fileinfo)` |
| 6 | 选项 | `file.options` | `settings` | action | `shell.runAction(SHELL_ACTIONS.options)` |
| 7 | 动作录制器 | `recorder.title` | `record` | action | `shell.runAction(SHELL_ACTIONS.actionRecorder)` |
| 8 | 诊断 | `diagnostics.open` | `diagnostics` | action | `shell.runAction(SHELL_ACTIONS.diagnostics)` |

原六项顺序、映射、图标与动作保持不变；新增两项均为 `kind: 'action'`，无
manager 映射，因此从不显示活动态（`aria-pressed` 为 `undefined`）。

## 实现

- `apps/desktop-ui/src/domains/mechanical/taskpane.ts`：`TaskPaneEntryId` 增加
  `'action_recorder'`、`'diagnostics'`；`MECHANICAL_TASKPANE_ENTRIES` 追加
  `labelKey: 'recorder.title'` / `icon: 'record'` 与
  `labelKey: 'diagnostics.open'` / `icon: 'diagnostics'`；`runTaskPaneEntry`
  新增两个 case，只转发 `SHELL_ACTIONS.actionRecorder` /
  `SHELL_ACTIONS.diagnostics`。不出现 `cad_command`、不新增命令/IPC/存储，
  条目上没有 raw action token。
- `apps/desktop-ui/src/domains/mechanical/MechanicalTaskPane.tsx`：
  `useState(false)` 保存会话内 `collapsed`（不持久化），与
  `useSyncExternalStore` 一样在门控前无条件调用。栏顶部渲染真实 toggle
  `<button>`：`title`/`aria-label` 取 `mechanical.taskpane.collapse` /
  `mechanical.taskpane.expand`，`aria-expanded={!collapsed}`，点击切换
  `collapsed`；展开时显示 chevronLeft，折叠时显示 chevronRight。折叠时根节点
  带 `is-collapsed`，8 个入口不渲染（不可聚焦），只保留右缘 toggle；展开恢复
  全部入口。gating（mechanical/desktop/非 viewer/可见文档）与
  `useSyncExternalStore` 读取保留；不写 storage/IPC/文档，不改 Workspace 或
  其它 overlay。
- `apps/desktop-ui/src/domains/mechanical/mechanical-taskpane.css`：展开宽度
  保持 `34px`、按钮高 `28px`、图标 `20px`、`gap: 2px`、`top: 56px`、
  `right: 0`、`z-index: 7`、`max-height: calc(100% - 56px)`、`overflow: hidden`、
  `pointer-events: none`（仅按钮 `auto`）。新增 `.sw-taskpane.is-collapsed`
  宽度 `24px`、左右内边距 `1px` 以容纳 20px 图标；新增
  `.sw-taskpane__entries` 纵向 flex 包裹入口。hover/active/focus-visible/
  is-active 规则沿用共享按钮选择器；作用域仍为
  `:root[data-domain="mechanical"]`，无外部资源、品牌或开发词。
- i18n：新增 `mechanical.taskpane.collapse`（zh-CN “折叠任务窗格” / en
  “Collapse task pane”）与 `mechanical.taskpane.expand`（zh-CN “展开任务窗格” /
  en “Expand task pane”）；两份目录同步。其余标签复用现有
  `recorder.title`、`diagnostics.open` 等 key，不动其它 lane key。
- `apps/desktop-ui/test/mechanical-taskpane.test.ts`：更新为 8 入口（顺序/
  标签 key/图标/无重复 id）；新增动作录制器与诊断的 shell action 测试；
  活动态断言 5 个 action 入口永不亮起；新增折叠 state/toggle/aria/折叠 class/
  hooks 无条件断言；CSS 断言展开 34px、折叠 24px、入口包裹规则；i18n 断言两个
  新 key 与旧 key；Workspace 唯一挂载、gating、无命令/IPC/存储、无品牌/
  外部资源、≤1000 行断言保留。
- 未改 Rust、CM/Pointer/Tree/Rollback/Corner、Workspace、DomainTray、
  manager-store、Ribbon/Menu、共享 `style.css`。

## 证据边界

- 按本轮指令**不运行任何测试/构建命令**，以下全部 **NOT RUN**：
  - `node --test test/mechanical-taskpane.test.ts`
  - `npm test` / `npm run build`（含 `tsc --noEmit`）
  - `python3 scripts/check-i18n.py`
  - `python3 scripts/check-file-size.py`
  - `python3 scripts/check-file-naming.py`
- 仅做静态核对：逐行检查 `git diff`，确认样式规则作用域、两份 i18n JSON
  可解析且键集一致、测试断言与实现文本一致、`git diff --check` 无空白问题。
- 未验证：真实桌面宿主中 8 个入口的点击效果（尤其动作录制器与诊断面板的
  打开）、折叠/展开后的实际视觉与点击、不同窗口尺寸下折叠按钮与域切换 chip /
  ViewCube / HeadsUp / 左侧管理器的间距、键盘 Tab 顺序与焦点环、真实 GPU/
  真机截图。参考图测量来自 `docs/solidworks-2026-ui-reference.md` §8.4，本轮
  未重新做像素比对。

## 主控最小验证命令

```bash
cd apps/desktop-ui
node --test test/mechanical-taskpane.test.ts
npm test
npm run build
cd ../..
python3 scripts/check-i18n.py
python3 scripts/check-file-size.py
python3 scripts/check-file-naming.py
```
