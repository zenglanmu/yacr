# 机械设计域 UI 复刻第 59 轮验收（2026-12-25）

本轮落地：CommandManager 浮动/锁定/位置跨重启持久化（单一 versioned key
`yacr.mechanical.ribbonFloat` v1），与 TaskPane/DisplayManager 偏好一致；无新命令/IPC。

**截图基础设施**：只用项目自带 `scripts/capture-full.sh`（`cad_capture_full`：CAD readback +
WebKitGTK snapshot），**没有使用系统截图工具**。运行在 headless Weston 1600×1000 +
lavapipe（软件 Vulkan）下，内容区 1600×931；交互由真实宿主页面内合成 DOM 事件/
`YACR_PROBE_CAD_SCRIPT_FILE` 驱动，不是 OS 键鼠。截图为软件渲染证据，不是真实 GPU/
物理显示器验收；其它平台运行时 **NOT VERIFIED**。

## 1. 合入提交

| 提交 | 内容 |
|---|---|
| `218ea25f3` | `ribbon-float-store` 持久化：`yacr.mechanical.ribbonFloat` v1 `{version:1,floating,locked,position{x,y}}`，默认 `{floating:false,locked:false,position:{x:24,y:120}}`；safe hydrate（无/坏 JSON/错 version/非对象/字段类型/非有限/缺字段回默认；未知字段忽略；不 clamp/不写/不删，仅状态变化时通知）；toggle/set/lock/position 变化时写、重复/锁定 no-op 不写；reset removeItem 清 key 回默认（即使已是默认也清理陈旧 key，仅状态变化通知）；try/catch storage getter/getItem/setItem/removeItem；仅此 key；无 IPC/命令/React/DOM/window；保留 API/不可变 |
| `fe2220f91` | 修正持久化测试：锁定状态下 setPosition 为真实 no-op，保持默认；先解锁再断言写入成功 |
| 本轮验证 | 本文件与 `docs/evidence/mechanical-ui-r59-2026-12-25/` |

## 2. 本轮界面与行为变化

- 第一次运行：浮动 CommandManager、拖动到 144/180、Toolbars 页锁定；存储变为
  `{"version":1,"floating":true,"locked":true,"position":{"x":144,"y":180}}`；
  锁定后把手隐藏（handle=false）。
- 同一 profile 重启：恢复 floating class、style left=144px/top=180px、handle=false、
  lock checkbox checked=true、右键“停靠 CommandManager” disabled=true；停靠/锁定/位置
  均跨进程保留。拖停靠仍保留位置（store 行为）。
- 其它 store（TaskPane/DisplayManager/Manager）互不覆盖；无新命令/IPC/i18n。

## 3. 主控验证

```text
(cd apps/desktop-ui && npm test)
  PASS: 6062 passed / 0 failed（含 tsc 多 tsconfig；第 58 轮 6052，本轮 +10）
(cd apps/desktop-ui && npm run build)
  PASS: EXIT 0
  dist/assets/index-D34kqLmF.css 793.27 kB
  dist/assets/index-CxOAiiE5.js 4,571.15 kB
python3 scripts/check-i18n.py       PASS: 10643 keys，2 catalogs
python3 scripts/check-file-size.py  PASS: 6966 code files，limit 1000
python3 scripts/check-file-naming.py PASS
cargo build -p app-linux --bin yacr --features tauri/custom-protocol --locked
  PASS: EXIT 0（Finished dev profile，10.90s）
```

## 4. 项目自带截图基础设施 + 真实宿主探针

采集：Weston headless 1600×1000 + lavapipe，`scripts/capture-full.sh --no-build --dwg
<fixture> --out <png> --at 16 --timeout 75`；同一 profile 连续两次启动；交互 run 附加
`YACR_PROBE_CAD_SCRIPT_FILE`。日志/脚本在
`docs/evidence/mechanical-ui-r59-2026-12-25/`。

- Run 1：stored 如上；class 含 floating；style `144px/180px`；handle=false；截图/日志成功。
- Run 2（重启只读）：stored 保持；floating class；style 144/180；handle=false；
  dockItemEnabled=false；lockChecked=true。
- 截图 `commandmanager-float-restored-full.png`、日志 `capture-*`、探针 `probe-*`。

未能验证：真实 GPU/物理显示器、真实 OS 鼠标/键盘/焦点/IME/DPI/触摸、像素 diff、
Windows/macOS/Android/Web 运行时；真实 WebView localStorage 配额满/禁用/跨进程并发写
（仅单窗口最后写入胜出，无 storage 事件同步）；窗口 resize 后位置不自动重新夹取；
多窗口同步未处理；重启为同一有界 profile 的两次进程启动。

## 5. 与参考的剩余差距（下一轮候选）

1. CommandManager 浮动持久化/拖动已实现；无多显示器、resize 自动 clamp、多窗口 storage
   事件同步；把手键盘移动未实现（仅可聚焦/aria）。
2. Toolbars 页 Quick Access Tools Show in Menu Bar/CommandManager 未实现；Lock 仍只
   CommandManager float/dock；Reset 只 Context Toolbar + QAT。
3. Simplified Interface 真实 3DEXPERIENCE/Design Library 内容、Basic Assembly/Drawing Tools
   仍缺；Context toolbar Quick Mates/Show in shortcut menu 未实现。
4. 仍无真实 GPU、真实 OS 输入、像素 diff 或其它平台运行时验收。
