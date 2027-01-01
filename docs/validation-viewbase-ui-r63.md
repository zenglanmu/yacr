# Round 63 lane：模型文档视图族接入命令目录 / 面板 / 门禁（VIEWBASE / VIEWPROJ / VIEWUPDATE / VIEWDETAIL / VIEWSECTION）

> 分支 `r63/viewbase-ui`（基于 main `ed4ba29e4`）；工作树
> `/home/zenglanmu/sources/rust/yacr-worktrees/r63-viewbase-ui`。日期 2027-01-01。
>
> 证据级别：**静态门禁 + 可脱离 node_modules 运行的 Node 契约测试**。
> 本 lane 不允许运行 `cargo test/build/check/clippy`、`npm`；`tsc --noEmit` 因
> worktree 无 `node_modules` 未跑。未做截图/DOM/真机/GPU 验证。

## 1. 交付范围

R60/R61 已实现 5 条真实命令（`VIEWBASE`/`VIEWPROJ`/`VIEWUPDATE`/`VIEWDETAIL`/
`VIEWSECTION`，Work-only，`.ymodel` 记录表 minor 128/129 不变），当时明确
“未加 catalog/ribbon/i18n 键”。本 lane 只补**用户可见接入**，不改 Rust 命令实现、
命令表、参数表、CommandId/RefusalId/ARGUMENT_SELECTORS、`.ymodel` minor。

### 1.1 命令目录与域

- `apps/desktop-ui/src/commands/catalog-mechanical.ts`：末尾追加 5 行（保持
  “appended last so no shipped row moves” 惯例），`labelKey: draw.kind.<id>`，
  icon `view` / `viewFront` / `refresh` / `zoomIn` / `cut`，group `annotate`：
  `VIEWBASE`、`VIEWPROJ`、`VIEWUPDATE`、`VIEWDETAIL`、`VIEWSECTION`。
  `COMMAND_CATALOG` 中每命令恰好一行；命令补全/搜索从 catalog 派生自动覆盖。
- `apps/desktop-ui/src/commands/command-domains.ts`：5 个命令加入
  `MECHANICAL_COMMANDS`（mechanical 专属，先例 `DRAWVIEW`/`SECTIONVIEW`/
  `DETAILVIEW`；`VIEWBASE FRONT` 等 selector 形式按基名解析）。`cad2d`/`bim`/
  `concept` 下按 `command.domain` 拒绝。
- 域归属依据：`DRAWVIEW`/`SECTIONVIEW`/`DETAILVIEW` 在 `MECHANICAL_COMMANDS`
  且位于 `catalog-mechanical.ts`，因此 5 条命令同属 mechanical 域与同一 catalog。

### 1.2 门禁

- `apps/desktop-ui/src/commands/gating-selection.ts`：
  `VIEWBASE: { count: 1, reasonKey: 'draw.kind.viewbase.hint' }`（宿主空选择按
  `viewbase.selection` 拒绝；该行同时给出无文档时的 `plot.no_document` 答案）。
- `apps/desktop-ui/src/commands/gating-document-scoped-tail.ts`：追加
  `VIEWPROJ`、`VIEWUPDATE`、`VIEWDETAIL`、`VIEWSECTION`（起始页按
  `plot.no_document` 禁用）。**`VIEWBASE` 故意不在该表**：它已有选择前置条件行
  （与 `CONVTOMESH` 先例一致，`gating.ts` 注释：document-scoped 集合表示
  “文档是唯一前提”）。
  - `VIEWPROJ`：可不选（父视图=该图纸唯一记录视图）；`VIEWDETAIL`/`VIEWSECTION`：
    可不选（唯一基础/投影记录视图）；`VIEWUPDATE`：无选择、无需参数。
  - 因此这 4 条不设 `SELECTION_REQUIREMENTS` 最小选择。
- 宿主侧纸张/布局/父视图/预算拒绝不变（`drawing.no_sheet` 等由宿主给出）。

### 1.3 交互（mechanical Drawing 选项卡）

- `apps/desktop-ui/src/domains/mechanical/mechanical-document.ts`：
  `mechanical.drawing.views` 面板在 `mechanical.detail_view` 之后、
  `mechanical.view_palette` 之前新增 5 个 action 行：
  `mechanical.model_view_base` / `_proj` / `_update` / `_detail` / `_section`，
  labelKey `draw.kind.viewbase|viewproj|viewupdate|viewdetail|viewsection`，
  icon 同上，`hintKey: '<labelKey>.hint'`，`action:
  SHELL_ACTIONS.drawingView{Base,Proj,Update,Detail,Section}`。
  面板行不带命令：带参数命令若直接派发裸词会被宿主按 `*.payload` 拒绝，故沿用
  `SECTIONVIEW`/`DETAILVIEW` 行“打开面板、由面板派发带参数命令行”的先例。
