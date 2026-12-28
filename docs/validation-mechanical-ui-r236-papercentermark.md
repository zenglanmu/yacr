# 机械设计域 UI / 能力复刻第 236 轮（lane `papercentermark`）验证记录（NOT RUN）

本 lane 只编辑文件，**未运行** cargo test/build/check、npm test/build/tsc、任何截图或门禁；全部验证由主控执行。

## 1. 范围

激活纸质图纸（`session.active_space = SpaceId::Paper(layout)`）时，`CENTERMARK` / `CENTERLINE` 在**图纸空间**写静态
`AcDbLine` 标注；模型空间（`SpaceId::Model`）分支行为 / 几何 / 选项 / 错误码 / 诊断消息**逐字不变**。

- 无新命令 ID、无 schema 变更、无 `.ymodel` minor 变更、无插件 / 依赖变更。
- 新错误码：`centermark.paper_space`、`centerline.paper_space`（选中实体不在活动图纸时按名拒绝，零写入）。
  纸面 sheet gate 沿用既有 `drawing.no_sheet` / `drawing.missing_layer` 码（与 `app_drawing_symbols` 纸面标注一致）。
- 纸面 `draw_order` 常量：**805**（`PAPER_CENTER_ORDER`，CENTERMARK 与 CENTERLINE 共用；位于 note leader/border 带
  `790..=795` 之上、note TEXT `800` 之下、符号带 `810` 与 BOM `>= 1000` 之下）；layer 恒为 `LayerId(0)`。

### Rust 文件

- `crates/cad-app/src/app_extended_edit4/paper_center.rs`（**新增，297 行**）：
  - `PAPER_CENTER_ORDER: i64 = 805`。
  - `require_paper_selection(entities, layout, prefix, detail)`：每个选中实体必须 `entity.space == SpaceId::Paper(layout)`，
    否则 `invalid(prefix, "paper_space", "{detail}; entity {id} is not on sheet {layout}")`；不静默忽略错空间实体。
  - `require_paper_sheet(drawing, layout, op)`：`drawing.layout(layout)` 必须存在（`drawing.no_sheet: layout N does not exist`），
    `drawing.layer(LayerId(0))` 必须存在（`drawing.missing_layer: {op} writes on layer 0, which this document does not have`）。
  - `paper_point(p)`：把纸面坐标 z 压平为 0（纸面 `CENTERLINE` 的两条输入直线端点均先压平 z）。
  - `Application::paper_center_mark`：`resolve_direct(..., "centermark", false)` → 空间自检 → 每 CIRCLE/ARC 取 `(center, radius)`
    （与模型分支相同的 `centermark.unsupported` / `centermark.degenerate`）→ arm 默认 `radius * 0.10` 或
    `CenterArm::Absolute(v)` / `Factor(f)`，非有限或 ≤0 为 `centermark.invalid_arm` → 生成两条 LINE，中心 z 一律 0
    （水平 `(cx−arm, cy)`–`(cx+arm, cy)`、竖直 `(cx, cy−arm)`–`(cx, cy+arm)`）→ sheet gate → 一步事务写入 →
    诊断 `centermark.applied`，消息复用 `centermark_applied_message(options.arm)`（与模型分支共用同一函数，逐字相同）。
  - `Application::paper_center_line`：`resolve_direct(..., "centerline", false)` → 空间自检 → 恰两条 LINE
    （`centerline.selection`：`CENTERLINE needs exactly two selected LINEs, got N`）→ 非 LINE/混合
    （`centerline.unsupported`：`CENTERLINE supports exactly two LINEs; mixed or non-LINE selection refused`）→
    `midway_parallel_line`（`centerline.degenerate` / `centerline.not_parallel` / `centerline.no_overlap`）→
    `extend_centerline`（`centerline.degenerate` / `centerline.invalid_option`）→ sheet gate → 一步事务写入 →
    诊断 `centerline.applied`，消息复用 `centerline_applied_message(extension, gap)`（与模型分支逐字相同）。
  - `commit_paper_center_entities`：克隆 `drawing`，`next_transaction_id()`，逐个 `candidate.allocate_entity_id()`；
    `DbEntity { object: DbObject { id: ObjectId(id.0), type_key: "AcDbLine", revision: Revision(0), source_handle: None },
    id, layer: LayerId(0), space: SpaceId::Paper(layout), geometry, draw_order: 805 }`；
    `candidate.apply_drawing_changes_with_blocks_display_layers_and_layouts(label, transaction, &[], entity_changes, &[], &[], &[])`；
    `drawing_patch(entity.id, None, Some(entity))`；`publish_candidate(document_id, candidate, DrawingUndoRecord::entity_only(transaction, label, patches))`；
    返回 `CommandOutcome { objects, changes: Some(Arc::new(change_set)), diagnostics: [], .. }`（诊断由调用方 push）。
    与 `app_drawing_symbols::commit_symbol_entities` 相同的纸面写入模式；一步事务 / 一步撤销。
