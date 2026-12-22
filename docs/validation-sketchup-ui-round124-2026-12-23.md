# 概念域 SketchUp 风格 UI 第四轮（2026-12-23）

本轮 4 个并发 worktree lane：Entity Info、Components、Scenes、Outliner 四个默认面板的
官方版式与真实交互；主控合并、修复 Test 断言、运行测试/构建/门禁，并在真实 Linux 宿主
截图人工审阅。

**证据边界**：运行了 `npm test`（tsc 多 tsconfig + Node 契约）、`npm run build`、i18n /
file-size / file-naming 门禁、`cargo build -p app-linux --bin yacr --features
tauri/custom-protocol --locked`，以及真实 Linux Wayland + Quadro P620 的 1920×1011 合成
整窗截图人工审阅（截图不入库）。没有许可参考截图的逐像素 diff、真实 OS 鼠标/键盘、
DPI 缩放或其它平台运行时验收；Windows/macOS/Android/Web **NOT VERIFIED**。

## 1. Entity Info（实体信息）

- 新增 `apps/desktop-ui/src/domains/concept/EntityInfoPanel.tsx`、`entity-info.ts`、
  `concept-entity-info.css`；`tray-bodies.tsx` 的 `EntityInfoBody` 改为薄包装
  `<EntityInfoPanel />`。
- 版式按官方 Help「Inspecting an Entity」图（`entityinfo/image-entity-info-panel.png`）：
  摘要行（如 `AcDbLine（已选择 4 个）`）、Info/Controls 页签、预览块、Tag/Instance/
  Definition/Toggles/Type 字段、其他属性列表、底部“在属性面板中编辑”（既有
  `shell.runAction('properties')` 入口）。
- 真实数据：从 `selection.rows` 映射 layer/instance/block/type；其余行用
  `propertyRowLabel`/动态 label 原样显示；mixed/null 显示 `—`；未提供字段禁用/空态，
  不显示假值；Toggles 四个图标与 Controls 页签均为真实缺失能力的禁用/空态。无文档/
  空选择/无行文案本地化；无新增 IPC/Rust 命令。
- 新增 19 个 `concept.entity_info.*` 中英 key（摘要/页签/字段/状态）。**边界**：字段
  只读（编辑仍走 Properties）；无 Dynamic Components/Controls 数据；Dynamic Toggles
  仅占位；机械托盘的 `mechanical.properties` 也复用 `EntityInfoBody`，会呈现同结构
  （基础样式用共享 token，仅默认面板高特异性锁定参考色）。

## 2. Components（组件）

- 新增 `ComponentsPanel.tsx`、`concept-components.css`；`components.ts` 新增
  `COMPONENT_LIST_LIMIT`、`componentNameMatches`、`componentPanelRows`、
  `componentMonogram`、`componentActionGates`；`tray-bodies.tsx` 的 `ComponentsBody`
  改薄包装。
- 版式：顶部“模型中”集合头（真实组件总数 + 中性预览槽/首字母）、真实搜索框（大小写
  不敏感、trim、空查询、无结果提示）、组件行（名称/成员数/真实 Insert、Replace 选中）、
  底部“创建组件”名称输入 + 从选择创建、“设为唯一”；保留无选择/无名称/无文档/失败原话
  语义。
- 真实命令保留：INSERT、BLOCK、MAKEUNIQUE 经 `shell.runCommand`；REPLACECOMPONENT 保留
  既有 `invoke('cad_command')` 路径与宿主拒绝原话（`role="alert"`）；过滤仅前端筛选；
  列表仍只渲染 status.blocks 前 12 行，超过时显示真实总数/截断提示，搜索可命中全部。
- 新增 13 个 `concept.components.*` 中英 key；清理 `empty`/`replace_invalid` 旧开发
  口吻。**边界**：不伪造缩略图/组件库；不显示 Select/Edit/Statistics 页签；
  Create from selection 新增“无选择禁用”门控（行为收紧，宿主拒绝仍保留）；未命名块
  Insert/Replace 禁用并提示。

## 3. Scenes（场景）

- `tray-display-bodies.tsx` 的 `ScenesBody` 重写（DisplayBody/SoftenBody 未动），新增
  `scenes-panel.ts`、`concept-scenes-panel.css`。
- 版式：顶部工具栏真实 `+`（复用 `scene-tabs.ts` 的 `nextSceneName` 自动命名 +
  `sceneSaveCommand` + `shell.submitCommand`）、场景卡片列表（中性占位缩略图槽
  `role="img"` + “缩略图不可用”；真实名称与 `space · style · 3D`）、底部自定义名称
  保存入口、场景说明。行点击 `SCENE RESTORE`、删除先行内二次确认后 `SCENE DELETE`；
  复用 `sceneTabsBaseline`/`sceneTabsTransition` 确认新模式（等待新 `cad_scenes` 读回
  确认行出现/消失），失败显示真实原因/未确认，不假成功；loading/empty/error/truncated/
  no_document、保留旧行语义保持。激活态 chrome-local，确认后才点亮。
- 新增 15 个 `concept.scenes.*` 中英 key。**边界**：没有 Update Scene/Rename/Export/
  Animation/Play 假按钮；无真实缩略图；命令确认依赖宿主推送新状态与列表投影；
  场景标签栏（Scene Tabs）与本面板各自维护激活态，宿主不报告 active scene。

## 4. Outliner（大纲）

