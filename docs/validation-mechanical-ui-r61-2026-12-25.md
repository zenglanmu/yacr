# 机械设计域 UI 复刻第 61 轮验收（2026-12-25）

本轮落地：修复浮动 CommandManager 从持久化恢复离屏位置时不自动夹取：首次浮出/挂载时
仅在 floating && documentOpen 下，按真实 root/视口尺寸把位置夹入视口；锁定也夹位置但
不改 floating/locked 状态；无新命令/IPC/i18n/storage/window 监听。

**截图基础设施**：只用项目自带 `scripts/capture-full.sh`（`cad_capture_full`：CAD readback +
WebKitGTK snapshot），**没有使用系统截图工具**。运行在 headless Weston 1600×1000 +
lavapipe（软件 Vulkan）下，内容区 1600×931；交互由真实宿主页面内合成 DOM 事件/
`YACR_PROBE_CAD_SCRIPT_FILE` 驱动，不是 OS 键鼠。截图为软件渲染证据，不是真实 GPU/
物理显示器验收；其它平台运行时 **NOT VERIFIED**。

## 1. 合入提交

| 提交 | 内容 |
|---|---|
| `c5a7234fe` | 初始/浮出 clamp effect：`DomainRibbonBand` 在 `floating && shell.documentOpen` 且 root/视口 >0 时用真实 root 尺寸 + `resizeRibbonFloatPosition`，仅在 helper 返回非 null 时写位置；依赖 `[floating, shell.documentOpen, position.x, position.y]`（不含 locked）；`ribbon-float-store` 新增 `setRibbonFloatClampedPosition(x,y)`，只接受 floating、只改 position、保留 floating/locked、重复/非有限 no-op，仍用单一 key；原 `setRibbonFloatPosition` 锁定时 no-op 保持；无新 window 监听/轮询/IPC/命令/i18n/CSS（window add/remove 仍各 2：chord + resize） |
| 本轮验证 | 本文件与 `docs/evidence/mechanical-ui-r61-2026-12-25/` |

## 2. 本轮界面与行为变化

- 在 1600×931 视口中把持久化位置设为离屏 `{x:3000,y:3000}`（floating=true,locked=false），
  重启后 store/内联位置被夹到 `{x:0,y:789}`，仍 floating；不会以离屏坐标渲染。
- 停靠/无文档不写位置；锁定时仅夹位置，不改 locked/floating；原 drag/键盘/resize/persist
  行为保持；初始 clamp 只针对浮出/挂载，不新增监听。

## 3. 主控验证

```text
(cd apps/desktop-ui && npm test)
  PASS: 6078 passed / 0 failed（含 tsc 多 tsconfig；第 60 轮 6071，本轮 +7）
(cd apps/desktop-ui && npm run build)
  PASS: EXIT 0
  dist/assets/index-D34kqLmF.css 793.27 kB
  dist/assets/index-CsU_pMRh.js 4,572.71 kB
python3 scripts/check-i18n.py       PASS: 10643 keys，2 catalogs
python3 scripts/check-file-size.py  PASS: 6971 code files，limit 1000
python3 scripts/check-file-naming.py PASS
cargo build -p app-linux --bin yacr --features tauri/custom-protocol --locked
  PASS: EXIT 0（Finished dev profile，10.98s）
```

## 4. 项目自带截图基础设施 + 真实宿主探针

采集：Weston headless 1600×1000 + lavapipe，`scripts/capture-full.sh --no-build --dwg
<fixture> --out <png> --at 16 --timeout 75`；同一 profile 两次启动；交互 run 附加
`YACR_PROBE_CAD_SCRIPT_FILE`。日志/脚本在
`docs/evidence/mechanical-ui-r61-2026-12-25/`。

- Run 1：写入 `{"version":1,"floating":true,"locked":false,"position":{"x":3000,"y":3000}}`。
- Run 2：stored 变为 `{"version":1,"floating":true,"locked":false,"position":{"x":0,"y":789}}`；
  class 含 `domain-ribbon--floating`；style left=0px/top=789px。
- 截图 `commandmanager-initial-clamp-full.png`、日志 `capture-*`、探针 `probe-*`。

未能验证：真实 GPU/物理显示器、真实 OS 输入/焦点/IME/DPI、Windows/macOS/Android/Web
运行时；真实窗口尺寸变化/文档关闭重开/多显示器/高 DPI 下的初始 clamp 时序未逐项点验；
非 window 的 band 自身尺寸变化未新增 observer；锁定状态离屏恢复仅 store/contract，
未在真实宿主构造 locked+offscreen 场景；多窗口 storage 同步仍未见处理。

## 5. 与参考的剩余差距（下一轮候选）

1. CommandManager 浮动/锁定/拖动/键盘/resize/初始 clamp/持久化已具备；无多显示器、多窗口
   storage 同步、band 尺寸变化 observer/锁定离屏真实运行验证。
2. Toolbars 页 Quick Access Tools Show in Menu Bar/CommandManager 未实现；Lock 仅
   CommandManager float/dock；Reset 只 Context Toolbar + QAT。
3. Simplified Interface 真实 3DEXPERIENCE/Design Library 内容、Basic Assembly/Drawing Tools
   仍缺；Context toolbar Quick Mates/Show in shortcut menu 未实现。
4. 仍无真实 GPU、真实 OS 输入、像素 diff 或其它平台运行时验收。
