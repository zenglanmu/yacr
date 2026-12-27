# 机械设计域能力复刻第 151 轮 lane `matecopy` 验证文档

范围：装配配合（mate）相关用户可见 i18n 提示文案审计与刷新、`AGENTS.md` 装配能力句同步、
测试断言核对。**无行为/逻辑/Rust/前端组件/命令改动**。

本 lane 是并行子智能体（分支 `solidworks/r151-matecopy`，工作树
`/home/zenglanmu/sources/rust/yacr-worktrees/r151-matecopy`，基于 main `41d4d70c2`，
含第 150 轮全部工作）。**未运行** `cargo test`/`cargo build`/`cargo check`/`npm test`/
`npm run build`/`npx tsc`/`python3 scripts/check-i18n.py`/任何门禁脚本/截图命令；仅编辑文件并
用 `git diff` 复核。以下全部验证项为 **NOT RUN**，运行结论 NOT VERIFIED，由主控验证。
主仓库 `/home/zenglanmu/sources/rust/yacr` 未改。

## 1. 改动文件

| 文件 | 内容 |
|---|---|
| `crates/cad-ui-core/i18n/zh-CN.json` | 仅值替换 6 个键：`draw.kind.mateflip.hint`、`assembly.mates.hint`、`assembly.mates.selection_hint`、`assembly.item.more_mates`、`mechanical.pending.assembly`（键集与占位符不变；这些键均无 `{...}` 占位符） |
| `crates/cad-ui-core/i18n/en.json` | 同 6 个键的英文对应值替换（与中文语义一致；键集/占位符不变） |
| `AGENTS.md` | 仅「装配体选项卡」段内装配能力句：子元素支持范围、子元素键持久化、角度参考方向、配合按钮启用选择数；九种已实现配合句与其它段落未动 |
| `docs/validation-mechanical-ui-r151-matecopy.md`（新） | 本文件 |

测试文件**未改**：见 §6（被改键没有精确旧文案断言，既有子串/DEV 词断言保持成立）。

未改：Rust 源码、前端 TS/TSX、其它 i18n 键、命令表/语法、`.ymodel` schema/minor、依赖/patch、
历史验证文档与其它文档。

## 2. 审计依据（读源码核对，非仅依据描述）

- `crates/cad-app/src/app_assembly.rs`：`flip_last_mate` 的 `MATEFLIP` 白名单纯
  `matches!((last.kind, last.sub_elements.len()),
  (Parallel, _) | (Coincident, 2) | (Concentric, 2) | (Tangent, 2) |
  (Angle, _) | (Perpendicular, _) | (Distance, _))`；白名单外（整组件 `Coincident`、
  `Lock`、`LockRotation`、`Symmetric`、`Tangent`/`Concentric` 非 2 子元素）按
  `mateflip.unsupported_kind` 拒绝且不切换标志。含球心的 `Concentric`、无翻转解的
  `Tangent`、无翻转解的 `Angle`/`Perpendicular`/`Distance` 在切换前预校验并以
  `unsupported_reference`/`tangent_unsupported` 拒绝、零写入。
- `crates/cad-app/src/assembly/mate_flip.rs`：`flipped_mate_delta` 覆盖
  `Angle`/`Perpendicular`（整组件或两个子元素）、`Distance`（整组件或两个子元素）；
  `angle_side_delta` 在 `0°/180°`（`sin≈0`）返回 `None`；`distance_flip_delta` 对
  非正距离返回 `None`。`Parallel`/`Coincident`/`Concentric`/`Tangent` 的翻转由
  `flipped` 标志传入求解器（`sub_element_delta`/`tangent_delta`/`line_*_delta`）。
