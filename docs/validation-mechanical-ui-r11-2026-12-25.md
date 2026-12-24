# 机械设计域 UI 复刻第 11 轮验收（2026-12-25）

本轮落地：Task Pane “文件信息”改为真实内容抽屉并加入会话级折叠/打开状态 store；
Heads-up 增加真实“外观”（MATERIALS）入口并修正定向按钮为“标准视图”+菜单语义；
CommandManager 页签右键菜单增加“显示全部页签”；清理 39 个图层/属性用户可见 key 的
开发口吻。

**截图基础设施**：只用项目自带 `scripts/capture-full.sh`（`cad_capture_full`：CAD readback +
WebKitGTK snapshot），**没有使用系统截图工具**。运行在 headless Weston 1600×1000 +
lavapipe（软件 Vulkan）下，内容区 1600×931；交互由真实宿主页面内合成 DOM 事件/
`YACR_PROBE_CAD_SCRIPT_FILE` 驱动，不是 OS 键鼠。截图为软件渲染证据，不是真实 GPU/
物理显示器验收；其它平台运行时 **NOT VERIFIED**。

## 1. 合入提交

| 提交 | 内容 |
|---|---|
| `adc468f75` | Heads-up：新增 Appearance 分组/按钮（command `MATERIALS`，label `mechanical.item.appearance`，icon palette，位于 orientation 后 navigation 前）；定向按钮 labelKey 改 `view.standard_label`（“标准视图”），加 `aria-haspopup="menu"`/`aria-expanded`；保留 7 标准视图菜单、其它按钮/分组 |
| `05c09c168` | CommandManager 页签菜单追加“显示全部页签”行（`ribbon-show-all-tabs`，enabled 仅当有隐藏页签），点击清空 `hiddenIds`；新增 `ribbon.show_all_tabs` 中英 key；保留最后可见页签守卫/两 section/快捷键/紧凑 |
| `12794ad07` | Task Pane：文件信息由 action 改 content（共 5 content：view_palette/appearance/properties/parameters/fileinfo；3 action：options/actionRecorder/diagnostics），复用 `<FileInfoPalette />` 并隐藏抽屉内 header；新增 `taskpane-ui-store` 保存 collapsed/openContent 会话状态（重挂载保留，不落盘） |
| `b8937d2e2` | 图层/属性文案清理 39 key（layers 24 + properties 15，双目录同步）：去掉宿主/本构建/未建模/未实现/not modeled/host/pending 等开发词，保留冻结/恢复掩码/Quick Select/属性分组/图层状态/视口列等真实边界 |
| 本轮验证 | 本文件与 `docs/evidence/mechanical-ui-r11-2026-12-25/` |

## 2. 本轮界面与行为变化

- **Task Pane**：8 入口顺序/标签不变；点击文件信息现在打开右侧 350px 抽屉内的真实
  `FileInfoPalette`（渲染器/文档/实体数/相机/状态等真实值），标题为“文件信息”，抽屉
  自有标题/关闭，内部 `palette__head` 隐藏；折叠会清空打开内容、展开恢复 rail；
  collapsed/openContent 在组件重挂载后保留于本会话（不写 storage/IPC/文档）。
- **Heads-up**：工具栏 10 项，新增“外观”按钮走通用 `MATERIALS` 准入/命令路径；定向
  按钮标题变为“标准视图”，带 `aria-haspopup="menu"` 和展开状态，点击/菜单行为与七
  标准视图不变；未伪造 Hide/Show/Scene/View Settings 行。
- **CommandManager**：页签右键菜单 visibility section 末尾新增“显示全部页签”；有隐藏
  页签时 enabled，点击清空隐藏集合并关闭菜单；隐藏最后可见页签仍被拒绝；大按钮开关
  单独保留。
- **文案**：图层/属性 39 个 key 改为用户语言，真实限制仍明确（例如当前环境不提供恢复
  掩码、暂不可用图层菜单、Quick Select 不支持拾取对象、当前设置来源与未显示分组）。

## 3. 主控验证

