# 焊件角撑板：GUSSET（minor 46，2026-11-29）

焊件第三片：选两根起点同高的结构件，在两者所在的竖直平面内生成三角板（A 柱底部—B 柱底部—
A 柱高度处），沿平面法向居中拉伸给定厚度。板是新的 `Body3d`，记录到
`tables/weldment-gussets.json`（minor 46），FeatureManager 显示“角撑板”行。

## 1. 已接线

- **命令**：`GUSSET <height> <thickness>`；height 1–500、thickness 0.5–50。选择必须恰好两个
  **不同**的结构件实体（`weldment.gusset_selection`），非成员 `weldment.member`，源线丢失
  `weldment.line_missing`；两根构件必须同底（`weldment.gusset_base`）、XY 不同（`weldment.gusset_span`）、
  高度不超过较短构件（`weldment.gusset_height`）；无 modeler `unsupported-runtime: solid-modeler`，
  内核忙 `weldment.kernel_busy`。写前统一校验。
- **几何**：三角 profile 的三点 = A 底、B 底、A 顶；平面法向 = `(-dy, dx, 0)/|AB|`，profile
  沿法向偏移 `-thickness/2`，向 +n 拉伸 `thickness`，得到居中的三角板。真实 solidcore 求值 +
  共享 tessellation 预算。
- **事务**：一个 revision/撤销步；撤销移除板实体，`session.weldment_gussets` 是会话元数据
  （与成员/端盖一致，已声明）。
- **持久化**：`tables/weldment-gussets.json` 行 `{entity,member_a,member_b,height,thickness}`
  （minor **46**）；保存/打开都过滤 entity/member 已不存在的行。
- **树/UI**：机械树新增 `gusset` 行（value=height、parameters=2、members=[A,B]）；前端“焊件”文件夹
  显示“角撑板 40.00”，工具栏新增高度/厚度两个输入 + 角撑板按钮（`GUSSET h t`）。
- **明确未实现**：角撑板端部修剪/贴合、斜撑、焊缝、型材库、横向/斜向构件、切割清单与焊件工程图。

## 2. 验证

| 命令 | 结果 |
|---|---|
| `cargo test -p cad-app --lib --locked tests::drawing::weldment` | PASS（**4 passed**：成员/端盖/角撑板；角撑板一次写入；选择/同件/非成员/超高/越界拒绝） |
| `cargo test -p cad-app --test weldment_gussets --locked` | PASS（**1 passed**：角撑板行保存/安装恢复） |
| `cargo test -p cad-host --lib --locked weldment_gussets` | PASS（**1 passed**：树行 token/value/parameters/members） |
| `cargo test -p cad-store-zip --test weldment_minor --locked` | PASS（**3 passed**：44/45/46 档） |
| `cargo test -p cad-app --lib --locked` | PASS（**3647 passed**） |
| `cad-host` / `cad-ui-core` / `cad-domain` / store / `app-web` | PASS（**516 / 1007 / 295 / 49 / 155 passed**） |
| `(cd apps/desktop-ui && npm test)` | PASS（**2195 passed**） |
| `cargo check --workspace --all-targets --locked` | PASS |
| fmt / clippy（6 crate，`-D warnings`）/ file-size / i18n（3967 keys）/ architecture / command-docs / fixture-manifest / `git diff --check` | PASS |
| 域 chrome 基线 | **6/6 0.000%**（mechanical/assembly 基线因工具栏新增角撑板输入已更新；软件 Chromium） |

**验收截图**：`apps/desktop-ui/test/golden/ui/mechanical-weldment-gusset.png`。fixture 为两根
5×5 竖构件（100/80 高）+ `GUSSET 40 4`：视口显示从 A 柱 40 高处斜下到 B 柱底部的三角板，
FeatureManager 显示“焊件 (3)”“结构件 5.00 ×2”“角撑板 40.00”，工具栏含结构件/端盖/角撑板输入。

## 3. NOT VERIFIED / 不在范围

- 三角板不做端部修剪/贴合，不随构件移动更新；只支持同底、不共 XY 的两根竖向结构件。
- 焊缝、型材库、横向/斜向构件、切割清单、焊件工程图与仿真域未实现。
- 截图是软件 Chromium 的布局/DOM 证据；真实 GPU、真机与 Windows/macOS/Android/Web 运行时
  **NOT VERIFIED**。
