# 概念域 SketchUp 风格 UI 第十一轮（2026-12-23）

本轮 4 个并发 worktree lane：Preferences 额外真实设置（格式通知/支持路径）、Entity Info
更多真实可写属性、应用内帮助中心、Chrome 小完善（Shift+S 聚焦搜索/托盘位置卸载 flush）。
主控合并、修复类型/测试问题、运行测试/构建/门禁，并在真实 Linux 宿主截图审阅。

**证据边界**：运行了 `npm test`（tsc 多 tsconfig + Node 契约）、`npm run build`、i18n /
file-size / file-naming 门禁、`cargo build -p app-linux --bin yacr --features
tauri/custom-protocol --locked`，以及真实 Linux Wayland + Quadro P620 的 1920×1011 合成
整窗截图人工审阅（截图不入库）。没有许可参考截图的逐像素 diff、真实 OS 鼠标/键盘/
拖拽、DPI 缩放或其它平台运行时验收；Windows/macOS/Android/Web **NOT VERIFIED**；
无真实 WebView 重启验收。

## 1. Preferences 额外真实设置（prefs-extras）

- General「消息」分组新增真实复选框 `显示格式转换通知`（键 `formatNoticeEnabled`，bool；
  hint 说明关闭后不再显示其它格式文件打开提示）；读取/OK 写/回读确认沿用现有
  `settings` 基线/草稿/逐 key 写模式。
- Files 页新增独立 `ConceptPreferencesFilesPage.tsx`：真实“支持文件搜索路径”列表
  （`supportFileSearchPaths`，string[]）——可滚动路径列表、输入框 + 添加、每行移除、
  上移/下移；添加时 trim、拒绝空白/控制字符/重复；错误中性本地化（`role=alert`）；
  OK 仅在列表变化时写一次完整有序数组并按顺序回读确认；Cancel/X/遮罩丢弃草稿。保留
  原有禁用文件位置/Browse 行。
- 新 `preferences-files.ts`（路径可用性/添加校验/本地化错误）与
  `preferences-settings.ts`（每 key 精确读回比较，数组按顺序；等待/失败/stale 语义）；
  `preferences-draft.ts` 扩展为四项真实设置（recoveryInterval/zoomWheel/formatNoticeEnabled/
  supportFileSearchPaths）；`ConceptPreferencesDialog.tsx` 用
  `settleConceptPreferencesSettings` 确认。i18n +12（`concept.preferences.*`）；扩展
  `concept-preferences-settings.test.ts`，新增 `concept-preferences-files.test.ts`，更新
  preferences 相关测试。**边界**：读取失败时真实设置控件禁用、OK 仅提交本地 toolbar
  草稿（不伪造设置成功）；缺失/非法 key 保持 null/禁用；支持路径是本应用查找支持文件
  所用的真实设置（并非官方文件位置目录的替身），无原生目录选择器/浏览按钮；路径操作仅
  本地草稿，OK 才写。

## 2. Entity Info 更多真实可写属性（entity-props）

- 新增 `entity-info-attributes.ts` 纯逻辑 helper（396 行）；`entity-info.ts` 的
  `EntityInfoAttribute` 增加 `options: readonly string[]`（host row 原样透传）；
  `EntityInfoPanel.tsx` 的“其他属性”区将 host 可写且属于 `SUPPORTED_KEYS` 的四行接入
  真实编辑（`layer` 仍由 Tag 专用控件处理、不重复）：
  - `color`：受控文本输入（host grammar：`ByLayer`/`ByBlock`/`aci:N` 0..256/`#RRGGBB`；
    原生 color input 无法无损表达符号/ACI，故用带本地校验文本；保留预览色块）。
  - `linetype`：仅当 host row `options` 非空时真实 `<select>`（真实线型表名 +
    ByLayer/ByBlock），若当前值被 host 256 上限截出则把真实当前值补入选项；否则受控
    文本输入。
  - `lineweight`：仅当 row `options` 非空时 `<select>`（host 规范 mm 列表 +
    ByLayer/ByBlock/Default），否则文本。
  - `transparency`：文本输入，grammar 为精确 ByLayer/ByBlock 或 0..90 整数百分比。
  - 其余行只读；mixed/`editable=false`/空值/当前值不符合 grammar 退回只读 + 中性 title；
    不新增假字段/假选项。
