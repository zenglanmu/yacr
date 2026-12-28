# 机械设计域能力复刻第 274 轮 lane 记录（`detaildiag`，2026-12-28）

分支 `solidworks/r274-detaildiag`（基于 main `26c212242`）。
本文件是子智能体 lane 记录；**本轮 lane 未运行任何 cargo test / cargo build / cargo check /
clippy / npm test / npm run build / tsc / 门禁 / 截图命令，所有验证均为 NOT RUN**，
由主控在工作树运行后回填结果。（实现编辑时仅用 `rustfmt --edition 2021 --check` 确认
被改动的三个 Rust 文件格式一致。）

## 1. 目标与实现

修正 `DETAILVIEW` 创建诊断（`drawing.detail_created`）中标记行摘要硬编码的 `A label`：
多个局部视图时诊断必须写实际标签字母（第一个 detail 为 `A label`，同一 sheet 第二个
detail 为 `B label`）。行为、几何、标签文本、层名、draw_order、事务/undo 均不变。

无新命令 ID / schema / `.ymodel` minor / i18n / 前端 / 插件 / 依赖；
不触碰边缘文件；`docs/compatibility.md` 与 `docs/mechanical-command-target.md` 由主控写。

### 1.1 诊断文案（旧 → 新）

`crates/cad-app/src/app_drawing_detail.rs` 的 4 个形状分支（RECT / POLY / ELLIPSE / Circle）
中唯一的硬编码标记摘要改为 `{letter} label`（`letter` 是既有 `next_detail_letter` 返回的
`char`）；其余文案、诊断码与对象顺序逐字不变：

| 形状 | 旧 | 新 |
|---|---|---|
| RECT | `... detail marker (N rows: boundary rectangle and A label); ...` | `... detail marker (N rows: boundary rectangle and {letter} label); ...` |
| POLY | `... detail marker (N rows: boundary polygon and A label); ...` | `... detail marker (N rows: boundary polygon and {letter} label); ...` |
| ELLIPSE | `... parent detail marker (N rows: boundary ellipse and A label); ...` | `... parent detail marker (N rows: boundary ellipse and {letter} label); ...` |
| Circle | `... parent detail marker (N rows: boundary circle and A label); ...` | `... parent detail marker (N rows: boundary circle and {letter} label); ...` |

- 第一个 detail：`letter == 'A'`，插值结果与旧文案逐字相同（`A label`），旧测试精确断言保持。
- 同一 sheet 第二个 detail：`letter == 'B'`，同句变为 `B label`。
- 诊断码 `drawing.detail_created`、后续 `drawing.detail_approx` / body 诊断及顺序不变。
- 诊断不含 `DETAIL A`/`DETAIL B` 标签摘要；仅标记行摘要含字母，故无需额外 `DETAIL B` 断言。

### 1.2 文件与行数

| 文件 | 行数 | 说明 |
|---|---|---|
| `crates/cad-app/src/app_drawing_detail.rs` | 817（不变） | 4 处 `A label` → `{letter} label` |
| `crates/cad-app/src/tests/drawing/detail_letters.rs` | 309 → **381** | 新诊断断言（见 §1.4） |
| `crates/cad-app/src/tests/drawing/detail_poly.rs` | 712（不变） | 一次旧→新精确断言同步（见 §1.3） |
| `crates/cad-app/src/tests/drawing/mod.rs` | 747（不变） | 未新增测试文件，无需注册 |
| `AGENTS.md` | 589 → **590** | DETAILVIEW 句补一句诊断按实际字母 |
| `docs/validation-mechanical-ui-r274-detaildiag.md`（新） | 本文件 | NOT RUN 记录 |

所有文件 ≤1000 行；文件名不含 `part<数字>`。

### 1.3 旧测试同步（逐个旧 → 新）

全仓 grep `A label`（Rust tests）与 `drawing_created` 诊断断言逐一核对：

| 文件:测试 | 场景 | 旧 → 新 |
|---|---|---|
| `crates/cad-app/src/tests/drawing/detail_poly.rs::circle_and_rect_details_keep_their_messages_and_share_the_three_view_limit` | 先 circle detail（A）再 rect detail（B），断言第二个（RECT）诊断精确文案 | `... parent detail marker ({} rows: boundary rectangle and A label); rotated or ...` → `... parent detail marker ({} rows: boundary rectangle and B label); rotated or ...`（仅 `A`→`B`，其余逐字不变） |

保持不变的旧断言（均为单个/首个 detail，`letter == 'A'`，逐字同旧）：

