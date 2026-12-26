# 第 121 轮 lane `mateflipindex` 验证记录：`MATEFLIP [<index>]`

日期：2026-12-26。工作树：`solidworks/r121-mateflipindex`（基于 `main@5424af276`）。
范围只包含本 lane 的文件；**本轮未运行任何构建、测试或截图命令**，下面所有验证项均为 **NOT RUN**。

## 1. 语法与载荷

| 形式 | 解析结果 | 说明 |
|---|---|---|
| `MATEFLIP` | `CommandId::MateFlip` + `CommandPayload::None` | 旧行为：翻转会话 `assembly_mates` 的最后一条 |
| `MATEFLIP <n>` | `CommandId::MateFlip` + `CommandPayload::MateFlip(n)` | `n` 为 1-based 正整数；`n as usize - 1` 是会话配合顺序下标 |
| 其他参数（`0`/负数/小数/非数字/多 token/u32 溢出） | 参数层拒绝 | `mateflip.argument: MATEFLIP takes no argument or one mate number starting at 1; got <text>` |
| 其他 payload（非 `None` 非 `MateFlip`） | 命令层拒绝 | `mateflip.invalid_payload: MATEFLIP takes no payload or one mate number` |

## 2. 行为与稳定码

- `flip_last_mate` 解析目标：
  - `CommandPayload::None`：`total == 0` → `mateflip.no_mate: there is no session mate to flip`（旧码/旧文案）；否则 `index = total - 1`。
  - `CommandPayload::MateFlip(n)`：`n == 0` 或 `n as usize > total` → `mateflip.unknown_mate: MATEFLIP has no mate {n} (the session has {total} mate(s))`，零写入；否则 `index = n as usize - 1`。
  - 其它 payload → `mateflip.invalid_payload: MATEFLIP takes no payload or one mate number`（替换旧 `mateflip.takes_no_argument` 文案/码）。
- 目标行之后的所有校验/求解/写入逐字沿用：kind 白名单（`mateflip.unsupported_kind: <token>`）、tangent/angle/perp/distance/concentric 预校验（`mateflip.tangent_unsupported` / `mateflip.unsupported_reference`）、`relations[index].flipped` toggle、`solved_mate_entities`、一事务/一步 undo、`mateflip.applied` 诊断、undo 不恢复 mate 元数据。
- 诊断消息：
  - 裸命令保持旧文案：`MATEFLIP set the last mate ({kind} between components {a} and {b}) to flipped={} ({count} session mate(s))`。
  - 带索引：`MATEFLIP set mate {n} of {total} ({kind} between components {a} and {b}) to flipped={} ({count} session mate(s))`。
- 边界：索引用**会话配合顺序**（`session.assembly_mates` 的 1-based 行号，不是选择顺序）；裸命令 = 最后一行；预校验错误消息正文保留既有 “the last …” 措辞（仅按目标行执行），不改变既有错误码与既有测试子串。
- 无 schema/minor 变化（`CommandPayload` 仅内存路由；`tables/mates.json` 已有 `flipped` 字段）；无新命令名/别名；`COMMAND_TABLE` 仍为 369 条；`CommandId::MateFlip` 不变（仍 Work-only）。

## 3. Payload 行预算（`crates/cad-app/src/command_payload.rs` 1000 行）

- 保持 **1000 行**（上限 1000）。
- 腾行：把 `MLeaderEdit` 的 3 行 doc 注释压缩为 1 行（只动注释，不改行为）。
- 新增：`/// MATEFLIP ...` + `MateFlip(u32),` 两行（`#[rustfmt::skip]` 的枚举内，紧邻 `Mate`）。
- `MLeaderEdit` 行为/类型未变。

## 4. 接线清单

Rust：

