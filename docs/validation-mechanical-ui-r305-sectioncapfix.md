# 机械设计域能力复刻第 305 轮（lane `sectioncapfix`，NOT RUN）

本轮 lane `sectioncapfix`（worktree `r305-sectioncapfix`，分支 `solidworks/r305-sectioncapfix`，基于 main
`0b4695d3b`）：修复 `SECTIONVIEW` 剖面线 cap 语义边角——`ANSI32`/`ANSI37` 第一族自身已触 40 条候选线
上限时，`section_hatch` 原先 `if !append_family(family1)` 会跳过第二族且把 `truncated` 留为 `false`。
**本 lane 未运行任何 cargo test/build/check、npm、截图（全部 NOT RUN）**；只编辑源码/测试/文档并提交，
验证由主控执行。

## 1. 修复点与 cap 语义

- `crates/cad-app/src/app_drawing_section_hatch.rs`（370→**382** 行）：
  - `SectionPattern::Ansi32`：改为 `if append_family(family1) { truncated = true } else { truncated =
    append_family(family2) }`。族1 自身触 cap（`append_family` 返回 `true`）时置 `truncated=true` 且
    **不调用族2**；族1 未触 cap 时照旧由族2 的返回值决定 `truncated`。
  - `SectionPattern::Ansi37`：同样改法；族1 自身触 cap 时置 `truncated=true` 且不追加交叉族2；
    族1 未触 cap 时照旧追加 `normalized_hatch_angle(angle+90°)` 族2 并以其返回值作 `truncated`。
  - `ANSI31` 单族分支未动；`append_family`、`HATCH_CAP=40`（候选线计数，虚线候选线仍计 1）、虚线
    dash/gap/相位/裁剪、几何输出顺序（先族1后族2）、轮廓 4 条不计 cap、`drawing.section_hatch_truncated`
    诊断代码与英文文案全部不变；无新命令 ID/i18n/schema/minor/依赖/前端改动。
  - 模块头注释补充：族1 自身触 cap 时不追加族2且仍报 `truncated`；族2 仅在族1 未触 cap 时运行并独立
    报告截断。
- `AGENTS.md`：SECTIONVIEW PATTERN 句更新为“族1 自身触 cap 时也置 `truncated=true` 并停止追加
  （不调用族2）、族1 未触 cap 时族2 触 cap 同样置 `truncated=true`，超出截断并追加
  `drawing.section_hatch_truncated`（代码/文案不变）”。
- `docs/compatibility.md`、`docs/mechanical-command-target.md` 由主控写，本 lane 未改。

## 2. 旧测试同步（旧→新）

**无旧测试断言需要修改**：现有 `section_patterns.rs`、`section_ansi32_dash.rs` 的 cap 测试只覆盖
“族1 未触 cap、族2 触 cap”（ANSI32 38+2、ANSI37 19+21），以及两族都未触 cap 的默认几何/诊断；
没有任何旧测试断言“族1 触 cap 但 `truncated=false`”。全部旧断言保持不变，未放宽任何断言。

## 3. 新测试矩阵（全部 NOT RUN）

新增 `crates/cad-app/src/tests/drawing/section_cap_family1.rs`（**511 行**；`tests/drawing/mod.rs`
注册 `mod section_cap_family1;`）共 6 项：

1. `ansi32_family1_hitting_the_cap_sets_truncated_and_skips_family2`：直接调用 `section_hatch`，
   矩形 1×100、angle 0、scale 0.05（族1 间距 `3*step`），族1 恰好填满 40 条候选线且第 41 条仍在
   矩形内（`40*3*step < 100`）→ `truncated=true`、仅 40 条族1候选线（各 2 段虚线，共 80 段）、
   无族2相位线、y 值逐条等于 `k*3*step`。
2. `ansi37_family1_hitting_the_cap_sets_truncated_and_skips_family2`：矩形 1×100、angle 0、
   scale 0.05 → `truncated=true`、仅 40 条水平族1线（y=`k*step`、x 0..1）、无垂直族2线、
   `40*step < 100`。
