# 验证记录：机械设计域第 169 轮 — solidcore 算子保留内核记录 + 单壳守卫 + 质量属性实测（lane `kernelrecordops`）

分支：`solidworks/r169-kernelrecordops`（工作树
`/home/zenglanmu/sources/rust/yacr-worktrees/r169-kernelrecordops`，基于 main `b4c651d6f`，
含第 168 轮全部工作）。

**本 lane 的 `cargo test`、`cargo check`、`cargo build`、`cargo clippy`、`cargo fmt --all -- --check`、
`npm test`、`npm run build`、`npx tsc`、门禁脚本与截图全部 NOT RUN**：只编辑了源码、测试与本文档，
所有验证由主控统一运行。运行事实全部 **NOT VERIFIED**。本 lane 未修改依赖/patch、未改
app/ui/frontend/i18n/schema/minor/命令 ID；无新增命令、无用户文案变化。

## 1. 背景与修复目标

第 168 轮修复了真实缺陷：布尔结果 `unlift(&record)` 后不保留 `brep.kernel_record`，导致后续
`lift`（`MassProperties`/再次布尔）由中性写入器重建记录不满足 solidcore canonical use 顺序，
切出的体无法 `MASSPROP`。r168 在 `boolean.rs` 追加了**无条件**的
`brep.kernel_record = serde_json::to_value(&record).ok(); remember_record(...)`，但
`remember_record` 本身有单壳守卫（`shells.len() != 1 || placement.is_some()` 不缓存），而
`lift` 会**优先**复用 `brep.kernel_record` verbatim，绕过多壳结果在 `to_record` 中被拒绝的校验。
本轮把记录附加统一到带守卫的 helper，并把同一能力接到其它经 `unlift(&record)` 的算子。

## 2. 本 lane 文件与改动

| 文件 | 内容 |
|---|---|
| `crates/cad-kernel-solidcore/src/ops/mod.rs` | 新增 `pub(crate) fn keep_record(brep: &mut BrepData, record: &Record)`：仅当 `brep.shells.len() == 1 && brep.placement.is_none()` 才写 `brep.kernel_record = serde_json::to_value(record).ok()` 并调用 `remember_record(brep, record)`，否则不写；新增 `#[cfg(test)] mod tests` 单测验证单壳/多壳/placed 三种情况 |
| `crates/cad-kernel-solidcore/src/ops/boolean.rs` | 把 r168 的两行无条件附加替换为 `keep_record(&mut brep, &record)` |
| `crates/cad-kernel-solidcore/src/ops/revolve_profile.rs` | 同上替换为 `keep_record(&mut brep, &record)` |
| `crates/cad-kernel-solidcore/src/ops/chamfer.rs` | `unlift` 成功后 `let mut brep` + `keep_record(&mut brep, &record)`（其后原有空面/单壳校验顺序不变） |
| `crates/cad-kernel-solidcore/src/ops/fillet.rs` | 同上 |
| `crates/cad-kernel-solidcore/src/ops/offset_face.rs` | 同上 |
| `crates/cad-kernel-solidcore/src/ops/extrude_profile.rs` | 同上 |
| `crates/cad-kernel-solidcore/src/ops/primitive.rs` | `curved` 路径（CYLINDER/SPHERE/CONE/TORUS 经 `unlift(&record)`）调用 `keep_record`；`authored` 路径（BOX/WEDGE/PYRAMID）不经 `unlift`，产物是本地精确作者体，保持原样（其 `lift` 只作可接受性证明，不附加记录） |
| `crates/cad-cli-tools/tests/solid_kernel_record_lift.rs`（新增） | 真实 `SolidCoreModeler`/`SolidCoreTessellator` 的四个集成测试（见 §3） |
| `docs/validation-mechanical-ui-r169-kernelrecordops.md`（新增） | 本记录 |

## 3. 新测试期望（真实内核）

### A) `MASSPROP` 用户命令在布尔切除后的真实内核实测（`massprop_command_measures_a_real_blind_extrudecut_body`）

