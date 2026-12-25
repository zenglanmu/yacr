# 机械设计域能力复刻第 101 轮 lane `insertscale` 验证（2026-12-26）

> 状态：**NOT RUN**（lane 只编辑源码、测试、文档；所有编译/测试/格式/截图由主控执行）。
> 工作树：`/home/zenglanmu/sources/rust/yacr-worktrees/r101-insertscale`，分支
> `solidworks/r101-insertscale`（基于 main `b5d282354`）。无依赖或 Cargo patch 变更，
> 无 `.ymodel` 格式/持久化变更（不新增表、不抬高 minor）。

## 1. 语法

`INSERTCOMPONENT [<name>] <x> <y> [Z <z>] [ROTATE <deg>] [SCALE <factor>]`

- `crates/cad-ui-core/src/session/assembly_arguments.rs` 的
  `parse_insertcomponent_argument` 在既有关键字剥离循环中加入 `SCALE`：
  - 从末尾剥离大小写不敏感的 `Z` / `ROTATE` / `SCALE` 对，各最多一次、任意顺序；
    值必须能解析为有限 `f64`。
  - 重复关键字、缺值、非数字/非有限值 → `insertcomponent.invalid`（选项消息更新为
    含 `SCALE` 的英文形式）。
  - 语法层只校验数值形状：`SCALE 0` / `SCALE -2` 这样的有限非正数会被解析并通过
    语法，正数语义由宿主判定（与第 99 轮 `ROTATE` 只查有限、上界在宿主的分工一致）。
  - 剥离后剩余 tokens 的最后两个是有限 `x` `y`，其余 join 为 name；
    `INSERTCOMPONENT SCALE 1 2` → `name = "SCALE"`（末尾对 `1 2` 不是关键字对）。
  - 构造 `AssemblyInsertComponent { name, insertion, rotation_deg, scale: scale.unwrap_or(1.0) }`。
- 负载：`crates/cad-app/src/command_payload/payload_extra/validate_predicate.rs`
  `AssemblyInsertComponent` 新增 `scale: f64`（默认 1；字段文档写明有限且为正）。
  已同步全部构造点：`assembly_arguments.rs`、`assembly_roundtrip_member.rs`、
  `assembly_roundtrip_insert_component.rs`、`tests_commands/assembly_arguments.rs`。
- 注释同步：`crates/cad-ui-core/src/session/commands/argument_table.rs` 的选择器文档。

## 2. 宿主与变换

- `crates/cad-app/src/app_assembly.rs` `insert_component`：
  - 取出 `scale`；`CommandPayload::None` 裸形式为 scale 1。
  - 在既有 insertion / rotation 校验之后新增
    `scale` 有限且 > 0 校验，否则 `insertcomponent.scale`；
  - 传给内部 `InsertBlock` 的 `scale` 由 `[1,1,1]` 改为 `[scale, scale, scale]`；
  - `INSERTBLOCK` 与 `insert_block.rs` 未改动；变换仍为
    `T(insertion) · Rz(rotation_deg) · S(scale) · T(−base_point)`，
    即 `insertion + Rz(rot)·s·(point − base)`。
  - 上界仍由 `InsertBlock` 权威：`scale > 1e6` → `insert.scale_too_large`；
    非有限/非正 → `insertcomponent.scale`，不会写入任何事务。
- 集成测试 `crates/cad-app/tests/assembly_roundtrip/assembly_roundtrip_insert_component.rs`：
  - 旧用例补 `scale: 1.0`。
  - 新增 `insert_component_applies_uniform_scale_about_the_base_point`：
    基点 `(1,2,3)`、insertion `(5,6,7)`、`ROTATE 90`、`SCALE 2` 下
    基点落 insertion、块内点 `(2,2,3)` → `(5,8,7)`、成员端点 `(2,0,0)` → `(9,8,1)`、
    原点角 `(0,0,0)` → `(9,4,1)`；并验证显式 `SCALE 1` 与旧变换一致。
  - 拒绝用例追加：scale 0 / -1 / NaN / inf → `insertcomponent.scale`，
    scale `1e6 + 1` → `insert.scale_too_large`；均不写实体、不记撤销。
- 语法测试 `crates/cad-ui-core/src/session/tests/tests_commands/assembly_arguments.rs`：
  - 解析相等：`SCALE 2`、`scale 0.5`、`Z/ROTATE/SCALE` 正序与任意顺序、无名、
    `SCALE` 块名、`SCALE 0` / `SCALE -2`（语法接受、宿主拒绝）。
  - 拒绝：缺值、重复（含与 Z/ROTATE 交错）、非数字、NaN、inf。
  - session 行：合法带 `SCALE` 的行到达宿主（blank demo → `insertcomponent.no_block`）；
    `SCALE 0`/`-2` 由宿主先报 `insertcomponent.scale`；非法选项仍本地 `insertcomponent.invalid`；
    形式消息包含 `[SCALE <factor>]`。

