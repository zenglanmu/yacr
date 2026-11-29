# 焊件斜向构件：任意直线 STRUCTURALMEMBER（2026-11-29）

`STRUCTURALMEMBER <size>` 进一步放开到**任意直线**：不再要求轴对齐，截面取垂直于线方向的
正方形（由 `cross(direction, helper)` 构造正交基），沿直线方向拉伸线长。X/Y/Z 与斜向构件共用
同一成员表（`tables/weldment.json`，minor 44）、事务、撤销与 FeatureManager 节点。

## 1. 已接线

- **方向**：对每条选中 LINE 计算单位方向 `d = (end-start)/|end-start|`；零长线按
  `weldment.axis`（degenerate）拒绝。
- **截面**：`u = normalize(d × helper)`（helper 在 `|d.z|<0.9` 时取 Z，否则取 X），
  `v = normalize(d × u)`；四角为 `start ± u·size/2 ± v·size/2`，沿 `d` 拉伸线长。
- **几何/事务**：仍走注入 modeler + 共享 tessellation 预算；一次 revision/一步撤销；成员行、
  树节点与持久化格式不变（`tables/weldment.json`，minor 44）。
- **前端**：命令/按钮不变（选中直线后用尺寸框或“结构件”按钮），树仍显示“结构件”行。
- **明确未实现**：型材库/轮廓选择、端部斜切/贴合修剪、焊件切割清单、焊件工程图与仿真域。

## 2. 验证

| 命令 | 结果 |
|---|---|
| `cargo test -p cad-app --lib --locked tests::drawing::weldment` | PASS（**7 passed**，含斜线 `(0,0,0)→(60,40,80)` 生成一个成员；零长线按 `weldment.axis` 拒绝；既有 X/Y/Z/端盖/角撑板/焊缝） |
| `cargo test -p cad-app --lib --locked` | PASS（**3650 passed**） |
| `cad-host` / `cad-ui-core` / `cad-domain` / store / `app-web` | PASS（**517 / 1007 / 295 / 49 / 155 passed**） |
| `(cd apps/desktop-ui && npm test)` | PASS（**2196 passed**） |
| `cargo check --workspace --all-targets --locked` | PASS |
| fmt / clippy（6 crate，`-D warnings`）/ file-size / i18n（3972 keys）/ architecture / command-docs / fixture-manifest / `git diff --check` | PASS |
| 域 chrome 基线 | **6/6 0.000%**（工具栏未变，基线未改） |

**验收截图**：`apps/desktop-ui/test/golden/ui/mechanical-weldment-skew.png`。fixture 为
Z 100 立柱、斜线 `(0,0,0)→(60,40,80)` 与 X 60 横梁 + `STRUCTURALMEMBER 5`：视口显示包含斜向
构件的三根方截面杆件；FeatureManager 显示“焊件 (3)”与三行“结构件 5.00”。

## 3. NOT VERIFIED / 不在范围

- 任意直线已支持，但仍是方截面固定 size；无型材库/轮廓、端部斜切/修剪、切割清单、焊件工程图。
- 截图是软件 Chromium 的布局/DOM 证据；真实 GPU、真机与 Windows/macOS/Android/Web 运行时
  **NOT VERIFIED**。仿真域未实现。