- 写入统一走 `shell.applySelectedProperty(key, value)`（不新增 IPC/无直接 invoke；不
  trim/改写值，按 host grammar 原样发送），不乐观写值；只有 host 同一 key 行回显且经
  规范化等价后确认（覆盖 color `#ff0000`↔`aci:1`、ACI 0/256↔ByBlock/ByLayer、hex 大小
  写、完整 ACI palette（镜像 host `aci.rs`，测试对照 Rust 表）、lineweight `1`↔`1.00`、
  ByLayer 大小写、transparency `05`↔`5`、linetype 大小写等）；单属性 single-flight：
  写期间所有可编辑属性控件禁用 + aria-disabled/aria-busy；等待 host 状态回显，新出现的
  `property.*`/`popup.*` 错误原话经 `attr_write_failed {reason}`（role=alert，raw 进
  title）显示；8 次轮询/3s 超时显示 `attr_unconfirmed` + 重试；选择/文档切换
  （documentLabel+selectionKey）清空未确认写/失败/草案并返回 selection_changed 不误确认。
- 新增 6 个 `concept.entity_info.attr_*` key；新增 `concept-entity-info-props.test.ts`
  （587 行，含 host grammar/Rust 表对照）。Tag 既有逻辑/文案/标记未改。**边界**：Tag 与
  属性写各自 single-flight、未互相禁用（低概率状态 error 归属可能串扰）；lineweight 文本
  回退（非 host 常规路径）本地校验保守；unconfirmed 可重试，host refusal/local invalid
  通过 Enter/blur 或重新选择提交；未做真实 DOM/WebView 点击验收。

## 3. 应用内帮助中心（help-center）

- 新 `help.ts`：从真实 `CONCEPT_TOOLBAR` / `CONCEPT_MENUS` 的可执行 command 项（含 variants，
  去重）、`CONCEPT_TOOL_HINTS`、`CONCEPT_COMMAND_TOOL_KEYS`、默认快捷键与用户覆盖生成帮助
  目录；不进入 pending/action/standardView/setView/未知/假命令；分类为 全部工具/绘图/
  编辑/视图/文件/键盘快捷键；搜索覆盖当前语言 label、hint、命令 token、快捷键（大小写
  不敏感）；提供 Run Tool 门控纯函数。
- 新 `help-dialog.ts`（chrome-local open/close store）与 `ConceptHelpDialog.tsx` +
  `concept-help.css`：分类导航、搜索框、结果列表、详情（真实名称/说明/当前快捷键/命令名/
  “运行工具”）、空态/错误态、Escape/遮罩/关闭/焦点恢复/aria；快捷键随覆盖 store 实时
  更新（`useSyncExternalStore`）；“运行工具”仅在 `shell.canCommand(command)`、非 busy、
  有文档时启用，点击经唯一 `shell.submitCommand(command)`，异常显示原话、成功后关闭
  帮助中心（失败不显示成功文案）；搜索过滤真实数据；无假文章/外链/截图/在线教程。
- `menus.ts` 的 `HELPCENTER` 从 pending 改真实 action（`SHELL_ACTIONS.conceptHelp` +
  `PANEL_ACTIONS.conceptHelp = openConceptHelpDialog`）；`ConceptDialogs` 挂载
  `<ConceptHelpDialog />`；官方 Help 菜单顺序保持（HELPCENTER、ABOUT、SHORTCUTS）；
  fixture pending 移除 HELPCENTER，剩余 6 个（HIDDENGEOMETRY、EXTENSIONWAREHOUSE、
  WAREHOUSE3D、COLLABORATIONBAR、COMPONENTOPTIONS、COMPONENTATTRIBUTES）。i18n +23 个
  `concept.help.*` 中英 key；新增 `concept-help-center.test.ts` + fixture；更新菜单
  completeness/domain truth/fixture。**边界**：本地帮助仅覆盖有真实 command 的工具与
  快捷键，无在线帮助/外部文档/截图/教程；未做真实 DOM/WebView 点击验收。

