# 验证记录：机械设计域第 178 轮 — `EXTRUDECUT SYMMETRIC <total>` 两侧对称中面盲切（lane `extrudecutsymmetric`）

日期：2026-12-27。分支 `solidworks/r178-extrudecutsymmetric`，基于 `e61930219`。

## 范围与语义

- 命令语法 `EXTRUDECUT SYMMETRIC <total>`：`SYMMETRIC` 大小写不敏感，后接恰好一个正十进制有限
  token，`(0, 1_000_000]`（与既有 `EXTRUDECUT <depth>` 同一上界）。缺值、多值、非数字、0、负、
  NaN/inf、超界、`MIDPLANE 5` 等一律 `extrudecut.depth_invalid`，文案点明 symmetric total width 契约。
- 裸 `EXTRUDECUT`（全部贯通）与 `EXTRUDECUT <depth>`（单向盲切）语法、载荷与行为逐字不变。
- 新载荷 `CommandPayload::ExtrudeCutSymmetric(f64)`：`total` 为**总宽度**。
  - 宿主 `extrude_cut_selected.rs`：`validate_extrude_cut_depth(total)?`（复用
    `extrudecut.depth_invalid`）→ `blind_depth = Some(total)`、`symmetric_requested = true`；
    `symmetric = symmetric_requested || (blind_depth.is_none() && extrude_symmetric(session)?)`。
    因此 `SYMMETRIC <total>` 强制居中，不受 `extrudeSymmetric` 工具开关影响，也不读取该开关
    （非法工具值不会影响对称载荷）。
  - `resolve_cut_scope(profile_z, min, max, Some(total), true)` → `CutScope { distance: total,
    direction_z: 1.0, centered: true }`；宿主把轮廓曲线沿 Z 平移 `-total/2` 后沿 `+Z` 拉伸
    `total`，即剖面两侧各切 `total/2`，再布尔减目标体。
  - `total` 已由 `validate_extrude_cut_depth` 校验，不再走裸贯通的距离检查；`MAX 1e6` 与内核接缝一致。
  - 历史行：`record_symmetric(BooleanSubtract, target, inputs, Some(total), true)`；
    `recorded_value = Some(total)`，`value = Some(total)`、`symmetric = true`，重建重放按对称总宽度
    居中切（r171/r177 已验证的语义）。
  - 诊断：对称盲切成功文案与对称 through-all 区分：
    `EXTRUDECUT: extruded the selected <profile> profile symmetrically (total width <total>,
    <total/2> each side of the profile plane) and subtracted it in place`；bare 对称贯通文案保持
    `... symmetrically (<total> total about the profile plane) ...`。
  - 选择拆分、轮廓平面/目标体绑定、内核/布尔错误路径、零写入拒绝、一步事务/撤销不变。
  - 非法 payload 文案扩展为 `EXTRUDECUT takes no payload, a positive blind depth or a symmetric
    total width; ...`，错误码 `extrudecut.payload` 不变。
- 前端：
  - `argument-extrudecut-grammar.ts` 的 `isExtrudeCutArgument` 接受一个普通正十进制 token，或
    `SYMMETRIC`（大小写不敏感）+ 一个同界普通正十进制 token；其余不变。
  - `extrude-cut.ts`：`ExtrudeCutMode = 'through' | 'blind' | 'symmetric'`；
    `extrudeCutCommand('symmetric', depth)` → `EXTRUDECUT SYMMETRIC <depth>`（保留输入 token 原样，
    与盲切共用校验）；空/非法/非有限/超界返回 `null`。
  - `ExtrudeCutPanel.tsx`：模式单选追加 `symmetric`（i18n `extrudecut.mode.symmetric`）；盲切与对称
    都显示深度输入（对称时为总宽度，复用 `extrudecut.depth` 标签）；面板仍只经 `cad_command` 一条通道。
  - i18n：新增 1 键 `extrudecut.mode.symmetric`（en `Symmetric (mid-plane)` / zh-CN `两侧对称`），
    并更新既有 `extrudecut.hint`/`extrudecut.invalid` 文案覆盖对称模式；总数 11013 → **11014**。
    `pending-copy.test.ts` 的 `TOTAL_KEYS` 与测试名同步。`ARGUMENT_COMMANDS` 仍是同一 `EXTRUDECUT`
    行（不新增条目，246 条不变）。
