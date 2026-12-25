# 机械设计域 UI 复刻第 21 轮：Help 帮助中心 / 命令参考（2026-12-25）

本轮为机械域 Help 菜单增加真实的帮助中心窗口：搜索并查看/运行 ribbon 与菜单中
真实存在的 command/action 行，不新增 CAD 命令、IPC、存储键或第二套分发路径。

## 1. 落地内容

| 文件 | 内容 |
|---|---|
| `apps/desktop-ui/src/domains/mechanical/mechanical-help.ts` | 纯数据 helper：从 `MECHANICAL_RIBBON_TABS` 与 `MECHANICAL_MENU` 的 tabs/panels/items 以及 split button 的 `variants` 收集带 `command` 或 `action` 的真实 `RibbonItem`，按 `kind+value` 去重并保留第一处 `id`/`labelKey`/`icon`；条目带 `category`（首个来源 tab/menu `labelKey`）与静态 `search` 文本；类别由条目派生；提供查询、分类+大小写不敏感搜索、按共享 `canCommand` 判定 Run 可用性。 |
| `apps/desktop-ui/src/domains/mechanical/help-center-store.ts` | session 存储：`open` 默认 `false`，`openHelpCenter`/`closeHelpCenter`/`toggleHelpCenter`/`helpCenterSnapshot`/`subscribeHelpCenter`/`resetHelpCenter`；无 storage/DOM/IPC/React。 |
| `apps/desktop-ui/src/domains/mechanical/MechanicalHelpCenter.tsx` | body portal 对话框：`role=dialog`/`aria-modal`/标题/关闭（复用 `layers.close`）、搜索框、类别过滤、滚动列表、每行图标/标签/只读 token/Run；命令经 `shell.runCommand` 且由 `shell.canCommand` 禁用，action 经 `shell.runAction`；运行后关闭；空结果提示；Escape/backdrop/关闭；打开聚焦搜索框、Tab 留在对话框内、卸载恢复原焦点；自身 gate 机械域/非 viewer/桌面布局/打开状态。 |
| `apps/desktop-ui/src/domains/mechanical/mechanical-help-center.css` | 新建机械域作用域样式（`z-index: 74` 固定浮层，不占布局，不改停靠/画布几何）；列表滚动、搜索框、disabled、`:focus-visible`。 |
| `apps/desktop-ui/src/domains/mechanical/menu.ts` | Help 菜单 `HELP_APP` 增加 `mechanical.menu.help_center`（`info`，`SHELL_ACTIONS.helpCenter`）；保留 About。 |
| `apps/desktop-ui/src/ribbon/actions.ts` | 新增 chrome-local `SHELL_ACTIONS.helpCenter = 'helpCenter'`。 |
| `apps/desktop-ui/src/shell/shell-value.ts` | `runAction` 增加 `helpCenter` 分支，切换 help-center store。 |
| `apps/desktop-ui/src/components/Workspace.tsx` | 单点挂载 `<MechanicalHelpCenter />`。 |
| `crates/cad-ui-core/i18n/{zh-CN,en}.json` | 新增 9 个机械 Help 相关 key（menu/title/categories/category all/search/placeholder/results/empty/run），双目录同步。 |
| `apps/desktop-ui/test/mechanical-help-center.test.ts` | 新测试：数据去重/命令+动作/类别/搜索、store、Help 菜单项、shell action、Workspace 单挂载、对话框结构/aria/搜索/过滤/运行分流/disabled/Escape/关闭、无新命令 IPC storage、i18n、CSS、≤1000 行。 |

## 2. 行为

- Help > Help Center 打开窗口；Help > About 保持原样。
- 列表覆盖全部真实 command/action 行（同一 token 只出现一次，例如 `LINE` 取 ribbon 行的
  标签/图标，`MATERIALS` 多处出现只保留一处；`mechanical.help_center` 自身作为真实
  chrome action 也可出现在列表中）。
- 搜索匹配本地化标签、行 id、labelKey 与 command/action token；类别复用 ribbon/menu
  的 tab labelKey；无匹配显示空状态。
- Run 按钮：命令按 `shell.canCommand` 判定；action 可用；点击后经共享 shell 分发并关闭窗口。
- 不新增 CAD 命令、IPC、浏览器存储或除 `helpCenter` 之外的 shell action。

## 3. 本轮验证

按本轮实施约束（并行子智能体不运行任何测试/构建命令、不使用系统截图工具）：

```text
(cd apps/desktop-ui && node --test test/mechanical-help-center.test.ts)     NOT RUN
(cd apps/desktop-ui && npm test)                                            NOT RUN
(cd apps/desktop-ui && npm run build)                                       NOT RUN
python3 scripts/check-i18n.py                                               NOT RUN
python3 scripts/check-file-size.py                                          NOT RUN
```

仅做了静态检查：新增 i18n key 在 zh-CN 与 en 两个目录均存在且键集一致（10607 keys）；
未运行 tsc、Node 测试、Vite 构建或任何 Rust 构建。

## 4. 未验证点

- Node 运行时行为（数据 helper 实际遍历全部机械菜单项、store 订阅、测试套件本身）未运行。
- `npm test` 全量（tsc 类型检查 + 既有测试回归）未运行；尤其是新增组件与既有
  Workspace/DOM 测试的兼容性。
- `npm run build` 未运行；CSS 与 portal 组件在实际 WebKit/WebView 中的渲染、滚动、
  焦点环、Escape/backdrop、焦点恢复未做运行时验证。
- 真实宿主（Weston/lavapipe、真实 GPU、OS 键鼠/IME、Windows/macOS/Android/Web）
  一律未验证。
- 帮助中心列表是否应在视觉上与参考软件一致未做截图对照。
