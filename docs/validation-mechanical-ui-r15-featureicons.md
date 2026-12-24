# 机械设计域 UI 复刻第 15 轮：FeatureManager 特征右键菜单五行真实图标（2026-12-25）

本轮利用第 14 轮已存在的共享 `ContextMenu` 可选 `icon` 能力，为机械域
FeatureManager 特征行右键菜单的 5 行补上真实图标。不新增命令、IPC、存储或
i18n 键；行的 id/key/command/enabled/顺序/时长不变；不修改共享 `ContextMenu`
的通用行为（第 14 轮已支持 `icon` 并条件渲染 `Icon`），CSS 无需改动。

## 1. 改动文件

| 文件 | 内容 |
|---|---|
| `apps/desktop-ui/src/domains/mechanical/feature-menu.ts` | `buildFeatureMenu` 的 5 行各加一个 `icon`：suppress `eyeOff`、unsuppress `eye`、rollback `undo`、rollforward `redo`、edit `pencil`；头部注释说明图标仅表现层、经共享 `ContextMenu` 直接传 `Icon` 名称 |
| `apps/desktop-ui/test/feature-tree-menu.test.ts` | 新增：5 行精确 icon 映射与完整 `[id,key,command,enabled]` 断言；suppressed 与无可用 order 行禁用时保留图标；静态断言 key 未变、仅使用已有共享图标名、无字面 command、无 IPC/storage/fetch/class 面 |
| `docs/validation-mechanical-ui-r15-featureicons.md` | 本记录 |

## 2. 图标映射

| 菜单行 | id | icon | command |
|---|---|---|---|
| 抑制 | `feature.suppress` | `eyeOff` | `FEATURESUPPRESS <order>`（无可用 order 时 `null`） |
| 解除抑制 | `feature.unsuppress` | `eye` | `FEATUREUNSUPPRESS <order>`（无可用 order 时 `null`） |
| 回滚 | `feature.rollback` | `undo` | `ROLLBACK <order>`（无可用 order 时 `null`） |
| 恢复 | `feature.rollforward` | `redo` | `ROLLFORWARD`（无可用 order 时 `null`） |
| 编辑特征 | `feature.edit` | `pencil` | `null`（chrome-local，仍只载入编辑条） |

图标名均为 `icons.tsx` 既有成员；共享 `ContextMenu` 只把 `item.icon` 传给
`Icon`，未知/占用名不进入 class（本轮未改 `ContextMenu`/CSS）。

## 3. 行为边界

- 未改行顺序、id、key（5 个既有 i18n key）、command 构造、enabled 规则
  （suppress 仅 applied 且 order 可用；unsuppress 仅 suppressed 且 order 可用；
  rollback/rollforward/edit 仅在 order 可用时启用）与任何时长。
- 禁用行仍带图标（既有共享菜单行为）；`command: null` 未被强转。
- 未新增命令/IPC/存储/i18n；未改其它菜单/图标、Rust、TaskPane、RibbonReset、
  Copy7、Reference；未改 `ContextMenu` 通用行为与 CSS。
- 涉及的代码文件均 ≤1000 行：`feature-menu.ts` 124 行、`feature-tree-menu.test.ts`
  205 行（人工 `wc -l` 统计）。

## 4. 主控最小测试命令

```bash
(cd apps/desktop-ui && node --test \
  test/feature-tree-menu.test.ts \
  test/context-menu.test.ts \
  test/mechanical-rollback-bar.test.ts \
  test/mechanical-domain.test.ts \
  test/mechanical-tree-feature-tone.test.ts \
  test/mechanical-tree-filter.test.ts \
  test/mechanical-tree-row-tone.test.ts \
  test/mechanical-tree-selection.test.ts \
  test/mechanical-tree-structure.test.ts)

# 或前端全量（tsc --noEmit + node --test）：
(cd apps/desktop-ui && npm test)

# 文件行数门禁：
python3 scripts/check-file-size.py
```

## 5. 本轮验证状态

- 测试：**NOT RUN**（按本轮实施约束，未运行任何测试/构建命令）。
- 构建/tsc：**NOT RUN**。
- 截图/真实宿主外观：**NOT RUN**（未使用系统截图工具）。
- 已做静态自查：`git diff`、`git status`、涉及文件行数统计（人工）。

## 6. 未验证点

1. 未运行 `node --test`/`tsc --noEmit`/Vite 构建；类型检查与测试结果 **NOT VERIFIED**。
2. 新增测试断言尚未实际执行；若其它测试对菜单 item 整对象有 deepEqual，需主控
   按实跑结果补充（本轮已检索 `buildFeatureMenu`/`feature.suppress` 引用，未发现
   其它整对象断言）。
3. 五行图标在真实主题、WebKit/实际菜单宽度下的对齐、灰态观感未做屏幕/像素验证。