- `apps/desktop-ui/src/ribbon/actions.ts`：新增 5 个 shell action 令牌
  `drawingViewBase/drawingViewProj/drawingViewUpdate/drawingViewDetail/drawingViewSection`。
- `apps/desktop-ui/src/chrome/panel-actions.ts`：5 个 action 分别
  `requestModelViewTool('base'|'proj'|'update'|'detail'|'section')` 并
  `focusTrayPanel('drawing.model_views')`。
- 新文件 `apps/desktop-ui/src/domains/drawing/model-view.ts`（纯构造器）：
  - `MODEL_VIEW_DIRECTIONS` 9 方向 + `MODEL_VIEW_DIRECTION_OPTIONS`（复用
    `view.standard.*` 标签与既有图标）；
  - `modelViewBaseCommand(direction, scaleText, hidden)` →
    `VIEWBASE <DIR> [SCALE <k>] [HIDDEN]`；
  - `modelViewProjCommand(...)` → `VIEWPROJ <DIR> [SCALE <k>] [HIDDEN]`；
  - `modelViewDetailCommand(x, y, radius, scale, hidden)` →
    `VIEWDETAIL <x> <y> <r> [SCALE <k>] [HIDDEN]`（`0 < r ≤ 10000`）；
  - `modelViewSectionCommand(x1,y1,x2,y2,angle,scale,hidden)` →
    `VIEWSECTION <x1> <y1> <x2> <y2> [ANGLE <deg>] [SCALE <k>] [HIDDEN]`
    （端点不同、角度有限）；
  - `MODEL_VIEW_UPDATE_COMMAND = 'VIEWUPDATE'`；`MODEL_VIEW_SCALE_MAX = 1000`、
    `MODEL_VIEW_DETAIL_RADIUS_MAX = 10000`。
  仅本地语法层，未知方向/非有限数值/越界比例等返回 `null`（面板显示
  `drawing.model_views.invalid`）；语义拒绝全部由宿主给出并原样显示。
- 新文件 `apps/desktop-ui/src/domains/drawing/model-view-tool.ts`：会话级
  store（同 `symbol-tool.ts` 先例），记录请求的工具区 + revision；`null` 表示
  显示全部。
- 新文件 `apps/desktop-ui/src/domains/drawing/ModelViewPanel.tsx`：
  `DrawingModelViewsBody` 渲染 5 个 `<section hidden={...}>`：方向/比例/隐藏线、
  VIEWDETAIL 的 X/Y/R、VIEWSECTION 的 X1/Y1/X2/Y2/角度；每区显示该命令的
  `.hint` 文案；按钮经 `invoke('cad_command', { command })`（既有漏斗）派发，
  成功显示命令行，失败显示宿主错误文本；`VIEWUPDATE` 直接派发无参命令。
  没有新增 CSS 文件，复用既有 `drawing-fields__*` / `assembly-mates__apply-button`
  / `concept-panel__*` 类。
- `apps/desktop-ui/src/domains/mechanical/tray.ts`：新增 tray 面板
  `drawing.model_views`（titleKey `drawing.panel.model_views`，kind
  `drawingModelViews`），**插在 `drawing.view_palette` 之后**（不移动下方 tray
  行的尾部索引断言）。
  `apps/desktop-ui/src/domains/ui/slots.ts`（`TrayPanelKind`）、
  `registry.ts`（kind 白名单）、`tray-body.tsx`（Import + case）同步。

### 1.4 i18n（en + zh-CN 各 +13，11554 → 11567）

| key | en | zh-CN |
|---|---|---|
| `draw.kind.viewbase` | Model Base View | 模型基础视图 |
| `draw.kind.viewbase.hint` | 语法、选源、活动图纸、4 视图上限、静态（需 `VIEWUPDATE`） | 同义中文 |
| `draw.kind.viewproj` | Model Projected View | 模型投影视图 |
| `draw.kind.viewproj.hint` | 父视图选择/唯一记录、重投影、4 视图上限、不关联 | 同义中文 |
| `draw.kind.viewupdate` | Update Model Views | 更新模型视图 |
| `draw.kind.viewupdate.hint` | 无选择一步重建、跳过/空/预算语义 | 同义中文 |
| `draw.kind.viewdetail` | Model Detail View | 模型局部视图 |
| `draw.kind.viewdetail.hint` | 圆心/半径在父投影平面、HIDDEN、二维圆盘裁剪非 3D 深度、静态 | 同义中文 |
| `draw.kind.viewsection` | Model Section View | 模型剖视图 |
| `draw.kind.viewsection.hint` | 剖线/ANGLE/SCALE/HIDDEN、左侧裁剪、字母标签/剖线标记、无剖面线/非 3D | 同义中文 |
| `drawing.panel.model_views` | Model Views | 模型视图 |
| `drawing.model_views.invalid` | 本地输入校验文案 | 本地输入校验文案 |
| `drawing.model_views.apply` | Apply | 应用 |

