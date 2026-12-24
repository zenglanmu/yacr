# 机械设计域 UI 复刻第 19 轮验收（2026-12-25）

本轮落地：CommandManager 右键 `Customize...` 对话框（真实 session 自定义页签可见性/顺序/
大按钮/启用/重置）；View Palette 标准视图 2 列瓦片网格 + 官方黄提示条；FeatureManager
特征右键/上下文工具栏增加真实“删除特征”（FEATUREDELETE）。

**截图基础设施**：只用项目自带 `scripts/capture-full.sh`（`cad_capture_full`：CAD readback +
WebKitGTK snapshot），**没有使用系统截图工具**。运行在 headless Weston 1600×1000 +
lavapipe（软件 Vulkan）下，内容区 1600×931；交互由真实宿主页面内合成 DOM 事件/
`YACR_PROBE_CAD_SCRIPT_FILE` 驱动，不是 OS 键鼠。截图为软件渲染证据，不是真实 GPU/
物理显示器验收；其它平台运行时 **NOT VERIFIED**。

## 1. 合入提交

| 提交 | 内容 |
|---|---|
| `a05207e59` | CommandManager `Customize...`：新增 `CommandManagerCustomizeDialog.tsx`（body portal、aria-modal、标题/关闭、Escape/backdrop、焦点恢复）与 `ribbon-tab-customize.ts`；对话框用 `orderedRibbonTabs` 列出 7 个真实页签，行 checkbox 可见性(最后可见禁用)、上移/下移(首尾禁用)、使用大按钮带文字、启用 CommandManager、恢复默认页签设置、关闭；菜单新增 `ribbon-customize` section 与 `ribbon.customize_commandmanager`；禁用 CommandManager 时仍可打开对话框恢复 |
| `a20a23750` | View Palette：标准视图改为 2 列紧凑瓦片网格（`drawing-view-palette__views`/`__view`），6 个 `VIEW_PALETTE_ITEMS` 顺序/命令/图标不变；hint 加 `drawing-view-palette__hint` 黄底（`#ffff80`）；来源视图行为/空状态不变；新增作用域 CSS |
| `a39ac00f3` | FeatureManager 特征菜单/工具栏新增“删除特征”：`feature.delete`、key `feature.ops.delete`、icon `trash`、command `FEATUREDELETE <order>`（复用 `featureDeleteCommand`）；非法/空 order 禁用；放在 edit 之后（破坏性操作最后）；无确认弹窗（与 FeatureOpsPanel 一致，宿主负责拒绝/undo） |
| `4f51ea977` | View Palette 验证记录 |
| 本轮验证 | 本文件与 `docs/evidence/mechanical-ui-r19-2026-12-25/` |

## 2. 本轮界面与行为变化

- **Customize 对话框**：右键页签菜单 14 项，含“自定义 CommandManager...”；点击后出现
  模态对话框：7 个真实页签（checkbox/上移/下移）、面板设置（使用大按钮带文字、启用
  CommandManager）、底部恢复默认（默认态 disabled）/关闭；修改实时写 store；取消勾选
  “特征”后 ribbon 页签立即变 6 项；关闭按钮/Escape/backdrop 关闭并恢复焦点；
  禁用 CommandManager 后对话框保持可操作，可再勾选恢复。
- **View Palette**：TaskPane/托盘内标准视图变成 2 列 6 瓦片（前/右/左/后/仰/标准三视图），
  保留禁用状态和 DRAWVIEW 命令；`drawing.view_palette.hint` 显示为 `rgb(255,255,128)`
  黄色提示条；来源视图区域仍是真实行/命令/空状态。
- **删除特征**：特征右键菜单与上下文工具栏现在 6 个动作：抑制/解除抑制/回滚/前滚/
  编辑特征/删除特征；删除走真实 `FEATUREDELETE <order>`，无本地状态、无新命令；
  非法 order 禁用；放末尾避免破坏既有 5 项顺序。

## 3. 主控验证

