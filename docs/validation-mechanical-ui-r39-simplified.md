# 机械设计域 UI 复刻第 39 轮：Simplified Interface（2026-12-25）

本轮按参考的 Simplified Interface 语义增加**可切换的简化界面模式**，只落地本构建真实可用的
子集：一个 chrome-local 持久化偏好、View 菜单行与勾选状态、Heads-up 工具栏真实 10 项子集、
机械状态栏只读 chip。**不伪造**官方 Task Pane 的 3DEXPERIENCE / Design Library 等页签，也不
隐藏或改动现有 Task Pane 入口。

**运行验证**：本实施 lane 按任务约束**没有运行任何测试/构建命令，也没有使用截图工具**；以下
验证状态全部为 **NOT RUN**，由主控在合入前执行并记录结果。

## 1. 实现范围

| 文件 | 改动 |
|---|---|
| `apps/desktop-ui/src/domains/mechanical/simplified-interface-store.ts`（新） | 单一 versioned localStorage key `yacr.mechanical.simplifiedInterface`，payload `{version:1,simplified:boolean}`；默认 `false`；安全 hydrate（缺失/抛错/坏 JSON/错 version/非布尔 → false）；`set`/`toggle` 仅真实变化写、重复不写；`reset` 清键；所有访问 try/catch；发布冻结快照；无 React/IPC/命令/其它 key。 |
| `apps/desktop-ui/src/ribbon/actions.ts` | 新增 `SHELL_ACTIONS.simplifiedInterface = 'simplifiedInterface'`；无新 CAD 命令、无 IPC。 |
| `apps/desktop-ui/src/shell/shell-value.ts` | `runAction` 新增 `else if (action === 'simplifiedInterface') toggleSimplifiedInterface();`；该分支不发送 command/IPC。 |
| `apps/desktop-ui/src/domains/mechanical/menu.ts` | `VIEW_DISPLAY` 在 `mechanical.menu.headsup_toolbar` 后新增 `mechanical.menu.simplified_interface`：labelKey 同 id、icon `view`、action `SHELL_ACTIONS.simplifiedInterface`、无 command、无 pendingKey。 |
| `apps/desktop-ui/src/domains/mechanical/menu-state.ts` | `mechanicalMenuChecked` 新增该行 checked = `simplifiedInterfaceSnapshot().simplified`。 |
| `apps/desktop-ui/src/domains/ui/DomainMenuBar.tsx` | 机械域新增对 simplified store 的 `useSyncExternalStore` 订阅（其它域保持 no-op/常量；hook 无条件且在 early return 前）。 |
| `apps/desktop-ui/src/domains/mechanical/headsup.ts` | 新增 `MECHANICAL_HEADSUP_SIMPLIFIED_EXCLUDED_GROUPS = ['appearance','scene','viewSettings']`、`headsupSimplifiedExcluded`、`headsupSimplifiedItems`（纯过滤、不改输入、不注册新行）。 |
| `apps/desktop-ui/src/domains/mechanical/HeadsUpToolbar.tsx` | 订阅 simplified（boolean selector），在现有 order + hidden 过滤之后生成 `renderedItems = simplified ? headsupSimplifiedItems(visibleItems) : visibleItems`；简化态过滤掉 3 个真实项、保留其余 10 项；off 恢复 13 项；overall visible / Corner / 自定义 dialog / 菜单逻辑保持；simplified 开启时关闭已打开的 view-settings portal。 |
| `apps/desktop-ui/src/components/StatusBar.tsx` + `apps/desktop-ui/src/domains/mechanical/mechanical-status.css` | 机械域且 simplified=true 时渲染只读 `<output class="statusbar__mech-chip statusbar__mech-simplified">`，文案复用 `mechanical.menu.simplified_interface`；样式限定 `:root[data-domain="mechanical"]`。 |
| `crates/cad-ui-core/i18n/{zh-CN,en}.json` | 仅新增 `mechanical.menu.simplified_interface`：zh“简化界面”/en“Simplified Interface”；无双目录漂移。 |
| `docs/validation-mechanical-ui-r39-simplified.md`（新） | 本文件。 |

未改 Rust 命令/协议，未改 Corner，未改 Task Pane 组件/入口/页签存储。

## 2. 简化模式的真实子集

1. **Heads-up 工具栏**：`simplified=true` 时按 group 剔除 `appearance`（`MATERIALS`）、
   `scene`（`sceneManager`）、`viewSettings`（`GRID`/`UCSICON` 菜单）三个真实项，剩 10 项：
   `fit, previous, section, isometric, style, hide_show, orbit, pan, zoomin, zoomout`。
   过滤发生在现有 `headsupOrderedItems(orderSnapshot.order)` 与 hidden 过滤之后，因此：
   - 持久化 order 仍然拥有全部 13 行，简化态按同一顺序渲染剩余 10 项；
   - hidden store 仍拥有全部 13 行；隐藏项在简化态同样不显示；
   - overall `View (Heads-Up)` 开关、Confirmation Corner、自定义 dialog、下拉菜单各有自己的门控，
     不受 simplified 影响；
   - `simplified=false` 时回到原 13 项渲染；`MECHANICAL_HEADSUP_ITEMS` 行模型始终 13 项。
   - Customize 对话框仍列出全部 13 个真实项（含被 simplified 隐藏的 3 项），可勾选/取消；
     取消勾选会写入 hidden store，但 simplification 开启时该 3 项仍不渲染。关闭 simplified 后
     hidden store 的状态照常生效。这是本轮有意的真实子集行为，不是伪造的比 Simplified 更宽的页签。
