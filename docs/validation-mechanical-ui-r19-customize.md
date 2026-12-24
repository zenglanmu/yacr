# 机械设计域 UI 复刻第 19 轮：CommandManager 页签右键 Customize 对话框（2026-12-25）

第 19 轮给机械 CommandManager 的页签右键菜单增加真实的 `Customize CommandManager...`
对话框。它只编辑 `ribbon-display-store` 的 **session 展示状态**（页签可见性/顺序、大按钮
带文字、启用 CommandManager、恢复默认），不写文档、storage、IPC，也不新增 CAD 命令。
菜单行 id `ribbon-customize-commandmanager`，新文案键 `ribbon.customize_commandmanager`
（zh “自定义 CommandManager...” / en “Customize CommandManager...”），双目录同步。

## 1. 改动文件

| 文件 | 内容 |
|---|---|
| `apps/desktop-ui/src/domains/ui/CommandManagerCustomizeDialog.tsx` | 新模态对话框：`createPortal` 到 `document.body`，`role="dialog"`/`aria-modal`/`aria-labelledby`；按 `orderedRibbonTabs(tabs, snapshot.order)` 列出真实页签，逐行 checkbox（`ribbonTabVisibilityItems` 的最后可见守卫 + `toggleRibbonTabVisibility`/`setHiddenIds`）、上移/下移（`moveRibbonTabOrder`/`setTabOrder`，边界 disabled）；`使用大按钮带文字`（`toggleLargeButtons`）、`启用 CommandManager`（`setCommandManagerEnabled`）、`恢复默认页签设置`（`resetRibbonDisplayState`，`ribbonResetItem` 决定 disabled）；关闭按钮/Escape/backdrop；挂载聚焦、卸载恢复原焦点 |
| `apps/desktop-ui/src/domains/ui/commandmanager-customize.css` | 机械作用域 CSS（`:root[data-domain="mechanical"]`）：backdrop/模态布局、列表滚动、checkbox/按钮 disabled、`:focus-visible`、紧凑宽度媒体查询；不重定义共享 `--ribbon-*` |
| `apps/desktop-ui/src/domains/ui/ribbon-tab-customize.ts` | 纯 helper：`RIBBON_CUSTOMIZE_ITEM_ID`、`RIBBON_CUSTOMIZE_KEY`、`ribbonCustomizeItem()`（`command: null`、`enabled: true`、`checked: false`） |
| `apps/desktop-ui/src/domains/ui/ribbon-display-store.ts` | 新增 `setCommandManagerEnabled(enabled)`：显式设置 enabled，同值不发布；其余三项布局状态原样保留 |
| `apps/desktop-ui/src/domains/ui/DomainRibbonBand.tsx` | 新增 `customizeOpen` 状态、`ribbon-customize` section（位于 `ribbon-commandmanager` 与 `ribbon-tab-reset` 之间）、onRun 分支打开对话框并关闭菜单（不改 active）；禁用 CommandManager 时返回 `customizeDialog`，对话框保持可再勾选 |
| `crates/cad-ui-core/i18n/{zh-CN,en}.json` | 仅新增 `ribbon.customize_commandmanager`，双目录键集保持同步 |
| `apps/desktop-ui/test/mechanical-commandmanager-customize.test.ts` | 新增契约测试：纯 helper、显式 enable、portal/role/aria、orderedRibbonTabs、逐行 checkbox/上下移/边界、last-visible 守卫、large/enable/reset 真实 helper、关闭/Escape/backdrop、菜单项/打开/关闭菜单、无新命令 IPC storage、i18n、CSS 作用域、≤1000 行 |
| 既有 CommandManager 测试 | 更新菜单 section 数 5→6（`domain-ribbon-tab-visibility`、`mechanical-cm-buttons`、`ribbon-tab-order`、`ribbon-tab-reset`）与禁用渲染守卫断言（`mechanical-commandmanager-toggle`：禁用隐藏 ribbon 但保留对话框）；enable/reset/order/visibility/show-all 断言保留 |
| `docs/validation-mechanical-ui-r19-customize.md` | 本记录 |

未改：Rust、View Palette、FeatureDelete、Confirmation Corner、其它工作树、共享 ribbon CSS
几何、`layers.close` 等既有文案键。

## 2. 行为与边界

- 对话框只展示传入的真实 7 个机械页签，无假项；顺序每次渲染都走 `orderedRibbonTabs`。
- 可见性行复用 `ribbonTabVisibilityItems`：最后可见页签 checkbox disabled，隐藏行仍可勾选恢复；
  实际写入前再调 `toggleRibbonTabVisibility`，返回 `null` 时不写 store。
- 上移/下移按钮在第一/最后一行 disabled；点击用 `moveRibbonTabOrder` 生成完整真实 id 顺序，
  返回非 `null` 才 `setTabOrder`。
- `启用 CommandManager` 取消勾选后 store 的 `enabled=false`，band 不再渲染 ribbon/菜单/快捷键
  监听，但 `customizeOpen` 状态与对话框保留，可再次勾选恢复；tab 布局状态不丢失。
- `恢复默认页签设置` 调用 `resetRibbonDisplayState`，一次重置 enabled/hidden/order/large；
  在 session 默认状态下按 `ribbonResetItem` 禁用。
- 关闭按钮、Escape（捕获阶段，IME 组合中不处理）与 backdrop 直接按压关闭；挂载聚焦对话框，
  卸载时若原焦点元素仍在文档中则归还焦点。
- 没有文档属性、命令词表、Tauri/IPC、localStorage/sessionStorage/indexedDB、fetch 或
  `@tauri-apps` 访问；所有状态都在 session store，关闭应用即回到默认。

## 3. 测试覆盖

- `mechanical-commandmanager-customize.test.ts`：上述全部行为与 source contract；含
  `setCommandManagerEnabled` 的发布/静默语义、禁用后对话框保留、上移/下移边界与 last-visible
  守卫的真实 helper 断言、i18n 双目录键值、CSS 机械作用域与 focus/disabled/scroll、≤1000 行。
- 既有测试只把 section 数从 5 改为 6，并把禁用渲染守卫从 `return null` 改为
  `return customizeDialog`；enable/reset/order/visibility/show-all 断言未删除或放宽。

## 4. 验证状态

本 lane **未运行**任何测试、构建或截图（按分工要求）。

## 5. 主控最小验证命令（本 lane 未运行）

```bash
(cd apps/desktop-ui && node --test \
  test/mechanical-commandmanager-customize.test.ts \
  test/mechanical-commandmanager-toggle.test.ts \
  test/domain-ribbon-tab-visibility.test.ts \
  test/ribbon-tab-reset.test.ts \
  test/ribbon-tab-order.test.ts \
  test/mechanical-cm-buttons.test.ts)

(cd apps/desktop-ui && npx tsc --noEmit)
python3 scripts/check-i18n.py
python3 scripts/check-file-size.py
```

可选扩展：`(cd apps/desktop-ui && npm test)`（`tsc --noEmit` + 全部前端测试）。
