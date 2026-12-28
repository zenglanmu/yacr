# 机械设计域能力复刻第 273 轮 lane 记录（`sectionletter`，2026-12-28）

分支 `solidworks/r273-sectionletter`（基于 main `c6d7176c7`，含前 272 轮全部工作）。
本文件是子智能体 lane 记录；**本轮 lane 未运行任何 cargo test / cargo build / cargo check /
clippy / npm test / npm run build / tsc / 门禁 / 截图命令，所有验证均为 NOT RUN**，
由主控在工作树运行后回填结果。（实现编辑时仅用 `rustfmt --edition 2021 --check` 确认
被改动/新增的三个 Rust 文件格式一致。）

## 1. 目标与实现

同一文档内多次 `SECTIONVIEW` 时，剖视图标签字母按**整份文档**已有的 `SECTION_*` 图层数递增：
第一张剖视（0 个已有 `SECTION_` 图层）仍为 `SECTION A-A` / 父视图切切线两端标记 `A`；
同一文档第二张 sheet 的新剖视（1 个已有 `SECTION_` 图层）为 `SECTION B-B` / 标记 `B`；
不同 sheet 不重置；26 个字母 A-Z 用尽后新剖视按 `drawing.section_letter` 拒绝且零写入。

无新命令 ID / schema / `.ymodel` minor / i18n / 前端 / 插件 / 依赖；
不触碰 `max_entry_bytes.rs`、`mechanical-help-center.test.ts`、`drawtitle_argument.rs`、
`balloon_shape.rs`、`paper_center_copy.rs` 等边缘文件；
`docs/compatibility.md` 与 `docs/mechanical-command-target.md` 由主控写。

### 1.1 字母规则与统计方式

- `crates/cad-app/src/app_drawing_section.rs` 新增私有 helper
  `next_section_letter(drawing: &DrawingDatabase) -> CadResult<char>`：
  遍历 `drawing.layers()`，取名称（ASCII 大小写不敏感）以 `SECTION_` 开头的**全部**图层
  （所有 layout 的 `SECTION_<id>` 副本层；`CUTMARK_`/`VIEW_`/`DETAIL_` 不匹配），
  不按 sheet 可见性过滤——每个剖视一个 `SECTION_` 层，旧档/其他 sheet 的 section 层也计。
  数量 `n`：`n == 0` → `'A'`，`n == 1` → `'B'`，即 `'A' + n`（`n` 0..=25）；
  `n > 25`（已有 26 个字母）时报 `drawing.section_letter` 具名错误
  （`this document already has 26 section labels; the section letter limit is A-Z`），
  且在任何候选/层/实体写入前返回，零写入。
- 调用位置在既有本 sheet `has_section` → `drawing.section_exists` 与
  `layout.viewports.len() > 2` → `drawing.section_limit` 检查之后、body 收集与
  `candidate` 克隆之前。因此同 sheet 第二次剖视仍按旧 `drawing.section_exists` 拒绝
  （优先于字母错误），3 个及以上 viewport 的 sheet 仍按旧 `drawing.section_limit` 拒绝；
  每张图纸最多一个剖视的规则不变。
- 标签文本：`section_label = format!("SECTION {letter}-{letter}")`（结论标签
  `SECTION A-A`、`SECTION B-B` … `SECTION Z-Z`）；父视图 `CUTMARK_<id>` 层上的两端标签
  `marker_label = letter.to_string()`（`A`、`B` …），两者用同一 `letter`。
- 诊断：`drawing.section_created` 文案中 `two A labels` 改为 `two {letter} labels`。
  第一张剖视（letter=`A`）的诊断逐字不变（`two A labels`）；同一文档后续 sheet 的剖视
  诊断旧事实为 `... two A labels ...` → 新事实为 `... two B labels ...`（依字母而定）。
  诊断码 `drawing.section_created` / `drawing.section_hatch_truncated` 不变。
- 第一个 section 的几何/布局/层 id/层名/draw_order/视口冻结/undo/事务/诊断逐字不变
  （`SECTION A-A`、`A` 标记坐标与 order 6110/6111）；其余规则（body 单实体、miss、
  剖视带布局、`SCALE`/`VIEWSCALE`/`ANGLE`、冻结传播、`.ymodel` 持久化）不变。
