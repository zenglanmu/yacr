# 机械设计域 UI 复刻第 42 轮验收（2026-12-25）

本轮落地：机械 DisplayManager 新增“阴影/雾”两页（复用现有 DisplayBody 面板与真实
SHADOWS/FOG 命令）；Help Center 纳入 Simplified CommandManager 的真实 SKETCH 命令
（normal ribbon 优先去重，新增 1 条真实条目）。

**截图基础设施**：只用项目自带 `scripts/capture-full.sh`（`cad_capture_full`：CAD readback +
WebKitGTK snapshot），**没有使用系统截图工具**。运行在 headless Weston 1600×1000 +
lavapipe（软件 Vulkan）下，内容区 1600×931；交互由真实宿主页面内合成 DOM 事件/
`YACR_PROBE_CAD_SCRIPT_FILE` 驱动，不是 OS 键鼠。截图为软件渲染证据，不是真实 GPU/
物理显示器验收；其它平台运行时 **NOT VERIFIED**。

## 1. 合入提交

| 提交 | 内容 |
|---|---|
| `f8f990c49` | DisplayManager Shadow/Fog：`DisplayManagerTab` 增加 shadows/fog（页签顺序 appearance/scenes/shadows/fog，label 复用 `concept.panel.shadows`/`concept.panel.fog`）；`MechanicalDisplayManager` 复用 `DisplayBody part="shadows"/"fog"` 并以 concept-tray 祖先包装；`SHADOWS`/`FOG` 加入 `MECHANICAL_COMMANDS`（concept 保留；其它域仍拒绝）；机械域 CSS 四页签/滚动/宽度适配；无新命令（既有命令）/IPC/i18n key |
| `a30066800` | Help Center 纳入 Simplified CommandManager 命令：`mechanical-help.ts` 额外遍历 `MECHANICAL_SIMPLIFIED_RIBBON_TABS`，normal ribbon/menu 先、simplified 后，按 dispatch token 去重；新增真实 `SKETCH`（id `mechanical.basic.sketch`，category `mechanical.tab.basic_modeling_tools`，hintKey 候选 `draw.kind.sketch.hint` 缺 catalog 故不显示）；真实条目 153→154，候选 120→121，隐藏候选 112→113；无新命令/IPC/storage/i18n |
| `f21bbaa75` | 主控同步 plugin ai-agent 命令所有权镜像（子模块 commit `8adc046`，已推送）：mechanical 加 SHADOWS/FOG，与当前 host domain 表一致 |
| 本轮验证 | 本文件与 `docs/evidence/mechanical-ui-r42-2026-12-25/` |

## 2. 本轮界面与行为变化

- **DisplayManager Shadows/Fog**：左侧“显示管理器”页签变为
  `外观 / 场景 / 阴影 / 雾`；阴影页显示真实太阳光/阴影/太阳角度/时间与光照/亮部暗部
  等既有 DisplayBody 控件；雾页显示真实显示雾/距离区间/颜色等控件；复用既有
  concept-displaypanels 样式但只在机械域作用域内；`SHADOWS`/`FOG` 现为机械+concept
  双域准入，其它域拒绝；plugin mirror 同步。
- **Help Center**：SKETCH 真实命令来自简化 Basic Modeling Tools tab，normal ribbon 中已有
  的 LINE/RECTANG/CIRCLE/POLYGON/ARC 仍保留原 occurrence（normal 优先）；搜索 `SKETCH`
  命中 `草图（SKETCH）` 与既有 `3D 镜像`（hint 文本匹配），Help 条目 154 条。

## 3. 主控验证

```text
(cd apps/desktop-ui && npm test)
  PASS: 5966 passed / 0 failed（含 tsc 多 tsconfig；第 41 轮 5962，本轮 +4）
(cd apps/desktop-ui && npm run build)
  PASS: EXIT 0
  dist/assets/index-DrLuZOs3.css 779.36 kB
  dist/assets/index-vrWFkxzB.js 4,545.91 kB
python3 scripts/check-i18n.py       PASS: 10623 keys，2 catalogs
python3 scripts/check-file-size.py  PASS: 6928 code files，limit 1000
python3 scripts/check-file-naming.py PASS
cargo build -p app-linux --bin yacr --features tauri/custom-protocol --locked
  PASS: EXIT 0（Finished dev profile，11.26s）
```

## 4. 项目自带截图基础设施 + 真实宿主探针

采集：Weston headless 1600×1000 + lavapipe，`scripts/capture-full.sh --no-build --dwg
<fixture> --out <png> --at 16/18 --timeout 75/80`；交互 run 附加
`YACR_PROBE_CAD_SCRIPT_FILE`。日志/脚本在 `docs/evidence/mechanical-ui-r42-2026-12-25/`。

- **DisplayManager**：
  - display tabs=`外观, 场景, 阴影, 雾`；阴影页 `.concept-displaypanels` 存在，文本含
    “太阳光决定表面的明暗…太阳角度/方位角/高度角/时间与光照…”；雾页存在，文本含
    “雾在距相机的起始距离与结束距离之间…距离/起始距离/结束距离/颜色…”。
- **Help Center**：
  - F1 搜索 `SKETCH` 返回 2 行：`3D 镜像`、`草图（SKETCH）`；可见 SKETCH 条目为
    Simplified Basic 新增真实项。
- **截图产物**：
  - `displaymanager-shadows-full.png`（显示管理器 阴影页）
  - `help-sketch-search-full.png`（Help 搜索 SKETCH）
  - 日志/脚本 `capture-*.log`、`probe-*.js`

未能验证：真实 GPU/物理显示器、真实 OS 鼠标/键盘/焦点/IME、DPI/缩放、像素 diff、
Windows/macOS/Android/Web 运行时；SHADOWS/FOG 真实命令执行/修改参数未在真实宿主点击
验证；DisplayBody 复用后的滚动/窄托盘/深色主题未逐项测；Help SKETCH 的 Run 真实执行
未点；SKETCH 无真实 hint（缺 catalog）因此不显示提示；plugin mirror 更新已提交/推送，
但其它域/跨平台运行时未测。

## 5. 与参考的剩余差距（下一轮候选）

1. DisplayManager Shadows/Fog 是额外功能（复用 concept DisplayBody），官方 DisplayManager
   的 Decals/Cameras/Lights 等仍无真实数据；SHADOWS/FOG 真实执行未在宿主点验。
2. Help Center 154 条真实命令；SKETCH 是简化 Basic 的真实新条目，但 hint 缺 catalog；
   官方无简化 Help 的独立条目/主题。
3. Simplified Interface 仍缺官方 3DEXPERIENCE/Design Library 两个真实 Task Pane 内容页、
   Basic Assembly/Drawing Tools、View > Workspace 层级入口。
4. 仍无真实 GPU、真实 OS 输入、像素 diff 或其它平台运行时验收。
