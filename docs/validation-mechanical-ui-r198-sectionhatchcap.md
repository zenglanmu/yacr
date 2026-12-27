# 验证记录：机械设计域第 198 轮 — `SECTIONVIEW` 剖面线上限诊断（lane `sectionhatchcap`）

分支：`solidworks/r198-sectionhatchcap`（工作树
`/home/zenglanmu/sources/rust/yacr-worktrees/r198-sectionhatchcap`，基于 main `2bc34fca8`，
含第 197 轮全部工作）。

**本 lane 的 `cargo test`、`cargo check`、`cargo build`、`cargo clippy`、`cargo fmt --all -- --check`、
`npm test`、`npm run build`、门禁脚本与截图全部 NOT RUN**：只编辑了文件，所有验证由主控统一运行。
运行事实全部 **NOT VERIFIED**。

无 schema/minor、无新命令 ID、无插件/依赖，无 i18n 变化。新增 1 个诊断码
`drawing.section_hatch_truncated`（Rust 诊断英文）。

## 1. 本 lane 文件

| 文件 | 内容 |
|---|---|
| `crates/cad-app/src/app_drawing_section.rs`（751 → 797 行） | 新增私有 `struct SectionGeometry { entities: Vec<DbEntity>, truncated: bool }`；`section_geometry` 返回 `SectionGeometry`，两个循环改写为 `loop`：先判 `segments.len() >= HATCH_CAP + 4`，达到时 `truncated = c <= y1 - x0`（默认 45°/scale 1 历史分支）或 `truncated = offset <= offset_high`（任意角/缩放分支）后 `break`，否则再判 `c > y1 - x0` / `offset > offset_high` 自然结束（`truncated=false`）；push 顺序、几何坐标、clip 过滤与步长完全不变。`section_view` 解构 `{ mut entities, truncated }`；`drawing.section_created` 诊断文案逐字保持（含截断时的 `section_rows` 行数 = 4 轮廓 + 40 剖面线 + 1 标签）；`truncated` 为真时在其后追加第二条诊断 `drawing.section_hatch_truncated`。模块文档更新（不再写“silently truncated past the cap”，写明截断诊断码与顺序）；`section_geometry` 文档说明 `truncated` 精确判定条件。 |
| `crates/cad-app/src/tests/drawing/section_hatch_cap.rs`（新增 413 行，3 个 `#[test]`） | 复制 `section_hatch_scale.rs` 最小夹具（100×60×40 显示体 + 4 条模型边框线 + `MAKEDRAWING` + `SECTIONVIEW 0 30 100 30`）：见 §3 |
| `crates/cad-app/src/tests/drawing/mod.rs` | 注册 `mod section_hatch_cap;` |
| `crates/cad-app/src/tests/drawing/section_hatch_scale.rs`（540 → 549 行） | 既有触上限用例 `a_tiny_scale_truncates_the_hatch_at_the_cap`（ANGLE 0 / SCALE 0.1）补断言：`diagnostics.len() == 2` 且 `diagnostics[1].code == "drawing.section_hatch_truncated"`；其余既有断言（40 条剖面线、步长、几何）不变。旧测试原本只读 `diagnostics[0]`，未断言 `len()==1`。 |
| `AGENTS.md` | `SECTIONVIEW` 句补最小子句：“剖面线超过 40 条上限时只画前 40 条并追加 `drawing.section_hatch_truncated` 诊断，未触上限时诊断不变”。 |
| `docs/validation-mechanical-ui-r198-sectionhatchcap.md`（新增） | 本记录 |

所有改动文件 ≤1000 行（`app_drawing_section.rs` 797 行、新测试 413 行）。无 `enum`/`namespace`/参数属性、无
`part<数字>` 命名；新 Rust 诊断英文。

## 2. 截断判定 / 新诊断 / 旧行为等价

### 2.1 截断判定（精确，不估数）

循环条件原先为 `while A && segments.len() < HATCH_CAP + 4`，其中 cap 检查在每次处理候选线**之前**。
新结构等价拆分为：