3. `family1_under_the_cap_still_appends_family2_until_family2_caps`：旧行为对照——ANSI37
   (100×40, angle 0, scale 0.25) 19 水平族1 + 21 垂直族2 = 40、`truncated=true`；ANSI32
   (10×100, angle 0, scale 0.1) 38 族1 + 2 族2（40×8 段）、`truncated=true`。
4. `family1_and_family2_under_the_cap_keep_their_outputs_and_truncated_false`：两族都未触 cap——
   ANSI32 7 条候选线×16 段=112 段、`truncated=false`、y 逐一等于族1/相位族2；ANSI37 45°/scale 1
   11+11 线、`truncated=false`、斜率 +1/-1。
5. `ansi31_single_family_geometry_and_cap_are_unchanged`：ANSI31/省略默认 45°/scale 1 逐字 11 线、
   首尾端点 `((87.5,0),(100,12.5))` / `((0,37.5),(2.5,40))`；ANSI31 单族 angle 0/scale 0.1 仍
   cap 40 条且 `truncated=true`。
6. `family1_cap_command_reports_truncated_and_keeps_one_step_undo`：命令级构造（body 10×60×100，
   X 向剖切线 y=30 → 10×100 剖面矩形）：ANSI37 scale 0.1（40 条族1线、45 rows）与 ANSI32
   scale 0.05（40×16=640 段、645 rows）均产出 2 条诊断（`drawing.section_created` 含精确行数/
   hatch 角度缩放文案 + 精确 `drawing.section_hatch_truncated` 文案）、全部剖面线为水平族1（无族2）、
   section/cutmark 图层 + `SECTION A-A` 标签 + 2 viewports、revision 命令 +1、一步 Undo 后
   viewports=1/图层移除/revision +2。

## 4. 主控验证命令（本 lane 全部 NOT RUN）

```bash
cargo test -p cad-app --lib section
cargo test -p cad-app --lib ansi32
cargo test -p cad-app --lib section_cap_family1
cargo check -p cad-app --all-targets --locked
cargo clippy -p <改动 crate> --all-targets --locked -- -D warnings   # 10-crate clippy
cargo fmt --all -- --check
python3 scripts/check-file-size.py
python3 scripts/check-file-naming.py
python3 scripts/check-command-docs.py
python3 scripts/check-architecture.py
python3 scripts/check-i18n.py
```

## 5. 风险点

- 全部 Rust 测试、编译、clippy、fmt 与门禁 NOT RUN；以上几何计数/行数/文案按源码推导，需主控实测。
- 新测试文件 511 行、`app_drawing_section_hatch.rs` 382 行，均 ≤1000；测试内构造 640 段虚线
  （ANSI32 命令级 cap 场景），单测实体数约 650，执行开销可控。
- `docs/compatibility.md` 与 `docs/mechanical-command-target.md` 按约定留给主控更新。

## 主控验证（2026-12-29）

- 主控修复：`let mut truncated = false` → `let truncated;`（各分支必赋值，clippy unused_assignments）；测试闭包未使用 `x1/x2` 加下划线；`cargo fmt --all`。
- 主控验证：`cad-app --lib section` 136 passed、`--lib ansi32` 12、`--lib section_cap_family1` 6、`cad-app --lib` 5764 / 3 ignored、`cad-ui-core --lib` 1674 / 1 ignored、10-crate clippy、fmt、门禁（i18n 11138、file-size 7617、architecture 42、file-naming、command-docs 0 mismatches）全部通过。
- 主控真实宿主证据：重建 debug host 嵌入 r304 dist 后，用 `scripts/capture-full.sh --no-build` + Weston headless 打开 `drawing-mechanical.ymodel`，probe 点 Sheet1 布局页签、工程图页签、成组序号按钮；读回 `stackButton=true`、7 个 `data-symbol-tool` 节（仅 balloon_stack display=contents/hidden=false，其余六节 none/hidden=true）、error=no error；产出 `docs/evidence/mechanical-ui-r305-2026-12-29/r305-balloon-stack-panel.png`（1600×931，171354 bytes）与日志。截图显示 Symbols 面板“工程图符号”的成组序号区（X/Y=35/200、序号 `1 2 3`、堆叠方向“向上”、间距 2、形状“圆形”、气泡大小、引线目标字段）；仅布局/DOM 证据。
