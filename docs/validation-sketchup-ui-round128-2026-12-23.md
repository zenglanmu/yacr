# 概念域 SketchUp 风格 UI 第八轮（2026-12-23）

本轮 4 个并发 worktree lane：托盘工作区 localStorage 持久化、工具栏偏好/自定义工具栏
持久化、Model Info File 真实编辑、Preferences Shortcuts 真实编辑。主控合并、修复
集成/测试问题、运行测试/构建/门禁，并在真实 Linux 宿主截图人工审阅。

**证据边界**：运行了 `npm test`（tsc 多 tsconfig + Node 契约）、`npm run build`、i18n /
file-size / file-naming 门禁、`cargo build -p app-linux --bin yacr --features
tauri/custom-protocol --locked`，以及真实 Linux Wayland + Quadro P620 的 1920×1011 合成
整窗截图人工审阅（截图不入库）。没有许可参考截图的逐像素 diff、真实 OS 鼠标/键盘/
拖拽、DPI 缩放或其它平台运行时验收；Windows/macOS/Android/Web **NOT VERIFIED**。
持久化只做了 Node mock-storage/模块重载契约验证，**没有真实 WebView 重启验收**。

## 1. 托盘工作区持久化（tray-persist）

- `tray-layout.ts` 把 hidden / order / floating / positions / 自定义托盘（id/name/
  panelIds/position/visible）/ trayStack 持久化到 chrome-local
  `localStorage['yacr.concept.trayLayout']`（version 1 显式扁平 JSON），不写文档、无新
  Rust/IPC。新增 `tray-storage.ts`：纯 serialize/parse、严格校验、storage 注入/清理测试
  hook、`reloadConceptTrayLayoutFromStorage()`、`flushConceptTrayLayoutPersistence()`。
- 校验/回退：原始字符串 ≤262144；JSON 对象 version=1；`order` 只接受当前面板集合（支持
  bare id 或 `{id}`），去重/丢未知/补缺失；`hidden` 只保留合法 id；所有权按
  `hidden > 自定义托盘 > floating > Default` 修复（隐藏移出自定义托盘、同一面板只归一
  第一个自定义托盘、floating 仅非隐藏非自定义已知面板）；自定义托盘 id 匹配
  `[A-Za-z0-9][A-Za-z0-9._-]{0,63}` 且排除 default/__proto__/constructor/prototype，
  重复 id/大小写不敏感重名丢弃，≤64 个，name 去控制字符/trim/≤64，panelIds 过滤未知/
  隐藏/重复/已归属，position 有限非负，visible 非 bool 回退 true；positions 只保留当前
  floating 的有限非负坐标；trayStack 去重并补齐；原型污染键忽略。
- 保存：所有 `publish()` 变更（隐藏/显示、重排/移动、浮动/dock/raise/位置、自定义托盘
  create/rename/delete/setTrayPanel/visible/raise/make tray 等）自动写最新快照；位置拖动
  150ms 尾防抖（其它状态变更立即写并取消 pending timer）；`resetConceptTrayPanels()` /
  Reset Workspace 取消待写并 `removeItem` 清键回默认；storage 缺失/抛错静默降级为内存
  会话；读损坏不主动回写（下次真实变更覆盖）；无跨标签页 `storage` 事件同步。
- 新增 `concept-tray-persistence.test.ts`（13 tests）与 hook；既有 tray 测试保持通过。

## 2. 工具栏偏好/自定义工具栏持久化（toolbar-persist）

- 新增 `concept-toolbar-storage.ts` 共享版本化 envelope 读写；`toolbar-prefs.ts` 持久化
  `hidden`（按内置 CHOICE_ORDER 归一）、`largeIcons`、`tooltips` 到
  `localStorage['yacr.concept.toolbars']`；`custom-toolbars.ts` 持久化
  `{toolbars:[{id,name,tools}],hidden}` 到 `localStorage['yacr.concept.custom-toolbars']`。
- 校验：version 1；内置 hidden 未知/重复丢弃；自定义 id `^custom\.[1-9]\d{0,14}$` 且
  唯一、name trim/≤64/无控制字符/大小写不敏感唯一（非法整条丢弃）、tools 只保留真实
  `CONCEPT_TOOLBAR` 非 pending 工具且去重（缺失/非数组回退空数组，允许空工具栏）、
  hidden 只保留已恢复 id 且按 toolbar 顺序、最多 100 toolbar/256 tools/256KiB；缺失字段
  补默认；损坏/旧版本/超长回退默认；storage 缺失/抛错静默内存降级。
