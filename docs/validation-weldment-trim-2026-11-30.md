# 焊件端部修剪：ENDTRIM（minor 51，2026-11-30）

`ENDTRIM <angle>` 选中方形实截面结构件，在**远端**用倾斜平面切出固定角度端面：以构件轴向 d
与截面横向 u 构造法向 `n = d·cosθ − u·sinθ`，在端面处放置一个大矩形沿 n 拉伸成切刀，再从
成员 B-rep 中减去。角度随成员行写 `end_trim`（`tables/weldment.json`，minor **51**），
FeatureManager 增加“端部修剪”行。

## 1. 已接线

- **命令**：`ENDTRIM <angle>`；angle 1–60。选择必须都是方形 `STRUCTURALMEMBER <size>` 成员
  （`weldment.member`）；型材（管/矩形）构件按 `weldment.trim_profile` 拒绝；已修剪成员按
  `weldment.trim_exists` 拒绝；源线丢失/无精确 B-rep/无 modeler/内核忙均显式拒绝。写前统一校验。
- **几何**：切刀矩形以端点为心，边长为 `(线长 + 4×size + 10)×2`，沿倾斜法向拉伸同一尺度；
  `execute_solid` 求值后 `Boolean::Subtract` 替换成员 body。角度 0 表示垂直端面（不切割），
  越大斜切越明显；只切远端（源线终点一侧）。
- **事务**：多个成员一个 revision/撤销步；替换成员 body。`end_trim` 随成员行在同一个 session
  状态更新。
- **持久化**：`tables/weldment.json` 行新增可选 `end_trim`（minor **51**）；打开校验 0<angle≤60，
  旧 50 档没有该字段即未修剪。
- **树/UI**：成员带 `end_trim` 时树额外投影一行 `end_trim`（value=角度、members=[成员实体]）；
  前端“焊件”文件夹显示“端部修剪 20.00”，工具栏新增角度输入 + 端部修剪按钮。
- **明确未实现**：型材（管/矩形）构件修剪、近端修剪、多次修剪/复合斜切、按相邻构件/平面自动
  求解、焊缝符号与焊件工程图。

## 2. 验证

| 命令 | 结果 |
|---|---|
| `cargo test -p cad-app --lib --locked tests::drawing::weldment` | PASS（**10 passed**：方块成员斜切、二次修剪拒绝、型材拒绝、角度/非成员拒绝 + 既有构件/端盖/角撑板/焊缝/清单） |
| `cargo test -p cad-app --test weldment_members --locked` | PASS（**1 passed**：`end_trim` 随成员行保存/安装恢复） |
| `cargo test -p cad-host --lib --locked weldment_end_trims` | PASS（**1 passed**：树 end_trim 行 value/members） |
| `cargo test -p cad-store-zip --test weldment_minor --locked` | PASS（**8 passed**：44–51 档） |
| `cargo test -p cad-app --lib --locked` | PASS（**3654 passed**） |
| `cad-host` / `cad-ui-core` / `cad-domain` / store / `app-web` | PASS（**519 / 1007 / 295 / 49 / 155 passed**） |
| `(cd apps/desktop-ui && npm test)` | PASS（**2199 passed**：ENDTRIM 命令行、树“端部修剪”标签） |
| `cargo check --workspace --all-targets --locked` | PASS |
| fmt / clippy（6 crate，`-D warnings`）/ file-size / i18n（3980 keys）/ architecture / command-docs / fixture-manifest / `git diff --check` | PASS |
| 域 chrome 基线 | **6/6 0.000%**（mechanical/assembly 基线因工具栏新增角度输入已更新；软件 Chromium） |

**验收截图**：`apps/desktop-ui/test/golden/ui/mechanical-weldment-trim.png`。fixture 为两根 5×5
竖向构件，第一根执行 `ENDTRIM 20`：视口左柱顶部为 20° 斜切端面，FeatureManager 显示
“焊件 (3)”“结构件 5.00 ×2”“端部修剪 20.00”，切割清单仍按源线全长统计（2 件 × 180.00）。

## 3. NOT VERIFIED / 不在范围

- 只支持方形实截面、远端、单次固定角度；型材/近端/多次/按相邻构件自动求解未实现，切割清单
  长度未扣斜切。
- 截图是软件 Chromium 的布局/DOM 证据；真实 GPU、真机与 Windows/macOS/Android/Web 运行时
  **NOT VERIFIED**。仿真域未实现。
