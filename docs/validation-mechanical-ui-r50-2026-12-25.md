# 机械设计域 UI 复刻第 50 轮验收（2026-12-25）

本轮落地：Task Pane 增加真实“资源”内容面板，4 个入口全部复用既有 chrome actions
（Help Center / 搜索命令 / 选项 / 关于），不新造命令/IPC/存储；Task Pane 真实入口 9→10；
简化界面仍为 2 个真实允许项 + 2 个禁用 pending 项（共 4）。

**截图基础设施**：只用项目自带 `scripts/capture-full.sh`（`cad_capture_full`：CAD readback +
WebKitGTK snapshot），**没有使用系统截图工具**。运行在 headless Weston 1600×1000 +
lavapipe（软件 Vulkan）下，内容区 1600×931；交互由真实宿主页面内合成 DOM 事件/
`YACR_PROBE_CAD_SCRIPT_FILE` 驱动，不是 OS 键鼠。截图为软件渲染证据，不是真实 GPU/
物理显示器验收；其它平台运行时 **NOT VERIFIED**。

## 1. 合入提交

| 提交 | 内容 |
|---|---|
| `fb474b8f4` | Task Pane 资源面板：`taskpane.ts` 新增 content `resources`（recent 后、options 前；labelKey `mechanical.taskpane.resources` zh 资源/en Resources；icon info；总 10 项=9 content+1 action；简化允许 ID 仍只 view_palette/appearance，pending 2 项不变）；新 `ResourcesBody` 真实 4 行：帮助中心（`SHELL_ACTIONS.helpCenter`）、搜索命令（`SHELL_ACTIONS.conceptSearch`）、选项（`SHELL_ACTIONS.options`）、关于（`SHELL_ACTIONS.about`），复用既有 labelKey，点击 `shell.runAction`；新机械域 CSS；MechanicalTaskPane 渲染；i18n 仅新增 resources key；无新命令/IPC/storage |
| `ca58eb339` | 主控测试发现问题后派发修正：旧 customize hydration 可见计数 7→8、非法顺序构造 slice(0,8)→slice(0,9)（真实 10 项） |
| 本轮验证 | 本文件与 `docs/evidence/mechanical-ui-r50-2026-12-25/` |

## 2. 本轮界面与行为变化

- Task Pane rail 真实入口 10 项：`视图调色板, 外观, 属性, 参数管理器, 文件信息, 最近文件,
  资源, 选项, 动作录制器, 诊断`；打开“资源”抽屉显示 4 个带图标真实按钮：
  `帮助中心 / 搜索命令 / 选项 / 关于`。
- 4 个按钮均走现有 `shell.runAction` 真实入口，不新增 action/IPC/存储；无硬编码中文/无伪造
  帮助/教程/论坛内容；简化界面仍 `3DEXPERIENCE(pending), 设计库(pending), 视图调色板, 外观`。
- 抽屉/宽度/pin/float/折叠/默认页签/顺序/拖拽/自定义/View 语义不变；pending 不进入 10 项真实表。

## 3. 主控验证

```text
(cd apps/desktop-ui && npm test)
  PASS: 6019 passed / 0 failed（含 tsc 多 tsconfig；第 49 轮 6011，本轮 +8）
(cd apps/desktop-ui && npm run build)
  PASS: EXIT 0
  dist/assets/index-DhkrxNxd.css 791.28 kB
  dist/assets/index-BtWiPZnZ.js 4,560.42 kB
python3 scripts/check-i18n.py       PASS: 10635 keys，2 catalogs
python3 scripts/check-file-size.py  PASS: 6948 code files，limit 1000
python3 scripts/check-file-naming.py PASS
cargo build -p app-linux --bin yacr --features tauri/custom-protocol --locked
  PASS: EXIT 0（Finished dev profile，11.78s）
```

## 4. 项目自带截图基础设施 + 真实宿主探针

采集：Weston headless 1600×1000 + lavapipe，`scripts/capture-full.sh --no-build --dwg
<fixture> --out <png> --at 16 --timeout 75`；交互 run 附加 `YACR_PROBE_CAD_SCRIPT_FILE`。
日志/脚本在 `docs/evidence/mechanical-ui-r50-2026-12-25/`。

- entries 10 项且含 `资源`；点击后 drawerTitle=`资源`、`.sw-taskpane__resources` 存在；
  按钮 4 项带 icon，text=`帮助中心 搜索命令 选项 关于`。
- 截图 `taskpane-resources-full.png`、日志 `capture-taskpane-resources.log`、探针
  `probe-taskpane-resources.js`。

未能验证：真实 GPU/物理显示器、真实 OS 鼠标/键盘/焦点/IME、DPI/缩放、像素 diff、
Windows/macOS/Android/Web 运行时；4 个按钮真实点击后的对话框/模态叠加/焦点返回未在宿主逐项
点验；资源面板窄抽屉/滚动/禁用/深色主题未逐项测；10 项入口为本构建额外内容，不等于官方默认
项数；未伪造官方资源/教程/论坛数据。

## 5. 与参考的剩余差距（下一轮候选）

1. Task Pane 资源/最近文件为真实扩展；官方 3DEXPERIENCE/Design Library 仅简化 pending，
   File Explorer/Forum 等无真实内容。
2. Simplified Interface 仍缺真实 3DEXPERIENCE/Design Library 内容、Basic Assembly/Drawing
   Tools、View > Workspace 入口。
3. CommandManager Commands 页是真实浏览器+Run；Toolbars/Quick Access/Lock、拖放自定义未实现。
4. 仍无真实 GPU、真实 OS 输入、像素 diff 或其它平台运行时验收。
