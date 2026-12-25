# 机械设计域 UI / 能力复刻第 99 轮 lane `insertextra` 验证（2026-12-26）

> 状态：**NOT RUN**（lane 只编辑源码、测试、文档；所有编译/测试/格式/截图由主控执行）。
> 工作树：`/home/zenglanmu/sources/rust/yacr-worktrees/r99-insertextra`，分支
> `solidworks/r99-insertextra`（基于 main `8a1bf172d`）。无依赖或 Cargo patch 变更，
> 无 `.ymodel` 格式/持久化变更（不新增表、不抬高 minor）。

## 1. 语法

`INSERTCOMPONENT [<name>] <x> <y> [Z <z>] [ROTATE <deg>]`

- `crates/cad-ui-core/src/session/assembly_arguments.rs` 新增纯解析函数
  `parse_insertcomponent_argument`，`insertcomponent_argument` 复用它并保持
  `insertcomponent.invalid` 稳定码：
  - 从末尾剥离可选关键字对：大小写不敏感的 `Z` / `ROTATE`，各最多一次、可任意顺序；
    值必须能解析为 `f64` 且有限。
  - 重复关键字、缺值、非数字/非有限值、未知尾随 token 使 x/y 解析失败、剩余 token 不足两个
    → 语法拒绝（`insertcomponent.invalid`，英文消息包含新形式
    `[<name>] <x> <y> [Z <z>] [ROTATE <deg>]`）。
  - 剥离后剩余 tokens 的最后两个是有限 `x` `y`，其余按空格 join 成 name（空则 `None`）。
  - 边界：`INSERTCOMPONENT Z 1 2` → `name = "Z"`（末尾对 `1 2` 不是关键字对，不剥离）；
    `INSERTCOMPONENT 10 20 Z 5` → `name = None, z = 5`；
    `INSERTCOMPONENT PART_A 10 20 ROTATE 90 Z 5` 与 `Z 5 ROTATE 90` 都成立；
    名字含空格（`Weldment Bracket`）仍可带选项。
  - 构造 `AssemblyInsertComponent { name, insertion: Point3 { x, y, z }, rotation_deg }`。
- 负载：`crates/cad-app/src/command_payload/payload_extra/validate_predicate.rs`
  `AssemblyInsertComponent` 新增 `rotation_deg: f64`（`#[derive(Debug, Clone, PartialEq)]` 不变）；
  已同步所有构造点：`crates/cad-ui-core/src/session/assembly_arguments.rs`、
  `crates/cad-app/tests/assembly_roundtrip/assembly_roundtrip_member.rs`、新增
  `crates/cad-app/tests/assembly_roundtrip/assembly_roundtrip_insert_component.rs`。
- 前端本地准入 `apps/desktop-ui/src/commands/argument-assembly-grammar.ts` 的
  `INSERTCOMPONENT.parse` 同步同一语法（尾部 `Z`/`ROTATE` 对、重复/非法/缺值拒绝）。

## 2. 宿主与变换

- `crates/cad-app/src/app_assembly.rs` `insert_component`：
  - 校验 insertion 三分量有限，否则 `insertcomponent.invalid`；
  - 校验 `rotation_deg` 有限，否则 `insertcomponent.rotation`；
  - 把 `rotation_deg` 传入内部 `CommandPayload::InsertBlock`（替换原先写死的 `0.0`）；
  - 既有裸 `INSERTCOMPONENT`（`CommandPayload::None`）仍为第一块 @ 原点、旋转 0；
  - `insertcomponent.no_block` / `insertcomponent.unnamed_block` 既有拒绝保留。
  - `insert_block` 未改动：变换 `T(insertion) · Rz(rotation_deg) · S([1,1,1]) · T(−base_point)`，
    Z 插入与绕 Z 旋转由该既有路径处理（`crates/cad-app/src/app_drawing/insert_block.rs`）；
    超出 ±1e6° 的有限旋转仍由 `insert.invalid_rotation` 拒绝。
- 新增 cad-app 集成测试（`assembly_roundtrip` 的
  `assembly_roundtrip_insert_component.rs`，3 个用例）：
  - Z 插入 + 旋转 90°、块基点非零（base `(1,2,3)`，insertion `(5,6,7)`）：基点到 insertion、
    块内点 `(2,2,3)` → `(5,7,7)`、原点角 `(7,5,4)`、成员端点 `(7,7,4)`；一次事务 /
    一次修订 / 一步撤销；UNDO 移除该引用；
  - 仅 Z（`T(5,6,7)·T(−base)`）、旧形式（z=0/rot=0）、裸 `None` payload（第一块 @ 原点）变换正确；
  - 非法/非有限 placement（`insertcomponent.invalid`）、非有限旋转（`insertcomponent.rotation`）、
    超界旋转（`insert.invalid_rotation`）、未知块（`insertcomponent.no_block`）均不写、不记撤销。