`HostController::with_blank_document([800,600])` + 注入 `SolidCoreModeler`/`SolidCoreTessellator`；
`BOX` 80×60×40（`ExtendedCommandId::Box`，`Points([(0,0,0),(80,60,40)])`）；`CreateCircle`
`(40,30,0)-(55,30,0)`（r=15）；选中 body+profile 执行 `EXTRUDECUT 10`（`ExtrudeCutDepth(10.0)`），
断言 `extrudecut.applied`；随后只选中 body 执行用户命令 `CommandId::MassProp`（`CommandPayload::None`）。
断言：

- 命令成功返回（不会进入 `massprop.body_not_liftable` 的 `Unsupported` 错误路径）；
- `outcome.diagnostics` 无 `massprop.body_*` 拒绝行；
- 存在 `massprop.object` 行且 `object == Some(body.0)`，消息不含 `body_not_liftable`；
- 从 message 解析 `volume=` 数值，≈ `192000 − π·15²·10 = 192000 − 2250π`（相对 1e-6）；
- 存储的 body `kernel_record.is_some()`（单壳结果保留记录）。

### B) 拉伸/倒圆/倒角/偏移结果保留记录且下次 lift 质量属性正确（`extrude_fillet_chamfer_and_offset_results_keep_their_record_and_measure`）

直接经 `execute_solid(&SolidCoreModeler, ...)` 调真实内核：

- `ExtrudeProfile`：20×10 矩形（z=0）+ 方向 +Z、距离 5 → 结果 `kernel_record.is_some()`，
  `MassProperties` 体积 = 1000（相对 1e-6）；
- `Primitive(Box)` 20³ 为输入（作者体，无记录）；
- `Fillet`：底边中点 `(10,20,0)`、r=2 → 记录存在，体积 = `8000 − (4−π)·20`；
- `Chamfer`：顶前边中点 `(10,0,20)`、2×2 → 记录存在，体积 = `8000 − (0.5·2·2)·20 = 7960`；
- `OffsetFace`：顶面 `(10,10,20)` 外移 5 → 记录存在，体积 = `20·20·25 = 10000`。

每次 `MassProperties` 都走 `lift` → 复用 `kernel_record` verbatim 的新路径。

### C) 快照重开（`an_extrude_body_keeps_its_record_and_volume_through_a_snapshot`）

用 `DrawingDatabaseBuilder` 放入 20×10 闭合矩形（4 条 z=0 LINE），在 document 上执行用户命令
`EXTRUDE`（`ExtendedCommandId::Extrude`，`CommandPayload::ProfileRefs`，`ToolParameter::ExtrudeDistance=10`），
断言：新体 `kernel_record.is_some()`、`MASSPROP` 体积 = 2000；`snapshot_document()` 快照
`has_kernel_record() == true`（既有 minor-57 sidecar 档）；`install_snapshot` 重开后存储 body 的
`kernel_record.is_some()` 且 `MASSPROP` 体积仍 = 2000（相对 1e-6）。

### D) 多壳守卫（单测 + 既有集成测试）

`cad-kernel-solidcore` 内新 `#[cfg(test)] mod tests::keep_record_writes_only_for_a_single_unplaced_shell`：

- 单壳无 placement `BrepData`（`polyhedra::box_brep`）→ `keep_record` 写入 `kernel_record`，
  `lift` 返回 `Ok`；
- 同一 box 复制成 2 shell → `keep_record` **不**写 `kernel_record`，且 `lift` 仍返回 `Err`
  （`to_record` 的 shell 数拒绝不被绕过）；
- 单壳带 `BrepPlacement::identity()` → `keep_record` 不写。

既有 `crates/cad-cli-tools/tests/solid_boolean_multi_shell.rs`（3 tests）未改动，期望继续通过：
不相交 UNION 在 app 的 strict result gate 按 `solid.boolean_result_not_single_shell` 拒绝。
（`keep_record` 是 `pub(crate)`，集成测试不能直接调用，故守卫由 crate 单测覆盖。）

## 4. 既有测试/归档兼容性风险核对（只读 grep）

