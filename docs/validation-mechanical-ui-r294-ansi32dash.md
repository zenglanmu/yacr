# 机械设计域能力复刻第 294 轮（lane `ansi32dash`）验证记录（NOT RUN）

本 lane 只编辑文件，**未运行** cargo test/build/check、npm test/build/tsc、任何截图或门禁；全部验证由主控执行。

## 1. 范围

`SECTIONVIEW ... PATTERN ANSI32` 从“同向双平行实线族”改为“同向双平行**虚线**族”，与
`crates/cad-app/src/app_drawing/hatch_pattern/builtin_pattern_text.rs` 的内建 ANSI32 `.pat`
`45, 0,0, 0,.375, .125,-.0625` 比例一致：

- 历史单族法向步长 `step = spacing / sqrt(2) * scale`，`spacing = max(dx, dy) / 8`
  （未改动）。
- 两族法向间距仍为 `3 * step`；族 2 沿法向偏移仍为 `sqrt(2) * step`；先后顺序仍为族 1、族 2。
- 每族**每条候选剖面线**（先由既有 `clip_hatch_segment` 裁剪为 inside span `(a, b)`）按
  `dash = step`、`gap = step / 2`（周期 `1.5 * step`）拆成多段虚线。
- `HATCH_CAP = 40` 语义为**候选剖面线数**（4 条轮廓不计；每条 inside 候选线无论拆成多少虚线
  段计 1 条）；超限仍停止并报告 `drawing.section_hatch_truncated`，代码与文案不变；未超限仍只有
  `drawing.section_created`。
- `ANSI31` / 省略 `PATTERN` 的历史 45°/scale 1 `c = y - x` 循环与 `ANSI37` 两族几何、段数、顺序、
  诊断逐字不变（`dashes: None` 走原 push 路径）。
- 无新命令 ID / 前端 / i18n / schema / minor / 插件 / 依赖；`SectionPattern` 枚举、PATTERN 解析、
  `drawing.section_pattern` 错误、Section 面板下拉、i18n 键数 11127 均不变。

## 2. 虚线算法 / 相位 / 裁剪 / cap

- `FamilySpec` 新增 `dashes: Option<(f64, f64)>`（单位＝历史 `step`）：`ANSI31` 两处与 `ANSI37`
  两族传 `None`；`ANSI32` 两族传 `Some((1.0, 0.5))`。
- 新 `append_dashed_span`：用全局线参数 `t = p · direction`（`direction` 为单位方向，
  `p = offset * normal + t * direction`）把 inside span 的 `[t_start, t_end]` 与 dash 区间
  `[k * period, k * period + dash]`（`period = dash + gap`）求交；`k` 从
  `floor(t_start / period)` 起（支持负 t 与负相位），`dash_start >= t_end` 停止；
  重叠长度 `> 1e-9` 才输出，按 `t` 升序；裁剪边界端点直接复用 `clip_hatch_segment` 的精确端点，
  内部虚线段端点由 `offset * normal + t * direction` 精确投影。
- 相位锚定在 pattern 原点的全局 `t = 0`（`k` 可为负）；不按每条线/每段裁剪重置。
- `append_family` 新增 `lines_emitted: &mut usize`：legacy 45° 路径与通用路径均在每个已输出
  inside 候选线处 `+= 1`（无论 `append_dashed_span` 产出多少虚线段）；循环顶部
  `*lines_emitted >= HATCH_CAP` 时仍按旧判定返回 `offset <= offset_high` /
  `c <= y1 - x0`；`section_hatch` 用一个跨两族的 `lines_emitted`，
  `if !append_family(family1) { truncated = append_family(family2) }` 逻辑沿用。
- 返回值 `HatchGeometry { segments, truncated }` 与 `HatchSegment` 类型不变；outline 4 条仍在
  `segments[..4]` 原样开头。

## 3. 改动文件 / 行数

| 文件 | 行数 | 说明 |
|---|---|---|
| `crates/cad-app/src/app_drawing_section_hatch.rs` | 282 → **374** | `FamilySpec.dashes`；`append_family` 的 `lines_emitted` 候选线计数；新 `append_dashed_span`（dash/gap、全局 t 相位、负 t、裁剪端点、`>1e-9`、升序）；`section_hatch` 传 `lines_emitted` 并对 ANSI32 两族传 `Some((1.0, 0.5))`；模块文档更新 |
| `crates/cad-app/src/app_drawing_section.rs` | 816 → **821** | 仅文档注释同步（PATTERN/边界/`SectionPattern` 的 ANSI32 虚线说明、候选线 cap）；命令/几何/诊断代码不变 |
| `crates/cad-app/src/tests/drawing/section_patterns.rs` | 603 → **700** | 仅 ANSI32 相关断言按新事实同步（见 §4），ANSI31/ANSI37 断言未改 |
| `crates/cad-app/src/tests/drawing/section_ansi32_dash.rs` | 新 **736** | 新 ANSI32 虚线矩阵（见 §5） |
| `crates/cad-app/src/tests/drawing/mod.rs` | 777 → **779** | 注册 `mod section_ansi32_dash;` |
| `AGENTS.md` | 613 | SECTIONVIEW PATTERN 句：ANSI32 虚线 dash=step/gap=step/2（builtin `.pat` 比例）、全局 `t=p·direction` 相位、40 条候选剖面线 cap（虚线不单独计数）、ANSI31/ANSI37 不变 |
| `docs/validation-mechanical-ui-r294-ansi32dash.md` | 本文件 | NOT RUN 验证记录 |