```text
loop {
    if segments.len() >= HATCH_CAP + 4 { truncated = A; break; }  // A: c <= y1 - x0 或 offset <= offset_high
    if !A { break; }                                              // 自然耗尽，truncated 保持 false
    ... 与旧循环完全相同的 clip/filter/push ...
    c += spacing;  // 或 offset += step;
}
```

即 `truncated == true` 当且仅当已画出 40 条剖面线（`segments` 共 44 段 = 4 轮廓 + 40 剖面线）且下一条候选
offset/c 仍在剖面矩形范围内（`<=` 上限）。cap 在候选线处理前检查，因此被丢弃的是第 41 条起的候选线；
若恰好处理完最后一个候选才达到 cap，下一次检查时 `A` 已为假，`truncated=false`（没有丢线）。
默认 45° 历史分支（`angle_deg == 45.0 && scale == 1.0`）的候选数由 `max/8` 步长决定，对任意矩形最多
约 17 条，实际不可达 40 上限；判定代码仍按同一规则编写。任意角/缩放分支（`step = spacing / sqrt(2) * scale`）
在 `scale` 足够小时可达上限并正确报告 `truncated=true`。判定按“还有未处理且落在矩形内的候选 offset”计，
未再模拟 clip 结果；对矩形内剖面线族每个候选 offset 都有非空段（除非退化极细角），文档已写清。

### 2.2 新诊断与顺序

- 第一条始终是既有 `drawing.section_created`，**文案逐字不变**（未截断时诊断向量仍恰为 1 条且完全相同；
  截断时该条文案中的 `{section_rows}` 反映实际写入行数，即增加 40 条剖面线后的行数，但模板文字不变）。
- 截断时第二条：

```text
code:    drawing.section_hatch_truncated
object:  None
message: SECTIONVIEW: the hatch was capped at 40 lines (angle {hatch_angle} deg, scale {hatch_scale}); increase SCALE to draw fewer, longer-spaced lines
```

- 截断诊断不是命令错误：`SECTIONVIEW` 仍成功，前 40 条剖面线、轮廓、标签、CUTMARK、viewport 与一步 undo
  全部照常写入；只多一条诊断。

### 2.3 未截断旧行为等价

- 旧循环的 while 条件与 push 体逐句搬到 `loop`，`spacing`、`step`、`offset_low/high`、`c` 起点、clip 过滤
  `end - start > 1e-9` 与 `Some` 判定均未改，故相同输入得到相同线段数与坐标。
- 未截断路径 `truncated=false`，`diagnostics` 只有 `drawing.section_created` 一条，文案模板未改。
- `section_view` 其余逻辑（校验、layer/viewport/CUTMARK/label、change_set、undo record、objects）未改。

## 3. 测试要点（新增 `section_hatch_cap.rs`）

夹具与 `section_hatch_scale.rs` 相同：模型 0..100 × 0..60 平面边框 + 高度 40 的显示体，切线与剖面视图
水平跨度 0..100、垂直 0..40，`spacing = 12.5`。

1. `sections_under_the_cap_keep_one_created_diagnostic`：
   - 默认（无 ANGLE/SCALE）、`SCALE 2.0`、`ANGLE 30 SCALE 0.5` 三组：`diagnostics.len() == 1`、
     `[0].code == "drawing.section_created"`、无 `section_hatch_truncated`、剖面线数 < 40（分别 11、5、19）；
   - 默认组用实际 `SECTION_<id>`/`CUTMARK_<id>` 层名与行数（16 行 section、7 行 cutmark）拼出完整期望
     `section_created` 文案并逐字 `assert_eq!`，锁定未截断文案不变。
2. `a_small_scale_truncates_the_hatch_and_appends_the_truncated_diagnostic`：
   - `ANGLE 0 SCALE 0.1`（任意角/缩放分支）：`diagnostics.len() == 2`，`[0]=drawing.section_created`、
     `[1]=drawing.section_hatch_truncated`，两者 `object=None`；
   - 截断文案含 `capped at 40`、`angle 0 deg, scale 0.1`、`increase SCALE`；
   - `section_created` 文案逐字等于带截断行数的期望（4+40+1 = 45 行，cutmark 7 行）；
   - SECTION 层 LINE 共 44 行（4 轮廓 + 40 剖面线），40 条剖面线水平、步长
     `12.5/sqrt(2)*0.1`、首条 y=0、端点落于矩形；第 41 个候选 offset `ys[39]+step <= 40` 证明确因上限截断。