- `crates/cad-app/src/app_extended_edit4/insert_similarity_tolerance.rs`（334 → **350 行**）：
  - 新增 `pub(crate) fn centermark_applied_message(Option<CenterArm>) -> String` 与
    `pub(crate) fn centerline_applied_message(f64, f64) -> String`；模型分支改为调用这两个函数
    （字符串字面量逐字迁移，输出不变）。
  - `center_mark`：payload 解析、文档获取之后，`if let SpaceId::Paper(layout) = session.active_space { return
    self.paper_center_mark(session, command, layout, &drawing, options); }`；模型分支仍在
    `resolve_direct(..., "centermark", true)` 之后按原样执行。
  - `center_line`：`extension`/`gap` 的 finite/≥0 校验（`centerline.invalid_option`）之后、文档获取与分支之后同样早返回
    `paper_center_line`；模型分支仍走 `resolve_direct(..., "centerline", true)` 原逻辑。
  - 模型分支改动仅限诊断消息改为调用上述 helper；其余代码逐字未动。
- `crates/cad-app/src/app_extended_edit4.rs`（54 → **58 行**）：`mod paper_center;`，re-export
  `centermark_applied_message` / `centerline_applied_message`；模块文档补纸面分支说明。
- `crates/cad-app/src/tests/drawing/paper_center_mark_line.rs`（**新增，709 行**）：纸面 / 模型回归测试矩阵，见 §3。
- `crates/cad-app/src/tests/drawing/mod.rs`（676 → **677 行**）：`mod paper_center_mark_line;`。

### 前端

- `apps/desktop-ui/src/domains/mechanical/ribbon.ts`（519 → **521 行**）：`DRAWING_ANNOTATE` 面板在 `model_items` 之后、
  `drawing_symbols` 之前新增两行（无 hintKey，图标均为 `icons.tsx` 现有合法图标）：
  - `{ id: 'mechanical.center_mark', labelKey: 'drawing.item.center_mark', icon: 'circle', command: 'CENTERMARK' }`
  - `{ id: 'mechanical.center_line', labelKey: 'drawing.item.center_line', icon: 'line', command: 'CENTERLINE' }`
- i18n 两目录各 +2 键（11093 → **11095**）：
  - `drawing.item.center_mark`（zh `中心标记` / en `Center Mark`）
  - `drawing.item.center_line`（zh `中心线` / en `Centerline`）
  - 更新过时提示文案（键名不变，非 `draw.kind` label，不影响 `HINT_COUNT=752` / `LABEL_COUNT=933` / label digest）：
    - `draw.kind.centermark.hint`：默认 10% 半径、`CENTERMARK ARM <distance>` / `CENTERMARK <factor>x` 覆盖、模型空间与图纸空间均可、静态不关联更新。
    - `draw.kind.centerline.hint`：两条平行线、覆盖投影重叠、`EXTENSION <distance>` / `GAP <distance>`、模型空间与图纸空间均可、无关联更新。
- `AGENTS.md` 工程图能力段（`DRAWSMARTDIM` 与 `DRAWBOM` 之间）新增 `CENTERMARK`/`CENTERLINE` 纸面分支句：
  layer 0、draw_order 805、z=0、一步事务/撤销、错空间按名拒绝（`centermark.paper_space`/`centerline.paper_space`）、静态不关联更新。

## 2. 旧测试同步（旧 → 新）

