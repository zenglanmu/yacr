# 机械设计域 UI 复刻第 60 轮验收（2026-12-25）

本轮落地：浮动 CommandManager 支持真实键盘移动（Arrow 16px、Shift+Arrow 64px、Home 默认
位置）和窗口 resize 时视口夹取；仅 floating 且未锁定时生效；无新命令/IPC/storage/i18n。

**截图基础设施**：只用项目自带 `scripts/capture-full.sh`（`cad_capture_full`：CAD readback +
WebKitGTK snapshot），**没有使用系统截图工具**。运行在 headless Weston 1600×1000 +
lavapipe（软件 Vulkan）下，内容区 1600×931；交互由真实宿主页面内合成 DOM 事件/
`YACR_PROBE_CAD_SCRIPT_FILE` 驱动，不是 OS 键鼠。截图为软件渲染证据，不是真实 GPU/
物理显示器验收；其它平台运行时 **NOT VERIFIED**。

## 1. 合入提交

| 提交 | 内容 |
|---|---|
| `1c7fdd123` | `ribbon-float-drag` 新增纯 helper：`RIBBON_FLOAT_KEY_STEP=16`、`RIBBON_FLOAT_KEY_FAST_STEP=64`、`RIBBON_FLOAT_HOME_POSITION={24,120}`、`keyboardRibbonFloatPosition`（Arrow/Shift×4/Home；先 clamp 起点再步进/夹取；未知键 null）、`resizeRibbonFloatPosition`（仅不 fit 时返回新 point/null）；`DomainRibbonBand` handle 增加 onKeyDown/aria-keyshortcuts（floating && !locked；preventDefault/stopPropagation；setRibbonFloatPosition；不切 tab）；仅在 floating&&!locked 时注册 window resize listener（清理；root 测量+resize helper；仅在变化时写 store；无轮询/无新 pointer 监听）；原 drag/lock/chord/menu/ARIA 保持；无新命令/IPC/storage/i18n |
| `9ed01f8ba` | 修正 ribbon keys preventDefault 精确约束：chord=1、tab menu=1、drag=2、float handle keyboard=1；保留其它顺序断言 |
| 本轮验证 | 本文件与 `docs/evidence/mechanical-ui-r60-2026-12-25/` |

## 2. 本轮界面与行为变化

- 浮动 handle 获得焦点后：ArrowRight 将 left 24→40px；Shift+ArrowDown 将 top 120→184px；
  Home 回到 24/120；不切换 tab、不触发按钮；锁定/停靠时不响应。
- 窗口 resize 仅在 floating && unlocked 时注册 listener，将位置 clamp 到视口；无变化不写
  store；停靠/锁定/卸载时移除监听。位置继续走既有持久化 store。
- 停靠/浮动/锁定/拖动/菜单/持久化行为保持；无新 i18n/CSS 命令 IPC 存储。

## 3. 主控验证

```text
(cd apps/desktop-ui && npm test)
  PASS: 6071 passed / 0 failed（含 tsc 多 tsconfig；第 59 轮 6062，本轮 +9）
(cd apps/desktop-ui && npm run build)
  PASS: EXIT 0
  dist/assets/index-D34kqLmF.css 793.27 kB
  dist/assets/index-DfrTqVYI.js 4,572.18 kB
python3 scripts/check-i18n.py       PASS: 10643 keys，2 catalogs
python3 scripts/check-file-size.py  PASS: 6969 code files，limit 1000
python3 scripts/check-file-naming.py PASS
cargo build -p app-linux --bin yacr --features tauri/custom-protocol --locked
  PASS: EXIT 0（Finished dev profile，11.04s）
```

## 4. 项目自带截图基础设施 + 真实宿主探针

采集：Weston headless 1600×1000 + lavapipe，`scripts/capture-full.sh --no-build --dwg
<fixture> --out <png> --at 16 --timeout 75`；交互 run 附加 `YACR_PROBE_CAD_SCRIPT_FILE`。
日志/脚本在 `docs/evidence/mechanical-ui-r60-2026-12-25/`。

- floating handle 存在；initial={24,120}；ArrowRight 后 {40,120}；Shift+ArrowDown 后
  {40,184}；Home 后 {24,120}。
- 截图 `commandmanager-float-keyboard-full.png`、日志 `capture-*`、探针 `probe-*`。

未能验证：真实 GPU/物理显示器、真实 OS 键盘/焦点/IME/DPI/触摸、像素 diff、
Windows/macOS/Android/Web 运行时；真实窗口 resize 后位置夹取未在宿主点验（仅纯 helper/
源码契约 + 固定 1600×1000 运行）；真实按键重复/Shift 保持/失去焦点未验证；初始加载或
浮出时不会主动 clamp 离屏旧位置（仅 resize/拖动/键盘时夹取）；位置持久化多窗口同步仍未
处理。

## 5. 与参考的剩余差距（下一轮候选）

1. 浮动的键盘移动/拖动/resize clamp/持久化已具备；无多显示器、无初始离屏自动 clamp、
   无多窗口 storage 事件同步。
2. Toolbars 页 Quick Access Tools Show in Menu Bar/CommandManager 未实现；Lock 仅
   CommandManager float/dock；Reset 只 Context Toolbar + QAT。
3. Simplified Interface 真实 3DEXPERIENCE/Design Library 内容、Basic Assembly/Drawing Tools
   仍缺；Context toolbar Quick Mates/Show in shortcut menu 未实现。
4. 仍无真实 GPU、真实 OS 输入、像素 diff 或其它平台运行时验收。
