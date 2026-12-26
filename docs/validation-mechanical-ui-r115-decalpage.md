# 第 115 轮机械设计域：DisplayManager 增加 Decals（贴花）页

全部验证 **NOT RUN**（本 lane 只编辑源码、测试与文档，由主控统一运行）。

## 范围与前置

- 工作树分支 `solidworks/r115-decalpage`，基于 main `e1f5693a7`（含第 114 轮全部工作）。
- 只修改前端机械 DisplayManager 的页模型、页 store 注释、组件接线、新空态组件、机械作用域 CSS、
  两目录 i18n 的 `mechanical.manager.decals*` 键与相关前端测试；不改 Rust、ribbon、命令表
  （`catalog-*.ts` / `command-domains.ts`）、帮助中心、DesignTable、TreeOptions、
  ConfigurationManager；不新增命令名、不新增存储键、不新增 IPC / 文档读取。
- 本项目没有贴花数据模型（文档无贴花表、渲染器无贴花支持），因此本页按 AGENTS.md 铁律 2
  显式建模为**尚未提供**的空态：只显示一句中性说明，不列假贴花行、不放假缩略图、不读文档数据、
  不提供假操作按钮。

## 页序与键盘模型（`display-manager.ts`）

- `DisplayManagerTab` 增加 `'decals'`；`DISPLAY_MANAGER_TABS` 由 6 项扩为 7 项，顺序为：
  `appearance`（默认，未改）、`decals`、`lights`、`cameras`、`scenes`、`shadows`、`fog`。
- 新页描述符：`{ id: 'decals', labelKey: 'mechanical.manager.decals' }`，紧跟 `appearance`。
- `nextDisplayManagerTab` 按数组长度/顺序自动工作：
  - `appearance` → ArrowRight → `decals` → ArrowRight → `lights`；
  - `lights` ← ArrowLeft ← `decals` ← ArrowLeft ← `appearance`；
  - 左绕回 `appearance` ← ArrowLeft ← `fog`；右绕回 `fog` → ArrowRight → `appearance`；
  - Home → `appearance`，End → `fog`；其它键返回 `null`。
- 默认页仍为 `appearance`，未改。

## 页 id 校验与持久化（`display-manager-store.ts`）

- 未新增存储键：仍只读/写/清 `yacr.mechanical.displayPage`（`{version:1,tab:'...'}`）。
- hydrate 的合法页集合从 `DISPLAY_MANAGER_TABS.find(entry => entry.id === tab)` 派生，因此
  `decals` 被接受并可从存储恢复；`setDisplayManagerTab` 的合法集合从
  `DISPLAY_MANAGER_TABS.some(entry => entry.id === tab)` 派生，`decals` 可选中并持久化。
- 6 页时代的其它页（`appearance`/`lights`/`cameras`/`scenes`/`shadows`/`fog`）继续接受；
  `not-a-page`、`decal`、数字、旧版本（version 0/2）等坏值继续回默认 `appearance` 且不写存储。
- 仅更新了模块头与函数注释中的页数与页名（6→7，加入 Decals），无行为改动。

## 组件接线

- `MechanicalDisplayManager.tsx`：新增
  `import { DisplayDecalsBody } from './DisplayDecalsBody.tsx';`，在面板条件链中加入
  `tab === 'decals' ? (<DisplayDecalsBody />)`。tab 条本就由
  `DISPLAY_MANAGER_TABS.map(entry => (...))` 渲染，故“贴花”tab 自动出现，保持
  `role="tab"`/`aria-selected`/`aria-controls`/`aria-labelledby`/`tabIndex` 与既有键盘语义一致。
- 新 `DisplayDecalsBody.tsx`：根 `<div className="display-decals">`，内含
  `<p className="display-decals__empty" role="status">{t('mechanical.manager.decals.empty')}</p>`；
  只依赖 `useI18n`，无 props 数据、无 `invoke`、无 `useShell`、无 store 读取、无 `useState`/
  `useEffect`、无列表/按钮/输入/图片、无数组假数据；无硬编码中文。

## 未建模状态说明

- 页内文案明确“尚未提供贴花列表。/ The decal list is not available yet.”：空态是用户面向的
  中性说明，不出现参考商业软件名、开发术语、内部路径或 “TODO”。
- 不把缺失的贴花模型渲染成“空列表成功”：本页不声称存在贴花数据，只声明列表尚未提供。
- 不修改文档、不新增命令、不新增 IPC、不新增 localStorage 键；选中页仍只走既有 page store。

## i18n（`crates/cad-ui-core/i18n/{zh-CN,en}.json`，成对新增）

- `mechanical.manager.decals`：zh `贴花` / en `Decals`。
- `mechanical.manager.decals.empty`：zh `尚未提供贴花列表。` /
  en `The decal list is not available yet.`
- 未改任何 `draw.*` 键；两目录键集保持一致。