- `detail_poly.rs:310/362/495/666`（首个 circle/poly/circle 诊断含 `A label`）。
- `detail_rect.rs:310/555`（首个 rect / circle 诊断含 `A label`）。
- `detail_curves.rs:435`（首个 circle 诊断含 `(2 rows: boundary circle and A label)`）。
- `detail_ellipse.rs:422`（首个 ellipse 诊断含 `boundary ellipse and A label`）。
- `detail_letters.rs` 既有 `DETAIL A`/`A` 标签断言（单个/首个 detail）不变。
- `detail_letters.rs::second_detail_on_the_same_sheet_gets_detail_b_and_marker_b` / `third_detail_is_refused_by_the_three_view_limit_without_writes` 的标签断言仍为 `DETAIL A`+`DETAIL B` / `A`+`B`（标签行为未改）。
- 其它 `A label` 命中（`detail.rs`、`detail_scale.rs`、`detail_body_edges.rs`、`detail_projection*` 等）均为注释/测试名/实体行数说明或首个 detail 文案，不涉及诊断文案。
- 集成测试 `crates/cad-app/tests/drawing_detail_view.rs:292/628/739` 是 `mark_rows.len()` 注释，与诊断无关。

### 1.4 新/扩展测试矩阵（`crates/cad-app/src/tests/drawing/detail_letters.rs`）

| 测试 | 新增断言 |
|---|---|
| `first_detail_keeps_detail_a_and_marker_a` | 首个 detail outcome：`diagnostics[0].code == "drawing.detail_created"`；消息含 `boundary circle and A label`；不含 `B label` |
| `second_detail_on_the_same_sheet_gets_detail_b_and_marker_b` | 第一个 detail：`drawing.detail_created` 且消息含 `boundary circle and A label`；第二个（rect）detail：`drawing.detail_created`、消息含 `boundary rectangle and B label`、不含 `A label`；undo 后重建的 replacement detail 同样含 `boundary rectangle and B label` 且不含 `A label` |
| `another_sheet_restarts_at_detail_a` | 第一张 sheet 的 detail 诊断含 `boundary circle and A label`；`NEWSHEET` 后第二张 sheet 的 first detail 诊断也含 `boundary circle and A label` 且不含 `B label` |
| `third_detail_is_refused_by_the_three_view_limit_without_writes` | 不变（不涉及诊断） |

测试总数不变（新增断言，不新增测试函数/文件）；undo 路径仅追加诊断断言，行为未改。

### 1.5 静态核对

- `letter` 在 `format!` 之前由 `next_detail_letter(&drawing, &layout)?` 得到（`char`，Copy），
  只用于标签与诊断文本；首 detail `'A'` 时四形状诊断字符串与旧版逐字相同。
- 诊断格式串仅替换 `A`→`{letter}`，未增删任何空格/标点/`\` 续行内容（`\` 后续行首缩进被
  忽略，渲染结果不变）。
- `rustfmt --edition 2021 --check` 对 `app_drawing_detail.rs`、`detail_letters.rs`、
  `detail_poly.rs` 通过。
- `detail_poly.rs` 第二个 detail 的精确期望按新事实改 `B label`，未放宽为 `contains`。

## 2. 验证状态（NOT RUN）

本轮 lane **未运行**以下任何命令（主控验证）：

```text
cargo test -p cad-app --lib detail
cargo check -p cad-app --all-targets --locked
cargo clippy -p cad-domain -p cad-db -p cad-store-zip -p cad-app -p cad-ui-core -p cad-host -p cad-constraint -p cad-connector-acadrust -p cad-kernel-solidcore -p cad-cli-tools --all-targets --locked -- -D warnings
cargo fmt --all -- --check
python3 scripts/check-file-size.py
python3 scripts/check-file-naming.py
python3 scripts/check-command-docs.py
python3 scripts/check-architecture.py
```

以上全部 **NOT RUN**。

## 3. 风险点

- 未运行 `cargo test`/`cargo check`：`{letter}` 内联捕获（`char` 实现 `Display`）与新增测试
  断言类型按现有同 crate 代码手工核对，仍由主控验证命令确认。
- 仅同一 sheet 的第二个 detail 得到 `B label`；`next_detail_letter` 按可见 `DETAIL_` 层数
  计数（既有 r272 规则），跨 sheet 重新从 `A` 开始，诊断跟随同一 `letter`。
- `detail_poly.rs` 该测试是唯一需要旧→新同步的旧断言；若后续其它旧测试在隐藏处二次创建
  detail 且精确断言诊断，需按同样规则改为实际字母。
- `docs/compatibility.md` / `docs/mechanical-command-target.md` 由主控同步；历史轮次文档不追改。

## 主控验证修正（2026-12-29）

- 主控修复新测试编译：`drawnote_justify.rs` helper 的 `padding: None` → `padding: Option<f64>`、`DrawNoteInput` 补 `padding` 字段、7 个 `justify_note` 调用补第 11 个参数 `None`；`note.rs` payload 不匹配文案断言补 `justify, padding`；clippy `manual_range_contains`（`app_drawing_note.rs` 与 `drawnote_argument.rs` 的 padding 范围检查改 `(0.0..=1000.0).contains(&value)`）；`cargo fmt --all`。
- 主控验证：`cad-app --lib drawnote` 37 passed、`cad-app --lib detail` 117、`cad-ui-core --lib note` 23、`cad-app --lib` 5564 / 3 ignored、`cad-ui-core --lib` 1645 / 1 ignored、10-crate clippy、fmt、`npm test` 6815 / 0 failed（含 tsc）、`npm run build` OK、门禁（i18n 11121、file-size 7546、architecture 42）通过。
