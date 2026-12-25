# 机械设计域 UI 复刻第 85 轮验收（2026-12-25）

本轮落地：Task Pane 最近文件面板增加本地搜索过滤：只对已有真实 recent 列表执行
`filterRecentEntries`（displayName/location、大小写不敏感）；刷新后保留 query；
不新命令/IPC/存储/i18n key。

**截图基础设施**：只用项目自带 `scripts/capture-full.sh`（`cad_capture_full`：CAD readback +
WebKitGTK snapshot），**没有使用系统截图工具**。运行在 headless Weston 1600×1000 +
lavapipe（软件 Vulkan）下，内容区 1600×931；交互由真实宿主页面内合成 DOM 事件/
`YACR_PROBE_CAD_SCRIPT_FILE` 驱动，不是 OS 键鼠。截图为软件渲染证据，不是真实 GPU/
物理显示器验收；其它平台运行时 **NOT VERIFIED**。

## 1. 合入提交

| 提交 | 内容 |
|---|---|
| `0719dd0df` | `RecentFilesBody` 外层持有 local `query`（refresh key 重挂载后保留）；头部新增 `type=search` 输入（placeholder/aria 复用 `start.recent_search`，非 supported disabled）；对 `sortRecentEntries(...).slice(0, MAX_RECENT_ENTRIES)` 的真实 supported 列表调用既有 `filterRecentEntries(sortedEntries, query)`；过滤空用 `start.recent_no_match`，真实空列表仍 `start.recent_empty`；保留 refresh/Open/pin/10 行/loading/unsupported/failed/supported/错误/disabled；CSS 机械域 scope；无新命令 IPC storage i18n key；TaskPane 10 entries/简化/pending 不变 |
| 本轮验证 | 本文件与 `docs/evidence/mechanical-ui-r85-2026-12-25/` |

## 2. 本轮界面与行为变化

- 最近文件面板出现 `type=search` 输入，placeholder=`搜索`。
- 输入 `r85-a`：匹配真实 fixture `/tmp/sw26-r85-a.ymodel /tmp YMODEL 2026-12-25 21:18`；
  输入 `no-such-file-zzz`：显示真实空结果文案 `没有匹配的图纸`；清除后恢复列表；刷新按钮/
  重挂载保留 query；不修改 host 数据、不新增 IPC/命令/存储。
- 既有 refresh/Open/pin/10 行/错误/不支持状态与 TaskPane 10 项/简化/pending 保持。

## 3. 主控验证

```text
(cd apps/desktop-ui && npm test)
  PASS: 6149 passed / 0 failed（含 tsc 多 tsconfig；第 83 轮 6147，本轮 +2）
(cd apps/desktop-ui && npm run build)
  PASS: EXIT 0
  dist/assets/index-BG4E0_k1.css 795.89 kB
  dist/assets/index-0cJFjHP8.js 4,580.92 kB
python3 scripts/check-i18n.py       PASS: 10648 keys，2 catalogs
python3 scripts/check-file-size.py  PASS: 6998 code files，limit 1000
python3 scripts/check-file-naming.py PASS
cargo build -p app-linux --bin yacr --features tauri/custom-protocol --locked
  PASS: EXIT 0（Finished dev profile，10.17s）
```

## 4. 项目自带截图基础设施 + 真实宿主探针

采集：Weston headless 1600×1000 + lavapipe，`scripts/capture-full.sh --no-build --dwg
<fixture> --out <png> --at 16 --timeout 75`；交互 run 附加 `YACR_PROBE_CAD_SCRIPT_FILE`。
日志/脚本在 `docs/evidence/mechanical-ui-r85-2026-12-25/`。

- search found=true、placeholder=搜索；`r85-a` 匹配真实 fixture；`no-such-file-zzz` 显示
  `没有匹配的图纸`。
- 截图 `taskpane-recent-search-full.png`、日志 `capture-*`、探针 `probe-*`。

未能验证：真实 GPU/物理显示器、真实 OS 输入/焦点/IME/DPI、Windows/macOS/Android/Web
运行时；真实 pinBusy/loading/unsupported/failed 下 search disabled/过滤未逐项点验；
query 在真实刷新期间竞态/空结果视觉/长列表滚动未验证；搜索为额外本地便利功能，不是官方
简化界面新增项；跨平台未验证。

## 5. 与参考的剩余差距（下一轮候选）

1. Task Pane 最近文件/搜索/刷新为额外真实能力；官方 3DEXPERIENCE/Design Library 真实内容、
   File Explorer/Forum 等仍缺。
2. Context Toolbar Quick Mates / Show flip alignment / Lock rotation after quick mates 未实现。
3. Simplified Interface 真实 3DEXPERIENCE/Design Library 内容、Basic Assembly/Drawing Tools
   仍缺。
4. 仍无真实 GPU、真实 OS 输入、像素 diff 或其它平台运行时验收。