## CSS（`mechanical-display.css`）

- 新增 2 条规则，均带 `:root[data-domain="mechanical"]` 作用域：
  `.display-decals`（最小尺寸/字号）与 `.display-decals__empty`（边距/内边距/`--text-dim`/
  `overflow-wrap: anywhere`）。全部既有规则仍为机械作用域；无外部资源。

## 测试

- 新增 `apps/desktop-ui/test/display-manager-decals.test.ts`：
  - 纯测试：`DISPLAY_MANAGER_TABS.length === 7`、`decals` 紧跟 `appearance`、labelKey；
    默认页 `appearance`；`nextDisplayManagerTab` 的 `appearance→decals→lights`、左绕回、
    Home/End、忽略键。
  - store 行为（注入 storage fake，不渲染 React）：`decals` hydrate/选中/持久化；
    6 页旧页仍合法；未知页与坏版本回默认且不写存储。
  - 组件源码断言：`DisplayDecalsBody.tsx` 使用 `t('mechanical.manager.decals.empty')`、
    `display-decals`/`display-decals__empty`、`role="status"`，无 `invoke`/`useShell`/命令/
    storage/fetch/`useState`/`useEffect`/`.map`/列表/按钮/数组假数据；`MechanicalDisplayManager`
    导入并渲染该 body，tab 来自共享列表；store 仅一个 `yacr.*` 存储键。
  - i18n 双目录键集与精确文案、无品牌/开发术语；CSS 作用域与类名；文件 ≤1000 行。
- 既有测试同步（不放宽断言）：
  - `mechanical-display-manager.test.ts`：页数 6→7、页序加 `decals`、键盘断言改为
    `appearance→decals→lights`/`lights←decals←appearance`、“all six”测试名改 seven、
    i18n 键列表与精确文案加 Decals、CSS token 加 `.display-decals`/`.display-decals__empty`、
    组件 import/分支断言、文件行数清单加 `DisplayDecalsBody.tsx`。
  - `mechanical-display-cameras.test.ts`：`DISPLAY_MANAGER_TABS` 顺序断言加 `decals`。
  - `mechanical-display-lights.test.ts`：顺序断言加 `decals`；键盘断言同步。
  - `mechanical-manager-drag.test.ts`：`mechanical.manager.*` 键集精确列表加入
    `mechanical.manager.decals` 与 `mechanical.manager.decals.empty`，标题/消息同步 round 115。
  - 已 grep 确认 `ui-copy-clean-*` 未对 `mechanical.manager.*` 前缀/计数做断言，无需改动。

## 主控验证命令（全部 NOT RUN）

```text
(cd apps/desktop-ui && npm test)                                  NOT RUN
(cd apps/desktop-ui && node --test test/display-manager-decals.test.ts) NOT RUN
(cd apps/desktop-ui && node --test test/mechanical-display-manager.test.ts) NOT RUN
(cd apps/desktop-ui && node --test test/mechanical-display-cameras.test.ts) NOT RUN
(cd apps/desktop-ui && node --test test/mechanical-display-lights.test.ts) NOT RUN
(cd apps/desktop-ui && node --test test/mechanical-manager-drag.test.ts) NOT RUN
(cd apps/desktop-ui && npm run build)                             NOT RUN
python3 scripts/check-i18n.py                                     NOT RUN
python3 scripts/check-file-size.py                                NOT RUN
python3 scripts/check-file-naming.py                              NOT RUN
```

## 改动文件

- `apps/desktop-ui/src/domains/mechanical/display-manager.ts`
- `apps/desktop-ui/src/domains/mechanical/display-manager-store.ts`
- `apps/desktop-ui/src/domains/mechanical/MechanicalDisplayManager.tsx`
- `apps/desktop-ui/src/domains/mechanical/DisplayDecalsBody.tsx`（新）
- `apps/desktop-ui/src/domains/mechanical/mechanical-display.css`
- `crates/cad-ui-core/i18n/zh-CN.json`
- `crates/cad-ui-core/i18n/en.json`
- `apps/desktop-ui/test/display-manager-decals.test.ts`（新）
- `apps/desktop-ui/test/mechanical-display-manager.test.ts`
- `apps/desktop-ui/test/mechanical-display-cameras.test.ts`
- `apps/desktop-ui/test/mechanical-display-lights.test.ts`
- `apps/desktop-ui/test/mechanical-manager-drag.test.ts`
- `docs/validation-mechanical-ui-r115-decalpage.md`（新）

## 风险点

- 仅源码/测试/文档改动，未运行任何测试、tsc、构建或截图；由主控统一验证。
- 新 i18n 文案与页序断言若主控另有全量键计数/快照断言，需要按新事实同步。
- 现有 `mechanical-display.css` 测试要求所有选择器以 `:root[data-domain="mechanical"]`
  开头；新规则已遵守。