- `crates/cad-app/src/assembly/assembly_mate.rs`：`sub_element_delta` 分发：
  - 面/面、边/边与线性对（轴/边任意组合）的 `Coincident`/`Parallel`：反向第二方向，
    `flipped` 取负；`Parallel` 不平移（偏移保持），线性 `Coincident` 只旋转并对齐到第一
    支撑线、轴向滑动自由。
  - `Angle`/`Perpendicular`：整组件走 `origin_angle_flip_delta`（绕世界 Z、以第一组件
    局部 X 为基准）；面/面、边/边走 `angle_side_delta`；线性对走 `line_angle_delta` /
    `line_perpendicular_delta`（`flipped` 取负，仍保持垂直）。
  - `Distance`（两个子元素）覆盖：面/面、轴/轴、边/边、轴/边任意顺序、平面与平行的
    轴/边、平面与球心、线性参考（轴/边）与球心；`line_pair_distance_delta`、
    `face_line_distance_delta`、`face_center_distance_delta` 的 `flipped` 镜像另一侧；
    `center_pair_distance_delta`（两球心）`flipped` 返回 `None`。
  - `Concentric`：`Axis`/`Axis` 反向第二轴；`flipped` 对含 `Center` 的组合无方向，
    `MATEFLIP` 预校验拒绝。
  - `Tangent`：`tangent_pair_supported` 接受平面–圆柱/圆锥/球面、圆柱–圆柱、
    圆柱–球面、圆锥–球面、球–球（两顺序）；`tangent_pair_supported_cone` 接受
    平面–圆锥、圆锥–球面；圆锥–圆锥/圆锥–圆柱/圆锥–边不支持。`tangent_delta` 中
    平面–圆柱/圆锥/球面与圆锥–球面切到另一侧/另一族（一次性）；两圆柱/两球在
    `r1+r2` 与 `|r1−r2|` 间切换（`flipped` 稳态标志）；球–圆柱仅当前径向侧，
    `flipped` 返回 `None`；等半径圆柱/球内切退化返回 `None`。
- `crates/cad-app/src/assembly/mate_line.rs`：线性参考（轴/边）`Coincident`/`Parallel`/
  `Perpendicular`/`Angle` 的翻转语义与上述一致（`line_parallel_delta` 目标取负；
  `line_coincident_delta` 目标取负并贴到第一线；`line_perpendicular_delta` 取负目标；
  `line_angle_delta` 复用 `angle_side_delta`，`0°/180°` 无另一侧）。
- `crates/cad-app/src/assembly/mate_distance.rs`：平面–球心、线性–球心、两球心（无另一侧）、
  平面–平行轴/边、轴–边（公共垂线）翻转均为镜像另一侧；零距离无侧。
- `crates/cad-app/src/assembly/mate_symmetric.rs`：`symmetric_delta` 在 `flipped` 时
  返回 `None`；Symmetric 不在白名单。
- `crates/cad-app/src/assembly/transform_is_noop.rs`：one-shot 判定与稳态保持当前侧；
  整组件平行翻转 180°、整组件角度/垂直翻转取第一组件局部 X 另一侧。
- `crates/cad-domain/src/assembly.rs`：`MateKind`/`MateRow` 文档与上述矩阵一致。
- `apps/desktop-ui/src/domains/assembly/MateList.tsx`：`ready = count===2`、
  `symmetricReady = count===3`；按钮仅对应类型启用；`assembly.mates.selection_hint`/
  `assembly.mates.hint` 常显示，`assembly.mates.pending` 仅在 `PENDING_MATE_KINDS`
  非空时显示（当前为空，不渲染）。
- `apps/desktop-ui/src/domains/mechanical/selection-quick-mates.ts` /
  `mate-types.ts`：快速配合菜单含重合/同轴心/平行/对称/相切 + “更多配合”入口；配合面板
  含九种（重合/平行/垂直/距离/角度/锁定/同轴心/相切/对称）；`NO_ASSEMBLY`
  (`mechanical.pending.assembly`) 用于“新建零件”待定行。

## 3. 逐键审计结论

