# 机械设计域 FeatureManager component/body 行右键菜单（第 21 轮，2026-12-25）

本轮为机械 FeatureManager 的 **component 行与 body 行**增加真实右键菜单。Feature 行的
六项菜单（编辑/抑制/解除/回滚/恢复/删除）及其悬浮工具栏保持原行为；新增菜单复用共享
`ContextMenu`，只呈现三个既有真实命令，不新增命令、IPC、存储或 i18n 键。

## 1. 改动

| 文件 | 内容 |
|---|---|
| `apps/desktop-ui/src/domains/mechanical/row-context-menu.ts` | 新纯 helper：`isRowContextMenuTarget` 只接受 `component`/`body`；`buildRowContextMenu(row, canCommand)` 按固定顺序生成三项共享 `ContextMenuModel`：外观 `MATERIALS`（key `mechanical.item.appearance`，icon `palette`）、隐藏 `HIDEOBJECTS`（`draw.kind.hideobjects`，`eyeOff`）、缩放对象 `ZOOM OBJECT`（`toolbar.zoom_object`，`fit`）。每项保留真实命令，`enabled` 由 `canCommand(command)` 决定；其它行返回 `null`。`rowContextMenuCommand` 仅在条目可用且命令非空时返回命令。 |
| `apps/desktop-ui/src/domains/mechanical/MechanicalTree.tsx` | component/body 行 `li` 增加 `onContextMenu`：阻止默认菜单与冒泡，立即关闭 feature/rollback 菜单，经既有 `selectRow([row.id])` 选中该行，**await 成功**后才以事件 `clientX/clientY` 打开共享 `ContextMenu`（同一 `menu` 状态，`rowMenu: true`）。`rowMenuRequestRef` 计数 + 文档标签复核处理重复右键、文档切换、快捷菜单关闭等异步竞态；`selectRow` 改为返回 `Promise<boolean>`，失败不打开菜单。`runRowMenu` 关闭菜单后经 `rowContextMenuCommand` 复核可用性，再 `shell.runCommand(command)`；不本地改选择/状态、不宣称成功、不调用 IPC。Feature 菜单与 rollback 菜单源码路径不变；`FeatureContextToolbar` 的既有 `hidden={menu !== null || ...}` 因而对行菜单同样生效。 |
| `apps/desktop-ui/test/mechanical-row-context-menu.test.ts` | 新增契约测试：三项顺序/命令/key/icon/`canCommand` enabled、disabled 保留命令、只 component/body、与选择上下文工具栏复用同一组真实动作、组件异步选择→打开、关闭/重复右键/文档切换竞态、`onRun` 只走 `shell.runCommand`、disabled 不执行、无新命令/IPC/存储/i18n、菜单互斥与工具栏隐藏、文件 ≤1000 行。 |

未修改 Rust、Help、`TaskPaneToggle`、Corner、i18n 目录或既有 feature 菜单 helper；未新增命令/IPC/存储。

## 2. 验证状态

本轮实现子智能体按分工**未运行**任何测试或构建命令，也**未使用**任何系统截图工具：

```text
cd apps/desktop-ui && node --test test/mechanical-row-context-menu.test.ts   NOT RUN (本轮未运行)
cd apps/desktop-ui && npm test                                               NOT RUN (本轮未运行)
cd apps/desktop-ui && npm run build                                          NOT RUN (本轮未运行)
python3 scripts/check-file-size.py                                           NOT RUN (本轮未运行)
```

主控可执行的最小验证命令：

```bash
(cd apps/desktop-ui && node --test test/mechanical-row-context-menu.test.ts test/feature-tree-menu.test.ts test/mechanical-tree-context-toolbar.test.ts test/mechanical-tree-structure.test.ts test/mechanical-tree-selection.test.ts)
(cd apps/desktop-ui && npm test)
(cd apps/desktop-ui && npm run build)
python3 scripts/check-file-size.py
```

## 3. 未验证点

- 新增/受影响的 Node 契约测试、`tsc --noEmit`、Vite 构建、`check-file-size.py`：**NOT RUN**（由主控执行）。
- 真实宿主中右键选择后菜单的真实打开时序、右键坐标定位、点击 `MATERIALS`/`HIDEOBJECTS`/`ZOOM OBJECT` 的宿主往返与撤销/拒绝行为：**NOT VERIFIED**（仅源码/纯模型契约覆盖）。
- 与其它弹出菜单（如视图/图层菜单）同时打开时的实际 UI 叠放与焦点行为：**NOT VERIFIED**（仅保证本组件内共享单一 `menu` 状态）。
- Windows/macOS/Android/Web 运行时：**NOT VERIFIED**。
