# 验证记录：机械设计域第 210 轮 — 前端命令行 `ARGUMENT_COMMANDS` 补齐（lane `frontendbomgrammar`）

分支：`solidworks/r210-frontendbomgrammar`（工作树
`/home/zenglanmu/sources/rust/yacr-worktrees/r210-frontendbomgrammar`，基于 main `c3dc660db`，
含第 209 轮全部工作）。

**本 lane 的 `cargo test`、`cargo check`、`cargo build`、`cargo clippy`、`cargo fmt --all -- --check`、
`npm test`、`npm run build`、`tsc`、门禁脚本与截图全部 NOT RUN**：只编辑了源码、测试与文档，所有验证由主控
统一运行。运行事实全部 **NOT VERIFIED**。本 lane 未改 Rust、依赖/patch、schema/minor、命令 ID、i18n、
`command-domains.ts`、`command-text.ts`；无新增命令名/i18n 键。

## 1. 本 lane 文件

| 文件 | 内容 |
|---|---|
| `apps/desktop-ui/src/commands/argument-bom-grammar.ts`（新增 546 行） | 34 条机械域带参命令的本地语法谓词与两张表：`BOM_ARGUMENT_COMMANDS`（13 个 BOM 行/列/模板编辑）与 `MECHANICAL_DRAWING_ARGUMENT_COMMANDS`（21 个图纸/特征/基准/焊件/THICKEN 线）；只依赖 `argument-clip-grammar.ts`（`tokens`）、`argument-extras-grammar.ts`（`splitQuotedTokens`）与 `argument-spec.ts` 类型 |
| `apps/desktop-ui/src/commands/argument-commands.ts`（993 → 999 行） | 1 行 import + 末尾 3 行注释 + 2 行 spread（`...BOM_ARGUMENT_COMMANDS`、`...MECHANICAL_DRAWING_ARGUMENT_COMMANDS`），全部追加在 `EXTRUDECUT` 之后 |
| `apps/desktop-ui/test/argument-bom.test.ts`（新增 419 行） | 34 个选择子的接受/拒绝矩阵、共享谓词引用断言、`admitCommandText` 机械域文档状态下的 43 条 admitted + 19 条 unsupported 端到端断言、mechanical/cad2d/bim 域归属断言 |
| `apps/desktop-ui/test/zoom-argument.test.ts`（234 行） | 精确键列表 246 → 280（追加 34 个新键，`THICKEN` 位于 `DRAFTCHECK` 后） |
| `apps/desktop-ui/test/point-display-sysvar.test.ts`（229 行） | 同一精确键列表 246 → 280 |
| `apps/desktop-ui/test/zoom-window-previous.test.ts`（283 行） | 同一精确键列表 246 → 280 |
| `apps/desktop-ui/test/design-table-import-command.test.ts`（90 行） | `Object.keys(ARGUMENT_COMMANDS).length` 246 → 280；`.at(-1)` `EXTRUDECUT` → `WELDSYMBOL` |
| `docs/validation-mechanical-ui-r210-frontendbomgrammar.md`（新增） | 本记录 |

所有改动/新增代码文件均 ≤1000 行（`argument-commands.ts` 999、`argument-bom-grammar.ts` 546、
`argument-bom.test.ts` 419）。新增 TS 只用可剥离语法、相对导入带 `.ts`、无硬编码中文（测试中的 CJK
以 `\uXXXX` 转义）、无 `enum`/`namespace`/参数属性；i18n 键总数保持 **11036**。

## 2. 审计对比方法

只读分析（未运行构建/测试）：

1. 解析 `crates/cad-ui-core/src/session/commands/argument_table.rs` 的 `ARGUMENT_SELECTORS`，把
   `const *_SELECTOR: &str = "..."` 常量解析为字符串（`cad-ui-core/src` 下全部 `_SELECTOR` 定义），
   得到 Rust 带参选择子 **311** 个。
2. 从 `apps/desktop-ui/test/zoom-argument.test.ts` 的 `Object.keys(ARGUMENT_COMMANDS)` 精确列表
   取前端现有键 **246** 个。
