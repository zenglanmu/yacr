# 机械设计域 UI 复刻第 56 轮验收（2026-12-25）

本轮落地：CommandManager 的真实“浮动/停靠”**子集**（部分官方 float/dock）。
右键 CommandManager 页签的菜单新增一个真实行，按当前会话状态在
`浮动 CommandManager`（`ribbon.float_commandmanager`）与
`停靠 CommandManager`（`ribbon.dock_commandmanager`）之间切换。
状态是会话展示状态，不写文档、不发 CAD 命令、不写 storage、不走 IPC。

**边界**：本实现只提供“浮在视口固定默认位置（top 120px / left 24px） ↔
回到停靠槽位”这一组二态切换。**没有**拖动标题栏、没有记忆位置、没有多显示器/多位置
放置，也没有官方完整的浮动窗口外框/标题栏控件；因此不声称完整 float/dock。
帮助中心（Help Center）未改动、不受影响。

## 1. 改动的文件

| 文件 | 内容 |
|---|---|
| `apps/desktop-ui/src/domains/ui/ribbon-float-store.ts` | 新增：`{floating:boolean}` 会话 store（默认 false），`toggle`/`set`/`reset`/`snapshot`/`subscribe`；冻结快照；无 storage/DOM/IPC/React/命令 |
| `apps/desktop-ui/src/domains/ui/ribbon-tab-float.ts` | 新增：菜单行模型 `ribbonFloatItem(floating)`、稳定 id/双 key/icon（docked→`move`，floating→`dock`）、`withRibbonFloatItem` 仅向现有 `ribbon-commandmanager` section 追加一行，不增删/重排六个 section |
| `apps/desktop-ui/src/domains/ui/DomainRibbonBand.tsx` | 读取 float store；`below && floating` 时在 root 增加 `domain-ribbon--floating`，保留原 class/ARIA/region；菜单 onRun 调 `toggleRibbonFloat()` 并关闭菜单；overflow reset key 纳入 float/dock |
| `apps/desktop-ui/src/domains/ui/commandmanager-float.css` | 新增：机械域 scope + `domain-ribbon--tabs-below.domain-ribbon--floating` 的固定位置、视口约束宽度/高度、z-index、阴影、圆角；不重定义 `--ribbon-*`，不改 docked 布局 |
| `crates/cad-ui-core/i18n/zh-CN.json` / `en.json` | 新增 `ribbon.float_commandmanager` / `ribbon.dock_commandmanager` |
| `apps/desktop-ui/test/commandmanager-float.test.ts` | 新增：store 默认/toggle/set/reset/订阅/不可变；行模型按状态切换；merge 保持六 section；band root class/停靠/toggle；无命令/IPC/storage；CSS 机械域且无全局污染；i18n；≤1000 行 |
| `docs/validation-mechanical-ui-r56-float.md` | 本文件 |

未改 Rust、Corner、Help Center；未放宽既有 `DomainRibbonBand` / CommandManager
自定义相关测试断言。

## 2. 行为变化

- 默认停靠：`domain-ribbon--floating` 不存在，原 docked 布局、页签条、面板、滚动、
  右键菜单、Ctrl+PageUp/PageDown、Customize、Reset、启用开关、页签隐藏/顺序/大按钮
  行为保持不变。
- 右键任意 CommandManager 页签 → `浮动 CommandManager`：store 翻为 true，root 增加
  `domain-ribbon--floating`，CSS 使 band `position: fixed` 于默认视口位置；菜单关闭。
- 浮动后再次右键 → `停靠 CommandManager`：store 翻回 false，class 移除，band 回到
  原停靠槽位；无拖动/位置持久化。
- 菜单仍在原有六个 section 内工作，float 行并入 `ribbon-commandmanager` section 末尾；
  Reset 仅恢复原页签布局状态，不改变浮动/停靠（仍由该行显式切换）。

## 3. 主控最小验证命令（本轮未运行，NOT RUN）

```bash
(cd apps/desktop-ui && node --test test/commandmanager-float.test.ts)
(cd apps/desktop-ui && node --test test/mechanical-commandmanager-customize.test.ts test/mechanical-commandmanager-toggle.test.ts test/ribbon-tab-reset.test.ts test/domain-ribbon-placement.test.ts test/domain-ribbon-tab-visibility.test.ts test/ribbon-tab-order.test.ts test/mechanical-cm-buttons.test.ts)
(cd apps/desktop-ui && npm test)
(cd apps/desktop-ui && npm run build)
python3 scripts/check-i18n.py
python3 scripts/check-file-size.py
```

## 4. 未验证点

- **NOT RUN**：上述测试、`tsc --noEmit`、前端构建、`check-i18n.py`、`check-file-size.py`
  本轮均未执行（本轮约束禁止运行测试/构建）。
- 未做真实宿主截图/探针；浮动位置、层级、滚动、右键菜单在实际 WebKitGTK 中的渲染与
  点击未验证。
- 未在真实 GPU/物理显示器、Windows/macOS/Android/Web 运行时验证；未验证移动端窄视口
  下 `min(720px, calc(100vw - 48px))` 的观感。
- 未验证拖动/多位置（本就不实现）；未验证同时开启 Customize 对话框、禁用 CommandManager
  或切换域时的实际视觉叠加。
- 未验证 `help center` 运行路径（未改其代码，仅据静态范围判断不受影响）。
