# 机械设计域 UI 复刻第 32 轮：Heads-up 工具栏拖动重排（2026-12-25）

本轮按官方 Heads-up 工具栏“拖动重排按钮顺序”的语义，为机械域的浮动视图工具栏
增加真实 HTML5 拖拽重排。**本轮只做顺序持久化**：13 个真实按钮的数据、菜单、
命令准入、checked 状态与可见性开关保持不变；仍未实现“拖入/拖出工具栏”和
自定义按钮弹窗。

**键与形状**：

- 新增唯一 key `yacr.mechanical.headsupOrder`（与既有
  `yacr.mechanical.headsupToolbar` 相互独立）
- 值为 v1：`{"version":1,"order":["mechanical.headsup.fit", ...]}`
- 只接受 `MECHANICAL_HEADSUP_ITEMS` 的 13 个真实 id；未知 id、非字符串与
  重复项被丢弃，缺少的真实 id 按注册顺序补齐
- 无 storage、坏 JSON、错误 version、非数组 `order` 回退默认顺序
- `moveHeadsUpItem(id, beforeId|null)` 在真实变化时写入并发布；未知源/目标、
  自身、无变化均返回 `false` 且不写 storage
- `resetHeadsUpOrder()` 删除该 key 并恢复默认顺序

**交互规则**：

- 13 个真实按钮都是 drag source 与 drop target；`dataTransfer` 携带真实 id
- 目标行上半区 → 拖到该行之前；下半区 → 拖到该行之后（等价于下一真实行之前，
  最后一行之后为末尾）
- 放下或 dragend 清理 drag/drop 状态；拖动后的 click 短暂抑制，不打开
  orientation / hide-show / view-settings 菜单，也不执行命令或动作
- 渲染仍由 `headsupEntries` 按顺序重新生成分组分隔线；顺序变化会同步改变
  按钮与分隔线
- 菜单型（3 个）、动作型（scene）、命令型（8 个）与标准视图按钮（isometric）
  都走同一套拖拽接线，不改变各自点击分支和准入
- 机械域限定 CSS 增加抓取/拖动态与前后指示线，不改变工具栏 24px 按钮几何

**边界**：

- 只读写/删除上述一个 key，所有 storage 访问在 `try/catch` 内；不触碰
  `sessionStorage`、`indexedDB`、其它 key，不调用 `storage.clear()`/`key()`
- 不新增 CAD 命令、shell action、IPC、文档属性或 Rust 代码
- 不新增 i18n key；`mechanical.headsup.*` 仍只有 `label` 与 `view_settings`
- 不修改 Task Pane 拖拽、TaskPaneResize、Confirmation Corner、Rust 或其它工作树

## 1. 本轮改动

| 文件 | 内容 |
|---|---|
| `apps/desktop-ui/src/domains/mechanical/headsup-order-store.ts` | 新增 versioned 顺序 store：默认 13 个真实 id、安全 hydrate/修复、`headsupOrderSnapshot`/`subscribeHeadsUpOrder`/`moveHeadsUpItem`/`resetHeadsUpOrder`、单 key 持久化、try/catch |
| `apps/desktop-ui/src/domains/mechanical/headsup.ts` | 新增纯函数 `headsupOrderedItems(order, items)`：忽略未知/重复并补齐缺失真实行；既有 13 项数据与 `headsupEntries` 分隔符逻辑不变 |
| `apps/desktop-ui/src/domains/mechanical/HeadsUpToolbar.tsx` | 订阅顺序 store，渲染按顺序排序的真实 button 并用 `headsupEntries` 重算分隔符；13 个按钮接入 dragstart/dragover/dragleave/drop/dragend/click 抑制与状态清理 |
| `apps/desktop-ui/src/domains/mechanical/mechanical-chrome.css` | 机械域限定的拖拽 cursor、拖动态与 before/after 指示线 |
| `apps/desktop-ui/test/headsup-reorder.test.ts` | 新增 store/hydrate/move/未知/无变化/坏数据/reset/重启/顺序与分隔符/组件源码/CSS/i18n/文件大小/单 key 契约测试 |
| `apps/desktop-ui/test/mechanical-headsup.test.ts` | 同步工具栏渲染表达式断言为 `headsupEntries(orderedItems)`，保留 13 项与既有行为断言（未放宽） |
| `apps/desktop-ui/test/mechanical-headsup-visible.test.ts` | 同步工具栏行渲染定位断言为 `headsupEntries(orderedItems)`，可见性行为断言不变 |

## 2. 主控最小验证命令（本 lane 未运行）

```text
(cd apps/desktop-ui && node --test test/headsup-reorder.test.ts \
  test/mechanical-headsup.test.ts \
  test/mechanical-headsup-visible.test.ts \
  test/mechanical-headsup-orientation.test.ts \
  test/mechanical-headsup-hide-show.test.ts \
  test/mechanical-headsup-view-settings.test.ts)
(cd apps/desktop-ui && npx tsc --noEmit)
python3 scripts/check-i18n.py
python3 scripts/check-file-size.py
python3 scripts/check-architecture.py
```

## 3. 证据边界

- 按本轮分工要求，本 lane **没有运行任何测试、类型检查或构建命令**，也未
  使用系统截图工具；上述命令输出、`tsc`、打包与真实宿主渲染均为
  **NOT RUN / NOT VERIFIED**。
- 未在真实宿主/浏览器中验证：实际拖拽手势、上/下半区命中、拖拽后 click
  抑制、菜单按钮拖动不误开菜单、CSS 指示线渲染、重启后真实 DOM 顺序、触摸/
  指针设备行为。
- 本轮不提供 drag in/out（拖入/拖出工具栏显隐）或自定义按钮弹窗；官方
  Customize 语义与当前“始终可拖、仅重排”的直接差距记录于此。
