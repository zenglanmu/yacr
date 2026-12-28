# 机械设计域能力复刻第 262 轮：`HOLE ... THREAD` 自定义公制梯形螺纹 `Tr<major>x<pitch>`（lane `trthread`，2026-12-28）

**验证状态：NOT RUN。** 本 lane 只编辑文件并执行 `git status`/`git diff`/`git commit`（以及仅针对本轮
修改文件的 `rustfmt` 格式化），未运行任何 `cargo test` / `cargo check` / `cargo build` / `cargo clippy`、
`npm test` / `npm run build` / `tsc`、截图或其它构建/运行验证；下列测试与门禁结果由主控在合并后运行并记录。

分支：`solidworks/r262-trthread`；基线：`main` `68d664ecf`（含前 261 轮）。

## 1. 改动文件

| 文件 | 变化 |
|---|---|
| `crates/cad-app/src/app_hole/thread.rs` | 640→**680 行**：抽出 `custom_pair` 共享 `<major>x<pitch>` 校验；新增 `custom_trapezoidal`（`Tr`/`TR`/`tr` 前缀、`x`/`X`，规范化 `Tr<major>x<pitch>`，底孔 `major - pitch`）；`validate_thread` 在标准表与自定义 M 之后解析 Tr，消息按 family 输出 `custom metric` / `custom trapezoidal`；未知螺纹错误文案追加 `Tr<major>x<pitch>` |
| `crates/cad-app/src/app_hole.rs` | 891 行（仅模块文档）：自定义螺纹句追加 Tr 与规范化前缀说明 |
| `crates/cad-app/src/command_payload/payload_extra/hole.rs` | 107 行（仅文档注释）：`thread_standard` 说明追加 `Some("Tr10x2")` 与 Tr 规则 |
| `crates/cad-ui-core/src/session/commands/hole_grammar.rs` | 529→**560 行**：抽出 `custom_thread_pair`；新增 `custom_trapezoidal_thread`；`parse_thread` 在自定义 M 之后回退 Tr；未知错误文案追加 `Tr<major>x<pitch>` |
| `crates/cad-ui-core/src/session/drawing_arguments/hole_argument.rs` | 41 行（仅模块文档）：追加 Tr 说明 |
| `apps/desktop-ui/src/domains/mechanical/hole.ts` | 289→**312 行**：新增 `customTrapezoidalThread`；`threadStandard` 在 49 项标准表与自定义 M 之后回退 Tr；`holeCommand` 复用 `threadStandard`（主孔直径 = `major - pitch` 校验自动生效）；注释同步 |
| `apps/desktop-ui/src/commands/argument-hole-grammar.ts` | 101→**113 行**：抽出 `isCustomPairThread`，新增 `isCustomTrapezoidalThread` 并纳入 `isThreadValue` 语法门 |
| `apps/desktop-ui/src/domains/mechanical/HolePanel.tsx` | 278→**281 行**（仅注释）：说明自定义 M/Tr 直接在螺纹文本框输入、不进入标准下拉 |
| `crates/cad-app/src/tests/drawing/hole_thread_trapezoidal.rs` | 新增 **433 行**：6 个 HOLE THREAD Tr 契约测试（见 §4） |
| `crates/cad-app/src/tests/drawing/mod.rs` | 715→**717 行**：注册 `mod hole_thread_trapezoidal` 及注释 |
| `crates/cad-ui-core/src/session/tests/tests_commands/hole_trapezoidal_thread_arguments.rs` | 新增 **167 行**：4 个类型化参数契约测试（见 §4） |
| `crates/cad-ui-core/src/session/tests/tests_commands.rs` | 125→**126 行**：注册 `mod hole_trapezoidal_thread_arguments` |
| `apps/desktop-ui/test/mechanical-hole-trapezoidal-thread.test.ts` | 新增 **220 行**：9 个前端测试（见 §4） |
| `crates/cad-ui-core/i18n/en.json` / `zh-CN.json` | 各自 `hole.hint` 追加自定义梯形螺纹说明，键数保持 **11105/11105** |
| `AGENTS.md` | HOLE THREAD 句追加自定义梯形螺纹 `Tr<公称直径>x<螺距>`、大小写/范围/规范化名 |
| `docs/validation-mechanical-ui-r262-trthread.md` | 本文件（NOT RUN） |

