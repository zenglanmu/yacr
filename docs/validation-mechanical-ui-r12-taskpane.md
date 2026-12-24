# 机械设计域 UI 复刻第 12 轮：Task Pane 停靠几何对齐（2026-12-25）

本轮按官方 View Palette 参考图继续对齐机械域右侧停靠的 Task Pane：图标条从 30px
收到 26px，按钮/图标同步缩到 24px/18px；内容抽屉保持 350px 并去掉整条右侧导航带预留，
直接贴到窗口右缘；改在 dock 顶部预留 52px chrome 条，让右上角浮动的 DomainSwitcher
chip 落在该条上方而不压住 rail、抽屉标题或关闭按钮。8 个入口、content/action 语义、
参数/文件信息内容、折叠会话 store 均不变，未新增命令/IPC/存储。

参考：

- `docs/reference/solidworks-2026/taskpane-view-palette-content.png`（图标条 26px、
  内容面板 350px 且内容到窗口右缘）
- `docs/reference/solidworks-2026/taskpane-default-interface.png`（8 个图标入口）
- `docs/solidworks-2026-ui-reference.md` §9.2 的截图实测（图标条 26px、面板 350px）

## 实现

- `apps/desktop-ui/src/domains/mechanical/mechanical-taskpane.css`
  - `.sw-taskpane`：`flex: 0 0 26px; width: 26px;`（旧 30px 移除）；折叠态仍为 24px。
  - `.sw-taskpane__button`：高度 28px → 24px，保持 `width: 100%`、gap 2px。
  - `.sw-taskpane-dock`：移除 `padding-right: calc(var(--navrail-w) + 8px);`，
    新增 `padding-top: 52px;`。52px 的依据是机械域 `.navdock` chip 的实际几何：
    距顶部 8px + head `margin-top` 6px + head 36px（30px 域按钮 + 上下各 2px padding
    + 上下各 1px border）= 50px，故 52px 留 2px 余量。dock 自身的
    `background: var(--mech-band)` 同时铺满顶部条；rail 与抽屉从该条下方开始。
  - 抽屉保持 350px、`max-width: calc(100vw - 60px)`、body 为唯一滚动区；无
    absolute/overlay/z-index/pointer-events 覆盖；所有选择器仍在机械域作用域内。
- `apps/desktop-ui/src/domains/mechanical/MechanicalTaskPane.tsx`
  - 折叠 toggle 与 8 个入口的图标尺寸 20 → 18；头部注释更新为“右缘无 navrail 预留、
    52px 顶部 chrome inset 避开 DomainSwitcher chip”。
  - 状态/hooks、入口表、content/action 分派、抽屉内容与关闭逻辑均未改。
- `apps/desktop-ui/test/mechanical-taskpane.test.ts`
  - dock 断言更新为 `padding-top: 52px`、有 `var(--mech-band)` 顶部条背景、无
    `padding-right`、无 `--navrail-w`；11 项 dock 声明清单同步更新。
  - rail 断言更新为 26px，并断言旧 30px 已移除；按钮断言更新为 24px，并断言旧
    28px 已移除；折叠 24px 保持不变。
  - 组件图标尺寸断言更新为 18（toggle 与 entry 两处）。
  - 抽屉 350px、无 absolute/z-index/overlay、Workspace 单挂载与停靠顺序、8 入口、
    content/action、参数/文件信息、折叠/store、无新命令 IPC 存储、i18n 与 ≤1000 行
    断言均保留，未放宽。

## 证据

按本轮约束**未运行任何测试/构建命令，也未使用系统截图工具**；以下全部 **NOT RUN**：

- `cd apps/desktop-ui && node --test test/mechanical-taskpane.test.ts`
- `cd apps/desktop-ui && npm test`
- `cd apps/desktop-ui && npm run build`
- `python3 scripts/check-file-size.py`
- `python3 scripts/check-i18n.py`
- 任何应用启动、真实桌面宿主布局、截图或像素比对

仅做静态阅读与 `git diff` 核对：CSS 作用域、dock 顶部 inset 计算、rail/按钮/抽屉
宽度、组件图标尺寸、测试断言与文件行数（测试文件仍 < 1000 行）。

未验证：真实桌面窗口里 52px 顶部条与 DomainSwitcher chip 的像素间隙、折叠态 chip
与画布的关系、350px 抽屉贴右缘和 ViewCube 左移后的实际观感、参数/文件信息滚动在
新几何下的表现。无 GPU、真机、像素或性能结论。

## 主控最小验证命令

```bash
cd apps/desktop-ui
node --test test/mechanical-taskpane.test.ts
npm test
npm run build
cd ../..
python3 scripts/check-file-size.py
```