| 文件 | 旧 | 新 |
|---|---|---|
| `apps/desktop-ui/test/mechanical-help-center.test.ts` | `expected.length, 166` / `MECHANICAL_HELP_ENTRIES.length, 166`（2 处）；`candidates.length, 131`；隐藏候选 `122` | `168`（2 处）/ `133` / `124`；测试名同步（同一行替换，行数仍 989）；`explicit=35`、`backed=9`、`visible=44` 不变（新两行无 hintKey，其 `drawing.item.center_mark.hint` / `drawing.item.center_line.hint` 不在目录中，仍隐藏） |
| `apps/desktop-ui/test/mechanical-help-simplified.test.ts` | `rows.length, 166` / `MECHANICAL_HELP_ENTRIES.length, 166`；`candidates.length, 131`；隐藏候选 `122` | `168`（2 处）/ `133` / `124`（`explicit=35`、`backed=9`、`visible=44` 不变） |
| `apps/desktop-ui/test/mechanical-simplified-commandmanager.test.ts` | `MECHANICAL_HELP_ENTRIES.length, 166` | `168` |
| `apps/desktop-ui/test/pending-copy.test.ts` | `TOTAL_KEYS = 11093`；测试名 `11093-key` | `TOTAL_KEYS = 11095`；测试名 `11095-key` |
| `apps/desktop-ui/test/detail-ellipse-panel.test.ts` | 测试名 `11093-key`；两处 `Object.keys.length, 11093` | `11095-key` / 两处 `11095` |
| `apps/desktop-ui/test/detail-scale.test.ts` | 测试名 `11093-key`；两处 `Object.keys.length, 11093` | `11095-key` / 两处 `11095` |
| `apps/desktop-ui/test/revision-table-export.test.ts` | 两处 `Object.keys.length, 11093` | 两处 `11095` |
| `apps/desktop-ui/test/table-list-exports.test.ts` | 两处 `Object.keys.length, 11093` | 两处 `11095` |

不动（核对无逐字旧 hint 断言 / 模型行为测试）：`crates/cad-app/src/tests/extended_edit4/p3.rs`（模型空间 CENTERMARK/CENTERLINE
几何、选项、拒绝）、`centermark_and_centerline_refuse_bad_options_wit.rs`、`every_wave4_write_is_refused_in_viewer_mode_with.rs`；
`crates/cad-ui-core/src/session/tests/tests_commands/annot_arguments.rs`；`apps/desktop-ui/test/extended-wave4.test.ts`、
`argument-shared.test.ts`、`catalog-view-file.ts`（CENTERMARK/CENTERLINE 已在 draw 组，无新 catalog 行）；
`ui-copy-clean-batch10.test.ts`（`draw.kind.*.hint` 计数 752 与 label digest 不变；新 hint 文案不含其 DEV_COPY/DEV_COPY_EN 词）。

## 3. 新测试矩阵（`crates/cad-app/src/tests/drawing/paper_center_mark_line.rs`，709 行）

纸张夹具：`DrawingDatabaseBuilder` 写入 layer 0、LayoutId(1)/LayoutId(2) 两张图纸；`app_from_builder` 后
`session.active_space = SpaceId::Paper(LayoutId(1))`；选中通过 `SelectionSet::from_refs`，命令为
`CommandId::Extended(ExtendedCommandId::CenterMark/CenterLine)`。

| 测试 | 覆盖 |
|---|---|
| `paper_centermark_default_arm_writes_two_crossing_paper_lines_and_undoes_once` | 纸面圆 (50,100) r=10 默认：2 个 `AcDbLine`、layer 0、Paper(1)、draw_order 805、z=0、水平 (49..51,y=100) / 竖直 (x=50,99..101)、revision+1、undo_depth 1、诊断 `centermark.applied` + 默认消息逐字；undo 一次移除两条 |
| `paper_centermark_accepts_a_paper_arc_at_its_center_and_radius` | 纸面 ARC 同圆（center/radius 取 ARC 字段）→ 同样两条 LINE / 消息 |
| `paper_centermark_arm_options_match_the_model_branch` | `CenterMarkCommand { arm: Absolute(5) }` → ±5 + 消息 `arm length 5 drawing units`；`Factor(0.5)` → ±5 + 消息 `0.5 x the source radius`；均纸面/805 |
| `paper_centermark_refuses_invalid_arms_without_writing` | Absolute 0 / -1 / NaN / ∞、Factor 0 / -0.5 / NaN / ∞ → `centermark.invalid_arm`，revision/undo/count 不变 |
| `paper_centermark_refuses_a_model_or_other_sheet_selection_by_name` | 混合纸面+模型、仅模型圆、另一张纸面圆 → `centermark.paper_space` 并点名 `entity N is not on sheet 1`；CENTERMARK 收到 Line payload → `centermark.payload`；零写入 |
| `paper_centerline_creates_one_midway_paper_line_spanning_the_overlap` | 纸面 y=90 (0..100) 与 y=110 (20..120) → 1 个纸面 LINE (20,100)–(100,100)，layer 0、Paper(1)、805、`AcDbLine`、revision+1、undo_depth 1、`centerline.applied` 消息 `extension 0 and gap 0`；undo 一次移除 |
| `paper_centerline_extension_and_gap_options_match_the_model_branch` | `Extension 5 / Gap 2` → (17,100)–(103,100) + 消息 `extension 5 and gap 2`；extension -1 / gap NaN / extension ∞ → `centerline.invalid_option` 零写入 |
| `paper_centerline_refuses_bad_selections_and_wrong_spaces_by_name` | 1 条 LINE / 3 条 LINE → `centerline.selection`；LINE+CIRCLE 混合 → `centerline.unsupported`；非平行 → `centerline.not_parallel`；纸面+模型 / 两模型 / 另一张纸面 → `centerline.paper_space` 点名实体；无重叠 → `centerline.no_overlap`；零长 → `centerline.degenerate`；revision/undo/count 不变 |
| `paper_center_commands_require_layer_zero_on_the_sheet` | 无 layer 0 的图纸（有 layer 1）选纸面圆/两纸面线 → `drawing.missing_layer`（消息含 `CENTERMARK/CENTERLINE writes on layer 0`），零写入 |
| `center_mark_and_center_line_keep_the_model_space_branch_unchanged` | `active_space = Model`：模型圆 (5,5,z=2) r=10 → 2 条**模型空间** LINE（z=2 保留）、默认消息逐字；两条模型线 → 模型 LINE (2,2,0)–(8,2,0)；证明模型分支不变 |

