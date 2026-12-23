# 概念域 SketchUp 风格 UI 第十五轮（2026-12-23）

本轮 4 个并发 worktree lane：Scenes 面板纯大小写重命名确认修复、Scene Tabs 右键菜单、
View 菜单 Section Plane 真实命令子菜单、Instructor「了解更多…」打开本地帮助中心当前
工具。主控合并、修复测试断言、运行前端测试/构建/门禁，并在真实 Linux 宿主截图/探针
审阅。

**证据边界**：运行了 `npm test`（tsc 多 tsconfig + Node 契约）、`npm run build`、i18n /
file-size / file-naming 门禁、`cargo build -p app-linux --bin yacr --features
tauri/custom-protocol --locked`，以及真实 Linux Wayland + Quadro P620 的 1920×1011 合成
整窗截图与合成 DOM/IPC 探针（非真实鼠标/键盘）。没有参考截图逐像素 diff、真实 OS
鼠标/键盘/拖拽、DPI 缩放或其它平台运行时验收；Windows/macOS/Android/Web **NOT
VERIFIED**；无真实 WebView 重启；本轮无 Rust 改动，未运行 Rust 定向测试。

## 1. Scenes 面板纯大小写重命名确认修复（scenes-case）

- `tray-display-bodies.tsx` 的 ScenesBody 重命名确认从单纯的
  `findSceneName(new)`+`findSceneName(old)===null` 改为复用 `scene-tabs.ts` 的
  `sceneRenameStoredName(answer.scenes, current.name, current.renameTo)`：普通改名要求
  新名存在且旧名消失；纯大小写改名（如 `Plan`→`PLAN`）按 helper 检查存储拼写等于请求
  拼写，避免 host 大小写不敏感表导致仍在面板中显示 unconfirmed；成功仍先
  `setProblem(null)`→`renameActiveScene(documentLabel, current.name, stored)`→
  `setRenaming(...)`→清 draft→`syncActiveSceneScenes`，失败/未确认/异常保留编辑器与宿主
  原话、不假成功。新增 import 自 `scene-tabs.ts`；未改 scene-tabs/scenes-panel/Rust/CSS/
  i18n。新增测试 3 个（普通/纯大小写/部分写/陈旧列表确认、active rekey 仅匹配旧名、
  失败/未确认/transition failed/read catch 保留编辑器），并更新源码断言为共享 helper。
- **边界**：tray-display-bodies.tsx 恰为 1000 行上限（后续再增需先拆分）；纯大小写按
  helper 语义不额外要求旧名不在（旧拼写陈旧列表返回 null）；未做真实 DOM/WebView 点击。

## 2. Scene Tabs 右键菜单（scene-tab-menu）

- `ConceptSceneTabs.tsx`/`scene-tabs.ts`：真实 tab 上右键（onContextMenu）打开受控浮层，
  空白/+ 不弹、rename 编辑中不弹、pending/禁用时按模型处理；右键不 restore、不改 active，
  并清除 400ms 待触发单击 restore 定时器。菜单模型纯函数
  `buildSceneTabMenu/sceneTabMenuItems/sceneTabDeleteConfirmMenu/SCENE_TAB_MENU_{ITEMS,
  SECTIONS,CONFIRM_ITEMS}`，分组：scene（恢复、更新）+ edit（重命名、删除），带分隔线：
  - 恢复：`SCENE RESTORE <name>`，复用 submitAction 同一 restore handler。
  - 更新：仅 active（activeName===row.name）且 canScene/ready/非 busy/非 renaming/名字合法
    时启用，`SCENE SAVE <active>`（经 sceneUpdateCommand）；非 active 禁用+中性 title
    `menu_update_inactive`；接受后只清 pending+刷新、不改 active。
  - 重命名：复用 beginRename 行内编辑（双击/F2 不回归）。
  - 删除：先切 confirmDelete 阶段（同一浮层显示“删除场景“{name}”？+确认/取消”，
    `SCENE DELETE <row>` 经 sceneDeleteCommand）；确认才派发；取消/Escape/Tab/点击外不删；
    成功后等新鲜 cad_scenes 确认行消失，未消失报 delete_unconfirmed，syncActiveSceneScenes
    清被删 active，非 active 删除保留 active。
