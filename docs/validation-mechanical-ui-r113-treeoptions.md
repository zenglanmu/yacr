# 第 113 轮机械设计域（lane treeoptions）：FeatureManager 树选项菜单 + “滚动到选中项”开关

全部验证 **NOT RUN**（本 lane 只编辑源码、测试与文档，由主控统一运行）。

## 1. 偏好 store（`apps/desktop-ui/src/domains/mechanical/tree-options-store.ts`）

- 单一版本化 key：`yacr.mechanical.treeOptions`（`TREE_OPTIONS_STORAGE_KEY`），
  `TREE_OPTIONS_STORAGE_VERSION = 1`，v1 JSON
  `{version:1, scrollSelectedIntoView:boolean}`；默认 `scrollSelectedIntoView: true`。
- 仅保存一个真实的界面偏好：选中项变化时是否把树中的有效选中行滚动到可视区。不是文档
  属性，不是 CAD 命令，不经 IPC，不写 `.ymodel`，不进撤销。
- 容错 hydrate（模块加载时执行一次，测试可重放）：
  - 缺失 / 非法 JSON / 版本不符 / 非对象 / `scrollSelectedIntoView` 缺失或非 boolean /
    超过 4096 字符 → 默认 `true`，**不写不删** storage；
  - 多余未知字段忽略；字符串、数组、数字等非对象 payload 拒绝；
  - 合法 `true`/`false` 恢复；仅当内存快照真实变化才通知订阅者。
- 写路径：`setTreeScrollSelectedIntoView(enabled)` 仅在值为 boolean 且与当前值不同时
  写入该单一 key（序列化顺序 `version, scrollSelectedIntoView`）并发布新冻结快照；相同值或
  非法值 no-op，不写 storage、不通知、保持快照引用。写入失败（配额 / 私有模式）被捕获，
  内存状态仍生效。
- 订阅：`treeOptionsSnapshot()` 返回冻结对象（默认快照也冻结）；
  `subscribeTreeOptions(listener)` 返回取消订阅函数。
- `resetTreeOptions()` 恢复默认 `true` 并删除 key（即使内存已是默认也会清理陈旧 entry），
  只有偏好真实变化才通知。
- 所有 storage 访问（属性读取、`getItem`、`setItem`、`removeItem`）均包裹 try/catch；
  模块本身无 React、DOM/window、IPC、命令、定时器引用，仅访问
  `globalThis.localStorage` 及注入 storage。
- 测试注入 seam：`setTreeOptionsStorageForTests(storage)`、`reloadTreeOptionsForTests()`、
  `hydrateTreeOptions()`、`parseTreeOptionsStorage(raw)`。

## 2. 菜单组件（`apps/desktop-ui/src/domains/mechanical/TreeOptionsMenu.tsx`）

- 渲染于树过滤行（`.sw-tree__filter`）右侧的 `.sw-tree__options`：
  - 按钮 class `sw-tree__options-button`，图标 `settings`，`title` / `aria-label` 均为
    `t('mechanical.tree.options')`，`aria-haspopup="menu"`，`aria-expanded={open}`；
    点击开/关菜单。
  - 菜单 `role="menu"`、`aria-label` 复用 `mechanical.tree.options`，仅在 `open` 时渲染。
  - 唯一项 `role="menuitemcheckbox"`、`aria-checked={options.scrollSelectedIntoView}`、
    `data-tree-option="scroll-selected"`，class 按状态含 `is-checked`，文本键
    `mechanical.tree.option.scroll_selected`；勾选标记用既有 `Icon name="check"`，未选中时
    CSS 保持占位、避免标签位移。
  - 点击项：`setTreeScrollSelectedIntoView(!options.scrollSelectedIntoView)`，随后
    `setOpen(false)` 关闭菜单（开关后不保持打开）。
- 关闭行为：菜单打开期间在 document 注册捕获阶段 `pointerdown` / `keydown` 监听；
  外部指针按下（`rootRef.current.contains(event.target)` 为 false）关闭，`Escape`
  `preventDefault()` 后关闭；`open` 变 false 或组件卸载时移除两监听；effect 在
  `!open` 时提前返回。
- 组件通过 `useSyncExternalStore(subscribeTreeOptions, treeOptionsSnapshot, treeOptionsSnapshot)`
  自行订阅 store，无 IPC、无文档状态、无新增命令、无 localStorage 直接访问、无硬编码中文。

## 3. 树接线与自动滚动 gating（`MechanicalTree.tsx`）

- 过滤行内（清除过滤按钮后）渲染 `<TreeOptionsMenu />`；树自身
  `const treeOptions = useSyncExternalStore(subscribeTreeOptions, treeOptionsSnapshot, treeOptionsSnapshot);`
  用于滚动 effect 的 gating。
- 自动滚动 effect（原“Bring the effective selected row into view”区域）：
  - 保留 `if (selectedKey === null) return;`、`if (list === null) return;`、
    `node.scrollIntoView({ block: 'nearest' });`、`typeof node.scrollIntoView !== 'function'`
    检查，不抢焦点；
  - 新增门禁 `if (!treeOptions.scrollSelectedIntoView) return;`；
  - 依赖数组改为 `[selectedKey, treeOptions.scrollSelectedIntoView]`：
    `false → true` 且已有 `selectedKey` 时立即滚动一次；`true → false` 时不滚动、无其它动作。