- `grep kernel_record` 全仓：除本 lane 改动外，外部 crate 仅见结构体字面量 `kernel_record: None`
  （输入夹具），**没有**任何断言 `kernel_record.is_none()`/`!has_kernel_record()`。
- 唯一 `has_kernel_record` 断言是 `crates/cad-cli-tools/tests/solid_revolve.rs:139`
  （期望 `true`，与本轮一致）。
- `BrepData` 派生 `PartialEq` 含 `kernel_record`：检查过 `solid_command` 各 real-kernel 测试的相等断言，
  `assert_eq!(forward.exact, reversed.exact)` 只针对 BOX/WEDGE/PYRAMID 的 `authored` 路径（未变）；
  其余为面数/体积断言。`cad-kernel-solidcore` 集成测试里的 `kernel_record: None` 都是输入夹具，
  不是对算子输出的相等断言。
- 归档 minor：`crates/cad-store-zip/src/minor/format_minor_plain.rs` 的 `has_kernel_record()` 已把带
  record 的 body 归到 `FORMAT_MINOR_KERNEL_RECORD`（57），属既有机制；extrude/fillet/chamfer/
  offset/curved primitive 结果现在也会写入 sidecar，因此这些体的 `.ymodel` 快照/字节会带
  `kernel_record` 字段（体积略增，minor 档位由 57 既有规则决定，无 schema/minor 常量变化）。
  `grep` 未发现 cli-tools/app 测试断言这些体的 minor 或 `has_kernel_record()==false`。
  `cad-db`/`cad-store-zip` 单元测试不链接真实内核；生产可达的盒子由 app 的 BOX `authored` 路径生成
  （仍不带记录），故只有真实内核的 curved primitive 会多出 sidecar。
- **潜在风险（主控验证时留意）**：`cad-kernel-solidcore` 集成测试（`tests/curved`、`tests/offset_face.rs`、
  `tests/fillet.rs` 等）中 curved primitive / offset / fillet 结果现在多带 `kernel_record`，
  若某处用 `assert_eq!` 与手工构造的无记录 `BrepData` 比较（本轮 grep 未发现）会失败；
  以及这些结果经 `MassProperties` 复用内核记录后体积应在既有容差内（本轮未运行验证）。

## 5. 主控验证命令（本 lane 全部未运行，**NOT RUN**）

```bash
cargo test -p cad-cli-tools --test solid_kernel_record_lift --locked
cargo test -p cad-cli-tools --test solid_extrude_cut_blind --locked
cargo test -p cad-cli-tools --test solid_extrude_cut --locked
cargo test -p cad-cli-tools --test solid_shell --locked
cargo test -p cad-cli-tools --test solid_boolean_multi_shell --locked
cargo test -p cad-cli-tools --test solid_revolve --locked
cargo test -p cad-cli-tools --test solid_command --locked
cargo test -p cad-cli-tools --test solid_options --locked
cargo test -p cad-kernel-solidcore --lib --locked
cargo check -p cad-kernel-solidcore -p cad-cli-tools --all-targets --locked
cargo clippy -p cad-domain -p cad-db -p cad-store-zip -p cad-app -p cad-ui-core -p cad-host -p cad-constraint -p cad-connector-acadrust -p cad-kernel-solidcore -p cad-cli-tools --all-targets --locked -- -D warnings
cargo fmt --all -- --check
python3 scripts/check-file-size.py
python3 scripts/check-file-naming.py
python3 scripts/check-command-docs.py
python3 scripts/check-i18n.py
```

## 6. 证据边界

本轮 lane 只写源码/测试/文档，未运行任何编译、测试、clippy、fmt 或门禁脚本；上述期望均为静态设计，
运行事实 **NOT VERIFIED**。新增测试为 Linux x86-64 同进程真实 `solidcore` 内核契约（无 GPU、无窗口、
无载体），不是视觉/像素/性能/跨平台验收；`install_snapshot` 为同进程快照重开，不是跨进程 `.ymodel`
文件往返。体积断言为内核请求相对精度 `1e-6` 的估计值，不是解析界。
