# R95 机械域 Task Pane：Custom Properties（自定义属性）面板

轮次：95 · 分支：`solidworks/r95-customprops` · 基线：`99929150a`
验证状态：**NOT RUN**（本 lane 只编辑源码、测试与文档；所有构建、类型检查、测试与截图由主控执行）

## 改动

### 源码

- `apps/desktop-ui/src/domains/mechanical/taskpane.ts`
  - `TaskPaneContentId` 新增 `'custom_properties'`。
  - `MECHANICAL_TASKPANE_ENTRIES` 调整为 12 项（11 content + 1 action）：
    ```
    resources, file_explorer, view_palette, appearance, custom_properties,
    properties, parameters, fileinfo, recent, options, action_recorder, diagnostics
    ```
  - `runTaskPaneEntry` 的 content 分支纳入 `custom_properties`；仍然只把 `options` 转发给共享 shell action。
  - 简化界面 allowed IDs 仍只有 `view_palette` / `appearance`，pending 仍是 `3dexperience` / `design_library` 两行，未新增 pending。
- `apps/desktop-ui/src/domains/mechanical/CustomPropertiesBody.tsx`（新增）
  - Task Pane 抽屉中的真实文档属性表单；复用
    `apps/desktop-ui/src/domains/concept/model-info-file.ts` 的
    `modelInfoFileSnapshot`、`modelInfoFileDraft`、`modelInfoFilePlan`、
    `modelInfoFileEditable`、`modelInfoFileApplyDisabled`、`modelInfoAddCustom`、
    `modelInfoRemoveCustom`、`modelInfoRestoreCustom`、`MODEL_INFO_FILE_FIELDS`。
  - 读数直接来自 `shell.status?.documentProperties` 与 `shell.status?.documentLabel`，
    不新增第二份文档状态。
  - Apply 复刻 `ConceptModelInfoFilePage` 的流程：顺序遍历 `plan.commands`，
    每行 `await shell.submitCommand(line)`，全部成功后清空草稿；宿主拒绝时保留草稿并显示
    `concept.model_info.file.error.failed` 模板里的原始 `reason`。
  - 本地校验失败（引号/控制字符、空名称、重复名称、空值等）通过既有
    `modelInfoAddCustom` / `modelInfoFilePlan` 的 `errorKey` 呈现，不提交任何命令。
  - `documentLabel` 变化时（`useEffect([documentLabel])`）丢弃旧草稿、输入与错误，
    并递增 apply token；进行中的 Apply 在发送下一行前检测到 token / label 变化即停止，
    避免跨文档写错。切换后由新文档的 `shell.status` 重新 seed。
  - 空文档（无 `documentLabel`、loading、无 `documentProperties` 块）保持只读/禁用：
    输入与按钮 disabled，Apply disabled，显示既有 `concept.model_info.file.empty` /
    `concept.model_info.file.unavailable` 提示。
  - 不新增 IPC、命令、storage key 或假数据；没有硬编码中文。
- `apps/desktop-ui/src/domains/mechanical/mechanical-taskpane-custom-properties.css`（新增）
  - 全部选择器以 `:root[data-domain="mechanical"]` + `.sw-taskpane__custom-properties*`
    开头，复用主题 token（`--text`、`--field`、`--line-soft`、`--focus`、`--danger`、
    `--on`/`--on-text` 等），不触达 concept 的 Model Info 窗口或其它托盘。
- `apps/desktop-ui/src/domains/mechanical/MechanicalTaskPane.tsx`
  - 抽屉内容链新增 `<CustomPropertiesBody />` 分支（位于 Resources 与 Action Recorder
    分支之间；File Explorer 仍是链尾 fallback 之前的一支）。
  - 顶部注释的条目数与列表同步。
- `apps/desktop-ui/src/domains/mechanical/taskpane-tabs-store.ts`
- `apps/desktop-ui/src/domains/mechanical/TaskPaneTabsDialog.tsx`
  - 注释中的 11/10 计数同步为 12/11。持久化 schema 版本仍为 3；旧 11 项 order 因长度
    不匹配会安全回落到新的默认表顺序，hidden/default 的既有回退逻辑不变。
- `crates/cad-ui-core/i18n/{zh-CN,en}.json`
  - 新增 `mechanical.taskpane.custom_properties`：zh「自定义属性」/ en「Custom Properties」。
  - 其余文案复用 `concept.model_info.file.*` 既有键（标题、字段、提示、应用、校验/失败错误），
    两个 catalog 键集保持一致。

### 测试

新增 `apps/desktop-ui/test/mechanical-taskpane-custom-properties.test.ts`，覆盖：条目存在与
官方相对顺序、12 项计数、简化 allowed / pending 未变；body 源码断言复用
`concept/model-info-file.ts` helper；纯逻辑 + 模拟 shell 验证精确的 `DWGPROPS` 行顺序；
空文档 / 缺失 `documentProperties` 的禁用态；宿主拒绝原文（source 断言）与本地校验阻止；
文档切换丢弃草稿与停止在途 Apply；无新 IPC/storage/命令；i18n 双目录键一致；CSS 作用域；
改动文件 ≤1000 行。