## 3. 前端面板

- `apps/desktop-ui/src/domains/mechanical/insert-component.ts`：
  - `insertComponentCommand(name, x, y, z = '', rotation = '', scale = '')`：
    z/rotation 空或 0、scale 空或 1 → 省略，旧文本不变（z/rotation 为空字符串或 0 时
    输出旧形式）；否则按固定顺序追加 ` Z <z> ROTATE <deg> SCALE <factor>`；
    scale 非空且非数字/非有限/≤0 → `null`；数值规范化沿用 `coordinate`（`1e3` → `1000`）。
  - `insertComponentValidationKey(..., scale = '')`：在 rotation 之后新增
    `assembly.insert.invalid.scale` 检查；`InsertComponentProblem` 联合新增该键。
  - 新增本地 `scaleValue`：空或 1 → 省略，≤0/非法/规范化失败 → 拒绝。
- `InsertComponentPanel.tsx`：新增默认 `'1'` 的 scale 状态与受控
  `type="number" step="any"` 输入（`disabled={!listReady}`，与 Z/旋转同款）；
  `insertComponentCommand` / `insertComponentValidationKey` 调用带上 `scale`；
  本地错误显示不派发等既有行为不变。
- `apps/desktop-ui/src/commands/argument-assembly-grammar.ts` 的本地
  `INSERTCOMPONENT.parse`：尾部关键字循环加入 `SCALE`，重复/缺值/非有限按同一规则拒绝；
  正整数语义不在语法层（与 Rust 语法一致；非正值到宿主才报 `insertcomponent.scale`）。
- i18n 双目录成对新增 `assembly.insert.scale`（zh“统一缩放” / en "Scale"）与
  `assembly.insert.invalid.scale`（zh“缩放比例必须是大于 0 的有限数字。” /
  en "Scale must be a finite number greater than 0."）；`assembly.insert.hint` 更新提及缩放。
- 测试 `apps/desktop-ui/test/mechanical-insert-component.test.ts`：
  5 个输入（X、Y、Z、rotation、scale）；SCALE 省略（空/1/1.0/带空格）、输出顺序、
  规范化、与 Z/ROTATE 组合、非法/非正拒绝；校验键顺序；共享语法准入新增 SCALE 接受与拒绝；
  i18n 键成对存在。

## 4. 无持久化 / 兼容性变更

- 不修改 `.ymodel` 写读、`FORMAT_MINOR`、表结构或快照 schema；`INSERTCOMPONENT` 仍转为既有
  `INSERTBLOCK` 路径，持久化结果与旧行为同构（scale 写进块引用的变换）。
- 不新增 IPC 通道、命令 id、存储 key、托盘/ribbon 项；`INSERTCOMPONENT` 命令名不变。
  既有拒绝码 `insertcomponent.invalid`、`insertcomponent.rotation`、`insert.invalid_rotation`
  保留，新增宿主 `insertcomponent.scale`（消息为英文）。

## 5. 主控验证命令（**全部 NOT RUN**）

```text
cargo test -p cad-ui-core insertcomponent --locked
cargo test -p cad-app --test assembly_roundtrip --locked
(cd apps/desktop-ui && node --test test/mechanical-insert-component.test.ts)
(cd apps/desktop-ui && npm test)
cargo check -p cad-app -p cad-ui-core --all-targets --locked
cargo clippy -p cad-app -p cad-ui-core --all-targets --locked -- -D warnings
cargo fmt --all -- --check
python3 scripts/check-i18n.py
python3 scripts/check-file-size.py
python3 scripts/check-file-naming.py
```

## 6. 风险点

- 语法层接受有限非正 `SCALE`（与 Rust 语法一致），面板构建器与宿主分别本地/宿主拒绝；
  直接键入命令行的 `SCALE 0` 会到达宿主并报 `insertcomponent.scale`，而非
  `insertcomponent.invalid`。
- 前端本地语法 `isFiniteDecimal` 仍不接受指数拼写（既有 Z/ROTATE 亦如此），
  但面板构建器会先把 `1e3` 规范化为 `1000` 再输出，因此面板路径不受影响。
- `SCALE` 关键字剥离只看末尾对：名字以 `SCALE <数字>` 结尾且后接 `x y` 时会被当作选项剥离
  （与 Z/ROTATE 固有歧义同类）；块名恰为 `SCALE` 的 `SCALE x y` 形式不受影响。
- 宿主只挡非有限/非正 scale；`> 1e6` 由 `InsertBlock` 以 `insert.scale_too_large` 拒绝。
- 未运行任何真实宿主 IPC / 面板 DOM / 截图验证；前端结论仅限本地语法与源码契约。
