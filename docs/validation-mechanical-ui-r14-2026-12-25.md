# 机械设计域 UI 复刻第 14 轮验收（2026-12-25）

本轮落地：CommandManager 页签增加会话级顺序自定义（右键“向左/向右移动页签”）；共享
ContextMenu 支持可选图标并接入 ViewCube/Heads-up 标准视图与隐藏显示菜单；清理机械可见
hint 与 ribbon 待定文案 24 key；官方参考包扩到 29 张（CommandManager/ContextMenu/
Heads-up Default-Simplified/Manager Pane）。

**截图基础设施**：只用项目自带 `scripts/capture-full.sh`（`cad_capture_full`：CAD readback +
WebKitGTK snapshot），**没有使用系统截图工具**。运行在 headless Weston 1600×1000 +
lavapipe（软件 Vulkan）下，内容区 1600×931；交互由真实宿主页面内合成 DOM 事件/
`YACR_PROBE_CAD_SCRIPT_FILE` 驱动，不是 OS 键鼠。截图为软件渲染证据，不是真实 GPU/
物理显示器验收；其它平台运行时 **NOT VERIFIED**。

## 1. 合入提交

| 提交 | 内容 |
|---|---|
| `bec78df81` | 共享 ContextMenu：`ContextMenuItem.icon?`（仅 type import），有 icon 时渲染 `<Icon size=14 className=context-menu__icon>`，图标不收缩；给 ViewCube 标准视图/Home/模式、Heads-up 定向七行、Hide/Show 两行加真实图标；无 icon 旧菜单保持 |
| `ba62ff214` | CommandManager 页签顺序：`ribbon-tab-order.ts` 纯 helper；store 增加 session `order`；右键菜单新增 order section（向左/向右移动页签），first/last 禁用；移动后 strip、visible tabs、Ctrl+Page、active/隐藏/紧凑保持；新增 `ribbon.move_tab_left/right` |
| `1fc5c9afe` | 文案 24 key：机械可见的 6 个 draw.kind hint（chamferedge/filletedge/massprop/status/vports/shell）+ 18 个 ribbon 待定/参数化/共享视图/尺寸文案，双目录清理开发词 |
| `5fca6595f` | 修正 `ribbon-express-tab.test.ts` 对共享视图新文案的精确断言 |
| `0d6d493c3` | 官方参考扩到 29 张：新增 CommandManager/快捷菜单、context toolbar 自定义、Heads-up Default/Simplified、Manager Pane 自定义页签图；追加 §10 与测量 |
| 本轮验证 | 本文件与 `docs/evidence/mechanical-ui-r14-2026-12-25/` |

## 2. 本轮界面与行为变化

- **CommandManager**：右键页签菜单现在三段：可见性（7 页签 + 显示全部）→ 顺序（向左/向右
  移动页签）→ 大按钮显示。移动只改 session order，不动 hiddenIds/大按钮模式/active；
  首个页签左移、末个右移禁用；顺序跨组件重挂载保留、应用重启回注册顺序；Ctrl+Page
  仍按实际页签顺序循环。官方没有“拖动重排 CommandManager 页签”的文字，本功能是
  可访问的菜单等价操作，不宣称官方拖拽。
- **共享菜单图标**：ViewCube 右键的 Home/七个标准视图/二维三维/投影全部带图标；
  Heads-up 定向菜单七行带标准视图图标；Hide/Show 下拉两行带 eyeOff/eye 图标；ContextMenu
  未设置 icon 的菜单保持原文本样式。
- **文案**：倒角/圆角/质量属性/STATUS/视口/抽壳 hint 与 ribbon 参数化/共享视图/尺寸
  待定文案改为用户语言，保留真实限制并给出可用的命令行路径。
- **参考**：官方文字确认 CommandManager 新自定义页签出现在现有页签右侧、Tabs 可显隐、
  Ctrl+PageUp/Down 滚动、Reset 回工厂默认；官方 Heads-up Simplified 不含 appearances/
  scenes/view settings；未找到官方拖拽重排页签/右键菜单 PNG，明确未验证。

