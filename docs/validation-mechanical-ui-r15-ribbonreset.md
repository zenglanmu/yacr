# 机械设计域 UI 复刻第 15 轮：CommandManager 恢复默认页签设置（2026-12-25）

本轮为机械 CommandManager 的页签右键菜单新增“恢复默认页签设置”
（英文 “Reset Tab Layout to Default”）动作。点击后调用共享
`ribbon-display-store` 的 `resetRibbonDisplayState()`，把当前 session 的三项
布局选择——隐藏页签集合 `hiddenIds`、页签顺序 `order`、大按钮带文字
`largeButtonsWithText`——全部恢复默认（空集合、空顺序、`true`），并关闭菜单。
当前活动页签不变；不新增命令、IPC、存储或文档属性。

官方参考只确认了 `Reset CommandManager to factory defaults`
（`docs/solidworks-2026-ui-reference.md`）。本轮只重置本实现已经建模的三项
session 布局，不宣称实现官方完整 CommandManager 自定义重置、对话框或其它
尚未建模的自定义项。

## 1. 实现

- 新增 `apps/desktop-ui/src/domains/ui/ribbon-tab-reset.ts`（纯 helper，无 React /
  DOM / IPC / 存储）：
  - `RIBBON_TAB_RESET_ITEM_ID = 'ribbon-tab-reset'`，不使用 `visibility:` 前缀，
    不会被 `ribbonTabIdFromVisibilityItemId` 解析为 tab id。
  - `RIBBON_RESET_KEY = 'ribbon.reset_commandmanager'`。
  - `ribbonResetItem(snapshot)` 返回
    `{id, key, command: null, enabled, checked: false}`；`enabled` 为
    `snapshot.hiddenIds.size > 0 || snapshot.order.length > 0 || !snapshot.largeButtonsWithText`，
    即存在隐藏页签、非空顺序或紧凑大按钮任一非默认状态时可用。
  - `RibbonTabResetItem` 接口与既有菜单行结构对齐。
- `apps/desktop-ui/src/domains/ui/ribbon-display-store.ts`：
  `resetRibbonDisplayState()` 实现未改（发布默认快照并通知一次）；只更正注释，
  说明该动作现在由 CommandManager 的 reset 行调用。
- `apps/desktop-ui/src/domains/ui/DomainRibbonBand.tsx`：
  - 右键菜单 sections 明确顺序为 `ribbon-tab-visibility` →
    `ribbon-tab-order` → `ribbon-button-display` → `ribbon-tab-reset`。
  - reset section 使用 `ribbonResetItem(ribbonDisplay)`，读取完整 store 快照，
    因此默认状态下该行禁用。
  - `onRun` 命中 reset 行时调用 `resetRibbonDisplayState()`，用
    `setTabMenu(null)` 关闭菜单并 `return`；不解析为 tab id、不写 active、不单独
    调用 `setHiddenIds`/`setTabOrder`/`toggleLargeButtons`。
  - 既有 show-all、move left/right、large-buttons toggle、逐页签可见性、
    last-visible 守卫、`Ctrl+PageUp/PageDown` 循环、菜单键盘 / outside / focus
    实现均未改动。
- i18n：`crates/cad-ui-core/i18n/zh-CN.json`、`en.json` 各新增
  `ribbon.reset_commandmanager`（“恢复默认页签设置” /
  “Reset Tab Layout to Default”）；未改其它文案。静态 JSON 解析确认两目录均为
  10590 key 且键集一致。

## 2. 测试契约（已编写，未在本分支运行）

- 新增 `apps/desktop-ui/test/ribbon-tab-reset.test.ts`：
  - `ribbonResetItem` 默认 disabled、`checked: false`、`command: null`；hidden /
    order / compact 任一非默认时 enabled；稳定 id/key、id 不会被解析为 tab id、
    每次构建新行。
  - `resetRibbonDisplayState()` 恢复 hidden 空 / order 空 / largeButtons true，
    单次通知，旧快照不变，reset 后菜单行再次 disabled，所有真实页签可见。
  - show-all 只清 hidden、大按钮 toggle 保持 hidden/order、last-visible 守卫仍
    拒绝隐藏最后一个可见页签、隐藏行仍可恢复。
  - 组件源码契约：菜单四个 section 及顺序、reset section 从完整
    `ribbonDisplay` 构建、below-only、reset 分支调用 store reset 并关菜单、
    不改 active、不调单项 setter、不写 DOM / 存储 / IPC；reset 在 tab-id 解析前
    处理；show-all / move / large / visibility 分支与 `Ctrl+Page` 监听保持。
  - reset helper 无 React / DOM / IPC / 存储；两目录 key 一致及新文案精确断言；
    helper / band / 测试 ≤1000 行。
- 更新既有测试：
  - `ribbon-display-store.test.ts`：既有 reset 测试继续固定三项默认与单次通知
    （无需改断言）。
  - `ribbon-tab-order.test.ts`：菜单 section 数 3 → 4，顺序断言扩展为
    visibility → order → button display → reset，保留原有精确分段内容断言。
  - `domain-ribbon-tab-visibility.test.ts`：section 数 3 → 4、reset 在 button
    display 之后并最后；key 扫描纳入 reset 模块并精确加入
    `ribbon.reset_commandmanager`；原 show-all / last-visible / 快捷键断言保留。
  - `mechanical-cm-buttons.test.ts`：section 数 3 → 4、reset 顺序断言；原
    “band 从不调用 `resetRibbonDisplayState`”的过期断言改为“只在 reset 分支
    调用一次，关闭菜单 / 右键 / 其它分支不调用”，原大按钮 toggle / show-all /
    compact 断言保留。
- 未运行：以上测试、tsc、构建、i18n / 文件大小门禁均 **NOT RUN**（本轮明确不
  运行测试 / 构建命令）。

## 3. 主控最小验证命令

```bash
(cd apps/desktop-ui && node --test test/ribbon-tab-reset.test.ts test/ribbon-display-store.test.ts test/ribbon-tab-order.test.ts test/domain-ribbon-tab-visibility.test.ts test/mechanical-cm-buttons.test.ts test/domain-ribbon-keys.test.ts)
(cd apps/desktop-ui && npx tsc --noEmit)
python3 scripts/check-i18n.py
python3 scripts/check-file-size.py
```

## 4. 未验证点

- **NOT RUN**：前端测试、TypeScript 类型检查、i18n / 文件大小门禁、任何构建或
  视觉验收均未在本轮运行（遵循本轮“不运行测试 / 构建、不用系统截图工具”的
  约束）；以上结论仅来自源码与静态契约测试编写，不是运行验收证据。
- reset 在真实机械宿主中的右键菜单布局、点击、禁用态、键盘 / 焦点 / outside
  行为、菜单关闭与 active 保持 **NOT VERIFIED**。
- 重置范围仅为 session 的三项布局（hiddenIds / order / largeButtonsWithText）；
  关闭 / 重载应用后回到默认状态（按设计，不落盘）。不包含官方自定义页签、
  工具栏、对话框等未建模自定义项。
- 其它平台、真实 GPU、性能与跨平台运行 **NOT VERIFIED**。
- 未改 Rust 代码逻辑、Task Pane、MenuIcons、Copy7 或 Reference 文档；未 push。
