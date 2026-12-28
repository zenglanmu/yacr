# 机械设计域能力复刻第 266 轮 lane 记录（`gthread`，2026-12-28）

分支 `solidworks/r266-gthread`（基于 main `fce8b30e2`，含前 265 轮全部工作）。
本文件是子智能体 lane 的实现与测试设计记录；**本轮 lane 未运行任何 cargo / npm / tsc /
门禁 / 截图命令，所有验证均为 NOT RUN**，由主控在工作树运行后回填结果。

## 1. 目标与实现

`HOLE ... THREAD` 的标准螺纹表从 49 项（26 公制 + 23 英寸）增至 **58 项**（26 公制 + 23 英寸 +
9 BSPP/ISO 228 平行管螺纹 G 系列）；自定义 `M<major>x<pitch>` / `Tr<major>x<pitch>` 行为保持不变。
无新命令 ID、无 schema / `.ymodel` minor 变更、无插件 / 依赖新增、i18n 键数保持 **11106**。

### 1.1 BSPP（ISO 228）G 表数据

| 规范名 | 公称（大径）mm | 推荐底孔 mm |
|---|---:|---:|
| `G1/8` | 9.728 | 8.8 |
| `G1/4` | 13.157 | 11.8 |
| `G3/8` | 16.662 | 15.25 |
| `G1/2` | 20.955 | 19.0 |
| `G3/4` | 26.441 | 24.5 |
| `G1` | 33.249 | 30.75 |
| `G1-1/4` | 41.910 | 39.0 |
| `G1-1/2` | 47.803 | 44.0 |
| `G2` | 59.614 | 56.0 |

- Host 单源：`crates/cad-app/src/app_hole/thread.rs` 新增 `PipeThread`（`{name, nominal, tap_drill}`，
  与既有 `MetricThread`/`InchThread` 结构同款）与 `PIPE_THREADS: [PipeThread; 9]`；
  `thread_standard` 依次查公制 → 英制 → 管螺纹，返回 `(canonical name, nominal, tap_drill)`。
- 匹配规则：三张表均为 `eq_ignore_ascii_case(name.trim())`。G 名只接受规范斜杠/连字符拼写及
  `G`/`g` 大小写变体（`g1/2` → 规范名 `G1/2`）；`G1/16`、`G1/2x`、`G`、`G1.1/4`、`G1/2-14`、
  `Gx1` 等不在表中，`thread_standard` 返回 `None`，随后 custom 解析（`M`/`Tr` 前缀）也不命中，
  得到 `hole.thread`；G 名不会进入自定义 M/Tr 解析，M/Tr/G 互斥。
- 底孔校验：主孔直径必须等于 `tap_drill`（容差 `1e-6`，与现有标准一致），否则
  `hole.thread_standard`（文案沿用 `"{canonical} needs the {:.2} tap-drill hole diameter, got {:.2}"`）；
  校验先于选择/内核调用，零写入零 kernel 调用。
- 装饰构造圆：半径 = `nominal / 2`（公称大径的一半），仍为孔顶面世界 +Z 的构造 `CIRCLE`，
  装饰 `hole.thread` 诊断文案不变（`cosmetic thread Ø{nominal} (construction circle) at the hole top`）。
- 错误文案：`hole.thread` 的可用名单追加 `a BSPP parallel pipe thread G1/8, G1/4, G3/8, G1/2,
  G3/4, G1, G1-1/4, G1-1/2, G2`（grammar 与 host 两处）；原 M36x3 / 1-1/4-12 / 自定义 M/Tr 说明保持。

### 1.2 文件改动与行数