3. 以 `apps/desktop-ui/src/commands/command-domains.ts` 的 `MECHANICAL_COMMANDS` 为机械域归属，
   再按本轮范围补入机械**特征/图纸/装配/焊件**家族（`THICKEN` 在机械 ribbon/选择要求中存在但未列入
   mechanical 归属表；`ROLLFORWARD` 在 Rust 选择子表里只用于拒绝多余参数）。
4. 逐项比对 `ARGUMENT_SELECTORS ∩ 机械域 − 前端键`，得到 **34** 个缺失带参命令，全部补齐。

### 2.1 缺失 → 已补（34）

- BOM 行/列/模板（13）：`BOMSET`、`BOMDELETE`、`BOMINSERT`、`BOMCOPY`、`BOMMOVEUP`、`BOMMOVEDOWN`、
  `BOMSORT`、`BOMCOLUMN`、`BOMDERIVED`、`BOMTEMPLATE`、`BOMTEMPLATESAVE`、`BOMTEMPLATEAPPLY`、
  `BOMTEMPLATEDELETE`。
- 图纸视图/注释（6）：`DRAWTITLE`、`DRAWDIM`、`DRAWVIEW`、`SECTIONVIEW`、`DETAILVIEW`、`DRAWNOTE`。
- 特征历史/基准/分析（7）：`FEATUREEDIT`、`FEATURESUPPRESS`、`FEATUREUNSUPPRESS`、`ROLLBACK`、
  `DATUMPLANE`、`DATUMAXIS`、`DRAFTCHECK`。
- 特征（1）：`THICKEN`。
- 焊件（7）：`STRUCTURALMEMBER`、`ENDCAP`、`GUSSET`、`WELDBEAD`、`WELDPROFILE`、`ENDTRIM`、
  `WELDSYMBOL`。

### 2.2 仍缺（机械域，未补及原因）

- `ROLLFORWARD`：Rust `ARGUMENT_SELECTORS` 列出它只为让 `rollforward_argument` 对任何多余参数返回
  `feature.rollforward_argument: ROLLFORWARD takes no argument`；它没有合法的带参形式，前端裸
  `ROLLFORWARD` 本来就不经 `ARGUMENT_COMMANDS`，故不新增永远为 false 的谓词。带参键入仍是
  `command.unsupported`（与 Rust 的具名拒绝不同，属既有前端风格）。
- 无参机械命令（`DRAWBOM`、`DRAWMODELITEMS`、`DRAWSMARTDIM`、`BOMCLEAR`、`BOMRENUMBER`、`BOMROLLUP`、
  `DELMATE`、`SHELLBOX`、`INTERFERENCECHECK`、`SECTIONPROPS`、`CONSTRUCTION` 等）：Rust 无参数解析器，
  不需要 `ARGUMENT_COMMANDS` 行。

### 2.3 审计发现但本轮不改（shared/基座缺项，只回报）

Rust `ARGUMENT_SELECTORS` 中仍不在前端 `ARGUMENT_COMMANDS` 的 **45** 个里，除 `ROLLFORWARD` 外都是
shared 基座/其它域能力（不属本轮机械域范围，未改）：`-ARRAY`、`-HATCH`、`ACADINFO`、`ALIGNSPACE`、
`ARRAY`、`ARRAYCLASSIC`、`AUDIT`、`BASE`、`CAMERA`、`CENTERLINE`、`CENTERMARK`、`CHAMFER`、`CVPORT`、
`DIMSPACE`、`DIST`、`ELEV`、`EXPLODE`、`FILLET`、`FLIP`、`FSMODE`、`HATCH`、`JOIN`、`JULIAN`、
`LAYFRZ`、`LIMITS`、`LOOKAROUND`、`MINSERT`、`MIRROR`、`MLEADER`、`MSTRETCH`、`OFFSET`、`OVERKILL`、
`PROTRACTOR`、`QDIM`、`REFCLOSE`、`REFSET`、`SHAPE`、`TEXT3D`、`TEXTMASK`、`TXT2MTXT`、`VPLAYER`、
`VPSYNC`、`WALK`、`WIPEOUT`。前端另有 14 个 Rust 选择子表没有的键（`-DIMSTYLE`、`-GROUP`、
`-LINETYPE`、`-PAN`、`-VPORTS`、`DISPLAYVIEWCUBEIN2D`、`DISPLAYVIEWCUBEIN3D`、`DYNMODE`、`DYNPROMPT`、
`NAVBAR`、`NAVVCUBE`、`NAVVCUBEDISPLAY`、`TJUST`、`ZOOM`），本轮未动。

