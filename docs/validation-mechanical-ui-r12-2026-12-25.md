# 机械设计域 UI 复刻第 12 轮验收（2026-12-25）

本轮落地：Task Pane 停靠几何按官方内容图继续对齐（rail 26px、drawer 350px、内容贴
窗口右缘、顶部 chrome 条避让 DomainSwitcher）；Heads-up 增加真实 Hide/Show（隐藏对象/
显示对象）组；设计树特征图标增加颜色语义分级；继续清理 drawing/selection_filter/
layout/图层与属性遗留文案共 35 个 key。

**截图基础设施**：只用项目自带 `scripts/capture-full.sh`（`cad_capture_full`：CAD readback +
WebKitGTK snapshot），**没有使用系统截图工具**。运行在 headless Weston 1600×1000 +
lavapipe（软件 Vulkan）下，内容区 1600×931；交互由真实宿主页面内合成 DOM 事件/
`YACR_PROBE_CAD_SCRIPT_FILE` 驱动，不是 OS 键鼠。截图为软件渲染证据，不是真实 GPU/
物理显示器验收；其它平台运行时 **NOT VERIFIED**。

## 1. 合入提交

| 提交 | 内容 |
|---|---|
| `a7018e61b` | Task Pane 几何对齐：rail 30→26px、按钮 28→24px、图标 20→18px；drawer 保持 350px；删除整条 `--navrail-w+8px` 右预留，改为 dock `padding-top:52px` + `--mech-band` 顶部 chrome 条避让 DomainSwitcher；drawer 直接贴窗口右缘；画布缩 376px、ViewCube 左移 |
| `5d22fd5a1` | Heads-up：新增 `hideShow` 组（orientation 与 appearance 之间），隐藏对象 `HIDEOBJECTS`（eyeOff）与显示对象 `SHOWOBJECTS`（eye）走通用准入；新增 `draw.kind.showobjects` 中英 key；共 12 项；Scene/View Settings 仍缺真实命令不伪造 |
| `6c4b9b437` | 文案清理 35 key：layers 4 / properties 2 / drawing 9 / selection_filter 10 / layout 10，双目录同步去掉开发词，保留 LINE-only、只读汇总、命名过滤器、FILTER 语法、坐标参数、布局菜单等真实边界 |
| `6ddd1bb0b` | 设计树特征图标色彩分级：`tree-feature-tone.ts` 纯 helper（sketch/add/remove/modify/pattern/reference/neutral），feature 行 Icon 带 `sw-tree__feature-icon--<tone>`，CSS 只在机械域作用域设色（add 绿/remove 橙红/modify 紫/pattern 青等）；交互/回滚/筛选/选择不变 |
| 本轮验证 | 本文件与 `docs/evidence/mechanical-ui-r12-2026-12-25/` |

## 2. 本轮界面与行为变化

- **Task Pane 停靠**：`.sw-taskpane-dock` 顶部 52px 为 chrome 条（DomainSwitcher 位于其
  上，不压 rail/drawer）；rail 26px 在左、drawer 350px 在右并贴窗口右缘；内容打开时
  画布缩窄 350px、ViewCube 左移；折叠仍只留 24px rail；8 入口/文件信息/参数/折叠/store
  语义不变；不再有 65px 右侧导航带。
- **Heads-up Hide/Show**：工具栏 12 项；新增隐藏对象/显示对象按钮，无选择时
  HIDEOBJECTS 禁用、选中后可用；SHOWOBJECTS 独立可用；Appearance、定向菜单、导航
  按钮保持；未新增命令/IPC/存储。
- **设计树图标**：真实特征按语义着色：拉伸绿、差集橙红、抽壳紫等；抑制/回滚/选中
  行状态仍叠加显示；其它行图标/交互不变。
- **用户文案**：drawing/selection_filter/layout 及图层/属性遗留项 35 key 改为用户语言；
  仍明确表示不可用的功能（智能尺寸仅 LINE、布局菜单暂不可用、命名过滤器不提供、
  坐标参数不支持等）。

## 3. 主控验证

