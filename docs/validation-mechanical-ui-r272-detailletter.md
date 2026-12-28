# 机械设计域能力复刻第 272 轮 lane 记录（`detailletter`，2026-12-28）

分支 `solidworks/r272-detailletter`（基于 main `5200834bf`，含前 271 轮全部工作）。
本文件是子智能体 lane 记录；**本轮 lane 未运行任何 cargo test / cargo build / cargo check /
clippy / npm test / npm run build / tsc / 门禁 / 截图命令，所有验证均为 NOT RUN**，
由主控在工作树运行后回填结果。（实现编辑时仅用 `rustfmt` 格式化被改动的 Rust 文件。）

## 1. 目标与实现

同一张图纸上多次 `DETAILVIEW` 时，detail 标签字母按该 sheet 上已可见（未冻结）的
`DETAIL_<id>` 图层数递增：第一个 detail（0 个已有可见 `DETAIL_` 图层）仍为
`DETAIL A` / 父视图标记 `A`，第二个为 `DETAIL B` / 父视图标记 `B`。

无新命令 ID / schema / `.ymodel` minor / i18n / 前端 / 插件 / 依赖 / 诊断码改动；
不触碰 `max_entry_bytes.rs`、`mechanical-help-center.test.ts`、`drawtitle_argument.rs`、
`balloon_shape.rs`、`paper_center_copy.rs` 等边缘文件；
`docs/compatibility.md` 与 `docs/mechanical-command-target.md` 由主控写。

### 1.1 字母规则与统计方式

- `crates/cad-app/src/app_drawing_detail.rs` 新增私有 helper
  `next_detail_letter(drawing: &DrawingDatabase, layout: &Layout) -> CadResult<char>`：
  遍历 `drawing.layers()`，只取名称（ASCII 大小写不敏感）以 `DETAIL_` 开头的图层
  （`DETAILMARK_` 因前缀为 `DETAILM` 不会匹配；`VIEW_`/`SECTION_`/`CUTMARK_` 也不匹配），
  且该图层在 `layout.viewports` 中至少有一个 viewport 的 `layer_overrides` 不包含它
  （即未冻结 = 在本 sheet 可见），与 `app_drawing_section.rs` 的 `has_section` 判定同款。
  数量 `n`：`n == 0` → `'A'`，`n == 1` → `'B'`，即 `'A' + n`（`n` 0..=25）；
  `n > 25` 时报 `drawing.detail_letter` 具名错误（`this sheet already has 26 detail labels;
  the detail letter limit is A-Z`）且在任何候选写入前返回，零写入。
- 调用位置在既有 `layout.viewports.len() >= 3` → `drawing.detail_limit` 检查之后、
  `add_model_sources` 副本收集之前；因此实际每个 sheet 最多 3 个 viewport（base + 2 个
  detail），第 3 次 `DETAILVIEW` 仍按旧 `drawing.detail_limit` 拒绝，优先于字母耗尽错误。
- detail 标签文本：`format!("DETAIL {letter}")`；父视图 `DETAILMARK_<n>` 上的标签文本：
  `letter.to_string()`；两者都用同一 `letter`。
- 第一个 detail 的路径/几何/布局/字符串输出逐字不变（`DETAIL A`/`A`）；
  诊断码与诊断文案逐字未改（仍为历史 `... and A label ...`），
  因此所有旧测试（含 `detail_poly.rs` 对第二个 rect detail 诊断文案的精确断言）保持原样。
  其余逻辑（边界验证、副本收集、精确/近似曲线、标记几何/锚点、层 id/层名、裁剪、
  `SCALE`、viewport band 布局、undo/事务、冻结传播）不变。

### 1.2 文件与行数

| 文件 | 行数 | 说明 |
|---|---|---|
| `crates/cad-app/src/app_drawing_detail.rs` | 785 → **817** | 新增 `next_detail_letter`、`DrawingDatabase` 导入、`letter`/`detail_label`/`marker_label` 局部变量；两处 `label(...)` 改用动态文本；模块文档说明字母递增 |
| `crates/cad-app/src/tests/drawing/detail_letters.rs`（新） | **309** | 新测试矩阵（见 §1.3） |
| `crates/cad-app/src/tests/drawing/mod.rs` | 743 → **744** | 注册 `mod detail_letters;`（按字母顺序位于 `detail_exact_curves` 与 `detail_poly` 之间） |
| `AGENTS.md` | 586 → **589** | DETAILVIEW 句补字母递增规则（按本 sheet 可见 `DETAIL_` 层数、首个 A 不变、第二 B、最多 26 字母、`drawing.detail_letter`、view 上限仍 3 viewport 即最多 2 个 detail） |

所有文件 ≤1000 行；新测试文件 ≤1000；文件名不含 `part<数字>`。

### 1.3 新测试矩阵（`crates/cad-app/src/tests/drawing/detail_letters.rs`）

