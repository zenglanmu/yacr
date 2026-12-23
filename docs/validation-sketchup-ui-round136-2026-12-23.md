# 概念域 SketchUp 风格 UI 第十六轮（2026-12-23）

本轮 4 个并发 worktree lane：自定义托盘/面板标题右键菜单（官方 2026 行为）、ScenesBody
拆分（解除 1000 行上限）、View 设置剖切平面对话框（真实 `SECTIONPLANE SET`）、Model Info
Components 真实“清除未使用项”。主控合并、修复测试切片断言、运行前端测试/构建/门禁，
并在真实 Linux 宿主截图审阅。

**证据边界**：运行了 `npm test`（tsc 多 tsconfig + Node 契约）、`npm run build`、i18n /
file-size / file-naming 门禁、`cargo build -p app-linux --bin yacr --features
tauri/custom-protocol --locked`，以及真实 Linux Wayland + Quadro P620 的 1920×1011 合成
整窗截图人工审阅（截图不入库）。没有参考截图逐像素 diff、真实 OS 鼠标/键盘/拖拽、DPI
缩放或其它平台运行时验收；Windows/macOS/Android/Web **NOT VERIFIED**；无真实 WebView
重启；本轮无 Rust 改动，未运行 Rust 定向测试；新交互未做真实 DOM 点击验收。

## 1. 自定义托盘/面板标题右键菜单（tray-header-menu）

- `ConceptCustomTrays.tsx`：自定义托盘标题右键、以及自定义托盘内面板标题右键（
  `openPanelMenu` preventDefault/stopPropagation + pointer button guard 阻止非左键触发
  dragstart），打开该托盘的同一面板清单菜单；菜单顶部显示托盘名（新 key
  `concept.traywindow.menu_named`），14 行 `role=menuitemcheckbox` + `aria-checked` + ✓，
  底部“管理托盘…”选中当前自定义托盘并打开现有对话框。
- 勾选语义：checked = 面板属于该自定义托盘且未隐藏（唯一归属模型）；未勾选 →
  `setConceptTrayPanel(trayId, panelId, true)` 从 Default/hidden/浮动/其它自定义托盘
  唯一移入；已勾选 → `setConceptTrayPanel(..., false)` 移除成员并回到 Default Tray 可见
  （不隐藏、菜单仍可再勾选、不发假状态）；真实走 tray-layout store，自动持久化/通知。
- 菜单复用 Default Tray 视觉类与交互（`placeContextMenu` 定位/clamp、首项 focus、
  ArrowUp/Down/Home/End、Enter/Space、Tab/Escape 关闭、点击外 pointerdown capture、
  window blur/resize/scroll capture 关闭、无 backdrop）；Escape 在 capture 阶段拦截且
  guard 托盘自身 Escape 关闭，不误隐藏；保留左键拖拽重排、Alt+↑↓、折叠、关闭、跨托盘
  拖拽、标题拖动/clamp/置顶/关闭/持久化/Manage Trays；Default Tray 全局可见性菜单/
  Window 菜单未改（`ConceptTray.tsx`/`menus.ts`/`tray-layout` 未改）；无新 IPC/Rust。
- 测试新增 `concept-custom-tray-menu.test.ts`（343 行），覆盖行模型/14 面板/空托盘/未知、
  check 移入/取消回 Default/可见/floating/hidden/其它托盘、通知/持久化、标题与面板右键
  接线、aria/键盘/定位/关闭/焦点、拖拽保护/Alt+↑↓/折叠/关闭、Default 菜单不回归、CSS/
  i18n/BANNED；合并后修正了一处测试切片（`CustomTrayPanel` 调用被误放在
  `CustomTrayWindow` 切片中断言）。**边界**：勾选是“该自定义托盘可见成员”语义，与
  Default Tray 全局可见性不同；只列内置 14 面板；新移入面板折叠显示；菜单动作后关闭
  不把焦点回写触发器（对齐 Default 菜单）；未做真实 DOM/WebView 点击。

## 2. ScenesBody 拆分（scenes-split）