无新命令 ID/参数/schema/minor/插件/依赖/i18n 键；`docs/compatibility.md` 与
`docs/mechanical-command-target.md` 由主控更新。

## 2. 语义与规范化

- 语法：`Tr<公称直径>x<螺距>`，前缀 `Tr`/`TR`/`Tr` 任意大小写（`T`/`t` + `r`/`R`），分隔符 `x`/`X`；
  在标准表查找与自定义公制 `M` 解析之后回退解析（表优先，M/Tr 互斥，`MTr...`/`TrM...` 均拒绝）。
- 数字：与自定义 M 相同的窄十进制解析 `[+-]?digits[.digits]`（无指数、无裸 `.`/`5.`、溢出非有限拒绝）；
  公称与螺距为正的有限数，`pitch < major`，两者 ≤ `1_000_000`（`HOLE_MAX_THREAD_NOMINAL`/`HOLE_MAX_DEPTH`）。
- 规范化：`Tr<canonical major>x<canonical pitch>`（`T` 大写、`r` 小写、`x` 小写；去多余前导/尾随零，
  Rust `f64` Display 与前端 `canonicalNumber` 均无指数）。例如 `tr10X2`/`TR10.0x2.00` → `Tr10x2`。
- 底孔（tap-drill）：`公称直径 - 螺距`，容差 `1e-6`；主机校验主孔 `diameter` 等于该值
  （否则 `hole.thread_standard`，零写入）；`thread_nominal` 必须等于公称直径（容差 `1e-6`，否则
  `hole.thread`）；数字/标准旧路径逐字不变。
- 装饰构造圆：半径 = 公称直径/2（`Tr10x2` → 半径 5、底孔 8；`Tr6x1` → 3/5；`Tr20x3` → 10/17），
  既有 `hole.thread` 成功诊断文字不变。
- 标准表：`METRIC_THREADS` 26 + `INCH_THREADS` 23 = **49** 项逐字不变；Tr 不进入任何标准表；
  HolePanel 标准下拉仍为 49 项，自定义 M/Tr 仍走螺纹文本框；`threadStandard` 返回
  `{ name, nominal, tapDrill }`（如 `{ name: 'Tr10x2', nominal: 10, tapDrill: 8 }`）。
- 错误项映射：非法 Tr（`Tr10`、`Tr10x`、`Tr10x12`、`Tr10x10`、`Tr0x2`、`Tr10x0`、`Tr10x-1`、
  `Tr10xabc`、`Tr10x1e2`、`MTr10x2`、`TrM10x2` 等）在语法层/主机解析层均为 `hole.thread`
  （未知螺纹文案包含 `Tr<major>x<pitch>`）；主孔直径不等于底孔为 `hole.thread_standard`；
  `thread_nominal` 不等于公称直径为 `hole.thread`；前端 `threadStandard` 返回 `null`、
  `holeCommand` 返回 `null`，HolePanel 仍走既有 `hole.thread_standard_invalid` / `hole.thread_invalid`。

## 3. 旧测试同步

无旧测试需要修改（旧 M/标准/数值/提示断言全部保留并通过新代码路径）。旧行为逐字保持：
`M<major>x<pitch>` 自定义（`M7x1` 错误消息保持 `custom metric designation`）、49 项标准表、
数值 `THREAD <nominal>` 无底孔校验、`THREAD` 省略旧行为、`hole.hint` 旧断言子串（`自定义公制`、
`custom metric`、49 项列表）均未被破坏；新语义由新测试文件固定。

## 4. 新测试矩阵