- 首次访问懒加载（订阅/快照读取即恢复）；所有变更函数更新持久化；无变化（未知/非法/
  相同 rename/setTools/已可见 reset）不写不通知且保持 snapshot 身份；reset 语义同既有
  （Reset All 不删自定义、不碰 Options；Reset Workspace 通过 setter 逐项持久化）；
  加载后 nextSeq = 最大恢复 id + 1。新增测试 hook 与 `concept-toolbar-persistence.test.ts`
  （497 行）；现有 `concept-custom-toolbars.test.ts` 仅注释从 session-local 改 persisted。
- 无跨标签页 storage 同步；损坏数据不会立即回写清理。

## 3. Model Info > File 真实编辑（modelinfo-file）

- `ConceptModelInfoDialog.tsx` File 页改为真实可编辑表单（982/1000 行），新增
  `model-info-file.ts` 纯 helper（snapshot/draft/plan/命令构造/Apply gating）：
  - 真实文件名只读行（`documentLabel`）；Title/Author/Subject/Keywords/Comments 可编辑
    input，初值来自 `cad_status.documentProperties`（缺失为空可写）；支持
    `documentProperties.custom` 既有字符串属性逐行编辑；清空值并 Apply 发
    `DWGPROPS CUSTOM "name" ""` 由宿主移除（新增自定义属性仍走 Drawing Properties 弹窗）。
  - 命令如 `DWGPROPS TITLE "Pump station"` / `DWGPROPS TITLE ""` /
    `DWGPROPS CUSTOM "Project Name" "North"`；只对变化字段（trim 比较）按显示顺序 +
    custom 宿主顺序提交；引号/控制字符（`"`、U+0000–001F、U+007F）本地拒绝并禁用
    Apply（宿主 tokenizer 无转义），不本地校验长度（宿主权威）。
  - Apply dirty 才可用；逐条 `await shell.submitCommand(line)`（唯一 funnel；无
    invoke/cad_command/runCommand/createPortal/localStorage）；异常保留草稿并显示宿主
    原话；成功后清草稿等待下一次 status 回填；切分类/关闭卸载组件丢弃草稿（note 写明）。
  - 无文档禁用+空态；有文档但 snapshot 不可用显示 unavailable 禁用；无 documentProperties
    块按空属性种子；文件名只读，真实路径/大小/保存时间未投影不伪造。
- 新增 8 个 `concept.model_info.file.*` key、`concept-model-info-file.test.ts` +
  fixture；更新 `concept-model-info.test.ts` branding 扫描。
  **边界**：单行 input（换行/制表符控制字符被拒）；custom 只能编辑/清空既有项、不能
  新增；Apply 非跨字段原子；成功后若 status 滞后会短暂回显旧值（与 Units 同模式）。

## 4. Preferences > Shortcuts 真实编辑（shortcuts-edit）

- 新增 `shortcut-defaults.ts`（保留原默认表 `CONCEPT_SHORTCUTS`/`CONCEPT_SHIFTED_SHORTCUTS`）、
  `shortcut-commands.ts`（从真实 concept toolbar/menu 收集可绑定命令并校验
  `commandAllowedInDomain(...,'concept')`）、`shortcut-overrides.ts`（覆盖 store +
  versioned `localStorage['yacr.concept.shortcuts']`；set/add/clear/reset/snapshot/
  subscribe；冲突/非法键/未知命令错误；损坏回退默认；无变化保持身份）。
- 键语法仅单字母 `a-z` 与 `Shift+字母`（含 Shift+Z）；Space 保留给 Select；Ctrl/Alt/Meta
  组合拒绝；不支持标点/功能键/多修饰键。语义：自定义键**替换**该命令默认键（默认键暂时
  失效），每命令最多一个自定义键；清除覆盖恢复默认；对默认键 Clear 写入 `null` 临时禁用
  该默认；默认键（即使被替换）始终保留，不允许被其它命令占用；Reset All 恢复默认覆盖。
  `conceptShortcut` 综合默认+覆盖实时读取 store（不被 stale 闭包覆盖）；原 typing/popup/
  textStep/gripDrag/IME 忽略与 Space select 行为保持；仍经 `shell.canCommand`/
  `submitCommand` 唯一 funnel，无直接 invoke。
- 新 `ConceptShortcutsPage.tsx`（Preferences Shortcuts 页从 `ConceptPreferencesDialog.tsx`
  抽出保持 ≤1000 行）：真实搜索、函数列表（真实命令/默认函数顺序）、选中后 Add Shortcut
  进入按键捕获（Escape 取消）、冲突/非法本地错误、Assigned 列表、Clear/Reset All；
  Import/Export 仍禁用中性提示；编辑**即时生效**，Preferences 的 Cancel 不撤销快捷键修改
  （OK/Cancel 仍只作用于原设置/工具栏草稿）；捕获态 Escape 不关闭 Preferences 窗口。
