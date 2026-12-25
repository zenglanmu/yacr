# 机械设计域 UI 第 21 轮：View 菜单显示/隐藏任务窗格（2026-12-25）

本轮落地：机械 View 菜单增加真实的“显示/隐藏任务窗格”入口。它不复用
`domainTray`（托盘）或 `commandManager`（CommandManager），而是新增
`SHELL_ACTIONS.taskPane = 'taskPane'`，由 `shell-value.ts` 的 `runAction`
直接调用既有 chrome-local session store
`domains/mechanical/taskpane-ui-store.ts` 的 `toggleCollapsed()`。没有新增 CAD
命令、IPC、持久化或第二个开关；dock 自身折叠按钮与菜单项共享同一个 store。

## 1. 改动

| 文件 | 内容 |
|---|---|
| `apps/desktop-ui/src/ribbon/actions.ts` | 新增 `taskPane: 'taskPane'`（chrome-local，无 router 命令/宿主载荷） |
| `apps/desktop-ui/src/domains/mechanical/menu.ts` | `VIEW_DISPLAY` 在 `command_manager` 之后追加 `mechanical.menu.task_pane`（icon `menu`，action `SHELL_ACTIONS.taskPane`） |
| `apps/desktop-ui/src/shell/shell-value.ts` | `runAction` 新增 `action === 'taskPane'` 分支，调用 `toggleCollapsed()` |
| `crates/cad-ui-core/i18n/{zh-CN,en}.json` | 新增 `mechanical.menu.task_pane`：zh“显示/隐藏任务窗格”/en“Show/Hide Task Pane” |
| `apps/desktop-ui/test/mechanical-taskpane-toggle.test.ts` | 新增契约：菜单行/顺序与条数（7 项）、`runAction` 分支与无 IPC/命令/storage、store 折叠/展开语义、dock 仍用同一 store、i18n、≤1000 |

## 2. 行为边界

- 折叠清空 `openContent`；再次展开恢复 rail，抽屉保持关闭（既有 store 语义不变）。
- Task Pane 因无文档被 dock 的门禁隐藏时，菜单仍切 store；文档可见后按其状态显示。
- 不新增命令/IPC/存储；不改 Task Pane 组件、内容面板、右键菜单、托盘与停靠结构。
- 不涉及 Rust、Help、RowMenu、Corner 改动。

## 3. 验证

本轮按任务约束**未运行任何测试/构建命令**（交由主控执行），因此：

```text
(cd apps/desktop-ui && node --test test/mechanical-taskpane-toggle.test.ts)   NOT RUN
(cd apps/desktop-ui && node --test test/mechanical-taskpane.test.ts)          NOT RUN
(cd apps/desktop-ui && node --test test/mechanical-commandmanager-toggle.test.ts) NOT RUN
python3 scripts/check-i18n.py                                                  NOT RUN
python3 scripts/check-file-size.py                                             NOT RUN
(cd apps/desktop-ui && npm test)                                               NOT RUN
```

已做的静态核对（非测试/构建）：两个 JSON 目录可被 `json.load` 解析且键集一致。
运行时视觉/真实 GPU 证据 **NOT VERIFIED**。
