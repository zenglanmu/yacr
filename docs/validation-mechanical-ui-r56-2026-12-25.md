# 机械设计域 UI 复刻第 56 轮验收（2026-12-25）

本轮落地：CommandManager 真实“浮动/停靠”子集（部分官方 float/dock）：右键菜单
`浮动 CommandManager`/`停靠 CommandManager` 切换；浮动样式为固定默认位置，不做拖动/多位置。

**截图基础设施**：只用项目自带 `scripts/capture-full.sh`（`cad_capture_full`：CAD readback +
WebKitGTK snapshot），**没有使用系统截图工具**。运行在 headless Weston 1600×1000 +
lavapipe（软件 Vulkan）下，内容区 1600×931；交互由真实宿主页面内合成 DOM 事件/
`YACR_PROBE_CAD_SCRIPT_FILE` 驱动，不是 OS 键鼠。截图为软件渲染证据，不是真实 GPU/
物理显示器验收；其它平台运行时 **NOT VERIFIED**。

## 1. 合入提交

| 提交 | 内容 |
|---|---|
| `3e0ab7425` | CommandManager float/dock：新 `ribbon-float-store` session `{floating:false}` toggle/set/reset/snapshot/subscribe（不可变、无 storage/DOM/IPC/React/命令）；新 `ribbon-tab-float` 菜单行模型，向 `ribbon-commandmanager` section 追加 Float/Dock 一行（新 2 key）；`DomainRibbonBand` below&&floating 时 root 加 `domain-ribbon--floating`，菜单 onRun toggle/关闭，保留六 section/ARIA/region/其它菜单项；新 `commandmanager-float.css` 机械域 scope fixed top 120/left 24、width min(720px,100vw-48px)、max-height、z-index 42、阴影；无拖动/多位置；无新 CAD 命令/IPC/storage |
| 本轮验证 | 本文件与 `docs/evidence/mechanical-ui-r56-2026-12-25/` |

## 2. 本轮界面与行为变化

- CommandManager tab 右键菜单保留原可见性/顺序/大按钮/启用/Customize/Reset，并新增
  `浮动 CommandManager`；点击后 root class 增加 `domain-ribbon--floating`，面板固定浮于
  视口默认位置。再右键显示 `停靠 CommandManager`，点击后 floating class 移除，恢复停靠布局。
- 浮动样式只影响机械域 CommandManager，不改变 docked 布局；菜单/右键/键盘/滚动仍可用；
  不持久化、不新增命令/IPC/存储。

## 3. 主控验证

```text
(cd apps/desktop-ui && npm test)
  PASS: 6045 passed / 0 failed（含 tsc 多 tsconfig；第 55 轮 6037，本轮 +8）
(cd apps/desktop-ui && npm run build)
  PASS: EXIT 0
  dist/assets/index-DsXHitD_.css 792.54 kB
  dist/assets/index-iMRS4CUl.js 4,567.29 kB
python3 scripts/check-i18n.py       PASS: 10641 keys，2 catalogs
python3 scripts/check-file-size.py  PASS: 6961 code files，limit 1000
python3 scripts/check-file-naming.py PASS
cargo build -p app-linux --bin yacr --features tauri/custom-protocol --locked
  PASS: EXIT 0（Finished dev profile，11.80s）
```

## 4. 项目自带截图基础设施 + 真实宿主探针

采集：Weston headless 1600×1000 + lavapipe，`scripts/capture-full.sh --no-build --dwg
<fixture> --out <png> --at 16 --timeout 75`；交互 run 附加 `YACR_PROBE_CAD_SCRIPT_FILE`。
日志/脚本在 `docs/evidence/mechanical-ui-r56-2026-12-25/`。

- 菜单含 `浮动 CommandManager`；点击后 root class 含 `domain-ribbon--floating`；再次右键
  含 `停靠 CommandManager`；点击后 class 移除；再浮动后 floatingAgain=true（截图停在浮动态）。
- 截图 `commandmanager-floating-full.png`、日志 `capture-*`、探针 `probe-*`。

未能验证：真实 GPU/物理显示器、真实 OS 鼠标/键盘/焦点/IME、DPI/缩放、像素 diff、
Windows/macOS/Android/Web 运行时；真实拖动位置/多位置/窄视口/长内容滚动未实现/未验证
（本实现仅固定默认位置）；浮动状态不持久化（重启回停靠）；真实 Customize/禁用/切域叠加
未逐项测；左键 tab/ribbon 按钮在浮动态的点击未逐项点验。

## 5. 与参考的剩余差距（下一轮候选）

1. CommandManager 浮动只固定默认位置，不支持拖动/多位置/持久化；官方 can float and dock
   in various locations 未完全实现。
2. Toolbars 页 Lock CommandManager and toolbars / Quick Access Tools Show in Menu Bar/
   CommandManager 未实现；Reset 仅 Context Toolbar + QAT。
3. Simplified Interface 真实 3DEXPERIENCE/Design Library 内容、Basic Assembly/Drawing Tools
   仍缺；Context toolbar Quick Mates/Show in shortcut menu 未实现。
4. 仍无真实 GPU、真实 OS 输入、像素 diff 或其它平台运行时验收。