- 新增 8 个 `concept.preferences.shortcuts.*` key（10225 keys）、`concept-shortcuts-edit.test.ts`，
  更新 `concept-preferences-dialog.test.ts`。**边界**：Import/Export 未做；无功能键；
  自定义只支持 concept 真实可准入命令；真实浏览器键盘/持久化重启未验。

## 5. 集成修复与最终验证

- 合并后 `tsc --noEmit` 失败：`model-info.ts` 的 `nonEmpty(props[row.id as keyof typeof
  props])` 因 `documentProperties.custom` 数组使索引类型不兼容 → lane 新增
  `ModelInfoFilePropertyField` 联合收窄并用 `props[row.id]` 修复。
- `npm test` 1 处失败：`domain-round50-truth.test.ts` 仍断言 `shortcuts.ts` 旧注释
  （默认表已拆到 `shortcut-defaults.ts`）→ lane 更新为检查新 funnel 注释与
  `shortcut-defaults.ts` 的默认表/无 pending/无 explicit refusals 断言；复测通过。

```text
(cd apps/desktop-ui && npm test)
  PASS: tsc（多 tsconfig）+ Node tests 4228 passed / 0 failed

(cd apps/desktop-ui && npm run build)
  PASS: vite build（dist/assets/index-SpqidorN.css 669,163 B；index-CwwOVzGh.js 4,164,915 B）

python3 scripts/check-i18n.py       PASS: 10233 keys（2 catalogs，键/占位符一致）
python3 scripts/check-file-size.py  PASS: 6477 code files, limit 1000 lines
python3 scripts/check-file-naming.py PASS
cargo build -p app-linux --bin yacr --features tauri/custom-protocol --locked  EXIT 0
```

新增/更新测试与 fixtures：`concept-tray-persistence.test.ts`、
`concept-toolbar-persistence.test.ts`、`concept-model-info-file.test.ts` +
`concept-model-info-file.json`、`concept-shortcuts-edit.test.ts`、
`domain-round50-truth.test.ts`、`concept-preferences-dialog.test.ts` 等。

## 6. 真实 Linux 宿主截图审阅

用内嵌当前 dist 的 `app-linux` debug `yacr`（Wayland native-below、Quadro P620 / Vulkan /
Mailbox），合成 DOM 脚本打开各界面；`YACR_PROBE_CAPTURE_FULL` 产出 1920×1011 合成整窗
截图并人工查看（不提交）：

- **Model Info File 页**：左侧“文件”选中；真实文件名只读
  `fixtures/dwg/synthetic-four-lines.dwg`，标题/作者/主题/关键词/备注为空可编辑 input，
  “应用”按钮禁用（无变化），底部说明“点击“应用”后更改会写入文档；切换分类或关闭窗口
  会丢弃未应用的更改。”正常。
- **Preferences Shortcuts 页**：搜索框“搜索功能”；函数列表（选择/颜料桶/删除/直线/矩形/
  圆/2 点弧形/移动/推/拉/旋转/缩放/偏移/卷尺/环绕/平移/放大/范围缩放/创建组件/自由绘制/
  圆弧）显示默认快捷键（空格键/B/E/L/R/C/A/M/P/Q/S/F/T/O/H/Z/Shift+Z/G）；“添加快捷键”
  输入+加号、“已分配”列表+减号、“全部重置”按钮可用；导入/导出禁用；确定/取消保持。
- 托盘持久化、工具栏偏好持久化与自定义快捷键覆盖仅由 Node mock-storage/模块状态契约
  验证，**未做真实 WebView 重启/键盘捕获运行时验收**；无 AI 插件失败模态，前几轮界面
  回归正常。

**NOT VERIFIED / 未实现边界**：无参考截图自动像素 diff；无真实 OS 鼠标/键盘/拖拽、
DPI/缩放或其它平台运行时验收；持久化依赖 localStorage（不可用/抛错时降级为内存会话、
无跨标签页同步、位置防抖 150ms 进程强杀可能丢最后位置）；Model Info File 单行 input/
自定义属性不能新增/Apply 非原子/成功后可能短暂回显旧值；Shortcuts 不支持 Import/Export/
功能键/标点/多修饰键、编辑即时生效且不随 Cancel 回滚、仅 concept 真实命令；未运行全量
Rust/clippy/wasm 门禁。
