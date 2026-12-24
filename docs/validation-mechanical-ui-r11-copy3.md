# 机械设计域 UI 复刻第 11 轮：图层与属性文案去开发口吻（2026-12-25）

本轮继续清理 `layers.*` 与 `properties.*` 中仍含开发词的 39 个 i18n 值
（`layers.*` 24 个、`properties.*` 15 个），双目录同步；不改功能、键集、
占位符、TSX、Rust、命令或行为，也未触碰 `ribbon.*`。

## 改写要点

- 冻结图层：保留“本会话隐藏”“与关闭图层相同的可见性路径”“按下可解冻”，
  其他冻结规则明确为“暂不支持”。
- 恢复掩码：写成“当前环境未提供恢复掩码，无法只恢复勾选的特性；请保留全选，
  以执行完整恢复”。
- 帮助占位：改为“此列暂无帮助内容”“此对话框暂无帮助内容”。
- 菜单不可用项：保留外部参照图层特性/协调、全视口冻结新建、隔离图层、
  合并图层等具体功能名称，写成“暂不可用：不支持……”。
- 线型/线宽：保留当前值不在可用选项、`.lin` 库无法解析或加载、
  “加载或重载线型”对话框文件控件保持禁用等事实。
- 图层状态确认：保留更新/导出/导入/重命名/保存未确认，以及
  `{name}`/`{path}`/`{old}`/`{new}` 占位符，去掉“宿主”。
- 待定列：保留打印样式、New VP Freeze、视口颜色/线型/线宽/透明度/打印样式、
  图层说明、当前视口冻结值等边界，去掉 `pending`、“本构建”与 `cad_layers`。
- Quick Select：保留 QSELECT 命令行、匹配与拒绝、不可用特性、
  对象类型过滤缺失、对话框内拾取不支持、自由文本输入、排除时不可追加、
  APPEND/EXCLUDE 互斥。
- 当前属性：保留当前图形中的真实设置、未显示的三维可视化/打印样式/厚度/
  UCS 图标位置等分组、二维视口的中心/高度/宽度含义与“未报告”状态。
- 已选属性：保留未显示的打印样式、超链接、厚度与三维可视化（材质）。
- 顶栏：保留 PICKADD 未提供、选择对象按钮禁用与绘图区选择说明。

完整 key 清单在 `apps/desktop-ui/test/ui-copy-clean-batch3.test.ts` 的 `KEYS`。

## 测试更新

- `apps/desktop-ui/test/layer-attributes.test.ts`
  - 冻结提示的旧断言 `not implemented` 改为 `other freeze rules are not supported`，
    保留“same visibility path”与“解冻”语义。
- `apps/desktop-ui/test/layer-attribute-editors.test.ts`
  - 线型库不可用与属性对话框帮助占位改为断言新文案
    （`Not available: ... .lin ... cannot be parsed or loaded`、
    `No help content is available for this dialog`）。
- `apps/desktop-ui/test/linetype-load-dialog.test.ts`
  - 保留 `Load or Reload Linetypes` 断言，新增 `.lin` 库无法解析与文件控件禁用的
    新断言，并确认提示不含 `not modelled|this build`。
- 新增 `apps/desktop-ui/test/ui-copy-clean-batch3.test.ts`
  - 39 个 key 在双目录都存在、非空，且不含
    `尚未实现|未实现|未建模|未接线|宿主|本构建|本宿主|本版本|pending|
    not implemented|not modeled|not modelled|not wired|host|ADR|cad_status|
    cad_layers|this build`；
  - 双目录键集一致、每个 key 的占位符一致；
  - 保留恢复掩码、冻结、Quick Select、属性分组、图层状态确认、视口待定列等
    真实语义词。

## 证据边界

- 按本轮指令**未运行任何测试/构建命令**，以下全部 **NOT RUN**：
  - `cd apps/desktop-ui && node --test test/ui-copy-clean-batch3.test.ts test/layer-attributes.test.ts test/layer-attribute-editors.test.ts test/linetype-load-dialog.test.ts test/layer-vp-actions.test.ts test/layer-states-ui.test.ts test/quick-select.test.ts test/current-properties.test.ts test/properties.test.ts test/properties-view.test.ts test/layers-attributes.test.ts test/layer-palette-copy.test.ts test/layer-column-customize.test.ts`
  - `cd apps/desktop-ui && npm test`
  - `cd apps/desktop-ui && npm run build`
  - `python3 scripts/check-i18n.py`
- 仅做静态核对：`git diff --check`、JSON 可解析（`json.load`）、
  双目录键集一致、39 个 key 占位符一致、对目标文案做开发词正则扫描且命中数为 0。
- 未验证：真实 UI 渲染后的长度换行/截断、英文在窄托盘中的布局、
  真实桌面宿主上的交互行为；本轮不改行为，因此不声称新增运行证据。
