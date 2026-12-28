# Round 295 — `CENTERMARK SLOT CENTER|ENDS`

状态：**NOT RUN**（本 lane 仅编辑文件，未运行 cargo test/check/build、npm test/build/tsc、截图）。
主控验证命令：

```bash
cargo test -p cad-app --lib centermark --locked
cargo test -p cad-ui-core --lib centermark --locked
cargo check -p cad-app --all-targets --locked
# 10-crate clippy + fmt
cargo fmt --all -- --check
cargo clippy --workspace --exclude app-android --exclude app-web --all-targets --locked -- -D warnings
# 前端（改动语法/测试）
(cd apps/desktop-ui && npm test && npm run build)
# 门禁
python3 scripts/check-file-size.py
python3 scripts/check-file-naming.py
python3 scripts/check-command-docs.py
python3 scripts/check-architecture.py
python3 scripts/check-i18n.py
```

## 实现摘要

- 数据/解析：
  - `crates/cad-app/src/command_payload/basic/m_insert_command.rs`：新增 `SlotCenterMode { Center, Ends }`（`Debug, Clone, Copy, PartialEq, Eq`），
    `CenterMarkCommand` 增 `slot: Option<SlotCenterMode>`；旧构造点全部补 `slot: None`；`basic.rs`/`lib.rs` 导出。
  - `crates/cad-ui-core/src/session/annot_arguments.rs`：
    - `CENTERMARK [SLOT CENTER|ENDS] [ARM] <distance>|<factor>x`；大小写不敏感，`SLOT` 只能位于首 token，`CENTER`/`ENDS` 各一；`SLOT` 后无可选 arm 时 `arm=None`；旧 `CENTERMARK` 裸/`ARM <d>`/`<factor>x` 解析结果 `slot=None`，逐字不变。
    - 非法 `SLOT …` 参数（缺子选项/未知词/重复 `SLOT`/缺值/非法 arm）由 `invalid_centermark_slot_argument_reason` 返回稳定 `centermark.argument: unsupported or malformed CENTERMARK SLOT argument ...` 零写入；非 `SLOT` 的非法参数仍走旧 `invalid_center_argument_reason` 文案（逐字不变）。
  - `CommandPayload::Center(CenterEditPayload::Mark(CenterMarkCommand{ arm, slot }))`：旧 `Mark` 变体与 `CommandPayload::None` 路径保留；不新增命令 ID/schema/minor/i18n 键。
- 槽判定（共享 helper `crates/cad-app/src/app_extended_edit4/center_slot.rs`，模型/纸面/副本三路径共用）：
  - 必须恰好 4 个被选实体：2 个 `LINE` + 2 个 `ARC`（顺序任意，重复选择已由 `resolve_direct` 去重）。
  - ARC：center/normal 有限、radius>0 且两弧相等、normal 归一化后 `|n.z| ≈ 1`（XY 平面）、`|sweep| ≈ π`、start/sweep 有限；两 arc center 同 XY 平面（z 相等）且不重合。
  - LINE：两端有限、非零长、方向平行于两 arc center 连线、长度≈两 center 距离、端点分别匹配 `c1±n*r` 与 `c2±n*r`（`n=(-dy,dx)`，端点无序），两条线分别是 `+`/`-` 两侧。
  - 容差统一 `SLOT_TOLERANCE = 1e-9`；任何不满足 → `centermark.slot_selection: ...; CENTERMARK SLOT needs exactly two parallel LINEs and two equal-radius semicircular ARCs forming one straight slot`，零写入。
  - 槽中心 `((c1.x+c2.x)/2, (c1.y+c2.y)/2, c1.z)`，槽半径 `r`；arc 按中心坐标排序，输出顺序确定性。
