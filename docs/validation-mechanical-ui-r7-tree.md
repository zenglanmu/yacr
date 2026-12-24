# 机械设计域 FeatureManager 设计树结构（第 7 轮 tree lane）

本轮只调整机械域设计树的结构呈现，不改命令、IPC、存储、Rust、CSS 或其它机械工具面板。

## 改动

- `apps/desktop-ui/src/domains/mechanical/MechanicalTree.tsx`
  - 移除由 `features.length > 0` 生成的 `mechanical.panel.feature_base`（凸台/基体）伪文件夹；
    宿主返回的真实 feature 行现在直接渲染在草图分组之后、焊件分组之前，保持宿主求值顺序。
  - 回滚条仍由完整 `allFeatures` 计算 `rollbackAfter`/`rollbackIndex`，仍通过
    `{index === rollbackIndex ? rollbackBar : null}`（行前）与
    `{rollbackIndex === features.length ? rollbackBar : null}`（末尾）插入；`data-feature-index`
    和拖拽时读取真实行矩形的逻辑未变。
  - 实体分组沿用既有 `mechanical.panel.body_folder` 文案，把真实 `bodies.length` 直接附在名称内
    （如 `实体 (1)`），不再用右侧独立的 `.sw-tree__meta` 数字字段；无 body 行时不渲染目录，
    body 行仍逐行来自真实投影。
  - 根节点 basename/title、过滤输入、无匹配提示、折叠参数工具、组件/配合/草图/焊件/切割清单、
    行点击选择、双击/右键编辑菜单均未改动。
- `apps/desktop-ui/test/mechanical-tree-structure.test.ts`（新增）
  - 钉住无伪 feature 文件夹、feature 行分组顺序、两种回滚条插入位置、
    body 目录名内真实计数、过滤/空/截断语义、命令/IPC/存储不变、机械域作用域 CSS 与 1000 行上限。
- 既有测试未放宽：`mechanical-tree-filter.test.ts`、`mechanical-rollback-bar.test.ts`、
  `mechanical-manager-chrome.test.ts`、`mechanical-tray-resize.test.ts`、
  `selection-breadcrumbs.test.ts`、`feature-tree-menu.test.ts` 的选择/回滚/过滤断言保持原样。

## 主控最小验证命令

```bash
cd apps/desktop-ui
node --test \
  test/mechanical-tree-structure.test.ts \
  test/mechanical-tree-filter.test.ts \
  test/mechanical-rollback-bar.test.ts \
  test/mechanical-manager-chrome.test.ts \
  test/mechanical-tray-resize.test.ts \
  test/selection-breadcrumbs.test.ts \
  test/feature-tree-menu.test.ts
```

涉及 `MechanicalTree.tsx` 的 TSX 类型检查仍需由主控运行完整 `npm test`（含 `tsc --noEmit`）。

## 本轮执行状态

- 前端契约测试：**NOT RUN**（子智能体未运行测试/构建）。
- 前端类型检查/构建：**NOT RUN**。
- 截图/真实宿主运行：**NOT RUN**（未使用系统截图工具，未启动宿主）。
- 已执行：`node --check apps/desktop-ui/test/mechanical-tree-structure.test.ts` 与
  `git diff --check`（仅语法/空白检查，不是测试证据）。