- 无 schema / FORMAT_MINOR / 命令 ID / 插件 / 依赖 / 新诊断码变更。
- 文件上限：`command_payload.rs` 999 行；`command_id/extended.rs` 1000 行；其余改动文件均 ≤1000。

## 改动文件

- Rust 语法/分派：
  - `crates/cad-ui-core/src/session/commands/extrude_cut_grammar.rs`
    （`EXTRUDECUT_SYMMETRIC_TOKEN`、`parse_extrudecut_symmetric_argument`、共享 `parse_depth_token`、
    内嵌单测）
  - `crates/cad-ui-core/src/session/drawing_arguments/extrude_cut_argument.rs`
    （`parse_extrudecut_argument` 纯函数分派载荷 + 内嵌单测；`extrudecut_argument` 调它）
  - `crates/cad-ui-core/src/session/commands.rs`（注释）
  - `crates/cad-app/src/command_payload.rs`（新变体 `ExtrudeCutSymmetric(f64)`；合并一行注释保持 999 行）
  - `crates/cad-app/src/command_id/extended.rs`（`ExtrudeCut` 文档注释；恰 1000 行）
- Host：
  - `crates/cad-app/src/app_extrude/extrude_cut_selected.rs`（载荷校验/对称判定/诊断文案/文档）
  - `crates/cad-app/src/app_extrude/extrude_cut_scope.rs`（仅模块文档）
- 前端：
  - `apps/desktop-ui/src/commands/argument-extrudecut-grammar.ts`
  - `apps/desktop-ui/src/commands/argument-commands.ts`（注释）
  - `apps/desktop-ui/src/domains/mechanical/extrude-cut.ts`
  - `apps/desktop-ui/src/domains/mechanical/ExtrudeCutPanel.tsx`
  - `crates/cad-ui-core/i18n/{en,zh-CN}.json`
  - 测试：`apps/desktop-ui/test/extrudecut-argument.test.ts`、`extrude-cut.test.ts`、
    `pending-copy.test.ts`
- 新测试：
  - `crates/cad-app/tests/extrude_cut_symmetric.rs`（fake modeler：居中/总宽/方向/历史/诊断/工具开关
    不影响/裸对称贯通保持/非法总宽零写入/一步撤销/snapshot round-trip/选择拒绝）
  - `crates/cad-cli-tools/tests/solid_extrude_cut_symmetric.rs`（真实 solidcore 内核）
- 文档：本文件。

## 真实内核用例（`solid_extrude_cut_symmetric.rs`）

fixture：80×60 矩形在 z=0 经真实 `EXTRUDE` 拉伸 40（base 行 order 0，体积 192000）；圆 r=15 在
(40,30,20)–(55,30,20)（盒中面 z=20）；选中 [body, circle] + 真实 `EXTRUDECUT`。

1. `SYMMETRIC 30`：cutter 居中 z=5..35，体积 = 192000 − π·15²·30 = 192000 − 6750π ≈ 170792.30
   （相对 `1e-6`）；质心 z = 20；bbox 不变；`MASSPROP` 成功并报告同一体积；历史 `BooleanSubtract`、
   `value = Some(30)`、`symmetric = true`、`inputs = [circle]`；revision +1、undo +1、kernel record 保留；
   一次 UNDO 恢复 192000 与逐字段相同 B-rep。
2. 对照 `EXTRUDECUT 30`（单向盲切，从 z=20 向 +Z，盒内重叠仅 z=20..40 高 20）：体积 =
   192000 − π·15²·20 = 192000 − 4500π ≈ 177862.82；质心 z 低于 20；历史 `Some(30)`、`symmetric = false`。
   与对称 30 体积差 > 100，证明对称形式按总宽切。
3. `SYMMETRIC 50`：cutter z=−5..45 覆盖盒高 0..40，体积 = 192000 − π·15²·40 =
   192000 − 9000π ≈ 163725.66；质心 z = 20；历史 `Some(50)`、`symmetric = true`。
