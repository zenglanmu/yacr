# 机械设计域 UI 复刻第 54 轮验收（2026-12-25）

本轮落地：Selection Context Toolbar 增加真实 Quick Configurations 入口：读取 host
`cad_param_list` 的真实配置，按 active 勾选，选择后用既有 `-PARAMETERS CONFIG <name>`
命令激活；无配置时按钮禁用、不伪造。

**截图基础设施**：只用项目自带 `scripts/capture-full.sh`（`cad_capture_full`：CAD readback +
WebKitGTK snapshot），**没有使用系统截图工具**。运行在 headless Weston 1600×1000 +
lavapipe（软件 Vulkan）下，内容区 1600×931；交互由真实宿主页面内合成 DOM 事件/
`YACR_PROBE_CAD_SCRIPT_FILE` 驱动，不是 OS 键鼠。截图为软件渲染证据，不是真实 GPU/
物理显示器验收；其它平台运行时 **NOT VERIFIED**。

## 1. 合入提交

| 提交 | 内容 |
|---|---|
| `c5491bc20` | Selection Quick Configurations：新纯模型 `selection-quick-configurations.ts`（行/active/可用性/命令解析），组件 `SelectionQuickConfigurations` 挂到 SelectionContextToolbar 7 行后（不改原顺序/命令/ARIA）；读取复用 `PARAM_LIST_COMMAND`/`parseParamListAnswer`，按 documentLabel/commandLog 刷新、无轮询、live 守卫、无文档清空、错误显示 role=alert 并禁用；菜单共享 context-menu/placeContextMenu，配置名真实渲染，active 勾选，行 `shell.canCommand(configActivationCommand(name))`，选择 `shell.runCommand(configActivationCommand(name))`（既有 `-PARAMETERS CONFIG`）；无配置/无文档/错误按钮禁用不伪造；新 key `mechanical.context_toolbar.quick_configurations`（zh 快速配置/en Quick Configurations）；无新命令/IPC/storage |
| 本轮验证 | 本文件与 `docs/evidence/mechanical-ui-r54-2026-12-25/` |

## 2. 本轮界面与行为变化

- 选中 body 后 Selection Context Toolbar 仍 7 行原按钮（外观/隐藏对象/对象缩放/属性/删除/
  隔离对象/取消对象隔离），其后新增真实 `快速配置` 控件；无配置 fixture 下按钮
  disabled=true、无菜单行，不伪造 base 配置。
- 有真实配置时按钮打开菜单，active 来自 host，每行按真实命令准入；激活走共享
  `shell.runCommand`，不改本地乐观状态，由 host 回读刷新；错误/旧文档答案不显示。

## 3. 主控验证

```text
(cd apps/desktop-ui && npm test)
  PASS: 6036 passed / 0 failed（含 tsc 多 tsconfig；第 53 轮 6025，本轮 +11）
(cd apps/desktop-ui && npm run build)
  PASS: EXIT 0
  dist/assets/index-DfYC9W5_.css 791.73 kB
  dist/assets/index-BxEAr2OG.js 4,565.79 kB
python3 scripts/check-i18n.py       PASS: 10638 keys，2 catalogs
python3 scripts/check-file-size.py  PASS: 6956 code files，limit 1000
python3 scripts/check-file-naming.py PASS
cargo build -p app-linux --bin yacr --features tauri/custom-protocol --locked
  PASS: EXIT 0（Finished dev profile，11.74s）
```

## 4. 项目自带截图基础设施 + 真实宿主探针

采集：Weston headless 1600×1000 + lavapipe，`scripts/capture-full.sh --no-build --dwg
<fixture> --out <png> --at 16 --timeout 75`；交互 run 附加 `YACR_PROBE_CAD_SCRIPT_FILE`。
日志/脚本在 `docs/evidence/mechanical-ui-r54-2026-12-25/`。

- 点击 body 行后 `.sw-breadcrumbs__quick-configurations` 存在，title=`快速配置`，
  disabled=true；无配置菜单 items=[]，符合 fixture 无配置的真实状态（不伪造 base 行）。
- 截图 `selection-quick-configurations-full.png`、日志 `capture-*`、探针 `probe-*`。

未能验证：真实 GPU/物理显示器、真实 OS 鼠标/键盘/焦点/IME、DPI/缩放、像素 diff、
Windows/macOS/Android/Web 运行时；有真实配置时的菜单渲染/active 勾选/激活与回读刷新未在
宿主点验（当前 fixture 无配置）；错误/无文档/旧答案丢弃仅单测；Quick Configurations 为本
构建额外入口，不是官方上下文工具栏完整按钮；无 Quick Mates/Show in shortcut menu。

## 5. 与参考的剩余差距（下一轮候选）

1. Context toolbar 仍有 Quick Mates / Show flip alignment and lock rotation / Show in
   shortcut menu / default buttons 不可移除等未实现；Quick Configurations 已真实接入。
2. Simplified Interface 真实 3DEXPERIENCE/Design Library 内容、Basic Assembly/Drawing Tools
   仍缺；View > Workspace 子菜单已实现。
3. CommandManager Toolbars 页仅 Context Toolbar + QAT；Lock/Quick Access 位置/浮动停靠/
   Toolbars 拖放未实现。
4. 仍无真实 GPU、真实 OS 输入、像素 diff 或其它平台运行时验收。