## 4. 主控验证命令（本 lane NOT RUN）

```bash
cargo test -p cad-app --lib centermark
cargo test -p cad-app --lib centerline
cargo test -p cad-app --lib paper_center
cargo check -p cad-app -p cad-ui-core --all-targets --locked
cargo clippy --workspace --exclude app-android --exclude app-web --all-targets --locked -- -D warnings
cargo fmt --all -- --check
(cd apps/desktop-ui && npm test && npm run build)
python3 scripts/check-architecture.py
python3 scripts/check-fixture-manifest.py
python3 scripts/check-file-size.py
python3 scripts/check-file-naming.py && python3 scripts/test-check-file-naming.py
python3 scripts/check-command-docs.py && python3 scripts/test-check-command-docs.py
python3 scripts/check-i18n.py
```

## 5. 风险点

- 本 lane 未编译/未跑测试：`paper_center.rs` 对 `resolve_direct` / `midway_parallel_line` / `extend_centerline` /
  `publish_candidate` / `DrawingUndoRecord::entity_only` 的调用签名由源码核对，仍需 `cargo check -p cad-app --all-targets` 确认。
- `require_paper_sheet` 在规划之后、提交之前执行：若同时缺 layer 0 且选择本身有 unsupported/degenerate 实体，先报实体错误
  （与模型分支 `commit_new_entities` 的 layer 校验时机一致）。
- 前端 help-center/simplified 计数（166→168、131→133、122→124）依赖「新两行无 hintKey 且 `drawing.item.center_*.hint` 不在目录」；
  若主控后续给按钮加 hintKey，需要再同步这些常量。
- 纸面 `CENTERLINE` 输入端点强制压平 z=0；若纸面实体带非零 z，平行/重叠判定按 XY 投影（纸面几何为二维）。
- 新错误码 `centermark.paper_space` / `centerline.paper_space` 未新增 i18n 文案（错误码为 Rust 诊断字符串，非 UI 目录键）。

## 主控验证修正（2026-12-28）

- `cargo fmt --all` 格式化 `paper_center.rs` / `paper_center_mark_line.rs`。
- 原 `paper_center_commands_require_layer_zero_on_the_sheet` 测试夹具用 builder 构造无 layer 0 的文档，`DrawingDatabaseBuilder::finish()` 的导入校验（`entity ... references missing layer LayerId(0)`）在夹具构建时即 panic——**有效文档不可能缺 layer 0**，`drawing.missing_layer` 分支为防御性不可达门。已移除该测试与 `sheet_without_layer_zero` 夹具（`drawing.missing_layer` 代码仍在，仿 symbols/note 风格）；其余 9 项纸面测试通过。测试文件 709→约 650 行。
- 其余主控验证：`cargo check -p cad-app -p cad-ui-core --all-targets --locked` 通过；`cad-app --lib centermark` 18、`--lib centerline` 18、`--lib paper_center` 9；`cad-app --lib` 5394 / 3 ignored；`cad-ui-core --lib` 1611 / 1 ignored；10-crate clippy、fmt、`npm test` 6758、`npm run build`、门禁（i18n 11095、file-size 7484）通过。