fixture 与 `detail.rs` 同款 9 条模型 LINE（外框 100×60、内矩形 70..80×35..45、
横线 y=45），`MAKEDRAWING` 后执行 `DETAILVIEW`。

| 测试 | 覆盖 |
|---|---|
| `first_detail_keeps_detail_a_and_marker_a` | MAKEDRAWING + 首次 `DETAILVIEW`（圆 75,40 r=18）：2 viewports；detail 标签仅 `DETAIL A`、标记标签仅 `A`；1 个 `DETAIL_` 层 / 1 个 `DETAILMARK_` 层；本 sheet 可见 detail 层数 1 |
| `second_detail_on_the_same_sheet_gets_detail_b_and_marker_b` | 同一 sheet 第二次 `DETAILVIEW`（矩形 60,30..90,50，含内矩形与横线模型几何）：3 viewports；detail 标签 `["DETAIL A","DETAIL B"]`、标记标签 `["A","B"]`；首个 `DETAILMARK_` 层仍为 `A`，新 `DETAILMARK_` 层为 `B`；undo 一次恢复 2 viewports、`B` 标签/标记/第二套 `DETAIL_`/`DETAILMARK_` 层移除、`A` 仍在；随后再加 detail 重新使用 `B` |
| `another_sheet_restarts_at_detail_a` | Sheet1 首个 detail 为 `A` 后 `NEWSHEET` 切到 Sheet2（新 sheet 冻结既有 `DETAIL_`/`DETAILMARK_` 层），Sheet2 首次 detail 仍为 `DETAIL A`/`A`、无 `DETAIL B`；Sheet1 仍只有自己的 `A`；两 sheet 各自可见 detail 层数均为 1（按 sheet 计数） |
| `third_detail_is_refused_by_the_three_view_limit_without_writes` | A + B 两个 detail 后第三次 `DETAILVIEW` 按 `drawing.detail_limit` 拒绝；revision、实体数、层数均不变；仍 3 viewports、2 detail 层/2 标记层、标签仍 `A`/`B`、无 `C` |

### 1.4 旧测试同步

全仓 grep 未发现 `DETAIL B` 的既有断言；既有二次 detail 测试（`detail.rs::detailview_refuses_bad_circles_empty_areas_and_a_fourth_view`、
`detail_rect.rs::rect_and_circle_details_coexist_and_the_circle_message_is_unchanged`、
`detail_ellipse.rs::ellipse_detail_takes_a_view_slot_and_keeps_the_shared_three_view_limit`、
`detail_poly.rs::circle_and_rect_details_keep_their_messages_and_share_the_three_view_limit`）
均未断言第二个 detail 的标签/标记文本；`detail_poly.rs` 对第二个 rect detail 的精确诊断文案
仍期望 `... and A label ...`，因诊断文案逐字未改而保持通过。
**旧测试无需同步（旧→新映射为“无”）；未删/未放宽任何旧测试。**

### 1.5 静态核对

- `next_detail_letter` 的 `count > 25` 分支先于候选克隆/写入，错误路径零写入。
- `char` 计算仅在 `count <= 25` 时执行 `b'A' + count as u8`，无溢出。
- `drawing`/`layout` 在调用点均为已克隆的 `DrawingDatabase`/`Layout`；
  `DrawingDatabase` 已加入 `cad_db` 导入列表；`rustfmt --check` 已对改动的三个 Rust 文件通过。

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

以上全部 **NOT RUN**。仅用 `rustfmt --edition 2021` 格式化了被改动/新增的 Rust 文件并
以 `rustfmt --check` 确认三文件格式一致。

## 3. 风险点

- 未运行 rustc/clippy：新 helper 的 `DrawingDatabase` 导入、`contains_key(&layer.id)` 类型、
  `char` 转换与测试文件中的 `super::*` 名称可见性均按同 crate 现有代码手工核对，仍由主控
  `cargo check` / clippy 确认。
- 字母按 `DETAIL_` 前缀图层可见性计数（与 `has_section` 同款）：用户自建的可见
  `DETAIL_` 名称层会参与计数，这是设计选择（层名即事实来源）；`DETAILMARK_` 不会误计。
- 第 2 个 detail 的旧诊断文案仍写 `A label`（为保持旧测试逐字不变），与新增的 `B` 标签文本
  不完全一致；若主控希望诊断同步字母，需要同步 `detail_poly.rs` 的精确诊断断言（旧→新）。
- `docs/compatibility.md` / `docs/mechanical-command-target.md` 主控同步；历史轮次文档不追改。

## 主控验证（2026-12-29）

- 主控验证：`cargo test -p cad-app --lib detail` 117 passed、`cad-app --lib` 5545 / 3 ignored、`cad-ui-core --lib` 1637 / 1 ignored、10-crate clippy、fmt、`npm test` 6801 / 0 failed（含 tsc）、`npm run build` OK、门禁（i18n 11115、file-size 7537、architecture 42）通过。
