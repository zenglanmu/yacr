# 机械设计域 UI 复刻第 98 轮：ConfigurationManager 树排序（lane `configorder`）

本轮只做 **ConfigurationManager 的 Tree Order 展示排序**。分支
`solidworks/r98-configorder`（基于 `main` `9d657caa6`，含第 97 轮全部工作），
工作树 `/home/zenglanmu/sources/rust/yacr-worktrees/r98-configorder`。

**验证状态：全部 NOT RUN。** 子智能体 lane 按任务约定只编辑源码、测试与文档，不运行任何构建、
测试、类型检查或截图命令；下列命令由主控合并后执行并记录结果。

## 1. 官方行为依据

`docs/solidworks-2026-ui-reference.md` §4.4（`r_ConfigurationManager_configurations.htm`）：

> 右键配置 `Show Preview` 在 PropertyManager 中预览；右键顶层配置 `Tree Order` 可选
> Numeric / Literal / Manual (Drag and Drop) / History-Based / Design Table 排序。

§5 的 ConfigurationManager 差距行把“排序展示（保持真实数据）”列为下一步可做项。本轮据此把
四种不依赖设计表模型的排序模式接到真实 `cad_param_list` 行上；面板没有树根行，故在列表工具栏
提供一个小菜单按钮（`aria-haspopup="menu"`）作为 `Tree Order` 菜单入口。

## 2. 四种模式语义（`configuration-order.ts`，纯函数）

`ConfigurationOrderMode = 'numeric' | 'literal' | 'history' | 'manual'`（字符串联合，非 `enum`）。
`orderConfigurations(rows, mode, manualOrder)` 只对宿主传入的 `ParamConfigRow[]` 做排列，
不增删、不改名、不改行对象；`history` 直接返回输入数组（同一引用）。

- **numeric（数字）**：把名称按连续数字/非数字段切分。数字段按数值比较（去前导零后先比长度再比
  码元，如 `C2` < `C10`）；非数字段先比较小写再比较原串；同类位置数字段排在前。自然键相同
  （如 `C02`/`C2`）回落到名称原串码元序，完全相同再按宿主原始下标。locale 无关（不用
  `localeCompare`）。测试钉住 `C1,C2,C10`、大小写/前缀顺序
  `A,A2,A10,a,a2,ab,b`、`2A` 在 `A2` 前等事实。
- **literal（字面）**：名称按 UTF-16 码元序（`<`/`>`）比较，`0` < `A` < `B` < `_` < `a` < `b`；
  相同名称按宿主顺序稳定排序。
- **history（历史）**：保持宿主返回顺序不变；这是默认模式，使升级后现有显示顺序不变。
- **manual（手动（拖放））**：先按 `manualOrder` 中出现的名称顺序排列（只取命中行；重复名称
  取首次出现），未在列表中的行按宿主顺序追加。新配置、改名后的旧名、未知名字都不会丢行。
  `reorderManual(names, from, to)` 是纯数组移动：`to` 为移除后的最终下标；越界、非整数或原位
  返回原数组引用，合法移动返回新数组且不改输入。

## 3. 持久化（`configuration-order-store.ts`，chrome-local）

- 单一 versioned `localStorage` key：`yacr.mechanical.configurationOrder`，payload
  `{version:1, mode, manual:[names]}`；不读写任何其它键，不写 `sessionStorage`/`indexedDB`。
- 默认 `mode: 'history'`、`manual: []`；快照不可变且 `manual` 冻结，`useSyncExternalStore` 可直接订阅。
- 安全 hydrate：缺失/被阻止的存储、坏 JSON、错 version、非对象、未知 mode、非数组 manual、
  非字符串/空名/超长名、超过上限的列表/载荷 → 整体回退默认，且不回写、不删除存储。
  重复 manual 名称去重（首次保留）。所有 `getItem`/`setItem`/`removeItem` 访问都包在
  `try/catch` 中；写入被拒绝时仅保留内存状态。
- API：`configurationOrderSnapshot`、`subscribeConfigurationOrder`、
  `setConfigurationOrderMode`、`setConfigurationManualOrder`、`resetConfigurationOrder`；
  测试 seam：`setConfigurationOrderStorageForTests`、`reloadConfigurationOrderForTests`、
  `parseConfigurationOrderStorage`。同值写入是 no-op，不通知订阅者；`reset` 总是清除该 key，
  仅在状态变化时通知。
- 无 DOM/React/IPC/命令；除 `localStorage` 外不接触宿主面。

## 4. UI 接线（`ConfigurationManager.tsx`）

- 面板渲染 `const displayed = orderConfigurations(configs, order.mode, order.manual)`；`configs`
  仍保存宿主顺序，`load()`/文档刷新后按当前模式自动重排。激活、新建、重命名、删除仍以名称
  走既有真实命令（`-PARAMETERS CONFIG` / `CONFIGNEW` / `CONFIGRENAME` / `CONFIGDELETE`，
  经唯一 `cad_command` 入口并重读 `cad_param_list`），未新增命令、IPC 或文档字段。
- 工具栏在刷新按钮旁新增排序菜单按钮：`aria-haspopup="menu"`、`aria-expanded`，菜单
  `role="menu"`，每项 `role="menuitemradio"` + `aria-checked`。菜单严格四项：
  数字（Numeric）、字面（Literal）、手动（拖放）（Manual (Drag and Drop)）、历史（History-Based）。
  支持 Escape 关闭并回焦按钮、方向键/Home/End 移动焦点、Enter/Space 原生按钮激活、点击外部
  （document pointerdown 捕获）关闭，打开时聚焦当前选中项。
