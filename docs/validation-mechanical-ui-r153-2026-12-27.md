# 机械设计域 UI / 能力复刻第 153 轮验收（2026-12-27）

本轮 1 条 lane（`extrudecutdepth`，Rust 宿主会话语法：`EXTRUDECUT <depth>` 盲切；worktree 隔离，完成后清理），主控合并、修复并验收。

## 1. 合入提交

| 提交 | 内容 |
|---|---|
| `548e7cf9f` | **`EXTRUDECUT <depth>` 盲切**（lane `extrudecutdepth`，10 文件）：新增 `CommandPayload::ExtrudeCutDepth(f64)`（`command_payload.rs` 恰好 1000 行）；`app_extrude/extrude_cut_selected.rs`（519 行）：`depth` 有限正数且 ≤ `MAX_EXTRUDE_DISTANCE`(1e6)；cutter 从轮廓平面沿法向延伸 `depth`（范围 `[0, sign*depth]`，不移动/居中轮廓）；方向按目标体显示包围盒中心 z 与轮廓平面 z：`center_z − profile_z ≥ −1e-12` → +Z，否则 −Z（质心在平面/1e-12 内确定性 +Z）；盲切忽略 `extrudeSymmetric`；同轮廓/内核管线（`ExtrudeProfile` + Boolean Subtract）、仅切选中目标体、一次事务/一步撤销、空切沿用全部贯通；历史行沿用 BooleanSubtract（`value=Some(depth)`、`symmetric=false`），不新增持久化字段；会话层语法解析：新 `cad-ui-core/src/session/commands/extrude_cut_grammar.rs`（注册 `session/commands.rs`、`ARGUMENT_SELECTORS` 加 `EXTRUDECUT_SELECTOR`、`drawing_arguments.rs` + `drawing_arguments/extrude_cut_argument.rs` 派发、`point_style/argument_command.rs` 匹配分支）；新错误码 `extrudecut.depth_invalid`（会话层拒绝非数字/多值/0/负/NaN/inf/超界；宿主层再校验；错误载荷仍 `extrudecut.payload`）；裸 `EXTRUDECUT` 全部贯通逐字不变；无新命令 ID/i18n/前端/插件改动；新 `extrude_cut_depth.rs` 682 行 8 项（bare 贯通；盲切 5/2.5/10/20 距离/方向/轮廓不移动；顶面轮廓向下切；跨平面质心侧与 ±1e-12 确定性；忽略 midplane flag；非法深度/错误载荷零写入；选择错误与一步 undo 恢复；snapshot 保存/重开几何与历史；fake modeler 钉命令层请求，真内核盲切几何未做体积断言）+ `cad-ui-core` 语法内联单测 3。 |
| `fix` | 主控修复：新测试 `undo_depth` 用 `history[&doc]` 索引在无 history 条目时 panic（`no entry found for key`）→ `history.get(&doc).map(...).unwrap_or(0)`（与既有测试 helper 一致）；`cad-ui-core` `snap_grid::the_snapunit_grammar_is_the_documented…` 的 `ARGUMENT_SELECTORS` 金样列表在 `HOLE` 后加 `EXTRUDECUT`（lane 的 `cad-ui-core` 接线未同步该金样测试）；`cargo fmt --all`。 |
| 本轮验证 | 本文件 + `docs/validation-mechanical-ui-r153-extrudecutdepth.md`；本轮无布局/命令名变化，未新增截图探针。 |

## 2. 本轮用户可见变化

- 命令行/宿主支持 `EXTRUDECUT <depth>`：从选中闭合轮廓所在的平面朝目标体一侧切出指定深度
  （盲切，≤1e6）；裸 `EXTRUDECUT` 仍是全部贯通；非法深度（0/负/非数字/超界）被拒绝并提示。
- 前端“拉伸切除”面板仍只发全部贯通（下一轮加深度输入并更新提示文案）。

## 3. 主控验证（2026-12-27，Linux 主开发宿主）

```text
cargo check -p cad-app -p cad-ui-core --all-targets --locked       PASS
cargo test -p cad-app --test extrude_cut_depth --locked            PASS 8 passed
cargo test -p cad-ui-core --lib extrude_cut_grammar --locked       PASS 3 passed
cargo test -p cad-app --lib extrude --locked                       PASS 55 passed
cargo test -p cad-app --lib --locked                              PASS 5010 passed / 0 failed / 3 ignored
cargo test -p cad-ui-core --lib --locked                          PASS 1555 passed / 0 failed / 1 ignored
cargo test -p cad-domain --lib --locked                           PASS 403 passed
cargo test -p cad-db --lib --locked                               PASS 608 passed
cargo test -p cad-constraint --lib --locked                       PASS 72 passed
cargo test -p cad-connector-acadrust --lib --locked               PASS 712 passed / 1 ignored
cargo test -p cad-host --lib --locked -- --test-threads=1         PASS 743 passed
cargo clippy -p cad-domain -p cad-db -p cad-store-zip -p cad-app -p cad-ui-core -p cad-host -p cad-constraint -p cad-connector-acadrust --all-targets --locked -- -D warnings PASS
cargo fmt --all -- --check                                        PASS
python3 scripts/check-i18n.py                                     PASS 11001 keys, 2 catalogs
python3 scripts/check-file-size.py                                PASS 7362 files, limit 1000
python3 scripts/check-file-naming.py                              PASS
python3 scripts/check-command-docs.py                             PASS 0 mismatches
python3 scripts/check-architecture.py                             PASS 42 packages
```

未运行：前端 `npm test`/`npm run build`/`cargo build -p app-linux`（本轮无前端/i18n 变化）；
`cargo test --workspace --locked` 全量；全量 clippy；web/wasm 构建；其它平台交叉编译；真实 GPU /
物理显示器 / OS 键鼠验收。

## 4. 证据边界

本轮“通过”为 Linux 主开发宿主的源码/合同/单元测试、clippy、fmt 与门禁；不能推广为真实 GPU、
真机、物理输入或其它平台验收。子智能体未运行任何测试或构建，lane 文档的 NOT RUN 记录保持。
本轮无新增命令名（新命令 ID 计数保持 **33/100**；能力计数 164 → **165**）；`.ymodel` minor 保持
**97**。

边界：盲切=从轮廓平面沿法向朝目标体一侧（包围盒中心侧）切指定深度；轮廓仍仅支持 XY 平行平面
（法向 +Z，既有 profile 校验限制）；盲切深度小于轮廓到目标间隙时按现有管线可能提交不变几何；
盲切历史行复用 BooleanSubtract `value`，`FEATUREEDIT` 重建基础拉伸后下游按当前体重新贯穿、不保留
盲切深度（既有模型限制，未新增标志以免升 minor）；真内核盲切几何（体积/面数）未做断言（fake
modeler 钉命令层请求；真实内核贯穿测试 `cad-cli-tools/tests/solid_extrude_cut.rs` 未改未跑）；前端
`ExtrudeCutPanel`/`draw.kind.extrudecut.hint` 仍为全部贯通，下一轮接盲切输入
（`plugins/ai-agent` 无需改，命令 ID 不变）。`plugins/ai-agent` 本地提交（`7972997`/`b8de27e`/
`948b5d3`/`1d2056c`/`fdbfe9b`/`fba61ff`/`084d1c7`/`b70ad82`）仍未推送，推送前必须先在 `yacr-ai-agent`
远端发布。