## 3. 前端语法规则（镜像 Rust `cad-ui-core` 会话解析器；host 仍权威）

通用：`splitCommandText` 先把整行 trim + upper-case；谓词接收的是规范化参数。数值使用有限十进制
（`f64::from_str` 的普通形式，含指数；拒绝 `NaN`/`inf`/十六进制）；整数按 Rust `u32`/`u64` `FromStr`
接受可选前导 `+` 并检查范围。

- `BOMSET <item> <KEY> [<value>]`：item 正 `u32`；字段大写后为 `QTY`/`PART` 或额外列键
  （1..=16 位 `A-Z0-9_`）；两段式只接受额外列键（`QTY`/`PART`/空字段拒）；三段式 `QTY` 要 `u64`
  （空/非数/越界拒），`PART` 允许空值，额外列允许任意尾部文本（内部空格保留）；`1  MATERIAL x`
  因空字段拒。大小写不敏感（规范形已大写）。
- `BOMDELETE <item>`、`BOMMOVEUP <item>`、`BOMMOVEDOWN <item>`：一个正 `u32`（move 对走
  `split_quoted_tokens`，带引号的 `"3"` 也接受；`BOMDELETE` 直接 trim 解析，`"1"` 拒）。
- `BOMINSERT <part> [<qty>]`：带引号 token 化，1..=2 个 token；part trim 后非空、≤128 UTF-8 字节、
  无控制字符；可选 qty 为 `u64`；引号不配对/三 token/非数 qty 拒。
- `BOMCOPY <item> [<qty>]`：1..=2 个带引号 token；item 正 `u32`；可选 qty `u64`。
- `BOMSORT PART|QTY`：恰好一个 token，大小写不敏感。
- `BOMTEMPLATE`：`HEADER <slot> <text>` / `WIDTH <slot> <value>` 需 ≥3 token 且 slot 为
  `ITEM`/`PART`/`QTY`；`HEIGHT <value>` 需 ≥2 token；`RESET` 需恰好 1 token；数值/表头内容的 host
  范围拒绝保留给 host（故 `WIDTH ITEM 50 extra`、`HEIGHT 3 EXTRA` 在会话解析层放行，host 报
  `drawing.bom_width`/`.bom_text_height`）。
- `BOMCOLUMN ADD <KEY> [<HEADER...>]` / `DELETE <KEY>`：动作大小写不敏感；ADD ≥2 token、DELETE
  恰好 2；KEY 为额外列键形状（在会话解析器之上按 host `BomColumn::validate` 纯形状补检，非法键在
  本地拒绝）；是否重复/缺列/内建 host 判。
- `BOMDERIVED ADD <KEY> <HEADER...> <SOURCE>` / `DELETE <KEY>`：ADD ≥4 token（首为 key、末为
  source、中间多词为 header），key/source 为额外列键形状；DELETE 恰好 2；源列存在/键空闲/上限 host 判。
- `BOMTEMPLATESAVE|APPLY|DELETE <name>`：一个不含空白、非空、无控制字符的 name token；host 名字
  regex/存在性/上限 host 判。
- `DRAWTITLE <title|sheet|scale> <text>`：字段限 host `DrawingTitleField::from_token` 的三个词（会话
  解析器只查非空，host 拒未知字段）；text 为 trim 后尾部（可为空），UTF-8 ≤256 字节。
- `DRAWDIM x1 y1 x2 y2`：恰好 4 个有限数且两点不同（会话解析器同名检查）。
- `DRAWVIEW <DIRECTION>`：`FRONT|RIGHT|LEFT|BACK|BOTTOM|STANDARD`；可选 `SCALE <factor>`
  （有限且 `(0,1000]`），恰好 1 或 3 token。