- `outliner-body.tsx`：新增搜索框（`type="search"`、aria-label、Escape 清空）、行 kind
  图标（group/app/drawing）、chevron 展开折叠图标、右侧眼睛可见性按钮（eye/eyeOff、
  aria-pressed、title）、选中/匹配/隐藏 class、无结果与过滤摘要提示；保留所有既有真实
  操作与命令路径（选择、展开折叠、改名、隐藏/显示、Show all、多选建组、拖拽归组、
  Remove from group、↑↓ 重排等，经 shell + selectBimEntities）。
- `outliner.ts` 新增纯 helper：`outlinerRowIcon`、`filterOutlinerRows`、
  `outlinerPanelRows`（大小写不敏感、空查询原样、保留匹配行+祖先/context、不伪造行、
  过滤时自动展开祖先且不修改原 collapse 集）；新增 `concept-outliner-panel.css`。
- 过滤期间拖拽归组/重排/折叠禁用并给出中性 `filter_paused` title，选择/重命名/隐藏
  显示/从分组移除/Show all/Group selected 仍可用；清空搜索恢复原折叠集。
- 新增 5 个 `concept.outliner.*` 中英 key。**边界**：过滤不保留匹配父行的不匹配子行；
  过滤时选择仍作用于完整真实 rows（可能包含过滤隐藏的已选行）；拖拽重构等排序动作
  在过滤期暂停；官方 Help 页 404 未下载到参考截图，度量按现有 tray fixture 与常见
  外观约定。

## 5. 集成修复与验证

- 合并后 `npm test` 出现 2 个测试断言问题，均由 lane 修复后复测通过：
  1. `concept-components-panel.test.ts` 的“不复制参考素材/品牌”正则命中了 CSS 注释中
     fixture 路径 `sketchup-2026-components-panel.json` → 改为剥离注释后的 CSS 再断言。
  2. `concept-outliner-panel.test.ts` 期望 `className="concept-outlinerpanel__toggle`，
     实际为 `"concept-outliner__toggle concept-outlinerpanel__toggle"` → 改为实际组合
     class 断言。
- 合并 i18n 时 Entity Info 与 Components 都插在 `concept.components.empty` 附近产生
  冲突，主控保留 Entity Info 全部新键 + Components 新 `empty` 文案，其它自动合并。
- 最终结果：

```text
(cd apps/desktop-ui && npm test)
  PASS: tsc（多 tsconfig）+ Node tests 4059 passed / 0 failed

(cd apps/desktop-ui && npm run build)
  PASS: vite build（dist/assets/index-DQzryij2.css 640.52 kB；index-vXGXCix8.js 4.06 MB）

python3 scripts/check-i18n.py       PASS: 10080 keys（2 catalogs，键/占位符一致）
python3 scripts/check-file-size.py  PASS: 6442 code files, limit 1000 lines
python3 scripts/check-file-naming.py PASS
cargo build -p app-linux --bin yacr --features tauri/custom-protocol --locked  EXIT 0
```

新增测试/fixtures：`concept-entity-info.test.ts` + `sketchup-2026-entity-info.json`、
`concept-components-panel.test.ts` + `sketchup-2026-components-panel.json`、
`concept-scenes-panel.test.ts` + `sketchup-2026-scenes-panel.json`、
`concept-outliner-panel.test.ts` + `sketchup-2026-outliner-panel.json`；既有
`concept-domain.test.ts`、`components.test.ts`、`scenes.test.ts` 等随实现更新并通过。

## 6. 真实 Linux 宿主截图审阅

用内嵌 dist 的 `app-linux` debug `yacr`（Wayland native-below、Quadro P620 / Vulkan /
Mailbox），合成 DOM 脚本打开各面板；`YACR_PROBE_CAPTURE_FULL` 产出 1920×1011 合成整窗
截图并人工查看（不提交）：

- **Entity Info**（`synthetic-four-lines.dwg` + `SELECTALL`）：显示
  `AcDbLine（已选择 4 个）`、Info/Controls 页签、Tag/Instance/Definition/Type 字段、
  开关图标、其他属性（对象 ID/句柄/空间/绘制顺序/起点/终点/长度/颜色/线型…）与底部
  “在属性面板中编辑”；布局与官方 Info 面板风格一致。
- **Components**（`house.skp`）：折叠面板展开后显示“模型中 0 个组件”、搜索框/过滤器
  与工具栏布局、创建组件/设为唯一分组和真实空态；没有伪造缩略图。该 SKP 的 blocks
  投影为 0，未能在截图中看到真实组件行（行渲染由测试/静态证据覆盖）。
- **Scenes**（`synthetic-four-lines.dwg` + 两个真实 `SCENE SAVE`）：顶部 `+` 与两张场景
  卡片（Overview / Street View，Model · SHADED，删除图标）、底部名称保存入口与场景
  说明均正常；Scene Tabs 仍显示两标签。
- **Outliner**（`house.skp`）：搜索框“搜索对象”、操作提示、新分组输入、带 kind 图标/
  眼睛/↑↓ 的真实行（SkpPreviewMesh #1..#9）正常渲染；无裁剪/溢出。
- 其余已实现对话框/工具栏/状态栏回归正常；无 AI 插件失败模态。

**NOT VERIFIED / 未实现边界**：无参考截图自动像素 diff；无真实 OS 鼠标/键盘、DPI/缩放
或其它平台运行时验收；Entity Info 为只读展示且 Controls/Toggles 为禁用/空态；
Components 搜索为前端过滤、状态投影仍只有前 12 行、无组件库/缩略图/Select-Edit 页签；
Scenes 无 Update/Rename/Export/Animation/Play、无真实缩略图、确认依赖宿主推新状态；
Outliner 过滤期间暂停排序动作且不保留不匹配子行；未运行全量 Rust/clippy/wasm 门禁。
