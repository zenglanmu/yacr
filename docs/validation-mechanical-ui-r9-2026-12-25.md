# 机械设计域 UI 复刻第 9 轮验收（2026-12-25）

本轮落地：用户界面文案清理（机械/ViewCube/View Palette/参数管理器，去除开发口吻）；
活动工具 PropertyManager 标题栏增加真实确认/取消按钮；Task Pane 抽屉宽 350px 并加入
真实参数管理器内容；ViewCube 右键菜单增加七个真实标准视图。

**截图基础设施**：只用项目自带 `scripts/capture-full.sh`（`cad_capture_full`：CAD readback +
WebKitGTK snapshot），**没有使用系统截图工具**。运行在 headless Weston 1600×1000 +
lavapipe（软件 Vulkan）下，内容区 1600×931；交互由真实宿主页面内合成 DOM 事件/
`YACR_PROBE_CAD_SCRIPT_FILE` 驱动，不是 OS 键鼠。截图为软件渲染证据，不是真实 GPU/
物理显示器验收；其它平台运行时 **NOT VERIFIED**。

## 1. 合入提交

| 提交 | 内容 |
|---|---|
| `ea973c6ce` | 清理 6 个用户可见 key 的开发口吻（ViewCube 不可用/标准视图限制、View Palette 放置说明、截面属性范围、机械 constraint/assembly pending）；双目录同步；更新/新增文案契约测试 |
| `24070689e` | 追加清理 `parameters.solver_not_modeled`（Task 9 参数管理器内容里暴露的“本构建未建模”），改为“约束参数由求解器及尺寸/约束命令管理；此处仅管理用户参数表” |
| `7e75e7ff4` | 活动工具 PropertyManager 标题栏增加绿色确认/红色取消按钮，调用真实 `shell.submitCommand('CONFIRM')`/`('CANCEL')`；不本地改工具状态、不调用 feature action；无新命令/IPC/存储 |
| `96e839cb1` | Task Pane 抽屉：参数管理器由 action 改为 content（第 4 位），抽屉内复用 `<ParamsPanel />`（隐藏其内部 header 仅限抽屉内）；抽屉宽 260→350px，图标栏 34px 保持；8 入口顺序/标签不变 |
| `912ab9402` | ViewCube 右键菜单增加 `viewcube.standard_views` 七个真实标准视图（top/bottom/front/back/left/right/isometric），availability 决定 enabled；onRun 走 `shell.runStandardView`；Home/2D↔3D/Projection 保留 |

## 2. 本轮界面与行为变化

- **用户可见文案**：移除“宿主/ADR/尚未实现/未建模/not implemented/not modelled”等开发词；
  保留真实边界（视图方向不可用、仅六面/主页标准视图、View Palette 放在默认位置、截面
  属性只读、穿透约束不可用、独立零件文档不可创建、参数表仅管理用户参数）。
- **工具 PM**：标题栏右侧增加 check/X 按钮，确认/取消走与 Confirmation Corner 相同的
  `CONFIRM`/`CANCEL` 命令 funnel；工具结束由 host `cad_status.tool` 决定，不伪造面板关闭。
- **Task Pane**：参数管理器打开在右侧 350px 内容抽屉内，渲染真实 `ParamsPanel`；内部
  `.palette__head` 在抽屉内隐藏以避免重复标题/关闭；抽屉外 ParamsPanel 不受影响；
  4 个 content（视图调色板/外观/属性/参数管理器）+ 4 个 action（文件信息/选项/动作录制器/
  诊断）共 8 个真实入口；折叠清空抽屉。
- **ViewCube 菜单**：右键菜单新增七个标准视图（保留 Home、二维/三维、投影）；不可用视图
  仍显示但禁用；标准视图调用统一走 `shell.runStandardView`。

## 3. 主控验证

