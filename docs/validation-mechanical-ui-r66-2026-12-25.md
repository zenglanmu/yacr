# 机械设计域 UI 复刻第 66 轮验收（2026-12-25）

本轮落地：Context Toolbar 两个偏好（showOnSelection、showQuickConfigurations）跨重启
持久化（单一 versioned key `yacr.mechanical.contextToolbar` v1）；无新命令/IPC/i18n。

**截图基础设施**：只用项目自带 `scripts/capture-full.sh`（`cad_capture_full`：CAD readback +
WebKitGTK snapshot），**没有使用系统截图工具**。运行在 headless Weston 1600×1000 +
lavapipe（软件 Vulkan）下，内容区 1600×931；交互由真实宿主页面内合成 DOM 事件/
`YACR_PROBE_CAD_SCRIPT_FILE` 驱动，不是 OS 键鼠。截图为软件渲染证据，不是真实 GPU/
物理显示器验收；其它平台运行时 **NOT VERIFIED**。

## 1. 合入提交

| 提交 | 内容 |
|---|---|
| `4028b2bf7` | `context-toolbar-store` 持久化：`yacr.mechanical.contextToolbar` v1 `{version:1,showOnSelection,showQuickConfigurations}`，默认 true/true；模块 hydrate 严格解析（无/空/坏 JSON/错 version/非对象/超长 >4096/缺字段/字段非 boolean → 全回默认；未知字段忽略；hydrate 只读不写不删，仅真实变化通知）；两个 setter 真实变化才写完整 v1（保留另一字段）；重复/非 boolean no-op；reset removeItem 清 key（即使默认也清陈旧，保留无关 key）；getter/getItem/setItem/removeItem try/catch；storage 注入/重载 hook；仅此 key；无 IPC/命令/React/DOM/window；保留 API/不可变/订阅 |
| 本轮验证 | 本文件与 `docs/evidence/mechanical-ui-r66-2026-12-25/` |

## 2. 本轮界面与行为变化

- 第一次运行：Toolbars 页取消 `显示快速配置`；存储变为
  `{"version":1,"showOnSelection":true,"showQuickConfigurations":false}`；选中 body 后
  Quick Configurations 控件不渲染（quickRoot=false）。
- 同一 profile 重启：存储保持；选中 body 后 quickRoot=false；Toolbars 页
  `显示快速配置` checked=false、`在选择时显示上下文工具栏` checked=true；偏好跨进程保留。
- 其它 Context Toolbar 行为/QAT/Reset/Commands/DisplayManager/TaskPane 不受影响；无新
  命令/IPC/i18n/CSS。

## 3. 主控验证

```text
(cd apps/desktop-ui && npm test)
  PASS: 6102 passed / 0 failed（含 tsc 多 tsconfig；第 65 轮未新增，第 64 轮 6094，本轮 +8）
(cd apps/desktop-ui && npm run build)
  PASS: EXIT 0
  dist/assets/index-D34kqLmF.css 793.27 kB
  dist/assets/index-BxB-MetJ.js 4,574.74 kB
python3 scripts/check-i18n.py       PASS: 10644 keys，2 catalogs
python3 scripts/check-file-size.py  PASS: 6979 code files，limit 1000
python3 scripts/check-file-naming.py PASS
cargo build -p app-linux --bin yacr --features tauri/custom-protocol --locked
  PASS: EXIT 0（Finished dev profile，10.91s）
```

## 4. 项目自带截图基础设施 + 真实宿主探针

采集：Weston headless 1600×1000 + lavapipe，`scripts/capture-full.sh --no-build --dwg
<fixture> --out <png> --at 16 --timeout 75`；同一 profile 两次启动；交互 run 附加
`YACR_PROBE_CAD_SCRIPT_FILE`。日志/脚本在
`docs/evidence/mechanical-ui-r66-2026-12-25/`。

- Run 1：stored 如上；body 选中 quickRoot=false。
- Run 2（重启只读）：stored 保持；quickRoot=false；quickChecked=false；
  selectionChecked=true。
- 截图 `context-toolbar-prefs-restored-full.png`、日志 `capture-*`、探针 `probe-*`。

未能验证：真实 GPU/物理显示器、真实 OS 输入/焦点/IME/DPI、Windows/macOS/Android/Web
运行时；真实 WebView localStorage 配额满/禁用/跨进程并发单纯测；hydrate 解析策略为全字段
严格（任一字段坏→整体回默认），逐字段回默认未采用；跨平台未验证；重启为同一有界 profile
两次进程启动；多窗口 storage 同步未新增（contextToolbar 无 storage 事件同步）。

## 5. 与参考的剩余差距（下一轮候选）

1. Context Toolbar 两个偏好已持久化；Quick Mates / Show flip alignment / Lock rotation
   after quick mates / Show in shortcut menu 未实现。
2. Toolbars 页 Quick Access Tools Show in Menu Bar/CommandManager 未实现；Lock 仅
   CommandManager float/dock；Reset 只 Context Toolbar + QAT。
3. Simplified Interface 真实 3DEXPERIENCE/Design Library 内容、Basic Assembly/Drawing Tools
   仍缺。
4. 仍无真实 GPU、真实 OS 输入、像素 diff 或其它平台运行时验收。
