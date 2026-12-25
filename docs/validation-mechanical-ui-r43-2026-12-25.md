# 机械设计域 UI 复刻第 43 轮验收（2026-12-25）

本轮落地：Heads-up Hide/Show Items flyout 增加已有的真实 Isolate/Unisolate 命令，形成
隐藏对象 / 显示对象 / 隔离对象 / 取消对象隔离四行。

**截图基础设施**：只用项目自带 `scripts/capture-full.sh`（`cad_capture_full`：CAD readback +
WebKitGTK snapshot），**没有使用系统截图工具**。运行在 headless Weston 1600×1000 +
lavapipe（软件 Vulkan）下，内容区 1600×931；交互由真实宿主页面内合成 DOM 事件/
`YACR_PROBE_CAD_SCRIPT_FILE` 驱动，不是 OS 键鼠。截图为软件渲染证据，不是真实 GPU/
物理显示器验收；其它平台运行时 **NOT VERIFIED**。

## 1. 合入提交

| 提交 | 内容 |
|---|---|
| `f76ca37e0` | `headsup-hide-show.ts` 的 `HEADSUP_HIDE_SHOW_COMMANDS` 扩为 4 条：HIDEOBJECTS/SHOWOBJECTS/ISOLATEOBJECTS/UNISOLATEOBJECTS；新增稳定 id `headsup.isolateobjects`/`headsup.unisolateobjects`，label 复用 `draw.kind.isolateobjects`/`draw.kind.unisolateobjects`，icon `layers`；逐行 enabled 由真实 canCommand 准入，按钮任一 admitted 即启用；`HeadsUpToolbar` 仍走共享 ContextMenu + `shell.runCommand`；命令域确认为共享基座（未改域表）；无新命令/IPC/storage/i18n/CSS/Rust |
| 本轮验证 | 本文件与 `docs/evidence/mechanical-ui-r43-2026-12-25/` |

## 2. 本轮界面与行为变化

- **Hide/Show Items**：眼睛按钮菜单 4 行带真实 icon：`隐藏对象`、`显示对象`、`隔离对象`、
  `取消对象隔离`；顺序固定。无选择时 `HIDEOBJECTS`/`ISOLATEOBJECTS` disabled=true、
  `SHOWOBJECTS`/`UNISOLATEOBJECTS` 仍 enabled（符合真实 selection gating：ISOLATE 需
  ≥1 选择，UNISOLATE 无需选择）；点击仍只走共享菜单/真实命令。
- **真实命令**：ISOLATE/UNISOLATE 为共享基座命令，四域可准入（测试用 `HOST_NAMES` +
  `admitCommandText` 验证），既有 document-scoped 语义保持；未改变命令域表。

## 3. 主控验证

```text
(cd apps/desktop-ui && npm test)
  PASS: 5967 passed / 0 failed（含 tsc 多 tsconfig；第 42 轮 5966，本轮 +1）
(cd apps/desktop-ui && npm run build)
  PASS: EXIT 0
  dist/assets/index-DrLuZOs3.css 779.36 kB
  dist/assets/index-DAagz4tz.js 4,546.17 kB
python3 scripts/check-i18n.py       PASS: 10623 keys，2 catalogs
python3 scripts/check-file-size.py  PASS: 6930 code files，limit 1000
python3 scripts/check-file-naming.py PASS
cargo build -p app-linux --bin yacr --features tauri/custom-protocol --locked
  PASS: EXIT 0（Finished dev profile，10.92s）
```

## 4. 项目自带截图基础设施 + 真实宿主探针

采集：Weston headless 1600×1000 + lavapipe，`scripts/capture-full.sh --no-build --dwg
<fixture> --out <png> --at 16 --timeout 75`；交互 run 附加 `YACR_PROBE_CAD_SCRIPT_FILE`。
日志/脚本在 `docs/evidence/mechanical-ui-r43-2026-12-25/`。

- **Hide/Show flyout**：点击 Heads-up 眼睛按钮后菜单 4 项：
  `隐藏对象(disabled=true,icon)`、`显示对象(false,icon)`、`隔离对象(true,icon)`、
  `取消对象隔离(false,icon)`。无选择状态符合处理规则。
- **截图**：`docs/evidence/mechanical-ui-r43-2026-12-25/headsup-hide-show-isolate-full.png`
- 日志/脚本：`capture-headsup-isolate.log`、`probe-headsup-isolate.js`

未能验证：真实 GPU/物理显示器、真实 OS 鼠标/键盘/焦点/IME、DPI/缩放、像素 diff、
Windows/macOS/Android/Web 运行时；真实点击 ISOLATE/UNISOLATE 执行/撤销/选择门控未在宿主
点验；ISOLATE/UNISOLATE 的 document-scoped 行为仅单测/真实准入契约；图标/菜单视觉已在
真实宿主截图但未做像素验收。

## 5. 与参考的剩余差距（下一轮候选）

1. Hide/Show Items 仍只 4 行（HIDEOBJECTS/SHOWOBJECTS/ISOLATE/UNISOLATE）；其它官方
   Hide/Show 项（如 annotations、sketch 等）无真实命令/未纳入。
2. DisplayManager 阴影/雾为额外复用功能；官方 Task Pane 3DEXPERIENCE/Design Library、
   Basic Assembly/Drawing Tools、View > Workspace 入口未实现。
3. Heads-up/Task Pane/Manager Pane 的自定义/持久化/浮动/宽度/拖放等均为子集/额外实现，
   需真实指针、多平台、物理重启验收。
4. 仍无真实 GPU、真实 OS 输入、像素 diff 或其它平台运行时验收。