- 几何/选项/诊断：
  - `ENDS`：在 c1/c2 各写一组水平+垂直交叉 LINE（4 条，几何同旧 per-ARC 中心标记）；`CENTER`：槽中心一组交叉 LINE（2 条）。
  - 臂长：`None → 10% r`，`CenterArm::Absolute(v) → v`，`CenterArm::Factor(f) → r*f`；非有限/≤0 → `centermark.invalid_arm` 零写入（旧消息格式，实体 id 取对应端弧）。
  - 成功诊断复用 `centermark.applied` 与旧 `centermark_applied_message(options.arm)` 文案；一条事务/一步撤销。
  - 模型路径：`commit_new_entities` → active layer / `SpaceId::Model`（旧模型分支同漏斗）。纸面/副本路径：`commit_paper_center_entities` → layer 0 / `SpaceId::Paper(layout)` / `draw_order=805` / z=0。
  - 纸面/副本：纸面选择先扁平到 z=0 后判槽；视图副本（同一可见复制层、唯一未冻结、受支持 viewport）先经 `transform.model_to_paper` 映射（LINE 端点/ARC 中心与纸面半径）再判槽/生成，副本自身不动。混合空间/不同副本层/隐藏或未映射副本层仍先按旧 `require_paper_selection` → `centermark.paper_space` 拒绝。
  - 模型分支跨空间选择仍先经 `resolve_direct(require_model_space=true)` → 旧 `centermark.not_addressable`；纸面/副本分支按旧 `centermark.paper_space`。
- 旧行为不变：无 `SLOT` 时 `CENTERMARK` 只在 CIRCLE/ARC 上运行，多选/`ARM`/`<factor>x`/错误码与文案（`unsupported`/`selection`/`payload`/`invalid_arm`/`degenerate`/`paper_space`）逐字保留，不自动尝试槽检测。

## 文件/行数（编辑后）

| 文件 | 行数 | 变更 |
|---|---:|---|
| `crates/cad-app/src/app_extended_edit4/center_slot.rs` | 272 | 新 helper：槽识别 + ENDS/CENTER 几何 |
| `crates/cad-app/src/app_extended_edit4.rs` | 63 | 注册/导出 helper |
| `crates/cad-app/src/app_extended_edit4/insert_similarity_tolerance.rs` | 371 | 模型分支 slot 派发；`CenterMarkCommand` 构造补 `slot: None` |
| `crates/cad-app/src/app_extended_edit4/paper_center.rs` | 457 | 纸面/副本 slot 派发与坐标映射 |
| `crates/cad-app/src/command_payload/basic/m_insert_command.rs` | 156 | `SlotCenterMode` + `slot` 字段 |
| `crates/cad-app/src/command_payload/basic.rs` | 21 | 导出 `SlotCenterMode` |
| `crates/cad-app/src/lib.rs` | 625 | 导出 `SlotCenterMode` |
| `crates/cad-ui-core/src/session/annot_arguments.rs` | 503 | 新语法解析 + `centermark.argument` 拒绝 |
| `crates/cad-ui-core/i18n/en.json` / `zh-CN.json` | 11127 keys | 仅更新 `draw.kind.centermark.hint` 值；键数不变 |
| `apps/desktop-ui/src/commands/argument-shared-grammar.ts` | 764 | `isCentermarkArgument` 接受 `SLOT CENTER|ENDS [ARM …|<factor>x]` |
| `crates/cad-app/src/tests/drawing/centermark_slot.rs` | 934 | 新测试 9 项 |
| `crates/cad-app/src/tests/drawing/mod.rs` | +1 | 注册 `centermark_slot` |
| `crates/cad-ui-core/src/session/tests/tests_commands/annot_arguments.rs` | 396 | 旧构造补 `slot: None`；新增 SLOT 解析用例 |
| `apps/desktop-ui/test/argument-shared.test.ts` | 333 | CENTERMARK accepted/refused 新增 SLOT 用例 |
| `AGENTS.md` | — | CENTERMARK 段补 SLOT 规则/错误/旧行为不变 |

## 测试矩阵（`centermark_slot.rs` 9 项）

