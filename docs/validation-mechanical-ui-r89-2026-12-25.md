# 机械设计域 UI 复刻第 89 轮验收（2026-12-25）

本轮落地：Task Pane 最近文件面板增加真实“清除筛选”按钮：同时清 local query 和
pinnedOnly；仅在任一筛选激活时显示；不新 IPC/命令/存储。

**截图基础设施**：只用项目自带 `scripts/capture-full.sh`（`cad_capture_full`：CAD readback +
WebKitGTK snapshot），**没有使用系统截图工具**。运行在 headless Weston 1600×1000 +
lavapipe（软件 Vulkan）下，内容区 1600×931；交互由真实宿主页面内合成 DOM 事件/
`YACR_PROBE_CAD_SCRIPT_FILE` 驱动，不是 OS 键鼠。截图为软件渲染证据，不是真实 GPU/
物理显示器验收；其它平台运行时 **NOT VERIFIED**。

## 1. 合入提交

| 提交 | 内容 |
|---|---|
| `1a50039cb` | `RecentFilesBody` 头部 pinned-only 后新增真实 `type=button` 清除筛选按钮；仅 `query !== '' || pinnedOnly` 时渲染；title/aria 新 key `mechanical.taskpane.recent_clear_filters`（zh 清除筛选/en Clear filters）；icon close；disabled=`searchDisabled`；onClick 仅 `setQuery('')` + `setPinnedOnly(false)`；保留 clear-search/pinned/refresh/search/pin/Open/loading/unsupported/failed/empty/10 行/错误/跨刷新语义；CSS 机械域 scope；新 key 双目录；无新命令 IPC storage |
| `0a930e81d` | 修正 7 个 taskpane 测试的 `mechanical.taskpane.*` 精确 key 列表，加入 `recent_clear_filters`，保持排序/行数/其它断言 |
| 本轮验证 | 本文件与 `docs/evidence/mechanical-ui-r89-2026-12-25/` |

## 2. 本轮界面与行为变化

- 初始无筛选：清除筛选按钮不渲染（initialClear=false）。
- 输入 `r89` 并点击“仅固定”：清除筛选按钮出现（title=`清除筛选`，disabled=false，
  icon=true）；点击后 query=`""`、pinned-only aria-pressed=false、按钮消失
  （afterClear=false）、列表恢复真实 fixture `/tmp/sw26-r89-a.ymodel /tmp YMODEL
  2026-12-25 21:48`。
- 不修改 host 数据；无新命令/IPC/存储；既有 search/clear/pinned/refresh/pin/Open 状态保持。

## 3. 主控验证

```text
(cd apps/desktop-ui && npm test)
  PASS: 6154 passed / 0 failed（含 tsc 多 tsconfig；第 88 轮 6152，本轮 +2）
(cd apps/desktop-ui && npm run build)
  PASS: EXIT 0
  dist/assets/index-DNfnKFNY.css 798.21 kB
  dist/assets/index-CGQcbs7P.js 4,582.68 kB
python3 scripts/check-i18n.py       PASS: 10652 keys，2 catalogs
python3 scripts/check-file-size.py  PASS: 7001 code files，limit 1000
python3 scripts/check-file-naming.py PASS
cargo build -p app-linux --bin yacr --features tauri/custom-protocol --locked
  PASS: EXIT 0（Finished dev profile，11.62s）
```

## 4. 项目自带截图基础设施 + 真实宿主探针

采集：Weston headless 1600×1000 + lavapipe，`scripts/capture-full.sh --no-build --dwg
<fixture> --out <png> --at 16 --timeout 75`；交互 run 附加 `YACR_PROBE_CAD_SCRIPT_FILE`。
日志/脚本在 `docs/evidence/mechanical-ui-r89-2026-12-25/`。

- initialClear=false；query+pinned 后 clear `{title:清除筛选,disabled:false,icon:true}`；
  点击后 query 空、pressed=false、afterClear=false、列表恢复真实 fixture。
- 截图 `taskpane-recent-clear-filters-full.png`、日志 `capture-*`、探针 `probe-*`。

未能验证：真实 GPU/物理显示器、真实 OS 输入/焦点/IME/DPI、Windows/macOS/Android/Web
运行时；真实 pinBusy/loading/unsupported/failed 下 clear disabled 未逐项点验；键盘/读屏/
touch 清除未验证；清除筛选为额外本地便利功能，不是官方简化界面新增项；跨平台未验证。

## 5. 与参考的剩余差距（下一轮候选）

1. Task Pane 最近文件/搜索/清除/固定过滤/清除筛选/刷新为额外真实能力；官方
   3DEXPERIENCE/Design Library 真实内容、File Explorer/Forum 等仍缺。
2. Context Toolbar Quick Mates / Show flip alignment / Lock rotation after quick mates 未实现。
3. Simplified Interface 真实 3DEXPERIENCE/Design Library 内容、Basic Assembly/Drawing Tools
   仍缺。
4. 仍无真实 GPU、真实 OS 输入、像素 diff 或其它平台运行时验收。
