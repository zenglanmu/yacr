# 机械设计域 UI 复刻第 88 轮验收（2026-12-25）

本轮落地：Task Pane 最近文件面板增加本地“仅固定”过滤：只过滤已有真实 recent 列表
（`entry.pinned === true`），与搜索组合；无新命令/IPC/存储/假数据。

**截图基础设施**：只用项目自带 `scripts/capture-full.sh`（`cad_capture_full`：CAD readback +
WebKitGTK snapshot），**没有使用系统截图工具**。运行在 headless Weston 1600×1000 +
lavapipe（软件 Vulkan）下，内容区 1600×931；交互由真实宿主页面内合成 DOM 事件/
`YACR_PROBE_CAD_SCRIPT_FILE` 驱动，不是 OS 键鼠。截图为软件渲染证据，不是真实 GPU/
物理显示器验收；其它平台运行时 **NOT VERIFIED**。

## 1. 合入提交

| 提交 | 内容 |
|---|---|
| `73ef8bd75` | `RecentFilesBody` 外层 local `pinnedOnly` 默认 false（跨 refresh remount 保留）；头部 refresh 后真实 button `.sw-taskpane__recent-pinned-only`，type=button、aria-pressed、title/aria 新 key `mechanical.taskpane.recent_pinned_only`（zh 仅固定/en Pinned only）、icon pin、disabled=`searchDisabled`，点击 `onPinnedOnlyChange(!pinnedOnly)`；先 `filterRecentEntries` 再按 pinned 过滤；空态顺序 loading/unsupported/failed → 无 entries `start.recent_empty` → pinnedOnly 且无 pinned 用新 key `mechanical.taskpane.recent_pinned_empty`（zh 没有固定的图纸/en No pinned drawings）→ 无匹配 `start.recent_no_match`；保留 search/clear/refresh/pin/Open/10 行/错误/disabled/跨刷新语义；CSS 机械域；新 2 key；无新命令 IPC storage |
| `f1b2c78c0` | 修正 7 个 taskpane 测试的 `mechanical.taskpane.*` 精确 key 列表，加入 2 个新 key，保持排序/行数/其它断言 |
| 本轮验证 | 本文件与 `docs/evidence/mechanical-ui-r88-2026-12-25/` |

## 2. 本轮界面与行为变化

- 最近文件加载完成后：`仅固定` 按钮 found=true、aria-pressed=false、disabled=false、
  title=仅固定；点击后 aria-pressed=true、is-active=true；无 pinned 项时显示
  `没有固定的图纸`；再点击恢复完整列表；与搜索 query 可组合；refresh 保留 pinnedOnly。
- 不修改 host 数据；无新命令/IPC/存储；search/clear/refresh/pin/Open 等保持。

## 3. 主控验证

```text
(cd apps/desktop-ui && npm test)
  PASS: 6152 passed / 0 failed（含 tsc 多 tsconfig；第 87 轮 6150，本轮 +2）
(cd apps/desktop-ui && npm run build)
  PASS: EXIT 0
  dist/assets/index-DW3pPS7R.css 797.49 kB
  dist/assets/index-7mwCdxNZ.js 4,582.27 kB
python3 scripts/check-i18n.py       PASS: 10651 keys，2 catalogs
python3 scripts/check-file-size.py  PASS: 7000 code files，limit 1000
python3 scripts/check-file-naming.py PASS
cargo build -p app-linux --bin yacr --features tauri/custom-protocol --locked
  PASS: EXIT 0（Finished dev profile，11.65s）
```

## 4. 项目自带截图基础设施 + 真实宿主探针

采集：Weston headless 1600×1000 + lavapipe，`scripts/capture-full.sh --no-build --dwg
<fixture> --out <png> --at 16 --timeout 75`；交互 run 附加 `YACR_PROBE_CAD_SCRIPT_FILE`。
日志/脚本在 `docs/evidence/mechanical-ui-r88-2026-12-25/`。

- found=true；before `{pressed:false,disabled:false,title:仅固定}`；点击后
  `{pressed:true,active:true}`；面板文本=`仅固定 没有固定的图纸`。
- 截图 `taskpane-recent-pinned-only-full.png`、日志 `capture-*`、探针 `probe-*`。

未能验证：真实 GPU/物理显示器、真实 OS 输入/焦点/IME/DPI、Windows/macOS/Android/Web
运行时；真实有 pinned 条目时列表过滤/取消恢复/与搜索组合仅单测/纯逻辑与无 pinned 宿主
状态；真实 pinBusy/loading/unsupported/failed 下按钮 disabled 未逐项点验；pinned-only
是额外本地便利功能，不是官方简化界面新增项；跨平台未验证。

## 5. 与参考的剩余差距（下一轮候选）

1. Task Pane 最近文件/搜索/清除/固定过滤/刷新为额外真实能力；官方 3DEXPERIENCE/
   Design Library 真实内容、File Explorer/Forum 等仍缺。
2. Context Toolbar Quick Mates / Show flip alignment / Lock rotation after quick mates 未实现。
3. Simplified Interface 真实 3DEXPERIENCE/Design Library 内容、Basic Assembly/Drawing Tools
   仍缺。
4. 仍无真实 GPU、真实 OS 输入、像素 diff 或其它平台运行时验收。
