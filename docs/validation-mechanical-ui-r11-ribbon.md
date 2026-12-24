# 机械设计域 UI 复刻第 11 轮：CommandManager 页签菜单“显示全部页签”（2026-12-25）

本轮为机械 CommandManager 的页签右键可见性菜单补一个便捷恢复动作：在
`ribbon-tab-visibility` 分区末尾追加“显示全部页签”。点击命中后调用既有
`setHiddenIds(new Set<string>())` 清空共享 `ribbon-display-store` 的隐藏集，
所有真实页签重新可见。不新增命令名、IPC、存储或文档属性；已有“隐藏最后一个
可见页签被拒绝”的规则、页签行顺序、两个分区的顺序（可见性 → 大按钮）与
“使用大按钮带文字”开关均保持不变。

## 1. 实现

- `apps/desktop-ui/src/domains/ui/ribbon-tab-visibility.ts`
  - 新增 `RIBBON_SHOW_ALL_TABS_ITEM_ID = 'ribbon-show-all-tabs'`（不以
    `visibility:` 前缀开头，因此不会被 `ribbonTabIdFromVisibilityItemId`
    解析成 tab id）。
  - 新增 `RIBBON_SHOW_ALL_TABS_KEY = 'ribbon.show_all_tabs'`。
  - 新增纯 helper `ribbonShowAllTabsItem(hiddenIds)`，返回
    `{ id, key: 'ribbon.show_all_tabs', command: null, enabled: hiddenIds.size > 0, checked: false }`；
    它是动作行而非状态行，所以 `checked` 恒为 `false`，仅当存在被隐藏的 id
    （含未知 id）时可用。
  - `ribbonTabVisibilityItems`、`toggleRibbonTabVisibility`、last-visible 拒绝
    规则与其顺序均未改动。
- `apps/desktop-ui/src/domains/ui/DomainRibbonBand.tsx`
  - `ribbon-tab-visibility` 分区的 items 改为
    `[...ribbonTabVisibilityItems(tabs, hiddenIds), ribbonShowAllTabsItem(hiddenIds)]`，
    即所有真实页签行之后追加恢复行。
  - `onRun` 在大按钮分支之后、页签 id 解析之前新增
    `if (item.id === RIBBON_SHOW_ALL_TABS_ITEM_ID) { setHiddenIds(new Set<string>()); setTabMenu(null); return; }`。
    不写 document/storage，不新增命令或 IPC。
  - 菜单仍是两个 section（可见性在前、大按钮在后）；Ctrl+PageUp/Down 循环、
    active 回退、紧凑 class、only-below 行为全部保持。
- i18n：`crates/cad-ui-core/i18n/zh-CN.json` / `en.json` 各新增
  `ribbon.show_all_tabs`（中文“显示全部页签”，英文“Show All Tabs”），两目录
  键集一致；未改 `layers.*` / `properties.*` 或其它 key。

## 2. 测试契约（已编写，未在本分支运行）

- `apps/desktop-ui/test/domain-ribbon-tab-visibility.test.ts`
  - show-all 行：稳定 id/key、`command: null`、`checked: false`；无隐藏 id 时
    `enabled: false`，有隐藏 id（含未知 id）时 `enabled: true`；id 不共享
    `visibility:` 前缀且不会被解析为 tab id。
  - 通过 `setHiddenIds(new Set())` 清空 store 后隐藏集为空、所有真实页签恢复
    可见、页签行全部 checked/enabled，且大按钮显示模式保留；旧快照不被修改。
  - 组件静态契约：show-all 行追加在页签行之后、`onRun` 命中稳定 id 后清空
    store 并关菜单、位于 tab id 解析之前；last-visible 守卫未放宽；两个
    section 顺序、紧凑 class、快捷键循环与 only-below 保持。
  - 无命令/IPC/存储 token；两个目录均存在 `ribbon.show_all_tabs` 且文案一致；
    引用到的 `ribbon.*` 键集合更新为四项。
- `apps/desktop-ui/test/mechanical-cm-buttons.test.ts`：可见性分区变为
  页签行 + show-all；section 数仍为 2、顺序不变；show-all 分支不触碰
  `toggleLargeButtons`。
- `apps/desktop-ui/test/ribbon-display-store.test.ts`：新增通过 store 清空
  隐藏集合并保留 `largeButtonsWithText` 的往返测试。

## 3. 主控最小验证命令（NOT RUN，本轮明确不运行测试/构建）

```bash
(cd apps/desktop-ui && node --test test/domain-ribbon-tab-visibility.test.ts test/mechanical-cm-buttons.test.ts test/ribbon-display-store.test.ts)
(cd apps/desktop-ui && npx tsc --noEmit)
python3 scripts/check-i18n.py
python3 scripts/check-file-size.py
```

## 4. 未验证点

- **NOT RUN**：以上前端测试、TypeScript 类型检查、i18n/文件大小门禁以及任何
  构建或视觉验收均未在本轮运行（遵循本轮“不运行测试/构建、不用系统截图”的
  约束）。以上结论仅来自源码与静态契约测试编写，不是运行验收证据。
- 右键菜单在真实机械宿主中的布局/点击/键盘操作视觉表现 **NOT VERIFIED**。
- 其它载体、真实 GPU、性能与跨平台运行 **NOT VERIFIED**。
- 未改 Rust、Task Pane、Copy、Heads-up、Confirmation Corner。
