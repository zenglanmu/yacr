# 第 106 轮机械设计域：`EXPLODEASSEMBLY <dx> <dy> <dz>` 方向向量形式

分支：`solidworks/r106-explodedir`（工作树
`/home/zenglanmu/sources/rust/yacr-worktrees/r106-explodedir`，基于 main `c5f83053d`，
含第 105 轮全部工作）。本文件只记录事实与边界。

**本 lane 的测试/编译/构建/tsc/截图/门禁脚本全部 NOT RUN**：只编辑了源码、测试与
文档，所有验证由主控统一运行。仅对编辑过的 Rust 文件执行过
`rustfmt --edition 2021`，未运行 `cargo fmt --all -- --check`。

## 范围与证据边界

- `EXPLODEASSEMBLY` 新增**方向向量**形式：`EXPLODEASSEMBLY <dx> <dy> <dz>`。
  无参数（裸命令）仍是既有径向爆炸：读取 `explodeDistance`，按选择集插入点质心
  方向平移距离，重合插入点按选择顺序回退 +X/+Y，全部逐字不变。
- 方向形式把每个选中的顶层模型空间 `INSERT` 的世界变换改写为
  `Transform3::translation(delta).matrix_mul(&old_transform)`（世界空间平移，左乘；
  `delta = Point3 { x: dx, y: dy, z: dz }`），因此旧变换的旋转/缩放/反射线性部分
  原样保留，仅插入点按世界向量平移。**不**读取、**不**校验 `ExplodeDistance` 工具参数。
- 选择校验与径向形式共用同一段代码：空选择 `explode.selection_required`、跨文档
  /实体消失 `explode.selection_changed`、instance 路径或子元素
  `explode.not_addressable`、非模型空间 `explode.not_model_space`、非 INSERT
  `explode.not_component`；重复选择去重；一事务 / 一步撤销；`outcome.objects` 同
  既有（去重后的实体 id 顺序）。
- 无新 `CommandId`、无新命令名（复用 `ExtendedCommandId::ExplodeAssembly`）、无
  `schema` / `.ymodel` minor / 持久化 / 目录 / 托盘 / 面板改动。前端只增加命令行
  local argument 语法；没有新 UI 面板。`tools/tool-parameter-owners.ts` 不变
  （`draw.explodeassembly` → `explodeDistance` 仍归属裸命令工具）。
- Rust 契约测试是内存 `Application` / `SessionState` 上的合成测试，不是真实
  WebView/GPU/物理输入证据；前端测试为 Node 纯函数/源码断言，无浏览器渲染证据。

## Rust 负载（`command_payload.rs` / `payload_extra/explode.rs` / `lib.rs`）

- 新 `crates/cad-app/src/command_payload/payload_extra/explode.rs`：
  ```rust
  #[derive(Debug, Clone, Copy, PartialEq)]
  pub struct ExplodeInput {
      pub dx: f64,
      pub dy: f64,
      pub dz: f64,
  }
  ```
- `CommandPayload::Explode(ExplodeInput)` 新变体（位于 `ComponentPattern` 之后、
  `Mate` 之前）。`payload_extra.rs` 注册 `mod explode; pub use explode::*;`。
- `crates/cad-app/src/lib.rs` 根导出 `ExplodeInput`。
- `crates/cad-app/src/command_payload.rs` 保持 **1000 行**：新变体 +2 行，合并
  `MIRROR3D`/`ROTATE3D` 与 `REVISION`/`ADCINSERT` 的文档注释各节省 1 行。

## 宿主语义（`crates/cad-app/src/app_explode.rs`）

1. 负载分派：
   - `CommandPayload::None` → 既有径向流程（`explodeDistance` 校验、质心/回退逻辑
     逐字不变）。
   - `CommandPayload::Explode(ExplodeInput { dx, dy, dz })` → 方向形式。
   - 其它负载 → `explode.invalid_payload`:
     `EXPLODEASSEMBLY takes no payload or a direction (dx dy dz)`；在校验/写入前拒绝。
2. 方向校验 `validate_explode_direction`：`dx`/`dy`/`dz` 全部有限且
   `!(dx == 0 && dy == 0 && dz == 0)`；否则
   `explode.direction_invalid: the explode direction must be finite and non-zero`
   （零向量与非有限值同一拒绝码）。方向校验发生在选择校验之前，因此空白文档里
   `EXPLODEASSEMBLY 0 0 0` 得到 `explode.direction_invalid`，合法方向得到
   `explode.selection_required`。
