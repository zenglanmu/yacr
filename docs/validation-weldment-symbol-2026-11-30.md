# 焊件焊缝符号：WELDSYMBOL（minor 53，2026-11-30）

`WELDSYMBOL <kind> <length> <angle>` 选中一条已建焊缝（`WELDBEAD`），记录类型/长度/角度并在
**首张图纸**左上写入对应 paper TEXT（如 `FILLET L40.00 A45`）。记录写
`tables/weldment-symbols.json`（minor 53），FeatureManager 显示“焊缝符号”行。

## 1. 已接线

- **命令**：kind ∈ `FILLET|SQUARE|V|BEVEL|U|J`（`weldment.symbol_kind`）；length 0<l≤1000；
  angle 0–90。选择必须恰好一条 `WELDBEAD` 实体（`weldment.symbol_selection` /
  `weldment.weld_member`）；同焊缝重复按 `weldment.symbol_exists` 拒绝；无图纸按
  `drawing.sheet_missing` 拒绝（不要伪造没有图纸的注释）。
- **图纸注释**：以 `35, 170-8*已有符号数` 为锚写 4 mm paper TEXT（layer 0、draw_order 900），
  内容 `"{kind} L{length:.2} A{angle:.0}"`；一次事务/一步撤销（只撤销文本实体）。
- **持久化**：`tables/weldment-symbols.json` 行 `{member,kind,length,angle}`（minor **53**）；
  打开时过滤 member 已不是已加载焊缝的行。
- **树/UI**：机械树新增 `weld_symbol` 行（value=length、parameters=2、members=[焊缝]）；前端
  “焊缝符号 40.00”行，工具栏新增 kind/length/angle 输入 + 按钮。
- **明确未实现**：引线/箭头/尾部说明、符号库/ISO-ANSI 选择、表面/坡口细部、图纸视图附着与
  自动布点、删除/编辑符号。

## 2. 验证

| 命令 | 结果 |
|---|---|
| `cargo test -p cad-app --lib --locked tests::drawing::weldment` | PASS（**11 passed**：符号写入 paper TEXT、无图纸/重复/非焊缝/kind/length/angle 拒绝） |
| `cargo test -p cad-app --test weldment_symbols --locked` | PASS（**1 passed**：符号行保存/安装并过滤） |
| `cargo test -p cad-host --lib --locked weld_symbols_project` | PASS（**1 passed**：树 weld_symbol 行 value/members） |
| `cargo test -p cad-store-zip --test weldment_minor --locked` | PASS（**9 passed**：44–53 档） |
| `cargo test -p cad-app --lib --locked` | PASS（**3655 passed**） |
| `cad-host` / `cad-ui-core` / `cad-domain` / store / `app-web` | PASS（**521 / 1007 / 295 / 49 / 155 passed**） |
| `(cd apps/desktop-ui && npm test)` | PASS（**2200 passed**：WELDSYMBOL 命令行） |
| `cargo check --workspace --all-targets --locked` | PASS |
| fmt / clippy（6 crate，`-D warnings`）/ file-size / i18n（3986 keys）/ architecture / command-docs / fixture-manifest / `git diff --check` | PASS |
| 域 chrome 基线 | **6/6 0.000%**（mechanical/assembly 基线因工具栏新增符号输入已更新；软件 Chromium） |

**验收截图**：`apps/desktop-ui/test/golden/ui/mechanical-weldment-symbol.png`。fixture 为
“两根竖构件 + `WELDBEAD 6 40` + `MAKEDRAWING` + `WELDSYMBOL FILLET 40 45`”：切到 Sheet1 可见
左上 `FILLET L40.00 A45` paper 文本；FeatureManager 显示“焊件 (4)”“结构件 ×2”“焊缝 6.00”
“焊缝符号 40.00”，切割清单 2 件×180.00。

## 3. NOT VERIFIED / 不在范围

- 无引线/箭头、符号库/标准选择、表面/坡口细部、视图附着、符号删除/编辑；注释固定泊在首张图纸左上。
- 截图是软件 Chromium 的布局/DOM 证据；真实 GPU、真机与 Windows/macOS/Android/Web 运行时
  **NOT VERIFIED**。仿真域未实现。
