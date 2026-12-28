# 机械设计域能力复刻第 267 轮 lane 记录（`rthread`，2026-12-28）

分支 `solidworks/r267-rthread`（基于 main `45e4b35de`，含前 266 轮全部工作）。
本文件是子智能体 lane 的实现与测试设计记录；**本轮 lane 未运行任何 cargo / npm / tsc /
门禁 / 截图命令，所有验证均为 NOT RUN**，由主控在工作树运行后回填结果。

## 1. 目标与实现

`HOLE ... THREAD` 的标准螺纹表从 58 项（26 公制 + 23 英寸 + 9 BSPP/ISO 228 平行管螺纹 G 系列）
增至 **67 项**（26 公制 + 23 英寸 + 9 BSPP `G` + 9 BSPT/ISO 7-1（BS 21）锥管螺纹 `R` 系列）；
自定义 `M<major>x<pitch>` / `Tr<major>x<pitch>` 行为保持不变。无新命令 ID、无 schema /
`.ymodel` minor 变更、无插件 / 依赖新增、i18n 键数保持 **11106**。

### 1.1 BSPT（ISO 7-1 / BS 21）R 表数据

| 规范名 | 公称（基准/大径）mm | 推荐底孔 mm |
|---|---:|---:|
| `R1/8` | 9.728 | 8.6 |
| `R1/4` | 13.157 | 11.5 |
| `R3/8` | 16.662 | 15.0 |
| `R1/2` | 20.955 | 18.5 |
| `R3/4` | 26.441 | 24.0 |
| `R1` | 33.249 | 30.25 |
| `R1-1/4` | 41.910 | 39.0 |
| `R1-1/2` | 47.803 | 45.0 |
| `R2` | 59.614 | 56.5 |

- Host 单源：`crates/cad-app/src/app_hole/thread.rs` 新增 `BSPT_THREADS: [PipeThread; 9]`
  （复用既有 `PipeThread{name, nominal, tap_drill}` 结构，不新增类型）与 `bspt_thread`
  查询；`thread_standard` 依次查公制 → 英制 → BSPP `G` 表 → BSPT `R` 表，返回
  `(canonical name, nominal, tap_drill)`。`G` 与 `R` 两表**分开**：同公称不同底孔
  （如 `G1/2` 19.0 vs `R1/2` 18.5）。
- 匹配规则：五张表均 `eq_ignore_ascii_case(name.trim())`；`R`/`r` 大小写不敏感，
  仅接受规范斜杠/连字符拼写（`r1/2` → `R1/2`、` r1-1/4 ` → `R1-1/4`）。`R1/16`、
  `R1/2x`、`R`、`R1.1/4`、`R1/2-14`、`Rx1` 等不在表中，`thread_standard` 返回 `None`，
  随后 custom 解析（`M`/`Tr` 前缀）也不命中，得到 `hole.thread`；`R` 名不进入自定义
  M/Tr 解析，M/Tr/G/R 互斥。
- 底孔校验：主孔直径必须等于 `tap_drill`（容差 `1e-6`），否则 `hole.thread_standard`
  （文案沿用 `"{canonical} needs the {:.2} tap-drill hole diameter, got {:.2}"`）；
  校验先于选择/内核调用，零写入零 kernel 调用。
- 装饰构造圆：半径 = `nominal / 2`，仍为孔顶面世界 +Z 的构造 `CIRCLE`，装饰
  `hole.thread` 诊断文案不变（`cosmetic thread Ø{nominal} (construction circle) at the hole top`）。
- 错误文案：`hole.thread` 的可用名单在既有 M/Tr/G 名单后追加
  `a BSPT taper pipe thread R1/8, R1/4, R3/8, R1/2, R3/4, R1, R1-1/4, R1-1/2, R2`
  （grammar 与 host 两处）；原 M36x3 / 1-1/4-12 / G1/8..G2 / 自定义 M/Tr 说明保持。

### 1.2 文件改动与行数

