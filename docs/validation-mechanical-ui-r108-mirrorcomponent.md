# 第 108 轮机械设计域：镜像零部件 `MIRRORCOMPONENT <X|Y|Z> [<offset>]`

分支：`solidworks/r108-mirrorcomponent`（工作树
`/home/zenglanmu/sources/rust/yacr-worktrees/r108-mirrorcomponent`，基于 main `fda87786c`，
含第 107 轮全部工作）。本文件只记录事实与边界。

**本 lane 的测试/编译/构建/tsc/截图/门禁脚本全部 NOT RUN**：只编辑了源码、测试与
文档，所有验证由主控统一运行。仅执行过 `cargo fmt --all`（源码格式化，无编译/构建），
未运行 `cargo fmt --all -- --check`、`cargo test`、`cargo check`、`cargo build`、
`npm test`、`npm run build`、`npx tsc` 或任何截图/渲染命令。

## 范围与证据边界

- 新增装配体**镜像零部件**：`MIRRORCOMPONENT <X|Y|Z> [<offset>]`。语义是**复制型镜像**：
  选中的顶层模型空间 `INSERT` 零部件全部保留，每个得到一个带反射放置（det < 0）的
  普通 `INSERT` 副本；新实体 id，同块定义、同属性值、同图层/模型空间。**不**创建
  “派生零部件/镜像零件文件”，**不**写 feature history 行，**不**改 `.ymodel` schema /
  minor（INSERT 行已有 transform/attributes 字段，反射矩阵是普通 4x4 矩阵）。
- 镜像平面为世界平面 `axis = offset`：`axis ∈ {X, Y, Z}`，`offset` 省略时按 `0.0`
  （过原点平面）。反射矩阵
  `M = T(2k · axis) · Transform3::reflection_axis(plane)`；`Transform3::matrix_mul`
  语义为“先 `rhs`，再 `self`”。因此点 `(px, py, pz)` 关于 `X = k` 反射为
  `(2k − px, py, pz)`（Y/Z 同理）。副本放置为 `M · source.transform`（同
  `cad-db` 的 `transform_geometry` 对 INSERT 的 `transform.matrix_mul(insert)`），
  源变换的旋转/缩放线性部分保留并被反射，行列式符号翻转。
- 选择规则：`session.selection.refs()` 非空；每个 ref 必须同文档、无 instance 路径、
  无 sub_element、实体存在、模型空间且 `SemanticGeometry::Insert`；重复 ref 按实体 id
  去重。所有校验与写入前合并，任一失败整条命令拒绝且零写入/零撤销/不 bump revision。
- 一事务 / 一步撤销（`DrawingUndoRecord::entity_only`，标签 `mirror components`）；
  `outcome.objects` 为新副本的 `ObjectId` 列表；诊断 `mirrorcomponent.applied`，
  消息形如 `MIRRORCOMPONENT X: mirrored N component(s) across the world plane X = <offset> (copies kept)`。
- 新命令是 **base `CommandId::MirrorComponent`**（不是 Extended），Work-only：
  `requires_work_mode` 为 true，Viewer 由既有命令层权限检查以
  `CadError::PermissionDenied` 拒绝，零写入零撤销。选择 `CommandId` 路径而非
  `ExtendedCommandId` 的依据：同类装配零部件命令 `COMPONENTPATTERN` 是 base
  `CommandId`，且 `EXPECTED_COMMAND_COUNT` 从 367 变为 368。
- **声明边界**：镜像副本是带反射（det < 0）的普通 INSERT；部件/块内几何按反射显示
  与现有 `MIRROR3D` 对 INSERT 的反射能力相同，但真实渲染器/后续装配求解（配合等）
  对镜像组件的处理 **NOT VERIFIED**；`MIRROR3D` 也只在矩阵层面提供同样能力。

## Rust 命令与分派

- `crates/cad-app/src/command_id/ids.rs`：新增 `CommandId::MirrorComponent`（紧邻
  `ComponentPattern` 之后；Work-only doc）。该文件保持 **1000 行**：新变体 +2 行，
  合并 `LayerPrevious` 与 `SelectInBox` 的文档注释各节省 1 行。
- `crates/cad-app/src/command_id/capabilities.rs`：`requires_work_mode` 的 matches!
  列表加入 `Self::MirrorComponent`（紧跟 `ComponentPattern`）。
- `crates/cad-app/src/application_edit_dispatch.rs`：编辑命令路由 matches! 列表加入
  `CommandId::MirrorComponent`，经 `drawing_command` 分发并 `reconcile_selection`。