- 新增 `ConceptScenesPanel.tsx`（497 行）：原样搬入 ScenesState / PendingSceneAction /
  ScenePanelProblem / ScenesBody（主体逐字节与旧文件 67–515 行一致，仅相对 import 改为
  `./scenes.ts`、`./scene-tabs.ts`、`./scenes-panel.ts`、`./active-scene.ts`、
  `./concept-scenes-panel.css`、`../../cad/cad-command.ts`）。
- `tray-display-bodies.tsx`（1000→514 行）移除 Scenes 片段与不再使用的 imports；保留
  DisplayBody/SoftenBody/DisabledSliderRow/DisabledCheck 不变；新增
  `export { ScenesBody } from '../concept/ConceptScenesPanel.tsx';`；`tray-body.tsx`/
  `tray-bodies.tsx` 未改（既有 import/case'场景' 兼容）。行为/文案/命令/状态/确认/aria/
  className 全部不变。
- 测试迁移：`concept-scenes-active.test.ts`/`concept-scenes-panel.test.ts`/
  `scenes.test.ts` 的源码读取改到新模块，切片改为到文件末尾（原断言未删减）；新增结构
  测试断言 ScenesBody 在新模块导出、旧文件无 `function ScenesBody(` 且含 re-export、
  DisplayBody/SoftenBody 仍在、tray-body 仍 import/case。**边界**：测试对 re-export 行与
  dispatcher import 有精确字符串断言，后续改这两行需同步；未做运行时/DOM 验收。

## 3. View 设置剖切平面对话框（section-set）

- 新增 `ConceptSectionPlaneDialog.tsx` / `section-plane-dialog.ts` /
  `concept-section-plane-dialog.css`：View > 剖切平面子菜单新增真实 action 行
  “设置剖切平面…”（`SHELL_ACTIONS.conceptSectionPlane` → `PANEL_ACTIONS` → chrome-local
  open store），打开对话框；原 ON/OFF/TOGGLE/LIST/CLEAR 与父项裸 toggle 保持；Help
  Center/快捷键仍只收集原 6 个命令；命令行 `SECTIONPLANE SET ...` 仍可用。
- 对话框六个输入：Origin X/Y/Z、Normal X/Y/Z；初始 `0,0,0` / `0,0,1`，文案明确为“新建
  剖切平面的起始输入，不代表当前图纸已保存的剖切平面”，不读取当前平面状态、不伪造。
  本地校验仅普通十进制（允许 `+/-`、`.5`、`5.`、前后空格；拒绝指数/hex/NaN/Infinity/
  嵌入空格）；normal 非零；规范化为无指数十进制、单空格拼接 `SECTIONPLANE SET ...`。
- 唯一 `shell.submitCommand`（无 invoke/cad_command/外链）；提交后等待新 `cad_status`
  的 `SECTIONPLANE` commandLog 条目才关闭；失败（funnel result 或 host `status.error`/
  error 日志）保留表单并显示宿主原话；含“恢复默认值”、命令预览、取消/关闭/遮罩/Escape
  （busy 禁止关闭）、焦点陷阱与恢复、role=dialog/aria-modal/aria-busy/aria-invalid/
  role=alert；无文档/命令不可准入/busy 禁用+中性提示。`ConceptToolbarsDialog.tsx` 仅
  ConceptDialogs 新增挂载（737 行）。新增 25 个 `concept.section_dialog.*`/
  `concept.tool.section_plane_set` 中英键。测试新增 `concept-section-plane-dialog.test.ts`，
  扩展 section-plane/菜单测试。**边界**：初始值/成功判定不伪造状态（无新 host 状态或
  commandLog 时保持 busy）；本地数字校验比 host 更严格（普通十进制）；最终范围/合法性
  由 host 校验；菜单入口为 action token 非 command；未做真实 DOM 点击。

## 4. Model Info Components 清除未使用项（components-purge）