- `sceneTabsFailureText` 扩展 update/delete 的 host/result/unconfirmed 文案；浮层复用
  `commands/context-menu.ts` 的 `placeContextMenu`/`nextEnabledIndex`/`edgeEnabledIndex`
  与 Outliner 菜单语义（role=menu/menuitem、aria-label/activedescendant/disabled、focus root、
  Escape/Tab 关闭并 focus 回 tab trigger、点击外/blur/resize/scroll 关闭、无 backdrop、
  Enter/Space 仅 enabled 执行；动作后关闭并回焦点，进入 rename 编辑器除外）；唯一
  `shell.submitCommand`/`readScenes(invoke)`；无直接 cad_command/新 IPC/Rust/window.confirm。
- 新增 14 个 `concept.scene_tabs.*` key；新增 `concept-scene-tab-menu.test.ts`（502 行），
  更新 scene-tabs/rename 测试。**边界**：右键不改 active（避免误触）；pending/无命令时
  tab disabled 可能不打开；scene-tabs.ts 与 scenes-panel.ts 存在 ESM 循环引用（仅函数调用，
  无顶层引用；测试/tsc 已通过）；未做真实 DOM/WebView 鼠标验证。

## 3. View 菜单 Section Plane 真实命令（section-menu）

- `menus.ts` 的 `VIEW_DISPLAY` 中 `SECTIONPLANES` 改为带 `variants` 的父项：父项保留
  id/labelKey/command `SECTIONPLANE`（裸 toggle 仍供 band 模型、命令目录、快捷键、Help
  Center 识别）；子菜单 5 项严格为 `SECTIONPLANE ON/OFF/TOGGLE/LIST/CLEAR`，全部为真实
  command，无 pending/action/standardView/label/activeKey，不含 `SET`（需 origin+normal，
  命令行 `SECTIONPLANE SET ...` 仍由现有 grammar/host 支持；菜单不伪造坐标）。View>Display
  仍 <7 项为 inline section，`SECTIONPLANES` 在菜单中为子菜单行；父项 command 在 band/
  catalog/shortcuts/Help 保留，菜单里由 `TOGGLE` 子项承担裸 toggle；无新 Rust/IPC。
- 新增 5 个 i18n 标签（`concept.tool.section_plane_on/off/toggle/list/clear` 中英）：
  显示/隐藏/切换/列出/清除剖切平面；无品牌/开发词。测试扩展 `section-plane.test.ts`
  （grammar 5 参数 admitted、admitCommandText 唯一漏斗、View>Display 结构、选项集精确无
  SET、父子快捷键不重复、Help/快捷键收集父+5、文案）；更新 `concept-menu-completeness`/
  `concept-menu-toolbar-admission`/`concept-domain` 递归包含 variants，并修正递归后带
  参数变体命令（EXPORT DXF/ZOOM WINDOW 等）用基础选择器校验的 token 断言。
- **边界**：父项在菜单中点击展开子菜单，不直接 invoke 裸命令；无 plane 时 ON/OFF/TOGGLE
  由 host 返回真实错误原话；未做真实运行时/视觉验收。

## 4. Instructor「了解更多…」打开本地帮助中心当前工具（instructor-help）

- `help.ts` 导出 `conceptHelpEntryForToolKey(toolKey)`：用 `CONCEPT_COMMAND_TOOL_KEYS` 反查
  tool key→command（trim+小写），仅当 command 在真实 `CONCEPT_HELP_ENTRIES` 中存在才返回
  entry；`instructor-panel.ts` 新增 `instructorHelpCommand(tool)`（无活动工具/未知/无
  command 映射→null）。
- `InstructorPanel.tsx`：“了解更多…”改为 `disabled={helpCommand === null}`，禁用时保留中性
  title `concept.instructor.learn_more_unavailable`；可链接时 onClick 调
  `openConceptHelpDialog(helpCommand)` 并加 `aria-haspopup="dialog"`；上一步/下一步/媒体
  占位/只读结构不变；无 href/外链/直接 invoke。`help-dialog.ts` 的 `openConceptHelpDialog
  (command?)` 支持只接受真实 command（规范化），无参兼容原行为；fresh open 未知/无参回
  首页（command=null），已开同 command 不通知，已开不同合法 command 替换，已开非法输入
  保持当前，关闭清空；新增 `conceptHelpDialogCommand()` snapshot。`ConceptHelpDialog` 用
  useSyncExternalStore 读 command，打开/切换深链清 `category='all'`/`query=''`/error 并选中
  对应工具，选中行 scrollIntoView nearest（保持搜索框 focus）；搜索/分类/实时快捷键/空态/
  Escape/focus 恢复/Run Tool 唯一 submit 漏斗保持。