```text
(cd apps/desktop-ui && npm test)
  PASS: 5585 passed / 0 failed（含 tsc 多 tsconfig；第 18 轮 5564，本轮 +21）
(cd apps/desktop-ui && npm run build)
  PASS: EXIT 0
  dist/assets/index-DU2HOe3I.css 754.70 kB
  dist/assets/index-Bg71NnUq.js 4,482.86 kB
python3 scripts/check-i18n.py       PASS: 10595 keys，2 catalogs
python3 scripts/check-file-size.py  PASS: 6817 code files，limit 1000
python3 scripts/check-file-naming.py PASS
cargo build -p app-linux --bin yacr --features tauri/custom-protocol --locked
  PASS: EXIT 0（Finished dev profile，11.62s）
```

## 4. 项目自带截图基础设施 + 真实宿主探针

采集：Weston headless 1600×1000 + lavapipe，`scripts/capture-full.sh --no-build --dwg
<fixture> --out <png> --at 16 --timeout 75`；交互 run 附加 `YACR_PROBE_CAD_SCRIPT_FILE`。
日志/脚本在 `docs/evidence/mechanical-ui-r19-2026-12-25/`。

- **Customize 对话框**（`mechanical-feature-history.ymodel`）：
  - 页签右键菜单 14 项含 `自定义 CommandManager...`；点击后对话框标题同、7 行 tab id
    `mechanical.{features,sketch,assembly,drawing,evaluate,view,options}`；复选项
    `使用大按钮带文字 / 启用 CommandManager`；footer `恢复默认页签设置(disabled) / 关闭`；
  - 取消勾选“特征”后 ribbon tabs 由 7 → 6（`草图` 起）。
- **View Palette + 特征菜单**（同 fixture）：
  - `.drawing-view-palette__views` 网格存在，6 瓦片 `前视/右视/左视/后视/仰视/标准三视图`；
    hint 背景 `rgb(255, 255, 128)`；
  - 特征右键 6 行全部带 icon：`抑制/解除抑制/回滚/前滚/编辑特征/删除特征`。
- **截图产物**：
  - `docs/evidence/mechanical-ui-r19-2026-12-25/commandmanager-customize-dialog-full.png`
    （自定义 CommandManager 模态、页签列表/上下移/设置/恢复/关闭）
  - `docs/evidence/mechanical-ui-r19-2026-12-25/viewpalette-grid-feature-delete-full.png`
    （右侧 2 列 View Palette 网格 + 黄色提示条；特征右键 6 项含删除）
  - 日志/脚本 `capture-*.log`、`probe-*.js`

未能验证：真实 GPU/物理显示器、真实 OS 鼠标/键盘/焦点/IME、DPI/缩放、像素 diff、
Windows/macOS/Android/Web 运行时；“删除特征”真实执行/拒绝/undo/树刷新未测（只验证菜单
与图标）；Customize 的 Enable/Reset/上移下移/关闭/Escape/backdrop/焦点恢复只真实测了
页签 checkbox 关闭特征，其余由源码/单测覆盖；View Palette 在左托盘 250px 与抽屉 350px
的真实滚动/长文本未逐一测；对话框在窄窗口/深色主题未测。

## 5. 与参考的剩余差距（下一轮候选）

1. 官方 Customize 对话框有 Toolbars/Commands/Options 标签、拖放；本轮只覆盖 CommandManager
   页签可见性/顺序/大按钮/启用/重置，无 Toolbars/Commands 自定义；官方 PNG 仍缺。
2. View Palette 仍 6 个命令/图标瓦片，不是官方 8 个带真实缩略图的网格；未做下拉文档选择/
   选项 checkbox（无对应数据不伪造）。
3. 删除特征无二次确认（官方有 Confirm Delete 选项）；由 host 拒绝/undo 负责；未做
   FeatureOps 的确认流程。
4. 上下文工具栏仍无 E1 下拉/快速配置/配合选项；component/mate/weldment/body 行无工具栏。
5. 仍无真实 GPU、真实 OS 输入、像素 diff 或其它平台运行时验收。
