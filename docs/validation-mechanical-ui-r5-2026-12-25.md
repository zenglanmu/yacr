# 机械设计域 UI 复刻第 5 轮验收（2026-12-25）

本轮落地：Confirmation Corner 确认角（与 PropertyManager 共用特征编辑提交/取消动作）；
FeatureManager 回滚条（官方点击/聚焦后 Up/Down 行为，真实 `ROLLBACK`/`ROLLFORWARD`）；
右侧 Task Pane 窄栏（4 个本仓库已有真实入口）；官方参考包补充了确认角、回滚条、
Task Pane 的 2026 帮助截图与测量。

**截图基础设施**：只用项目自带 `scripts/capture-full.sh`（`cad_capture_full`：CAD readback +
WebKitGTK snapshot）采集，**没有使用系统截图工具**。运行在 headless Weston 1600×1000 +
lavapipe（软件 Vulkan）下，应用内容区为 1600×931；交互由真实宿主页面内合成 DOM 事件/
`YACR_PROBE_CAD_SCRIPT_FILE` 驱动，不是 OS 键鼠；截图为软件渲染证据，不是真实 GPU/物理
显示器验收。其它平台运行时 **NOT VERIFIED**。

## 1. 合入提交

| 提交 | 内容 |
|---|---|
| `d3b125c5a` | 共享 feature-edit action；PropertyManager 改用共享提交；新增 Confirmation Corner（绿色确认/红色取消、busy/错误/文档 gating、避让 ViewCube/HeadsUp），挂载在机械 Heads-up 旁 |
| `1ed0bad9d` | 设计树回滚条（`rollback-bar.ts` 位置/命令 helper；按 feature order 与 `rolled_back` 后缀定位；点击聚焦、ArrowUp/Down 发真实 `ROLLBACK <order>`/`ROLLFORWARD`；accepted 后刷新树；过滤/截断保守隐藏） |
| `db1a247b6` | 机械域右侧 Task Pane 窄栏：视图调色板、外观、属性、文件信息四个真实入口；manager-store 活动态；Workspace 单点挂载，不占布局/不改 native-input |
| `662de595c` | 官方参考包扩到 18 张：Confirmation Corner（feature/pointer）、Rollback Bar（tree/context menu）、Task Pane（default/simplified）与 §8 测量/差距分析 |
| `347210773` | 回滚条颜色按参考改为蓝 `#368dc3`（hover/focus `#7ccef7`），不再用机械红 accent |

## 2. 本轮界面与行为变化

- **Confirmation Corner**：在机械域有活动特征编辑时显示在图形区右上、ViewCube 左侧
  （约 top 8 / right `calc(var(--navrail-w) + 150px)`；窄桌面下移避开居中 Heads-up）。
  确认/取消按钮复用 `check`/`close` 图标、已有 i18n、busy 双禁用；错误在角内 `role=alert`
  显示；无 edit/文档切换/非机械/移动端/viewer 自动隐藏。PropertyManager 与确认角调用同一
  共享 action（迟到回答仍只结算同一 in-flight edit）。
- **Rollback Bar**：bar 位于最后一个非 `rolled_back` feature 之后；无 feature 不显示；
  过滤当前插入点不可见或 tree truncated 时保守隐藏，不伪造位置。点击聚焦后 ArrowUp
  回滚一个 feature（base 保留），ArrowDown 前滚一个 feature、到末尾用 `ROLLFORWARD`；
  busy 防重复，失败走既有错误行，accepted 后重读树。拖动未实现且未伪装。
- **Task Pane**：右侧窄栏（30px，top 56，绝对定位、不占布局、仅按钮 pointer-events），
  四个入口：视图调色板、外观、属性、文件信息；前三个活动态从 manager-store 派生，
  文件信息是真实 shell action；没有假资源/设计库列表。点击“属性”切到 PropertyManager，
  点击“视图调色板”切到 drawing 面板并聚焦对应 section。
- **参考包**：新增 6 张官方 2026 图片；测得回滚条蓝 `#368dc3`/`#7ccef7`、确认角绿色勾/
  红色叉在图形区右上、Task Pane 图标栏约 33–34px 于右侧；参考文档给出当前实现差距。

## 3. 主控验证