同步更新的既有测试（条目数 11→12、默认/自定义顺序、`fileinfo`/`resources` 等位置断言、
Task Pane key 集合、hydration 计数）：

- `apps/desktop-ui/test/mechanical-taskpane.test.ts`
- `apps/desktop-ui/test/mechanical-taskpane-customize.test.ts`
- `apps/desktop-ui/test/mechanical-taskpane-default.test.ts`
- `apps/desktop-ui/test/mechanical-taskpane-file-explorer.test.ts`
- `apps/desktop-ui/test/mechanical-taskpane-rail-drag.test.ts`
- `apps/desktop-ui/test/mechanical-taskpane-recent.test.ts`
- `apps/desktop-ui/test/mechanical-taskpane-resources.test.ts`
- `apps/desktop-ui/test/mechanical-taskpane-simplified.test.ts`
- `apps/desktop-ui/test/mechanical-taskpane-float.test.ts`
- `apps/desktop-ui/test/mechanical-taskpane-pin.test.ts`
- `apps/desktop-ui/test/mechanical-taskpane-resize.test.ts`

## 官方顺序与本次顺序

官方帮助确认的默认 Task Pane 页签顺序（Design Library 联网，跳过）：

1. SOLIDWORKS Resources → 本构建 `resources`
2. File Explorer → `file_explorer`
3. View Palette → `view_palette`
4. Appearances, Scenes, and Decals → 本构建 `appearance`
5. Custom Properties → `custom_properties`

本次将上述官方真实条目放在最前，保持相对顺序
`resources, file_explorer, view_palette, appearance, custom_properties`；随后排列本构建
已有的额外入口，保持其内部既有相对顺序：
`properties, parameters, fileinfo, recent, options, action_recorder, diagnostics`。

理由：官方帮助中默认页签的顺序是用户预期的第一落点；本构建的额外入口（属性、参数、文件信息、
最近文件、选项、动作录制器、诊断）不属于官方默认页签，放在官方组之后既不冒充官方项，也保留
所有既有真实入口。最终 12 项 = 11 content + 1 action（options）；没有新增 pending 项。

## 面板行为

- 标题/抽屉标题：`mechanical.taskpane.custom_properties`（自定义属性 / Custom Properties）。
- 表单包含真实文档摘要字段（`MODEL_INFO_FILE_FIELDS`：标题、作者、主题、关键词、备注）
  与文档自定义字符串属性（`documentProperties.custom`）的编辑行。
- 已存自定义行：可编辑值、删除（暂存为清除）、删除后可撤销恢复；删除行用删除线标示。
- 新增自定义行：名称 + 值 + 添加；重复名称、空名称、空值、引号/控制字符按既有 helper 拒绝。
- 所有改动暂存在本地草稿；只有点击“应用”才生成并顺序提交 `DWGPROPS` 命令。未修改时禁用。
- 提交失败显示 `concept.model_info.file.error.failed` 加宿主原文，草稿保留可重试。
- 空白草稿在文档切换时清空，等待新状态重新 seed。

## 边界

- **未实现** Property Tab Builder 的自定义界面/模板文件：本面板不是自定义属性页签设计器，
  而是真实文档 `cad_status.documentProperties` 的通用表单（摘要 + 自定义字符串属性）。
- 仅覆盖本构建已有的 `DWGPROPS` 文本属性能力；不做模板导入导出、属性页签布局、属性映射或
  其它格式特有元数据。
- 不实现联网的 Design Library / 官方在线资源；Resources 仍是已存在的本地 shell action 面板。
- 无 `documentProperties` 块时面板禁用并提示不可用，不猜测/伪造空属性。
- 面板行为为合成契约与源码级测试证据；本轮 NOT RUN，实际 UI 渲染与交互由主控验证。

## 主控需跑的验证命令

```bash
# 前端类型检查 + 全部 node:test
(cd apps/desktop-ui && npm test)

# 本轮直接相关测试（如只需定位回归）
(cd apps/desktop-ui && node --test \
  test/mechanical-taskpane-custom-properties.test.ts \
  test/mechanical-taskpane.test.ts \
  test/mechanical-taskpane-customize.test.ts \
  test/mechanical-taskpane-default.test.ts \
  test/mechanical-taskpane-file-explorer.test.ts \
  test/mechanical-taskpane-rail-drag.test.ts \
  test/mechanical-taskpane-recent.test.ts \
  test/mechanical-taskpane-resources.test.ts \
  test/mechanical-taskpane-simplified.test.ts \
  test/mechanical-taskpane-float.test.ts \
  test/mechanical-taskpane-pin.test.ts \
  test/mechanical-taskpane-resize.test.ts \
  test/concept-model-info-file.test.ts)

python3 scripts/check-i18n.py
python3 scripts/check-file-size.py
python3 scripts/check-file-naming.py
```

## 验证状态

**NOT RUN** — 本轮 lane 未执行任何 `cargo test` / `cargo check` / `cargo build` /
`npm test` / `npm run build` / `npx tsc` 或截图命令。上述命令与结果由主控补录。