| 文件 | 行数 | 改动 |
|---|---:|---|
| `crates/cad-app/src/app_hole/thread.rs` | 680 → **764** | `PipeThread` + `PIPE_THREADS`（9 项）；`pipe_thread`/`thread_standard` 扩展；模块文档 58 项；`hole.thread` 名单加 G |
| `crates/cad-app/src/app_hole.rs` | 891（不变） | 仅顶层文档：49→58，说明 `PIPE_THREADS` 9 项、G 规则、自定义不命中 G |
| `crates/cad-app/src/command_payload/payload_extra/hole.rs` | 不变 | `HoleInput` 文档：标准表加 9 个 BSPP 名 |
| `crates/cad-ui-core/src/session/commands/hole_grammar.rs` | 560 → **593** | `PIPE_THREAD_NAMES`（9 项）；`pipe_thread_name`；`thread_standard_name` 兜底；`parse_thread` 错误名单加 G；文档 |
| `crates/cad-ui-core/src/session/drawing_arguments/hole_argument.rs` | 不变 | 顶层文档：标准名加 BSPP 9 项 |
| `crates/cad-ui-core/i18n/en.json` / `zh-CN.json` | 键数 11106 不变 | 仅 `hole.hint` 名单追加 BSPP G1/8..G2（英文 `; BSPP parallel pipe ...`、中文 `；BSPP 平行管螺纹 ...`） |
| `apps/desktop-ui/src/domains/mechanical/hole.ts` | 312 → **341** | 新增 `PIPE_THREADS`（9 项）、`pipeThread`；`THREAD_STANDARDS` 26+23+9=58；`threadStandard` 通过总表大小写不敏感命中 G；`holeCommand` 复用 `threadStandard` 自动校验主孔=tapDrill；注释 |
| `apps/desktop-ui/src/commands/argument-hole-grammar.ts` | 113 → **122** | `PIPE_THREAD_NAMES` + `isThreadValue` 接受 G（大小写不敏感）；注释 |
| `apps/desktop-ui/src/domains/mechanical/HolePanel.tsx` | 281 → **282** | 仅注释（下拉仍 `THREAD_STANDARDS.map`，自动 58 项；选择标准填 thread=规范名、diameter=tapDrill 的既有逻辑不变） |
| `crates/cad-app/src/tests/drawing/mod.rs` | 734 → **736** | 注册 `mod hole_thread_pipe;` |
| `crates/cad-ui-core/src/session/tests/tests_commands.rs` | 126 → **127** | 注册 `mod hole_pipe_thread_arguments;` |
| `AGENTS.md` | 1 句 | 第 348 行 HOLE THREAD 句：49→58，列 BSPP G 表数据/底孔容差/装饰圆半径/大小写与连字符规则/G 不进自定义 M/Tr |
| 新 `crates/cad-app/src/tests/drawing/hole_thread_pipe.rs` | **294** | Host BSPP 合同测试 5 项 |
| 新 `crates/cad-ui-core/src/session/tests/tests_commands/hole_pipe_thread_arguments.rs` | **220** | 语法层 BSPP 合同测试 5 项 |
| 新 `apps/desktop-ui/test/mechanical-hole-pipe-thread.test.ts` | **187** | 前端 BSPP 测试 6 项 |

未触碰 998/999/989/984/968/957/900/859 等边缘文件；`apps/desktop-ui/test/mechanical-hole.test.ts`
992 → **994** 行（仍 ≤1000）。

### 1.3 旧测试同步（旧 → 新，逐个）

| 文件 | 旧 | 新 |
|---|---|---|
| `crates/cad-app/src/tests/drawing/hole_thread_standard_more.rs` | 文档 “all 49 standard designations (26 ... plus 23 ...)" | “all 58 ... (26 ... 23 ... 9 BSPP ...)"，注明 r266 BSPP；新增 `PIPE` 镜像（9 项） |
| 同上 | `all_forty_nine_standard_threads_accept_their_tap_drill_and_append_the_nominal_circle`，循环 `METRIC.chain(INCH)` | `all_fifty_eight_standard_threads_accept_their_tap_drill_and_append_the_nominal_circle`，循环 `METRIC.chain(INCH).chain(PIPE)` |
| 同上 | `all_forty_nine_standard_threads_refuse_a_wrong_tap_drill_outside_the_tolerance`，循环 `METRIC.chain(INCH)` | `all_fifty_eight_standard_threads_refuse_a_wrong_tap_drill_outside_the_tolerance`，循环 `METRIC.chain(INCH).chain(PIPE)` |
| 同上 | `the_new_tables_cover_every_r184_addition_with_its_exact_tap_drill`；`assert_eq!(METRIC.len() + INCH.len(), 49)` | `the_tables_cover_every_listed_addition_with_its_exact_tap_drill`；新增 PIPE 逐项断言、`PIPE.len()==9`、`26+23+9==58` |
| 同上 | `new_standards_are_case_insensitive_and_report_the_canonical_name` 14 组 | 追加 9 个 G 大小写/规范名错误文案用例（`g1/8`→`G1/8`、`G1-1/2`、`g2` 等） |
| 同上 | 未知名单 `[M22, 1-1/2-6, 3/4-8, 1-1/4-8]`；消息只断 M36x3 / 1-1/4-12 | 追加 `G1/16`、`G1.1/4`；追加 `text.contains("G1-1/2")` |
| `crates/cad-app/src/tests/drawing/hole_thread_custom.rs` | 文档 “outside the 49-name standard tables” | “outside the 58-name standard tables” |
| `crates/cad-app/src/tests/drawing/hole_thread_trapezoidal.rs` | 文档 “outside the 49-name standard tables” | “outside the 58-name standard tables” |
| `crates/cad-ui-core/.../hole_thread_fine_arguments.rs` | 测试名 `...all_forty_nine_standard_names...`；`assert_eq!(metric.len() + inch.len(), 49)` | 测试名 `...all_fifty_eight_standard_names...`；新增 `pipe: [(&str, f64); 9]`，`assert_eq!(metric.len() + inch.len() + pipe.len(), 58)`，循环追加 `pipe`；新增最大 `G2` 解析断言（`thread_standard=="G2"`, `thread_nominal==59.614`） |
| 同上 | 2 处错误消息子串 `"M36x3, or a unified inch ... 1-1/4-12"` | `"M36x3, a unified inch ... 1-1/4-12, a BSPP parallel pipe thread G1/8, ..., G2"` |
| `crates/cad-ui-core/.../hole_thread_arguments.rs` | 1 处错误消息子串同上 | 同步为含 BSPP G 名单的新文案 |
| `crates/cad-ui-core/.../hole_custom_thread_arguments.rs` | 1 处错误消息子串同上 | 同步为含 BSPP G 名单的新文案 |
| `apps/desktop-ui/test/mechanical-hole.test.ts` | `THREAD_STANDARDS.length === 49`；名字序列 = metric+inch；注释/断言文案 49-name；两条 “all 49 standards” 描述 | `58`（`26 metric plus 23 unified inch plus 9 BSPP pipe`）；导入 `PIPE_THREADS`，名字序列追加 `...PIPE_THREADS.map(...)`；`58-name`；两条描述改 “all 58 standards”（hint 内旧 49 项连续子串仍保持，末尾追加 BSPP） |
| `apps/desktop-ui/test/mechanical-hole-custom-thread.test.ts` | 标题 “stay 49 names”；`length === 49`；面板标题 “49-name” | “stay 58 names”；`length === 58`；面板标题 “58-name” |
| `apps/desktop-ui/test/mechanical-hole-trapezoidal-thread.test.ts` | 同上 49 | 同上 58 |
| `apps/desktop-ui/test/mechanical-hole-sharp.test.ts` | `THREAD_STANDARDS.length === 49` | `58`（26 metric plus 23 unified inch plus 9 BSPP pipe） |