## 4. Chrome 小完善（chrome-polish）

- **Shift+S 聚焦搜索**：`shortcuts.ts` 新增 `kind:'search'` 与 `isConceptSearchShortcut`；
  仅在非 typing/popup/textStep/gripDrag/IME、且无 Ctrl/Alt/Meta 时把 Shift+S 解析为
  search；默认表未改（S 仍 SCALE、Shift+Z 仍 FIT、Shift+S 不进入命令派发表）；
  `ConceptShortcuts.tsx` 在该结果只 `preventDefault()` + `focusInfoCenterSearch()`，并在
  window capture 阶段注册只处理 Shift+S 的监听并 `stopPropagation()`，避免 shell 命令行
  type-ahead 抢走可打印 Shift 键/残留字符；本地 `[aria-modal="true"]` 视为 popup 上下文；
  监听卸载移除。`InfoCenter.tsx` 导出 `INFO_CENTER_SEARCH_INPUT_ID =
  'infocenter-search-input'` 与安全 `focusInfoCenterSearch()`（无 document、元素缺失/
  disabled/hidden/零 rect 时安全返回 false；focus + select；try/catch）；输入框加稳定 id，
  搜索语义/建议/键盘处理未改。
- **托盘位置卸载 flush**：`tray-layout.ts` 复用既有 `flushConceptTrayLayoutPersistence()`，
  新增 `installConceptTrayPersistenceFlush(host?)`（`pagehide`/`beforeunload` → flush；
  幂等 cleanup 先移除两监听再 flush 一次；无 host 时仅 typeof window 安全使用；null 禁用）；
  `ConceptDialogs` 新增 `useEffect(() => installConceptTrayPersistenceFlush(), [])`；
  存储格式/校验/新 key 未改。新增 308 行 `concept-chrome-polish.test.ts`（Shift+S 解析/
  守卫/默认表、InfoCenter id/helper 源码、fake host+storage pagehide/beforeunload/teardown
  flush 最新浮动/自定义托盘位置含 coalesce 断言、无 window/storage 安全、host effect 源码
  等）；更新受影响快捷键/状态栏测试。
- **边界**：Shift+S 在无标题栏/移动端/clean screen 时聚焦 no-op；用户若把某命令自定义为
  Shift+S，仍优先作为搜索聚焦（未改编辑冲突拒绝）；托盘 flush 仅存在 pending 位置写入时
  落盘；StrictMode effect 安装→清理(flush)→再安装，任一时刻只保留一组监听；真实 DOM
  焦点/键盘顺序未做 WebView 验证。

## 5. 集成修复与最终验证

- `tsc` 失败：`help.ts` 的 `HelpDraft.icon` 为 `string` 不能赋给
  `ConceptHelpEntry.icon: IconName` → lane 把 `HelpDraft.icon` 改为 `IconName`。
- `npm test` 失败 3 处：`concept-chrome-polish.test.ts` 误断言整个 `tray-layout.ts` 不含
  `localStorage`（round 8 持久化后已引用）→ 收窄到 flush helper 函数体不含存储访问/键；
  `concept-statusbar.test.ts` 的官方默认键表期望 Shift+S 为 none → 按设计改为
  `{kind:'search'}`；`concept-help-center.test.ts` 查询串 `'hideos'` 不是
  `'hideobjects'` 的连续子串 → lane 改为 `'hideobj'`（实现已把 command token 纳入搜索，
  未放宽断言）。复测全绿。

