# 机械设计域 Task Pane 简化界面缺失页签（第 48 轮）

本轮在 Simplified Interface 的 Task Pane rail 中显式建模官方简化页签的两个本构建无真实内容项：
`3DEXPERIENCE` 与 `Design Library`。它们只作为简化界面缺失说明，以真正 disabled 的按钮呈现，
不伪造内容/命令/IPC，不改变普通界面的九项真实条目。未修改 Rust / Corner。

## 1. 数据与 helper

- `taskpane.ts` 新增只读 `MECHANICAL_TASKPANE_SIMPLIFIED_PENDING`（`Object.freeze`），两项顺序为
  `3dexperience`、`design_library`：
  - labelKey `mechanical.taskpane.pending.experience`（zh/en `3DEXPERIENCE`），icon `view`；
  - labelKey `mechanical.taskpane.pending.design_library`（zh `设计库` / en `Design Library`），icon `open`；
  - 共享 `pendingKey` `mechanical.taskpane.pending.unavailable`
    （zh `此内容在当前版本不可用` / en `This content is unavailable in this build`）。
- 数据项只含 `id`/`labelKey`/`icon`/`pendingKey`，没有 `content`、`command` 或 action token；
  不进入 `MECHANICAL_TASKPANE_ENTRIES` 的九项真实条目。
- 新增 `taskPanePendingEntries(simplified)`：简化模式返回上述只读两项，普通模式返回冻结空数组；
  `MECHANICAL_TASKPANE_SIMPLIFIED_IDS` 仍是 `view_palette`、`appearance` 两项真实内容，语义不变。

## 2. 组件渲染

- `MechanicalTaskPane.tsx`：Simplified Interface 开启时，rail 在真实允许项前渲染两个 pending 按钮，
  顺序为 `3DEXPERIENCE`、`设计库`、`view_palette`、`appearance`（真实两项仍按既有持久化顺序过滤）。
- pending 按钮是原生 `disabled` 按钮，`aria-disabled="true"`，`title`/`aria-label` 使用
  `pendingKey`，无 `onClick`/菜单/拖拽/拖放/活跃态；不进入 `openContent`、默认页签、Customize、
  持久化顺序或 hidden 逻辑。关闭 Simplified Interface 后 helper 返回空数组，pending 消失，
  普通九项真实条目原样恢复。
- 抽屉、宽度、pin、float、折叠、顺序、拖拽、Customize 与 View 路径均未改动。
- `mechanical-taskpane.css` 新增 `.sw-taskpane__button:disabled` 规则（透明背景/边框、默认光标、
  `opacity: 0.45`），保持 24px rail 几何与图标盒，仅在禁用态降低可点击暗示。

## 3. i18n

仅新增以下 3 个 key（zh-CN 与 en 同步，未改其它 prefix）：

- `mechanical.taskpane.pending.experience`
- `mechanical.taskpane.pending.design_library`
- `mechanical.taskpane.pending.unavailable`（两项共享）

## 4. 改动文件

- `apps/desktop-ui/src/domains/mechanical/taskpane.ts`
- `apps/desktop-ui/src/domains/mechanical/MechanicalTaskPane.tsx`
- `apps/desktop-ui/src/domains/mechanical/mechanical-taskpane.css`
- `crates/cad-ui-core/i18n/zh-CN.json` / `en.json`
- `apps/desktop-ui/test/mechanical-taskpane-simplified.test.ts`（pending 数据/顺序/禁用/隔离/CSS）
- `apps/desktop-ui/test/mechanical-taskpane.test.ts` 及 customize/default/float/pin/rail-drag/resize
  测试（Task Pane i18n 键集合补入三个新 key）
- 本文件

## 5. 验证状态（**NOT RUN**）

按本轮分工要求，**没有运行任何测试或构建命令**；以下全部为 **NOT RUN**，需由主控执行：

```text
(cd apps/desktop-ui && node --test test/mechanical-taskpane.test.ts test/mechanical-taskpane-simplified.test.ts test/mechanical-taskpane-customize.test.ts test/mechanical-taskpane-default.test.ts test/mechanical-taskpane-float.test.ts test/mechanical-taskpane-pin.test.ts test/mechanical-taskpane-rail-drag.test.ts test/mechanical-taskpane-resize.test.ts)
(cd apps/desktop-ui && npm test)      # tsc --noEmit + 全部前端测试
(cd apps/desktop-ui && npm run build)
python3 scripts/check-i18n.py
python3 scripts/check-file-size.py
```

主控最小测试命令：
`(cd apps/desktop-ui && node --test test/mechanical-taskpane.test.ts test/mechanical-taskpane-simplified.test.ts test/mechanical-taskpane-customize.test.ts test/mechanical-taskpane-default.test.ts test/mechanical-taskpane-float.test.ts test/mechanical-taskpane-pin.test.ts test/mechanical-taskpane-rail-drag.test.ts test/mechanical-taskpane-resize.test.ts)`。

未验证点：

- 上述 Node 单测、`npm test`、`npm run build`、i18n 与文件大小脚本 **NOT RUN**。
- 未在真实 WebView/浏览器查看简化界面四行 rail 的视觉与 disabled/悬停/焦点表现（本轮不使用截图工具）；
  只有源码与合成契约层结论。
- 未验证辅助技术对两个 aria-label 相同的禁用图标按钮的朗读；只为源码契约。
- Windows/macOS/Android/Web 运行时 **NOT VERIFIED**。
- 未修改 Rust / Corner；未新增命令、IPC 或存储键。