## 3. 主控验证

```text
(cd apps/desktop-ui && npm test)
  PASS: 5503 passed / 0 failed（含 tsc 多 tsconfig；第 13 轮 5481，本轮 +22）
(cd apps/desktop-ui && npm run build)
  PASS: EXIT 0
  dist/assets/index-BF9pa5AA.css 745.99 kB
  dist/assets/index-CYooYVEQ.js 4,490.06 kB
python3 scripts/check-i18n.py       PASS: 10589 keys，2 catalogs
python3 scripts/check-file-size.py  PASS: 6795 code files，limit 1000
python3 scripts/check-file-naming.py PASS
cargo build -p app-linux --bin yacr --features tauri/custom-protocol --locked
  PASS: EXIT 0（Finished dev profile，11.63s）
```

## 4. 项目自带截图基础设施 + 真实宿主探针

采集：Weston headless 1600×1000 + lavapipe，`scripts/capture-full.sh --no-build --dwg
<fixture> --out <png> --at 16 --timeout 75`；交互 run 附加 `YACR_PROBE_CAD_SCRIPT_FILE`。
日志/脚本在 `docs/evidence/mechanical-ui-r14-2026-12-25/`。

- **CommandManager 页签顺序**（`mechanical-feature-history.ymodel`）：
  - 移动前 tabs `["特征","草图","装配体","工程图","评估","视图","选项"]`；
  - 页签菜单 11 项，含 `显示全部页签`（aria-disabled=true，无隐藏）、`向左移动页签`
    （aria-disabled=true，首项）、`向右移动页签`（aria-disabled=null）；
  - 点击“向右移动页签”后 tabs `["草图","特征","装配体","工程图","评估","视图","选项"]`，
    active 仍为 `特征`。
- **菜单图标**：
  - ViewCube 右键 10 行全部 `icon:true`（Home/七标准视图/二维三维/投影）；
  - Heads-up Hide/Show 两行 `icon:true`；无选择时隐藏对象 aria-disabled=true、显示对象可用。
- **截图产物**：
  - `docs/evidence/mechanical-ui-r14-2026-12-25/ribbon-tab-order-menu-icons-full.png`
    （页签顺序 草图→特征 已生效、ViewCube 菜单带图标、右侧停靠 Task Pane、树彩色图标）
  - 日志/脚本 `capture-ribbon-order-menu-icons.log`、`probe-ribbon-order-menu-icons.js`

未能验证：真实 GPU/物理显示器、真实 OS 鼠标/键盘/焦点/IME、DPI/缩放、像素 diff、
Windows/macOS/Android/Web 运行时；真实拖拽/键盘重排未做（只做菜单移动）；ViewCube/
Heads-up 菜单项真实点击相机/隐藏命令未测；菜单图标在窄菜单/长标签/深色主题的视觉未测；
参考页面对应 GIF 帧旁证未收图，官方页签右键菜单无 PNG。

## 5. 与参考的剩余差距（下一轮候选）

1. 官方 CommandManager 页签右键菜单还包含 Enable CommandManager、Tabs▸ 子菜单、
   Toolbars▸、Customize...；我们只有页签可见性/顺序/大按钮/显示全部，未做自定义对话框/
   新页签/工具栏自定义；官方拖拽重排未验证（我们的 move-left/right 是菜单等价）。
2. ContextMenu 图标只接 ViewCube/Heads-up 相关菜单；feature menu、其它共享菜单仍无图标；
   icon 对比/禁用态在深色主题未校准。
3. Heads-up 官方 Default 10 图标+5 下拉，Simplified 11 图标+3 下拉；当前 11 项（含
   Hide/Show 单 eye、Appearance、定向菜单）仍缺 Scene/View Settings；Appearance 仅单命令。
4. 文案累计清理约 115 个 key；`draw.kind.*.hint` 仍有大量具名拒绝/未建模/not implemented
   文案，需继续分批（本轮只清 6 个机械可见 hint + 18 ribbon）。
5. 仍无真实 GPU、真实 OS 输入、像素 diff 或其它平台运行时验收。