- 测试扩展 `concept-help-center.test.ts`/`concept-utility-panels.test.ts`：tool key→help
  全映射/未知、Instructor→store 集成、深链合法/非法/无参/重复/关闭清空、组件源码/无
  invoke/无外链、Learn more 启用/禁用/单 onClick/导航仍 disabled 等。**边界**：仅
  `CONCEPT_COMMAND_TOOL_KEYS` 中交互工具可链接；select/draw.copy/draw.arc3point 无映射
  保持禁用；active 但无映射禁用；未做真实 DOM/WebView 点击。

## 5. 集成修复与最终验证

- 合并后修复 4 处测试断言（均测试调整，未放宽行为）：
  - `concept-scene-tab-menu.test.ts` 品牌扫描误命中 CSS 头注释既有
    `sketchup-2026-scene-tabs.json` → 去注释后扫描；
  - `concept-scene-tab-rename.test.ts` 旧单行 scenes-panel import 断言 → 多行 import 正则；
  - `concept-scene-tab-menu.test.ts` 无 `cad_command` 断言误命中源码头注释 → 去注释后
    检查实际调用；
  - `concept-domain.test.ts` 递归 variants 后 `EXPORT DXF` 被整串与 catalog id 比较 →
    用 `splitCommandText` 检查整串或基础选择器（仍拒绝未知基础名）。

```text
(cd apps/desktop-ui && npm test)
  PASS: tsc（多 tsconfig）+ Node tests 4411 passed / 0 failed

(cd apps/desktop-ui && npm run build)
  PASS: vite build（dist/assets/index-ml0OmWoF.css 687,643 B；index-BUSqZgfr.js 4,258,301 B）

python3 scripts/check-i18n.py       PASS: 10382 keys（2 catalogs，键/占位符一致）
python3 scripts/check-file-size.py  PASS: 6508 code files, limit 1000 lines
python3 scripts/check-file-naming.py PASS
cargo build -p app-linux --bin yacr --features tauri/custom-protocol --locked  EXIT 0
```

新增/更新测试与 fixtures：`concept-scenes-panel.test.ts`、
`concept-scene-tab-menu.test.ts`、`concept-scene-tabs.test.ts`、
`concept-scene-tab-rename.test.ts`、`section-plane.test.ts`、
`concept-menu-completeness.test.ts`、`concept-menu-toolbar-admission.test.ts`、
`concept-domain.test.ts`、`concept-help-center.test.ts`、
`concept-utility-panels.test.ts`。

## 6. 真实 Linux 宿主截图与探针审阅

用内嵌当前 dist 的 `app-linux` debug `yacr`（Wayland native-below、Quadro P620 / Vulkan /
Mailbox），合成 DOM/IPC 脚本打开界面并回读；`YACR_PROBE_CAPTURE_FULL` 产出 1920×1011
合成整窗截图并人工查看（不提交）：

- **Scene Tabs 右键菜单**：`SCENE SAVE Overview` 后对 tab 派发 contextmenu，显示“恢复场景/
  更新场景（disabled，因为该场景尚未激活）/重命名/删除场景”，分隔线、菜单定位正常。
- **本轮此前已得到的端到端探针证据**（在 round 13/14 binary 及本轮 binary 上）：
  - Help Center 选择“直线”→运行工具：`tool: "draw.line"`，dialogGone:true，确认
    运行工具经真实漏斗激活工具并关闭窗口；
  - Model Info File 自定义属性：输入 属性名称 ProbeKey/属性值 ProbeVal → 添加 → 应用，
    `cad_status.documentProperties.custom` 回读 `[{name:"ProbeKey",value:"ProbeVal"}]`；
  - Scenes 面板与 Scene Tabs 重命名（round 13/14）已分别通过 UI 探针验证 `cad_scenes`
    列表更新（Overview→Renamed View；tabs→Tab Renamed）。
- Instructor「了解更多…」、Section Plane 子菜单、Scene Tabs Delete 确认未做真实 DOM 点击
  验收，由 Node 契约/源码断言覆盖，仍 NOT VERIFIED；前几轮界面回归正常，无 AI 插件失败
  模态。

**NOT VERIFIED / 未实现边界**：无参考截图自动像素 diff；无真实 OS 鼠标/键盘/拖拽、
DPI/缩放或其它平台运行时验收；无真实 WebView 重启验收；ScenesBody 文件 1000 行上限；
Scene Tabs 右键不改 active/3 项右键 pending 语义/ESM 循环引用仅函数调用；Section Plane
菜单不含 SET（需坐标，仍命令行可用）；Instructor 仅可映射交互工具链接，其余禁用；
未运行全量 Rust/clippy/wasm 门禁。