| 文件 | 行数 | 改动 |
|---|---:|---|
| `crates/cad-app/src/app_hole/thread.rs` | 764 → **836** | 新增 `BSPT_THREADS`（9 项，复用 `PipeThread`）与 `bspt_thread`；`thread_standard` 在 `G` 表后查 `R` 表；模块/结构文档 67 项与 G/R 分表；`hole.thread` 名单加 R |
| `crates/cad-app/src/app_hole.rs` | 891（不变） | 仅顶层文档：58→67，说明 `BSPT_THREADS` 9 项、R 规则、G/R 分表、R 不进自定义 |
| `crates/cad-app/src/command_payload/payload_extra/hole.rs` | 110 → **115** | `HoleInput` 文档：标准表加 9 个 BSPT R 名与 G/R 分表 |
| `crates/cad-ui-core/src/session/commands/hole_grammar.rs` | 593 → **627** | `BSPT_THREAD_NAMES`（9 项）；`bspt_thread_name`；`thread_standard_name` 兜底；`parse_thread` 错误名单加 R；文档 |
| `crates/cad-ui-core/src/session/drawing_arguments/hole_argument.rs` | 42 → **45** | 顶层文档：标准名加 BSPT 9 项与分表规则 |
| `crates/cad-ui-core/i18n/en.json` / `zh-CN.json` | 键数 11106 不变 | 仅 `hole.hint` 名单追加 BSPT R1/8..R2（英文 `; BSPT taper pipe ...`、中文 `；BSPT 锥管螺纹 ...`） |
| `apps/desktop-ui/src/domains/mechanical/hole.ts` | 341 → **375** | 新增 `BSPT_THREADS`（9 项）、`bsptThread`；`THREAD_STANDARDS` 26+23+9+9=67；`threadStandard` 通过总表大小写不敏感命中 R；`holeCommand` 复用 `threadStandard` 自动校验主孔=tapDrill；注释 |
| `apps/desktop-ui/src/commands/argument-hole-grammar.ts` | 122 → **131** | `BSPT_THREAD_NAMES` + `isThreadValue` 接受 R（大小写不敏感）；注释 |
| `apps/desktop-ui/src/domains/mechanical/HolePanel.tsx` | 282 → **283** | 仅注释（下拉仍 `THREAD_STANDARDS.map`，自动 67 项；选择标准填 thread=规范名、diameter=tapDrill 的既有逻辑不变） |
| `crates/cad-app/src/tests/drawing/mod.rs` | 736 → **738** | 注册 `mod hole_thread_bspt;` |
| `crates/cad-ui-core/src/session/tests/tests_commands.rs` | 127 → **128** | 注册 `mod hole_bspt_thread_arguments;` |
| `AGENTS.md` | 1 句 | 第 348 行 HOLE THREAD 句：58→67，追加 BSPT R 表数据/底孔/R 规则/G/R 分表/R 不进自定义 |
| 新 `crates/cad-app/src/tests/drawing/hole_thread_bspt.rs` | **316** | Host BSPT 合同测试 6 项 |
| 新 `crates/cad-ui-core/src/session/tests/tests_commands/hole_bspt_thread_arguments.rs` | **228** | 语法层 BSPT 合同测试 5 项 |
| 新 `apps/desktop-ui/test/mechanical-hole-bspt-thread.test.ts` | **210** | 前端 BSPT 测试 6 项 |

未触碰 `docs/compatibility.md`、`docs/mechanical-command-target.md`（由主控写）以及
998/999/989/984/968/957/900/859 等边缘文件；`apps/desktop-ui/test/mechanical-hole.test.ts`
994 → **996** 行（仍 ≤1000，距上限 4 行）。

### 1.3 旧测试同步（旧 → 新，逐个）

