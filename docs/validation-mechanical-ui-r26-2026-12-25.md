# 机械设计域 UI 复刻第 26 轮验收（2026-12-25）

本轮落地：机械 View 菜单与 Heads-up 视图设置菜单显示真实勾选状态（网格/左侧面板/
CommandManager/任务窗格，UCS 图标）；Help Center hint 回退从 `draw.kind.*` 扩展到任意
labelKey 的 `.hint` 候选（真实 catalog 存在才显示）。

**截图基础设施**：只用项目自带 `scripts/capture-full.sh`（`cad_capture_full`：CAD readback +
WebKitGTK snapshot），**没有使用系统截图工具**。运行在 headless Weston 1600×1000 +
lavapipe（软件 Vulkan）下，内容区 1600×931；交互由真实宿主页面内合成 DOM 事件/
`YACR_PROBE_CAD_SCRIPT_FILE` 驱动，不是 OS 键鼠。截图为软件渲染证据，不是真实 GPU/
物理显示器验收；其它平台运行时 **NOT VERIFIED**。

## 1. 合入提交

| 提交 | 内容 |
|---|---|
| `48d96eecc` | 勾选状态：`mechanicalMenuChecked(item, status?)` 新增 `mechanical.menu.grid`（`status.gridEnabled`）与 `mechanical.menu.tray`（`!trayHidden()`）；DomainMenuBar 机械 resolver 传 `shell.status`；`headsupViewSettingsMenu(availability, status?)` 为网格/UCS 图标写 checked（`gridEnabled` / `ucsIconVisible(status)`），未知则 undefined；HeadsUpToolbar 传 status；共享 ContextMenu 不改；无新命令/IPC/存储/i18n |
| `ef2bbcb32` | Help Center hint 通用回退：无 `item.hintKey` 时任意 `labelKey + '.hint'` 候选（`.hint` 尾缀不重复），由 `mechanicalHelpHintText` 只在 `t(key) !== key` 时返回文本；真实 catalog 下可见 hint 33 显式 + 8 候选 = **41** 条；151 条/去重/类别/search/首项策略不变，无新增 i18n key |
| 本轮验证 | 本文件与 `docs/evidence/mechanical-ui-r26-2026-12-25/` |

## 2. 本轮界面与行为变化

- **View 菜单勾选**：`显示` 子菜单里 `网格`、`显示/隐藏面板`、`显示/隐藏 CommandManager`、
  `显示/隐藏任务窗格` 均为 `menuitemcheckbox`，checked 来自真实 `gridEnabled` /
  `trayHidden()` / ribbon display / Task Pane store；真实宿主初始 `网格=false`，
  `面板=true`，`CommandManager=true`，`任务窗格=true`。
- **Heads-up 视图设置勾选**：网格和 UCS 图标两行按 `cad_status` 显示 checked（初始均为
  false）；disabled 仍由 `canCommand` 独立控制。
- **Help Center hints**：搜索“测量”行 `测量几何` 显示真实提示
  “选择选项：DISTANCE / ANGLE / AREA / POLYLINE 复用现有测量工具，RADIUS 报告所选圆弧或圆的半径；
  VOLUME 暂不支持，选择它会被拒绝。”；通用候选仅对 catalog 实际存在的 key 显示，
  缺失候选隐藏。

## 3. 主控验证

```text
(cd apps/desktop-ui && npm test)
  PASS: 5686 passed / 0 failed（含 tsc 多 tsconfig；第 25 轮 5681，本轮 +5）
(cd apps/desktop-ui && npm run build)
  PASS: EXIT 0
  dist/assets/index-D2gdAtI_.css 763.62 kB
  dist/assets/index-BMqyEH0B.js 4,501.11 kB
python3 scripts/check-i18n.py       PASS: 10610 keys，2 catalogs
python3 scripts/check-file-size.py  PASS: 6853 code files，limit 1000
python3 scripts/check-file-naming.py PASS
cargo build -p app-linux --bin yacr --features tauri/custom-protocol --locked
  PASS: EXIT 0（Finished dev profile，10.85s）
```

## 4. 项目自带截图基础设施 + 真实宿主探针

采集：Weston headless 1600×1000 + lavapipe，`scripts/capture-full.sh --no-build --dwg
<fixture> --out <png> --at 16/18 --timeout 75/80`；交互 run 附加 `YACR_PROBE_CAD_SCRIPT_FILE`。
日志/脚本在 `docs/evidence/mechanical-ui-r26-2026-12-25/`。

- **View 菜单 checked**：
  - `网格 role=menuitemcheckbox checked=false`；`显示/隐藏面板=true`；
    `显示/隐藏 CommandManager=true`；`显示/隐藏任务窗格=true`。
- **视图设置 checked**：
  - Heads-up 视图设置菜单两行 `网格 checked=false`、`UCS 图标（UCSICON） checked=false`
    （role=menuitemcheckbox）；实际显示状态以 cad_status 为准。
- **Help hint**：
  - F1 搜索“测量”得到行 `测量几何` 与上述真实 hint；通用回退候选覆盖 MEASUREGEOM
    （`measure.kind.measuregeom.hint`）以及 VIEWBACK 等真实存在 key。
- **截图产物**：
  - `docs/evidence/mechanical-ui-r26-2026-12-25/view-menu-checkmarks-full.png`
    （View > 显示子菜单中的真实 checkmark）
  - `docs/evidence/mechanical-ui-r26-2026-12-25/help-hint-measure-full.png`
    （帮助中心“测量几何”真实 hint）
  - 日志/脚本 `capture-*.log`、`probe-*.js`

未能验证：真实 GPU/物理显示器、真实 OS 鼠标/键盘/焦点/IME、DPI/缩放、像素 diff、
Windows/macOS/Android/Web 运行时；菜单打开期间 grid/tray store 变化的热刷新未在真实宿主
逐帧测（只验证初始状态 + 单测）；点击网格/UCS 后勾选翻转与视觉显示未测；Help hint
截断/长词换行/真实焦点未逐项测；41 条可见 hint 未逐条真实浏览器验收。

## 5. 与参考的剩余差距（下一轮候选）

1. 勾选只覆盖 grid/tray/CommandManager/Task Pane 与视图设置的 grid/UCS；其它 toggle
   行/显示设置未逐一接入。
2. Help Center 可见 hint 41/151；其余条目没有符合 `labelKey + '.hint'` 的真实 key，
   不伪造；未做上下文帮助主题/教程。
3. DisplayManager（外观+场景）与 Heads-up Scene 已接线，但场景命令真实往返/窄托盘/
   深色主题仍未完整验收。
4. 仍无真实 GPU、真实 OS 输入、像素 diff 或其它平台运行时验收。