- 其余行为（`localSelectedKey`/`selectedKey` 计算、过滤、rollback 条、右键/More/删除确认
  菜单、选择与编辑）未变；源码行数由 974 增至 980（≤1000）。
- 无新命令名、无新 IPC 调用（`invoke` 仍仅 `cad_command`、`cad_select_entities`）；树源码
  不直接引用 storage。

## 4. i18n（`crates/cad-ui-core/i18n/{zh-CN,en}.json` 成对）

| key | zh-CN | en |
|---|---|---|
| `mechanical.tree.options` | 树选项 | Tree options |
| `mechanical.tree.option.scroll_selected` | 滚动到选中项 | Scroll selected item into view |

两目录键集一致；无参照软件品牌词、无未实现/宿主类文案。

## 5. 样式（`apps/desktop-ui/src/domains/mechanical/mechanical-tree-options.css`，新文件）

- 所有规则以 `:root[data-domain="mechanical"]` 限定，机械域作用域。
- `.sw-tree__options` 相对定位；`.sw-tree__options-button` 18px 图标按钮与 hover/focus-visible；
  `.sw-tree__options-menu` 绝对定位于按钮下方右侧（`z-index: 40`），面板背景/边框/阴影；
  `.sw-tree__options-item` 菜单项 hover/focus-visible；`.sw-tree__options-check` 默认
  `visibility: hidden`，`.sw-tree__options-item.is-checked .sw-tree__options-check` 显示。
- 组件自身 `import './mechanical-tree-options.css';`。

## 6. 测试（新增，均 NOT RUN）

- 新 `apps/desktop-ui/test/tree-options.test.ts`（Node，纯 JS；除 store 行为外均为源码断言）：
  - store 默认值/key/版本/冻结快照；真实变化只写单一 key、相同/非法值 no-op、订阅与取消、
    旧快照不变；
  - parser 拒绝缺失/坏 JSON/版本不符/非对象/字段缺失或类型错误/超长 payload，忽略多余字段；
  - hydrate 缺失/坏 JSON/版本不符回退默认且不写不删；合法值恢复；外部写入/清除后重 hydrate
    不回写；重启/注入 hook 恢复；
  - reset 在默认状态也清 key、非默认才通知；storage 抛错/阻断仍保留内存状态；
  - `TreeOptionsMenu.tsx` 的 a11y 属性、toggle+关闭、外部点击/Escape 监听与清理、无 IPC/
    无本地化硬编码/无 CJK/可剥离语法/相对导入带扩展名/≤1000 行；
  - `MechanicalTree.tsx` 渲染菜单于过滤行内、自动滚动 gate 与依赖数组、`scrollIntoView`
    仍在、无新 IPC、≤1000 行；
  - 新 CSS 机械作用域与关键定位/勾选规则；
  - 双目录 i18n 精确键与文案；
  - store 无 React/DOM/IPC/其它 storage，≤1000 行。
- 既有树测试复核（人工 grep，未改断言）：`mechanical-tree-filter.test.ts` 的
  `sw-tree__filter`/无 storage/IPC 断言、`mechanical-tree-selection.test.ts` 的自动滚动
  reveal 区域断言、`mechanical-tree-structure.test.ts` 等仍由所保留源码满足；无精确结构
  断言需要放宽。

## 7. 边界与非目标

- 仅新增一个界面偏好与菜单；不改变树的过滤、选择、右键菜单、rollback、删除确认行为，
  不新增树交互语义（无“假拆分”行为）。
- 不改 Rust、命令表、ribbon、帮助中心；无新命令名、无 `.ymodel` schema/minor 变化。
- 证据边界：本轮只做源码/测试文本编辑与静态断言，**未运行**任何编译、测试、类型检查、
  构建或截图；菜单实际渲染、定位、在滚动托盘中的裁切表现与键盘焦点行为均 NOT VERIFIED。

## 8. 主控验证命令（本 lane **全部 NOT RUN**）

```bash
# 新前端契约测试
(cd apps/desktop-ui && node --test test/tree-options.test.ts)

# 受影响的既有树测试
(cd apps/desktop-ui && node --test \
  test/mechanical-tree-filter.test.ts \
  test/mechanical-tree-selection.test.ts \
  test/mechanical-tree-structure.test.ts \
  test/mechanical-tree-context-toolbar.test.ts \
  test/context-toolbar-preference.test.ts)

# 前端类型检查 + 全部测试 + 构建
(cd apps/desktop-ui && npm test)
(cd apps/desktop-ui && npm run build)

# 仓库门禁
python3 scripts/check-file-size.py
python3 scripts/check-file-naming.py
python3 scripts/check-i18n.py
```

## 9. 风险点 / 备注

- 菜单为 `position: absolute` 且依赖过滤器行的相对定位容器；若机械托盘主体存在 `overflow:
  hidden`，下拉可能被裁切（本轮未做运行/截图验证，主控可在 UI 中检查）。
- 未新增 React 渲染测试；菜单交互（点击、外部点击、Escape）仅以源码契约断言，运行时未验证。
- store 在模块加载时 hydrate；Node 测试通过注入 storage 隔离全局状态，生产环境无
  `localStorage` 时静默使用默认值。
- 手动测试的“自动滚动”仅是 effect 逻辑 gating；没有新增对滚动 API 的替代或回退。
- 本 lane 未运行任何编译/测试/类型检查/构建/截图命令（按约束），所有结果待主控验证。
