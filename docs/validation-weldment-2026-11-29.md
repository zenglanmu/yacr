# 焊件域最小切片：STRUCTURALMEMBER（minor 44，2026-11-29）

焊件第一片：选中的**竖直（Z 向）模型 LINE** 变成方截面实体结构件（用注入的 solid modeler
沿直线拉伸），每条线生成一个新 `Body3d`，并记录到 `tables/weldment.json`（minor 44）供
FeatureManager 显示“焊件/结构件”节点。

## 1. 已接线

- **命令**：`STRUCTURALMEMBER <size>`（size 1–200，单位随文档）。需要非空选择；每个引用必须是
  模型 LINE 且 x/y 相同、|Δz|>0，否则 `weldment.line`/`weldment.axis` 整体拒绝（写前校验）。
  无选择 `weldment.selection`，尺寸越界 `weldment.size`，无 modeler
  `unsupported-runtime: solid-modeler`，内核忙 `weldment.kernel_busy`。
- **几何**：在线的起点画 4 条边的方截面（边长 = size），沿 ±Z 拉伸 |Δz|，得到实体后走
  `solid_body`（共享 tessellation 预算）。每个成员是新实体（不替换源线），源线保留。
- **事务**：所有成员在一个 revision/撤销步内插入；撤销移除实体，但 `session.weldment_members`
  是会话元数据（与 BOM/mate 同类，已声明）。
- **持久化**：`tables/weldment.json` 行 `{entity,line,size}`（minor **44**）；保存时过滤已不存在的
  entity，打开时同样过滤并装回 `session.weldment_members`。
- **树/UI**：`cad_mechanical_tree` 增加 `weldment` 行（token `structural_member`、value=size、
  members=[源线]），前端在 FeatureManager 显示“焊件”文件夹与“结构件”行；工具栏新增结构件尺寸
  输入 + 创建按钮（写 `STRUCTURALMEMBER <size>`）。
- **明确未实现**：角撑板、端盖、焊缝、型材库/轮廓、横向/斜向构件、焊件切割清单、焊件工程图
  视图与 BOM 模板。

## 2. 验证

| 命令 | 结果 |
|---|---|
| `cargo test -p cad-app --lib --locked tests::drawing::weldment` | PASS（**2 passed**：两条竖线→两个实体/一行撤销；无选择/水平线/尺寸/无 modeler 拒绝） |
| `cargo test -p cad-app --test weldment_members --locked` | PASS（**1 passed**：成员行保存/安装恢复） |
| `cargo test -p cad-host --lib --locked weldment_members_project` | PASS（**1 passed**：树行 token/value/members） |
| `cargo test -p cad-store-zip --test weldment_minor --locked` | PASS（**1 passed**：minor 44 往返） |
| `cargo test -p cad-app --lib --locked` | PASS（**3645 passed**） |
| `cad-host` / `cad-ui-core` / `cad-domain` / store / `app-web` | PASS（**514 / 1007 / 295 / 49 / 155 passed**） |
| `(cd apps/desktop-ui && npm test)` | PASS（**2193 passed**） |
| `cargo check --workspace --all-targets --locked` | PASS |
| fmt / clippy（6 crate，`-D warnings`）/ file-size / i18n（3958 keys）/ architecture / command-docs / fixture-manifest / `git diff --check` | PASS |
| 域 chrome 基线 | **6/6 0.000%**（mechanical/assembly 基线因工具栏新增结构件输入已更新；软件 Chromium） |

**验收截图**：`apps/desktop-ui/test/golden/ui/mechanical-weldment.png`。fixture 为两条竖直线
（z 0–100 / 0–80）与一条水平线，选择两条竖线后 `STRUCTURALMEMBER 5`：视口显示两根 5×5 方截面
构件，FeatureManager 显示“焊件 (2)”文件夹与两行“结构件 5.00”，工具栏含结构件尺寸与创建按钮。

## 3. NOT VERIFIED / 不在范围

- 只支持竖直（Z 向）直构件的方截面；角撑板/端盖/焊缝/型材库/横向或斜向构件/切割清单未实现。
- 撤销不清理会话成员行（文档已声明）；成员不与源线关联更新。
- 截图是软件 Chromium 的布局/DOM 证据；真实 GPU、真机与 Windows/macOS/Android/Web 运行时
  **NOT VERIFIED**。仿真域未实现。