- hint 均不含开发措辞（`ui-copy-clean-batch` 的 DEV 正则与
  `mechanical-catalog.test.ts` 的 `DEV_COPY` 均通过）；未写平台/宿主术语；
  不承诺宿主当前不支持的项（详图/剖视明确“二维裁剪、不是 3D 深度剖切”、
  “不含剖面线”；基础视图明确静态不关联）。
- 复用既有键：`view.standard.front/back/left/right/top/bottom/isometric/dimetric/trimetric`、
  `concept.make2d.direction`、`drawing.view_palette.scale_label`、
  `concept.make2d.hidden`、`componentpattern.angle`。
- **44 个 UI i18n 计数断言文件** 11554→**11567**（43 个
  `Object.keys(en|zh).length, 11554` 文件 + `pending-copy.test.ts` 的
  `TOTAL_KEYS = 11554`；标题/注释中的 “11554” 一并改为 11567）：
  `bim-r13-ui-registry`、`bim-r14-registry`、`bim-r15-registry`、
  `bim-r16-registry`、`bim-r17-registry`、`bim-r18-registry`、
  `bim-r19-registry`、`bim-r20-registry`、`bim-r21-registry`、
  `bim-r22-registry`、`bim-r23-registry`、`bim-r25-registry`、
  `bim-r26-registry`、`bim-r27-registry`、`bim-r28-registry`、
  `bim-r31-registry`、`bim-r36-registry`、`bim-r45-registry`、
  `bim-r47-curtain-panel-registry`、`bim-r48-curtain-grid-positions`、
  `bim-r49-curtain-grid-name`、`bim-r50-curtain-grid-material`、
  `bim-r51-curtain-by-face-registry`、`bim-r52-registry`、
  `detail-ellipse-panel`、`detail-scale`、`drawing-fields-title-audit`、
  `mechanical-balloon-size`、`mechanical-balloon-stack-ui`、
  `mechanical-balloon-stack`、`mechanical-drawing-annotate-buttons`、
  `mechanical-drawing-views-buttons`、`mechanical-hole-bspt-thread`、
  `mechanical-hole-npt-thread`、`mechanical-hole-thread-groups`、
  `mechanical-interference-ignore-hidden`、`mechanical-note-border-style`、
  `mechanical-note-justify`、`mechanical-note-padding`、
  `mechanical-section-pattern`、`mechanical-symbol-tool`、`pending-copy`、
  `revision-table-export`、`table-list-exports`（均位于
  `apps/desktop-ui/test/`）。
- 新增的 5 个 `draw.kind.*` 标签 + 5 个 `.hint` 还要求更新全局
  `draw.kind` 计数断言：
  - `ui-copy-clean-batch5.test.ts`：`draw.kind` 标签 934→**939**；
  - `ui-copy-clean-batch10.test.ts`：`HINT_COUNT` 752→**757**、
    `LABEL_COUNT` 934→**939**，并重算 `LABEL_DIGEST`：
    zh-CN `ff1f6cbc458d29add688e95ab574128523fa9980866a48002d4a12c46a691e56`，
    en `3e73f8f93e63e578327a24474cda17ee6146caa13e07d5b1577092d04aeb9ce1`。
- Help Center（mechanical-help 由 ribbon/menu 派生）：
  - 真实入口 181→**186**（`entries-exactly-real.ts`、
    `mechanical-simplified-commandmanager.test.ts` 等 6 个文件）；
  - 显式 `hintKey` 38→**43**、可见 hint 48→**53**，候选 143/命中 10/
    隐藏 133 不变（5 个新行均为显式 `.hint`）；
  - `mechanical-help-center-fallback.test.ts` 的可见 hint 列表在
    `command:DRAWVIEW STANDARD` 与 `command:VPORTS` 之间插入 5 个
    `action:drawingView*`。

## 2. 测试（新增/更新）

