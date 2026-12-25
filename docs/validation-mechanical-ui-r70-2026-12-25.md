# 机械设计域 UI 复刻第 70 轮验收（2026-12-25）

本轮落地：QAT 位置偏好跨窗口 storage 同步：新增 `QatLocationStorageSync` 空渲染组件，
Workspace 无条件挂载；仅匹配 `yacr.mechanical.qatLocation` 或 clear 时调用既有
`hydrateQatLocation()`；不写回/不轮询/不调 setter/Reset；无新命令/IPC/i18n/CSS。

**截图基础设施**：只用项目自带 `scripts/capture-full.sh`（`cad_capture_full`：CAD readback +
WebKitGTK snapshot），**没有使用系统截图工具**。运行在 headless Weston 1600×1000 +
lavapipe（软件 Vulkan）下，内容区 1600×931；交互由真实宿主页面内合成 DOM 事件/
`YACR_PROBE_CAD_SCRIPT_FILE` 驱动，不是 OS 键鼠。截图为软件渲染证据，不是真实 GPU/
物理显示器验收；其它平台运行时 **NOT VERIFIED**。

## 1. 合入提交

| 提交 | 内容 |
|---|---|
| `c60a270c5` | 新 `QatLocationStorageSync`：mounted-only `window.addEventListener('storage', onStorage)`，仅 `event.key === QAT_LOCATION_STORAGE_KEY || event.key === null` 时 `hydrateQatLocation()`（不写回/不轮询/不调用 setter/Reset；未匹配 key 忽略）；清理 remove；无 keydown/pointer/resize/document 监听；Workspace 在 `ContextToolbarStorageSync` 旁无条件挂载一次；TitleBar/DomainRibbonBand 继续通过既有 subscribe 订阅重新渲染，位置/回退规则保持；store 仍唯一 key 所有者、无监听；无新命令 IPC storage i18n CSS |
| `本轮验证` | 本文件与 `docs/evidence/mechanical-ui-r70-2026-12-25/` |

## 2. 本轮界面与行为变化

- 初始 titleQat=1、bandQat=0；合成 storage event 写
  `{"version":1,"location":"commandManager"}` 后 title 0、band 1；再写 menuBar 后
  title 1、band 0；位置切换与回退由既有 store 订阅完成。
- 不写回、不新增监听；QAT 隐藏/标题/band 任一状态下同步组件仍由 Workspace 常驻挂载；
  ContextToolbarStorageSync 保留。
- 既有 QAT 项/顺序/分组/准入/自定义菜单/Reset/位置持久化保持；无新 i18n/CSS。

## 3. 主控验证

```text
(cd apps/desktop-ui && npm test)
  PASS: 6139 passed / 0 failed（含 tsc 多 tsconfig；第 69 轮 6130，本轮 +9）
(cd apps/desktop-ui && npm run build)
  PASS: EXIT 0
  dist/assets/index-C4Wb-P1t.css 794.08 kB
  dist/assets/index-aXlOD7zx.js 4,578.00 kB
python3 scripts/check-i18n.py       PASS: 10646 keys，2 catalogs
python3 scripts/check-file-size.py  PASS: 6993 code files，limit 1000
python3 scripts/check-file-naming.py PASS
cargo build -p app-linux --bin yacr --features tauri/custom-protocol --locked
  PASS: EXIT 0（Finished dev profile，10.85s）
```

## 4. 项目自带截图基础设施 + 真实宿主探针

采集：Weston headless 1600×1000 + lavapipe，`scripts/capture-full.sh --no-build --dwg
<fixture> --out <png> --at 16 --timeout 75`；交互 run 附加 `YACR_PROBE_CAD_SCRIPT_FILE`。
日志/脚本在 `docs/evidence/mechanical-ui-r70-2026-12-25/`。

- initial `{titleQat:1,bandQat:0}`；storage event commandManager 后
  `{titleQat:0,bandQat:1}`；storage event menuBar 后 `{titleQat:1,bandQat:0}`。
- 截图 `qat-location-storage-sync-full.png`、日志 `capture-*`、探针 `probe-*`。

未能验证：真实 GPU/物理显示器、真实 OS 输入/焦点/IME/DPI、Windows/macOS/Android/Web
运行时；真实多窗口 storage 事件/Tauri/WebView 是否共享 localStorage 并派发未验证（本轮
合成 StorageEvent）；clear (`key=null`) 真实事件未点验；Workspace 卸载/重挂载时序未验证；
QAT 隐藏/两种宿主下的实际重渲染未逐项做；跨平台未验证。

## 5. 与参考的剩余差距（下一轮候选）

1. QAT 位置已持久化并跨窗口同步；真实多窗口载体/clear 未验收。
2. Context Toolbar Quick Mates / Show flip alignment / Lock rotation after quick mates /
   Show in shortcut menu 未实现。
3. Simplified Interface 真实 3DEXPERIENCE/Design Library 内容、Basic Assembly/Drawing Tools
   仍缺。
4. 仍无真实 GPU、真实 OS 输入、像素 diff 或其它平台运行时验收。
