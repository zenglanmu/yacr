# 焊件焊缝：WELDBEAD（minor 47，2026-11-29）

焊件第四片：选两根起点同高的结构件，沿两者中心连线在底面生成直角三角截面的角焊缝（fillet
weld）实体。长度由参数给定（不超过中心距），焊脚为三角截面两条直角边。焊缝记录到
`tables/weldment-welds.json`（minor 47），FeatureManager 显示“焊缝”行。

## 1. 已接线

- **命令**：`WELDBEAD <leg> <length>`；leg 1–50，length 0 < length ≤ 中心距（`weldment.weld_leg`/
  `weldment.weld_length`）。选择必须恰好两个不同结构件（`weldment.weld_selection`），非成员
  `weldment.member`，源线丢失 `weldment.line_missing`；不同底 `weldment.weld_base`、同 XY
  `weldment.weld_span`；无 modeler `unsupported-runtime: solid-modeler`，内核忙
  `weldment.kernel_busy`。写前统一校验。
- **几何**：三角截面在垂直于连线的竖直平面内（A 底、A+法向×leg、A+Z×leg），沿连线方向拉伸
  `length`，得到底面角焊缝；真实 solidcore 求值 + 共享 tessellation 预算。
- **事务**：一个 revision/撤销步；撤销移除焊缝实体，`session.weldment_welds` 是会话元数据
  （与成员/端盖/角撑板一致，已声明）。
- **持久化**：`tables/weldment-welds.json` 行 `{entity,member_a,member_b,leg,length}`（minor **47**）；
  保存/打开过滤失效引用。
- **树/UI**：机械树 `weld_bead` 行（value=leg、parameters=2、members=[A,B]）；前端“焊件”文件夹
  显示“焊缝 6.00”，工具栏新增焊脚/长度两个输入 + 焊缝按钮。
- **明确未实现**：多道焊、焊缝符号/注释、沿真实边（非中心连线）、端部起弧/收弧、型材库、
  横向/斜向构件与焊件工程图。

## 2. 验证

| 命令 | 结果 |
|---|---|
| `cargo test -p cad-app --lib --locked tests::drawing::weldment` | PASS（**5 passed**：成员/端盖/角撑板/焊缝；焊缝写入选成员；长度/焊脚/选择/不同底拒绝） |
| `cargo test -p cad-app --test weldment_welds --locked` | PASS（**1 passed**：焊缝行保存/安装恢复） |
| `cargo test -p cad-host --lib --locked weld_beads` | PASS（**1 passed**：树行 token/value/parameters/members） |
| `cargo test -p cad-store-zip --test weldment_minor --locked` | PASS（**4 passed**：44/45/46/47 档） |
| `cargo test -p cad-app --lib --locked` | PASS（**3648 passed**） |
| `cad-host` / `cad-ui-core` / `cad-domain` / store / `app-web` | PASS（**517 / 1007 / 295 / 49 / 155 passed**） |
| `(cd apps/desktop-ui && npm test)` | PASS（**2196 passed**） |
| `cargo check --workspace --all-targets --locked` | PASS |
| fmt / clippy（6 crate，`-D warnings`）/ file-size / i18n（3972 keys）/ architecture / command-docs / fixture-manifest / `git diff --check` | PASS |
| 域 chrome 基线 | **6/6 0.000%**（mechanical/assembly 基线因工具栏新增焊缝输入已更新；软件 Chromium） |

**验收截图**：`apps/desktop-ui/test/golden/ui/mechanical-weldment-weld.png`。fixture 为两根
5×5 竖构件（100/80 高，同底）+ `WELDBEAD 6 40`：视口显示沿两柱底面连线的三角截面焊缝，
FeatureManager 显示“焊件 (3)”“结构件 5.00 ×2”“焊缝 6.00”，工具栏含结构件/端盖/角撑板/焊缝输入。

## 3. NOT VERIFIED / 不在范围

- 焊缝沿构件中心连线，不沿真实相邻边，不做端部起弧/收弧/多道焊/修剪，不随构件移动更新。
- 焊缝符号、型材库、横向/斜向构件、焊件切割清单、焊件工程图与仿真域未实现。
- 截图是软件 Chromium 的布局/DOM 证据；真实 GPU、真机与 Windows/macOS/Android/Web 运行时
  **NOT VERIFIED**。
