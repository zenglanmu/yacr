# 焊件端盖：ENDCAP（minor 45，2026-11-29）

焊件第二片：选中的**结构件实体**顶部加一块同截面、指定厚度的实心盖板（沿 +Z 拉伸），
每个盖板是新 `Body3d`，记录到 `tables/weldment-features.json`（minor 45），FeatureManager
在“焊件”文件夹中显示“端盖”行。

## 1. 已接线

- **命令**：`ENDCAP <thickness>`（0.5–50）。选择必须都是 `STRUCTURALMEMBER` 生成的成员实体
  （`weldment.member`）；空选择 `weldment.selection`；成员源线丢失 `weldment.line_missing`；
  尺寸越界 `weldment.thickness`；无 modeler `unsupported-runtime: solid-modeler`；内核忙
  `weldment.kernel_busy`。写前统一校验。
- **几何**：以源线 `(x,y)` 与成员边长 `size` 在成员顶端（`max(z0,z1)`）画方截面，向 +Z 拉伸
  `thickness`，得到独立实心盖板；与成员不重叠（合并在同一段而是叠在顶部）。共享 tessellation
  预算与实体显示路径。
- **事务**：所有盖板一个 revision/撤销步；撤销移除盖板实体，`session.weldment_caps` 是会话元数据
  （与成员行一致，已声明）。
- **持久化**：`tables/weldment-features.json` 行 `{entity,member,thickness}`（minor **45**）；
  保存/打开都过滤 entity/member 已不存在的行。
- **树/UI**：机械树新增 `end_cap` 行（value=thickness、members=[member 实体]）；前端“焊件”文件夹
  显示“端盖 8.00”等行，工具栏新增端盖厚度输入 + 端盖按钮（`ENDCAP <t>`）。
- **明确未实现**：空心型材的内缩端盖、端盖修剪/斜切、角撑板、焊缝、型材库、横向或斜向构件、
  焊件切割清单与焊件工程图。

## 2. 验证

| 命令 | 结果 |
|---|---|
| `cargo test -p cad-app --lib --locked tests::drawing::weldment` | PASS（**3 passed**：成员 + 端盖两块板/一步撤销；非成员/空选择/尺寸拒绝） |
| `cargo test -p cad-app --test weldment_caps --locked` | PASS（**1 passed**：端盖行保存/安装恢复） |
| `cargo test -p cad-host --lib --locked weldment_end_caps` | PASS（**1 passed**：树行 token/value/members 顺序） |
| `cargo test -p cad-store-zip --test weldment_minor --locked` | PASS（**2 passed**：44/45 档） |
| `cargo test -p cad-app --lib --locked` | PASS（**3646 passed**） |
| `cad-host` / `cad-ui-core` / `cad-domain` / store / `app-web` | PASS（**515 / 1007 / 295 / 49 / 155 passed**） |
| `(cd apps/desktop-ui && npm test)` | PASS（**2194 passed**） |
| `cargo check --workspace --all-targets --locked` | PASS |
| fmt / clippy（6 crate，`-D warnings`）/ file-size / i18n（3962 keys）/ architecture / command-docs / fixture-manifest / `git diff --check` | PASS |
| 域 chrome 基线 | **6/6 0.000%**（mechanical/assembly 基线因工具栏新增端盖输入已更新；软件 Chromium） |

**验收截图**：`apps/desktop-ui/test/golden/ui/mechanical-weldment-endcap.png`。fixture 为两根竖构件
（5×5，100/80 高）+ `ENDCAP 8`：视口两根构件顶部各有 8 高盖板（接缝可见，总高 108/88），
FeatureManager 显示“焊件 (4)”与两行“结构件 5.00”、两行“端盖 8.00”，工具栏含结构件与端盖输入。

## 3. NOT VERIFIED / 不在范围

- 只支持同截面实心盖板；空心型材内缩端盖、修剪/斜切、角撑板、焊缝、型材库、横向/斜向构件与
  切割清单未实现。
- 撤销不清理会话盖板行（文档已声明）；盖板不与成员关联更新。
- 截图是软件 Chromium 的布局/DOM 证据；真实 GPU、真机与 Windows/macOS/Android/Web 运行时
  **NOT VERIFIED**。仿真域未实现。
