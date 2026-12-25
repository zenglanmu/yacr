# 机械设计域 UI 复刻第 25 轮：Heads-up 场景入口（2026-12-25）

本轮给机械设计域的浮动 Heads-up 视图工具栏加入真实的“场景”入口：点击后把左侧
管理器切到 `DisplayManager`（显示管理器）、确保左侧托盘显示，并选中其“场景”页。
整个过程是 chrome-local session 状态，不发送 CAD 命令、不走 IPC、不写存储。

## 1. 本轮改动

| 文件 | 内容 |
|---|---|
| `apps/desktop-ui/src/domains/mechanical/display-manager-store.ts`（新） | DisplayManager 当前页的 session store：默认 `appearance`；`displayManagerTabSnapshot` / `subscribeDisplayManagerTab` / `setDisplayManagerTab` / `resetDisplayManagerTab`；不可变快照、幂等切换、未知页忽略；无 storage/DOM/IPC/命令/React |
| `apps/desktop-ui/src/domains/mechanical/MechanicalDisplayManager.tsx` | 改用 `useSyncExternalStore` 读写上述 store；保留 `tablist`/`tab`/`tabpanel`、`aria-selected`/`aria-controls`/`aria-labelledby`/`tabIndex` 与 Home/End/Left/Right 键盘语义 |
| `apps/desktop-ui/src/domains/mechanical/display-manager.ts` | 仅更新文件头注释（选中页由 session store 持有），页签模型不变 |
| `apps/desktop-ui/src/ribbon/actions.ts` | 新增 `SHELL_ACTIONS.sceneManager = 'sceneManager'`；不新增其它 action |
| `apps/desktop-ui/src/shell/shell-value.ts` | `runAction` 增加 `sceneManager` 分支：`setMechanicalManager('mechanical.display')` → `setTrayHidden(false)` → `setDisplayManagerTab('scenes')`；无 CAD 命令/IPC/存储 |
| `apps/desktop-ui/src/domains/mechanical/headsup.ts` | `HeadsUpGroup` 增加 `scene`（appearance 后、viewSettings 前）；`ViewButton` 增加可选 `action?: string`；新增第 13 项 `mechanical.headsup.scene`：`labelKey: 'concept.panel.scenes'`、`icon: 'image'`、`group: 'scene'`、`action: SHELL_ACTIONS.sceneManager`，无 command/standardView/menu |
| `apps/desktop-ui/src/domains/mechanical/HeadsUpToolbar.tsx` | 按钮 enabled 计算对 `button.action` 放行（不走 `canCommand`）；点击在 standardView/command 之后走通用 `shell.runAction(button.action)`；其它 12 项、菜单、aria、Corner 保持 |
| `apps/desktop-ui/test/mechanical-headsup.test.ts` | 13 项顺序/分组/分隔符、scene 行 label/icon/action、通用 action 分支、i18n（复用 `concept.panel.scenes`）、无硬编码 token |
| `apps/desktop-ui/test/mechanical-domain.test.ts` | Heads-up 13 项与 scene 行断言；每行恰一个激活 token（新增 action）；action 属 `SHELL_ACTIONS` |
| `apps/desktop-ui/test/mechanical-entrypoints.test.ts` | 新增 scene 行是已知 chrome-local shell action 的断言 |
| `apps/desktop-ui/test/mechanical-display-manager.test.ts` | store 默认/切换/订阅/幂等/未知页忽略/remount 保持；组件改用 `useSyncExternalStore`（无 `useState`）；store 无 storage/DOM/IPC/命令/React；行数上限 |
| `apps/desktop-ui/test/mechanical-headsup-view-settings.test.ts` | 同步头部 13 项；scene 为独立 shell-action 组而非菜单；view-settings 菜单仍只有两项 |
| `apps/desktop-ui/test/mechanical-scene-manager-action.test.ts`（新） | `SHELL_ACTIONS.sceneManager` 与不新增 CAD 命令；三个真实 store（manager/tray/tab）的设置与幂等；`runAction` 分支顺序与无 IPC/命令/存储；行数上限 |

**i18n**：场景按钮复用既有 `concept.panel.scenes`（zh-CN `场景` / en `Scenes`），
不新增 key，两个目录未改。**不变**：Rust、HelpHints、Corner、其它 12 个 Heads-up 项、
两个既有菜单（隐藏/显示、视图设置）及 DisplayManager 的既有页签/面板结构未改。

## 2. 证据边界（实现子智能体未运行测试/构建）

按本轮分工要求，实现子智能体**没有运行任何测试或构建命令**，也没有使用系统截图工具。
因此本文件仅为源码/契约层实现说明；类型检查、测试、构建、真实宿主 DOM 与交互均为
**NOT RUN / NOT VERIFIED**。

主控最小验证命令：

```bash
cd apps/desktop-ui
node --test test/mechanical-headsup.test.ts test/mechanical-headsup-view-settings.test.ts \
  test/mechanical-domain.test.ts test/mechanical-entrypoints.test.ts \
  test/mechanical-display-manager.test.ts test/mechanical-scene-manager-action.test.ts \
  test/mechanical-taskpane-toggle.test.ts
npm test
cd ../..
python3 scripts/check-i18n.py
python3 scripts/check-file-size.py
python3 scripts/check-architecture.py
```

未验证点：
- 未运行 `tsc --noEmit` / `npm test` / `npm run build`，TypeScript 类型与打包结果 **NOT RUN**。
- 未在真实宿主中点击 Heads-up 场景按钮：左侧托盘显示、管理器切换、DisplayManager
  自动选中“场景”页及后续重挂载后的页签保持 **NOT VERIFIED**（仅 store/源码契约测试）。
- 按钮在托盘隐藏/无文档/窄宽度/深色主题下的视觉与焦点/键盘行为 **NOT VERIFIED**。
- `ScenesBody` 在由该入口打开时的真实命令与宿主效果 **NOT VERIFIED**。
- Windows/macOS/Android/Web 运行时 **NOT VERIFIED**。