```text
(cd apps/desktop-ui && npm test)
  PASS: 5455 passed / 0 failed（含 tsc 多 tsconfig；第 11 轮 5438，本轮 +17）
(cd apps/desktop-ui && npm run build)
  PASS: EXIT 0
  dist/assets/index-BCIeGJbF.css 744.72 kB
  dist/assets/index-BMawvdkR.js 4,497.10 kB
python3 scripts/check-i18n.py       PASS: 10586 keys，2 catalogs
python3 scripts/check-file-size.py  PASS: 6784 code files，limit 1000
python3 scripts/check-file-naming.py PASS
cargo build -p app-linux --bin yacr --features tauri/custom-protocol --locked
  PASS: EXIT 0（Finished dev profile，11.66s）
```

## 4. 项目自带截图基础设施 + 真实宿主探针

采集：Weston headless 1600×1000 + lavapipe，`scripts/capture-full.sh --no-build --dwg
<fixture> --out <png> --at 16 --timeout 75`；交互 run 附加 `YACR_PROBE_CAD_SCRIPT_FILE`。
日志/脚本在 `docs/evidence/mechanical-ui-r12-2026-12-25/`。

- **Task Pane 停靠几何**（`mechanical-feature-history.ymodel`）：
  - 打开前：`canvas {x:286,w:1287,right:1573}`、`rail {x:1574,w:26}`、`dock {x:1573,w:27}`、
    `navdock {x:1548,y:217,w:44,h:42,bottom:259}`；
  - 点“视图调色板”后：`canvas {x:286,w:937,right:1223}`（缩 350）、`rail {x:1224,w:26}`、
    `drawer {x:1250,w:350,right:1600}`（贴右缘）、`dock {x:1223,w:377}`、
    `viewcube {x:1025,w:128}`；
  - `railLeftOfDrawer=true`、`navdockOverlapsDrawer=false`、`navdockOverlapsRail=false`、
    `drawerOverlapsViewCube=false`；rail/drawer 从 y=261 开始（workspace y=209 + 52 顶部条）。
- **设计树图标**：feature 行 Icon class/color：
  - `拉伸` → `sw-tree__feature-icon--add`，`rgb(15, 98, 56)`；
  - `差集` → `--remove`，`rgb(162, 53, 15)`；
  - `抽壳` → `--modify`，`rgb(106, 63, 160)`。
- **Heads-up**：12 个按钮 titles：
  `范围缩放/上一个视图/剖切平面/标准视图/视觉样式（VSCURRENT）/隐藏对象/显示对象/外观/环绕/平移/放大/缩小`；
  无选择时“隐藏对象” disabled；选择 1 个真实 body 后“隐藏对象” enabled，显示对象/外观保持 enabled。
- **截图产物**：
  - `docs/evidence/mechanical-ui-r12-2026-12-25/docked-taskpane-tree-colors-headsup-full.png`
    （Task Pane 贴右缘、rail 26px 在左、350px View Palette、顶部 52px chrome 条避让
    DomainSwitcher；树特征彩色图标；Heads-up 12 项；body 选中）
  - 日志/脚本 `capture-taskpane-tree-headsup.log`、`probe-taskpane-tree-headsup.js`

未能验证：真实 GPU/物理显示器、真实 OS 鼠标/键盘/焦点/IME、DPI/缩放、像素 diff、
Windows/macOS/Android/Web 运行时；Heads-up 隐藏/显示命令真实点击后的对象可见性变化
未测；设计树颜色对比只在软件截图观察；TaskPane 顶部 52px 与 DomainSwitcher 的像素
间隙只验证无重叠；折叠态截图、参数/文件信息滚动未在本轮重新测。

## 5. 与参考的剩余差距（下一轮候选）

1. Heads-up 的 Hide/Show 用两个独立按钮而非官方单 eye 下拉；Scene/View Settings 仍
   无真实命令；未做运行中的真实相机/选中对象隐藏效果验证。
2. Task Pane 顶部 chrome 条 + DomainSwitcher 是自有 chrome 方案；官方图中无该条，
   但内容区宽度/贴右缘已对齐；后续需真机看顶部条的视觉融合。
3. 设计树 `sketch` tone 已在 helper/CSS 定义但草图行未套用（范围限定 feature 行）；
   reference tone 暂无真实 feature token；颜色未做对比度/官方采样验收。
4. 文案清理累计 91 个 key；`draw.*` 仍有大量历史开发口吻（如 438 个 key 的 pending 说明），
   需继续分批治理；本轮 `drawing.pending.*` 为 legacy key 未对应实际绘制功能。
5. 仍无真实 GPU、真实 OS 输入、像素 diff 或其它平台运行时验收。