- `crates/cad-app/src/app_drawing/drawing_create/drawing_command.rs`：
  `CommandId::MirrorComponent => self.mirror_components(session, command)`。
- `crates/cad-app/src/command_payload/payload_extra/mirror_component.rs`（新文件）：
  ```rust
  #[derive(Debug, Clone, Copy, PartialEq)]
  pub struct MirrorComponentInput {
      pub plane: WorldAxis,
      pub offset: Option<f64>, // None = 0.0
  }
  ```
  `payload_extra.rs` 注册 `mod mirror_component; pub use mirror_component::*;`。
- `crates/cad-app/src/command_payload.rs`：新增
  `CommandPayload::MirrorComponent(MirrorComponentInput)`（`ComponentPattern` 之后，
  `Explode` 之前）。该文件保持 **1000 行**：合并 `SYSVARMONITOR` 三行文档注释为一行
  （节省 2 行），新增变体与文档共 2 行。
- `crates/cad-app/src/lib.rs`：根导出 `MirrorComponentInput`；注册
  `mod app_assembly_mirror;`。
- 新模块 `crates/cad-app/src/app_assembly_mirror.rs`（224 行，≤1000）：
  - 负载必须是 `CommandPayload::MirrorComponent(input)`，否则
    `mirrorcomponent.argument: MIRRORCOMPONENT takes X, Y or Z and an optional plane offset`。
  - `offset = input.offset.unwrap_or(0.0)`，非有限（含 `2k` 溢出到非有限）→
    `mirrorcomponent.offset: the mirror plane offset must be finite`。
  - 选择收集与写入见上；每源副本按 `M · source.transform` 计算并检查全部矩阵元素
    有限（否则 `mirrorcomponent.transform: the mirrored placement for entity N is not finite`）。

### 拒绝码

| 情形 | 诊断前缀 |
|---|---|
| 裸命令 / 非 `MirrorComponent` 负载 | `mirrorcomponent.argument` |
| `offset` 非有限 / `2k` 溢出 | `mirrorcomponent.offset` |
| 空选择 | `mirrorcomponent.selection` |
| 外文档选择 | `mirrorcomponent.foreign_document` |
| 带 instance 路径或 sub_element | `mirrorcomponent.not_addressable` |
| 实体不存在（已删除 ref） | `mirrorcomponent.missing` |
| 非模型空间或非 INSERT | `mirrorcomponent.not_component` |
| 变换结果非有限 | `mirrorcomponent.transform` |
| Viewer 模式 | `CadError::PermissionDenied`（命令层既有拒绝，非诊断码） |

## cad-ui-core 语法

- `crates/cad-ui-core/src/session/assembly_arguments.rs`：
  - 新常量 `MIRRORCOMPONENT_ARGUMENT`：
    `mirrorcomponent.argument: MIRRORCOMPONENT takes X, Y or Z and an optional plane offset`。
  - `parse_mirrorcomponent_argument(argument)`：`split_whitespace` 后 1 或 2 个 token；
    首 token 大小写不敏感地匹配 `X`/`Y`/`Z`；可选第二 token 经既有
    `parse_signed_decimal`（`[+-]digits[.digits]`，有限；不接受指数、`NaN`、`inf`、
    `5.`、`.5`、超溢出数字）。语法失败统一返回 `MIRRORCOMPONENT_ARGUMENT`。
  - `CadSession::mirrorcomponent_argument` 成功经 `dispatch_typed_argument` 以
    `CommandId::MirrorComponent` + `CommandPayload::MirrorComponent` 分派；失败经
    `refuse_argument` 带上 `; got <text>`。
- `crates/cad-ui-core/src/session/commands/argument_table.rs`：新增
  `MIRRORCOMPONENT_SELECTOR = "MIRRORCOMPONENT"`；加入 `ARGUMENT_SELECTORS`
  （`COMPONENTPATTERN_SELECTOR` 之后、`EXPLODEASSEMBLY_SELECTOR` 之前）。
- `crates/cad-ui-core/src/session/commands.rs`：`pub use argument_table::{… MIRRORCOMPONENT_SELECTOR …}`。
- `crates/cad-ui-core/src/session/point_style/argument_command.rs`：新增
  `MIRRORCOMPONENT_SELECTOR => self.mirrorcomponent_argument(argument, text)` 分支。
- `crates/cad-ui-core/src/session/commands/command_table/base.rs`：新增
  `("MIRRORCOMPONENT", CommandId::MirrorComponent)`（`COMPONENTPATTERN` 之后）。
