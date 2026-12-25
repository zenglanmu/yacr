# 机械设计域 UI 复刻第 23 轮验收（2026-12-25）

本轮落地：Heads-up 增加真实“视图设置”下拉（网格 GRID / UCS 图标 UCSICON TOGGLE）；
机械菜单显示 Task Pane 与 CommandManager 的真实 checkmark；component/body 行“属性”
按 `palettesAvailable` 禁用（Web/只读载体不再可点）。

**截图基础设施**：只用项目自带 `scripts/capture-full.sh`（`cad_capture_full`：CAD readback +
WebKitGTK snapshot），**没有使用系统截图工具**。运行在 headless Weston 1600×1000 +
lavapipe（软件 Vulkan）下，内容区 1600×931；交互由真实宿主页面内合成 DOM 事件/
`YACR_PROBE_CAD_SCRIPT_FILE` 驱动，不是 OS 键鼠。截图为软件渲染证据，不是真实 GPU/
物理显示器验收；其它平台运行时 **NOT VERIFIED**。

## 1. 合入提交

| 提交 | 内容 |
|---|---|
| `bc8396e83` | Heads-up View Settings：新增 `viewSettings` group（appearance 后 navigation 前）；新增 `mechanical.headsup.view_settings` 按钮（icon settings，新 key “视图设置/View Settings”，共 12 项）；新 `headsup-view-settings.ts` 两行：网格 `GRID`（overlay.grid/grid）、UCS 图标 `UCSICON TOGGLE`（draw.kind.ucsicon/axes）；复用 shared ContextMenu、portal/anchor/aria、canCommand、disabled 行；没有新增 CAD 命令/IPC/存储 |
| `dd4ce2b6d` | 机械菜单 checkmark：`mechanicalMenuChecked` 读 taskPaneUiSnapshot（显示/隐藏任务窗格 checked=展开）和 ribbonDisplaySnapshot.enabled（CommandManager checked=启用）；DomainMenuBar 机械采用该 resolver 并无条件订阅两个 store；其它 item undefined；concept resolver 保持；无新命令/IPC/存储 |
| `020a70ced` | component/body 行属性项按真实 `palettesAvailable` 启用/禁用：`buildRowContextMenu(row, canCommand, palettesAvailable=true)`；MechanicalTree 传入 `shell.palettesAvailable`，disabled 属性项不关闭/不 runAction；Web/只读载体不再可点；前 3 项保持 |
| `f968e41df` | 修正 `mechanical-menu-checked` 测试对注释中 `SHELL_ACTIONS` token 的误报（扫描前 strip 注释，保留真实代码引用检查） |
| 本轮验证 | 本文件与 `docs/evidence/mechanical-ui-r23-2026-12-25/` |

## 2. 本轮界面与行为变化

- **Heads-up 视图设置**：12 项工具栏现在有“视图设置”下拉；菜单两行 网格 / UCS 图标
  （带图标），按 `canCommand` 启用/禁用；点击走真实命令后关闭；不影响 orientation/
  Hide/Show/Appearance 菜单与 Corner。
- **View 菜单勾选**：`显示/隐藏 CommandManager` 与 `显示/隐藏任务窗格` 变为
  `menuitemcheckbox`；前者 checked=CommandManager 启用，后者 checked=Task Pane 展开。
  真实宿主：Task Pane 开启时 checked=true，点击关闭后 checked=false；“显示”子菜单内
  其它行仍为普通 menuitem。
- **行右键属性门控**：component/body 右键“属性”仅在 `palettesAvailable=true` 时 enabled；
  false 时保留菜单项但 disabled，且 runRowMenu 早退不触发 action；外观/隐藏/缩放不变。

## 3. 主控验证

```text
(cd apps/desktop-ui && npm test)
  PASS: 5658 passed / 0 failed（含 tsc 多 tsconfig；第 22 轮 5631，本轮 +27）
(cd apps/desktop-ui && npm run build)
  PASS: EXIT 0
  dist/assets/index-D81KJiv8.css 761.64 kB
  dist/assets/index-CSRivzv6.js 4,498.06 kB
python3 scripts/check-i18n.py       PASS: 10609 keys，2 catalogs
python3 scripts/check-file-size.py  PASS: 6843 code files，limit 1000
python3 scripts/check-file-naming.py PASS
cargo build -p app-linux --bin yacr --features tauri/custom-protocol --locked
  PASS: EXIT 0（Finished dev profile，11.64s）
```

## 4. 项目自带截图基础设施 + 真实宿主探针

采集：Weston headless 1600×1000 + lavapipe，`scripts/capture-full.sh --no-build --dwg
<fixture> --out <png> --at 18 --timeout 80`；交互 run 附加 `YACR_PROBE_CAD_SCRIPT_FILE`。
日志/脚本在 `docs/evidence/mechanical-ui-r23-2026-12-25/`。

- **菜单 checked**（`mechanical-feature-history.ymodel`）：
  - “显示”子菜单：`显示/隐藏 CommandManager` role=menuitemcheckbox checked=true；
    `显示/隐藏任务窗格` checked=true；点击 Task Pane 行后重新打开菜单，任务窗格行
    checked=false（CommandManager 仍 true）；其它行 checked=null roster=menuitem。
- **Heads-up 视图设置**：
  - 按钮 12 项含 `视图设置`；点击后菜单 2 行 `网格`、`UCS 图标（UCSICON）`，均 enabled
    且带图标；真实宿主 `canCommand` 允许 GRID/UCSICON TOGGLE。
- **截图产物**：
  - `docs/evidence/mechanical-ui-r23-2026-12-25/view-settings-menu-checked-full.png`
    （Heads-up 视图设置菜单打开；菜单栏/停靠/树工作区）
  - 日志/脚本 `capture-view-settings-menu-checked.log`、`probe-view-settings-menu-checked.js`

未能验证：真实 GPU/物理显示器、真实 OS 鼠标/键盘/焦点/IME、DPI/缩放、像素 diff、
Windows/macOS/Android/Web 运行时；`palettesAvailable=false` 的真实 Web 行菜单 DOM
（只有模型/源码测试）；点击 GRID/UCSICON 后实际显示状态未测（只验证菜单与准入）；
菜单 checked 在打开菜单期间 store 变化的热更新由源码/测试覆盖；View 子菜单“显示”
因条目阈值成为子菜单；Create 的 `UCSICON TOGGLE` 真实 host 语法运行时未在本轮点击。

## 5. 与参考的剩余差距（下一轮候选）

1. View Settings 只做 Grid/UCS 图标两项；官方还包括 Shadows/Fog/Scene/Display States 等
   无机械域命令/状态的项，未伪造。
2. 菜单 checked 只覆盖 Task Pane/CommandManager 两行；其它 toggle 行未逐一接入。
3. `palettesAvailable=false` 仅有模型/源码证据，未在真实 Web 载体跑行菜单。
4. 外部 Help/上下文工具栏/Autodesk/DisplayManager 等剩余参考能力仍需后续轮次；
   仍无真实 GPU、真实 OS 输入、像素 diff 或其它平台运行时验收。