| 文件 | 旧 | 新 |
|---|---|---|
| `crates/cad-app/src/tests/drawing/hole_thread_standard_more.rs` | 文档 “all 58 ... (26 ... 23 ... 9 BSPP ...)” | “all 67 ... (26 ... 23 ... 9 BSPP ... 9 BSPT ...)”，注明 r267 BSPT；新增 `BSPT` 镜像（9 项） |
| 同上 | `all_fifty_eight_standard_threads_accept_their_tap_drill_and_append_the_nominal_circle`，循环 `METRIC.chain(INCH).chain(PIPE)` | `all_sixty_seven_standard_threads_accept_their_tap_drill_and_append_the_nominal_circle`，循环再 `.chain(BSPT)` |
| 同上 | `all_fifty_eight_standard_threads_refuse_a_wrong_tap_drill_outside_the_tolerance`，循环同上 | `all_sixty_seven_...`，循环再 `.chain(BSPT)` |
| 同上 | `the_tables_cover_every_listed_addition_with_its_exact_tap_drill` 只查 26/23/9 与 58 | 追加 `BSPT` 逐项断言、`BSPT.len()==9`、`26+23+9+9==67` |
| 同上 | `new_standards_are_case_insensitive_and_report_the_canonical_name` 23 组 | 追加 9 个 R 大小写/规范名错误文案用例（`r1/8`→`R1/8`、`R1-1/4`、`R2` 等） |
| 同上 | 未知名单 `[M22, 1-1/2-6, 3/4-8, 1-1/4-8, G1/16, G1.1/4]`；消息只断 M36x3 / 1-1/4-12 / G1-1/2 | 追加 `R1/16`、`R1.1/4`、`R1/2-14`；追加 `text.contains("R1-1/2")`、`text.contains("R2")` |
| `crates/cad-app/src/tests/drawing/hole_thread_custom.rs` | 文档 “outside the 58-name standard tables” | “outside the 67-name standard tables” |
| `crates/cad-app/src/tests/drawing/hole_thread_trapezoidal.rs` | 文档 “outside the 58-name standard tables” | “outside the 67-name standard tables” |
| `crates/cad-ui-core/.../hole_thread_fine_arguments.rs` | 文档只到 r201；测试名 `...all_fifty_eight_standard_names...`；`assert_eq!(metric.len() + inch.len() + pipe.len(), 58)` | 文档追加 r266/r267；测试名 `...all_sixty_seven_standard_names...`；新增 `bspt: [(&str, f64); 9]`，`metric/inch/pipe/bspt.len()` 分别 26/23/9/9 且合计 67，循环追加 `bspt`；新增最大 `R2` 解析断言（`thread_standard=="R2"`, `thread_nominal==59.614`） |
| 同上 | 2 处错误消息子串结束于 `... G2` | 2 处子串追加 `, a BSPT taper pipe thread R1/8, R1/4, R3/8, R1/2, R3/4, R1, R1-1/4, R1-1/2, R2` |
| `crates/cad-ui-core/.../hole_thread_arguments.rs` | 1 处错误消息子串结束于 `... G2` | 追加 BSPT R 名单子串 |
| `crates/cad-ui-core/.../hole_custom_thread_arguments.rs` | 1 处错误消息子串结束于 `... G2` | 追加 BSPT R 名单子串 |
| `apps/desktop-ui/test/mechanical-hole.test.ts` | `THREAD_STANDARDS.length === 58`；名字序列 = metric+inch+PIPE；`58-name`；两条 “all 58 standards” 描述 | 导入 `BSPT_THREADS`；`67`（`26 metric plus 23 unified inch plus 9 BSPP plus 9 BSPT pipe`）；名字序列追加 `...BSPT_THREADS.map(...)`；`67-name`；两条描述改 “all 67 standards” |
| `apps/desktop-ui/test/mechanical-hole-pipe-thread.test.ts` | 标题/注释 “58 standards”；`slice(-9)` 末 9 名为 G；面板标题/断言 58 | 67；`slice(-18, -9)` 断言 G 表位于 metric+inch 与 R 表之间；面板标题/断言 67 |
| `apps/desktop-ui/test/mechanical-hole-custom-thread.test.ts` | 标题 “stay 58 names”；`length === 58`；面板标题 “58-name” | “stay 67 names”；`length === 67`；面板标题 “67-name” |
| `apps/desktop-ui/test/mechanical-hole-trapezoidal-thread.test.ts` | 同上 58 | 同上 67 |
| `apps/desktop-ui/test/mechanical-hole-sharp.test.ts` | `THREAD_STANDARDS.length === 58` | `67`（26 metric plus 23 unified inch plus 9 BSPP plus 9 BSPT pipe） |

## 2. 新测试矩阵（NOT RUN）

### 2.1 Host `crates/cad-app/src/tests/drawing/hole_thread_bspt.rs`（316 行，6 项）