3. 方向形式**不读取** `ExplodeDistance`：即使会话中该工具参数为 `0`（径向形式会按
   `explode.distance_invalid` 拒绝），方向形式照常执行。
4. 选择收集与径向形式共用（同文档、无 instance 路径/子元素、顶层模型空间 INSERT、
   去重、各自稳定错误码）。径向形式才计算质心与径向方向；方向形式对每个选中
   INSERT 做 `*transform = Transform3::translation(delta).matrix_mul(transform)`。
5. 一事务 / 一步撤销（`DrawingUndoRecord` 的 `explode assembly` 标签不变），
   `outcome.objects` 与径向一致（去重后的实体 id）。
6. 诊断：`explode.applied`；方向形式消息为
   `EXPLODEASSEMBLY: moved <n> component(s) by direction (<dx>, <dy>, <dz>)`，
   径向形式消息文本保持原样
   `EXPLODEASSEMBLY: moved <n> component(s) <distance> from the selection centroid`。
7. 模式资格与 `CommandId` 归类不变：本轮未改 `requires_work_mode` / 命令表 / 拒绝表，Viewer 路径行为照旧（无新改动）。

## cad-ui-core 语法

- `crates/cad-ui-core/src/session/commands/argument_table.rs`：新增
  `EXPLODEASSEMBLY_SELECTOR = "EXPLODEASSEMBLY"`，并加入 `ARGUMENT_SELECTORS`
  （`COMPONENTPATTERN_SELECTOR` 之后，机械装配段）。
- `crates/cad-ui-core/src/session/commands.rs`：`pub use argument_table::{… EXPLODEASSEMBLY_SELECTOR …}`。
- `crates/cad-ui-core/src/session/point_style/argument_command.rs`：`EXPLODEASSEMBLY_SELECTOR`
  分支调用 `self.explodeassembly_argument(argument, text)`。
- `crates/cad-ui-core/src/session/assembly_arguments.rs`：
  - `parse_explodeassembly_argument(argument)`：`split_whitespace` 后必须正好 3 个
    token，每个用 `parse_signed_decimal`（有限、`[+-]digits[.digits]`，不接受
    指数/`NaN`/`inf`）；否则 `Err("explode.argument: EXPLODEASSEMBLY takes three
    finite numbers dx dy dz")`。**零向量被语法层接受**，由宿主按
    `explode.direction_invalid` 拒绝（与前端一致）。
  - `explodeassembly_argument` 失败时返回 `explode.argument: …; got <text>`，成功时
    经 `dispatch_typed_argument` 以
    `CommandId::Extended(ExtendedCommandId::ExplodeAssembly)` +
    `CommandPayload::Explode(ExplodeInput)` 分派（一个 IPC，无第二个命令 id）。
- 裸 `EXPLODEASSEMBLY`（无参数）仍走 `COMMAND_TABLE` → `CommandPayload::None`
  径向路径（未标 `requiresArgument`，不加 parser 参数）。
- `the_snapunit_grammar_is_the_documented_one_and_r` 的 `ARGUMENT_SELECTORS` golden
  列表在 `"COMPONENTPATTERN"` 之后补 `"EXPLODEASSEMBLY"`。

## 前端本地语法

- `apps/desktop-ui/src/commands/argument-assembly-grammar.ts` 的
  `ASSEMBLY_ARGUMENT_COMMANDS` 末尾新增 `EXPLODEASSEMBLY`：trim 后必须恰好 3 个
  token，每个匹配 `isFiniteDecimal`（`^-?[0-9]+(\.[0-9]+)?$`）；零向量本地放行，
  由宿主 `explode.direction_invalid` 拒绝。该表经 `...ASSEMBLY_ARGUMENT_COMMANDS`
  进入 `ARGUMENT_COMMANDS`（`argument-commands.ts` 未改，保持 1000 行）。
- `ARGUMENT_COMMANDS` 精确键序快照同步（`"REPLACECOMPONENT"` 之后、
  `"WALL"` 之前新增 `"EXPLODEASSEMBLY"`）：
  `apps/desktop-ui/test/zoom-argument.test.ts`、
  `apps/desktop-ui/test/point-display-sysvar.test.ts`、
  `apps/desktop-ui/test/zoom-window-previous.test.ts`。
- `apps/desktop-ui/test/assembly-domain.test.ts` 新增
  `EXPLODEASSEMBLY.parse` 契约（合法 3 数字/小数/负数/零向量 vs 缺参/多参/非数字/
  `NaN`/`inf`/指数）。