```text
(cd apps/desktop-ui && npm test)
  PASS: 5306 passed / 0 failed（含 tsc 多 tsconfig；第 4 轮 5266，本轮 +40）
  定向 round-5 测试：98 passed / 0 failed
(cd apps/desktop-ui && npm run build)
  PASS: EXIT 0
  dist/assets/index-BHI79XZN.css 735.23 kB
  dist/assets/index-BId9LGC_.js 4,479.61 kB
python3 scripts/check-i18n.py       PASS: 10580 keys，2 catalogs
python3 scripts/check-file-size.py  PASS: 6747 code files，limit 1000
python3 scripts/check-file-naming.py PASS
cargo build -p app-linux --bin yacr --features tauri/custom-protocol --locked
  PASS: EXIT 0（Finished dev profile，10.11s）
```

## 4. 项目自带截图基础设施 + 真实宿主探针

采集：Weston headless 1600×1000 + lavapipe，`scripts/capture-full.sh --no-build --dwg
<fixture> --out <png> --at 16 --timeout 75`；交互 run 附加 `YACR_PROBE_CAD_SCRIPT_FILE`。
日志/脚本在 `docs/evidence/mechanical-ui-r5-2026-12-25/`。

- **Task Pane / Confirmation Corner / PropertyManager**（`mechanical-feature-history.ymodel`）：
  - Task Pane 存在，按钮 title `["视图调色板","外观","属性","文件信息"]`，rect
    `{x:1570,y:265,w:30,h:121}`；ViewCube `{x:1402,y:223,w:128,h:155}`；
    Heads-up `{x:812,y:217,w:263,h:30}`；三者不重叠。
  - 点击 Task Pane “属性”后 active manager 为 `PropertyManager`，再点 FeatureManager
    页签回到 `FeatureManager`；双击“拉伸”打开 PM，active manager=`PropertyManager`。
  - 此时 Confirmation Corner 存在，rect `{x:1336,y:217,w:58,h:30}`，按钮 title
    `["重建","取消"]`；`breadcrumbWhileEdit=false`（PM 打开时面包屑隐藏）。
- **Rollback Bar 向上（回滚）**（`mechanical-feature-shell-rebuild.ymodel`）：
  `barBefore={now:"2",max:"2"}`，行 `["草图1 4","拉伸 8.00","抽壳 2.00","实体 #5"]`；
  ArrowUp 后 `barAfter={now:"1",max:"2"}`，行变为
  `["草图1 4","拉伸 8.00","抽壳 2.00 · 已回滚","实体 #5"]`，`statusError=null`。
- **Rollback Bar 向下（前滚）**（`mechanical-feature-rollback.ymodel`）：
  `barBefore={now:"1",max:"2"}`，行 `[... "差集 10.00 · 已回滚" ...]`；ArrowDown 后
  `barAfter={now:"2",max:"2"}`，行变回 `[... "差集 10.00" ...]`，`statusError=null`。
- **截图产物**：
  - `docs/evidence/mechanical-ui-r5-2026-12-25/propertymanager-corner-taskpane-full.png`
    （PM 打开 + 右上确认角 + 右侧 Task Pane + 中文 ViewCube；无面包屑）
  - `docs/evidence/mechanical-ui-r5-2026-12-25/rollback-bar-rolled-back-full.png`
    （蓝回滚条在拉伸下、抽壳行标记“已回滚”，任务窗格在右侧）
  - 日志/脚本 `capture-*.log`、`probe-*.js`

未能验证：真实 GPU/物理显示器（软件渲染）、真实 OS 鼠标/焦点/输入、真实 DPI/缩放、
像素 diff、Windows/macOS/Android/Web 运行时；确认角按钮在真实宿主未点击（由共享 action
测试覆盖）；回滚条拖动未实现；Task Pane 的四个入口中“视图调色板”点击后的实际面板聚焦
未在探针中点击（属性入口已点通）。

## 5. 与参考的剩余差距（下一轮候选）

1. Confirmation Corner 未实现官方“Enable Confirmation Corner”开关、`D` 键移动到指针、
   Enter/Esc 接受/取消；本轮只覆盖特征编辑，不含草图/其它命令确认状态。
2. 回滚条只支持点击聚焦 + Up/Down；官方拖拽（drag）与右键 Roll Forward/To Previous/
   To End/Delete 等菜单未接线；多 target/非严格递增/截断时保守隐藏。
3. Task Pane 只有 4 个真实入口（视图调色板/外观/属性/文件信息）；官方 8 个页签中的
   Resources/Design Library/File Explorer/Custom Properties 等无真实内容，不做假列表；
   隐藏/折叠面板与拖动宽度未实现。
4. 官方参考图显示 Task Pane 图标栏约 33–34px 且有蓝头内容区；当前是 30px 图标栏，
   不展开内容（仅调用本仓库已有面板/调色板）。
5. 仍无真实 GPU、真实 OS 输入、像素 diff 或其它平台运行时验收。
