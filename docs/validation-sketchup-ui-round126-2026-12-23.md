# 概念域 SketchUp 风格 UI 第六轮（2026-12-23）

本轮 4 个并发 worktree lane：Preferences 真实设置（Auto-save / 鼠标滚轮反转）、Model Info
Units 真实编辑、Materials Edit 页、Window > Default Tray 子菜单（可勾选行）。主控合并、
运行测试/构建/门禁，并在真实 Linux 宿主截图人工审阅。

**证据边界**：运行了 `npm test`（tsc 多 tsconfig + Node 契约）、`npm run build`、i18n /
file-size / file-naming 门禁、`cargo build -p app-linux --bin yacr --features
tauri/custom-protocol --locked`，以及真实 Linux Wayland + Quadro P620 的 1920×1011 合成
整窗截图人工审阅（截图不入库）。没有许可参考截图的逐像素 diff、真实 OS 鼠标/键盘、
DPI 缩放或其它平台运行时验收；Windows/macOS/Android/Web **NOT VERIFIED**。

## 1. Preferences 真实设置（prefs-real）

- `ConceptPreferencesDialog.tsx`、`preferences-draft.ts`、`concept-preferences.css`、
  `concept-preferences-settings.test.ts` 更新：
  - **General**：Auto-save 复选框 + 精确**秒**输入（0=关闭，勾选时若当前非正写默认 300
    秒；0..3600 整数校验），读取 `cad_settings.recoveryInterval`，OK 仅变化时
    `writeSetting(invoke, 'recoveryInterval', seconds)`；UI 标签改为“自动保存间隔（秒）”
    以避免分钟舍入误导真实存储值（如 90 秒）。
  - **Compatibility**：Invert mouse wheel 复选框真实读写 root preference `zoomWheel`
    （host `CadSettings` 为 camelCase `zoomWheel: bool`，`cad_set_setting` 只接受 bool；
    非 boolean 视为未报告）；Bounding Box 仍禁用中性提示。
  - 打开时 `readSettings(invoke)`（`cad_waiting` 250ms 重试；失败显示真实错误并禁用对应
    控件）；读取成功建立 baseline + draft；OK 对每个变化字段逐 key 写 `cad_set_setting`
    并 `settleSettings` 等宿主回读确认，失败显示真实 `result.code`/host 错误并保持对话框
    与草稿；全部确认后才应用 Workspace toolbar 草稿并关闭；Cancel/X/遮罩/Esc（非 busy）
    丢弃草稿；Reset Workspace 仍即时重置 toolbar/tray 并保留已暂存 recovery/zoom 字段。
  - 新增 helper：`conceptPreferencesSettingsFrom`、`parseRecoverySeconds`、
    `conceptPreferencesWrites`、`with*` 系列、`applyConceptPreferencesToolbarDraft`；
    `conceptPreferencesDraftDirty` 接收 baseline。i18n 共 118 个 `concept.preferences.*`
    key。**边界**：UI 为秒不是官方分钟；OK 非跨 key 原子（逐字段写 + 回读）；读取等待
    无手动重试按钮；只新增这两个真实设置，其余页仍禁用/只读。

## 2. Model Info > Units 真实编辑（modelinfo-units）

- `ConceptModelInfoDialog.tsx`、`model-info.ts`、新 `model-info-units.ts`、
  `concept-model-info.css`：Units 页从 `shell.status.units` 真实读取并可编辑 Length
  format（5 token）、Length precision（0..8）、Length unit（drawing/mm/cm/m/in/ft）、
  Angle format（5 token）、Angle precision（0..8）、Direction preset
  （east/north/west/south/other；other 显示角度输入）、Clockwise。
- 复用 `cad/units-dialog.ts` 的 `unitsDraft`/`unitsDialogPlan`，只提交变化字段，命令顺序：
  `UNITS <unit> <precision>` → `UNITS LENGTH <format>` →
  `UNITS ANGLE <formatCmd> <precision>` → `UNITS ANGLE DIRECTION <dir> <CW|CCW>`；
  逐条 `await shell.submitCommand(line)`，失败/部分应用语义与 UnitsDialog 一致（已发命令
  保留、错误原话、无假成功）。交互：页面底部 Apply（dirty 才可用）；关闭窗口/切换分类
  丢弃未应用草稿（页面提示写明）；无文档/无 units 时禁用 + 空态。