1. `slot_ends_in_model_writes_four_lines_on_the_active_layer_and_undoes_once`：`SLOT` 生成 4 实体 → 乱序选择 → 模型 `ENDS` 4 条 LINE、active layer 3、默认 10%r、层/空间/诊断/一步 undo。
2. `slot_center_and_arm_options_follow_the_slot_radius`：斜向直槽 `CENTER` 中点单十字、默认/`ARM` 绝对值/`<factor>x` 臂长、非法臂长 `centermark.invalid_arm` 零写入。
3. `slot_marks_on_a_sheet_write_paper_lines_with_layer_zero_order_805_and_z_zero`：纸面 `ENDS`/`CENTER`，layer0/Paper/draw_order805/z0、诊断、一步事务/两步 undo。
4. `slot_marks_on_projected_copy_geometry_write_paper_and_leave_copies_untouched`：`MAKEDRAWING`+`DRAWVIEW BOTTOM` 副本 `ENDS`/`CENTER` 映射纸面、副本不动、纸面规则/诊断。
5. `slot_mode_refuses_front_copy_geometry_without_writing`：`DRAWVIEW FRONT` 投影（弧退化为线）按 `centermark.slot_selection` 零写入。
6. `slot_mode_refuses_a_hidden_copy_layer_with_the_existing_paper_space_gate`：隐藏副本层保持 `centermark.paper_space` 零写入。
7. `slot_mode_refuses_every_non_straight_slot_selection_without_writing`：数量 3、4 LINE、4 CIRCLE、半径不等、非半圆、法向非 Z、线不平行、长度不匹配、中心重合、z 不同、端点不匹配。
8. `slot_mode_keeps_the_paper_space_gate_for_a_cross_space_selection`：纸面槽 4 实体 + 模型 LINE 混选 → `centermark.paper_space`（点名 entity 99）零写入。
9. `old_centermark_keeps_circle_semantics_and_never_auto_detects_a_slot`：旧裸 `CENTERMARK` 多 CIRCLE/默认臂长/诊断；无 `SLOT` 对 4 个槽实体按旧 `centermark.unsupported` 零写入。

## 旧测试同步（逐个旧→新）

- 仅字段构造同步（行为/断言未改）：
  - `crates/cad-app/src/tests/extended_edit4/p3.rs`：2 处 `CenterMarkCommand { arm: Some(...) }` → 补 `slot: None`。
  - `crates/cad-app/src/tests/extended_edit4/centermark_and_centerline_refuse_bad_options_wit.rs`：1 处补 `slot: None`。
  - `crates/cad-app/src/tests/drawing/paper_center_mark_line.rs`：`arm_payload` 构造补 `slot: None`。
  - `crates/cad-app/src/tests/drawing/paper_center_copy.rs`：`arm_payload` 构造补 `slot: None`。
  - `crates/cad-ui-core/src/session/tests/tests_commands/annot_arguments.rs`：旧两处期望补 `slot: None`，并追加 SLOT 解析/拒绝断言（旧断言逐字保留）。
  - `apps/desktop-ui/test/argument-shared.test.ts`：CENTERMARK accepted/refused 列表追加 SLOT 用例；旧 accepted/refused 项逐字保留。

## 前端/语法

前端 `isCentermarkArgument` 镜像 Rust 解析器接受：
`CENTERMARK SLOT CENTER`、`CENTERMARK SLOT ENDS`、`CENTERMARK SLOT CENTER ARM 5`、`CENTERMARK SLOT ENDS 2x`、`CENTERMARK SLOT CENTER 0.1x`（大小写不敏感）；
拒绝 `SLOT`、`SLOT FOO`、`SLOT CENTER SLOT ENDS`、`SLOT CENTER ARM`、`SLOT CENTER 0`、`SLOT ENDS 0x`、`SLOT CENTER ARM 5 6`。

## 风险点

- 本侧未运行编译，需主控确认 `center_slot.rs` 对 `class_name`/`invalid` 的父模块导入与 `Box<ViewportTransform>` deref coercion 编译通过。
- 槽判定按任务列表执行，不校验 arc 起始角/凸向（`|sweep|=π` 且线端点匹配即可）；`SLOT` 命令生成的实际几何满足。
- 视图副本成功路径依赖复制层几何仍为 2 LINE + 2 ARC（`DRAWVIEW BOTTOM` 等面视图）；`DRAWVIEW FRONT` 侧视退化按 `centermark.slot_selection` 拒绝。
- `docs/compatibility.md`、`docs/mechanical-command-target.md` 由主控更新。

## 主控验证（2026-12-29）

- 主控修复：`centermark_slot.rs` 测试 `slot_entities` 闭包内 `SpaceId` 需 clone（编译错误）；`cad-ui-core` 语法测试 `typed_command_argument("CENTERMARK SLOT")` 实际返回 `Some(("CENTERMARK","SLOT"))`（解析拒绝由后续 annot_argument 处理），断言同步；`cargo fmt --all`。
- 主控验证：`cad-app --lib centermark` 32 passed、`cad-ui-core --lib centermark` 1、`cad-ui-core --lib` 1662 / 1 ignored、`cad-app --lib` 5687 / 3 ignored、10-crate clippy、fmt、`npm test` 6853 / 0 failed、`npm run build` OK、门禁（i18n 11127、file-size 7598、architecture 42、file-naming、command-docs 0 mismatches）全部通过；本轮无截图。