### Host 集成（`crates/cad-app/src/tests/drawing/hole_thread_trapezoidal.rs`）

1. `hole_trapezoidal_thread_cuts_like_numeric_thread_and_adds_the_nominal_circle`：
   `Tr10x2`（底孔 8）与数值 `THREAD 10` 的 fake modeler 切削请求逐项相等；一次 revision、追加一个
   构造圆（半径 5、圆心 `[0.5,0.5,1.0]`、layer 0/model/`AcDbCircle`/`render_attributes.construction`）；
   诊断 `cosmetic thread Ø10 (construction circle) at the hole top`；`outcome.objects` 为 replaced body + circle；undo 移除圆。
2. `hole_trapezoidal_thread_supports_other_sizes_and_canonicalises`：
   `Tr6x1`（底孔 5、圆半径 3）、`Tr20x3`（底孔 17、圆半径 10）成功；`TR10.0x2.00`/`tr6X1`/`tR10.0X2.00`
   错底孔报 `hole.thread_standard: Tr10x2/Tr6x1 needs the 8.00/5.00 tap-drill hole diameter, got 0.50`，
   零 kernel/零圆；`tR10.0X2.00` 在底孔 8 成功且圆半径 5。
3. `hole_trapezoidal_thread_refuses_the_wrong_tap_drill_with_zero_writes`：
   `Tr10x2`@9/7、`Tr6x1`@8、`Tr20x3`@16 → `hole.thread_standard`，revision 不变、无 kernel、无圆；
   精确 `hole.thread_standard: Tr10x2 needs the 8.00 tap-drill hole diameter, got 9.00`。
4. `hole_trapezoidal_thread_tolerance_and_unknown_or_inconsistent_payloads`：
   底孔 8.0000005 在 1e-6 内成功；拒绝矩阵 `Tr10`/`Tr10x`/`Tr10x12`/`Tr10x10`/`Tr0x2`/`Tr10x0`/
   `Tr10x-1`/`Tr10xabc`/`Tr10x1e2`/`MTr10x2`/`TrM10x2`/`bogus` → `hole.thread` 且含 `Tr<major>x<pitch>`，
   零 revision/无 undo/无 kernel/无圆；`thread_nominal` 11 对 `Tr10x2` 精确
   `hole.thread: thread nominal 11 does not match the custom trapezoidal designation Tr10x2 (nominal 10)`；
   `thread_nominal: None` 精确 `hole.thread: the custom trapezoidal designation Tr10x2 needs its major diameter as the thread nominal`。
5. `hole_trapezoidal_thread_works_for_the_point_and_face_forms`：
   `HOLE POINT`（点 `(0.75,0.25,99)` → 圆心 `[0.75,0.25,1.0]`、半径 5）；`HOLE FACE`（20×20 顶面质心
   `[10,10,1.0]`、半径 5），对象为 replaced body + circle。
6. `hole_trapezoidal_thread_keeps_standard_precedence_and_the_numeric_path`：
   `M10x1.25` 标准底孔 8.8 优先于 `major - pitch` 8.75（8.75 报 `hole.thread_standard`）；数值
   `THREAD 10`@直径 5 成功（无底孔校验）且圆半径 5；数值 10@直径 10 报 `hole.thread_diameter`。

### Host 语法（`crates/cad-ui-core/src/session/tests/tests_commands/hole_trapezoidal_thread_arguments.rs`）

1. `hole_trapezoidal_thread_parses_on_all_three_forms_and_canonicalises`：
   explicit `1 2 8 5 THREAD Tr10x2`、`tr10.0X2.00`→`Tr10x2`、CBORE 后 `TR6.0x1.000`→`Tr6x1`、POINT/FACE 形式。
2. `hole_trapezoidal_thread_keeps_the_table_first_and_old_paths`：标准 `M6`/`M10x1.25`/`#4-40`/`1/4-20`、
   自定义 M `M7x1`、数值 `THREAD 10` 旧路径不变。