- 测试同步：
  - `command_vocabulary.rs`：`MirrorComponent => "MIRRORCOMPONENT"` 加入
    `command_selector_contract!` 列表。
  - `command_normalization_covers_every_variant.rs`：`EXPECTED_COMMAND_COUNT`
    367 → 368。
  - `the_snapunit_grammar_is_the_documented_one_and_r.rs`：golden
    `ARGUMENT_SELECTORS` 在 `"COMPONENTPATTERN"` 后加入 `"MIRRORCOMPONENT"`。
  - `assembly_arguments.rs`（cad-ui-core 测试）：新增 `MIRRORCOMPONENT` 归一化、
    Work-only、`ARGUMENT_SELECTORS`、`typed_command_argument`、语法接受
    `X`/`x`/`Z 2.5`/`Y -3`/`y +4.25` 与拒绝空/无轴/多 token/非数字/`NaN`/`inf`/
    指数/`5.`/`.5`/溢出数字，以及合法行到达宿主 `mirrorcomponent.selection`、
    非法行本地返回 `mirrorcomponent.argument` 的契约。

## cad-app 契约测试（合成，NOT RUN）

新文件 `crates/cad-app/src/tests/assembly_mirror.rs`（并在 `tests/mod.rs` 注册
`mod assembly_mirror;`），复用 `tests/mod.rs` 的 `application_with_document` /
`command` / `point` 夹具风格，构造 2 个模型空间 INSERT（一个普通平移带属性，一个
旋转+缩放+平移带属性）、1 条 LINE、1 个块空间 INSERT：

1. 单个 INSERT 关于 X=0 镜像：新 id ≠ 源、同块/同属性、`placed.matrix[0][3] = -4`、
   `apply_point` 满足 `(1,2,3) → (-1,2,3)`、det = -1、源不变、`objects` 长度 1、
   一 revision/一步撤销、诊断 `mirrorcomponent.applied` 消息精确断言。
2. offset：X=5（`(4,2,3) → (6,2,3)`，平面上点固定）、X=-3（`→ (-10,2,3)`）、
   Y=0（`→ (4,-2,3)`）、Z=2（`→ (4,2,1)`）与诊断含 `world plane Z = 2`。
3. 多组件（含重复 ref 去重 [1,2,1]）：2 个不同新 id、2 个副本都保留块/属性、
   副本矩阵精确等于 `M · source.transform`、旋转/缩放源副本保留线性部分且 det < 0、
   一 revision/一步撤销、撤销移除两个副本并恢复源。
4. 拒绝：空选择、LINE、块空间 INSERT、sub_element、instance 路径、外文档、缺失
   实体、offset `NaN`/`inf`/`f64::MAX`、裸 `CommandPayload::None`；Viewer 模式
   `PermissionDenied` 且 revision/undo depth/模型空间 INSERT 集合不变。每次拒绝都
   断言 revision 与 undo depth 未变。

## 前端本地语法与 UI

- `apps/desktop-ui/src/commands/argument-assembly-grammar.ts`：`ASSEMBLY_ARGUMENT_COMMANDS`
  末尾新增 `MIRRORCOMPONENT`：1 或 2 个 token，首 token 大小写不敏感 `X|Y|Z`，可选
  offset 为 `^[+-]?[0-9]+(\.[0-9]+)?$` 且 `Number.isFinite`；其它（无轴、多 token、
  非数字/非有限/指数/`5.`/`.5`）本地拒绝。该表经 `...ASSEMBLY_ARGUMENT_COMMANDS`
  进入 `ARGUMENT_COMMANDS`（`argument-commands.ts` 未改，保持 993 行）。
- 键序快照同步（`"EXPLODEASSEMBLY"` 之后新增 `"MIRRORCOMPONENT"`）：
  `zoom-argument.test.ts`、`point-display-sysvar.test.ts`、
  `zoom-window-previous.test.ts`。
- `apps/desktop-ui/src/commands/command-domains.ts`：`MECHANICAL_COMMANDS` 加入
  `'MIRRORCOMPONENT'`（仅 mechanical 域可执行）。
- `apps/desktop-ui/src/commands/catalog.ts`：新增
  `{ id: 'MIRRORCOMPONENT', labelKey: 'draw.kind.mirrorcomponent', icon: 'mirror', group: 'modify' }`
  （`COMPONENTPATTERN` 之后）。