- i18n hint `mechanical.item.explode.hint` 成对更新（zh-CN/en），补充方向形式说明；
  无新 key，两目录键集一致。

## 契约测试

- `crates/cad-app/src/tests/drawing/explode_assembly.rs`（原文件扩展）：
  - 旧径向测试 `explode_moves_selected_components_radially_in_one_undo`、
    `a_non_component_selection_is_refused_by_name` 保留不变。
  - `a_direction_payload_translates_components_by_the_world_vector`：两个带旋转/缩放
    的 INSERT + 重复选择去重 + `ExplodeDistance = 0`（证明方向形式忽略它）；断言
    各自变换矩阵恒等于 `T(delta)·old`、`outcome.objects` 两个、`explode.applied`
    消息含方向向量、revision +1、undo_depth 1、UNDO 恢复原变换。
  - `a_direction_payload_moves_a_single_component_by_the_full_vector`：单 INSERT 按
    完整方向向量平移（非径向回退轴），未选组件不动。
  - `a_direction_payload_without_a_valid_vector_is_refused_by_name`：零向量、
    `NaN`、`+inf`、`-inf` → `explode.direction_invalid`，零写入/无撤销。
  - `an_unsupported_payload_is_refused_by_name`：`CommandPayload::Points([])` →
    `explode.invalid_payload` 及新消息文本，零写入。
  - `a_direction_payload_keeps_the_existing_selection_refusals`：方向形式选 LINE →
    `explode.not_component`。
- `crates/cad-ui-core/src/session/tests/tests_commands/assembly_arguments.rs` 末尾新增
  `the_explode_assembly_selector_and_direction_grammar_are_real`：selector 准入 /
  `typed_command_argument` 拆分 / 裸名不拆；解析成功（整数、负数小数、零向量）；
  拒绝（缺参、多参、非数字、`NaN`、`inf`、指数 `3e1`）；通过
  `session.explodeassembly_argument` 到达宿主：合法方向 → `explode.selection_required`，
  零向量 → `explode.direction_invalid`，畸形行 → `explode.argument: … got <text>`；
  裸 `session.command("EXPLODEASSEMBLY")` 仍到径向宿主路径
  （demo 文档默认 `explodeDistance = 0` → `explode.distance_invalid`）。

## 主控验证命令（本 lane 未运行，均由主控执行）

```bash
cargo check -p cad-app -p cad-ui-core --all-targets --locked
cargo test -p cad-app --lib explode_assembly --locked
cargo test -p cad-app --lib --locked
cargo test -p cad-ui-core --lib explode_assembly --locked
cargo test -p cad-ui-core --lib assembly_arguments --locked
cargo test -p cad-ui-core --lib the_snapunit_grammar_is_the_documented_one_and_r --locked
cargo test -p cad-ui-core --lib --locked
cargo test -p cad-cli-tools --test assembly_explode --locked
cargo clippy -p cad-app -p cad-ui-core --all-targets --locked -- -D warnings
cargo fmt --all -- --check
(cd apps/desktop-ui && npm test)
(cd apps/desktop-ui && npm run build)
python3 scripts/check-i18n.py
python3 scripts/check-file-size.py
python3 scripts/check-command-docs.py
```

以上全部 **NOT RUN**（由主控统一运行）。

## 风险点

- 未编译验证：新增 `ExplodeInput` 变体、`Transform3` 导入、cad-ui-core 解析/分派、
  测试 helper 的类型/借用需由主控 `cargo check` 确认。
- `explode.invalid_payload` 替换了旧的通用 `EXPLODEASSEMBLY needs no payload` 消息；
  已 grep 现有测试，未见对旧消息的断言（`recovery.rs` 的通用循环只覆盖
  `REPORT_IDS`，不含 `ExplodeAssembly`）；若主控发现遗漏断言需同步。
- 前端 `isFiniteDecimal` 与 Rust `parse_signed_decimal` 均拒绝指数；Rust 接受前导 `+`
  而前端 regex 不接受（与既有命令语法现状一致，未在本轮改变）。
- 方向形式仍计算未被使用的质心（只为保持与径向共用选择收集代码结构），无行为影响。
- 真实装配体爆炸视图的显示/渲染、Wow/浏览器交互、持久化打开后变换结果
  **NOT VERIFIED**（本 lane 只做了内存数据库变换语义与纯函数语法测试的源码编辑）。
