# 机械设计域 UI 复刻第 7 轮验收（2026-12-25）

本轮落地：CommandManager 右键“使用大按钮带文字”切换（紧凑图标模式）；Task Pane
增加到 8 个真实入口并可折叠/展开；Confirmation Corner 与 Selection Breadcrumbs 支持
官方 `D` 键移到指针/再按回位；设计树移除误导性的“凸台/基体”伪文件夹，特征直接显示，
实体目录按真实数量显示“实体 (n)”。

**截图基础设施**：仅用项目自带 `scripts/capture-full.sh`（`cad_capture_full`：CAD readback +
WebKitGTK snapshot），**没有使用系统截图工具**。运行在 headless Weston 1600×1000 +
lavapipe（软件 Vulkan）下，应用内容区 1600×931；交互由真实宿主页面内合成 DOM 事件/
`YACR_PROBE_CAD_SCRIPT_FILE` 驱动，不是 OS 键鼠。截图为软件渲染证据，不是真实 GPU/
物理显示器验收；其它平台运行时 **NOT VERIFIED**。

## 1. 合入提交

| 提交 | 内容 |
|---|---|
| `3a20dca70` | CommandManager 页签右键菜单首个 section 仍为显示/隐藏 tabs，新增 `ribbon-button-display` section：`使用大按钮带文字` checkable toggle（默认 true）；紧凑模式给根加 `domain-ribbon--compact-buttons`，CSS 隐藏 large label、收紧 large/small 按钮；仅机械 below |
| `75141e23e` | Task Pane 增加动作录制器/诊断两个真实 action 入口（共 8 个真实入口）；增加本地折叠/展开 toggle（`aria-expanded`、`is-collapsed`、折叠宽 24px）；新增 `mechanical.taskpane.collapse`/`expand` |
| `4d7e50a02` | 移除 FeatureManager 的“凸台/基体”伪 feature 文件夹，真实 feature 行直接渲染；body 目录显示 `实体 (n)`（真实 bodies 数量）；回滚条/过滤/选择/编辑路径保留 |
| `49453aa89` | 新增共享 `pointer-placement` hook/纯 clamp helper；Confirmation Corner 与 Selection Breadcrumbs 在可见时按 `D` 移到指针、再按回位；守卫文本输入/弹窗/修饰键/repeat/defaultPrevented |
| `18fdbeb05` | 补 CM 测试的 compact 规则集合变量定义 |
| `cd9d2066a` | 修正 pointer 测试对合并修饰键守卫的断言 |

## 2. 本轮界面与行为变化

- **CommandManager 按钮模式**：右键机械页签菜单现在有两个 section：7 个页签勾选 +
  “使用大按钮带文字”勾选。取消勾选后页签/面板结构不变，large 按钮只显示 24px 图标、
  隐藏文本、按钮宽 36–44px；small 按钮保留可见标签，仅收紧水平空间；再次勾选恢复。
  状态是组件会话级，不持久化；非 below 域没有此菜单/类。
- **Task Pane**：8 个真实入口（视图调色板、外观、属性、参数管理器、文件信息、选项、
  动作录制器、诊断）；折叠后只保留 chevron toggle，宽 24px；展开恢复 8 个入口；
  无新命令/IPC/存储/假列表。
- **D 键指针放置**：可见的 Confirmation Corner 或 Selection Breadcrumbs 按 `D` 后在当前
  指针 +12px 处 fixed 定位，再按 `D` 回固定位置；`pointermove` 只写 ref（不逐帧重渲染）；
  D 只在非文本目标、无修饰键、非 repeat/composition、未 defaultPrevented、无 popup 时处理；
  组件隐藏时自动重置。
- **设计树**：特征（拉伸/差集/抽壳等）直接位于树中，不再被“凸台/基体”伪目录包裹；
  实体目录名带真实数量 `实体 (1)`；根名、filter、回滚条位置/拖动/右键、双击编辑、
  选中与命令均不变。

## 3. 主控验证