- `SECTIONVIEW x1 y1 x2 y2 [ANGLE <deg>] [SCALE <factor>] [VIEWSCALE <factor>]`：token 数 ≥4 且偶数；
  前 4 个有限；后接 keyword/value 对，keyword 仅 `ANGLE`/`SCALE`/`VIEWSCALE` 且各至多一次；ANGLE
  任意有限，SCALE/VIEWSCALE `(0,1000]`。
- `DETAILVIEW`：圆 `cx cy r`（恰好 3 个有限数，半径范围留给 host，与会话解析器一致）；`RECT` 4 个
  有限数；`POLY` 偶数个 ≥6 有限数；`ELLIPSE cx cy rx ry [angle]` 4 或 5 个有限数且 rx,ry>0；每种
  形式后可带唯一 `SCALE <factor>`（有限且 `(0,1000]`），且 `SCALE` 后只能有一个 token。
- `DRAWNOTE x y [LEADER <tx> <ty>] <text>`：前两个有限纸面坐标；首词大小写不敏感等于 `LEADER` 时
  强制其后两个有限坐标；剩余文本非空（空文本/仅 LEADER 拒；文本首词恰为 LEADER 进入 leader 分支，
  与会话解析器一致）。
- `FEATUREEDIT <order> <distance>`：order 为 `u32`（含 0），distance 有限且非 0。
- `FEATURESUPPRESS`/`FEATUREUNSUPPRESS`/`ROLLBACK <order>`：一个 `u32`（含 0；可带 `+`）。
- `DATUMPLANE`/`DATUMAXIS <X|Y|Z> <offset> [name]`：轴词、有限 offset 且绝对值 ≤1,000,000，剩余
  多词作可选 name。
- `DRAFTCHECK <X|Y|Z> [<min-deg>]`：轴词，可选有限角 `[0,90]`。
- `THICKEN <distance>`：恰好一个有限数且 `(0,1,000,000]`。
- `STRUCTURALMEMBER`/`ENDCAP`/`ENDTRIM <value>`：恰好一个有限正数。
- `GUSSET <height> <thickness>` / `WELDBEAD <leg> <length>`：前两个 token 为有限正数（会话解析器
  忽略多余 token，本谓词同样放行，host 取前两个）。
- `WELDPROFILE ADD <name> RECT|TUBE <a> <b>`（≥5 token，kind 必须 RECT/TUBE，两维有限数；
  正性/范围 host 判）/ `RENAME <old> <new>`（恰好 3）/ `DELETE <name>`（恰好 2）。
- `WELDSYMBOL <kind> <length> <angle> [LEADER <x> <y>]`：恰好 3 或 6 token；length/angle 有限数；
  6 token 时第 4 个大小写不敏感为 `LEADER` 且后两数有限；kind 集合与长度/角度范围由 host
  `weldment.symbol_*` 拒绝。

## 4. 键数 / 精确测试同步

- `ARGUMENT_COMMANDS` 键数：**246 → 280**（+34）。
- 插入顺序（对象 spread 在 `EXTRUDECUT` 之后）：13 个 BOM 键按 `BOMSET, BOMDELETE, BOMINSERT, BOMCOPY,
  BOMMOVEUP, BOMMOVEDOWN, BOMSORT, BOMCOLUMN, BOMDERIVED, BOMTEMPLATE, BOMTEMPLATESAVE,
  BOMTEMPLATEAPPLY, BOMTEMPLATEDELETE`；随后 `DRAWTITLE, DRAWDIM, DRAWVIEW, SECTIONVIEW, DETAILVIEW,
  DRAWNOTE, FEATUREEDIT, FEATURESUPPRESS, FEATUREUNSUPPRESS, ROLLBACK, DATUMPLANE, DATUMAXIS,
  DRAFTCHECK, THICKEN, STRUCTURALMEMBER, ENDCAP, GUSSET, WELDBEAD, WELDPROFILE, ENDTRIM, WELDSYMBOL`。
  最后一个键 `EXTRUDECUT` → `WELDSYMBOL`。
- 三个精确列表测试（`zoom-argument.test.ts`、`point-display-sysvar.test.ts`、
  `zoom-window-previous.test.ts`）的 `Object.keys(ARGUMENT_COMMANDS)` 数组同步为上述 280 键；
  `design-table-import-command.test.ts` 的计数断言 246→280、末键断言 `EXTRUDECUT`→`WELDSYMBOL`。