- `crates/cad-app/src/command_payload.rs`：`CommandPayload::MateFlip(u32)`。
- `crates/cad-app/src/app_assembly.rs`（994 行）：`flip_last_mate` 支持 `None`/`MateFlip(n)` 目标解析与 indexed 诊断。
- `crates/cad-app/src/command_id/ids.rs`（1000 行）：只更新 `MateFlip` 的 doc 注释（新 payload/新错误码说明，行数不变）。
- `crates/cad-ui-core/src/session/commands/argument_table.rs`（604 行）：`ARGUMENT_SELECTORS` 加 `"MATEFLIP"`（307→308 条）。
- `crates/cad-ui-core/src/session/point_style/argument_command.rs`：`"MATEFLIP"` 分派到 `mateflip_argument`。
- `crates/cad-ui-core/src/session/assembly_arguments.rs`（461 行）：`parse_mateflip_argument` + `CadSession::mateflip_argument`（解析后 `dispatch_typed_argument("MATEFLIP", CommandId::MateFlip, CommandPayload::MateFlip(index))`）。
- `crates/cad-ui-core/src/session/tests/tests_mate.rs`：`MATEFLIP 2` typed 参数接纳、`MATEFLIP NOW/0/-1/abc/1 2` 新参数错误、无文档/空白 `NEW` 文档的 `no_mate`/`unknown_mate`。
- `crates/cad-ui-core/src/session/tests/tests_commands/snap_grid/the_snapunit_grammar_is_the_documented_one_and_r.rs`：`ARGUMENT_SELECTORS` golden 末尾加 `"MATEFLIP"`。
- `crates/cad-app/tests/assembly_roundtrip/assembly_roundtrip_mate_flip_and_lock_rotation.rs`：旧 `mateflip.takes_no_argument` 断言同步为 `mateflip.invalid_payload`。
- `crates/cad-app/tests/assembly_mateflip_index.rs`（新，504 行）：6 个合同测试。

前端：

- `apps/desktop-ui/src/commands/argument-commands.ts`（969 行）：`ARGUMENT_COMMANDS.MATEFLIP` 行，接受恰好 1 个十进制正整数 token（`1..=4294967295`）；裸命令不进参数行（name-only 路径不变）。键顺序追加在末尾；`Object.keys(ARGUMENT_COMMANDS)` 快照 241→242。
- `apps/desktop-ui/test/{zoom-argument,point-display-sysvar,zoom-window-previous}.test.ts`：三份 `Object.keys(ARGUMENT_COMMANDS)` 快照末尾加 `"MATEFLIP"`（241→242）。
- `apps/desktop-ui/test/assembly-mateflip-index.test.ts`（新）：本地语法、mechanical 域准入、裸/带索引准入与 malformed 本地拒绝。
- `apps/desktop-ui/test/helpers-host-names-a.ts` 已有 `MATEFLIP`；`command-domains.ts` 已有 mechanical 归属；无新增 i18n 键。

## 5. 新增/修改测试

`crates/cad-app/tests/assembly_mateflip_index.rs`（全部 **NOT RUN**）：

1. `mateflip_index_flips_the_named_mate_and_bare_flips_the_last`：两 Angle 配合（A-B 45°、A-C 60°），`MATEFLIP 1` 只把 B 翻到 -45°、C 保持 60°；`MATEFLIP 2` 把 C 翻到 -60°、B 保持 -45°；裸 `MATEFLIP` 翻最后（C 回 60°）；每次一步 undo、`flipped` 标志与 `mate N of 2` / `set the last mate` 诊断断言。
2. `mateflip_index_rejects_zero_out_of_range_and_wrong_payloads_without_writing`：命令层 `MateFlip(99)`/`MateFlip(0)` → `mateflip.unknown_mate`；错误 payload `CommandPayload::Mate` → `mateflip.invalid_payload`；零写入（undo 深度、角度、标志）。
3. `mateflip_without_mates_keeps_the_bare_and_indexed_refusals`：空会话裸 → `mateflip.no_mate`，`MateFlip(1)` → `mateflip.unknown_mate ... has 0 mate(s)`。
4. `mateflip_index_refuses_an_unflippable_first_mate_without_writing`：第一条 `MATE LOCK`、第二条 Angle；`MATEFLIP 1` → `mateflip.unsupported_kind: lock` 零写入。
5. `mateflip_index_precheck_refuses_a_degenerate_angle_without_writing`：第一条 0° Angle；`MATEFLIP 1` → `mateflip.unsupported_reference` 零写入，第二条不变。
6. `mateflip_index_precheck_refuses_an_equal_radius_tangent_without_writing`：手工会话含两个等半径圆柱的 Tangent 行；`MATEFLIP 1` → `mateflip.tangent_unsupported` 零写入。