## 4. 旧测试同步（旧 → 新，仅 ANSI32）

| 文件 / 测试 | 旧 | 新 |
|---|---|---|
| `section_patterns.rs` `ansi32_draws_two_parallel_families_at_three_times_step_with_sqrt2_phase`（改名 `..._dashed_families...`） | `hatch.len() == 7`（3 族1 + 4 族2 实线段），逐条断言 `c`/斜率/端点 | `hatch.len() == 28`（7 候选线按 `[5,5,3,3,5,5,2]` 拆虚线）；仍逐段断言所属候选线 `c` 等于 7 个旧 `expected_c`（族间距 37.5、族2 相位 12.5√2 不变）、45° 斜率、端点矩形内、`x2>x1`；新增每段落在 `[k*period, k*period+dash]`、内部段长≈step、相邻 dash gap≈step/2 |
| `section_patterns.rs` `ansi32_composes_with_angle_scale_and_viewscale_without_touching_the_view` | `hatch.len() == 3`（1 族1 + 2 族2 线） | `hatch.len() == 8`（3 候选线拆 `3 + 3 + 2` 虚线段）；轮廓/标签/cutmark/viewport 相等、30° 方向、端点矩形内、诊断 `hatch 30 deg, scale 2` 断言不变 |
| `section_patterns.rs` `ansi32_caps_the_second_family_at_forty_lines_and_appends_the_truncated_diagnostic`（改名 `ansi32_caps_forty_candidate_lines_and_keeps_every_dash_segment`） | `hatch.len() == 40`（31 水平 + 9 水平实线段，每候选线 1 段 `(0,y)->(100,y)`） | `hatch.len() == 6040`（40 候选线 × 151 虚线）；按连续 y 分组验证仍为 31 条族1（y=k*3step）+ 9 条族2（y=phase+k*3step），每线 151 段且每段起止 `j*period`/`j*period+step`；诊断 `drawing.section_created` 文案含 `(6045 rows, hatch 0 deg, scale 0.05)`、`drawing.section_hatch_truncated` 文案逐字不变；`section_rows == 4 + 6040`；下一族2候选 y=phase+9*family_step 仍在矩形内 |
| `section_patterns.rs` `pattern_sections_undo_in_one_step_and_keep_viewports_markers_and_labels` | ANSI32 默认 `hatch_count == 7` | ANSI32 默认 `hatch_count == 28`（ANSI37 的 22 未改）；其余 viewport/layer override/revision/undo 断言不变 |

ANSI31/ANSI37 断言（`omitted_and_explicit_ansi31...`、`ansi37_draws...`、`ansi37_caps...`、上述 undo 测试的 ANSI37 分支）
**未改**。

## 5. 新测试矩阵（`crates/cad-app/src/tests/drawing/section_ansi32_dash.rs`）

