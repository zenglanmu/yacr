# 机械设计域 UI 复刻第 40 轮：Task Pane Simplified Interface（2026-12-25）

本轮把既有的 Simplified Interface 模式应用到机械 Task Pane，只落地本构建真实可用的子集：
View Palette 与 Appearance(s) 两个入口。官方 Simplified Task Pane 的 3DEXPERIENCE 与
Design Library 在本构建没有真实内容，**不伪造**；现有八项 Task Pane 数据表、默认可见与顺序
契约保持不变，简化态只是派生的渲染过滤，关闭后恢复。

**运行验证**：本实施 lane 按任务约束**没有运行任何测试/构建命令，也没有使用截图工具**；以下
验证状态全部为 **NOT RUN**，由主控在合入前执行并记录结果。

## 1. 实现范围

| 文件 | 改动 |
|---|---|
| `apps/desktop-ui/src/domains/mechanical/taskpane.ts` | 新增 `MECHANICAL_TASKPANE_SIMPLIFIED_IDS = ['view_palette', 'appearance']`、`taskPaneEntryVisibleInSimplified`、`taskPaneContentVisibleInSimplified`、`taskPaneContentInMode`、`taskPaneVisibleEntryIds`（纯函数，未知 id 返回 false，不修改输入）；现有八项表/默认可见/顺序未改。 |
| `apps/desktop-ui/src/domains/mechanical/MechanicalTaskPane.tsx` | 订阅 `simplified-interface-store`（boolean selector）；rail 在既有 order + hidden 过滤之上叠加 simplified 允许集合；openEntry 也按模式过滤；当前 open content 被简化态排除时通过既有 `setOpenContent` 会话转换关闭（不触碰 hidden/order/default）；默认页签在简化态下不允许时不打开；`simplified` 加入相关 effect 依赖。collapsed/drawer/Customize/drag/width/pin/float/View 开关路径保持。 |
| `apps/desktop-ui/src/domains/mechanical/simplified-interface-store.ts` | 仅更新模块说明：Task Pane 的显隐/顺序/默认偏好仍由自己的 store 持有，本 flag 不重写这些偏好，只派生渲染子集。行为与存储 key 未改。 |
| `apps/desktop-ui/test/mechanical-taskpane-simplified.test.ts`（新） | 简化集合仅 2 个真实入口、未知 id 拒绝；rail 8→2、off 恢复 8、custom order、hidden+simplified 叠加、输入不被修改；实际 store 跨模式切换不重写 hidden/order/default/open；默认页签允许/不允许；组件订阅与 rail/close/default 接线；Customize dialog 仍列 8 项；i18n 复用既有 label；无新命令/IPC/storage；行数 ≤1000。 |
| `apps/desktop-ui/test/mechanical-taskpane.test.ts`、`mechanical-taskpane-customize.test.ts`、`mechanical-taskpane-rail-drag.test.ts` | 仅更新 `railEntries` 源断言以匹配 `taskPaneVisibleEntryIds(...)`，断言保留 order/hidden 过滤并额外包含 simplified 参数，未放宽。 |
| `apps/desktop-ui/test/mechanical-taskpane-default.test.ts` | 默认 opener 源断言更新为 `taskPaneContentInMode(taskPaneDefaultContent(), simplified)` 与包含 `simplified` 的 effect 依赖，保留所有原有断言。 |
| `apps/desktop-ui/test/mechanical-simplified-interface.test.ts` | 仅更新文件头注释：第 40 轮加入 Task Pane 真实子集，3DEXPERIENCE / Design Library 仍不伪造。 |
| `docs/validation-mechanical-ui-r40-taskpane-simplified.md`（新） | 本文件。 |

未改 Rust/命令/协议、Corner、Task Pane tabs store、Task Pane Customize 对话框、CSS、i18n 目录与
任何 storage key；未新增 CAD 命令或 IPC。

## 2. 真实子集与行为

1. **允许集合**：`taskPaneEntryVisibleInSimplified` 只接受 `view_palette`（View Palette）与
   `appearance`（Appearance(s)）；其余 6 项（properties、parameters、fileinfo、options、
   action_recorder、diagnostics）在简化态不显示。未知 id 返回 false。
