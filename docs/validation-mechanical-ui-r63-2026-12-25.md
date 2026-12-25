# 机械设计域 UI 复刻第 63 轮验收（2026-12-25）

本轮落地：修复锁定浮动 CommandManager 时窗口 resize 不自动夹取的问题；自动 clamp 在
floating 且 documentOpen 时生效（无论 locked），Lock 仍阻止 float/dock 与手动拖动/键盘；
无新监听/命令/IPC/i18n/storage key。

**截图基础设施**：只用项目自带 `scripts/capture-full.sh`（`cad_capture_full`：CAD readback +
WebKitGTK snapshot），**没有使用系统截图工具**。运行在 headless Weston 1600×1000 +
lavapipe（软件 Vulkan）下，内容区 1600×931；交互由真实宿主页面内合成 DOM 事件/
`YACR_PROBE_CAD_SCRIPT_FILE` 驱动，不是 OS 键鼠。截图为软件渲染证据，不是真实 GPU/
物理显示器验收；其它平台运行时 **NOT VERIFIED**。

## 1. 合入提交

| 提交 | 内容 |
|---|---|
| `241c8ac1b` | resize effect 注册条件由 `floating && !locked` 改为 `floating && shell.documentOpen`（停靠/无文档不注册不写）；handler 仍真实 root/viewport + `resizeRibbonFloatPosition`，仅 next!==null 时用 `setRibbonFloatClampedPosition` 写（保留 floating/locked）；Lock 的 toggle/set no-op、右键 float/dock 禁用、移动手柄仅 floating&&!locked、drag/keyboard locked guard、普通 setPosition locked no-op 全部保持；window add/remove 仍各 3（keydown/resize/storage）；无新命令/IPC/storage key/i18n/CSS |
| 本轮验证 | 本文件与 `docs/evidence/mechanical-ui-r63-2026-12-25/` |

## 2. 本轮界面与行为变化

- 浮动并锁定后，模拟视口从 1600×1000 缩到 600×500（Object.defineProperty + resize 事件）：
  inline left 144→0px，top 180 保持；floating class 保持；存储更新为
  `{floating:true,locked:true,position:{x:0,y:180}}`；locked 未被清除。
- 锁定下手动拖动/键盘仍 no-op；停靠/无文档不写；初始 clamp/storage sync/chord 行为保持；
  resize listener 仍只有 1 个，无新 window 监听。

## 3. 主控验证

```text
(cd apps/desktop-ui && npm test)
  PASS: 6092 passed / 0 failed（含 tsc 多 tsconfig；第 62 轮 6084，本轮 +8）
(cd apps/desktop-ui && npm run build)
  PASS: EXIT 0
  dist/assets/index-D34kqLmF.css 793.27 kB
  dist/assets/index-DAyNZ1Jm.js 4,572.91 kB
python3 scripts/check-i18n.py       PASS: 10643 keys，2 catalogs
python3 scripts/check-file-size.py  PASS: 6976 code files，limit 1000
python3 scripts/check-file-naming.py PASS
cargo build -p app-linux --bin yacr --features tauri/custom-protocol --locked
  PASS: EXIT 0（Finished dev profile，10.90s）
```

## 4. 项目自带截图基础设施 + 真实宿主探针

采集：Weston headless 1600×1000 + lavapipe，`scripts/capture-full.sh --no-build --dwg
<fixture> --out <png> --at 16 --timeout 75`；交互 run 附加 `YACR_PROBE_CAD_SCRIPT_FILE`。
日志/脚本在 `docs/evidence/mechanical-ui-r63-2026-12-25/`。

- before style 144/180，class floating；锁定后 define innerWidth=600/innerHeight=500 并 dispatch
  resize；after style left=0/top=180，class floating，stored `{floating:true,locked:true,
  position:{x:0,y:180}}`。
- 截图 `commandmanager-locked-resize-clamp-full.png`、日志 `capture-*`、探针 `probe-*`。

未能验证：真实 GPU/物理显示器、真实 OS 输入/焦点/IME/DPI、Windows/macOS/Android/Web
运行时；真实 OS 窗口 resize/多显示器/高 DPI 的 clamp 时序未逐项点验；本轮用
Object.defineProperty 模拟视口尺寸，不能等同真实窗口 resize；锁定下手动 drag/keyboard
selftest 仅纯 helper/源码契约；跨平台 localStorage/事件行为未验证。

## 5. 与参考的剩余差距（下一轮候选）

1. 浮动的锁定/resize clamp/初始 clamp/storage 同步已修复；无多显示器、真实 OS resize 时序、
   band 自身尺寸 observer 未实现。
2. Toolbars 页 Quick Access Tools Show in Menu Bar/CommandManager 未实现；Lock 仅
   CommandManager float/dock；Reset 只 Context Toolbar + QAT。
3. Simplified Interface 真实 3DEXPERIENCE/Design Library 内容、Basic Assembly/Drawing Tools
   仍缺；Context toolbar Quick Mates/Show in shortcut menu 未实现。
4. 仍无真实 GPU、真实 OS 输入、像素 diff 或其它平台运行时验收。