## 2. 新测试矩阵（NOT RUN）

### 2.1 Host `crates/cad-app/src/tests/drawing/hole_thread_pipe.rs`（294 行，5 项）

1. `all_nine_bspp_pipe_threads_accept_their_tap_drill_and_append_the_nominal_circle`：
   9 项在各自底孔通过；revision +1、stored shell 7、内核调用、构造圆半径 `nominal/2`、
   outcome objects `[BODY, circle]`、`hole.thread` 对象与逐字文案（`Ø9.728`…`Ø59.614`）。
2. `bspp_pipe_threads_refuse_the_wrong_tap_drill_with_zero_writes`：
   9 项底孔 +1e-5 → `hole.thread_standard`、含规范名、无 revision/实体/undo/kernel/circle；
   `G1/2` 18.9 → 精确消息 `hole.thread_standard: G1/2 needs the 19.00 tap-drill hole diameter, got 18.90`。
3. `bspp_pipe_names_are_case_insensitive_and_report_the_canonical_name`：
   9 组大小写/空白输入成功；错底孔（nominal−0.5）后错误消息报规范名（`g1/2`→`G1/2` 等）并零写入。
4. `bspp_pipe_tap_drill_tolerance_is_one_micrometre`：
   `G1/2` 19.0+5e-7 成功，19.0+2e-6 拒绝 `hole.thread_standard`。
5. `bspp_pipe_unknown_names_are_hole_thread_refusals_and_never_enter_custom_parsers`：
   `G1/16`、`G1/2x`、`G`、`G1.1/4`、`G1/2-14`、`g1/16`、`Gx1`、`G1/2x1` → `hole.thread:`、
   含 `unknown thread designation` 与 G 名单（G1/8/G1-1/2/G2）、零写入/无 kernel/无 circle。

### 2.2 cad-ui-core `.../hole_pipe_thread_arguments.rs`（220 行，5 项）

1. `pipe_threads_parse_on_all_three_forms_with_canonical_case`：
   `1 2 19 12 THREAD G1/2`、`1 2 19 THROUGH THREAD g1/2`、CBORE 组合、`POINT`/`FACE` 形式；
   `thread_standard=="G1/2"`、`thread_nominal==20.955`、form 标志正确。
2. `all_nine_bspp_pipe_names_parse_with_their_nominal_and_form_flags`：
   9 项 × explicit/POINT/FACE；`THROUGH` 保持 `depth=None`；`CSINK 24 90 THREAD g1/2` 规范化。
3. `pipe_name_case_variants_are_accepted_and_canonicalised`：
   9 组 `g1/8`/` g1/4 `…`g2` 在 explicit/POINT 上规范化。
4. `pipe_threads_never_enter_the_custom_metric_or_trapezoidal_parsers`：
   `G1/2` 走表（`Some("G1/2")`）；`M20x1.5`/`Tr20x2` 仍走 custom 且不被破坏。