3. `a_truncated_section_keeps_outline_label_cutmark_viewports_and_undo`：
   - 截断视图（ANGLE 0 / SCALE 0.1）与默认视图对比：前 4 条轮廓线完全相同、SECTION 层 order 从 6000 连续、
     `SECTION A-A` 标签位置相同、CUTMARK 行相同、两个 viewport（clip + `model_to_paper`）相同；
   - 截断命令后一步 `Undo`：viewport 回到 1 个、`SECTION_`/`CUTMARK_` 层移除、revision 为切割前 +2
     （命令 +1、undo +1）。

## 4. 既有测试同步与影响

- 唯一既有触上限用例是 `section_hatch_scale.rs::a_tiny_scale_truncates_the_hatch_at_the_cap`
  （`ANGLE 0 SCALE 0.1`，100×40 剖面）。它原本只断言 `diagnostics[0].message` 含 `hatch 0 deg, scale 0.1`
  与剖面线数 40 / 步长 / 端点，不检查 `diagnostics.len()`，所以新行为（多一条 `section_hatch_truncated`）
  不会使其失败；本 lane 顺手补了两条断言（`len()==2`、`[1].code == "drawing.section_hatch_truncated"`），
  旧断言未放宽。
- `section_hatch_scale.rs` 其余用例（默认/SCALE 1/2/0.5、非法 scale）与 `section_hatch_angle.rs`、
  `section.rs`、`section_view_scale.rs` 均未触上限（scale ≥ 0.5 或默认，剖面线 < 40），只读
  `diagnostics[0]` 或 `diagnostics.len()` 未断言为 1 的均不受影响；源码 grep 确认这些文件没有
  `diagnostics.len() == 1` 断言。
- `crates/cad-app/tests/drawing_section_view.rs` 只断言层/实体/viewport 持久化，使用默认或 `SCALE` ≥ 1，
  不受影响。

## 5. 主控验证命令（未运行，NOT RUN）

```bash
cargo test -p cad-app --lib section_hatch_cap --locked
cargo test -p cad-app --lib section --locked
cargo test -p cad-app --test drawing_section_view --locked
cargo check -p cad-app --all-targets --locked
cargo clippy -p cad-domain -p cad-db -p cad-store-zip -p cad-app -p cad-ui-core -p cad-host -p cad-constraint -p cad-connector-acadrust -p cad-kernel-solidcore -p cad-cli-tools --all-targets --locked -- -D warnings
cargo fmt --all -- --check
python3 scripts/check-file-size.py
python3 scripts/check-file-naming.py
python3 scripts/check-command-docs.py
python3 scripts/check-i18n.py
```

## 6. 风险点

- `truncated` 判定按“下一个候选 offset/c 仍在矩形内（`<=` 上限）”计数，未重新执行 clip；对退化极细角
  理论上可能下一个候选被 clip 滤掉仍判截断，属可接受的保守诊断（矩形内常规剖面线族每候选都有非空段）。
- 截断时 `drawing.section_created` 的 `{section_rows}` 行数会随上限变为 45（默认/未截断不变），文案模板本身
  逐字未改；若某个测试锁定了截断场景的整条 `section_created` 文案（旧代码下不存在该场景的此类断言）需同步。
- 默认 45°/scale 1 历史分支按候选数上界最多约 17 条，实际不可达 40 上限；新增的截断判定代码在该分支是防御性
  的，尚无直接触发该分支截断的测试（无法用小矩形构造；只能通过未来修改 mate 逻辑或魔改间隔触发）。
- 新测试的整条 `section_created` 期望依赖 `SECTION_<id>`/`CUTMARK_<id>` 的 id 分配顺序（与既有测试同夹具同命令
  序列，固定）；行数 16/7/45/7 依赖 `MAKEDRAWING` 视图布局与 cutmark 段数（与 r173/r188 夹具一致）。
- 无渲染/像素/UI 验证；诊断尚未接前端展示（本轮无前端/i18n 改动）。
