# 机械设计域 UI 第 51 轮：View > Workspace 子菜单（2026-12-25）

本轮把机械域 View 菜单中与工作区相关的既有项收拢到真实的 `工作区` 子菜单，使
`View > Workspace > Simplified Interface` 层级由共享菜单投影自然产生。所有条目都是既有
命令或既有 chrome action，不新增 CAD 命令、IPC、storage、action 或假功能。

## 1. 实现

- `apps/desktop-ui/src/domains/mechanical/menu.ts`
  - 新增 `VIEW_WORKSPACE` panel：id `mechanical.menu.view_workspace`，titleKey
    `mechanical.panel.workspace`。
  - 从 `VIEW_DISPLAY` 原样移动 6 项，保持 id、action、command、labelKey、icon 和相对顺序：
    `clean` → `tray` → `command_manager` → `task_pane` → `headsup_toolbar` →
    `simplified_interface`。
  - 末尾新增真实 `TOOLBAR` command 行：id `mechanical.menu.toolbar`，labelKey
    `draw.kind.toolbar`，icon `app`，command `TOOLBAR`。该命令已是共享
    `COMMAND_CATALOG` 与 `LOCAL_CHROME_COMMANDS` 的既有条目（快速访问工具栏显示），不是
    本轮新造。
  - `VIEW_WORKSPACE` 共 7 项，达到共享 `RIBBON_MENU_SUBMENU_MIN = 7`，由
    `ribbonMenuEntriesFor` 投影为 menu `kind: 'panel'` 的真实子菜单；`VIEW_DISPLAY` 保留
    `vscurrent`、`projection`、`grid` 3 个纯显示项，仍为内联 section。
  - View 菜单 panel 顺序为
    `view_display` → `view_workspace` → `view_standard` → `view_zoom`。
  - 菜单 checked 语义未改：`clean` / `tray` / `command_manager` / `task_pane` /
    `headsup_toolbar` / `simplified_interface` 仍走既有 store/action，TOOLBAR 仍无
    checked 状态。
- `crates/cad-ui-core/i18n/zh-CN.json`、`en.json`
  - 仅新增 `mechanical.panel.workspace`：zh「工作区」/ en「Workspace」。其余标签复用既有 key。
- `apps/desktop-ui/test/fixtures/mechanical-2024.json`
  - View 菜单 fixture 增加 `mechanical.menu.view_workspace`，反映真实 panel 顺序。
- 未修改 Rust、Corner、其它工作区/菜单/ribbon/Help Center 数据来源规则，也未改 CSS。

## 2. 测试更新（未运行）

- 新增 `apps/desktop-ui/test/mechanical-workspace-menu.test.ts`：
  - View 根菜单 panel 顺序；
  - 共享投影下 `VIEW_DISPLAY` 为 3 项 section、`VIEW_WORKSPACE` 为 7 项 panel，且子菜单内
    含 `View > Workspace > Simplified Interface`；
  - 6 个移动项的 id/labelKey/icon/action 与顺序、`VIEW_WORKSPACE` 7 项含 TOOLBAR；
  - TOOLBAR 是 `COMMAND_CATALOG` / `LOCAL_CHROME_COMMANDS` 既有共享命令，菜单内只有一条；
  - 菜单 item id 全局不重复，移动项不在 Display 重复出现；
  - Help Center 从真实菜单行派生 TOOLBAR（category `mechanical.menu.view`，hintKey
    `draw.kind.toolbar.hint`）；
  - 双目录 `mechanical.panel.workspace`、无新增 IPC/storage、`menu.ts` 与本 suite ≤1000 行。
- 更新 `mechanical-taskpane-toggle.test.ts`、`mechanical-commandmanager-toggle.test.ts`、
  `mechanical-view-orientation.test.ts`、`mechanical-domain.test.ts`、
  `mechanical-headsup.test.ts`、`mechanical-headsup-visible.test.ts`、
  `mechanical-simplified-interface.test.ts`、`mechanical-entrypoints.test.ts`：
  Display 改为 3 个纯显示项，工作区相关行改为从 `VIEW_WORKSPACE` 查找，并保留原 checked
  / action / 无 IPC 断言。
- `mechanical-menu-checked.test.ts`：将新增 `mechanical.menu.toolbar` 行加入“其余行保持
  plain menuitem（无 checked 状态）”断言。
- 更新 Help Center 精确计数（真实遍历值）：
  - `mechanical-help-center.test.ts`：真实条目 155 → **156**；候选 122 → **123**；
    catalog-backed 候选 8 → **9**；可见 hint 41 → **42**（33 + 9），缺失候选仍 **114**；
    可见 hint 列表与 backed 列表末尾加入 `TOOLBAR` / `draw.kind.toolbar.hint`。
  - `mechanical-help-simplified.test.ts`：同样按 156/123/9/42/114 更新。
  - `mechanical-simplified-commandmanager.test.ts`：Help 条目 155 → **156**。
- 保留原有简化界面、菜单 checked、Help Center、无新 IPC、i18n、CSS 与 ≤1000 行断言。

## 3. 验证状态（本 lane）

按任务要求**未运行任何测试/构建命令**，未使用系统截图工具：

- `node --test test/mechanical-workspace-menu.test.ts`：**NOT RUN**
- 上述机械菜单/Help Center 相关既有测试：**NOT RUN**
- `(cd apps/desktop-ui && npm test)`（`tsc --noEmit` + `node --test`）：**NOT RUN**
- `npm run build`：**NOT RUN**
- `python3 scripts/check-i18n.py` / `check-file-size.py`：**NOT RUN**
- 真实宿主菜单展开、hover/click 子菜单、键盘导航与截图：**NOT RUN / NOT VERIFIED**

## 4. 主控最小验证命令

```bash
cd apps/desktop-ui
node --test test/mechanical-workspace-menu.test.ts test/mechanical-domain.test.ts \
  test/mechanical-taskpane-toggle.test.ts test/mechanical-commandmanager-toggle.test.ts \
  test/mechanical-headsup.test.ts test/mechanical-headsup-visible.test.ts \
  test/mechanical-simplified-interface.test.ts test/mechanical-entrypoints.test.ts \
  test/mechanical-help-center.test.ts test/mechanical-help-simplified.test.ts \
  test/mechanical-simplified-commandmanager.test.ts
npm test
cd ../..
python3 scripts/check-i18n.py
python3 scripts/check-file-size.py
```

## 5. 未验证点 / 边界

- 未运行测试或构建，计数与投影结论来自源码静态推导；实际执行以主控命令为准。
- 未验证真实浏览器/桌面宿主中 View 下拉菜单里 `工作区` 子菜单的 hover 打开、飞行定位、
  键盘 ArrowRight/Enter、checked 勾选样式和窄窗口滚动；这些都是共享
  `RibbonMenuBar`/`ribbon-menu` 的既有行为，本轮只改变菜单数据。
- 未验证 `TOOLBAR` 点击后快速访问工具栏在真实宿主中的显示/隐藏（复用既有 shell 命令路径）。
- 未验证其它平台运行时与真实 GPU/像素；本轮不改变 Rust/Corner。