- `ConceptModelInfoComponentsPage.tsx` 新增唯一真实按钮“清除未使用项/Purge Unused”
  （位于 3 个禁用开关之后），准入 `shell.canCommand('PURGE')`；禁用 title 用
  `units_dialog.no_document`/`concept.model_info.unavailable`，可用 title
  `components.purge_hint`；`runPurge` 先 guard 再 `closeConceptModelInfoDialog()` 再
  `shell.runCommand('PURGE')`（唯一 funnel；无 invoke/cad_command/submitCommand、无本地
  state/成功/计数、无新 IPC）。列表仍只读，空态/加载/不可用/未命名/成员数逻辑未动；
  不自动清除组件、不造假已清除状态；具体候选/清理类型由真实 PurgeDialog/宿主决定。
- i18n 新增 `concept.model_info.components.purge`/`purge_hint` 中英；测试
  `concept-model-info-components.test.ts` 更新旧“无按钮/无 onClick/无 runCommand”断言为
  唯一 Purge 按钮并覆盖 close 先于 runCommand/准入 guard/禁用 title/无直接 invoke/无假
  计数、localSelectorFor('PURGE') 与 admitCommandText 用例、CSS/i18n。**边界**：按钮只
  打开既有真实 Purge 对话框，无局部筛选/成功提示；未做真实 DOM/WebView 点击。

## 5. 集成修复与最终验证

- 合并后 `npm test` 1 处失败：`concept-custom-tray-menu.test.ts:287` 在
  `CustomTrayWindow` 切片中断言 `setConceptTrayPanelVisible(panel.id,false)`，该调用位于
  前面的 `CustomTrayPanel`（已在 panel 切片断言）→ 去掉 windowPart 的重复断言，保留其余
  行为断言；复测全绿。

```text
(cd apps/desktop-ui && npm test)
  PASS: tsc（多 tsconfig）+ Node tests 4434 passed / 0 failed

(cd apps/desktop-ui && npm run build)
  PASS: vite build（dist/assets/index-EuceSRag.css 691,588 B；index-D_SlIOfH.js 4,274,387 B）

python3 scripts/check-i18n.py       PASS: 10410 keys（2 catalogs，键/占位符一致）
python3 scripts/check-file-size.py  PASS: 6513 code files, limit 1000 lines
python3 scripts/check-file-naming.py PASS
cargo build -p app-linux --bin yacr --features tauri/custom-protocol --locked  EXIT 0
```

新增/更新测试与 fixtures：`concept-custom-tray-menu.test.ts`、
`concept-scenes-active.test.ts`、`concept-scenes-panel.test.ts`、`scenes.test.ts`、
`concept-section-plane-dialog.test.ts`、`section-plane.test.ts`、
`concept-model-info-components.test.ts`。

## 6. 真实 Linux 宿主截图审阅

用内嵌当前 dist 的 `app-linux` debug `yacr`（Wayland native-below、Quadro P620 / Vulkan /
Mailbox），合成 DOM 脚本打开 View 菜单尝试定位 Section Plane 子菜单；`YACR_PROBE_CAPTURE
_FULL` 产出 1920×1011 合成整窗截图并人工查看（不提交）：

- **View 菜单**：显示“工具栏…/网格/用户坐标系（UCS）/标准视图/剖切平面（子菜单箭头）/
  隐藏几何”等项；‘剖切平面’父项已存在并带子菜单箭头（合成脚本未成功打开其 flyout/
  设置对话框，故未取得 Section Plane 对话框截图；对话框 UI 由源码/Node 测试覆盖）。
- 自定义托盘右键菜单、Model Info Components Purge 按钮、Section Plane 对话框未做真实
  DOM 点击/截图验收，仍 **NOT VERIFIED**；前几轮界面回归正常，无 AI 插件失败模态。

**NOT VERIFIED / 未实现边界**：无参考截图自动像素 diff；无真实 OS 鼠标/键盘/拖拽、
DPI/缩放或其它平台运行时验收；无真实 WebView 重启验收；自定义托盘菜单只列 14 内置面板/
勾选语义与 Default 不同/动作后不把焦点回写触发；ScenesBody 拆分测试含精确 re-export/
import 断言；Section Plane 对话框默认值非已存平面/本地数字校验更严格/菜单 action 非
command；Components Purge 只打开既有对话框/无局部筛选；本轮无 Rust 改动，未运行全量
Rust/clippy/wasm 门禁。
