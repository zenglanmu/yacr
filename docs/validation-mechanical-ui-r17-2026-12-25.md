# 机械设计域 UI 复刻第 17 轮验收（2026-12-25）

本轮落地：CommandManager 增加会话级启用/停用（View 菜单可恢复，右键菜单
Enable CommandManager 勾选，reset 恢复启用）；特征上下文工具栏增加只读特征名称标签；
清理剩余非 draw.kind/ribbon 用户文案 118 key。

**截图基础设施**：只用项目自带 `scripts/capture-full.sh`（`cad_capture_full`：CAD readback +
WebKitGTK snapshot），**没有使用系统截图工具**。运行在 headless Weston 1600×1000 +
lavapipe（软件 Vulkan）下，内容区 1600×931；交互由真实宿主页面内合成 DOM 事件/
`YACR_PROBE_CAD_SCRIPT_FILE` 驱动，不是 OS 键鼠。截图为软件渲染证据，不是真实 GPU/
物理显示器验收；其它平台运行时 **NOT VERIFIED**。

## 1. 合入提交

| 提交 | 内容 |
|---|---|
| `65b68096a` | CommandManager session enable：`ribbon-display-store` 增加 `enabled`（默认 true），`toggleCommandManager()` 保留 hidden/order/largeButtons；reset 恢复 true；below 且禁用时 `DomainRibbonBand` 不渲染 ribbon、不注册 Ctrl+Page、不渲染菜单；恢复后保留顺序/隐藏/紧凑；新增 `SHELL_ACTIONS.commandManager` 与 shell runAction 切换；机械 View 菜单“显示/隐藏 CommandManager”；页签右键新增可勾选 `Enable CommandManager` section（独立 section）；新增 2 个 i18n key |
| `d92d230f5` | 特征上下文工具栏前置只读名称标签：`featureToolbarLabelKey(row)` 复用 `featureOperationKey`（未知 token fallback raw）；`FeatureContextToolbar` 在 5 个图标前显示 label span，title/aria 同文本、不可点击、不抢焦点、不触发 action；标签最大宽 110px 截断、pointer 穿透、右侧分隔线；5 按钮/placement/portal/listener 不变 |
| `102f7b3b2` | 文案清理 118 key（中英同步）：范围 = 除 `draw.kind.*`/`ribbon.*` 外所有当前开发词 value；包含 `bim.*`、`measure.kind.*`、`mechanical.pending.*`、`command.menu.*`、`open.notice.*`、`status.tool_parameter.*`、`view.gallery.*` 等；保留 BIM/测量/机械 pending 真实边界；无 key 增删 |
| `687614c10` | 修正 `text-format-dialog.test.ts` 的 `尚未接入` 断言到新文案（测试修复，全量失败由主控派发） |
| 本轮验证 | 本文件与 `docs/evidence/mechanical-ui-r17-2026-12-25/` |

## 2. 本轮界面与行为变化

- **CommandManager 开关**：View 菜单新增“显示/隐藏 CommandManager”，点击后 ribbon 整体
  消失（tabs 0），菜单栏/工作区保留；再次点击恢复 7 个页签及原顺序/隐藏/紧凑状态。
  页签右键新增可勾选项 `Enable CommandManager`（独立 section），checked=enabled；
  关闭后菜单关闭、ribbon 消失，再通过 View 菜单恢复。reset 行将 disabled 视为非默认并
  恢复启用；禁用时不注册 Ctrl+Page、不渲染菜单。
- **特征上下文工具栏标签**：工具栏左侧显示当前特征名（如“拉伸”），只读、不可点、
  不抢焦点；超过最大宽度省略；title/aria 为同一名称；5 个动作按钮与 placement 保持不变。
- **文案**：118 个剩余非 draw.kind/ribbon key 改为用户语言；BIM 面板/视图、测量参数、
  机械 pending、命令菜单、打开提示等真实限制保留。

## 3. 主控验证

```text
(cd apps/desktop-ui && npm test)
  PASS: 5558 passed / 0 failed（含 tsc 多 tsconfig；第 16 轮 5541，本轮 +17）
(cd apps/desktop-ui && npm run build)
  PASS: EXIT 0
  dist/assets/index-BYWCT2lw.css 748.14 kB
  dist/assets/index-DdWYiw_5.js 4,481.28 kB
python3 scripts/check-i18n.py       PASS: 10593 keys，2 catalogs
python3 scripts/check-file-size.py  PASS: 6810 code files，limit 1000
python3 scripts/check-file-naming.py PASS
cargo build -p app-linux --bin yacr --features tauri/custom-protocol --locked
  PASS: EXIT 0（Finished dev profile，11.66s）
```

## 4. 项目自带截图基础设施 + 真实宿主探针

采集：Weston headless 1600×1000 + lavapipe，`scripts/capture-full.sh --no-build --dwg
<fixture> --out <png> --at 16 --timeout 75`；交互 run 附加 `YACR_PROBE_CAD_SCRIPT_FILE`。
日志/脚本在 `docs/evidence/mechanical-ui-r17-2026-12-25/`。

- **CommandManager 启用/停用**（`mechanical-feature-history.ymodel`）：
  - 打开“视图”菜单，条目含 `显示/隐藏 CommandManager`；点击后
    `ribbonAfterOff=false`、`tabsAfterOff=0`；再次打开“视图”并点击同项后
    `ribbonAfterOn=true`、`tabsAfterOn=7`。
  - 右键 `Enable CommandManager` 项与 reset 行为由单测覆盖（本轮真实宿主未点右键菜单）。
- **特征工具栏标签**：点击“拉伸”行后 `.sw-feature-toolbar__label` 文本/title/aria 均为
  `拉伸`，`.sw-feature-toolbar` 仍存在；选择工具栏与 breadcrumbs 保持。
- **截图产物**：
  - `docs/evidence/mechanical-ui-r17-2026-12-25/commandmanager-toggle-feature-label-full.png`
    （CommandManager 已恢复 7 页签；拉伸行旁工具栏显示“拉伸”标签 + 5 图标；顶部选择
    工具栏；右侧停靠 Task Pane rail）
  - 日志/脚本 `capture-commandmanager-toggle-feature-label.log`、
    `probe-commandmanager-toggle-feature-label.js`

未能验证：真实 GPU/物理显示器、真实 OS 鼠标/键盘/焦点/IME、DPI/缩放、像素 diff、
Windows/macOS/Android/Web 运行时；右键 `Enable CommandManager` 勾选项未真实点击；
reset 的 enabled 恢复未真实点击；禁用态 Ctrl+Page 不拦截只由单测/源码覆盖；工具栏标签
截断/pointer 穿透/深色主题未真机测；118 key 文案只做静态/单测。

## 5. 与参考的剩余差距（下一轮候选）

1. 官方右键菜单还包含 Tabs/Toolbars 子菜单、Customize...、Reset to factory defaults；
   我们已做 enable/可见性/顺序/显示全部/大按钮/reset，但未做 Tabs/Toolbars 子菜单和
   Customize 对话框；官方没有拖拽 reset 图证据。
2. 特征工具栏只显示特征名标签，不是官方 E1 下拉选择器；component/mate/body 行仍无
   完整 context toolbar；快速配置/快速配合等未实现。
3. 文案已清到：除 `draw.kind.*` 外基本无开发词（118 key 本轮）；`draw.kind.*.hint` 仍有约
   314 个 key 的具体开发口吻，需下一批处理（标签已在第 13 轮清完）。
4. 仍无真实 GPU、真实 OS 输入、像素 diff 或其它平台运行时验收。
