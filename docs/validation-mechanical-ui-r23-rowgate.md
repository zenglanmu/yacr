# 机械 FeatureManager component/body 行右键菜单属性入口的载体门控（第 23 轮，2026-12-25）

本轮修复第 22 轮 gap：component/body 行右键菜单第 4 项“属性”在
`palettesAvailable=false` 的载体（Web 只读查看器 / 无面板载体）上仍显示可点。现在属性项
与选择上下文工具栏使用同一条载体规则：只有载体提供面板时启用；前 3 项外观/隐藏/缩放
仍只受 `canCommand` 控制。不新增路由器命令、IPC、存储键或 i18n 键；不改 Rust、
ViewSettings、MenuChecked、Corner 或 Feature 行菜单。

## 1. 改动

| 文件 | 内容 |
|---|---|
| `apps/desktop-ui/src/domains/mechanical/row-context-menu.ts` | `buildRowContextMenu(row, canCommand, palettesAvailable = true)` 新增可选第三参数（默认真实宿主 `true`）；第 4 项属性 `enabled: palettesAvailable === true`，`command` 仍为 `null`、key/icon/id/顺序不变；前 3 项完全不变；`rowContextMenuCommand` 对属性项仍恒返回 `null`。 |
| `apps/desktop-ui/src/domains/mechanical/MechanicalTree.tsx` | 渲染行菜单时传真实 `shell.palettesAvailable`：`buildRowContextMenu(menu.row, shell.canCommand, shell.palettesAvailable)`。`runRowMenu` 命中属性项先检查 `item.enabled !== true` 则安全 `return`（不关闭菜单、不调用 action）；启用时才 `closeRowMenu()` 后 `shell.runAction(SHELL_ACTIONS.properties)` 并返回。其余命令项保持 `rowContextMenuCommand` 复核后 `shell.runCommand`。 |
| `apps/desktop-ui/test/mechanical-row-context-menu.test.ts` | 新增：`palettesAvailable=false` 时 component/body 两行均保留四项顺序、前 3 项仍启用、属性项 `enabled=false` 且 key/icon/`command:null` 不变；`true` 与省略参数（真实宿主默认）时属性项启用；`runRowMenu` 源码断言属性分支先检查 `item.enabled`，disabled 返回且在关闭/action 之前，enabled 关闭后走 `runAction`，命令项仍走 `rowContextMenuCommand`/`runCommand`。组件源码断言传真实 `shell.palettesAvailable` 且不移除该参数。既有四项/竞态/互斥/选择/无新 IPC 存储 i18n/≤1000 行断言保留。 |

## 2. 验证状态

本轮实现子智能体按分工**未运行**任何测试或构建命令，也**未使用**系统截图工具：

```text
(cd apps/desktop-ui && node --test test/mechanical-row-context-menu.test.ts)   NOT RUN (本轮未运行)
(cd apps/desktop-ui && npm test)                                                NOT RUN (本轮未运行)
(cd apps/desktop-ui && npm run build)                                           NOT RUN (本轮未运行)
python3 scripts/check-file-size.py                                              NOT RUN (本轮未运行)
```

主控可执行的最小验证命令：

```bash
(cd apps/desktop-ui && node --test test/mechanical-row-context-menu.test.ts test/selection-context-toolbar.test.ts test/mechanical-tree-context-toolbar.test.ts test/mechanical-tree-structure.test.ts test/mechanical-tree-selection.test.ts)
(cd apps/desktop-ui && npm test)
(cd apps/desktop-ui && npm run build)
python3 scripts/check-file-size.py
```

## 3. 未验证点

- 上述 Node 契约测试、`tsc --noEmit`、Vite 构建、`check-file-size.py`：**NOT RUN**（由主控执行）。
- 真实宿主 `native-below`（`palettesAvailable=true`）上右键“属性”打开 Properties 面板的
  端到端点击与面板内容：**NOT VERIFIED**（本轮仅纯模型与源码契约，且按分工未运行测试）。
- `palettesAvailable=false` 载体（Web 只读查看器）上属性项的 DOM disabled 渲染、键盘跳过与
  不可点击的运行时行为：**NOT VERIFIED**（模型层禁用与源码早退已覆盖，未进行浏览器/宿主运行）。
- Windows/macOS/Android/Web 运行时：**NOT VERIFIED**。
