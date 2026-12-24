# 机械设计域 UI 复刻第 10 轮验收（2026-12-25）

本轮落地：Task Pane 从 absolute overlay 改为**workspace 右侧真实停靠列**（图标栏在左、
内容区在右，打开时画布缩窄且不再遮挡 ViewCube）；特征编辑 PropertyManager 支持 Enter
确认/Escape 取消；Heads-up 视图定向按钮打开七个真实标准视图菜单；继续清理状态栏/工具
提示/注释比例/参考平面等 10 个用户可见 key 的开发口吻。

**截图基础设施**：只用项目自带 `scripts/capture-full.sh`（`cad_capture_full`：CAD readback +
WebKitGTK snapshot），**没有使用系统截图工具**。运行在 headless Weston 1600×1000 +
lavapipe（软件 Vulkan）下，内容区 1600×931；交互由真实宿主页面内合成 DOM 事件/
`YACR_PROBE_CAD_SCRIPT_FILE` 驱动，不是 OS 键鼠。截图为软件渲染证据，不是真实 GPU/
物理显示器验收；其它平台运行时 **NOT VERIFIED**。

## 1. 合入提交

| 提交 | 内容 |
|---|---|
| `c6c477cb1` | Task Pane 停靠：Workspace 中把 `<MechanicalTaskPane />` 从 `.workspace__canvas` 内移到 canvas 之后；根节点变 `.sw-taskpane-dock` flex 列（rail 30px + drawer 350px，rail 在 drawer 左）；移除 absolute/right/z-index overlay 定位，抽屉打开真实占宽、画布缩窄；保留 8 入口/内容/折叠/参数/活动态 |
| `1a53f3572` | 特征编辑 PropertyManager 键盘：Enter（数字输入、非 busy、非 IME/已处理）→ 共享 `submitFeatureEdit(t)`；Escape → `cancelFeatureEdit()`；`property-keyboard.ts` 纯 helper |
| `6d6c5ccdf` | Heads-up 视图定向按钮改为打开共享 ContextMenu 里的七个真实标准视图（menu portal 到 body），选择后 `shell.runStandardView(view)`；其它按钮/分组/分隔保留 |
| `85d5425dc` | 第二批用户文案清理（10 key）：取点不可用、工具无参数、MTEXT 范围、块输入提示、文字比例、注释比例、选择循环、多段线宽度、参考平面提示；去掉开发词/宿主/cad_status 等 |
| `c6c477cb1` 之后 | 本轮验证与截图证据（本文件） |

## 2. 本轮界面与行为变化

- **Task Pane 停靠**：`.workspace` flex row 中，TaskPane 成为画布右侧实际列；rail 30px
  （折叠 24px）在左，350px 内容抽屉在右；打开时 canvas 宽度实际减少 350px，ViewCube
  随画布左移且不再被覆盖；右侧仍预留导航 dock 的 `--navrail-w + 8px` 带；8 入口/折叠/
  content/action/参数面板语义保持。
- **PropertyManager 键盘**：在特征编辑字段按 Enter 提交同一 `FEATUREEDIT` 共享 action，
  Escape 取消同一本地 edit；busy、IME composition/keyCode 229、defaultPrevented 不触发；
  按钮上的 Enter 不重复提交。
- **Heads-up 视图定向**：点击定向按钮打开 seven-row 标准视图菜单（俯/仰/前/后/左/右/
  等轴测），不可用视图保留但禁用；Home/2D↔3D/投影仍在 ViewCube 菜单；其它 Heads-up
  入口保持原命令/准入。
- **用户文案**：第二批清理 10 个 key，保留真实边界（无参数、块列表不可选、块属性/动态
  选项不可用、比例超范围不接受、注释比例范围、选择循环不能直接指定、多段线不支持逐段
  变宽、参考平面不能在其上建草图等），中英文同步。

## 3. 主控验证