- 新增 cad-ui-core 语法测试（`session/tests/tests_commands/assembly_arguments.rs`）：
  解析结果逐字段相等（含 `Z`/`ROTATE` 两种顺序、名字含空格、`Z`/`ROTATE` 边界块名、null name）、
  重复/缺值/未知 token/非有限值拒绝、session 行在合法时到达宿主（demo 无块 →
  `insertcomponent.no_block`）且非法时本地报 `insertcomponent.invalid`。

## 3. 前端面板

- `apps/desktop-ui/src/domains/mechanical/insert-component.ts`：
  - `insertComponentCommand(name, xText, yText, zText = '', rotationText = '')`：
    x/y 仍必填有限十进制（复用原有 `coordinate` 校验：数值经 `Number` 规范化后必须为
    `-?[0-9]+(\.[0-9]+)?`，无指数输出）；z/rotation 为空或数值为 0 → 省略该选项
    （默认 0）；非空且非法 → `null`；输出
    `INSERTCOMPONENT <name> <x> <y> Z <z> ROTATE <deg>`，仅包含非默认选项。
  - `insertComponentValidationKey(name, xText, yText, zText = '', rotationText = '')`：
    顺序 select → coords → z → rotation；新增拒绝键
    `assembly.insert.invalid.z` / `assembly.insert.invalid.rotation`。
- `apps/desktop-ui/src/domains/mechanical/InsertComponentPanel.tsx`：X/Y 之后新增
  “插入点 Z”“旋转（度）”受控 `type="number" step="any"` 输入（默认 `0`，`disabled={!listReady}`）；
  命令与校验调用带 `z, rotation`；本地校验错误显示不派发；无文档/无命名块/宿主拒绝原文行为不变。
- i18n 双目录（`crates/cad-ui-core/i18n/{zh-CN,en}.json`）成对新增
  `assembly.insert.z`、`assembly.insert.rotation`、`assembly.insert.invalid.z`、
  `assembly.insert.invalid.rotation`，并更新 `assembly.insert.hint`（不再写“Z 恒为 0”）。
- 测试 `apps/desktop-ui/test/mechanical-insert-component.test.ts`：默认 0/空省略、Z/旋转/
  负小数/顺序、可选值非法（非数字/非有限/规范化后指数）、校验键优先级、面板源码含 4 个输入与
  新状态/字段、共享语法含选项的准入与拒绝、i18n 键成对存在。

## 4. 无持久化 / 兼容性变更

- 不修改 `.ymodel` 写读、`FORMAT_MINOR`、表结构或快照 schema；`INSERTCOMPONENT` 仍转为既有
  `INSERTBLOCK`（块引用实体）路径，持久化结果与旧行为同构。
- 不新增 IPC 通道、命令 id、存储 key、托盘/ribbon 项；`INSERTCOMPONENT` 命令名与稳定拒绝码
  `insertcomponent.invalid` 不变（消息更新为含 `Z`/`ROTATE` 的英文形式）。

## 5. 主控验证命令（**全部 NOT RUN**）

```text
cargo test -p cad-ui-core assembly_arguments --locked
cargo test -p cad-app --test assembly_roundtrip --locked
(cd apps/desktop-ui && node --test test/mechanical-insert-component.test.ts)
(cd apps/desktop-ui && npm test)
cargo check -p cad-app -p cad-ui-core --all-targets --locked
cargo clippy -p cad-app -p cad-ui-core --all-targets --locked -- -D warnings
cargo fmt --all -- --check
python3 scripts/check-i18n.py
python3 scripts/check-file-size.py
```

## 6. 风险点

- 前端 `insertComponentCommand` 对可选值复用 `coordinate` 的数值规范化：`1e3` 这类可规范化为
  普通十进制的输入会被接受并输出 `1000`（与 X/Y 既有约定一致）；`1e21`/`1e309` 仍拒绝。
- 关键字剥离只看末尾对：名字本身以 `Z <数字>` 或 `ROTATE <数字>` 结尾且后面紧跟 `x y` 时，
  该对会作为可选选项剥离（语法固有的歧义）；块名恰为 `Z`/`ROTATE` 的 `Z x y` 形式不受影响。
- 宿主对 `rotation_deg` 只查有限；`|rotation| > 1e6` 由下游 `InsertBlock` 以
  `insert.invalid_rotation` 拒绝（而非 `insertcomponent.rotation`）。
- 未运行任何真实宿主 IPC / 面板 DOM / 截图验证；前端结论仅限本地语法与源码契约。
