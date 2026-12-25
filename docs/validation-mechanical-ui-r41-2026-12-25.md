# 机械设计域 UI 复刻第 41 轮验收（2026-12-25）

本轮落地：Simplified Interface 的 CommandManager 子集：机械域简化态显示 4 个真实页签
`基本建模工具 / 特征 / 草图 / 评估`，首个“基本建模工具”含 6 个大按钮带文字（草图、
直线、矩形、圆、正多边形、圆弧）；切换简化/普通时 Band 重挂载回首个 non-accent 页签。

**截图基础设施**：只用项目自带 `scripts/capture-full.sh`（`cad_capture_full`：CAD readback +
WebKitGTK snapshot），**没有使用系统截图工具**。运行在 headless Weston 1600×1000 +
lavapipe（软件 Vulkan）下，内容区 1600×931；交互由真实宿主页面内合成 DOM 事件/
`YACR_PROBE_CAD_SCRIPT_FILE` 驱动，不是 OS 键鼠。截图为软件渲染证据，不是真实 GPU/
物理显示器验收；其它平台运行时 **NOT VERIFIED**。

## 1. 合入提交

| 提交 | 内容 |
|---|---|
| `5e7abc7d5` | Simplified CommandManager：`mechanical/ribbon.ts` 新增 `MECHANICAL_SIMPLIFIED_RIBBON_TABS`（4 tab：Basic Modeling Tools/Features/Sketch/Evaluate；Basic 6 个 large 真实命令 SKETCH/LINE/RECTANG/CIRCLE/POLYGON/ARC，全部复用现有 draw.kind 命令/label/icon）；`domains/chrome.tsx` 机械域且 simplified store=true 时传给同一个 `DomainRibbonBand`（still tabsPosition below）；simplified off/其它域保持原 layout.ribbon；新增 1 个双语 tab key `mechanical.tab.basic_modeling_tools`；Help Center 仍来自 normal ribbon，不新增条目；无新 CAD 命令/IPC/storage/i18n（除 tab key） |
| `c5ca04e4c` | 切换简化/普通时给机械 `DomainRibbonBand` 稳定 key（`mechanical-simplified-band` / `mechanical-band`），使 band 重挂载并按首个 non-accent 自动回到 Basic Modeling Tools / 普通 Features；其它域 key 稳定 |
| `bcb8fe9d5` | 修正简化 CommandManager 测试：`ribbon.ts` 注释中的 `ribbon-display-store` 词不当作实际引用（扫描前 strip 注释），保留不导入 display store 的真实约束 |
| 本轮验证 | 本文件与 `docs/evidence/mechanical-ui-r41-2026-12-25/` |

## 2. 本轮界面与行为变化

- **简化 CommandManager**：普通态 tabs=`特征, 草图, 装配体, 工程图, 评估, 视图, 选项`（特征 active）；
  切换简化后 tabs=`基本建模工具, 特征, 草图, 评估`，`基本建模工具` active；
  面板 6 个大按钮：`草图（SKETCH）、直线、矩形、圆、正多边形、圆弧`；再次关闭简化
  恢复普通 7 tab，`特征` active。
- **真实复用**：Basic 的 6 项均为真实 catalog 命令/label/icon，无 pending、无 action、
  无 variants；Features/Sketch/Evaluate 复用原 tab 对象；不改原 7 tab 数据/顺序。
- **官方名称差异（不伪造）**：参考 “Corner Rectangle” 复用现有 `draw.kind.rectang`
  （zh 矩形 / en Rectangle），参考 “Centerpoint Arc” 复用 `draw.kind.arc`
  （zh 圆弧 / en Arc）；未新造文案/命令。

## 3. 主控验证

```text
(cd apps/desktop-ui && npm test)
  PASS: 5962 passed / 0 failed（含 tsc 多 tsconfig；第 40 轮 5955，本轮 +7）
(cd apps/desktop-ui && npm run build)
  PASS: EXIT 0
  dist/assets/index-CsMvXshg.css 779.13 kB
  dist/assets/index-05a6-Fu7.js 4,545.56 kB
python3 scripts/check-i18n.py       PASS: 10623 keys，2 catalogs
python3 scripts/check-file-size.py  PASS: 6925 code files，limit 1000
python3 scripts/check-file-naming.py PASS
cargo build -p app-linux --bin yacr --features tauri/custom-protocol --locked
  PASS: EXIT 0（Finished dev profile，11.75s）
```

## 4. 项目自带截图基础设施 + 真实宿主探针

采集：Weston headless 1600×1000 + lavapipe，`scripts/capture-full.sh --no-build --dwg
<fixture> --out <png> --at 16 --timeout 75`；交互 run 附加 `YACR_PROBE_CAD_SCRIPT_FILE`。
日志/脚本在 `docs/evidence/mechanical-ui-r41-2026-12-25/`。

- **简化 CommandManager**：
  - 普通 tabs 7 项（特征 active）；切换简化后 tabs=`基本建模工具/特征/草图/评估`，
    basic active，6 个按钮真实标题；关闭简化恢复普通 7 tab/特征 active。
  - 截图 `simplified-commandmanager-full.png`（4 简化页签 + 6 大按钮）。
- **截图产物/日志**：
  - `simplified-commandmanager-full.png`、`capture-*.log`、`probe-*.js`

未能验证：真实 GPU/物理显示器、真实 OS 鼠标/键盘/焦点/IME、DPI/缩放、像素 diff、
Windows/macOS/Android/Web 运行时；简化 CommandManager 只在真实宿主验证 default 6 按钮
与 4 tabs，未逐个点按钮执行；官方按零件/装配体/工程图切换 Basic Modeling/Assembly/
Drawing Tools 未实现；官方标题差异（Corner Rectangle/Centerpoint Arc）未新增文案；
Help Center 不包含简化 Basic 的新 SKETCH 条目（保持 normal ribbon 153 条）。

## 5. 与参考的剩余差距（下一轮候选）

1. Simplified CommandManager 仅实现 Basic Modeling Tools + 复用 Features/Sketch/Evaluate；
   官方 Basic Assembly Tools/Basic Drawing Tools 及按文档类型切换未做。
2. 参考 “Corner Rectangle”“Centerpoint Arc” 与现有 label（Rectangle/Arc）未完全一致，
   未新造文案；Help Center 仍不列简化 Basic 的 SKETCH 条目。
3. Simplified Interface 的官方 3DEXPERIENCE/Design Library 简化 Task Pane 页、View >
   Workspace 层级入口未实现；Task Pane simplified 仅 2 个真实入口。
4. 仍无真实 GPU、真实 OS 输入、像素 diff 或其它平台运行时验收。
