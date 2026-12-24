# 机械设计域 UI 复刻第 4 轮：Selection Breadcrumbs 隐藏条件（2026-12-25）

本轮补齐官方参考中的两个隐藏条件（`docs/solidworks-2026-ui-reference.md`
§2.4 / §4.3），保留上一轮的空选/多选/非机械域/移动端/viewer/无文档门控：

1. 当前活动管理器为 PropertyManager（`'mechanical.properties'`）时不渲染面包屑、
   不请求机械树；管理器切回其它 id 时恢复。
2. 当前单选择的对象类型属于注释/尺寸类时不渲染、不请求机械树。
   纯谓词覆盖 `AcDbDimension`、`AcDbText`、`AcDbMText`、`AcDbLeader`、
   `AcDbMultiLeader`、`AcDbTable`、`AcDbHatch`；`AcDbAttributeDefinition`
   属于块定义成员而不是放置的注释/尺寸对象，明确排除。缺失或未知 type 不隐藏，
   保持原有 `document -> type #id` 无树回退。

实现：

- `selection-breadcrumb.ts` 新增纯常量/谓词
  `ANNOTATION_DIMENSION_TYPES`、`isAnnotationDimensionType`、
  `isAnnotationDimensionSelection`（不访问 DOM/全局/存储/IPC）。
- `SelectionBreadcrumbs.tsx` 用
  `useSyncExternalStore(subscribeMechanicalManager, mechanicalManagerSnapshot, mechanicalManagerSnapshot)`
  订阅并行 PM lane 提供的 `mechanical/manager-store.ts`，并在 early return 前
  无条件调用；两个新条件并入现有 `active` 门控，`requestKey` 随之为 `null`，
  不触发 `readMechanicalTree`。不写 manager store、不新增命令/IPC/存储/i18n key，
  不修改 CSS。
- `selection-breadcrumbs.test.ts` 扩展纯谓词行为与组件/目录/i18n 源码契约测试；
  manager store 模块存在时额外执行订阅/退订回落行为测试，本分支尚未合并
  PM lane 时该用例显式 `skip`（不创建该模块）。

## 证据边界

- 本轮所属并行 lane 明确不运行任何测试或构建；以下均为 **NOT RUN**：
  - `node --test test/selection-breadcrumbs.test.ts`
  - `npm test` / `npm run build`
  - `python3 scripts/check-i18n.py`
  - `python3 scripts/check-file-size.py`
  - `python3 scripts/check-file-naming.py`
- `SelectionBreadcrumbs.tsx` 依赖 `domains/mechanical/manager-store.ts`，该模块由
  并行 PM lane 在本分支之外创建；主控合并时须先合 PM lane，否则本分支
  `tsc --noEmit`/构建会因缺模块失败（本轮不创建、不修改该模块）。
- 未验证：真实桌面宿主中点击 PropertyManager/切回设计树时面包屑的出现/消失时序、
  真实注释/尺寸对象（含块属性定义、多行文字、表格、填充）在画布中的选择与渲染、
  `Show breadcrumbs on selection` / `Show breadcrumbs at mouse pointer` 选项与
  `D` 键放置（本轮仍未实现，注释中保持 NOT covered）；真实 GPU/真机/像素证据。
- 未改 Rust、DomainRibbonBand、Topbar/StatusBar/ViewCube/tabs、DomainTray、CSS、
  i18n 目录或 manager-store。

## 主控最小验证命令

```bash
cd apps/desktop-ui
node --test test/selection-breadcrumbs.test.ts
npm test
npm run build
cd ../..
python3 scripts/check-i18n.py
python3 scripts/check-file-size.py
python3 scripts/check-file-naming.py
```
