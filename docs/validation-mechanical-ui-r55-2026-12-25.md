# 机械设计域 UI 复刻第 55 轮验收（2026-12-25）

本轮落地：Customize Toolbars 页增加真实“恢复默认值”（部分官方 Reset to Defaults）：
将 Context Toolbar 偏好恢复默认 true；QAT 隐藏时通过真实 TOOLBAR 命令显示；两项均默认时
按钮禁用；不伪造未支持的 Lock/Quick Access 位置。

**截图基础设施**：只用项目自带 `scripts/capture-full.sh`（`cad_capture_full`：CAD readback +
WebKitGTK snapshot），**没有使用系统截图工具**。运行在 headless Weston 1600×1000 +
lavapipe（软件 Vulkan）下，内容区 1600×931；交互由真实宿主页面内合成 DOM 事件/
`YACR_PROBE_CAD_SCRIPT_FILE` 驱动，不是 OS 键鼠。截图为软件渲染证据，不是真实 GPU/
物理显示器验收；其它平台运行时 **NOT VERIFIED**。

## 1. 合入提交

| 提交 | 内容 |
|---|---|
| `cfb801d65` | Toolbars Reset：Toolbars 页 QAT 分区后新增真实 Button（icon refresh，新 key `ribbon.reset_toolbars_defaults` zh 恢复默认值/en Reset to Defaults）；handler `resetToolbarsToDefaults`：viewer 直接 return；调用 `resetContextToolbar()`（默认 true，checkbox 由 store 刷新）；仅 `!shell.toolbarVisible` 时 `shell.runCommand('TOOLBAR')`（与 QatCustomizeMenu 同一真实路径）；已可见不发命令；disabled=`shell.viewerMode || (showOnSelection && toolbarVisible)`；无新命令/IPC/storage/文档状态；三页/checkbox/原页/键盘/aria/focus/Escape/backdrop 保持；CSS 机械域作用域 |
| 本轮验证 | 本文件与 `docs/evidence/mechanical-ui-r55-2026-12-25/` |

## 2. 本轮界面与行为变化

- Toolbars 页初始（context toolbar=true、QAT=true）Reset 按钮 disabled=true；取消
  “在选择时显示上下文工具栏”后 Reset 变为 enabled；点击后 context toolbar checkbox
  恢复 true、QAT checkbox 仍 true。
- 仅隐藏 QAT 时 Reset 会通过真实 `TOOLBAR` 显示；不调用 `-TOOLBAR HIDE`；不新增存储/命令。
- CommandManager/Commands/Toolbars 三页、Commands 搜索/Run 与既有自定义行为未变。

## 3. 主控验证

```text
(cd apps/desktop-ui && npm test)
  PASS: 6037 passed / 0 failed（含 tsc 多 tsconfig；第 54 轮 6036，本轮 +1）
(cd apps/desktop-ui && npm run build)
  PASS: EXIT 0
  dist/assets/index-Dczh4wHn.css 792.11 kB
  dist/assets/index-KdznPQIQ.js 4,566.33 kB
python3 scripts/check-i18n.py       PASS: 10639 keys，2 catalogs
python3 scripts/check-file-size.py  PASS: 6957 code files，limit 1000
python3 scripts/check-file-naming.py PASS
cargo build -p app-linux --bin yacr --features tauri/custom-protocol --locked
  PASS: EXIT 0（Finished dev profile，11.75s）
```

## 4. 项目自带截图基础设施 + 真实宿主探针

采集：Weston headless 1600×1000 + lavapipe，`scripts/capture-full.sh --no-build --dwg
<fixture> --out <png> --at 16 --timeout 75`；交互 run 附加 `YACR_PROBE_CAD_SCRIPT_FILE`。
日志/脚本在 `docs/evidence/mechanical-ui-r55-2026-12-25/`。

- 初始 Reset found、disabled=true，checks 均 true；点击 context checkbox 取消后
  resetAfterUncheck=false；点击 Reset 后 checks 均为 true。
- 截图 `toolbars-reset-defaults-full.png`、日志 `capture-*`、探针 `probe-*`。

未能验证：真实 GPU/物理显示器、真实 OS 鼠标/键盘/焦点/IME、DPI/缩放、像素 diff、
Windows/macOS/Android/Web 运行时；真实 QAT 隐藏状态点击 Reset 的 TOOLBAR 显示路径/已可见
不重复发命令未在宿主点验（初始 QAT 可见；隐藏后的路径仅测试/契约）；Reset 是部分 Toolbars
选项（Context Toolbar + QAT），不是官方全部 Reset groups；Lock/Quick Access 位置未实现。

## 5. 与参考的剩余差距（下一轮候选）

1. Toolbars Reset 仅两项真实设置；官方 Reset groups、Lock CommandManager and toolbars、
   Quick Access Tools Show in Menu Bar/CommandManager 仍未实现。
2. Simplified Interface 真实 3DEXPERIENCE/Design Library 内容、Basic Assembly/Drawing Tools
   仍缺；View > Workspace 子菜单已实现。
3. CommandManager 浮动/停靠/Toolbars 拖放/Context toolbar Quick Mates 与 Show in shortcut
   menu 未实现。
4. 仍无真实 GPU、真实 OS 输入、像素 diff 或其它平台运行时验收。
