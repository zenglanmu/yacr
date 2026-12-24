# 机械设计域 UI 复刻第 6 轮验收（2026-12-25）

本轮落地：活动工具的 PropertyManager（自动切到属性管理并复用真实参数控件，结束恢复
之前管理器）；回滚条的拖动与右键菜单；Confirmation Corner 扩展到活动工具的
`CONFIRM`/`CANCEL`；Task Pane 增参数管理器/选项入口并把窄栏对齐到官方 34px。

**截图基础设施**：只用项目自带 `scripts/capture-full.sh`（`cad_capture_full`：CAD readback +
WebKitGTK snapshot），**没有使用系统截图工具**。运行在 headless Weston 1600×1000 +
lavapipe（软件 Vulkan）下，内容区 1600×931；交互由真实宿主页面内合成 DOM 事件/
`YACR_PROBE_CAD_SCRIPT_FILE` 驱动，不是 OS 键鼠。截图为软件渲染证据，不是真实 GPU/
物理显示器验收；其它平台运行时 **NOT VERIFIED**。

## 1. 合入提交

| 提交 | 内容 |
|---|---|
| `1bc39f2fe` | Confirmation Corner 支持活动工具：feature edit 优先；无 edit 有 tool 时用 `shell.submitCommand('CONFIRM')`/`('CANCEL')`，按钮文案用 `tool.prompt.confirm`/`tool.prompt.cancel`，无本地假确认 |
| `357dc175c` | Task Pane：从 30px 到 34px、图标 20px、按钮节奏 30px；追加真实“参数管理器”（`SHELL_ACTIONS.parameters`）和“选项”（`SHELL_ACTIONS.options`）入口，共 6 个真实入口 |
| `ed8f48867` | 活动工具 PropertyManager：`MechanicalToolPropertyManager` 显示真实工具名/步骤/点数/参数；DomainTray 自动切换与恢复（用户手动切换/feature edit 保护） |
| `1176d4982` | 回滚条拖动（pointer capture/3px 阈值/行矩形目标/不提前提交）与右键 shared ContextMenu（回滚/前滚/前滚到末尾），新增 `rollbackBarMoveCommand`/`rollbackBarTargetAfter` 等纯函数 |
| `ac9b75250` | 中性化确认角 CSS 注释（测试禁用词扫描通过） |
| `e2520f56d` | 修正 ToolPM 测试的组合 class 断言 |
| `96784e318` | 修正 corner 测试对 PropertyManager active-tool fallback 顺序的断言 |

## 2. 本轮界面与行为变化

- **活动工具 PropertyManager**：`shell.status.tool` 存在时，机械域自动保存原管理器并切到
  PropertyManager；面板显示真实工具名、步骤提示、点数/开放结束提示，以及 `toolParameterViews`
  的全部真实参数控件（与 StatusBar 同一组件与 `toggleToolParameter`/`stepToolParameter`
  通道）；无参数时只显示真实名称/提示，不造输入。工具结束且用户未覆盖时恢复原管理器；
  有 feature edit 时不覆盖/不切走。
- **Confirmation Corner**：有活动工具且无 feature edit 时显示绿色确认/红色取消，分别走
  `shell.submitCommand('CONFIRM')`/`('CANCEL')`；feature edit 仍优先并走共享 action。
  工具结束由真实 `cad_status.tool` 驱动，角自动消失。
- **Rollback Bar**：保留焦点+Up/Down；新增鼠标拖动（按可见 feature 行矩形计算目标 barAfter，
  行不完整/过滤/截断保守不动作）与右键菜单（回滚/前滚/前滚到末尾，不可用项禁用），
  全走既有 `ROLLBACK`/`ROLLFORWARD` builder 和 `cad_command` 通道，accepted 后刷新树。
- **Task Pane**：新增“参数管理器”“选项”两个真实 action 入口，窄栏 34px、图标 20px；
  既有四入口与活动态映射保持；无假资源/库页签。

## 3. 主控验证