- 测试 host 词表镜像 `apps/desktop-ui/test/helpers-host-names-a.ts`：加入
  `'MIRRORCOMPONENT'`（在 `'COMPONENTPATTERN'` 之后）。
- 新纯逻辑 helper `apps/desktop-ui/src/domains/mechanical/mirror-component.ts`：
  `mirrorComponentCommand(plane, offsetText = '')`：
  - plane 大小写不敏感，非 X/Y/Z → `null`；
  - offset 空白 → `MIRRORCOMPONENT <X|Y|Z>`（不伪造 0）；
  - 非空须为有限十进制（`[+-]?digits[.digits]`；`+5` 被接受并按数值规范化输出
    `5`，与 Rust `parse_signed_decimal` 一致）→ `MIRRORCOMPONENT <axis> <offset>`；
  - 非法 → `null`。
- 新托盘面板 `apps/desktop-ui/src/domains/mechanical/MirrorComponentPanel.tsx`：
  说明文案、X/Y/Z 三个 radio（默认 X）、可选偏移输入（默认空字符串）、镜像按钮；
  无文档时 `<fieldset disabled={!hasDocument || busy}>` 与禁用按钮并显示
  `mirrorcomponent.no_document`；本地校验错误 `mirrorcomponent.invalid`；唯一
  `invoke('cad_command', { command })` 漏斗；宿主拒绝原文 `role="alert"`；不新增
  IPC / storage / CSS 文件。
- 全套接线照第 103/105 轮：
  - `ribbon/actions.ts`：`SHELL_ACTIONS.mirrorComponent = 'mirrorComponent'`；
  - `chrome/panel-actions.ts`：`mirrorComponent: () => focusTrayPanel('assembly.mirrorComponent')`；
  - `domains/mechanical/tray.ts`：末尾追加
    `{ id: 'assembly.mirrorComponent', titleKey: 'mirrorcomponent.panel.title', kind: 'mirrorComponent' }`；
  - `domains/ui/slots.ts`：`TrayPanelKind` 加 `'mirrorComponent'`；
  - `domains/ui/tray-body.tsx`：导入并 `case 'mirrorComponent': return <MirrorComponentPanel />;`；
  - `domains/ui/registry.ts`：`kinds` 白名单加 `'mirrorComponent'`（`componentPattern` 之后）；
  - `domains/mechanical/ribbon.ts`：`ASSEMBLY_COMPONENTS` 面板在
    `mechanical.component_pattern` 之后加入
    `{ id: 'mechanical.mirror_component', labelKey: 'draw.kind.mirrorcomponent', icon: 'mirror', action: SHELL_ACTIONS.mirrorComponent }`（无 hintKey）。
- 托盘位置断言同步：新面板追加末尾，`sketch.chamfer` -1→-2、`sketch.fillet` -2→-3、
  `assembly.weldment` -3→-4、`assembly.insert` -4→-5
  （对应 `mechanical-sketch-chamfer.test.ts`、`mechanical-sketch-fillet.test.ts`、
  `mechanical-weldment-panel.test.ts`、`mechanical-insert-component.test.ts`），并更新
  描述文字。
- `apps/desktop-ui/test/fixtures/mechanical-2024.json`：`tray` 末尾加入
  `"assembly.mirrorComponent"`。
- 新测试 `apps/desktop-ui/test/mechanical-mirror-component.test.ts`：helper 语法
  （含 `+5` 规范化、空 offset、非法平面/非有限/指数/`5.`/`.5`/溢出）、ribbon 行与
  Help Center 条目、tray 面板与 kind 接线源码断言、面板源码断言（唯一 invoke、
  fieldset disabled、默认 X/空 offset、本地校验、宿主拒绝原文、无 storage）、
  `MIRRORCOMPONENT` 仅 mechanical 域、catalog 行、`ARGUMENT_COMMANDS.MIRRORCOMPONENT.parse`
  与 i18n 键对。

## i18n（两目录成对）

`crates/cad-ui-core/i18n/{zh-CN,en}.json` 成对新增（追加在末尾）：

- `draw.kind.mirrorcomponent`：`镜像零部件` / `Mirror Components`
- `mirrorcomponent.panel.title`：`镜像零部件` / `Mirror Components`
- `mirrorcomponent.hint`、`mirrorcomponent.axis`、`mirrorcomponent.axis.x|y|z`、
  `mirrorcomponent.offset`、`mirrorcomponent.apply`、`mirrorcomponent.invalid`、
  `mirrorcomponent.no_document`

TS/TSX 无硬编码中文；新增诊断/拒绝信息为英文。

