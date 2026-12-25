# 机械设计域 UI 复刻第 30 轮：Heads-up 视图工具栏显示/隐藏持久化（2026-12-25）

本轮把第 29 轮加入的 `View > View (Heads-Up)` 整体显示/隐藏开关从
session-only 改为**单一版本的 localStorage 偏好**。机械 View 菜单的
“视图工具栏”行、其复选框和浮动工具栏仍读取同一个 `headsup-visible-store.ts`；
关闭并重新打开应用后，隐藏/显示状态保持用户上次的选择。

**键与形状**：

- 唯一 key：`yacr.mechanical.headsupToolbar`
- 值：`{"version":1,"visible":boolean}`
- 默认（无键、无 localStorage、坏数据、错 version、非布尔 `visible`）：
  `visible = true`（工具栏显示）

**边界**：

- 无 `localStorage`、private mode 的属性读取抛错、`getItem`/`setItem`/
  `removeItem` 抛错或配额满：全部 `try/catch`；内存中的会话状态照常工作，
  仅跳过持久化，不向 UI 抛错。
- 只读写/删除这一个 key；不触碰 `sessionStorage`、`indexedDB` 或其它 key，
  不调用 `storage.clear()` / `storage.key()`。
- 重复 `setHeadsUpVisible(当前值)` 不发布、不写入；`toggleHeadsUpVisible()`
  每次翻转并写一次；`resetHeadsUpVisibleState()` 删除 key 并回到默认显示。
- 不写文档、不发 IPC、不新增 CAD 命令或 shell action；不新增 i18n key。
- 13 项 heads-up 数据/顺序/菜单、Hide/Show 与 View Settings 子菜单、方向菜单、
  `HeadsUpToolbar` 的 `shellVisible`/`toolbarVisible` 独立门控、
  Confirmation Corner 的独立门控均保持第 29 轮原样；View 菜单 checkmark 仍读
  `headsupVisibleSnapshot().visible`，工具栏仍读布尔 `headsupToolbarVisible()`。
- 不修改 Rust / RailDrag / Confirmation Corner 源文件。

## 1. 本轮改动

| 文件 | 内容 |
|---|---|
| `apps/desktop-ui/src/domains/mechanical/headsup-visible-store.ts` | 新增 `HEADSUP_VISIBLE_STORAGE_KEY = 'yacr.mechanical.headsupToolbar'`、`HEADSUP_VISIBLE_STORAGE_VERSION = 1`、`hydrateHeadsUpVisible()`（模块加载时调用）；安全解析 `{version:1,visible:boolean}`，坏 JSON/错 version/非对象/非布尔 `visible` 回退默认 `visible:true`；所有 storage 访问包在 `try/catch`；`setHeadsUpVisible`/`toggleHeadsUpVisible` 仅在真实变化时写一次；`resetHeadsUpVisibleState` 删除 key 并回默认；保留 `headsupVisibleSnapshot()` 对象与 `headsupToolbarVisible()` 布尔 selector；不新增其它导出、文档、IPC 或命令 |
| `apps/desktop-ui/test/mechanical-headsup-visible.test.ts` | 将“session-only/无 storage”断言改为精确约束（只允许 `yacr.mechanical.headsupToolbar`，禁止 `sessionStorage`/`indexedDB`/其它 key/`storage.clear`/`storage.key`，无 IPC/命令/React/DOM）；新增写入（精确 JSON、只落一个 key）、重复不写、hydrate、reset 清键回默认、重启/再 hydrate、坏 JSON/错 version/非布尔可见性、localStorage 属性抛错与 storage 方法抛错、布尔 selector 保持的测试；保留既有 View 行/checkmark/Corner 独立/13 项/无新命令类断言 |
| `apps/desktop-ui/test/mechanical-headsup.test.ts` | 更新 session-only 描述；store 导出列表加入 `hydrateHeadsUpVisible` 并断言 key/version/非布尔拒绝；把 `VISIBLE_STORE` 从“禁止 localStorage”的通用循环中拆出，改为精确允许单一 key、仍禁止 `sessionStorage`/`indexedDB`/IPC/命令/`fetch`；保留 13 项、分组、分隔符、菜单、Corner、View 行/checkmark 与无新 i18n key 断言 |
| `apps/desktop-ui/test/mechanical-menu-checked.test.ts` | 新增 View Toolbar checkmark 跟随 localStorage hydrate 出的隐藏偏好，并在切回显示时写回 `{version:1,visible:true}` 的测试；保留既有 resolver/订阅/其它 store 独立断言 |
| `docs/validation-mechanical-ui-r30-headsup.md`（本文件） | 记录 key、schema、边界、最小命令与 NOT RUN 证据范围 |

**未改动**：`apps/desktop-ui/test/mechanical-taskpane-toggle.test.ts` 的既有
View 面板行序/无存储断言仍成立（该套件覆盖 Task Pane store，不涉及
headsup store 的 localStorage）；`MechanicalConfirmationCorner.tsx`、
`confirmation-corner.ts`、Rust、RailDrag、i18n 目录均未改。

## 2. 主控最小验证命令（本 lane 未运行）

```text
(cd apps/desktop-ui && node --test test/mechanical-headsup-visible.test.ts \
  test/mechanical-headsup.test.ts test/mechanical-menu-checked.test.ts \
  test/mechanical-taskpane-toggle.test.ts \
  test/mechanical-headsup-hide-show.test.ts \
  test/mechanical-headsup-view-settings.test.ts \
  test/mechanical-headsup-orientation.test.ts \
  test/mechanical-help-center.test.ts \
  test/mechanical-confirmation-corner.test.ts \
  test/mechanical-domain.test.ts test/mechanical-entrypoints.test.ts)
(cd apps/desktop-ui && npx tsc --noEmit)
python3 scripts/check-i18n.py
python3 scripts/check-file-size.py
```

扩展示例会跑 `(cd apps/desktop-ui && npm test)`（tsc + 全部前端测试）
与 `(cd apps/desktop-ui && npm run build)`。

## 3. 证据边界

- 按本轮分工要求，本 lane **没有运行任何测试、类型检查或构建命令**，也未
  使用系统截图工具；上述命令输出、`tsc`、打包与真实宿主渲染均为
  **NOT RUN / NOT VERIFIED**。
- 未在真实宿主中点击 View 菜单验证：隐藏后重开应用仍隐藏、显示后重开应用仍
  显示、13 项恢复、复选框 aria-checked、隐藏时 Corner 仍显示，以及焦点/键盘/
  窄宽度/移动端行为：**NOT VERIFIED**（仅 store 行为测试与源码契约断言）。
- localStorage 在浏览器真实 private mode / 配额满 / 跨会话行为，以及
  Windows、macOS、Android、Web 载体运行时：**NOT VERIFIED**。
