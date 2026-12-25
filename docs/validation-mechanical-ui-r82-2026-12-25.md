# 机械设计域 UI 复刻第 82 轮验收（2026-12-25）

本轮落地：Task Pane 最近文件面板增加真实“刷新最近文件”按钮：通过本地 nonce 重挂载
既有 `useRecentFiles()`，重新走既有 `cad_recent_files` 读取；不新增命令/IPC/存储/假数据。

**截图基础设施**：只用项目自带 `scripts/capture-full.sh`（`cad_capture_full`：CAD readback +
WebKitGTK snapshot），**没有使用系统截图工具**。运行在 headless Weston 1600×1000 +
lavapipe（软件 Vulkan）下，内容区 1600×931；交互由真实宿主页面内合成 DOM 事件/
`YACR_PROBE_CAD_SCRIPT_FILE` 驱动，不是 OS 键鼠。截图为软件渲染证据，不是真实 GPU/
物理显示器验收；其它平台运行时 **NOT VERIFIED**。

## 1. 合入提交

| 提交 | 内容 |
|---|---|
| `6b6f966d8` | `RecentFilesBody` 外层持有 local `refreshNonce`，内层 `RecentFilesContent` 以 `key={refreshNonce}` 重挂载并持有 `useRecentFiles()`；`onRefresh` 仅 `setRefreshNonce(v=>v+1)`；面板顶部真实 button `.sw-taskpane__recent-refresh`，icon refresh，新 key `mechanical.taskpane.recent_refresh`（zh 刷新最近文件/en Refresh recent files）；disabled=`loading || pinBusy`；保留 loading/unsupported/failed/empty/supported/Open/pin/10 行/错误文案；CSS 机械域 scope；无新命令 IPC storage；TaskPane 10 entries/简化/pending 不变 |
| `3e2be5f5a` | 主控全量测试报错后派发修正：`mechanical.taskpane.*` 精确 key 列表加入 `mechanical.taskpane.recent_refresh`（多个 taskpane 测试同步），保留排序/其它断言 |
| 本轮验证 | 本文件与 `docs/evidence/mechanical-ui-r82-2026-12-25/` |

## 2. 本轮界面与行为变化

- Task Pane → 最近文件：面板顶部出现真实“刷新最近文件”按钮（title=`刷新最近文件`，
  icon=true，disabled=false）；点击后重新挂载 inner 并读取 host，列表仍显示真实
  `/tmp/sw26-r82-a.ymodel /tmp YMODEL 2026-12-25 20:51`。
- 刷新不新 IPC/命令/存储；加载中/pinBusy 时按钮 disabled；其余 loading/空/错误/不支持/
  Open/pin 状态保持；Task Pane 入口/简化/其它面板不变。

## 3. 主控验证

```text
(cd apps/desktop-ui && npm test)
  PASS: 6140 passed / 0 failed（含 tsc 多 tsconfig；第 81 轮未新增，第 80 轮未新增，第 70 轮 6139，本轮 +1）
(cd apps/desktop-ui && npm run build)
  PASS: EXIT 0
  dist/assets/index-ilLP474e.css 794.91 kB
  dist/assets/index-C5uGi3yf.js 4,578.57 kB
python3 scripts/check-i18n.py       PASS: 10647 keys，2 catalogs
python3 scripts/check-file-size.py  PASS: 6994 code files，limit 1000
python3 scripts/check-file-naming.py PASS
cargo build -p app-linux --bin yacr --features tauri/custom-protocol --locked
  PASS: EXIT 0（Finished dev profile，11.77s）
```

## 4. 项目自带截图基础设施 + 真实宿主探针

采集：Weston headless 1600×1000 + lavapipe，`scripts/capture-full.sh --no-build --dwg
<fixture> --out <png> --at 16 --timeout 75`；交互 run 附加 `YACR_PROBE_CAD_SCRIPT_FILE`。
日志/脚本在 `docs/evidence/mechanical-ui-r82-2026-12-25/`。

- recent entry=true；refresh `{title:刷新最近文件,disabled:false,icon:true}`；点击后
  面板文本仍为真实 fixture 文件 `/tmp/sw26-r82-a.ymodel /tmp YMODEL 2026-12-25 20:51`。
- 截图 `taskpane-recent-refresh-full.png`、日志 `capture-*`、探针 `probe-*`。

未能验证：真实 GPU/物理显示器、真实 OS 输入/焦点/IME/DPI、Windows/macOS/Android/Web
运行时；真实刷新时 host 列表变化/loading 期间 disabled/pinBusy 竞争/失败错误态未逐项点验
（仅源码/契约与正常刷新宿主）；刷新为额外便利按钮，不是官方简化界面新增项；
10 项 TaskPane/简化仍保持；跨平台未验证。

## 5. 与参考的剩余差距（下一轮候选）

1. Task Pane 最近文件刷新为额外真实能力；官方 3DEXPERIENCE/Design Library 真实内容、
   File Explorer/Forum 等仍缺。
2. Context Toolbar Quick Mates / Show flip alignment / Lock rotation after quick mates /
   Show in shortcut menu 未实现。
3. Simplified Interface 真实 3DEXPERIENCE/Design Library 内容、Basic Assembly/Drawing Tools
   仍缺。
4. 仍无真实 GPU、真实 OS 输入、像素 diff 或其它平台运行时验收。
