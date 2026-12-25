# 机械 FeatureManager component/body 行右键菜单属性入口（第 22 轮，2026-12-25）

本轮在第 21 轮已有的 component/body 行右键菜单末尾增加第四项“属性”，复用选择上下文
工具栏的 chrome-local `SHELL_ACTIONS.properties` action 打开既有 Properties 面板。不新增
路由器命令、IPC、存储键或 i18n 键；Feature 行六项菜单与其悬浮工具栏行为不变。

## 1. 改动

| 文件 | 内容 |
|---|---|
| `apps/desktop-ui/src/domains/mechanical/row-context-menu.ts` | `ROW_CONTEXT_MENU_ITEMS` 增加稳定 id `mechanical.row_menu.properties`；`buildRowContextMenu` 在原有外观/隐藏/缩放三项之后追加属性项：`key: 'properties.panel'`、`icon: 'properties'`、`command: null`、`enabled: true`（chrome-local，不受 `canCommand` 门控）。导出 `isRowContextMenuProperties(itemId)` 供组件区分 action 路径；`rowContextMenuCommand` 对属性项恒返回 `null`，命令项逻辑不变。 |
| `apps/desktop-ui/src/domains/mechanical/MechanicalTree.tsx` | 导入 `isRowContextMenuProperties` 与既有 `SHELL_ACTIONS`；`runRowMenu` 仍先 `closeRowMenu()` 并校验 `target.rowMenu`，命中属性项时调用 `shell.runAction(SHELL_ACTIONS.properties)` 后返回；其余项继续 `rowContextMenuCommand` 复核后 `shell.runCommand`。不本地改选择、不宣称成功、不新增 `invoke`/`cad_command`。行菜单仍只绑定 component/body 行的 `onContextMenu`，选择/竞态/互斥/工具栏隐藏逻辑保持不变。 |
| `apps/desktop-ui/test/mechanical-row-context-menu.test.ts` | 契约更新为四项顺序/命令（属性项命令为 `null`）/key/icon/enabled；验证 `canCommand` 仍只驱动三个命令项且 disabled 保留命令、属性项恒启用；属性项与选择上下文工具栏第四项复用同一 `properties.panel`/`properties`/`SHELL_ACTIONS.properties`；源码断言属性项走 `runAction` 且不进入 `runCommand`、无新 IPC/存储/i18n；保留选择前打开、竞态、菜单互斥、工具栏隐藏与文件 ≤1000 行断言。 |

未修改 Rust、Help、Corner、Feature 菜单 helper、i18n 目录或 `selection-context-toolbar`；未新增
命令、IPC 或存储。

## 2. 验证状态

本轮实现子智能体按分工**未运行**任何测试或构建命令，也**未使用**系统截图工具：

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

- 新增/受影响的 Node 契约测试、`tsc --noEmit`、Vite 构建、`check-file-size.py`：**NOT RUN**
  （由主控执行）。
- 真实宿主中右键选择后点击“属性”打开 Properties 面板、面板内容与宿主真实读取的往返：
  **NOT VERIFIED**（仅纯模型与源码契约覆盖）。
- 真实宿主中 `palettesAvailable=false` 载体（如 Web 查看器）上的属性项显示/行为：**NOT VERIFIED**；
  本轮按任务约定让 helper 恒为启用，未接线 `palettesAvailable` 门控。
- Windows/macOS/Android/Web 运行时：**NOT VERIFIED**。
