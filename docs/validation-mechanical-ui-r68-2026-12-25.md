# 机械设计域 UI 复刻第 68 轮验收（2026-12-25）

本轮落地：实现官方 Quick Access Tools 位置选项 `Show in the Menu Bar` /
`Show in the CommandManager`：把现有共享 QAT 在标题行与机械 CommandManager band 之间
真实移动；不复制命令/不新增命令 IPC 存储；默认 menuBar（session）。

**截图基础设施**：只用项目自带 `scripts/capture-full.sh`（`cad_capture_full`：CAD readback +
WebKitGTK snapshot），**没有使用系统截图工具**。运行在 headless Weston 1600×1000 +
lavapipe（软件 Vulkan）下，内容区 1600×931；交互由真实宿主页面内合成 DOM 事件/
`YACR_PROBE_CAD_SCRIPT_FILE` 驱动，不是 OS 键鼠。截图为软件渲染证据，不是真实 GPU/
物理显示器验收；其它平台运行时 **NOT VERIFIED**。

## 1. 合入提交

| 提交 | 内容 |
|---|---|
| `7afaf3460` | QAT 位置：新 `qat-location-store` session `'menuBar' | 'commandManager'`（默认 menuBar；snapshot/subscribe/set/reset；纯判定；无 storage/DOM/IPC/React/命令）；从 TitleBar 提取共享 `QuickAccessToolbar`（保持 NEW/OPEN/SAVE[/PLOT]/UNDO/REDO 顺序、file/history 分组、canCommand、refusal、viewer 仅 OPEN、QatCustomizeMenu）；TitleBar location=menuBar 渲染、commandManager 不渲染；DomainRibbonBand 仅 below 机械 CommandManager 且启用、ribbon 可见、location=commandManager、非 viewer 时渲染同一 QAT row（其它 profile/禁用/隐藏/viewer 回退标题）；Customize Toolbars 页新增 radiogroup `ribbon.qat_in_menu_bar`/`ribbon.qat_in_commandmanager`，checked/onChange 接 store；Reset 恢复位置 menuBar 并纳入 `toolbarsAtDefaults`；新机械域 CSS/2 i18n key；无新命令 IPC storage |
| `fda461f51` | 主控测试报错后派发修正：QAT 提取后旧源码断言改指向共享 `QuickAccessToolbar`，保留 toolbarVisible 早返回、QatCustomizeMenu 顺序、viewer/QAT 项约束 |
| 本轮验证 | 本文件与 `docs/evidence/mechanical-ui-r68-2026-12-25/` |

## 2. 本轮界面与行为变化

- 默认标题行 `.titlebar .qat` 1 个、band .qat 0；Toolbars 页 radios：
  `在菜单栏中显示` checked=true、`在 CommandManager 中显示` checked=false。
- 选择 `在 CommandManager 中显示` 后：title QAT 移除（0）、band QAT 1、
  `.ribbon__qat-row` 存在；QAT 项/顺序/分组/准入/自定义菜单保持；Reset 会回 menuBar。
- QAT 位置为 session-only（不持久化），其它 profile/CommandManager 禁用/ribbon 隐藏/viewer
  回退标题行；无新 window 监听/命令/IPC/storage。

## 3. 主控验证

```text
(cd apps/desktop-ui && npm test)
  PASS: 6121 passed / 0 failed（含 tsc 多 tsconfig；第 67 轮 6111，本轮 +10）
(cd apps/desktop-ui && npm run build)
  PASS: EXIT 0
  dist/assets/index-C4Wb-P1t.css 794.08 kB
  dist/assets/index-aJNnsgaD.js 4,576.94 kB
python3 scripts/check-i18n.py       PASS: 10646 keys，2 catalogs
python3 scripts/check-file-size.py  PASS: 6987 code files，limit 1000
python3 scripts/check-file-naming.py PASS
cargo build -p app-linux --bin yacr --features tauri/custom-protocol --locked
  PASS: EXIT 0（Finished dev profile，11.75s）
```

## 4. 项目自带截图基础设施 + 真实宿主探针

采集：Weston headless 1600×1000 + lavapipe，`scripts/capture-full.sh --no-build --dwg
<fixture> --out <png> --at 16 --timeout 75`；交互 run 附加 `YACR_PROBE_CAD_SCRIPT_FILE`。
日志/脚本在 `docs/evidence/mechanical-ui-r68-2026-12-25/`。

- initialTitle=1、initialBand=0；radios 如上；点击 CommandManager radio 后
  afterTitle=0、afterBand=1、bandQatRow=true（截图停在 QAT 位于 CommandManager 状态）。
- 截图 `qat-in-commandmanager-full.png`、日志 `capture-*`、探针 `probe-*`。

未能验证：真实 GPU/物理显示器、真实 OS 输入/焦点/IME/DPI、Windows/macOS/Android/Web
运行时；真实 QAT 按钮/自定义菜单在新位置点击、窄视口/切换域/禁用 CommandManager/
viewer 回退的宿主点验未逐项做；位置为 session-only，不跨重启；其它 profile 只有
source/contract；跨平台未验证。

## 5. 与参考的剩余差距（下一轮候选）

1. QAT Menu Bar/CommandManager 位置已实现（session-only，机械 below CommandManager）；
   其它 profile 仅 fallback 标题；无持久化。
2. Context Toolbar Quick Mates / Show flip alignment / Lock rotation after quick mates /
   Show in shortcut menu 未实现。
3. Simplified Interface 真实 3DEXPERIENCE/Design Library 内容、Basic Assembly/Drawing Tools
   仍缺。
4. 仍无真实 GPU、真实 OS 输入、像素 diff 或其它平台运行时验收。
