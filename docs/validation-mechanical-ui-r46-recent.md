# 机械设计域 Task Pane 最近文件面板（第 46 轮）

本轮为机械设计域 Task Pane 增加真实“最近文件”内容面板：复用已有的
`useRecentFiles()` 控制器与 `cad_recent_files`/`cad_open_recent`/
`cad_set_recent_pinned` IPC，不新增命令、IPC、存储键或伪造文件数据，不改 Rust / Corner。

## 1. 入口与顺序

- `taskpane.ts`：`TaskPaneContentId` 增加 `'recent'`；
  `MECHANICAL_TASKPANE_ENTRIES` 在 `fileinfo` 之后、`options` 之前插入真实 content entry
  （`labelKey: mechanical.taskpane.recent`，`icon: open`）。真实条目从 8 条变为 9 条
  （8 个 content 面板 + 1 个 `options` shell action）。
- 简化模式仍只显示 `view_palette` / `appearance`（2 项），`recent` 不加入
  `MECHANICAL_TASKPANE_SIMPLIFIED_IDS`；简化模式下默认页签为 `recent` 时由既有
  `taskPaneContentInMode` 拒绝打开，打开中的 `recent` 抽屉由既有 mode effect 关闭。
- 抽屉、宽度、pin、float、折叠、默认页签、顺序、拖拽、Customize 对话框与 View 菜单
  均继续使用原有 store 与逻辑。

## 2. 最近文件 body

- 新增 `RecentFilesBody.tsx`，直接调用 `useRecentFiles()`；不 import `host/invoke`，
  不自行解析 `opaque`/路径，不制造条目。
- 状态完整渲染：loading（`role=status`）、unsupported、failed（保留真实 host reason，
  `role=alert`）、empty、supported；支持列表按既有 `sortRecentEntries` 排序并限制在
  `MAX_RECENT_ENTRIES`（10）行。
- 每行显示真实 `displayName`、`location`（`null` 时不显示、不猜测）与经
  `recentFileType`/`recentLastOpened` 格式化的类型/时间；`Open` 调用
  `recent.open(entry)`（既有 `cad_open_recent`），在 `shell.loading || !canOpen` 时禁用
  并使用既有 `unavailableReasonKey('OPEN')` 拒绝文案；pin 复用 `recent.pin(entry, !entry.pinned)`，
  写入中按 `recent.pinBusy` 禁用。
- 新增 `mechanical-taskpane-recent.css`，全部选择器以
  `:root[data-domain="mechanical"] .sw-taskpane__recent` 开头，不触碰 start 页的
  `.recent-files` 或其他面板。
- i18n 仅新增 `mechanical.taskpane.recent`（zh “最近文件” / en “Recent Files”）；
  其余状态/操作文案复用既有 `start.recent_*`、`start.pin`/`start.unpin`、`file.open`。

## 3. 改动文件

- `apps/desktop-ui/src/domains/mechanical/taskpane.ts`
- `apps/desktop-ui/src/domains/mechanical/RecentFilesBody.tsx`（新）
- `apps/desktop-ui/src/domains/mechanical/mechanical-taskpane-recent.css`（新）
- `apps/desktop-ui/src/domains/mechanical/MechanicalTaskPane.tsx`
- `apps/desktop-ui/src/domains/mechanical/taskpane-tabs-store.ts`（注释计数）
- `apps/desktop-ui/src/domains/mechanical/TaskPaneTabsDialog.tsx`（注释计数）
- `crates/cad-ui-core/i18n/zh-CN.json` / `en.json`
- `apps/desktop-ui/test/mechanical-taskpane.test.ts`（9 项表/顺序/content 计数）
- `apps/desktop-ui/test/mechanical-taskpane-customize.test.ts`（9 项顺序/自定义顺序）
- `apps/desktop-ui/test/mechanical-taskpane-default.test.ts`（9 项顺序）
- `apps/desktop-ui/test/mechanical-taskpane-simplified.test.ts`（9 项全量表、简化仍 2 项）
- `apps/desktop-ui/test/mechanical-taskpane-rail-drag.test.ts`（9 项拖拽顺序/可见项）
- `apps/desktop-ui/test/mechanical-taskpane-pin.test.ts` / `-float.test.ts` / `-resize.test.ts`
  （Task Pane i18n 键集合补入 `mechanical.taskpane.recent`）
- `apps/desktop-ui/test/mechanical-taskpane-recent.test.ts`（新）
- 本文件

## 4. 验证状态（**NOT RUN**）

按本轮分工要求，**没有运行任何测试或构建命令**；以下全部为 **NOT RUN**，需由主控执行：

```text
(cd apps/desktop-ui && node --test test/mechanical-taskpane.test.ts test/mechanical-taskpane-customize.test.ts test/mechanical-taskpane-default.test.ts test/mechanical-taskpane-simplified.test.ts test/mechanical-taskpane-rail-drag.test.ts test/mechanical-taskpane-pin.test.ts test/mechanical-taskpane-float.test.ts test/mechanical-taskpane-resize.test.ts test/mechanical-taskpane-recent.test.ts)
(cd apps/desktop-ui && npm test)      # tsc --noEmit + 全部前端测试
python3 scripts/check-i18n.py
python3 scripts/check-file-size.py
```

主控最小测试命令：
`(cd apps/desktop-ui && node --test test/mechanical-taskpane.test.ts test/mechanical-taskpane-customize.test.ts test/mechanical-taskpane-default.test.ts test/mechanical-taskpane-simplified.test.ts test/mechanical-taskpane-rail-drag.test.ts test/mechanical-taskpane-pin.test.ts test/mechanical-taskpane-float.test.ts test/mechanical-taskpane-resize.test.ts test/mechanical-taskpane-recent.test.ts)`。

未验证点：

- 上述 Node 单测、`npm test`、`npm run build` 与 i18n/文件大小脚本 **NOT RUN**。
- 未在真实 WebView/浏览器打开面板查看视觉与交互（本轮不使用截图工具）；渲染/布局
  只为源码与合成契约层结论。
- 未连接真实 host recent 列表做运行时验证；`useRecentFiles` 接线只由源码契约覆盖。
- Windows/macOS/Android/Web 运行时 **NOT VERIFIED**。
- 未修改 Rust / Corner；未新增命令、IPC 或存储键。