`crates/cad-ui-core/src/session/tests/tests_mate.rs`（**NOT RUN**）：

- `mateflip_is_a_work_only_command_with_an_optional_mate_index`：`ARGUMENT_SELECTORS.contains("MATEFLIP")`、`typed_command_argument("MATEFLIP") == None`、`typed_command_argument("MATEFLIP 2") == Some(("MATEFLIP","2"))`、`parse_mateflip_argument` 正/反例；`MATEFLIP NOW/0/-1/abc/1 2` 返回新 `mateflip.argument` 文本；无文档裸/带索引到 `mateflip.no_mate`/`mateflip.unknown_mate`；`NEW` 空白文档后 `MATEFLIP 2` 精确报 `MATEFLIP has no mate 2 (the session has 0 mate(s))`，裸报 `mateflip.no_mate`。

`apps/desktop-ui/test/assembly-mateflip-index.test.ts`（**NOT RUN**）。

## 6. 边界与风险

- 命令层直接传 `CommandPayload::MateFlip(0)`（绕过 parser）按 `mateflip.unknown_mate: ... no mate 0 ...` 拒绝（不 panic、不写）；typed `MATEFLIP 0` 在 parser 层即报 `mateflip.argument`。两条路径均有测试。
- 目标 index 只按 `session.assembly_mates` 顺序；带索引诊断的 `{total}` 与 `({count} session mate(s))` 都取翻转时的会话配合总数。
- 预校验失败消息仍含 “the last ...”（沿用旧文案），错误码不变；带索引选择不会改变预校验语义。
- 无持久化/schema/minor 修改；旧会话文件无影响。
- 前端只做语法准入，范围/空会话/几何拒绝仍由宿主返回。
- `MATEFLIP NOW` 的提示从旧“无参数”错误变为参数解析错误；未修改其他 lane 的 `MateList`/面板/i18n。

## 7. 主控验证命令（全部 NOT RUN）

```text
cargo check -p cad-app -p cad-ui-core --all-targets --locked
cargo test -p cad-app --test assembly_mateflip_index --locked
cargo test -p cad-app --test assembly_mate_flip_more --locked
cargo test -p cad-app --test assembly_face_mate --locked
cargo test -p cad-app --test assembly_roundtrip mateflip_refuses_without_mates_after_delmate_and_in_viewer_mode --locked
cargo test -p cad-ui-core --lib mateflip --locked
cargo test -p cad-ui-core --lib the_snapunit_grammar_is_the_documented_one_and_reuses_the_argument_machinery --locked
cargo test -p cad-ui-core --lib assembly_arguments --locked
cargo clippy -p cad-app -p cad-ui-core --all-targets --locked -- -D warnings
cargo fmt --all -- --check
(cd apps/desktop-ui && node --test test/assembly-mateflip-index.test.ts test/zoom-argument.test.ts test/point-display-sysvar.test.ts test/zoom-window-previous.test.ts)
(cd apps/desktop-ui && npm test)
python3 scripts/check-file-size.py
python3 scripts/check-command-docs.py
git diff --check
```

以上均 **NOT RUN**；结果由主控在合并/验证阶段填入。
