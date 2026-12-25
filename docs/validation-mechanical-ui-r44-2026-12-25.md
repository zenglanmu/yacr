# 机械设计域 UI 复刻第 44 轮验收（2026-12-25）

本轮落地：机械 View 菜单新增“视图定向…”入口与 7 个真实标准视图 tile 的模态对话框；
点击 tile 走既有 `shell.runStandardView`；Help Center 真实目录随新菜单 action 增至 155 条。

**截图基础设施**：只用项目自带 `scripts/capture-full.sh`（`cad_capture_full`：CAD readback +
WebKitGTK snapshot），**没有使用系统截图工具**。运行在 headless Weston 1600×1000 +
lavapipe（软件 Vulkan）下，内容区 1600×931；交互由真实宿主页面内合成 DOM 事件/
`YACR_PROBE_CAD_SCRIPT_FILE` 驱动，不是 OS 键鼠。截图为软件渲染证据，不是真实 GPU/
物理显示器验收；其它平台运行时 **NOT VERIFIED**。

## 1. 合入提交

| 提交 | 内容 |
|---|---|
| `209dc1d66` | View Orientation：`view-orientation-store` session open 默认 false；`SHELL_ACTIONS.viewOrientation = 'viewOrientation'` + shell-value toggle；`VIEW_STANDARD` 保留 7 真实标准视图/顺序并在末尾追加 `mechanical.menu.view_orientation`（icon view、action、非 command）；`ViewOrientationDialog` portal 模态，7 个 `STANDARD_VIEWS` tile 复用 icon/label，enabled 由 `standardViewAvailable(shell, view)`，点击 `shell.runStandardView`；关闭/Escape/backdrop/aria/focus trap/焦点恢复；机械域桌面非 viewer/mobile/documentVisible gate，gate 失效关闭 store；Workspace 单挂载；新 key `mechanical.item.view_orientation`（zh 视图定向…/en View Orientation…）；无新 CAD 命令/IPC/storage |
| `5bd55288b` | 修正 tsc：ViewOrientationDialog tile 的 `entry.icon` 窄化为 `IconName`，补源码类型断言 |
| 本轮验证 | 本文件与 `docs/evidence/mechanical-ui-r44-2026-12-25/` |

## 2. 本轮界面与行为变化

- **视图定向入口**：View > 标准视图子菜单保留 `俯视/仰视/前视/后视/左视/右视/等轴测`
  7 项，再追加 `视图定向…`；点击打开对话框标题 `视图定向…`。
- **对话框**：7 个真实标准视图 tile，全部带 icon、当前全部 enabled；对应视图名称来自
  `view.standard.*`；点击 tile 调 `shell.runStandardView` 走既有标准视图路径；无新命令。
- **Help Center**：新菜单 action 被真实目录收集，条目 154→155（候选 121→122、隐藏候选
  113→114）；未新增 CAD 命令/IPC/storage。

## 3. 主控验证

```text
(cd apps/desktop-ui && npm test)
  PASS: 5978 passed / 0 failed（含 tsc 多 tsconfig；第 43 轮 5967，本轮 +11）
(cd apps/desktop-ui && npm run build)
  PASS: EXIT 0
  dist/assets/index-T-Qdv43f.css 781.67 kB
  dist/assets/index-DirBNMEt.js 4,549.34 kB
python3 scripts/check-i18n.py       PASS: 10624 keys，2 catalogs
python3 scripts/check-file-size.py  PASS: 6934 code files，limit 1000
python3 scripts/check-file-naming.py PASS
cargo build -p app-linux --bin yacr --features tauri/custom-protocol --locked
  PASS: EXIT 0（Finished dev profile，11.84s）
```

## 4. 项目自带截图基础设施 + 真实宿主探针

采集：Weston headless 1600×1000 + lavapipe，`scripts/capture-full.sh --no-build --dwg
<fixture> --out <png> --at 16 --timeout 75`；交互 run 附加 `YACR_PROBE_CAD_SCRIPT_FILE`。
日志/脚本在 `docs/evidence/mechanical-ui-r44-2026-12-25/`。

- **View 菜单**：根菜单项含 `标准视图`；进入后 labels 含 7 标准视图 + `视图定向…`；
  点击后 dialog=true、标题=`视图定向…`。
- **Dialog tiles**：`sw-view-orientation__view` 共 7 项：
  `俯视/仰视/前视/后视/左视/右视/等轴测`，全部 disabled=false、icon=true；点击 `俯视`
  不报错。
- **截图产物**：
  - `docs/evidence/mechanical-ui-r44-2026-12-25/view-orientation-dialog-full.png`
  - 日志/脚本 `capture-*.log`、`probe-*.js`

未能验证：真实 GPU/物理显示器、真实 OS 鼠标/键盘/焦点/IME、DPI/缩放、像素 diff、
Windows/macOS/Android/Web 运行时；点击 tile 的真实相机变化未通过截图/读取相机确认
（仅走 `shell.runStandardView` 源码/真实宿主点击不报错）；Tab 焦点陷阱/Escape/backdrop
真实键盘路径未逐项测；官方参考未提供 `View Orientation` 对话框 PNG，本轮按现有 7 标准
视图真实数据构建弹窗（没有新造视图/命令）。

## 5. 与参考的剩余差距（下一轮候选）

1. View Orientation 对话框是基于真实 7 标准视图的补充弹窗；官方参考页未提供该对话框 PNG，
   不声明像素级对照；未做相机/当前视图高亮/自定义视图相机。
2. Help Center 155 条真实命令；TaskPane/Manager/Heads-up 自定义/持久化/浮动/宽度等子集
   需真机/多平台验收。
3. Simplified Interface 仍缺官方 3DEXPERIENCE/Design Library 真实内容页、Basic Assembly/
   Drawing Tools、View > Workspace 层级入口。
4. 仍无真实 GPU、真实 OS 输入、像素 diff 或其它平台运行时验收。