- 模块文档与 `CUT_LABEL_OFFSET` 注释同步说明字母规则（`SECTION B-B`、`drawing.section_letter`）。

### 1.2 文件与行数

| 文件 | 行数 | 说明 |
|---|---|---|
| `crates/cad-app/src/app_drawing_section.rs` | 897 → **926** | 新增 `next_section_letter`、`let letter = next_section_letter(&drawing)?;`、`section_label`/`marker_label` 动态标签、诊断 `two {letter} labels`；模块文档与注释更新 |
| `crates/cad-app/src/tests/drawing/section_letters.rs`（新） | **446** | 新测试矩阵（见 §1.3） |
| `crates/cad-app/src/tests/drawing/mod.rs` | 744 → **746** | 注册 `mod section_letters;`（按字母顺序位于 `section_hatch_cap` 与 `section_view_scale` 之间，含 1 行说明注释） |
| `AGENTS.md` | 589 | SECTIONVIEW 句补字母规则（按整份文档 `SECTION_` 层数递增、首张 A 不变、后续 sheet B、不重置、26 字母用尽 `drawing.section_letter`、每 sheet 最多一个剖视保持） |

所有文件 ≤1000 行；新测试文件 ≤1000；文件名不含 `part<数字>`。

### 1.3 新测试矩阵（`crates/cad-app/src/tests/drawing/section_letters.rs`）

fixture 与 `section.rs` 同款：4 条模型 LINE 外框 100×60 + 一个 100×60×40 的 display-only
box body，`MAKEDRAWING` 后对 `[0,30]→[100,30]` 执行 `SECTIONVIEW`。

| 测试 | 覆盖 |
|---|---|
| `first_section_on_the_first_sheet_keeps_section_a_a_and_marker_a` | MAKEDRAWING + 首个剖视：`drawing.section_created`；诊断含 `two A labels`；1 个 `SECTION_` 层；Sheet1 标签 `SECTION A-A`；CUTMARK 两端标签 `("A",6110)`/`("A",6111)`（旧路径回归） |
| `a_section_on_a_second_sheet_gets_section_b_b_and_marker_b` | Sheet1 剖视 A 后 `NEWSHEET` → Sheet2 首次剖视：成功，诊断含 `two B labels`；文档 2 个 `SECTION_` 层 / 2 个 `CUTMARK_` 层；Sheet1 标签仍 `SECTION A-A`、标记 `A`/`A`；Sheet2 标签 `SECTION B-B`、标记 `B`/`B`（6110/6111）；两 sheet 各 2 个 viewport；各 sheet 的两个 viewport 都冻结对方 sheet 的 `SECTION_` 层 |
| `undo_of_a_second_sheet_section_frees_the_letter_b_again` | 两 sheet 各一个剖视后 `Undo`：只剩 1 个 `SECTION_` 层 / 1 个 `CUTMARK_` 层；Sheet2 回到 1 个 viewport；Sheet1 仍 `SECTION A-A`；Sheet2 无 B 标签/无 CUTMARK 文字；再在 Sheet2 剖视重新得到 `SECTION B-B` 与 `two B labels`（字母按当前文档层数重算） |
| `letters_advance_to_z_document_wide_and_the_27th_section_is_refused_without_writes` | `MAKEDRAWING` + 25 次 `NEWSHEET` 共 26 张 sheet 依次剖视：第 i 张 sheet 标签 `SECTION <L>-<L>` 且诊断 `two <L> labels`（A…Z），`SECTION_` 层数逐次 1→26；第 27 张 sheet 剖视按 `drawing.section_letter` 拒绝（含精确文案），revision / 实体数 / 层数均不变、仍 26 个 `SECTION_` 层、第 27 张 sheet 仍 1 个 viewport、无新标签/标记 |
| `a_second_section_on_one_sheet_still_reports_section_exists_not_the_letter_limit` | 同 sheet 第二次剖视仍 `drawing.section_exists`（不是 `drawing.section_letter`），revision 与层数不变 |
| `a_three_view_sheet_still_reports_section_limit` | `DRAWVIEW STANDARD` 三 viewport sheet 上剖视仍 `drawing.section_limit` 且消息逐字不变 |

### 1.4 旧测试同步

**无（旧→新映射为“无”）；未删/未放宽任何旧测试。** 静态核对：