```text
(cd apps/desktop-ui && npm test)
  PASS: 5402 passed / 0 failed（含 tsc 多 tsconfig；第 8 轮 5388，本轮 +14）
(cd apps/desktop-ui && npm run build)
  PASS: EXIT 0
  dist/assets/index-Bw03dYTs.css 743.68 kB
  dist/assets/index-n6eKptzH.js 4,494.72 kB
python3 scripts/check-i18n.py       PASS: 10584 keys，2 catalogs
python3 scripts/check-file-size.py  PASS: 6769 code files，limit 1000
python3 scripts/check-file-naming.py PASS
cargo build -p app-linux --bin yacr --features tauri/custom-protocol --locked
  PASS: EXIT 0（Finished dev profile，11.46s）
```

## 4. 项目自带截图基础设施 + 真实宿主探针

采集：Weston headless 1600×1000 + lavapipe，`scripts/capture-full.sh --no-build --dwg
<fixture> --out <png> --at 16 --timeout 75`；交互 run 附加 `YACR_PROBE_CAD_SCRIPT_FILE`。
日志/脚本在 `docs/evidence/mechanical-ui-r9-2026-12-25/`。

- **Task Pane 文案/参数抽屉**（`mechanical-feature-history.ymodel`）：
  - 视图调色板内容文本已无“宿主/尚未实现/未实现/未建模/未接线”等词；
    `viewDrawerDevWords=false`；文案为“单击视图，将其放到当前图纸的默认位置。”。
  - 点击“参数管理器”：抽屉存在，标题 `参数管理器`，`paramsPanel=true`，内部
    `.palette__head` 计算样式 `display: none`，抽屉 rect `{x:1216,y:265,w:350,h:372}`；
    参数面板文本为“尺寸与几何约束参数由约束求解器及对应的尺寸、约束命令管理；此处仅管理
    用户参数表。 基表（无配置） 此图形还没有用户参数。 创建…”。无开发词。
- **工具 PM 标题栏 / ViewCube 菜单**（同一 run，LINE 工具取消后打开 ViewCube 菜单）：
  - 工具 PM header action titles `["回车确认","Esc 取消"]`；点取消后
    `toolPmAfterCancel=false`、`cornerAfterCancel=false`、
    `managerAfterCancel="FeatureManager"`（自动恢复）。
  - ViewCube 右键菜单 10 项：`主页（等轴测）/俯视/仰视/前视/后视/左视/右视/等轴测/二维 / 三维/投影`
    全部 enabled（标准视图可用）。
- **截图产物**：
  - `docs/evidence/mechanical-ui-r9-2026-12-25/taskpane-parameters-drawer-full.png`
    （350px Task Pane 参数管理器抽屉、干净文案、查看参数表/创建表单）
  - `docs/evidence/mechanical-ui-r9-2026-12-25/viewcube-standard-views-menu-full.png`
    （ViewCube 右键标准视图菜单、右侧 Task Pane 8 入口、树选中高亮）
  - 日志/脚本 `capture-*.log`、`probe-*.js`

未能验证：真实 GPU/物理显示器（软件渲染）、真实 OS 鼠标/键盘/焦点/IME、DPI/缩放、
像素 diff、Windows/macOS/Android/Web 运行时；ViewCube 菜单项真实点击切换相机未测
（菜单显示与 availability 已测）；TaskPane 参数表真实写入未测；ToolPM header 确认按钮
未点击（取消已点击，确认由 shared funnel 测试覆盖）；参数面板真实滚动/窄窗口未测。

## 5. 与参考的剩余差距（下一轮候选）

1. Task Pane 图标栏当前 34px，最新官方 content 图实测约 26px；抽屉宽已按约 350px 对齐，
   但图标栏/图标尺寸仍需统一标尺；内容抽屉是覆盖层并会盖住 ViewCube，官方是停靠内容区。
2. Task Pane 四个 content 中参数管理器是自有入口；官方 Resources/Design Library/File
   Explorer 等仍无真实内容，不伪造。
3. ViewCube 菜单七标准视图可用，但菜单只有文字无图标/预览；真实相机切换/禁用视图效果
   只做静态/探针菜单验证。
4. 文案清理只覆盖机械/ViewCube/View Palette/参数管理相关 7 key；全仓仍存在其它历史
   开发口吻的 i18n key，需分批治理。
5. 仍无真实 GPU、真实 OS 输入、像素 diff 或其它平台运行时验收。