- 新增 `apps/desktop-ui/test/viewbase-ui.test.ts`：
  - `the five model-document view commands are catalogued exactly once with bilingual labels and hints`
  - `the five model-document view commands are mechanical-only`
  - `VIEWBASE needs one selected object; the other four take no selection minimum`
  - `the model views need an open drawing; VIEWPROJ/VIEWUPDATE/VIEWDETAIL/VIEWSECTION are document-scoped`
  - `the model view command builders compose the canonical typed lines`
  - `the Model Views tool store tracks one requested section and notifies subscribers`
  - `the Model Views ribbon rows, shell actions and tray panel are wired`
  - `the Help Center carries one action row per model view with its real hint`
  - `the Model Views panel owns the typed lines and submits through the one command funnel`
- 更新既有测试：
  - `mechanical-catalog.test.ts`：`NEW_ROWS`/`NEW_OWNERS` 追加 5 行（catalog 尾部
    精确断言 + mechanical-only/admission），新增
    `the model-document view commands have bilingual labels and hints without development wording`。
  - `mechanical-drawing-views-buttons.test.ts`：`DRAWING_VIEW_ROW_IDS` 13→18，
    新增 `the Drawing Views panel carries the five model-document view action rows`。
  - `drawing-domain.test.ts`：drawing tray kind 精确列表加入
    `['drawing.model_views', 'drawingModelViews']`。
  - `view3d.test.ts`：`DOCUMENT_SCOPED_COMMANDS` 固定列表与
    `setCommandCatalog` 名单追加 `VIEWPROJ`/`VIEWUPDATE`/`VIEWDETAIL`/`VIEWSECTION`。
  - `entries-exactly-real.ts`、`mechanical-help-simplified.test.ts`、
    `mechanical-help-center-fallback.test.ts`、`mechanical-simplified-commandmanager.test.ts`、
    `mechanical-balloon-stack-ui.test.ts`、`mechanical-drawing-annotate-buttons.test.ts`：
    帮助计数 181→186，38→43，48→53，可见列表插 5 行。
  - `fixtures/mechanical-2024.json`：`tray` 在 `drawing.view_palette` 后加
    `drawing.model_views`（27→28）。
  - 44 个 i18n 计数文件 + `ui-copy-clean-batch5/10.test.ts`（见 §1.4）。
- 无 Rust 测试改动（未改 `.rs`）。

## 3. 实际运行（本 lane）

| 命令 | 结果 |
|---|---|
| `python3 scripts/check-i18n.py` | **PASS**：11567 keys，2 catalogs，key/占位一致，静态引用可解析 |
| `python3 scripts/check-file-size.py` | **PASS**（9452 code files ≤1000 行；新文件 `model-view.ts` 175、`model-view-tool.ts` 74、`ModelViewPanel.tsx` 266、`viewbase-ui.test.ts` 314） |
| `python3 scripts/check-file-naming.py` | **PASS** |
| `python3 scripts/check-command-docs.py` | **PASS**：0 mismatches（914/5/2/326 selectors） |
| `python3 scripts/check-architecture.py` | **PASS**（42 packages） |
| `node --test test/viewbase-ui.test.ts test/view3d.test.ts`（在 `apps/desktop-ui`） | **20 passed / 0 failed** |
| 17 个直接相关测试文件（`mechanical-catalog`、`mechanical-drawing-views-buttons`、`drawing-domain`、3 个 mechanical-help 测试、`mechanical-balloon-stack-ui`、`mechanical-drawing-annotate-buttons`、`viewbase-argument`、`viewdetail-viewsection-argument`、`pending-copy`、`domain-ribbon-placement`、`mechanical-domain`、`mechanical-entrypoints`、`command-domains`、`command-suggestions`、`commands`） | **169 passed / 0 failed** |
| `node --test test/ui-copy-clean-batch5.test.ts test/ui-copy-clean-batch10.test.ts` | **7 passed / 0 failed** |
| 合并上述 21 个文件（含 `viewbase-ui`/`view3d`/ui-copy 两批）终态复跑 | **196 passed / 0 failed** |
| 8 个 tray/ribbon 相关测试（`mechanical-symbol-tool`、`concept-tray-submenu`、`extrude-cut`、`mechanical-insert-component`、`mechanical-mirror-component`、`mechanical-sketch-fillet`、`mechanical-sketch-chamfer`、`structural-member`） | **75 passed / 0 failed** |
| 全量前端测试分批扫描（976 个 `test/*.test.ts`，`node --test --test-concurrency=4`，每批 40 个） | 可运行的测试无新增断言失败；失败均为环境限制：worktree **未安装 `node_modules`**，导入 `react` 等的文件 `ERR_MODULE_NOT_FOUND`（未执行其断言）；另 `bundled-plugins.test.ts` 因该 worktree 的 `plugins/tch/plugin.json`、`plugins/ai-agent/plugin.json` 缺失而失败（`at least one decoder`）。 |