2. **机械状态栏**：只在 `data-domain="mechanical"` 且 simplified=true 显示 `简化界面` /
   `Simplified Interface` 只读 chip；off 时不渲染。其它域（DomainStatusBar 的 BIM/concept）
   不受影响。
3. **不做 Task Pane Simplified 页签**：官方 4 个页签包含 3DEXPERIENCE、Design Library 等本构建
   没有真实内容的入口；本构建保持现有 Task Pane 入口与页签列表不变，不新增假按钮或假面板。

## 3. 测试改动

- 新增 `apps/desktop-ui/test/mechanical-simplified-interface.test.ts`：store 默认/持久化/
  hydrate/坏数据/抛错/仅一 key/无 React+DOM+IPC；View 行与 action/checkmark/runAction；
  Heads-up 精确 10 项、order/hidden 保留、off 恢复 13；Corner/dialog/menu 不动；状态栏 chip
  与 CSS 作用域；i18n 双目录；文件行数 ≤1000。
- 更新既有测试（仅因新增 action/菜单行/过滤变量/Help Center 条目计数，未放宽断言）：
  - `mechanical-headsup.test.ts`、`mechanical-headsup-visible.test.ts`、
    `headsup-customize.test.ts`、`headsup-drag-in.test.ts`、`headsup-drag-out.test.ts`、
    `headsup-reorder.test.ts`：工具栏渲染源断言改为 `renderedItems`，同时保留 order/hidden/
    Corner 原有断言。
  - `mechanical-menu-checked.test.ts`：DomainMenuBar 订阅数 6→7，并新增 simplified 订阅与
    `simplifiedInterfaceSnapshot()` 断言。
  - `mechanical-taskpane-toggle.test.ts`、`mechanical-domain.test.ts`、
    `mechanical-headsup-visible.test.ts`：View display 行数 8→9，尾部加入
    `mechanical.menu.simplified_interface`，并校验其头两项不变。
  - `mechanical-help-center.test.ts`：真实条目 152→153，缺失 hint 候选 111→112，无 hintKey
    候选 119→120；explicit 33 / backed 8 / visible 41 不变。
  - `mechanical-entrypoints.test.ts`：新 action 在 `SHELL_ACTIONS` 中，实际无需改断言；本轮未改
    该文件。

## 4. 主控最小验证命令（本轮未执行）

```bash
(cd apps/desktop-ui && node --test \
  test/mechanical-simplified-interface.test.ts \
  test/mechanical-headsup.test.ts \
  test/mechanical-headsup-visible.test.ts \
  test/headsup-customize.test.ts \
  test/headsup-drag-in.test.ts \
  test/headsup-drag-out.test.ts \
  test/headsup-reorder.test.ts \
  test/mechanical-menu-checked.test.ts \
  test/mechanical-help-center.test.ts \
  test/mechanical-help-search-hints.test.ts \
  test/mechanical-domain.test.ts \
  test/mechanical-taskpane-toggle.test.ts \
  test/mechanical-commandmanager-toggle.test.ts \
  test/mechanical-entrypoints.test.ts \
  test/mechanical-scene-manager-action.test.ts \
  test/statusbar.test.ts \
  test/application-menu.test.ts)
(cd apps/desktop-ui && npm test)   # 含 tsc --noEmit 全量前端测试
(cd apps/desktop-ui && npm run build)
python3 scripts/check-i18n.py
python3 scripts/check-file-size.py
python3 scripts/check-file-naming.py
```

## 5. 未验证点与剩余差距

- **NOT RUN**：上述全部前端测试/类型检查/构建、`check-i18n.py`、`check-file-size.py`；没有
  运行真实宿主，也没有截图/DOM 证据。UI 视觉、状态栏在窄屏的 chip 截断、真实交互路径
  （View 菜单点击 → 工具栏 10 项 → 状态栏 chip）均未运行验证。
- 官方有文档时入口为 `View > Workspace > Simplified Interface`，无文档时为
  `View > Simplified Interface`；本构建只有 View > Display 下的一行，未按文档状态拆分子菜单。
- 官方 Simplified 还影响 CommandManager 页签与 Task Pane 4 个页签；本轮按任务约束**未做**
  CommandManager 页签简化，也**未做** Task Pane Simplified 页签（本构建无 3DEXPERIENCE /
  Design Library 真实内容，不伪造）。
- 简化模式当前仅过滤 Heads-up 工具栏并按上述方式显示状态栏 chip；未隐藏其他 ribbon/menu 行。
- 状态栏 chip 只在共享 `StatusBar`（cad2d/mechanical 使用）的机械域分支显示；未扩展到
  `DomainStatusBar` 的其它域。
- 真机平台（Windows/macOS/Android/Web）运行时、真实 GPU/像素、DPI 与无障碍朗读均 NOT VERIFIED。