```text
(cd apps/desktop-ui && npm test)
  PASS: 5418 passed / 0 failed（含 tsc 多 tsconfig；第 9 轮 5402，本轮 +16）
(cd apps/desktop-ui && npm run build)
  PASS: EXIT 0
  dist/assets/index-CJAWcsLh.css 743.71 kB
  dist/assets/index-BrbSDq9N.js 4,496.18 kB
python3 scripts/check-i18n.py       PASS: 10584 keys，2 catalogs
python3 scripts/check-file-size.py  PASS: 6775 code files，limit 1000
python3 scripts/check-file-naming.py PASS
cargo build -p app-linux --bin yacr --features tauri/custom-protocol --locked
  PASS: EXIT 0（Finished dev profile，11.55s）
```

## 4. 项目自带截图基础设施 + 真实宿主探针

采集：Weston headless 1600×1000 + lavapipe，`scripts/capture-full.sh --no-build --dwg
<fixture> --out <png> --at 16/18 --timeout 75/80`；交互 run 附加 `YACR_PROBE_CAD_SCRIPT_FILE`。
日志/脚本在 `docs/evidence/mechanical-ui-r10-2026-12-25/`。

- **Task Pane 停靠 + 参数抽屉**（`mechanical-feature-history.ymodel`）：
  - 打开前 `canvas {x:286,w:1219,right:1505}`、`rail {x:1506,w:30}`、`dock w:95`、
    `viewcube {x:1307,w:128}`；
  - 点“参数管理器”后 `canvas {x:286,w:869,right:1155}`（缩窄 350）、`rail {x:1156,w:30}`、
    `drawer {x:1186,w:350,right:1536}`、`dock w:445`、`viewcube {x:957,w:128}`；
    `railLeftOfDrawer=true`、`drawerOverlapsCanvas=false`、`drawerOverlapsViewCube=false`、
    `canvasShrank=true`；抽屉标题“参数管理器”、`paramsPanel=true`。
- **PropertyManager 键盘 + Heads-up 定向菜单**（`mechanical-feature-rebuild.ymodel`）：
  - 打开特征编辑后对数字输入派发 Escape：`pmAfterEscape=false`；
  - 重新打开、将距离改为 24 对输入派发 Enter：`pmAfterEnter=false`、
    `statusErrorAfterEnter=null`，切回 FeatureManager 树显示 `拉伸 24.00`；
  - 点击 Heads-up 等轴测/定向按钮后菜单七项为
    `俯视/仰视/前视/后视/左视/右视/等轴测`，全部 enabled。
- **截图产物**：
  - `docs/evidence/mechanical-ui-r10-2026-12-25/docked-taskpane-parameters-full.png`
    （Task Pane 停靠列：rail 在左、350px 参数内容在右；画布缩窄、ViewCube 左移不遮挡）
  - `docs/evidence/mechanical-ui-r10-2026-12-25/view-orientation-menu-pm-enter-full.png`
    （Enter 提交后拉伸 24.00、Heads-up 展开七标准视图菜单、右侧停靠 rail 仍可见）
  - `capture-*.log`、`probe-*.js`

未能验证：真实 GPU/物理显示器（软件渲染）、真实 OS 键盘/鼠标/焦点/IME、DPI/缩放、
像素 diff、Windows/macOS/Android/Web 运行时；Heads-up 菜单项真实点击切换相机未测
（菜单显示/availability 已测）；PM Enter/Escape 为合成 DOM 键盘事件；TaskPane 抽屉
实际滚动/关闭/折叠在真实鼠标下未测；导航 dock 右侧 65px 预留带的真实视觉仍为估算。

## 5. 与参考的剩余差距（下一轮候选）

1. Task Pane 停靠后右侧仍预留 `--navrail-w + 8px`（65px）导航带，内容不直接贴窗口
   右缘；官方图的内容到右缘。图标栏 30px 接近官方 26–31px，但需统一标尺。
2. Heads-up 定向菜单只提供文字标准视图，无图标/预览；菜单项未真实切换相机验证。
3. PropertyManager 键盘 Enter/Esc 只覆盖特征编辑字段；工具 PM/危害角落仍未全部
   keyboard parity（工具 Enter/Esc 仍走全局）。
4. 文案清理累计 17 key，但全仓仍有大量历史开发口吻 i18n（status/tool/绘图/调试等），
   需要继续分批治理。
5. 仍无真实 GPU、真实 OS 输入、像素 diff 或其它平台运行时验收。
