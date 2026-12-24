# 机械设计域 UI 复刻第 1 轮验收（2026-12-25）

本轮目标：建立 SolidWorks 2026 官方界面的真实参考基线，并落下机械域外壳的第一批可见
结构改动：CommandManager 页签下置、File 回到菜单栏、机械域浅色命令带样式、FeatureManager
过滤。参考图只存放在内部文档目录，不进入应用资源或用户可见界面。

**证据边界**：截图是 Xvfb 1600×1000 虚拟显示上的真实 Linux X11 `native-below` 宿主，但本机
没有可向该 X11 表面呈现的 Vulkan 设备（llvmpipe 不能 present），所以截图中图形区是黑色，
只作为 chrome/layout 证据，不是 GPU、画布像素或真实显示器验收。过滤探针使用真实宿主 +
合成 DOM input，不是真实 OS 键鼠/IME。其余平台运行时 **NOT VERIFIED**。

## 1. 合入提交

| 提交 | 内容 |
|---|---|
| `de30e0143` | 机械域 CommandManager 页签条移到工具面板带下方；File 不再占 CommandManager 页签，File 菜单/QAT 路径保留；fixture 与契约测试同步 |
| `8770e2f23` | 新建机械域作用域 Chrome 样式：菜单栏、CommandManager、下方页签条、悬浮视图工具栏；隐藏面板底部标题 |
| `95ce90b5a` | FeatureManager 过滤框（纯函数 + 组件接线 + 双语文案 + 作用域样式 + 契约测试） |
| `02170207c` | 修正 Chrome 样式的 `content:` 扫描测试，避免把 `align-content` 误判 |
| `60c54a096` | 修正 CommandManager 准入测试的预 catalog 命令集合（`DATUMAXIS` 等） |
| `c293a9bb7` | 收录 12 张 SolidWorks 2026 官方帮助截图、manifest、机器可读 ui-spec 与参考分析 |

## 2. 官方参考包

- 入口：`docs/solidworks-2026-ui-reference.md`
- 机器可读：`docs/reference/solidworks-2026/ui-spec.json`
- 来源清单：`docs/reference/solidworks-2026/manifest.json`（每张图记录本地路径、官方图片
  URL、帮助页 URL、尺寸与 SHA-256）
- 12 张官方图片覆盖：UI Overview、CommandManager（零件/装配）、Menu Bar/Quick Access、
  Help 菜单、FeatureManager 设计树、FeatureManager 过滤、PropertyManager、
  ConfigurationManager、Heads-up View Toolbar、Selection Breadcrumbs、Task Pane/Search。
- 实测关键事实（`ui-overview.png`，421×512）：Menu Bar → 工具行 → CommandManager 按钮区
  → **CommandManager 页签带（在按钮区下方）** → 管理器窗格；页签带 y=149–171、高 23 px；
  活动页签 `#f7f7f7`、未选页签 `#d4d4d4`、边线 `#838383`。
- 参考图完整来源与未验证项见参考文档；`Lifecycle and …` 在截图中被右缘截断，未补造完整
  名称。

## 3. 本轮界面变化

- **CommandManager 结构**：`DomainRibbonBand` 新增 `tabsPosition: 'above' | 'below'`
  （默认 `above`）。仅 `mechanical` 传 `below`，根节点带 `domain-ribbon--tabs-below`；
  DOM 中 tablist 位于 `ribbon__band` 之后但仍是同一份 tablist/panel 元素，保留
  role/aria、active 回落、contextual 与 overflow 逻辑。
- **File 入口**：`MECHANICAL_RIBBON_TABS` 现在有 7 个页签（特征/草图/装配体/工程图/评估/
  视图/选项），默认停在特征；File 仍在 `MECHANICAL_MENU` 第一项，命令未删除。
- **样式**：机械域限定选择器下重做菜单栏、CommandManager 面板带、32 px 大图标 + 两行
  标签、小按钮行内标签、面板竖分隔线、下方灰底页签条、活动页签向上连接、悬浮视图工具栏；
  面板底部标题只在机械域 CommandManager 中隐藏。未改共享 `--ribbon-h`/`--ribbon-bar-h`。
- **FeatureManager 过滤**：新增 `filterMechanicalRows`（trim、大小写不敏感、空查询原顺序、
  可匹配本地化显示标签），设计树支持输入、清除按钮、Escape 清空、无匹配提示、文档切换
  重置。过滤是 chrome-local 状态，不写命令/IPC/存储；既有异步守卫未改。

## 4. 主控验证

```text
(cd apps/desktop-ui && npm test)
  PASS: 5168 passed / 0 failed（含 tsc 多 tsconfig；基线 5139，新增 29）
  定向 round-1 测试：92 passed / 0 failed
(cd apps/desktop-ui && npm run build)
  PASS: EXIT 0
  dist/assets/index-OZ8eLA1F.css 718.73 kB
  dist/assets/index-CF1veut3.js 4,459.11 kB
python3 scripts/check-i18n.py       PASS: 10568 keys，2 catalogs
python3 scripts/check-file-size.py  PASS: 6716 code files，limit 1000
python3 scripts/check-file-naming.py PASS
cargo build -p app-linux --bin yacr --features tauri/custom-protocol --locked
  PASS: EXIT 0（Finished dev profile，2m27s）
```

## 5. 真实宿主截屏与过滤探针（Xvfb）

- 产物：`docs/evidence/mechanical-ui-r1-2026-12-25/chrome-base-xvfb.png`（未过滤）与
  `docs/evidence/mechanical-ui-r1-2026-12-25/featuremanager-filter-xvfb.png`（过滤中）。
- 打开夹具：`apps/desktop-ui/test/fixtures/mechanical-feature-history.ymodel`；窗口调整到
  1600×1000，真实 X11 `native-below` 宿主。
- 截屏可见：File 不在 CommandManager 页签中；特征页签在工具带下方；浅灰菜单/命令带、
  蓝色自绘图标、面板竖分隔线、悬浮视图工具栏、左侧管理器图标页签与过滤框。
- 过滤探针通过 `YACR_PROBE_CAD_SCRIPT_FILE` 在真实宿主页面中合成输入 `壳`：
  `before=8` 个树行元素 → `after=3`，界面显示“已显示 1 / 5 行。”，`value="壳"`。
- 未能验证：真实 GPU/画布渲染（本机 llvmpipe 无可用 present 设备）、真实 OS 鼠标键盘/
  IME/焦点、Wayland/P620 截图、像素 diff、跨平台运行时。

## 6. 与参考的剩余差距（下一轮候选）

1. 顶栏仍是通用标题栏/工作区选择；官方是 Menu Bar 内嵌应用标识、Quick Access Tools、
   Search 与 Help。
2. 图形区左上选择面包屑尚未实现（官方 421×512 图可见零件→体→`Fillet4`）。
3. Heads-up View toolbar 的 9 个自绘入口与官方 10 组图标顺序/分组尚需逐项核对。
4. 左侧管理器页签行暂无官方 split bar 拖拽带与 `…` 溢出；当前有 6 个可达管理器页签。
5. 设计树上方的数值编辑/重建工具条是自有功能，视觉上占用较大；后续需要在不删除功能的
   前提下折叠/迁移到 PropertyManager 形态。
6. 官方页签集合上下文相关（零件/装配/工程图）；本轮保留我们已验证的 7 个固定页签，
   不伪造未实现页签。
