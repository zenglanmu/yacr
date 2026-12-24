# 机械设计域 UI 复刻第 13 轮：Task Pane 动作录制器与诊断改为抽屉内容（2026-12-25）

本轮把机械域 Task Pane 的“动作录制器”和“诊断”从共享 action 入口改为真实内容入口：
抽屉内直接复用既有 `ActionRecorderPanel` 与 `DiagnosticsPalette`，隐藏其自带标题栏和
内部关闭按钮，由 Task Pane 抽屉提供统一标题与关闭。8 个入口的顺序、标签、图标不变；
7 个 content、1 个 action（仅 options）；未新增命令、IPC、存储或 i18n；停靠几何、折叠
会话 store、参数/文件信息语义保持。

## 实现

- `apps/desktop-ui/src/domains/mechanical/taskpane.ts`
  - `TaskPaneContentId` 增加 `action_recorder`、`diagnostics`；`TaskPaneActionId` 只剩
    `options`；`MECHANICAL_TASKPANE_ENTRIES` 中两项改为 `kind: 'content'` 并带同名
    `content`，顺序/labelKey/icon 不变（`recorder.title` / `diagnostics.open`）。
  - `runTaskPaneEntry` 的 content 分支加入 `action_recorder`/`diagnostics`，不再转发
    `SHELL_ACTIONS.actionRecorder`/`SHELL_ACTIONS.diagnostics`；仅 `options` 继续
    `shell.runAction(SHELL_ACTIONS.options)`。
- `apps/desktop-ui/src/domains/mechanical/MechanicalTaskPane.tsx`
  - 抽屉 content 分支新增 `<ActionRecorderPanel />` 与 `<DiagnosticsPalette />`，默认
    window 形态，不复制其读取/命令/store 逻辑。
  - 既有 hooks、gating、会话 store 订阅、抽屉标题（`openEntry.labelKey`）与关闭按钮不变。
- `apps/desktop-ui/src/domains/mechanical/mechanical-taskpane.css`
  - 新增抽屉作用域的 `.recorder`/`.diagnostics` 适配（`flex: 0 0 auto`、`width: auto`、
    `max-width: 100%`、`padding: 0`、`border: 0`、背景/字体继承、`overflow: visible`），
    使内容适配抽屉宽度并让抽屉 body 作为唯一滚动容器。
  - 新增 `.sw-taskpane__drawer .diagnostics__close { display: none; }`；动作录制器的
    内部关闭按钮随既有 `.sw-taskpane__drawer .palette__head { display: none; }` 一并隐藏。
    所有新规则限定在 `.sw-taskpane__drawer` 下，不影响抽屉外的浮动面板。
  - dock 26px rail / 350px drawer / 52px 顶部 chrome 条 / 无 overlay 等既有几何规则未改。
- `apps/desktop-ui/test/mechanical-taskpane.test.ts`
  - 入口断言更新为 7 content / 1 action，两新入口映射、labelKey、icon 与顺序覆盖；旧
    5 content / 3 action 断言移除。
  - 覆盖 `action_recorder`/`diagnostics` 点击切换内容且 `run: false`、不转发 shell action、
    不触碰 manager/tray；`options` 仍转发 action；组件包含两个新面板且不调用其内部
    store/关闭入口；CSS 适配与内部关闭隐藏断言；停靠/折叠/store/≤1000 行/i18n 与无新
    命令 IPC 存储的断言保留。

## 证据

按本轮约束**未运行任何测试/构建命令，也未使用系统截图工具**；以下全部 **NOT RUN**：

- `cd apps/desktop-ui && node --test test/mechanical-taskpane.test.ts`
- `cd apps/desktop-ui && npm test`
- `cd apps/desktop-ui && npm run build`
- `python3 scripts/check-file-size.py`
- `python3 scripts/check-i18n.py`
- 任何应用启动、真实桌面宿主布局、截图或像素比对

仅做静态阅读与 `git diff` 核对：入口表/类型/分派、组件导入与 content 分支、CSS 作用域与
层叠、测试断言与文件行数（测试文件 952 行，其余改动文件均 ≤1000 行）。

未验证：真实桌面窗口里动作录制器/诊断在 350px 抽屉中的排版与滚动、隐藏内部 header 与
close 后的视觉、录制器读取和诊断性能数据在抽屉内的实时刷新、隐私/无障碍朗读顺序。
无 GPU、真机、像素或性能结论。

## 主控最小验证命令

```bash
cd apps/desktop-ui
node --test test/mechanical-taskpane.test.ts
npm test
npm run build
cd ../..
python3 scripts/check-file-size.py
```
