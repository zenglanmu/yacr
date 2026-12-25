# 机械设计域 UI 第 94 轮：Task Pane 文件资源管理器（2026-12-25）

本轮为机械设计域 Task Pane 增加真实本地“文件资源管理器”面板：复用既有 host read
`cad_designcenter_folder` / `readDesignCenterFolder`，不新增 IPC、命令、storage key 或假数据。
Task Pane 真实条目从 10 项变为 11 项（10 个 content + 1 个 action），简化界面 allowed IDs
仍只有 `view_palette` / `appearance`，pending 仍为 2 项。

## 1. 实现范围

- 新增 `apps/desktop-ui/src/domains/mechanical/FileExplorerBody.tsx`：
  - 顶部真实路径输入 + 转到（submit/Enter）+ 上一层 + 刷新；提交走 `rawPath.trim()`，
    空路径只做本地拒绝（`design_center.path_required`），不调用 host。
  - 真实读取调用 `readDesignCenterFolder(invoke, trimmed)`（既有 `cad_designcenter_folder`）；
    成功后用 host 返回的 `path` 回填输入并 `recordDesignCenterLocation(path)`；失败保留
    host 原始原因。
  - 显式状态：`idle`（输入提示）、`loading`、`error`（含 `unsupported-runtime:` 的
    unavailable 标题 + 原始原因）、`empty`、`ready`（真实 count / truncated / entries）。
  - 条目列表复用 `sortDesignCenterEntries`；文件夹行按钮通过
    `joinDesignCenterPath(current.path, entry.name)` 导航；文件行是静态只读展示，不伪造打开。
    上一层只用 host 的 `current.parent`（根目录/null 时禁用），刷新只重读
    `current.path`。名称/类型/大小使用既有 helper 与 `design_center.*` 文案。
  - 初始路径取 `designCenterHistorySnapshot()[0]`（trim 后）；没有历史时为空输入并提示，
    不猜 OS 家目录。读取使用请求序号忽略过期回答，卸载使在途请求失效。
- `taskpane.ts`：`TaskPaneContentId` 增 `'file_explorer'`；`MECHANICAL_TASKPANE_ENTRIES`
  在 `fileinfo` 后、`recent` 前插入真实 content entry（labelKey
  `mechanical.taskpane.file_explorer`，icon `open`）；`runTaskPaneEntry` 的 content case
  纳入 `file_explorer`；简化 allowed IDs 与 pending 不变。
- `MechanicalTaskPane.tsx`：导入并在抽屉内容链渲染 `FileExplorerBody`；抽屉/宽度/pin/float/
  折叠/默认/顺序/拖拽/Customize/View/简化/pending 路径保持。
- `TaskPaneTabsDialog.tsx`：注释同步 11 项；对话框仍由真实 entry 表派生。
- i18n（`crates/cad-ui-core/i18n/{zh-CN,en}.json` 各 +2 key）：新增
  `mechanical.taskpane.file_explorer`（zh“文件资源管理器”/en“File Explorer”）与
  `mechanical.taskpane.file_explorer_prompt`（zh“输入本地文件夹路径并加载。”/en
  “Enter a local folder path and load it.”）；路径/加载/空/错误/刷新/类型/大小/计数/
  截断/上一层/文件夹进入/不可用等复用既有 `design_center.*` 与
  `options.pending.unavailable`。
- 新增 `mechanical-taskpane-file-explorer.css`：全部选择器位于
  `:root[data-domain="mechanical"]` 且限定在 `.sw-taskpane__file-explorer*`；复用主题 token，
  44px 文件夹行目标、focus-visible、disabled、只读文件行；无外部资源/定位/媒体查询。

## 2. 测试更新

- 新增 `test/mechanical-taskpane-file-explorer.test.ts`：entry 位置/11 项计数/简化与
  pending 不变、click/run/store（顺序、默认、隐藏关闭抽屉）、body 复用真实 host read
  （注入 invoke 执行 `readDesignCenterFolder` 验证命令/参数/答案/host 拒绝与 unsupported
  原文）、初始历史路径与空输入本地拒绝、文件夹导航/上一层/刷新、loading/unsupported/
  error/empty/idle/ready、只读文件行、无新命令/IPC/storage、i18n 双目录、CSS scope、
  行数上限。
- 同步更新 `mechanical-taskpane*.test.ts` 中 10→11 的计数、默认顺序、自定义顺序、
  `fileinfo`→`file_explorer`→`recent` 位置断言、i18n key 集合与 `resources` 序号；
  既有断言保留（仅按新事实扩展）。
- `taskpane-tabs-store.ts` 注释同步为 11 项（行为不变）。
- 本轮只做源码/契约改动；Rust / Corner 未改动。

## 3. 验证状态

- **NOT RUN**：按本轮子智能体 lane 约束，未运行任何测试或构建命令，也未使用系统截图
  工具；本文件只记录实现与待主控执行的验证。
- 主控最小验证命令：

```bash
(cd apps/desktop-ui && node --test \
  test/mechanical-taskpane-file-explorer.test.ts \
  test/mechanical-taskpane.test.ts \
  test/mechanical-taskpane-customize.test.ts \
  test/mechanical-taskpane-default.test.ts \
  test/mechanical-taskpane-float.test.ts \
  test/mechanical-taskpane-pin.test.ts \
  test/mechanical-taskpane-rail-drag.test.ts \
  test/mechanical-taskpane-recent.test.ts \
  test/mechanical-taskpane-resize.test.ts \
  test/mechanical-taskpane-resources.test.ts \
  test/mechanical-taskpane-simplified.test.ts \
  test/design-center.test.ts)
(cd apps/desktop-ui && npm test)
python3 scripts/check-i18n.py
python3 scripts/check-file-size.py
```

未验证项：真实机械宿主页面中 File Explorer 面板的视觉位置/宽度/滚动、真实 OS 文件
对话框路径输入与焦点/键盘/IME、真实大目录/无权限/符号链接/Windows 路径与根目录的
宿主行为、其它平台运行时、真实 GPU/像素；仅完成源码与契约准备，均待主控运行与实机点验。
