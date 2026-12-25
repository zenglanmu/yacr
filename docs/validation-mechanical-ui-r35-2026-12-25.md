# 机械设计域 UI 复刻第 35 轮验收（2026-12-25）

本轮落地：Manager Pane 4 个主管理器页签支持拖动重排并持久化顺序（v2 schema，与自定义
显隐一致）；Task Pane 抽屉标题栏增加固定/取消固定按钮（与 rail pin 共用 store）。

**截图基础设施**：只用项目自带 `scripts/capture-full.sh`（`cad_capture_full`：CAD readback +
WebKitGTK snapshot），**没有使用系统截图工具**。运行在 headless Weston 1600×1000 +
lavapipe（软件 Vulkan）下，内容区 1600×931；交互由真实宿主页面内合成 DOM 事件/
`YACR_PROBE_CAD_SCRIPT_FILE` 驱动，不是 OS 键鼠。截图为软件渲染证据，不是真实 GPU/
物理显示器验收；其它平台运行时 **NOT VERIFIED**。

## 1. 合入提交

| 提交 | 内容 |
|---|---|
| `49d2a1971` | Manager Pane 拖动重排：`manager-tabs-store` key `yacr.mechanical.managerPaneTabs` 升 v2 `{version:2,hidden,order}`（兼容 v1 hidden-only；order 只含 4 个真实 primary；未知/重复/缺失/坏 order 过滤/补齐/回退；至少一可见、隐藏 active 按 order 切首可见、secondary 不抢占保持）；新增 `managerTabOrderSnapshot`/`moveManagerTab`；`manager-tabs.ts` 新增 ordered visible helper；DomainTray 按 order+hidden 渲染，4 个 primary 页签 draggable/drag 事件/上下半区/末项、drag 不切 active、尾随 click 抑制；弹窗按 order 列出；新 CSS 机械域拖拽态；无新命令/IPC/i18n |
| `c3a66094d` | Task Pane 标题栏 pin：`.sw-taskpane__drawer-head` 标题与关闭之间新增 `.sw-taskpane__drawer-pin`（icon pin、aria-pressed、现有 pin/unpin key、onClick toggle）；仅在 drawer 打开时渲染；与 rail pin 同一 store；CSS 22×22/focus/pressed；不新命令/IPC/storage/i18n/store |
| `a538dfbe1` | 修正旧 tray resize 源测试：`getBoundingClientRect` 禁令只作用于 resize handler 切片；保留 window-level pointer listener 禁止全文件、`clientToLocal`/`devicePixelRatio` 禁止及 manager drag midpoint 断言 |
| 本轮验证 | 本文件与 `docs/evidence/mechanical-ui-r35-2026-12-25/` |

## 2. 本轮界面与行为变化

- **Manager Pane 重排**：原顺序 `FeatureManager, PropertyManager, ConfigurationManager,
  显示管理器`；把 `显示管理器` 拖到 `FeatureManager` 之前后变为
  `显示管理器, FeatureManager, PropertyManager, ConfigurationManager`；目标 class 含
  `is-active is-drop-before`；active 仍为 `FeatureManager`（拖动不切 active）；localStorage
  写 v2 order；drag 尾随 click 抑制；secondary/More/右键自定义/宽度/DisplayManager 保持。
- **Task Pane 标题栏 pin**：打开“属性”抽屉后 `.sw-taskpane__drawer-pin` 存在；
  aria-pressed true→false；点击后 rail pin 也同步为 false；与 rail pin 共用同一 store；
  关闭/折叠时 drawer pin 不渲染、pin 状态保留。

## 3. 主控验证

```text
(cd apps/desktop-ui && npm test)
  PASS: 5876 passed / 0 failed（含 tsc 多 tsconfig；第 34 轮 5859，本轮 +17）
(cd apps/desktop-ui && npm run build)
  PASS: EXIT 0
  dist/assets/index-C0OSm_Ir.css 776.69 kB
  dist/assets/index-BDsOdrNj.js 4,532.16 kB
python3 scripts/check-i18n.py       PASS: 10620 keys，2 catalogs
python3 scripts/check-file-size.py  PASS: 6900 code files，limit 1000
python3 scripts/check-file-naming.py PASS
cargo build -p app-linux --bin yacr --features tauri/custom-protocol --locked
  PASS: EXIT 0（Finished dev profile，11.02s）
```

## 4. 项目自带截图基础设施 + 真实宿主探针

采集：Weston headless 1600×1000 + lavapipe，`scripts/capture-full.sh --no-build --dwg
<fixture> --out <png> --at 18 --timeout 80`；交互 run 附加 `YACR_PROBE_CAD_SCRIPT_FILE`。
日志/脚本在 `docs/evidence/mechanical-ui-r35-2026-12-25/`。

- **Manager 重排**：
  - before=`FeatureManager/PropertyManager/ConfigurationManager/显示管理器`；
    drag 显示管理器→FeatureManager 上半区后 after=`显示管理器/FeatureManager/
    PropertyManager/ConfigurationManager`；active=`FeatureManager`；target class
    `sw-tray__tab is-active is-drop-before`；存储 v2 order 正确。
- **标题栏 pin**：
  - 打开属性抽屉后 drawerPin=true，aria true→false；railPinAfter=false。
- **截图产物**：
  - `docs/evidence/mechanical-ui-r35-2026-12-25/manager-drag-titlebar-pin-full.png`
    （重排后的管理器页签 + 属性抽屉）
  - 日志/脚本 `capture-*.log`、`probe-*.js`

未能验证：真实 GPU/物理显示器、真实 OS 鼠标/键盘/焦点/IME、DPI/缩放、像素 diff、
Windows/macOS/Android/Web 运行时；Manager 拖动为合成 HTML5 DragEvent（无真实指针手势）；
重启后 `managerPaneTabs` 顺序未在真实宿主做两次启动验证（写存储/单测已覆盖）；
标题栏 pin 与 close 的像素对齐/焦点/Tab 顺序/窄窗口未逐项测；Manager 拖动重排属于本
项目额外一致性功能（参考仅明确 Manager Pane 显隐/自定义，不把它写成官方拖动）。

## 5. 与参考的剩余差距（下一轮候选）

1. Task Pane 浮动、拖动标题栏、未停靠再停靠仍未实现；pin 自动折叠新文档真实时序未测。
2. Manager Pane 拖动重排为额外功能；无 Default 页签；Manager Pane 仍只有 4 个真实管理器
   （无 DimXpertManager）。
3. Heads-up 仍无 drag in/out（外拖隐藏/内拖显示）；目前是拖动重排 + 自定义显隐弹窗。
4. 仍无真实 GPU、真实 OS 输入、像素 diff 或其它平台运行时验收。