5. `unknown_and_non_canonical_pipe_names_are_hole_thread_refusals`：
   `G1/16`、`G1/2x`、`G`、`G1.1/4`、`G1/2-14`、`g1/16`、`Gx1`、`G1/2x1`、`G21/2` →
   `hole.thread:` 且含 `BSPP parallel pipe thread`、G1/8/G1-1/2/G2；explicit 与 POINT 均拒绝。

### 2.3 前端 `apps/desktop-ui/test/mechanical-hole-pipe-thread.test.ts`（187 行，6 项）

1. `the nine BSPP pipe rows mirror the host table and total 58 standards`：
   `PIPE_THREADS` 9 行与 Host 表逐值相等；`THREAD_STANDARDS.length===58`；末 9 名为 G 表；
   `threadStandard('G1/2'/'G1/8'/'G1-1/4'/'G1-1/2'/'G2')` 字段；`metricThread`/`inchThread` 对 G 返回 null。
2. `pipe names resolve case-insensitively and refuse non-canonical spellings`：
   7 组大小写/空白命中；`G1/16`/`G1/2x`/`G`/`G1.1/4`/`G1/2-14`/`Gx1`/`G1/2x1`/`G21/2`/`G-1/2` 返回 null；
   M/Tr 仍解析；`customMetricThread('G1/2')`/`customTrapezoidalThread('G1/2')` 为 null。
3. `the hole builder accepts pipe standards only at their tap drill`：
   9 项 `holeCommand` 输出 `HOLE 0 0 <tapDrill> 5 THREAD <name>`；小写输入写规范名；错底孔返回 null；
   `POINT`/`FACE`/CBORE/CSINK 组合。
4. `the hole argument grammar admits pipe names and refuses damaged ones`：
   9 个接受输入（含小写/POINT/FACE/CBORE/CSINK）、7 个拒绝输入（G1/16、G1/2x、G、G1.1/4、G1/2-14 等）。
5. `the hole tray panel select covers 58 names and fills the tap drill`：
   源码仍 `THREAD_STANDARDS.map`、option、`setThread(standard.name)`、`setDiameter(String(standard.tapDrill))`；
   面板不直接引用 `PIPE_THREADS`；58 项。
6. `the hole hints mention the BSPP parallel pipe names without new keys`：
   英/中 `hole.hint` 含完整 G 名单；双语键集合相等（键数保持 11106）。

## 3. 主控验证命令（NOT RUN）

```bash
cargo test -p cad-app --lib thread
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

- `thread.rs` 680→764 行、`hole_grammar.rs` 560→593、`hole.ts` 312→341、
  `mechanical-hole.test.ts` 992→994，均 ≤1000 但后者距上限仅 6 行；后续轮次断言应进新测试文件。
- 新增 `PipeThread` 结构而非复用 `ThreadSpec`（现有仓库无 `ThreadSpec` 类型，实际为
  `MetricThread`/`InchThread`）；字段仍是 `name`/`nominal`/`tap_drill`，与任务语义一致。
- 仅按任务数据收录推荐底孔值；未引入 BSPP 公差/螺距几何（与既有 M/Tr 一样只做底孔校验与
  装饰构造圆，真实螺旋切削仍无）。
- `G` 名严格按规范拼写（斜杠/连字符），`G1.1/4`、无斜杠等会被拒绝；`G1/2`/`g1/2` 规范化；
  若后续需要宽松分数形式须另开轮次。
- Host `validate_thread` 对标准名（含 G）不校验 `thread_nominal` 是否等于表内公称（沿用既有
  M/Tr 标准路径行为），只在 grammar/前端填充时取表内 `nominal`；直接构造错误 payload 时
  `thread_nominal` 仍按通用 finite/positive/≤1e6/大于主孔规则校验。
- 尚未运行：本 lane 的全部 cargo/npm/tsc/门禁/截图；证据边界由主控验证后回填。

## 主控验证修正（2026-12-29）

- `hole_pipe_thread_arguments.rs` 首个 G1/2 explicit 期望遗漏 `diameter: 19.0`（`..base()` 提供 7.0），补 `diameter: 19.0`；`cargo fmt --all` 格式化 `hole_thread_pipe.rs`/`tests_commands.rs`/`hole_pipe_thread_arguments.rs`。
- 主控验证：`cad-app --lib hole` 218 passed、`cad-ui-core --lib hole` 47、`cad-app --lib` 5524 / 3 ignored、`cad-ui-core --lib` 1627 / 1 ignored、10-crate clippy、fmt、`npm test` 6779 / 0 failed（含 tsc）、`npm run build` OK、门禁（i18n 11106、file-size 7518、architecture 42）通过。
