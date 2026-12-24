# 机械设计域 UI 复刻第 14 轮：共享 ContextMenu 可选图标与真实视图/隐藏显示行图标（2026-12-25）

本轮给共享 `ContextMenu` 增加**可选** `icon` 字段与条件渲染，并给已在机械域使用的
标准视图菜单（ViewCube 右键菜单与 heads-up 方向菜单，共 7 行）及隐藏/显示菜单（2 行）
补上真实图标。不新增命令、IPC、存储或 i18n 键，不改 disabled/hover/focus/键盘/aria
行为，不改其它域菜单（无 icon 的现有行保持原文本布局）。

## 1. 改动文件

| 文件 | 内容 |
|---|---|
| `apps/desktop-ui/src/commands/context-menu.ts` | `ContextMenuItem` 新增可选 `readonly icon?: IconName`；`import type { IconName }`（纯数据层，无运行时 icons import） |
| `apps/desktop-ui/src/components/ContextMenu.tsx` | `import { Icon }`；行内 check 之后、label 之前条件渲染 `<Icon name={item.icon} size={14} className="context-menu__icon" />`，无 icon 时渲染 `null`；label 始终保留 |
| `apps/desktop-ui/src/style.css` | 新增 `.context-menu__icon { flex: 0 0 14px; width: 14px; height: 14px; opacity: .9; }`；既有 `.context-menu__item` flex 行与 `.context-menu__label` 的 `flex: 1 1 auto; min-width: 0; text-overflow: ellipsis` 保持，标签在图标旁仍可读 |
| `apps/desktop-ui/src/cad/viewcube-menu.ts` | `item()` 增加可选 icon；Home 用 `home`（与 ViewCube 的 Home 按钮一致）；7 个标准视图复用 `STANDARD_VIEWS[].icon`；2D/3D 用 `view`、Projection 用 `axes`（与 ribbon 同命令的既有图标一致） |
| `apps/desktop-ui/src/domains/mechanical/headsup-orientation.ts` | 7 个标准视图行复用 `STANDARD_VIEWS[].icon` |
| `apps/desktop-ui/src/domains/mechanical/headsup-hide-show.ts` | 隐藏行 `eyeOff`、显示行 `eye` |
| `apps/desktop-ui/test/context-menu.test.ts` | 新增：模型可选 icon 字段（既有 21 行仍 `undefined`，顺序/command/enabled 不变）、源码仅 type import；ContextMenu 条件渲染/尺寸/className/check→icon→label 顺序/aria 与状态 class 保留/无 CJK；CSS `.context-menu__icon` 固定不收缩与 label 可读规则 |
| `apps/desktop-ui/test/viewcube-context-menu.test.ts` | 更新 Home 与 mode 行整对象断言加入 icon；新增 7 个标准视图 icon 等于 `STANDARD_VIEWS` 且 disabled 行仍带 icon |
| `apps/desktop-ui/test/mechanical-headsup-orientation.test.ts` | 新增 7 行 icon 断言（disabled 时也带） |
| `apps/desktop-ui/test/mechanical-headsup-hide-show.test.ts` | 新增 `[eyeOff, eye]` 断言（启用/禁用两态） |
| `docs/validation-mechanical-ui-r14-menuicons.md` | 本记录 |

## 2. 图标映射

| 菜单行 | icon |
|---|---|
| ViewCube 标准视图 top/bottom/front/back/left/right/isometric | `viewTop` / `viewBottom` / `viewFront` / `viewBack` / `viewLeft` / `viewRight` / `viewIsometric`（来自 `STANDARD_VIEWS`） |
| ViewCube Home | `home` |
| ViewCube 2D/3D | `view` |
| ViewCube Projection | `axes` |
| Heads-up 方向菜单 7 行 | 同 `STANDARD_VIEWS` 图标 |
| Heads-up 隐藏对象 | `eyeOff` |
| Heads-up 显示对象 | `eye` |
| 共享右键菜单既有行（repeat/clipboard/selection/view/history/grip/capture） | 无 `icon`（保持 `undefined`） |

## 3. 行为边界

- `icon` 缺失时 `ContextMenu` 不渲染图标节点（不保留空占位），既有文本菜单布局与对齐不变。
- `Icon` 无 `title` 时自带 `aria-hidden="true"`，行按钮的可访问名称仍来自 label。
- disabled 行保留图标（灰度由按钮 `color`/`currentColor` 继承），hover/active、`aria-disabled`、
  `aria-activedescendant`、键盘遍历与 Escape/outside 关闭逻辑均未改。
- 未新增命令、IPC、存储、i18n；未改 Rust/TaskPane/Ribbon/Copy6/Corner。

## 4. 主控最小测试命令

```bash
(cd apps/desktop-ui && node --test \
  test/context-menu.test.ts \
  test/viewcube-context-menu.test.ts \
  test/mechanical-headsup-orientation.test.ts \
  test/mechanical-headsup-hide-show.test.ts \
  test/mechanical-headsup.test.ts \
  test/viewcube.test.ts \
  test/viewcube-canvas.test.ts \
  test/grip-session.test.ts \
  test/paste-block.test.ts \
  test/select-similar.test.ts \
  test/layer-row-menu.test.ts)

# 或前端全量（tsc --noEmit + node --test）：
(cd apps/desktop-ui && npm test)

# 文件行数门禁（本轮涉及代码文件均 ≤1000 行）：
python3 scripts/check-file-size.py
```

## 5. 本轮验证状态

- 测试：**NOT RUN**（按本轮实施约束，未运行任何测试/构建命令）。
- 构建/tsc：**NOT RUN**。
- 截图/真实宿主外观：**NOT RUN**（未使用系统截图工具）。
- 已做静态自查：`git diff`、`git status`、涉及文件行数统计（人工）。

## 6. 未验证点

1. 未运行 `node --test`/`tsc --noEmit`/Vite 构建；类型检查与测试结果 **NOT VERIFIED**。
2. 图标在真实主题、WebKit/实际菜单宽度下的对齐、灰态观感与长标签截断未做屏幕/像素验证。
3. ViewCube Home 采用 `home`（与现有 ViewCube Home 按钮一致）而非建议的 `viewIsometric`；
   2D/3D 与 Projection 采用 ribbon 同命令的 `view`/`axes`，最终观感待主控验证。