3. `hole_trapezoidal_thread_accepts_the_length_bounds`：`Tr1000000x999999` 接受，`HOLE_MAX_DEPTH == 1_000_000.0`。
4. `hole_trapezoidal_thread_refuses_malformed_and_out_of_range_tokens`：21 个非法 token（含三种形式、
   CBORE 后、`MTr`/`TrM`、超限、指数、2x 分隔、残留点）→ `hole.thread` 且含 `M<major>x<pitch>` 与
   `Tr<major>x<pitch>`，`got Tr10x12`。

### 前端（`apps/desktop-ui/test/mechanical-hole-trapezoidal-thread.test.ts`）

1. 标准表 26/23/49 不变且 Tr 不入表；`threadStandard` 对 `Tr10x2`/`tr10X2`/`TR10.0x2.00` 返回
   `{name:'Tr10x2', nominal:10, tapDrill:8}`，`Tr6x1` tapDrill 5、`Tr20x3` tapDrill 17；标准 `M10x1.25` 仍 8.8。
2. `customTrapezoidalThread` 规范化/底孔：`Tr10x2`、`tr10X2`、`TR10.0x2.00`、`Tr6x1`、`Tr20x3`、`Tr+10x+2`。
3. 23 个非法 token（含 `Tr10x12`、`Tr10x10`、`Tr10xabc`、`Tr10x1e0`、`MTr10x2`、`TrM10x2` 等）→ null。
4. `holeCommand` 生成 `THREAD Tr10x2`/`Tr6x1`/`Tr20x3`（explicit/POINT/FACE/CBORE），大小写与尾零规范化。
5. 错底孔 `Tr10x2`@9/7、`Tr6x1`@8、`Tr20x3`@16/8 → null。
6. 数值 `8`@直径 5 旧路径保留；数值 8@直径 8 拒绝；非法 Tr token → null。
7. 语法门 `isHoleArgument` 准入 8 个 Tr 形式、拒绝 14 个非法/交叉 token。
8. HolePanel 仍 `THREAD_STANDARDS.map` 49 项、无独立 Tr 选择器。
9. `hole.hint` en 含 `Tr<major>x<pitch>`/`custom metric trapezoidal`、zh 含 `Tr<公称直径>x<螺距>`/
   `自定义梯形螺纹`；zh/en 键集一致。

## 5. 主控验证命令（待运行）

```bash
cargo test -p cad-app --lib thread --locked
cargo test -p cad-app --lib hole --locked
cargo test -p cad-ui-core --lib hole --locked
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

## 6. 风险点

- 本轮未运行任何编译/测试；Rust 类型推断（`family: &'static str`）、前端 TS 可剥离语法与新测试预期
  需主控验证后确认。
- 前端 `holeCommand` 的 1e-6 容差与宿主一致；浮点边界（如 `Tr10x2` 底孔 8）依赖既有比较。
- Tr 与 M 前缀互斥依赖现有的“先剥离前缀、数字解析”路径；`MTr...`/`TrM...` 已有测试固定。
- 标准表保持 49 项、i18n 键数保持 11105；`hole.hint` 文案仅追加 Tr 说明，未新增键。
- `hole.thread` 未知螺纹消息文案追加了 Tr 子句（M 旧测试依赖的子串保留），依赖整句精确匹配的
  外部消费者（本仓库内无）可能需同步；宿主集成中的自定义 M 精确消息未变。
- 未触及 `docs/compatibility.md`/`docs/mechanical-command-target.md`（主控更新）。

## 主控验证（2026-12-29）

- `cargo fmt --all`（与另一并行 lane 合并后）通过；`cad-app --lib hole` 213 passed、`cad-ui-core --lib hole` 42 passed、`npm test` 6772 / 0 failed（含 tsc）、`npm run build` OK、`cad-app --lib` 5498 / 3 ignored、`cad-ui-core --lib` 1620 / 1 ignored、10-crate clippy、门禁（i18n 11105、file-size 7505、architecture 42）通过。