- 新测试 `argument-bom.test.ts` 让 `setCommandCatalog([...HOST_NAMES, ...EXTRA_HOST_NAMES])` 补上
  `HOST_NAMES` 镜像缺失的 7 个真实 host 命令名（`BOMINSERT`、`BOMCOPY`、`BOMMOVEUP`、`BOMMOVEDOWN`、
  `BOMSORT`、`DRAFTCHECK`、`DATUMAXIS`）；其余新命令已在 `HOST_NAMES` 中。测试状态为机械域打开文档
  （`selection.count = 2` 满足 `DRAFTCHECK`/`THICKEN` 的单选中要求），域为 `mechanical`。

## 5. 主控验证命令（本 lane 全部 NOT RUN）

```text
(cd apps/desktop-ui && npm test && npm run build)
python3 scripts/check-i18n.py
python3 scripts/check-file-size.py
python3 scripts/check-file-naming.py
python3 scripts/check-command-docs.py
python3 scripts/check-architecture.py
```

未运行：上述全部命令、`cargo test/check/fmt/clippy`、`tsc` 单独调用、任何截图/界面探针、Rust/TS 全量
测试、web/wasm 构建、其它平台交叉编译、真实 GPU/真机验收。

## 6. 风险点与边界

1. **未加 `CASE_PRESERVING_ARGUMENTS`**（本轮文件范围不含 `command-text.ts`）：命令行整行规范形会
   先 upper-case，因此新准入的文本尾部（`BOMSET` 的 `PART`/额外列值、`BOMINSERT` part、
   `BOMCOLUMN`/`BOMDERIVED` header、`BOMTEMPLATE HEADER` 文本、模板名、`DRAWTITLE`/`DRAWNOTE` 文本、
   基准名、`WELDPROFILE` 名）经命令行会以大写发给 host。与既有机械标注语法（`GEOMTOL`/
   `SURFACEFINISH`/`HOLECALLOUT` 同样不在 case-preserving 表）一致；BOM 面板直发 `invoke` 不受影响。
   如需内容保真，后续轮在 `command-text.ts` 加对应条目。
2. **域归属表既有缺口未改**：`command-domains.ts` 的 `MECHANICAL_COMMANDS` 未列
   `BOMINSERT`/`BOMCOPY`/`BOMMOVEUP`/`BOMMOVEDOWN`/`BOMSORT`（以及无参的 `BOMCLEAR`/`BOMRENUMBER`）
   和 `THICKEN`；它们当前按 shared base 处理（各域都可准入）。本轮按文件范围未改该表，建议后续补齐
   归属。
3. **局部谓词比会话解析器略严，但都只拒绝 host 必然拒绝的行**：`BOMCOLUMN`/`BOMDERIVED` 的键形状、
   `BOMTEMPLATESAVE*` 的控制字符、`DRAWTITLE` 字段词、`WELDSYMBOL`/`WELDPROFILE` 的非有限数会得到
   `command.unsupported` 而非 host 的具名 `drawing.*`/`weldment.*`；合法行不受影响，host 仍权威。
4. `BOMTEMPLATE` 的数值/表头内容、`BOMTEMPLATESAVE*` 名字正则/存在性、`BOMCOLUMN` 内建键/重复、
   `BOMDERIVED` 源列存在性、`BOMSET` 的列/行存在与 1e6 数量上限、`DRAWNOTE`/`DRAWTITLE` 的 host
   sheet 状态等都留给 host；`DRAWTITLE` 允许空文本尾（会话解析器与 host 都允许，`title` 单独可准入）。
5. `BOMSET` item/qty 与其它整数 token 接受可选前导 `+`（镜像 Rust `FromStr`）；`QTY` 上限按 `u64`
   语法检查，host 再判 1e6 预算。
6. 全部测试/构建由主控执行；本记录不代表任何已运行证据。`npm test` 若失败，首先检查三个精确键列表
   的实际插入顺序与 `argument-bom.test.ts` 的矩阵边界（未运行，无法预先确认）。