```text
(cd apps/desktop-ui && npm test)
  PASS: 5335 passed / 0 failed（含 tsc 多 tsconfig；第 5 轮 5306，本轮 +29）
(cd apps/desktop-ui && npm run build)
  PASS: EXIT 0
  dist/assets/index-CXkVJM3T.css 738.43 kB
  dist/assets/index-CzLEdzn6.js 4,487.07 kB
python3 scripts/check-i18n.py       PASS: 10581 keys，2 catalogs
python3 scripts/check-file-size.py  PASS: 6753 code files，limit 1000
python3 scripts/check-file-naming.py PASS
cargo build -p app-linux --bin yacr --features tauri/custom-protocol --locked
  PASS: EXIT 0（Finished dev profile，11.67s）
```

## 4. 项目自带截图基础设施 + 真实宿主探针

采集：Weston headless 1600×1000 + lavapipe，`scripts/capture-full.sh --no-build --dwg
<fixture> --out <png> --at 16 --timeout 75`；交互 run 附加 `YACR_PROBE_CAD_SCRIPT_FILE`。
日志/脚本在 `docs/evidence/mechanical-ui-r6-2026-12-25/`。

- **活动工具 PropertyManager + 确认角**（`mechanical-feature-history.ymodel`，发送真实
  `LINE` 命令）：
  - `lineAck={"accepted":true}`；`toolPmPresent=true`、`toolPmTitle="直线"`、
    `toolPmRows=2`；面板文本含“直线 / 指定第一个点 / 可继续添加点，按回车结束 /
    直线长度 / 直线角度 / 回车确认 (Enter) / Esc 取消 (Esc)”。
  - `managerBefore="FeatureManager"` → `managerDuringTool="PropertyManager"`；
    确认角存在，按钮 title `["回车确认","Esc 取消"]`。
  - 点击确认角取消按钮后：`toolPmAfterCancel=false`、`cornerAfterCancel=false`、
    `managerAfterCancel="FeatureManager"`（自动恢复原管理器，无伪造状态）。
- **回滚条右键菜单**（`mechanical-feature-rollback.ymodel`）：
  `barPresent=true`、`barBefore="1/2"`；右键菜单三项
  `回滚 / 前滚 / 前滚到末尾` 全部 enabled（当前回滚位置还有前滚可做）。
- **截图产物**：
  - `docs/evidence/mechanical-ui-r6-2026-12-25/tool-propertymanager-corner-full.png`
    （直线工具 PropertyManager + 确认角 + 6 入口 Task Pane + 中文 ViewCube）
  - `docs/evidence/mechanical-ui-r6-2026-12-25/rollback-context-menu-full.png`
    （回滚条右键菜单打开、蓝色回滚条、任务窗格）
  - `capture-*.log`、`probe-*.js`

未能验证：真实 GPU/物理显示器（软件渲染）、真实 OS 鼠标/键盘/焦点/输入、DPI/缩放、
像素 diff、Windows/macOS/Android/Web 运行时；回滚条 pointer 拖动/捕获时序与菜单项点击
未在真实宿主点击（源码/helper 测试覆盖）；确认角工具模式只实测了取消按钮，确认按钮未
在真实宿主点击；Task Pane 的“参数管理器/选项”未真实点击（动作单测覆盖）。

## 5. 与参考的剩余差距（下一轮候选）

1. 活动工具 PM 直接复用 StatusBar 的参数控件；官方每种命令的完整 PM 分组/预览/选择集
   面板尚未建模，无真实后端的字段不伪造。
2. Confirmation Corner 仍未实现 `D` 键移动到指针、Enable 选项、Enter/Esc 快捷键；
   本轮工具模式只验证取消，确认横扫由共享 `CONFIRM` 通道测试覆盖。
3. 回滚条拖动/菜单点击的真实宿主输入、不等行高/滚动容器、多 target 与截断边界仅源码
   契约覆盖；官方右键更多项（Roll to Previous/Delete 等）未接线。
4. Task Pane 只有 6 个真实入口；官方 Resources/Design Library/File Explorer/自定义属性
   等无真实内容，不做假列表；未做隐藏/折叠/拖动内容宽度。
5. 仍无真实 GPU、真实 OS 输入、像素 diff 或其它平台运行时验收。