1. `all_nine_bspt_pipe_threads_accept_their_tap_drill_and_append_the_nominal_circle`：
   9 项在各自底孔通过；revision +1、stored shell 7、内核调用、构造圆半径 `nominal/2`、
   outcome objects `[BODY, circle]`、`hole.thread` 对象与逐字文案（`Ø9.728`…`Ø59.614`）。
2. `bspt_pipe_threads_refuse_the_wrong_tap_drill_with_zero_writes`：
   9 项底孔 +1e-5 → `hole.thread_standard`、含规范名、无 revision/实体/undo/kernel/circle；
   `R1/2` 19.0 → 精确消息 `hole.thread_standard: R1/2 needs the 18.50 tap-drill hole diameter, got 19.00`。
3. `bspt_pipe_names_are_case_insensitive_and_report_the_canonical_name`：
   9 组大小写/空白输入成功；错底孔后错误消息报规范名（`r1/2`→`R1/2`、`r1-1/4`→`R1-1/4` 等）并零写入。
4. `bspt_pipe_tap_drill_tolerance_is_one_micrometre`：
   `R1/2` 18.5+5e-7 成功，18.5+2e-6 拒绝 `hole.thread_standard`。
5. `bspt_pipe_unknown_names_are_hole_thread_refusals_and_never_enter_custom_parsers`：
   `R1/16`、`R1/2x`、`R`、`R1.1/4`、`R1/2-14`、`r1/16`、`Rx1`、`R1/2x1` → `hole.thread:`、
   含 `unknown thread designation` 与 R 名单（R1/8/R1-1/2/R2）、零写入/无 kernel/无 circle。
6. `bspp_g1_2_keeps_19_mm_and_bspt_r1_2_keeps_18_5_mm`：
   `G1/2` 19.0 仍成功且构造圆半径 `20.955/2`；`R1/2` 用 19.0 被拒并报 `R1/2 ... 18.50 ... 19.00`；
   `R1/2` 18.5 成功且构造圆半径 `20.955/2`（证明 G/R 两表独立、`G1/2` 仍为 G 标准）。

### 2.2 cad-ui-core `.../hole_bspt_thread_arguments.rs`（228 行，5 项）

1. `bspt_threads_parse_on_all_three_forms_with_canonical_case`：
   `1 2 18.5 12 THREAD R1/2`、`r1/2` THROUGH、CBORE 组合、`POINT`/`FACE` 形式；
   `thread_standard=="R1/2"`、`thread_nominal==20.955`、form 标志正确。
2. `all_nine_bspt_pipe_names_parse_with_their_nominal_and_form_flags`：
   9 项 × explicit/POINT/FACE；`THROUGH` 保持 `depth=None`；`CSINK 24 90 THREAD r1/2` 规范化。
3. `bspt_name_case_variants_are_accepted_and_canonicalised`：
   9 组 `r1/8`/` r1/4 `…`r2` 在 explicit/POINT 上规范化。
4. `bspt_threads_never_enter_the_custom_parsers_and_stay_separate_from_bspp`：
   `R1/2` 走表；`G1/2` 仍为 `G1/2` 且 nominal 20.955；`M20x1.5`/`Tr20x2` 仍走 custom 且不被破坏。
5. `unknown_and_non_canonical_bspt_names_are_hole_thread_refusals`：
   `R1/16`、`R1/2x`、`R`、`R1.1/4`、`R1/2-14`、`r1/16`、`Rx1`、`R1/2x1`、`R21/2`、`R-1/2` →
   `hole.thread:` 且含 `BSPT taper pipe thread`、R1/8/R1-1/2/R2；explicit 与 POINT 均拒绝。

### 2.3 前端 `apps/desktop-ui/test/mechanical-hole-bspt-thread.test.ts`（210 行，6 项）

1. `the nine BSPT pipe rows mirror the host table and total 67 standards`：
   `BSPT_THREADS` 9 行与 Host 表逐值相等；`THREAD_STANDARDS.length===67`；末 9 名为 R 表；
   `threadStandard('R1/2'/'R1/8'/'R1-1/4'/'R1-1/2'/'R2')` 字段；`metricThread`/`inchThread`/
   `pipeThread` 对 R 返回 null，`bsptThread` 命中 R、对 `G1/2` 返回 null；G/R 分表
   （`G1/2` 19、`R1/2` 18.5）。
