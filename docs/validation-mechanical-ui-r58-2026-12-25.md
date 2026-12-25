# 机械设计域 UI 复刻第 58 轮验收（2026-12-25）

本轮落地：浮动 CommandManager 可在视口内通过真实拖动把手移动位置（session-only），
补上 float/dock 的“多位置”部分；无新命令/IPC/storage。

**截图基础设施**：只用项目自带 `scripts/capture-full.sh`（`cad_capture_full`：CAD readback +
WebKitGTK snapshot），**没有使用系统截图工具**。运行在 headless Weston 1600×1000 +
lavapipe（软件 Vulkan）下，内容区 1600×931；交互由真实宿主页面内合成 DOM 事件/
`YACR_PROBE_CAD_SCRIPT_FILE` 驱动，不是 OS 键鼠。截图为软件渲染证据，不是真实 GPU/
物理显示器验收；其它平台运行时 **NOT VERIFIED**。

## 1. 合入提交

| 提交 | 内容 |
|---|---|
| `d4f1075fe` | 浮动拖动：`ribbon-float-store` 增加冻结 `position{x:24,y:120}` 与 `setRibbonFloatPosition(x,y)`（有限数/同值/锁定 no-op）；新 `ribbon-float-drag.ts` 纯几何 `clamp/drag`；`DomainRibbonBand` floating root 内联 left/top px；仅 floating&&unlocked 渲染 `button.ribbon-float-handle`（icon move，新 key `ribbon.move_commandmanager`，pointer capture/move/up/cancel/lost；用 viewport/root 尺寸 clamp；不触发 tab 切换）；停靠/锁定无把手；新 CSS 把手/拖动样式；无新命令 IPC storage |
| `d554e6de9` | 修正旧 ribbon key 集合断言，加入 `ribbon.move_commandmanager` |
| `8d3860d48` / `36b4ec193` | 修正 float handle 源码契约 slice（含 button 起始/闭合标签），保留全部断言 |
| `57a73e7b8` | 修正 ribbon keys 的 preventDefault 精确约束：chord=1、tab menu=1、float drag=2（pointerdown/move），保留 chord 顺序断言 |
| 本轮验证 | 本文件与 `docs/evidence/mechanical-ui-r58-2026-12-25/` |

## 2. 本轮界面与行为变化

- 浮动后出现真实移动把手；指针拖动后 root 内联 left/top 从默认 `24px/120px` 变为
  `144px/180px`（合成 PointerEvent +120/+60），仍保持 floating；停靠/锁定不显示把手。
- 拖动按 delta 更新并 clamp 视口；可键盘聚焦带 aria-label；不切换 tab；无新持久化。
- Lock/右键菜单/六 section/停靠/浮动/原 tab 操作保持。

## 3. 主控验证

```text
(cd apps/desktop-ui && npm test)
  PASS: 6052 passed / 0 failed（含 tsc 多 tsconfig；第 57 轮 6048，本轮 +4）
(cd apps/desktop-ui && npm run build)
  PASS: EXIT 0
  dist/assets/index-D34kqLmF.css 793.27 kB
  dist/assets/index-CfqGsmVn.js 4,569.98 kB
python3 scripts/check-i18n.py       PASS: 10643 keys，2 catalogs
python3 scripts/check-file-size.py  PASS: 6964 code files，limit 1000
python3 scripts/check-file-naming.py PASS
cargo build -p app-linux --bin yacr --features tauri/custom-protocol --locked
  PASS: EXIT 0（Finished dev profile，11.86s）
```

## 4. 项目自带截图基础设施 + 真实宿主探针

采集：Weston headless 1600×1000 + lavapipe，`scripts/capture-full.sh --no-build --dwg
<fixture> --out <png> --at 16 --timeout 75`；交互 run 附加 `YACR_PROBE_CAD_SCRIPT_FILE`。
日志/脚本在 `docs/evidence/mechanical-ui-r58-2026-12-25/`。

- floating=true、handle=true；initialStyle={left:24px,top:120px}；PointerEvent
  pointerdown/pointermove(+120,+60)/pointerup 后 finalStyle={left:144px,top:180px}。
- 截图 `commandmanager-float-drag-full.png`、日志 `capture-*`、探针 `probe-*`。

未能验证：真实 GPU/物理显示器、真实 OS 鼠标/键盘/焦点/IME/DPI/触摸、像素 diff、
Windows/macOS/Android/Web 运行时；真实指针捕获/跨屏/高 DPI/窄视口观感未验证；窗口 resize
后位置不自动重新夹取（仅拖动时 clamp）；位置/浮动状态不持久化（重启回默认）；拖动把手
键盘移动未实现（仅可聚焦/aria）；其它平台未声明。

## 5. 与参考的剩余差距（下一轮候选）

1. 浮动拖动为 session-only 固定默认 + 视口 clamp；无窗口 resize 重新夹取、无多显示器、
   无位置持久化；把手是额外 affordance。
2. Toolbars 页 Lock 仅 CommandManager float/dock；Quick Access Tools 位置未实现；
   Reset 仍只 Context Toolbar + QAT。
3. Simplified Interface 真实 3DEXPERIENCE/Design Library 内容、Basic Assembly/Drawing Tools
   仍缺；Context toolbar Quick Mates/Show in shortcut menu 未实现。
4. 仍无真实 GPU、真实 OS 输入、像素 diff 或其它平台运行时验收。