- 官方 Units 页其余无后端字段（Area/Volume、Enable length/angle snapping、Display units
  format、Force display of 0"）禁用占位 `—`，中性 title；其它 10 个分类/导航/焦点/Escape
  不变；无新 Rust/IPC。新增 8 个 `concept.model_info.units.*` key。
  **边界**：无 Direction Control 子弹窗；真实可编辑仅 document units 字段；Apply 为
  页面内按钮而非官方 Model Info 的即时语义；host 端到端应用未验证。

## 3. Materials Edit 页（materials-edit）

- `MaterialsPanel.tsx`、`materials-panel.ts`、`concept-materials.css`：
  - Edit 页按官方分组重排：预览 → Name → Select/Edit → 纹理（Use texture image + 纹理
    标识）→ Image Size/Colorize/Reset Color → Color → Opacity → Section Fill →
    Metalness/Roughness+Invert/Normal/Ambient Occlusion → Save/Cancel/Delete。
  - **真实字段**：Name（RENAME）、Color（COLOR，color input + hex）、Opacity 滑杆/数字
    （TRANSPARENCY 0..100%）、Texture canonical key 校验（TEXTURE <key>|NONE）；只有
    draft 有效且真实变化才启用 Save 并逐字段派发命令；无效时禁用并中性提示；删除走真实
    `MATERIAL "<name>" DELETE`；取消丢弃草稿并还原当前值。Edit 直接编辑 Select 页选中
    的文档材质；选中内置材质时提示先在选择页选文档材质（不显示假表单）。
  - 保留 Select 页真实 PAINT、MATERIAL NEW/COPY/RENAME/COLOR/TRANSPARENCY/TEXTURE/
    DELETE、MATERIALS、材质浏览器入口与 Auto/Cube/Flat 会话模式（不持久化）。
  - 官方无后端字段（Image Size、Colorize、Reset Color、Section Fill、Metalness、
    Roughness、Invert、Normal、Ambient Occlusion）渲染为禁用控件、中性 title、不显示
    数值/不发命令；无独立纹理文件选择器（用真实纹理标识 key 映射）。新增 16 个
    `concept.materials.*` key。
  - **边界**：改名保存后 `selectedName` 立即更新为新名，宿主刷新前若列表滞后可能短暂
    回退到首个材质再恢复；纹理仅真实 key 指示，无位图；PBR 等不建模。

## 4. Window > Default Tray 子菜单 + 可勾选菜单行（traysubmenu）

- 新增 `concept/tray-menu.ts`（Default Tray 行 id/action token 与实时 checked resolver）；
  `menus.ts` 新增独立 panel `concept.window.default_tray`（15 行，满足 ≥7 规则成为真实
  子菜单）包含 DEFAULTTRAY（显示/隐藏默认面板，真实 `domainTray`）与 `CONCEPT_TRAY`
  全部 14 个面板行；`concept.window.trays` 保留 `MANAGETRAYS`/`NEWTRAY`；Window panel
  顺序为 Default Tray → trays → preferences → services → components → panels。
- 通用菜单渲染扩展（默认行为不变）：`RowView` 可选 `checked`；`RibbonMenuBar` 新增可选
  `menuChecked` prop 并透传到多级子菜单；`RibbonMenuSurface` 勾选行渲染
  `role="menuitemcheckbox"` + `aria-checked` + `.ribbon-menu__check`；未提供 resolver
  或其它域（含 AutoCAD `RIBBON_TABS`）保持原 `menuitem` 行为/无勾选标记；
  `DomainMenuBar` 仅 concept 传入 resolver（订阅 domain store + tray layout store）。
- `ribbon/actions.ts` 新增 `CONCEPT_TRAY_PANEL_ACTION_PREFIX`；`panel-actions.ts` 用
  `CONCEPT_TRAY` 生成 `conceptTrayPanel:<id>` → `toggleConceptTrayPanel(id)` 真实入口；
  checked 反映 `isConceptTrayPanelVisible`（浮动算可见）；隐藏/恢复沿既有 tray store 语义
  （含浮动关闭/恢复）。Show/Hide Tray 采用单行“显示/隐藏默认面板”+ checked=托盘可见
  （不是官方双行 Show Tray/Hide Tray）。新增 `concept.tray.toggle` key。