2. **rail 过滤顺序**：`taskPaneVisibleEntryIds(orderIds, hiddenIds, simplified)` 先按既有
   persisted order 排列，再同时过滤 hidden 与（简化态下的）允许集合；隐藏项仍保留在存储的
   order 中，因此重新显示时回到原位置，off 恢复全部 8 项（再叠加既有 hidden 过滤）。
3. **隐藏叠加**：hidden 与 simplified 是交集。若用户在 Customize 中把两个简化入口都隐藏，
   简化态 rail 会为空；这是既有 hidden 偏好与简化子集叠加的结果，不伪造缺失页签、也不改写
   hidden/order/default 偏好。
4. **当前打开内容**：简化态下若 `openContent` 不在允许集合，组件通过既有会话转换
   `setOpenContent(null)`（实现中经 `taskPaneContentInMode` 得到 null）关闭抽屉；不写 tab
   偏好、不改默认页签。关闭后切回 off 不会自动重开刚刚关闭的抽屉，遵循既有一次性 transition。
5. **默认页签**：`taskPaneDefaultContent()` 先经 `taskPaneContentInMode(..., simplified)`；
   简化态下默认是 properties/parameters/fileinfo/action_recorder/diagnostics 时不打开，
   view_palette/appearance 默认仍可按既有 mount/expand 一次性规则打开。off 时默认值原样。
6. **保持项**：折叠/展开、抽屉、Customize（仍列全部 8 个真实项并维护 hidden/order/default）、
   rail 拖拽重排、宽度调整、pin、float、View 菜单 Show/Hide Task Pane 均未改路径。
7. **官方缺失**：3DEXPERIENCE 与 Design Library 本构建无真实内容，未新增假入口、假面板或
   假 i18n label；Task Pane 复用现有 `drawing.panel.view_palette` 与
   `mechanical.manager.appearance`。

## 3. 主控最小验证命令（本轮未执行）

```bash
(cd apps/desktop-ui && node --test \
  test/mechanical-taskpane-simplified.test.ts \
  test/mechanical-taskpane.test.ts \
  test/mechanical-taskpane-customize.test.ts \
  test/mechanical-taskpane-default.test.ts \
  test/mechanical-taskpane-rail-drag.test.ts \
  test/mechanical-taskpane-toggle.test.ts \
  test/mechanical-taskpane-pin.test.ts \
  test/mechanical-taskpane-pin-persist.test.ts \
  test/mechanical-taskpane-resize.test.ts \
  test/mechanical-taskpane-float.test.ts \
  test/mechanical-simplified-interface.test.ts)
(cd apps/desktop-ui && npm test)
(cd apps/desktop-ui && npm run build)
python3 scripts/check-i18n.py
python3 scripts/check-file-size.py
python3 scripts/check-file-naming.py
```

## 4. 未验证点与剩余差距

- **NOT RUN**：上述全部前端测试、`tsc --noEmit`、构建与脚本门禁；本 lane 未运行真实宿主、
  未做 React 渲染/DOM 断言，也未使用截图工具。组件级行为（订阅、关闭抽屉、默认页签门控、
  拖拽/浮动/宽度/pin 保持）只由纯函数与源码契约断言覆盖，需主控执行测试确认。
- 官方 Simplified 的 Task Pane 4 个页签中，**3DEXPERIENCE 与 Design Library 未实现**（本构建
  无真实内容）；本构建只应用真实可用的 View Palette 与 Appearance(s) 子集。
- 若简化态下两个允许入口都被 hidden，rail 为空；要恢复需在 Customize 中取消隐藏或关闭
  Simplified。未新增“至少保留一个简化入口”的自动回退策略（避免改写既有 hidden 偏好）。
- 本轮只处理 Task Pane 的入口子集与打开/默认行为；CommandManager 页签简化仍不在范围内。
- 真机平台（Windows/macOS/Android/Web）运行时、真实 GPU/像素、DPI 与无障碍朗读均
  NOT VERIFIED。