```text
(cd apps/desktop-ui && npm test)
  PASS: 5361 passed / 0 failed（含 tsc 多 tsconfig；第 6 轮 5335，本轮 +26）
(cd apps/desktop-ui && npm run build)
  PASS: EXIT 0
  dist/assets/index-58wcr0hS.css 739.27 kB
  dist/assets/index-BEN6gQeY.js 4,489.97 kB
python3 scripts/check-i18n.py       PASS: 10584 keys，2 catalogs
python3 scripts/check-file-size.py  PASS: 6760 code files，limit 1000
python3 scripts/check-file-naming.py PASS
cargo build -p app-linux --bin yacr --features tauri/custom-protocol --locked
  PASS: EXIT 0（Finished dev profile，11.66s）
```

## 4. 项目自带截图基础设施 + 真实宿主探针

采集：Weston headless 1600×1000 + lavapipe，`scripts/capture-full.sh --no-build --dwg
<fixture> --out <png> --at 15/17 --timeout 70/75`；交互 run 附加 `YACR_PROBE_CAD_SCRIPT_FILE`。
日志/脚本在 `docs/evidence/mechanical-ui-r7-2026-12-25/`。

- **树结构/折叠 Task Pane**（`mechanical-feature-history.ymodel`）：
  - `.sw-tree__folder` 名字仅 `["sw26-r7-fixture.ymodel","实体 (1)"]`；feature 行
    `["拉伸 8.00","差集 5.00","抽壳 1.00"]` 直接位于草图之后。
  - Task Pane 有 toggle + 8 个真实入口；点击折叠 `is-collapsed=true` 且入口按钮仅 1 个
    （toggle）；再点展开 `is-collapsed=false` 且恢复 9 个按钮（toggle+8）。
- **D 键指针放置**（选中真实 body 后）：
  - 以真实焦点目标 `BODY` 派发 D 键：`commandBefore=""`、`commandAfter=""`（命令行未被
    触发输入），面包屑 inline style 变为
    `position: fixed; left: 532px; top: 342px; right: auto;`（指针 520/330 + 12）。
  - 备注：最初一次用 `window.dispatchEvent` 直接派发 D 键时，同节点 keydown 监听让
    命令行 typeahead 也看到了 `d`（合成事件 target 非 BODY）；改用真实焦点目标后
    命令行保持空。真实 OS 键盘仍未验证。
- **CommandManager 紧凑模式**：
  - 右键页签菜单项 8 个：7 页签勾选 + `使用大按钮带文字`；点击后根 class 含
    `domain-ribbon--compact-buttons`，large label 计算样式 `display: none`，菜单关闭。
- **截图产物**：
  - `docs/evidence/mechanical-ui-r7-2026-12-25/breadcrumb-pointer-tree-taskpane-full.png`
    （D 键后面包屑在指针处；树中特征直接显示；`实体 (1)`；Task Pane 8 入口；
    状态栏“已选 1”）
  - `docs/evidence/mechanical-ui-r7-2026-12-25/commandmanager-compact-full.png`
    （紧凑 CommandManager：图标按钮无文本；右侧 Task Pane 8 入口；树特征直接显示）
  - 日志/探针 `capture-*.log`、`probe-*.js`

未能验证：真实 GPU/物理显示器（软件渲染）、真实 OS 键盘/鼠标/焦点/IME、DPI/缩放、
像素 diff、Windows/macOS/Android/Web 运行时；Confirmation Corner 的 D 指针移动
（本轮真实宿主只测了 Breadcrumbs 的 D 与角/tool 逻辑）未单独点击；Task Pane 折叠后
实际点击其它入口未测；真实拖动/键盘仍部分由源码契约覆盖。

## 5. 与参考的剩余差距（下一轮候选）

1. 官方 CommandManager 大按钮/小按钮切换可能是布局重排（非仅隐藏大按钮文字）；本轮
   紧凑模式是安全的视觉近似；未做页签自定义拖放/浮动停靠。
2. Task Pane 8 个入口中动作录制器/诊断是自有额外功能；官方 Resources/Design Library/
   File Explorer 等仍无真实内容；未做 Task Pane 内容抽屉/隐藏菜单项。
3. D 指针放置是快照位置（不跟随指针持续移动）；官方 Show breadcrumbs on selection /
   at mouse pointer 选项与 Confirmation Corner Enable 选项仍未接宿主设置。
4. 设计树仍缺官方 History/Sensors/Annotations/Material/Planes/Origin（无真实数据不伪造）；
   特征图标仍为共享自绘图标。
5. 仍无真实 GPU、真实 OS 输入、像素 diff 或其它平台运行时验收。
