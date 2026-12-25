# 机械设计域 UI 复刻第 31 轮验收（2026-12-25）

本轮落地：Task Pane 自定义对话框每行增加“默认”页签按钮，默认 content 持久化（schema v3），
首次挂载/从折叠展开时按一次性语义打开默认页签；Help Center 搜索也匹配真实显示 hint 文本。

**截图基础设施**：只用项目自带 `scripts/capture-full.sh`（`cad_capture_full`：CAD readback +
WebKitGTK snapshot），**没有使用系统截图工具**。运行在 headless Weston 1600×1000 +
lavapipe（软件 Vulkan）下，内容区 1600×931；交互由真实宿主页面内合成 DOM 事件/
`YACR_PROBE_CAD_SCRIPT_FILE` 驱动，不是 OS 键鼠。截图为软件渲染证据，不是真实 GPU/
物理显示器验收；其它平台运行时 **NOT VERIFIED**。

## 1. 合入提交

| 提交 | 内容 |
|---|---|
| `5a165cdc5` | Task Pane 默认页签：store schema v3 `{version:3,hidden,order,defaultId}`（兼容 v1/v2；defaultId 仅真实 content；action/未知/无效→null；隐藏默认 content 清 default）；`taskPaneDefaultIdSnapshot`/`setTaskPaneDefault`/`taskPaneDefaultContent`；`taskPaneDefaultOpenContent` 一次性打开决策；`TaskPaneTabsDialog` 每行“默认”按钮（aria-pressed；action options 禁用并 title 解释）；`MechanicalTaskPane` 首见挂载/折叠→展开一次性打开默认，用户关闭不重开；新增 `mechanical.taskpane.default` 双语 key；CSS 机械域 |
| `9d0ba1205` | Help Center 搜索提示：`mechanicalHelpEntryMatches` 在 label/entry.search 之外匹配真实 `hintKey` 的 catalog 文本（缺 key 不匹配原 key）；不新增/硬编码文本；151/152 条、类别、去重、首项保持；新测试 `mechanical-help-search-hints.test.ts` |
| 本轮验证 | 本文件与 `docs/evidence/mechanical-ui-r31-2026-12-25/` |

## 2. 本轮界面与行为变化

- **Task Pane 默认页签**：自定义任务窗格对话框中每行有“默认”按钮；`属性`行
  `aria-pressed` 从 false→true，`options`（动作入口）按钮 disabled=true；存储变为
  `{"version":3,"hidden":[],"order":[...],"defaultId":"properties"}`；同一 profile
  重启后 Task Pane 自动打开“属性”抽屉（`drawerTitle="属性"`）。
- **Help Center 搜索 hint**：搜索 `DISTANCE / ANGLE / AREA` 命中 `测量几何` 行，并显示
  真实提示“选择选项：DISTANCE / ANGLE / AREA / POLYLINE 复用现有测量工具，RADIUS 报告所选
  圆弧或圆的半径；VOLUME 暂不支持，选择它会被拒绝。”

## 3. 主控验证

```text
(cd apps/desktop-ui && npm test)
  PASS: 5780 passed / 0 failed（含 tsc 多 tsconfig；第 30 轮 5758，本轮 +22）
(cd apps/desktop-ui && npm run build)
  PASS: EXIT 0
  dist/assets/index-1Vn9eugZ.css 770.93 kB
  dist/assets/index-ClGTlicr.js 4,516.20 kB
python3 scripts/check-i18n.py       PASS: 10615 keys，2 catalogs
python3 scripts/check-file-size.py  PASS: 6876 code files，limit 1000
python3 scripts/check-file-naming.py PASS
cargo build -p app-linux --bin yacr --features tauri/custom-protocol --locked
  PASS: EXIT 0（Finished dev profile，11.87s）
```

## 4. 项目自带截图基础设施 + 真实宿主探针

采集：Weston headless 1600×1000 + lavapipe，`scripts/capture-full.sh --no-build --dwg
<fixture> --out <png> --at 16 --timeout 75`；交互 run 附加 `YACR_PROBE_CAD_SCRIPT_FILE`。
日志/脚本在 `docs/evidence/mechanical-ui-r31-2026-12-25/`。

- **默认页签**：
  - Run 1：`properties` 默认按钮 aria-pressed false→true；存储 v3 defaultId=properties；
    `options` 默认按钮 disabled=true；
  - Run 2（同一 profile 重启）：v3 存储仍在，Task Pane drawer 存在且 title=`属性`；
  - 对话框截图：`taskpane-default-dialog-full.png`（默认按钮 on 状态）。
- **Help hint 搜索**：
  - F1 搜索 `DISTANCE / ANGLE / AREA` 得到 `测量几何` 与上述 hint；
  - 截图：`help-hint-search-full.png`。
- **截图产物**：
  - `docs/evidence/mechanical-ui-r31-2026-12-25/taskpane-default-dialog-full.png`
  - `docs/evidence/mechanical-ui-r31-2026-12-25/help-hint-search-full.png`
  - 日志/脚本 `capture-*.log`、`probe-*.js`

未能验证：真实 GPU/物理显示器、真实 OS 鼠标/键盘/焦点/IME、DPI/缩放、像素 diff、
Windows/macOS/Android/Web 运行时；默认按钮样式/键盘操作/窄窗口/深色主题未逐项测；
Task Pane 默认打开在用户关闭抽屉后的真实行为仅源码/单测；Help hint 搜索仅合成输入，
真实输入法/焦点路径未测；localStorage 跨物理安装重启未测。

## 5. 与参考的剩余差距（下一轮候选）

1. Task Pane 默认页签以每行“默认”按钮实现（官方文字为 Default 按钮；无官方 2026 截图
   精确布局），未做 Default 标题区/拖动重排到 rail 的完整弹性布局；Task Pane 浮动/固定/
   调整大小仍未实现。
2. Manager Pane 无 Default/拖动重排；Task Pane Tabs 自定义 v3 仍需跨平台/物理重启验收。
3. Heads-up 内部按钮拖入/拖出/重排/自定义与完整 flyout 自定义仍未实现；
   Manager Pane 仍只有 4 个真实管理器（无 DimXpertManager）。
4. 仍无真实 GPU、真实 OS 输入、像素 diff 或其它平台运行时验收。
