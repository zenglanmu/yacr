# 机械设计域 UI 复刻第 11 轮：Task Pane 文件信息内容入口与会话状态（2026-12-25）

本轮把机械域 Task Pane 的“文件信息”从 action 入口改为抽屉内的真实内容入口，复用既有
`FileInfoPalette`（抽屉内隐藏其头部与内部关闭按钮，标题和关闭由 Task Pane 自己提供）。
同时把 `collapsed` 与 `openContent` 从组件本地 `useState` 迁到 chrome-local 会话 store，
域切换或组件重挂载后在本会话内保留折叠/打开内容状态，仍不写入 storage/IPC/文档。
8 个入口的顺序、标签 key 与图标保持不变：5 个 content 入口 + 3 个 action 入口。

参考：

- `docs/reference/solidworks-2026/taskpane-view-palette-content.png`（Task Pane 标题条/内容抽屉）
- `docs/reference/solidworks-2026/taskpane-default-interface.png`（8 个图标入口）
- 既有 `FileInfoPalette`（`apps/desktop-ui/src/components/FileInfoPalette.tsx`）与
  `ribbon-display-store.ts` 的模块级会话 store 写法

## 实现

- `apps/desktop-ui/src/domains/mechanical/taskpane-ui-store.ts`（新增）
  - 快照 `{ collapsed: boolean; openContent: TaskPaneContentId | null }`，默认 `false`/`null`；
    每次变更发布新的冻结快照，不修改旧快照。
  - 导出 `taskPaneUiSnapshot`、`subscribeTaskPaneUi`、`setCollapsed`、`toggleCollapsed`、
    `setOpenContent`、`resetTaskPaneUiState`（仅测试复位）。
  - 折叠清空 `openContent`，展开恢复 rail 且保持抽屉关闭；内容点击仍由 `taskpane.ts` 的
    纯转移函数决定 toggle/切换，action 点击不改 content。
  - 无 storage、DOM、IPC、命令或 React 引用。
- `apps/desktop-ui/src/domains/mechanical/taskpane.ts`
  - `TaskPaneContentId` 增加 `'fileinfo'`（5 个）；`TaskPaneActionId` 移除 `fileinfo`
    （3 个：options / action_recorder / diagnostics）。
  - `MECHANICAL_TASKPANE_ENTRIES` 中 `fileinfo` 改为 `kind: 'content'`、`content: 'fileinfo'`，
    顺序/`labelKey`（`fileinfo.title`）/`icon`（`info`）不变。
  - `runTaskPaneEntry` 对 `fileinfo` 走 content 分支直接返回，不再调用
    `SHELL_ACTIONS.fileinfo`；另外两个 action 仍走共享 shell action。
- `apps/desktop-ui/src/domains/mechanical/MechanicalTaskPane.tsx`
  - 移除本地 `collapsed`/`openContent` 的 `useState`；通过
    `useSyncExternalStore(subscribeTaskPaneUi, taskPaneUiSnapshot, taskPaneUiSnapshot)`
    读取会话 store；该 hook 与既有的 manager store hook 都在 gating 早退之前。
  - content 点击调用 `taskPaneClick` 后写 `setOpenContent`，action 仍只调
    `runTaskPaneEntry` 且不改 content；折叠按钮调用 `toggleCollapsed`（store 负责清空内容），
    关闭按钮调用 `setOpenContent(null)`。
  - `openContent === 'fileinfo'` 时在抽屉渲染既有 `<FileInfoPalette />`；抽屉标题取
    `openEntry.labelKey`（即 `fileinfo.title`），关闭按钮由 Task Pane 自己提供。
  - 未新增命令、IPC、存储或第二份文件信息读取逻辑；未改 Copy/Headsup/Ribbon/Corner。
- `apps/desktop-ui/src/domains/mechanical/mechanical-taskpane.css`
  - 保留 350px/30px 的 flex 停靠、无 absolute/overlay/z-index。
  - 新增抽屉作用域的 `.sw-taskpane__drawer .fileinfo` 最小适配（去边框/背景、宽度交回抽屉）；
    既有 `.sw-taskpane__drawer .palette__head { display: none; }` 隐藏 FileInfo 内部头部；
    新增 `.sw-taskpane__drawer .fileinfo__close { display: none; }` 隐藏其内部关闭按钮，
    抽屉外的 `FileInfoPalette` 不受影响。
  - 未动 navrail 预留，无品牌/外部资源/开发词。
- `apps/desktop-ui/test/mechanical-taskpane.test.ts`
  - 更新为 5 content / 3 action、8 入口顺序与标签；fileinfo 内容映射/标题/关闭、抽屉内
    渲染 `FileInfoPalette`、内部头与关闭按钮隐藏、点击 fileinfo 不再调用
    `runTaskPaneEntry` 的 shell action。
  - 覆盖 store 默认值、不可变发布/订阅、折叠清空内容/展开恢复 rail、重挂载后保留状态、
    `resetTaskPaneUiState`、无 storage/DOM/IPC/React。
  - 保留 Workspace 单一挂载/停靠顺序、CSS 350/30/dock/无 overlay、无新命令 IPC 存储、
    i18n 无新增（复用 `fileinfo.title`/`fileinfo.close`/`layers.close` 与既有入口键）断言。
  - 测试文件与新增 store 均在 1000 行代码文件门禁内。

## 证据

- 按本轮约束**未运行任何测试/构建命令**；下列全部 **NOT RUN**：
  - `cd apps/desktop-ui && node --test test/mechanical-taskpane.test.ts`
  - `cd apps/desktop-ui && npm test`
  - `cd apps/desktop-ui && npm run build`
  - `python3 scripts/check-i18n.py`
  - `python3 scripts/check-file-size.py`
  - `python3 scripts/check-file-naming.py`
- 仅做静态阅读与 `git diff` 核对：源码、store、CSS 选择器作用域、Workspace 挂载位置、测试断言。
- 未验证：真实桌面宿主里点击文件信息入口后的抽屉内容/标题/关闭行为、FileInfoPalette 内部
  头部和底部关闭按钮确实隐藏、域切换/组件重挂载后折叠与打开内容状态的运行表现、CSS 像素效果。
  没有任何 GPU/真机/像素比对结论。

## 主控最小验证命令

```bash
cd apps/desktop-ui
node --test test/mechanical-taskpane.test.ts
npm test
npm run build
cd ../..
python3 scripts/check-i18n.py
python3 scripts/check-file-size.py
python3 scripts/check-file-naming.py
```
