# 机械设计域 UI 复刻第 62 轮验收（2026-12-25）

本轮落地：CommandManager 浮动偏好跨窗口同步：`DomainRibbonBand` 监听浏览器 `storage` 事件，
只匹配 `yacr.mechanical.ribbonFloat` 或 clear，调用既有 `hydrateRibbonFloat()` 重读并发布；
不写回、不轮询、不触发 toggle/lock/position 命令；无新存储/命令/IPC。

**截图基础设施**：只用项目自带 `scripts/capture-full.sh`（`cad_capture_full`：CAD readback +
WebKitGTK snapshot），**没有使用系统截图工具**。运行在 headless Weston 1600×1000 +
lavapipe（软件 Vulkan）下，内容区 1600×931；交互由真实宿主页面内合成 DOM 事件/
`YACR_PROBE_CAD_SCRIPT_FILE` 驱动，不是 OS 键鼠。截图为软件渲染证据，不是真实 GPU/
物理显示器验收；其它平台运行时 **NOT VERIFIED**。

## 1. 合入提交

| 提交 | 内容 |
|---|---|
| `9237d3e6d` | 跨窗口 storage 同步：`DomainRibbonBand` mounted-only `window.addEventListener('storage', onStorage)`，仅 `event.key === RIBBON_FLOAT_STORAGE_KEY || event.key === null` 时调用 `hydrateRibbonFloat()`（从既有 localStorage 重读/发布；不写回/不轮询/不触发 toggle/lock/position/reset）；清理 `removeEventListener`；未新增 keydown/pointer/resize 监听；既有 chord(1)/resize(1)/初始 clamp/handle 本元素 keydown 保持；window add/remove 各 3（keydown/resize/storage）；无新命令/IPC/storage；i18n 未变 |
| 本轮验证 | 本文件与 `docs/evidence/mechanical-ui-r62-2026-12-25/` |

## 2. 本轮界面与行为变化

- 浮动态收到本 key 的 storage 事件（docked 值）后：floating class 移除、inline style 清空、
  move handle 移除；收到 floating + position 100/150 后：floating class 恢复、style
  left=100px/top=150px、handle 重现；不写回、不派发额外命令。
- 无关 key 的事件被忽略；clear (`key=null`) 回默认；storage 事件后的离屏位置仍按既有
  初始/resize clamp 条件处理（未新增 storage 事件后夹取）。

## 3. 主控验证

```text
(cd apps/desktop-ui && npm test)
  PASS: 6084 passed / 0 failed（含 tsc 多 tsconfig；第 61 轮 6078，本轮 +6）
(cd apps/desktop-ui && npm run build)
  PASS: EXIT 0
  dist/assets/index-D34kqLmF.css 793.27 kB
  dist/assets/index-DuaZYLsN.js 4,572.90 kB
python3 scripts/check-i18n.py       PASS: 10643 keys，2 catalogs
python3 scripts/check-file-size.py  PASS: 6974 code files，limit 1000
python3 scripts/check-file-naming.py PASS
cargo build -p app-linux --bin yacr --features tauri/custom-protocol --locked
  PASS: EXIT 0（Finished dev profile，10.92s）
```

## 4. 项目自带截图基础设施 + 真实宿主探针

采集：Weston headless 1600×1000 + lavapipe，`scripts/capture-full.sh --no-build --dwg
<fixture> --out <png> --at 16 --timeout 75`；交互 run 附加 `YACR_PROBE_CAD_SCRIPT_FILE`。
日志/脚本在 `docs/evidence/mechanical-ui-r62-2026-12-25/`。

- before floating=true, style 24/120；storage dock 事件后 floating=false、style 空、
  handle=false；storage float 事件（position 100/150）后 floating=true、style 100/150、
  handle=true。
- 截图 `commandmanager-storage-sync-full.png`、日志 `capture-*`、探针 `probe-*`。

未能验证：真实 GPU/物理显示器、真实 OS 输入/焦点/IME/DPI、像素 diff、
Windows/macOS/Android/Web 运行时；真实多窗口 storage 事件/Tauri/WebView 多窗口是否共享
localStorage 并派发 storage 未验证（本轮用合成 StorageEvent 在单窗口触发）；clear
（key=null）真实事件未在宿主点验；storage 同步后的离屏位置未额外夹取；band 未挂载时
不注册，重新挂载靠既有 hydration/clamp。

## 5. 与参考的剩余差距（下一轮候选）

1. CommandManager 浮动/锁定/拖动/键盘/resize/初始 clamp/持久化/跨窗口同步已具备；真实
   多窗口载体与 clear 事件未验收；无多显示器。
2. Toolbars 页 Quick Access Tools Show in Menu Bar/CommandManager 未实现；Lock 仅
   CommandManager float/dock；Reset 只 Context Toolbar + QAT。
3. Simplified Interface 真实 3DEXPERIENCE/Design Library 内容、Basic Assembly/Drawing Tools
   仍缺；Context toolbar Quick Mates/Show in shortcut menu 未实现。
4. 仍无真实 GPU、真实 OS 输入、像素 diff 或其它平台运行时验收。