## 计数变化（按新事实同步，未放宽断言）

| 计数 | 旧 | 新 |
|---|---|---|
| base `CommandId` (`EXPECTED_COMMAND_COUNT`) | 367 | 368 |
| Help Center 行（`MECHANICAL_HELP_ENTRIES`） | 162 | 163 |
| Help naming candidates（无 hintKey 行） | 128 | 129 |
| Help hidden candidates（缺 hintKey 键） | 119 | 120 |
| Help explicit hints | 34 | 34（不变） |
| Help visible hints | 43 | 43（不变；新行命名候选 `draw.kind.mirrorcomponent.hint` 未提供） |
| `draw.kind.*` 标签键（batch5/batch10） | 883 | 884 |
| `draw.kind.*.hint` 键（batch10） | 752 | 752（不变） |

摘要（`ui-copy-clean-batch10.test.ts` 的 `LABEL_DIGEST`，python3 按同一排序/序列化
算法重算，基线校验先与旧值一致）：

- zh-CN：`5605b4e4fdc7dc22b1f4d8ae8a341d5927548c9b47050eebf8bfe16dc2b18067`
- en：`86fd41fd7b265dc52b894e85e49027c405171d58079b6181a03f0cbd59aa23de`

同步的测试文件：`mechanical-help-center.test.ts`（163/129/120 与末行 163）、
`mechanical-help-simplified.test.ts`（163/129/120，并在 action 映射表加入
`SHELL_ACTIONS.mirrorComponent → mechanical.mirror_component`）、
`mechanical-simplified-commandmanager.test.ts`（163）、
`ui-copy-clean-batch5.test.ts`（884）、`ui-copy-clean-batch10.test.ts`
（LABEL_COUNT 884 + 摘要）。

## 边界

- 本轮**没有**新 `.ymodel` schema / minor 变更；镜像副本是普通 INSERT 行，按既有
  transform/attributes 持久化（未新增持久化测试，NOT VERIFIED）。
- 不创建派生零部件文件、不写 feature history 行、不建立装配配合关系。
- 反射副本的**真实渲染显示、命中测试、配合求解、阵列/镜像特征重建**均
  **NOT VERIFIED**；本 lane 只验证（未运行）存储层 INSERT 变换矩阵与命令/语法/UI
  接线契约。
- 前端仅源码与 Node 纯函数/源码断言测试，无浏览器/DOM/渲染证据。
- 与第 106 轮一样，未修改 `plugins/ai-agent` 的命令所有权镜像（由主控补
  `MIRRORCOMPONENT`）。

## 主控验证命令（全部 **NOT RUN**）

```bash
cargo test -p cad-app assembly_mirror --locked
cargo test -p cad-ui-core assembly_arguments --locked
cargo test -p cad-ui-core command_normalization_covers_every_variant --locked
cargo test -p cad-ui-core the_snapunit_grammar_is_the_documented_one_and_r --locked
cargo check -p cad-app -p cad-ui-core --all-targets --locked
cargo fmt --all -- --check
cargo clippy -p cad-app -p cad-ui-core --all-targets --locked -- -D warnings
(cd apps/desktop-ui && npx tsc --noEmit)
(cd apps/desktop-ui && node --test test/mechanical-mirror-component.test.ts)
(cd apps/desktop-ui && node --test test/mechanical-help-center.test.ts test/mechanical-help-simplified.test.ts test/mechanical-simplified-commandmanager.test.ts)
(cd apps/desktop-ui && node --test test/mechanical-insert-component.test.ts test/mechanical-sketch-chamfer.test.ts test/mechanical-sketch-fillet.test.ts test/mechanical-weldment-panel.test.ts)
(cd apps/desktop-ui && node --test test/ui-copy-clean-batch5.test.ts test/ui-copy-clean-batch10.test.ts)
(cd apps/desktop-ui && node --test test/zoom-argument.test.ts test/zoom-window-previous.test.ts test/point-display-sysvar.test.ts)
(cd apps/desktop-ui && node --test test/mechanical-domain.test.ts test/domain-ribbon-placement.test.ts test/command-domains.test.ts test/assembly-domain.test.ts test/mechanical-entrypoints.test.ts)
(cd apps/desktop-ui && npm test && npm run build)
python3 scripts/check-file-size.py
python3 scripts/check-file-naming.py
python3 scripts/check-i18n.py
python3 scripts/check-command-docs.py
python3 scripts/check-architecture.py
```

本轮结果：**全部 NOT RUN**（所有验证由主控执行）。
