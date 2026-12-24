# 机械设计域 UI 复刻第 10 轮：Task Pane 右侧真实停靠列（2026-12-25）

本轮按 SolidWorks 2026 官方 Task Pane 的停靠布局，把机械域 Task Pane 从
`.workspace__canvas` 内的 absolute 覆盖层改为 `.workspace` 右侧的真实 flex 停靠列：
图标栏在左、内容抽屉在右，打开抽屉时占用布局宽度，画布与 ViewCube 随之缩窄而不再被遮挡。

参考：

- `docs/reference/solidworks-2026/taskpane-default-interface.png`（8 个图标入口，图标条约 31px）
- `docs/reference/solidworks-2026/taskpane-view-palette-content.png`（图标条 x≈154–179，
  内容抽屉 x≈180–529，约 350px；标题条 + 关闭按钮）
- `docs/solidworks-2026-ui-reference.md` §8.4 / §9.4（Task Pane 在窗口右侧；图标条 30px
  左右、内容面板约 350px）

## 实现

- `apps/desktop-ui/src/components/Workspace.tsx`
  - 把 `{viewer ? null : <MechanicalTaskPane />}` 从 `.workspace__canvas` 内（`palette-layer`
    之前）移到 `.workspace__canvas` 之后、`ConceptDockedTrays side="right"` 与
    `DomainTray side="right"` 之前，成为 `.workspace` 的 flex 子项，且只挂载一次。
  - 其它 overlay / palette / 右侧托盘 DOM 顺序与层级未改；`palette-layer` 仍在画布内。
  - 有文档、机械域、非移动端、非 viewer 的 gating 仍由 `MechanicalTaskPane` 自身负责。
- `apps/desktop-ui/src/domains/mechanical/MechanicalTaskPane.tsx`
  - 根节点改为 `<div className="sw-taskpane-dock">`（折叠时带 `is-collapsed`）；
    内部从左到右为图标栏 `<div className="sw-taskpane" role="toolbar">` 与内容抽屉
    `<aside className="sw-taskpane__drawer">`。
  - 保留 8 个入口及顺序、content/action 语义、参数入口复用 `ParamsPanel`、抽屉标题/关闭、
    折叠/展开、`aria-pressed` 活动态、hooks 无条件与原有 gating。
  - 未新增命令、IPC、存储访问或第二份参数 store。
- `apps/desktop-ui/src/domains/mechanical/mechanical-taskpane.css`
  - 新增 `.sw-taskpane-dock`：`flex: 0 0 auto; display: flex; flex-direction: row;
    align-items: stretch; min-width: 0; min-height: 0; height: 100%;`，无 absolute/z-index。
  - 右侧保留导航条：`padding-right: calc(var(--navrail-w) + 8px)`。原因是导航 dock
    (`NavigationDock`) 是 `.workspace` 右缘的 absolute 浮层（`--navrail-w` 宽、right 8px），
    与 concept 默认托盘用 `--navrail-w` 预留同一条带；预留整条带后 rail/drawer 内容
    （含抽屉关闭按钮）不会落在导航卡下方。因为有该横向预留，旧 `top: 56px`
    （原本为避开右上域切换 chip）不再需要，图标栏与抽屉从行顶开始全高。
  - 图标栏 `.sw-taskpane`：`flex: 0 0 30px; width: 30px; overflow-y: auto;`，保留
    toggle 顶部、28px 按钮、20px 图标、hover/active/focus；折叠时
    `.sw-taskpane-dock.is-collapsed .sw-taskpane` 缩到 24px，仅保留 toggle。
  - 内容抽屉：`flex: 0 0 350px; width: 350px; min-width: 0; min-height: 0;
    max-width: calc(100vw - 60px); display: flex; flex-direction: column; overflow: hidden;`；
    旧 `position:absolute; top:56px; right:34px; z-index:8; max-height` 全部移除；
    标题条、关闭按钮、滚动体、Materials 适配、ParamsPanel 内部 header 隐藏等既有规则保留。
  - 全部规则仍在 `:root[data-domain="mechanical"]` 作用域内，无品牌名、外部资源或开发词。
- `apps/desktop-ui/test/mechanical-taskpane.test.ts`
  - 组件契约新增 dock 结构：根 dock、rail 在 `<aside>` 抽屉之前、rail 是带标签的垂直 toolbar。
  - Workspace 断言改为：单一挂载、在画布与 `palette-layer`/`QuickPropertiesWindow` 之后、
    在右侧 concept 托盘与 `DomainTray` 之前、画布在挂载前闭合。
  - CSS 断言改为：dock 为 in-flow flex row 且预留导航条；rail 30px、可滚动、可折叠为 24px；
    drawer 350px flex 列、`max-width: calc(100vw - 60px)`；无 `position:absolute`、无
    `z-index`、无 34px/56px/right:34px/pointer-events 旧覆盖定位；保留原有 12+ 规则、
    scope、focus/active、Materials/ParamsPanel 适配与自包含断言。
  - 8 入口/顺序、content/action、参数入口、切换/折叠、无命令 IPC 存储、gating、i18n
    断言全部保留。

## 证据

- 未运行任何测试/构建命令；下面全部 **NOT RUN**：
  - `cd apps/desktop-ui && node --test test/mechanical-taskpane.test.ts`
  - `cd apps/desktop-ui && npm test`
  - `cd apps/desktop-ui && npm run build`
  - `python3 scripts/check-i18n.py`
  - `python3 scripts/check-file-size.py`
  - `python3 scripts/check-file-naming.py`
- 仅做静态阅读与 `git diff` 核对：源码、CSS 选择器作用域、Workspace 挂载位置、测试断言。
- 未验证：真实桌面宿主中的停靠宽度/画布缩窄/ViewCube 随动、导航 dock 与新建预留带的像素对齐、
  抽屉滚动与关闭按钮可点性、折叠/切换交互、窄窗口下 `max-width` 行为、其它域不渲染。
  没有任何 GPU/真机/像素比对结论。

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