| i18n 键 | 结论 | 理由 |
|---|---|---|
| `draw.kind.mateflip.hint` | **已改** | 旧文案停在 r122–r150 之前：未涵盖轴/边混合线性参考的平行/垂直/角度/距离翻转、平面–圆锥/圆锥–球面沿另一侧/族、Distance 各参考对、球心同轴心拒绝、两球心/零距离拒绝、整组件重合/锁定/锁定旋转/对称拒绝，且未说明 `MATEFLIP <序号>`。新文案逐项覆盖当前实现。 |
| `assembly.mates.pending` | **不改** | 现文案（r133）已准确列出相切与同轴心支持范围；`pending-copy.test.ts` 对其 zh/en 精确断言且含 DEV 词检查；实际支持列表无变化。 |
| `mechanical.pending.assembly` | **已改** | 旧文案只列六种配合（重合/平行/垂直/距离/角度/锁定），遗漏已实现的同轴心/相切/对称；zh/en 同步补为九种，其它能力限制句保持。 |
| `assembly.mates.hint` | **已改** | 旧文案“角度以第一组件的局部 X 轴为基准”仅适用于整组件配合；现支持面/面、边/边与线性参考对，角度应从第一参考量起。同步把“保持当前方向”改为“保持当前一侧”（面/球心/线对按侧求解）。 |
| `assembly.mates.selection_hint` | **已改** | 旧文案只说先选两个，遗漏对称配合需要三个参考（两个待对称参考 + 一个对称平面）。 |
| `assembly.item.more_mates` | **已改** | 旧标签“更多配合（距离/角度）”过时：该入口打开的面板含九种配合，快速配合菜单也已含同轴心/平行/对称/相切；改为“更多配合/More mates”。 |
| `draw.kind.mate`、`draw.kind.delmate` 等命令标签 | **不改** | 仅命令名/动作标签，无过时能力描述；无对应的 `.hint` 键被遗漏（`draw.kind.mate.hint` 不存在）。 |
| `assembly.mate.*`、`assembly.mates.*` 标签与标量错误提示 | **不改** | 九种配合名称、角度 `[0,180]` 有限校验、距离非负有限校验与当前实现一致。 |
| `assembly.item.mate_*`、`assembly.tree.*`、`assembly.panel.*`、`mechanical.panel.assembly_mates` | **不改** | 名称/计数标签，无能力描述变化。 |
| `mechanical.context_toolbar.*`（快速配合/翻转对齐/锁定旋转） | **不改** | 与快速配合菜单及 `MATEFLIP`/`MATE LOCKROTATION` 现状一致。 |
| `draw.kind.mateditor*.hint`（材质编辑器） | **不改** | 属材质编辑器而非装配配合，且未被本轮能力触及。 |

## 4. 新文案要点

`draw.kind.mateflip.hint`（zh/en 语义一致）：

- 范围：翻转最后一次（或指定序号）的配合对齐并重新求解。
- 整组件平行：绕插入点转 180°。
- 重合/平行：面/面、边/边或任意线性参考对（两条边、两条轴、轴/边组合）反向第二参考
  方向；线性重合仍共线且轴向滑动自由，线性平行仍平行且偏移不变。
- 同轴心：两条轴线反向第二轴；含球心的同轴心无方向，拒绝翻转。
- 相切：平面–圆柱/圆锥/球面、圆锥–球面切到另一侧/另一相切族；两圆柱/两球（半径不同）
  外切↔内切；球–圆柱只有当前一侧、等半径圆柱/球内切退化，均拒绝。
- 角度/垂直：整组件（局部 X 基准）、面/面、边/边、线性参考对；角度 0°/180° 无另一侧
  拒绝；垂直取另一侧 90° 解（线性对反向第二方向仍垂直）。
- 距离：整组件、面/面、任意线性参考对、平面与平行轴/边、平面与球心、线性参考与球心
  移到另一侧且距离不变；两球心与零距离无另一侧，拒绝。
- 对称、锁定、锁定旋转、整组件重合不支持翻转。

其它已改键见 §1 与 §3；`mechanical.pending.assembly` zh/en 均列出
重合/平行/垂直/距离/角度/锁定/同轴心/相切/对称九种。

## 5. `AGENTS.md` 装配句

仅将装配体选项卡段内旧句：

> 重合/平行也接受精确体平面或网格边子元素，面/边键随 `tables/mates.json` 持久化；
> 角度配合……旋转第二组件的局部 X 轴或面/边方向；……选择数不是 2 时禁用并提示

更新为：

- 重合/平行/垂直/角度/距离/同轴心/相切/对称支持子元素：精确体平面、线性边、
  圆柱/圆锥轴线、球心，按配合类型组合（见 `app_assembly.rs` 校验）；
- 子元素键随 `tables/mates.json` 持久化；
- 角度配合旋转第二组件的局部 X 轴或面法向、边/轴线方向；
- 托盘按类型列九种已实现配合（原句保留），选择数为 2（对称配合为 3）时启用、否则禁用
  并提示。