- 更新 fixture/`concept-menu-completeness.test.ts`/`concept-domain.test.ts`/
  `concept-menu-toolbar-admission.test.ts`/`concept-preferences-dialog.test.ts`/
  `concept-manage-trays.test.ts`/`concept-chrome-parity.test.ts`，新增
  `concept-tray-submenu.test.ts`。
  **边界**：Default Tray 子菜单不在顶层展平为单行；`conceptTrayPanel:<id>` 只由
  PANEL_ACTIONS 解析、不在 SHELL_ACTIONS；点击勾选行后菜单关闭，重开可见最新状态；
  其它域菜单无 checkbox role 变化。

## 5. 验证

```text
(cd apps/desktop-ui && npm test)
  PASS: tsc（多 tsconfig）+ Node tests 4132 passed / 0 failed

(cd apps/desktop-ui && npm run build)
  PASS: vite build（dist/assets/index-CCiC8w7H.css 662,866 B；index-DZmLgqt0.js 4,106,091 B）

python3 scripts/check-i18n.py       PASS: 10172 keys（2 catalogs，键/占位符一致）
python3 scripts/check-file-size.py  PASS: 6457 code files, limit 1000 lines
python3 scripts/check-file-naming.py PASS
cargo build -p app-linux --bin yacr --features tauri/custom-protocol --locked  EXIT 0
```

新增/更新测试与 fixtures：`concept-preferences-settings.test.ts`、
`concept-preferences-dialog.test.ts`、`concept-model-info-units.test.ts` +
`concept-model-info-units.json`、`concept-model-info.test.ts`、`concept-materials-panel.test.ts`
+ fixture、`concept-tray-submenu.test.ts`、`concept-menu-completeness.test.ts` 等；
合并无冲突失败，首次全量 `npm test` 即通过（4132/0）。i18n 键集合成自动合并。

## 6. 真实 Linux 宿主截图审阅

用内嵌当前 dist 的 `app-linux` debug `yacr`（Wayland native-below、Quadro P620 / Vulkan /
Mailbox），合成 DOM 脚本打开各界面；`YACR_PROBE_CAPTURE_FULL` 产出 1920×1011 合成整窗
截图并人工查看（不提交）：

- **Window > 默认面板子菜单**：打开 Window 菜单 → 默认面板，显示“显示/隐藏默认面板”
  与 14 个带 ✓ 的面板行（实体信息/材质/组件/样式/标记/场景/阴影/雾/照片匹配/生成二维图/
  柔化边线/叠加/讲师/大纲）；其它 Window 行（管理托盘、新建托盘 disabled、模型信息、
  首选项、3D Warehouse disabled、协作栏 disabled、组件选项/属性 disabled、材质、大纲）
  正常。
- **Preferences 常规页**：显示真实“自动保存”复选框与当前值 `60` 秒输入及说明
  “0 表示关闭自动保存恢复；可设置 0 到 3600 秒。”；其它只读/禁用项（备份、清理询问、
  自动修复、更新检查、欢迎窗口等）呈禁用状态。
- **Model Info 单位页**：显示真实长度格式=十进制、长度单位=绘图单位、精度=3、角度格式=
  十进制度、角度精度=0、方向=东、顺时针/启用角度捕捉等控件；Area/Volume 等无后端字段
  禁用 `—`；底部 Apply 与说明“点击“应用”后更改会写入图纸；切换分类或关闭窗口会丢弃
  未应用的更改。”正常；窗口布局无溢出。
- **Materials 编辑页**（通过真实 `MATERIAL "Test" NEW 200 100 50` 创建文档材质后）：
  预览立方体显示真实 #c86432 颜色、名称 Test、Select/Edit 页签；编辑页显示真实纹理标识/
  材质颜色/不透明度 100 与“保存/取消/删除”，官方 PBR/图像大小/彩色化/剖面填充等
  禁用字段整齐呈现；Select 页仍可用。
- 生产内嵌模式无 AI 插件失败提示；前几轮回归正常。

**NOT VERIFIED / 未实现边界**：无参考截图自动像素 diff；无真实 OS 鼠标/键盘、真实
拖拽手势、DPI/缩放或其它平台运行时验收；Preferences 只新增 recoveryInterval/zoomWheel
两个真实设置、秒级 UI 与逐 key 非原子写入；Model Info Units 只编辑 document units 真实
字段、无方向子弹窗/Area/Volume/长度吸附、Apply 模式非官方即时语义；Materials Edit 无
PBR/纹理文件选择器/位图预览；Default Tray 子菜单 Show/Hide 为单行且 `conceptTrayPanel:*`
仅在 PANEL_ACTIONS；未运行全量 Rust/clippy/wasm 门禁。