4. `FEATUREEDIT` 对称 cut 行（order 1）到总宽 10：居中 z=15..25，体积 = 192000 − π·15²·10 =
   192000 − 2250π ≈ 184931.42；质心 z = 20（证明居中）；历史 `Some(10)`、`symmetric = true`；
   revision +1、undo +1、kernel record 保留。
5. snapshot 保存/重开：历史保留 2 行，cut 行 `Some(30)`、`symmetric = true`，体积/质心/bbox 保持。
6. 非法总宽（0/-1/NaN/+∞/1000000.1）在命令层 `extrudecut.depth_invalid` 拒绝，零 revision/undo/历史/几何变化。

## 前端测试同步点

- `extrudecut-argument.test.ts`：`isExtrudeCutArgument` 接受 `SYMMETRIC 10`/`symmetric 2.5`/`Symmetric +0.5`/
  `SYMMETRIC 1000000`；拒绝 `SYMMETRIC` 缺值、0/负/NaN/inf/非数字/多值/1e3/1000000.1/`MIDPLANE 5`；
  `admitCommandText` 接受 `EXTRUDECUT SYMMETRIC 10` 及大小写/空格变体，非法行在 IPC 前 `command.unsupported`。
- `extrude-cut.test.ts`：helper 输出 `EXTRUDECUT SYMMETRIC <token>` 与非法值 `null`；面板源扫描三模式与
  `{mode !== 'through' ? (...)}`；i18n 键清单加 `extrudecut.mode.symmetric` 并断言中英文案；
  行数上限不变。
- `pending-copy.test.ts`：`TOTAL_KEYS = 11014`，测试名同步 11014。

## 验证状态

已运行（只读/格式类，非 cargo test/build/check）：

- `cargo fmt --all -- --check`：PASS（先 `cargo fmt --all`）。
- `python3 scripts/check-i18n.py`：PASS，11014 keys，两目录一致。
- `python3 scripts/check-file-size.py`：PASS。
- `python3 scripts/check-file-naming.py`：PASS。
- `python3 scripts/check-command-docs.py`：PASS（0 mismatches）。
- `python3 scripts/check-fixture-manifest.py`：PASS（50 fixtures）。

**NOT RUN**（按本轮约束不得运行 cargo test/build/check、npm test/build/tsc、截图；由主控执行）：

```bash
cargo test -p cad-ui-core --lib extrudecut
cargo test -p cad-app --lib extrude
cargo test -p cad-app --test extrude_cut_symmetric --test extrude_cut_depth --test extrude_cut_rebuild --locked
cargo test -p cad-cli-tools --test solid_extrude_cut_symmetric --test solid_extrude_cut_blind --test solid_blind_cut_rebuild --test solid_feature_edit_cut --locked
cargo check -p cad-app -p cad-ui-core -p cad-cli-tools --all-targets --locked
cargo clippy -p cad-app -p cad-ui-core -p cad-cli-tools --all-targets --locked -- -D warnings
cargo fmt --all -- --check
(cd apps/desktop-ui && npm test && npm run build)
python3 scripts/check-i18n.py
python3 scripts/check-file-size.py
python3 scripts/check-file-naming.py
python3 scripts/check-command-docs.py
python3 scripts/check-fixture-manifest.py
```

## 风险点

- `crates/cad-ui-core/src/session/commands/extrude_cut_grammar.rs` 的 `parse_depth_token` 抽取只合并
  既有盲切校验，`parse_extrudecut_depth_argument` 的错误文案与行为保持逐字。
- 对称盲切的 `FEATUREEDIT` 依赖 r177 的 `rebuild_feature_chain` 对称分支（base `EXTRUDE` 行 + 对称
  cut 行）；BOX 基体没有 `Extrude` 行时 `FEATUREEDIT` 仍按 `feature.rebuild_missing_base` 拒绝，
  与既有约束一致，因此 true-kernel 的 FEATUREEDIT 用例使用 `EXTRUDE` 构造 80×60×40。
- 未运行编译/测试，类型与借用正确性由主控门禁复核。
