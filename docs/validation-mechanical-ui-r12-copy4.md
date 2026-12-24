# 机械设计域 UI 复刻第 12 轮：第四批用户文案去开发口吻（2026-12-25）

本轮清理 `layers.*`、`properties.*`、`drawing.*`、`selection_filter.*`、`layout.*`
中仍含开发词的 35 个 i18n 值（layers 4、properties 2、drawing 9、selection_filter 10、
layout 10），双目录同步。不改功能、键集、占位符、TSX、Rust、命令或行为；未触碰
`draw.kind.*` 与 `ribbon.*`。

## 改写要点

- `layers.*` 遗留项：图层特性无法保存、说明属性/组过滤器/逐图层过滤器归属缺失，
  菜单不可用项统一为“暂不可用：……”并保留具体原因。
- Quick Select 遗留项：帮助不可用；四个额外特性归入“其他特性 / Other properties”。
- `drawing.*`：保留“仅支持 LINE，圆/弧半径与角度智能尺寸不可用”“只读汇总，不包含
  派生列与逐源数量”、模型项目/投影视图/工程图属性/焊接符号当前不可用及其缺失能力，
  BOM 汇总保留 `{sources}` 占位符。
- `selection_filter.*`：保留单一顶层 `FILTER <expr>` 表达式、`filter.nfl` 命名过滤器
  不可用、嵌套 `Begin/End` 不支持、X/Y/Z 坐标参数不支持、10 个属性与比较运算符、
  双引号不可用、值记号、`Select...` 与 `Add Selected Object` 当前禁用。
- `layout.*`：布局菜单不可用项保留停靠、绘图标准设置、导出到模型空间、样板、作为
  图纸导入、移动/复制对话框、发布、多选等具体限制；“复制布局”仍作为替代入口；
  视口比例修改命令/比例数据不可用。

完整 key 清单在 `apps/desktop-ui/test/ui-copy-clean-batch4.test.ts` 的 `KEYS`（35 个）。

## 测试更新

- `apps/desktop-ui/test/object-selection-filters.test.ts`
  - `selection_filter.apply_hint` 英文断言由 `Named filters are not modelled` 改为
    `Named filters are not available`，保留 `FILTER <expr>` 断言。
- 新增 `apps/desktop-ui/test/ui-copy-clean-batch4.test.ts`
  - 35 个 key 在双目录都存在、非空，且不含
    `尚未实现|未实现|未建模|未接线|宿主|本构建|本宿主|本版本|pending|not implemented|
    not modeled|not modelled|not wired|host|ADR|cad_status|cad_layers|this build|
    占位|placeholder`；
  - 双目录键集一致、每个 key 的占位符一致，`drawing.bom_panel.rollup_hint` 保留
    `{sources}`；
  - 保留 LINE-only、只读汇总、命名过滤器不可用、坐标参数不支持、FILTER 表达式与
    布局菜单/视口比例不可用等真实语义边界。

## 证据边界

- 按本轮指令**未运行任何测试/构建命令**，以下全部 **NOT RUN**：
  - `cd apps/desktop-ui && node --test test/ui-copy-clean-batch4.test.ts test/object-selection-filters.test.ts test/quick-select.test.ts test/layout-context-menu.test.ts test/layout-hamburger-menu.test.ts test/layer-row-menu.test.ts test/mechanical-copy-clean.test.ts test/ui-copy-clean-batch3.test.ts`
  - `cd apps/desktop-ui && npm test`
  - `cd apps/desktop-ui && npm run build`
  - `python3 scripts/check-i18n.py`
- 仅做静态核对：目标前缀扫描开发词为 0、`json.load` 可解析、双目录键集与占位符一致、
  `git diff --check`。
- UI/真实宿主渲染与多载体行为：**NOT VERIFIED**（本轮只改 i18n 文案与测试契约）。