```text
(cd apps/desktop-ui && npm test)
  PASS: 5438 passed / 0 failed（含 tsc 多 tsconfig；第 10 轮 5418，本轮 +20）
(cd apps/desktop-ui && npm run build)
  PASS: EXIT 0
  dist/assets/index-DWN426xb.css 743.84 kB
  dist/assets/index-BKarm4ho.js 4,496.78 kB
python3 scripts/check-i18n.py       PASS: 10585 keys，2 catalogs
python3 scripts/check-file-size.py  PASS: 6779 code files，limit 1000
python3 scripts/check-file-naming.py PASS
cargo build -p app-linux --bin yacr --features tauri/custom-protocol --locked
  PASS: EXIT 0（Finished dev profile，11.64s）
```

## 4. 项目自带截图基础设施 + 真实宿主探针

采集：Weston headless 1600×1000 + lavapipe，`scripts/capture-full.sh --no-build --dwg
<fixture> --out <png> --at 16 --timeout 75`；交互 run 附加 `YACR_PROBE_CAD_SCRIPT_FILE`。
日志/脚本在 `docs/evidence/mechanical-ui-r11-2026-12-25/`。

- **Task Pane 文件信息 / Heads-up**（`mechanical-feature-history.ymodel`）：
  - Head-up 按钮 titles 10 项：`范围缩放/上一个视图/剖切平面/标准视图/视觉样式（VSCURRENT）/外观/环绕/平移/放大/缩小`；
    定向按钮 `aria-haspopup="menu"`、展开前 `aria-expanded=false`、点击后为 `true`；
    定向菜单七项 `俯视/仰视/前视/后视/左视/右视/等轴测`。
  - Task Pane 8 入口 titles 保持 + 折叠 toggle；点击“文件信息”后抽屉标题“文件信息”、
    `.fileinfo` 存在、内部 `.palette__head` 为 `display:none`，内容含真实
    `vulkan / llvmpipe / 文档… / 应用域 机械设计 / 实体数 5 / 导入次数 0 / 相机 —` 等。
- **CommandManager 显示全部页签**（同一 fixture）：
  - 隐藏前 tabs 7 项；隐藏“草图”后 6 项；菜单出现“显示全部页签”（enabled）；点击后
    恢复 7 项 `特征/草图/装配体/工程图/评估/视图/选项`。
- **截图产物**：
  - `docs/evidence/mechanical-ui-r11-2026-12-25/taskpane-fileinfo-headsup-full.png`
    （右侧停靠 Task Pane 文件信息内容 + Heads-up 定向菜单打开 + 10 项工具栏）
  - `docs/evidence/mechanical-ui-r11-2026-12-25/ribbon-show-all-tabs-full.png`
    （显示全部页签恢复后的 CommandManager 与机械工作区）
  - 日志/脚本 `capture-*.log`、`probe-*.js`

未能验证：真实 GPU/物理显示器、真实 OS 鼠标/键盘/焦点/IME、DPI/缩放、像素 diff、
Windows/macOS/Android/Web 运行时；TaskPane 状态 store 跨域真实重挂载仅单测覆盖；
“外观”按钮未真实点击 MATERIALS；定向菜单项未真实点击切换相机；TaskPane 文件信息
真实写入/滚动/关闭未测；`index-BKarm4ho` 等文件信息为本次软件渲染。

## 5. 与参考的剩余差距（下一轮候选）

1. Task Pane 停靠仍在最右预留导航带（约 65px），内容未贴窗口右缘；rail 30px 与官方
   26–31px 测量需统一；TaskPane 图标栏/抽屉和导航域切换 chip 的精确相对位置仍需真机。
2. Heads-up 仍缺官方 Hide/Show、Scene、View Settings 等无真实命令的组；Appearance 只接
   `MATERIALS` 真实命令，未做下拉面板。
3. 文案清理累计 56 个 key；同前缀仍有 6 个“本构建/this build”项和大量 `draw.*` 历史
   开发口吻，需继续分批治理。
4. TaskPane 文件信息/参数面板在停靠抽屉里的真实滚动、窄窗口和关闭时序未真机验收。
5. 仍无真实 GPU、真实 OS 输入、像素 diff 或其它平台运行时验收。
