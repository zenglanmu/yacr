# 机械设计域 UI 复刻第 67 轮验收（2026-12-25）

本轮落地：Context Toolbar 偏好跨窗口 storage 同步：新增始终挂载的空渲染组件
`ContextToolbarStorageSync`，监听 `yacr.mechanical.contextToolbar` 或 clear，调用既有
`hydrateContextToolbar()`；不写回/不轮询/不触发 setter/Reset；无新命令/IPC/存储。

**截图基础设施**：只用项目自带 `scripts/capture-full.sh`（`cad_capture_full`：CAD readback +
WebKitGTK snapshot），**没有使用系统截图工具**。运行在 headless Weston 1600×1000 +
lavapipe（软件 Vulkan）下，内容区 1600×931；交互由真实宿主页面内合成 DOM 事件/
`YACR_PROBE_CAD_SCRIPT_FILE` 驱动，不是 OS 键鼠。截图为软件渲染证据，不是真实 GPU/
物理显示器验收；其它平台运行时 **NOT VERIFIED**。

## 1. 合入提交

| 提交 | 内容 |
|---|---|
| `afc9baf04` | 新 `ContextToolbarStorageSync`（空渲染；mounted-only `window.addEventListener('storage', onStorage)`；仅 `CONTEXT_TOOLBAR_STORAGE_KEY` 或 `null` 时 `hydrateContextToolbar()`，不写回/不轮询/不调用 setter/Reset；清理 remove；不按 selection/简化/域/viewer 门控；无其它 window/document 监听）；`Workspace` 无条件挂载一次；store key/格式不变；选择/特征/Quick Configs/Customize 仍通过既有 store 订阅；i18n/CSS/命令/IPC/存储不变 |
| 本轮验证 | 本文件与 `docs/evidence/mechanical-ui-r67-2026-12-25/` |

## 2. 本轮界面与行为变化

- 默认选中 body：Selection Context Toolbar 存在、Quick Configurations 存在（初始 true/true）。
- storage 事件设 `showOnSelection:false, showQuickConfigurations:true`：toolbar=false、quick=false；
  再设 `showOnSelection:true, showQuickConfigurations:false`：toolbar=true、quick=false；
  证明两条偏好由 storage 事件真实同步且分别生效。
- 不写回、不重复 remove/命令；其他窗口的 key 不匹配忽略；clear 回默认。
- 既有 Context Toolbar/Quick Configs/Customize/QAT 行为保持。

## 3. 主控验证

```text
(cd apps/desktop-ui && npm test)
  PASS: 6111 passed / 0 failed（含 tsc 多 tsconfig；第 66 轮 6102，本轮 +9）
(cd apps/desktop-ui && npm run build)
  PASS: EXIT 0
  dist/assets/index-D34kqLmF.css 793.27 kB
  dist/assets/index-DTkMZcR8.js 4,574.98 kB
python3 scripts/check-i18n.py       PASS: 10644 keys，2 catalogs
python3 scripts/check-file-size.py  PASS: 6983 code files，limit 1000
python3 scripts/check-file-naming.py PASS
cargo build -p app-linux --bin yacr --features tauri/custom-protocol --locked
  PASS: EXIT 0（Finished dev profile，10.86s）
```

## 4. 项目自带截图基础设施 + 真实宿主探针

采集：Weston headless 1600×1000 + lavapipe，`scripts/capture-full.sh --no-build --dwg
<fixture> --out <png> --at 16 --timeout 75`；交互 run 附加 `YACR_PROBE_CAD_SCRIPT_FILE`。
日志/脚本在 `docs/evidence/mechanical-ui-r67-2026-12-25/`。

- initial `{toolbar:true,quick:true}`；off `{toolbar:false,quick:false}`；
  quickOff `{toolbar:true,quick:false}`。
- 截图 `context-toolbar-storage-sync-full.png`、日志 `capture-*`、探针 `probe-*`。

未能验证：真实 GPU/物理显示器、真实 OS 输入/焦点/IME/DPI、Windows/macOS/Android/Web
运行时；真实多窗口 storage 事件/Tauri/WebView 是否共享 localStorage 并派发未验证（本轮用
合成 StorageEvent）；clear (`key=null`) 真实事件未在宿主点验；同步监听仅在 Workspace
挂载期间存在；hydration 后各组件首帧时序未点验；跨平台未验证。

## 5. 与参考的剩余差距（下一轮候选）

1. Context Toolbar 两个偏好已持久化并支持跨窗口同步；Quick Mates / Show flip alignment /
   Lock rotation after quick mates / Show in shortcut menu 未实现。
2. Toolbars 页 Quick Access Tools Show in Menu Bar/CommandManager 未实现；Lock 仅
   CommandManager float/dock；Reset 只 Context Toolbar + QAT。
3. Simplified Interface 真实 3DEXPERIENCE/Design Library 内容、Basic Assembly/Drawing Tools
   仍缺。
4. 仍无真实 GPU、真实 OS 输入、像素 diff 或其它平台运行时验收。