- 进入 `manual` 模式时，若存储的 manual 为空或与当前 `configs` 名称集合不一致（长度/集合/
  重复检查），先用当前显示顺序 `setConfigurationManualOrder(displayedNames)` 初始化，再
  `setConfigurationOrderMode('manual')`，避免首次切换跳序。
- manual 模式：行具备 HTML5 `draggable`、`onDragStart/onDragOver/onDrop/onDragEnd`、拖拽手柄
  （`aria-hidden` 的图标 + `drag_hint` 标题）、`is-dragging` / `is-drop-target` 状态；拖放调用
  `reorderManual` 后经 `setConfigurationManualOrder` 持久化。同时提供可访问的上移/下移按钮
  （`configurations.order.move_up` / `move_down`，首/末行禁用）。非 manual 模式不渲染手柄、
  不设 `draggable`、不渲染上移/下移按钮。基础（无配置）行始终不可拖、不参与 manual 列表。
- 新增机械域作用域样式 `mechanical-configuration-order.css`，全部选择器以
  `:root[data-domain="mechanical"]` 开头。

## 5. i18n

两个 catalog 成对新增 8 个键（键集一致、无占位符差异）：

| key | zh-CN | en |
|---|---|---|
| `configurations.order.label` | 排序方式 | Tree Order |
| `configurations.order.numeric` | 数字 | Numeric |
| `configurations.order.literal` | 字面 | Literal |
| `configurations.order.manual` | 手动（拖放） | Manual (Drag and Drop) |
| `configurations.order.history` | 历史 | History-Based |
| `configurations.order.move_up` | 上移 | Move up |
| `configurations.order.move_down` | 下移 | Move down |
| `configurations.order.drag_hint` | 拖动以重排 | Drag to reorder |

现有配置面板文案保持不变。

## 6. Design Table 未实现边界

官方 `Tree Order` 还包含 **Design Table** 排序。本构建没有 Excel/设计表模型
（ConfigurationManager 只列 `cad_param_list` 参数配置），因此**不添加 Design Table 行**、
不声明第五种模式、不新增对应 i18n 键，也不伪造设计表配置行。菜单只有上述四个真实可用的模式；
`configuration-order.ts` 与组件测试显式断言没有 `Design Table`/`design_table`/`designTable`。
Show Preview、拆分视图、Display States 等其余参考行为仍不在本轮范围。

## 7. 文件清单

- 新增 `apps/desktop-ui/src/domains/mechanical/configuration-order.ts`
- 新增 `apps/desktop-ui/src/domains/mechanical/configuration-order-store.ts`
- 新增 `apps/desktop-ui/src/domains/mechanical/mechanical-configuration-order.css`
- 修改 `apps/desktop-ui/src/domains/mechanical/ConfigurationManager.tsx`
- 修改 `crates/cad-ui-core/i18n/zh-CN.json`、`crates/cad-ui-core/i18n/en.json`
- 新增 `apps/desktop-ui/test/mechanical-configuration-order.test.ts`
- 新增本验证文档

## 8. 主控验证命令（全部 NOT RUN）

```text
(cd apps/desktop-ui && npm test)                    NOT RUN
(cd apps/desktop-ui && npm run build)               NOT RUN
python3 scripts/check-i18n.py                       NOT RUN
python3 scripts/check-file-size.py                  NOT RUN
python3 scripts/check-file-naming.py                NOT RUN
python3 scripts/check-architecture.py               NOT RUN
```

lane 内未运行任何 cargo/npm/tsc/截图命令；新增测试覆盖纯排序模型（numeric 的 `C2`<`C10`、
大小写/前缀、literal 码元序、history 恒等、manual 未知/新行追加、`reorderManual`）、store
默认/持久化/hydrate/坏数据/抛错/单 key/重置/订阅、组件源断言（使用
`orderConfigurations`、四个菜单项、`aria-checked`、manual 拖放与上下移、无 Design Table、
无新 IPC/命令、i18n 双目录键、CSS 机械域作用域、文件 ≤1000 行）。

## 9. 风险点与待主控确认

- **未运行验证**：TS 类型与测试全部 NOT RUN，主控需跑 `npm test`（含 `tsc --noEmit`）与
  `npm run build`；潜在类型点为 `ConfigurationManager.tsx` 中 `config !== null` 窄化、菜单
  ref 与 DOM 事件类型、React 19 `useSyncExternalStore` 用法。
- **具体行为取舍**：numeric 中“数字段先于非数字段”与“自然键相同回落原串”为本轮明确策略，
  与官方具体比较器未必逐字符一致；literal 使用码元序而非 locale 排序。manual 列表只持久化
  名称，配置改名/删除后的旧名不会自动清理，但不会导致丢行（未知名字被忽略，新名字追加）。
- **切换模式不自动改写 manual**：仅在进入 manual 模式且列表为空或与当前集合不一致时初始化；
  非 manual 模式下新建/删除配置不会主动更新 manual，下次进入 manual 时再校正。
- **拖放可用性**：HTML5 拖放由浏览器/WebView 处理，尚未做真实 GUI 手测；已提供键盘可访问的
  上移/下移按钮作为等价路径。
- `ConfigurationManager.tsx` 行数增长（约 570 行）仍低于 1000 行门禁；主控可复跑
  `check-file-size.py` 确认新测试与源码。