- 说明：`node --test` 直接运行 TypeScript（Node v24 type stripping），不经过
  `npm`/`tsc`/Vite；未修改任何构建产物。

## 4. NOT RUN / 边界

- **NOT RUN**：`cargo test`/`cargo check`/`cargo build`/`cargo clippy`/`cargo fmt`
  （本 lane 未改 `.rs`，且被禁止）；`npm test`/`npm run build`；`tsc --noEmit`
  （受禁 + 无 `node_modules`）；`vite build`；真实桌面/Web 宿主渲染与点击走查；
  截图/DOM/像素/性能证据；Windows/macOS/Android/iOS/Web 载体。
- 已知边界（UI 不掩盖）：
  - `VIEWDETAIL`/`VIEWSECTION` 是父视图投影平面内的二维裁剪（圆盘/半平面），
    不是 3D 实体半空间/深度剖切；`VIEWSECTION` 无剖面线/hatch，`ANGLE` 是
    剖视平面内旋转而非剖面线角（hint 已写明）。
  - 视图静态不关联：模型修改后必须运行 `VIEWUPDATE`（hint 已写明）。
  - 面板不做纸张/选择预校验：`VIEWBASE` 无选择时由宿主 `viewbase.selection`
    拒绝并在面板错误区原样显示；非纸张布局由 `drawing.no_sheet` 拒绝。
    前端命令行的 `VIEWBASE` 前置条件为选择≥1（`SELECTION_REQUIREMENTS`）。
  - 面板按钮不自动填入方向/坐标默认以外的参数；`VIEWUPDATE` 无参直接派发。
  - `VIEWBASE`/`VIEWPROJ`/`VIEWDETAIL`/`VIEWSECTION` 的 `SCALE`/`ANGLE` 字符串
    由构造器规范化（`Number` 后 `String`），不改变宿主语义。
  - 未新增或修改 `.ymodel` minor、记录表格式、Rust 命令/参数/拒绝表。
- 未改 `docs/command-conformance/catalog.json`/`catalog-status.json`（历史生成物，
  非本 lane 门禁；R61 已同样保留）。

## 5. 主控合并注意点

1. **i18n 增量 +13，11554→11567**：与其它 lane 的键增量叠加；合并后统一键数并
   重跑 44 个计数文件、`ui-copy-clean-batch5/10` 的 `LABEL_COUNT/HINT_COUNT/
   LABEL_DIGEST`。摘要必须用 `labelDigest` 的 Node 实现（`JSON.stringify(entries)`
   排序）重新计算，不能手抄。
2. **Help Center 计数**：181→186、38→43、48→53 与可见列表 5 个 action 位置
   （`DRAWVIEW STANDARD` 后、`VPORTS` 前）依赖当前 mechanical ribbon 行序；其它
   lane 若增删 Drawing/Markup 行需重算并调整列表。
3. **tray fixture 行序**：`drawing.model_views` 插在 `drawing.view_palette` 之后
   （不追加到末尾）；`mechanical-2024.json` 的 `tray` 同步。尾部位置断言
   （`extrude-cut`、`mechanical-insert-component` 等 `length - N`）因此保持成立。
4. **view3d.test.ts 固定列表**：`DOCUMENT_SCOPED_COMMANDS` 与
   `setCommandCatalog` 名单都追加了 `VIEWPROJ`/`VIEWUPDATE`/`VIEWDETAIL`/
   `VIEWSECTION`；`VIEWBASE` 只在 `SELECTION_REQUIREMENTS`（配合
   `SELECTION_REQUIREMENTS` 的 row 测无文档/无选择两种答案）。
5. **catalog 尾部**：5 行追加在 `INTERFERE` 之后；`mechanical-catalog.test.ts` 的
   `NEW_ROWS` 尾部精确断言同步。若其它 lane 往 `catalog-mechanical.ts` 追加行，
   需按合并后顺序调整 `NEW_ROWS`。
6. **mechanical 域归属**：5 条命令此前是共享基座，现在 mechanical-only；若其它
   lane 的测试在 `cad2d`/`bim`/`concept` 域准入它们，需要同步为
   `command.domain`。
7. `_ymodel` minor / `CommandId` / `RefusalId` / `ARGUMENT_SELECTORS` /
   前端 `ARGUMENT_COMMANDS`（仍 444）/ `CommandId` 计数**均未改动**。
8. 插件侧命令归属镜像（`plugins/ai-agent` 子模块）不在本 lane 范围，未同步
   mechanical 新增 5 条 ownership；如插件需要按域过滤，请主控决定是否补镜像
   （不影响本仓库前端准入）。