其余段落未改。

## 6. 测试同步核查（只读 grep，不运行）

- `apps/desktop-ui/test/pending-copy.test.ts`：精确断言 `assembly.mates.pending` 的
  zh/en 全文 + DEV 词检查；该键**未改**，无需同步。
- `apps/desktop-ui/test/mechanical-copy-clean.test.ts`、`domain-pending-copy.test.ts`：
  断言 `mechanical.pending.assembly` 的子串 `零部件与配合`、`替换组件`、
  `当前不能创建独立零件文档`、`块引用`（en 对应）与 DEV 词；新文案保留全部子串、新增
  九种配合名不触碰 DEV 正则，无需同步。
- `apps/desktop-ui/test/ui-copy-clean-batch9.test.ts`：断言 `assembly.mates.pending`
  子串与“旧文案不得出现”；该键未改。
- `apps/desktop-ui/test/ui-copy-clean-batch10.test.ts`：对全部 `draw.kind.*.hint`
  （752 个，键数不变）做 DEV 词扫描；新 `draw.kind.mateflip.hint` 无
  `尚未实现`/`未实现`/`宿主`/`本版本`/`pending`/`not implemented`/`host`/`no-op` 等词。
  标签数 887 与 digest 不受影响（仅改 hint 值）。
- `apps/desktop-ui/test/ui-copy-clean-batch5.test.ts`：仅扫描 `draw.kind.*` 标签
  （非 `.hint`）；`draw.kind.mateflip` 标签未改。
- `assembly-mates-panel.test.ts` / `assembly-mateflip-index.test.ts` / `assembly-domain.test.ts`
  / `mechanical-domain.test.ts`：只断言源码引用、命令与 labelKey，无被改文案的精确断言。
- `draw.kind.mateflip.hint`、`assembly.mates.hint`、`assembly.mates.selection_hint`、
  `assembly.item.more_mates` 在 `apps/desktop-ui/test` 与 `crates` 中无精确文案/长度断言。
- 未改任何 TS/TSX；未引入硬编码中文；i18n 仅 zh-CN/en 两个目录成对改值。

结论：**测试文件无需改动**（无旧断言变成失败；既有 DEV 词/子串断言按文本核对保持成立，
但本轮未运行，NOT VERIFIED）。

## 7. 主控验证命令（本轮 NOT RUN）

```text
python3 scripts/check-i18n.py                                    # 预期仍 10997 keys, 2 catalogs
cd apps/desktop-ui && node --test test/pending-copy.test.ts test/mechanical-copy-clean.test.ts test/domain-pending-copy.test.ts test/ui-copy-clean-batch9.test.ts test/ui-copy-clean-batch10.test.ts test/assembly-mates-panel.test.ts test/assembly-mateflip-index.test.ts test/assembly-domain.test.ts
cd apps/desktop-ui && npm test
cd apps/desktop-ui && npm run build
python3 scripts/check-file-size.py
python3 scripts/check-command-docs.py
git diff --check
```

## 8. 证据边界与风险点

- 本轮仅改 JSON 字符串值、`AGENTS.md` 段落与本文件；无 Rust/前端逻辑、命令、schema/minor
  变化，无行为变化。
- 键集与占位符未变（被改键均无 `{...}`）；键数保持 10997（未运行脚本，按单行值替换得出）。
- `draw.kind.mateflip.hint` 显著变长（为覆盖完整矩阵）；batch10 只检查非空与 DEV 词，
  未检查长度；若 UI 对提示宽度/换行有额外约束需主控实机/截图复核（本轮未运行）。
- `assembly.item.more_mates` 去掉括号说明；历史验证文档/截图（如 r93/r96）仍记录旧标签，
  不属于代码契约，未改。
- `assembly.mates.pending` 在 `PENDING_MATE_KINDS` 为空时当前不渲染，但按约定保留键与
  精确测试；若未来重新启用 pending 集合，其文案仍对应当前相切/同轴心支持范围。
- 主控合并后需运行 §7 门禁；若 `ui-copy-clean-batch10` 的 DEV 正则未来扩展词表，需重跑。