| 测试 | 覆盖 |
|---|---|
| `ansi32_zero_angle_dashes_use_step_and_half_step_gap_with_family_phase` | ① angle=0/scale=1、矩形 100×40：outline 4 条不变；4 候选线 y 顺序 `[0, 3step, √2·step, √2·step+3step]`；每条 8 虚线（k=0..7，最后一段被右边界裁短）；段长=dash=step（末段=100-7P）、gap=step/2、O(0) 相位、族间距 3step、族2 偏移 √2·step |
| `ansi32_angle_and_scale_keep_the_dash_and_gap_ratio` | ② angle=45/scale=2、矩形 100×40：3 候选线（法向偏移 `offset_low+3step`、`offset_low+√2step`、`+3step`）拆成 `2+2+2` 段；每段沿 45° 方向、在线内、dash 区间相位、内部段长=step、相邻 gap=step/2、端点矩形内 |
| `ansi32_clips_first_and_last_dashes_to_the_rectangle_without_zero_length_segments` | ③ 矩形 `(1,100)×(0,40)` angle=0/scale=1：每候选线首 dash 被左边裁短（长 step-1）、末 dash 被右边裁短（长 100-7P）、中间 6 段满长 step；无零长段、端点全部在矩形内、按 t 升序、gap 稳定 |
| `ansi32_anchors_the_dash_phase_at_the_origin_for_negative_t` | ④ 负坐标矩形 `(-50,50)×(0,40)` angle=0/scale=1：`floor(-50/period) = -4`，dash slot k=-4..3；首段左边界裁短、k=0 dash 从 t=0 开始（原点相位）、后续 k*period、最后 3P+step、gap/长度正确 |
| `ansi32_cap_counts_candidate_lines_not_dash_segments` | ⑤ 直接 `section_hatch`：未超限 7 候选线 × 16 虚线 =112 段 > `HATCH_CAP` 且 `truncated=false`；超限 10×100/scale0.1 族1 38 候选 + 族2 2 候选 =40 候选线（=`HATCH_CAP`）×8 虚线 =320 段、`truncated=true`、下一候选 y=phase+2·3step<100；`HATCH_CAP == 40` |
| `ansi32_command_keeps_the_truncated_diagnostic_and_dash_segments_under_the_cap` | ⑤ 命令级：100×60 body、angle=0/scale=0.5 → 112 虚线、7 候选线、诊断仅 `drawing.section_created`、无 truncated；10×60×100 body、angle=0/scale=0.1 → 320 虚线、40 候选线（族1 38 + 族2 2）、诊断 2 条（`section_created` 含 `(325 rows, hatch 0 deg, scale 0.1)`、`section_hatch_truncated` 文案逐字不变，scale 0.1）、`section_rows == 4+320` |
| `ansi31_and_ansi37_keep_their_historical_geometry` | ⑥ ANSI31 默认 45°/scale1 与 `None` 全等、outline 4 条、11 段、首末坐标 `(87.5,0)->(100,12.5)` / `(0,37.5)->(2.5,40)`、斜率+1；ANSI37 默认 22 段、族1 与 ANSI31 逐段相等、族2 斜率-1 |

①-⑦ 中的 outline 4 条分别在第 1、6 项直接断言；新测试不触碰前端/面板/i18n。

## 6. 主控验证命令（本 lane NOT RUN）

```bash
cargo test -p cad-app --lib section --locked
cargo test -p cad-app --lib ansi32 --locked
cargo check -p cad-app --all-targets --locked
cargo clippy --workspace --exclude app-android --exclude app-web --all-targets --locked -- -D warnings
cargo fmt --all -- --check
python3 scripts/check-file-size.py
python3 scripts/check-file-naming.py
python3 scripts/check-command-docs.py
python3 scripts/check-architecture.py
python3 scripts/check-i18n.py
```

## 7. 风险点

- 未运行编译/测试；新增 `section_ansi32_dash.rs` 与 `section_patterns.rs` 的断言计数（28 / 8 / 6040 / 112 / 640 / 151 等）
  均按实现公式手工/脚本核算，主控实跑若发现浮点边界差异需按实际输出核对。
- 既有 `SECTIONVIEW` 的 `SCALE` 仅要求 `> 0` 且 `<= 1000`；极小的 `scale` 会让 dash 长度极小，
  `ANSI32` 的候选线仍受 40 条 cap 约束，但**单条候选线内的虚线段数不受 40 限制**（本轮按需求保留
  候选线语义，未新增虚线段上限）；这是既有输入域下的性能边界，非本轮新增命令。
- `ANSI31`/`ANSI37` 的 cap 判定路径改为 `lines_emitted` 计数，逻辑上与原 `segments.len() >= HATCH_CAP + 4`
  等价（每候选线一段）；若未来给它们启用 dashes，需重新评估该等价关系。
- 既有 `if !append_family(family1) { truncated = append_family(family2) }` 控制流在**族 1 自身**触 cap 时
  不会把 `truncated` 置 true（本轮按指示沿用未改）；本轮超限测试选择族 1 38 候选后由族 2 第 3 个候选
  触发 cap，因此 `truncated=true` 与诊断均覆盖。

## 主控验证（2026-12-29）

- 主控修复：`cargo fmt --all` 格式化（无行为改动）；`cargo fmt --all -- --check`。
- 主控验证：`cad-app --lib section` 130 passed、`--lib ansi32` 11、`cad-app --lib` 5678 / 3 ignored、`cad-ui-core --lib` 1662 / 1 ignored、10-crate clippy、fmt、门禁（i18n 11127、file-size 7595、architecture 42、file-naming、command-docs 0 mismatches）全部通过。
- 主控真实宿主证据：重建 debug host 嵌入 r293 dist 后，用 `scripts/capture-full.sh --no-build` + Weston headless 打开 `drawing-mechanical.ymodel`，probe 点 Sheet1 布局页签后点工程图页签；读回 hasNote/hasBalloon/hasDatum/hasGeomTol/hasSurface/hasHole/hasWeld 全为 true、error=no error；产出 `docs/evidence/mechanical-ui-r294-2026-12-29/r294-drawing-annotate.png`（1600×931，127729 bytes）与日志。截图显示 Drawing 页签注释面板包含图纸注释/零件序号/基准要素/几何公差/表面粗糙度/孔标注/焊接符号/工程图符号按钮；仅布局/DOM 证据。
