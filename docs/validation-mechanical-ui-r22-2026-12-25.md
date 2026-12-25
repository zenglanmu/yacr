# 机械设计域 UI 复刻第 22 轮验收（2026-12-25）

本轮落地：帮助中心支持 F1 打开、Help 菜单增加“搜索命令”并修复菜单关闭后焦点回退；
帮助类别按显示文本合并（视图重复消除）；component/body 右键菜单增加真实“属性”入口。

**截图基础设施**：只用项目自带 `scripts/capture-full.sh`（`cad_capture_full`：CAD readback +
WebKitGTK snapshot），**没有使用系统截图工具**。运行在 headless Weston 1600×1000 +
lavapipe（软件 Vulkan）下，内容区 1600×931；交互由真实宿主页面内合成 DOM 事件/
`YACR_PROBE_CAD_SCRIPT_FILE` 驱动，不是 OS 键鼠。截图为软件渲染证据，不是真实 GPU/
物理显示器验收；其它平台运行时 **NOT VERIFIED**。

## 1. 合入提交

| 提交 | 内容 |
|---|---|
| `b91f69125` | component/body 行右键菜单新增第 4 项“属性”：`mechanical.row_menu.properties`、key `properties.panel`、icon properties、command null、enabled true；`MechanicalTree` 的 `runRowMenu` 命中后关闭菜单并 `shell.runAction(SHELL_ACTIONS.properties)`，不走 `runCommand`/不新增 IPC；前 3 项外观/隐藏/缩放保持 |
| `d97e9b818` | Help 菜单新增“搜索命令”（复用 `SHELL_ACTIONS.conceptSearch` 聚焦 InfoCenter，不打开帮助中心），顺序 搜索命令→帮助中心→关于；Help Center 增加 F1（机械域桌面、非 viewer/mobile、文本输入/弹窗/模态/修饰键不触发；已开时消费 F1 保持打开；离域不监听、清理 listener）；类别按显示文本合并（视图重复消除；过滤匹配全部同显示名 category key）；帮助目录真实行 151（新增搜索命令 action，非伪造） |
| `6f190b9db` | 修复 Help > 搜索命令焦点：`conceptSearch` 分支立即聚焦 + `setTimeout(0)` 延迟再次 `focusInfoCenterSearch()`，避免 `RibbonMenuBar` 关闭菜单把焦点还给触发按钮；保留 action/命令语义 |
| 本轮验证 | 本文件与 `docs/evidence/mechanical-ui-r22-2026-12-25/` |

## 2. 本轮界面与行为变化

- **帮助中心/F1**：机械域按 F1 打开/拉前帮助中心；搜索框/弹窗/模态/IME/带修饰键不抢键；
  帮助中心已开时 F1 不关闭、不重开；非机械/viewer/mobile 不安装监听；焦点/关闭逻辑保持。
  类别按钮按显示文本合并，原“视图”重复项只显示一个（过滤同时命中 ribbon/menu 来源）。
- **Help 菜单**：现在为 搜索命令 / 帮助中心 / 关于；搜索命令运行 existing InfoCenter
  focus action，菜单关闭后焦点仍落在 `infocenter-search-input`（真实宿主验证）。
- **component/body 右键**：菜单 4 项：外观/隐藏对象/对象缩放/属性；属性项为 chrome
  action（不发送 CAD 命令），恒启用；其余 3 项 enabled 由 `canCommand`；菜单互斥/
  选择/工具栏隐藏保持。

## 3. 主控验证

```text
(cd apps/desktop-ui && npm test)
  PASS: 5631 passed / 0 failed（含 tsc 多 tsconfig；第 21 轮 5628，本轮 +3）
(cd apps/desktop-ui && npm run build)
  PASS: EXIT 0
  dist/assets/index-D81KJiv8.css 761.64 kB
  dist/assets/index-CZQkpiKL.js 4,496.34 kB
python3 scripts/check-i18n.py       PASS: 10608 keys，2 catalogs
python3 scripts/check-file-size.py  PASS: 6838 code files，limit 1000
python3 scripts/check-file-naming.py PASS
cargo build -p app-linux --bin yacr --features tauri/custom-protocol --locked
  PASS: EXIT 0（Finished dev profile，10.93s）
```

## 4. 项目自带截图基础设施 + 真实宿主探针

采集：Weston headless 1600×1000 + lavapipe，`scripts/capture-full.sh --no-build --dwg
<fixture> --out <png> --at 16 --timeout 75`；交互 run 附加 `YACR_PROBE_CAD_SCRIPT_FILE`。
日志/脚本在 `docs/evidence/mechanical-ui-r22-2026-12-25/`。

- **F1 帮助中心**：
  - `F1` 派发到 body 后 `.sw-help-center` 打开；类别 11 项（视图去重后）、真实条目 **151**；
    关闭按钮关闭；`f1Dialog=true`、`dialogClosed=true`。
- **Help 菜单搜索命令 + 焦点修复**：
  - Help 菜单 3 项 `搜索命令/帮助中心/关于`；点击搜索后
    `document.activeElement.id = "infocenter-search-input"`（修复前为空）。
- **component/body 右键**：
  - body 行菜单 4 项全部带图标：`外观 / 隐藏对象 / 对象缩放 / 属性`。
- **截图产物**：
  - `docs/evidence/mechanical-ui-r22-2026-12-25/help-f1-search-row-properties-full.png`
    （body 行 4 项右键菜单 + 选择工具栏/工作区；帮助中心另在日志/前轮截图）
  - 日志/脚本 `capture-help-f1-rowmenu.log`、`probe-help-f1-rowmenu.js`

未能验证：真实 GPU/物理显示器、真实 OS 鼠标/键盘/焦点/IME、DPI/缩放、像素 diff、
Windows/macOS/Android/Web 运行时；F1 真实物理键/文本输入/IME/弹窗门禁仅单测/源码；
帮助中心搜索命令的 InfoCenter 下拉/键盘路径未测；row-menu 属性点击真实打开面板未测
（只验证菜单项与源码 runAction）；component 行无当前 fixture；help center Run 真实执行
未在本轮重复测。

## 5. 与参考的剩余差距（下一轮候选）

1. 帮助中心只有真实命令/动作参考（151 条），无官方帮助主题/教程/文档；类别合并仅按
   显示文本处理，未做统一的官方分类模型；搜索/命令行为未做 F1 上下文主题定位。
2. row-menu 属性项按任务约定恒启用，Web/palettesAvailable=false 载体上仍显示可点；
   后续应按真实载体条件禁用；component 右键未在真实 assembly fixture 验收。
3. TaskPane/CommandManager/上下文工具栏等仍无官方完整 Toolbars/Commands 自定义；
   E1 下拉/快速配置/配合选项仍未实现。
4. 仍无真实 GPU、真实 OS 输入、像素 diff 或其它平台运行时验收。