- 全仓 grep `SECTION A-A`：既有断言的 `section.rs`、`section_beside_view.rs`、
  `section_hatch_angle.rs`、`section_hatch_cap.rs`、`section_hatch_scale.rs`、
  `section_view_scale.rs`、`sheet_view_region.rs` 全部是单 sheet 首个剖视，仍为 A-A，逐字不变；
  `section_hatch_cap.rs` 的精确诊断断言 `two A labels` 因首剖视诊断逐字不变而保持通过。
- 既有跨 sheet 剖视测试也不含标签断言：`section.rs`
  `sectionview_extends_the_cut_line_within_bounds_and_new_sheets_hide_the_marker`
  只断言新 sheet 冻结 mark 层与 fit scale；`multisheet.rs::section_and_detail_layers_stay_on_their_own_sheet`
  只断言层 id/层名/可见性/冻结；`view_source_filter.rs` 仅在 sheet1 剖视、sheet2 另做
  `DRAWVIEW`，不断言 sheet2 剖视标签。故无旧测试需改。

### 1.5 静态核对

- `next_section_letter` 在 `candidate = drawing` 移动/克隆前调用，`count > 25` 分支早于
  任何实体/层/布局写入，错误路径零写入；`has_section` 与 `section_limit` 检查顺序保持
  不变且位于字母检查之前。
- `b'A' + count as u8` 仅在 `count <= 25` 时执行，无 `char` 溢出。
- `DrawingDatabase` 已在文件顶部 `cad_db` 导入列表中；`letter` 为 `char`（Copy），
  `section_label`/`marker_label` 为 `String`，经 `&str` 参数传入既有 `label()`。
- `rustfmt --edition 2021 --check` 对 `app_drawing_section.rs`、
  `tests/drawing/section_letters.rs`、`tests/drawing/mod.rs` 通过。
- 新测试使用的 helper（`DrawingDatabaseBuilder`/`app_from_builder`/`Mesh`/`Body3d` 等）
  与同级 `section.rs` 完全同款，经 `use super::*;` 获取。

## 2. 验证状态（NOT RUN）

本轮 lane **未运行**以下任何命令（主控验证）：

```text
cargo test -p cad-app --lib section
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

- 未运行 rustc/clippy：`{letter}` 内联捕获（`char`）、`&String`→`&str` 强制转换、
  测试中 `Vec<(String, i64)>` 的 `vec![("A".into(), 6110), ...]` 类型推断，以及 26 张
  sheet 循环里 `format!("Sheet{}", index + 1)` 与 `layout_by_name` 的名称匹配，均按同
  crate 现有代码手工核对，仍由主控 `cargo check` / `cargo test -p cad-app --lib section` 确认。
- 字母按文档全部 `SECTION_` 图层数计数（含用户自建的 `SECTION_` 前缀图层、被删除 sheet
  遗留的冻结层）；层名即事实来源，属设计选择。
- 旧文档中若存在非剖视用途的 `SECTION_*` 图层会推进字母（但旧行为下这类层已会触发该
  sheet 的 `drawing.section_exists`）；同一文档所有 sheet 共享字母序列是本轮规格。
- 第 27 个剖视的优先级：若 sheet 同时满足“3+ viewport”或“本 sheet 已有剖视”，旧的
  `drawing.section_limit` / `drawing.section_exists` 先返回；仅在本 sheet 可剖视时才报
  `drawing.section_letter`（零写入）。
- `docs/compatibility.md` / `docs/mechanical-command-target.md` 由主控同步；历史轮次文档不追改。

## 主控验证修正（2026-12-29）

- 主控修复新测试编译错误：`drawnote_justify.rs` `let right: f64 = 35.0 + 1.0;` 显式类型；`section_letters.rs` `current_drawing` 返回 `(*app.workspace.documents[&DocumentId(1)].drawing).clone()`（`Arc<DrawingDatabase>` 解引用克隆）；`cargo fmt --all` 格式化。
- 主控验证：`cad-app --lib drawnote` 29 passed、`cad-app --lib section` 114、`cad-ui-core --lib note` 19、`cad-app --lib` 5556 / 3 ignored、`cad-ui-core --lib` 1641 / 1 ignored、10-crate clippy、fmt、`npm test` 6808 / 0 failed（含 tsc）、`npm run build` OK、门禁（i18n 11120、file-size 7543、architecture 42）通过。