2. `bspt names resolve case-insensitively and refuse non-canonical spellings`：
   9 组大小写/空白命中；`R1/16`/`R1/2x`/`R`/`R1.1/4`/`R1/2-14`/`Rx1`/`R1/2x1`/`R21/2`/`R-1/2` 返回 null；
   `G1/2`、M/Tr 仍解析；`customMetricThread('R1/2')`/`customTrapezoidalThread('R1/2')` 为 null。
3. `the hole builder accepts bspt standards only at their tap drill`：
   9 项 `holeCommand` 输出 `HOLE 0 0 <tapDrill> 5 THREAD <name>`；小写输入写规范名；错底孔返回 null；
   `R1/2` 用 19 返回 null、用 18.5 输出 `THREAD R1/2`；`G1/2` 19 仍输出 `THREAD G1/2`；
   `POINT`/`FACE`/CBORE/CSINK 组合。
4. `the hole argument grammar admits bspt names and refuses damaged ones`：
   9 个接受输入（含小写/POINT/FACE/CBORE/CSINK）、7 个拒绝输入（R1/16、R1/2x、R、R1.1/4、R1/2-14 等）。
5. `the hole tray panel select covers 67 names and fills the tap drill`：
   源码仍 `THREAD_STANDARDS.map`、option、`setThread(standard.name)`、`setDiameter(String(standard.tapDrill))`；
   面板不直接引用 `BSPT_THREADS`；67 项。
6. `the hole hints mention the BSPT taper pipe names without new keys`：
   英/中 `hole.hint` 含完整 R 名单；双语键集合相等且键数各为 11106。

## 3. 主控验证命令（NOT RUN）

```bash
cargo test -p cad-app --lib hole
cargo test -p cad-ui-core --lib hole
cargo check -p cad-app -p cad-ui-core --all-targets --locked
cargo clippy -p cad-domain -p cad-db -p cad-store-zip -p cad-app -p cad-ui-core -p cad-host -p cad-constraint -p cad-connector-acadrust -p cad-kernel-solidcore -p cad-cli-tools --all-targets --locked -- -D warnings
cargo fmt --all -- --check
(cd apps/desktop-ui && npm test && npm run build)
python3 scripts/check-i18n.py
python3 scripts/check-file-size.py
python3 scripts/check-file-naming.py
python3 scripts/check-command-docs.py
python3 scripts/check-architecture.py
```

## 4. 风险点 / 边界

- `thread.rs` 764→836 行、`hole_grammar.rs` 593→627、`hole.ts` 341→375、
  `mechanical-hole.test.ts` 994→996，均 ≤1000 但后者距上限仅 4 行；后续轮次断言应进新测试文件。
- 新增 `BSPT_THREADS` 复用 `PipeThread` 结构，与 `PIPE_THREADS` 分表；G/R 同名不同底孔
  （`G1/2` 19.0 vs `R1/2` 18.5）由各自表项独立校验，无合并/覆盖。
- `BSPT` 表与 `BSPP` 表具有相同 `nominal`（如 `R1/2` 与 `G1/2` 均 20.955），装饰构造圆半径
  均为 `nominal/2`；差异只体现在底孔校验与规范名，不能通过构造圆区分。
- 错误消息两处（host `thread.rs` 与 grammar `hole_grammar.rs`）已同步追加 R 名单；测试断言
  保持旧 M/Tr/G 子串并追加 R，避免遗漏任一处的文案偏差。
- 本轮未运行任何验证命令；`cargo fmt --check` 的最终格式与 `clippy -D warnings` 由主控确认。

## 主控验证（2026-12-29）

- `cargo fmt --all` 格式化 `hole_thread_bspt.rs`/`hole_bspt_thread_arguments.rs`；`cargo fmt --all -- --check` 通过。
- 主控验证：`cad-app --lib hole` 224 passed、`cad-ui-core --lib hole` 52、`cad-app --lib` 5530 / 3 ignored、`cad-ui-core --lib` 1632 / 1 ignored、10-crate clippy、fmt、`npm test` 6785 / 0 failed（含 tsc）、`npm run build` OK、门禁（i18n 11106、file-size 7521、architecture 42）通过。