```text
(cd apps/desktop-ui && npm test)
  PASS: tsc（多 tsconfig）+ Node tests 4316 passed / 0 failed

(cd apps/desktop-ui && npm run build)
  PASS: vite build（dist/assets/index-vITSMGy0.css 677,581 B；index-kE4C98FG.js 4,206,918 B）

python3 scripts/check-i18n.py       PASS: 10292 keys（2 catalogs，键/占位符一致）
python3 scripts/check-file-size.py  PASS: 6497 code files, limit 1000 lines
python3 scripts/check-file-naming.py PASS
cargo build -p app-linux --bin yacr --features tauri/custom-protocol --locked  EXIT 0
```

新增/更新测试与 fixtures：`concept-preferences-files.test.ts`、
`concept-preferences-settings.test.ts`、`concept-preferences-dialog.test.ts`、
`concept-workspace-prefs.test.ts`、`concept-entity-info-props.test.ts`、
`concept-help-center.test.ts` + `sketchup-2026-help-center.json`、
`concept-chrome-polish.test.ts`、`concept-statusbar.test.ts`、
`concept-menu-completeness.test.ts`、`domain-round50-truth.test.ts`、
`sketchup-2024-concept.json` 等。

## 6. 真实 Linux 宿主截图审阅

用内嵌当前 dist 的 `app-linux` debug `yacr`（Wayland native-below、Quadro P620 / Vulkan /
Mailbox），合成 DOM 脚本打开各界面；`YACR_PROBE_CAPTURE_FULL` 产出 1920×1011 合成整窗
截图并人工查看（不提交）：

- **Help Center 对话框**（Help > 帮助中心）：标题“帮助中心”，左侧分类（全部工具/绘图/
  编辑/视图/文件/键盘快捷键），搜索框“搜索工具和快捷键”，中间真实工具列表（橡皮擦/直线/
  自由绘制/圆弧/2 点弧形/扇形/矩形/旋转矩形/偏移/移动/旋转/缩放/镜像/卷尺/颜料桶…，右侧
  显示真实快捷键 E/L/F/A/R/O/Q/S/T/B 等），右侧详情（橡皮擦：快捷键 E、命令 ERASE、
  “运行工具”按钮、暂无补充说明中性提示），底部“本地工具与快捷键参考”；布局正常未溢出。
- **Preferences 常规页**：新增“消息 → 显示格式转换通知”真实复选框（未勾选）及提示“关闭后
  不再显示打开其他格式文件时的提示。”；现有自动保存 60 秒、其它禁用项/确定/取消保持。
  （合成脚本点击了顶栏“文件”而非 Files 页签，故未取得 Files 页截图；Files 页新支持路径
  列表由 Node 测试/源码契约覆盖，真实 DOM 未验。）
- Entity Info 可写属性（颜色/线型/线宽/透明度）、Help Center 的“运行工具”真实点击、
  Shift+S 搜索聚焦、托盘 pagehide flush 未做真实 DOM/WebView/键盘验收，仍 **NOT
  VERIFIED**。
- 前几轮回归正常；无 AI 插件失败模态。

**NOT VERIFIED / 未实现边界**：无参考截图自动像素 diff；无真实 OS 鼠标/键盘/拖拽、
DPI/缩放或其它平台运行时验收；无真实 WebView 重启验收；Preferences 支持路径为本应用
真实设置、无原生目录选择器且与官方文件位置目录不同；Entity Info 仅 host 支持的 4 个
属性（layer 仍 Tag）+ 现有 Tag，Tag/属性写 single-flight 未互相禁用；Help Center 仅本地
真实工具/快捷键参考、无在线帮助/外链/截图/教程；Shift+S 聚焦搜索可能覆盖用户自定义
Shift+S 绑定、隐藏标题栏时 no-op；托盘 flush 仅 pending 位置写入；剩余 6 个 concept 菜单
pending 不伪造；未运行全量 Rust/clippy/wasm 门禁。
