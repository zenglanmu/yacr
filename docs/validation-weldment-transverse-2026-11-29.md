# 焊件横向构件：STRUCTURALMEMBER 支持 X/Y 轴（2026-11-29）

`STRUCTURALMEMBER <size>` 从“仅竖直 Z 向”扩到**轴对齐 X/Y/Z**：任意轴对齐的模型 LINE 都按
方截面沿其轴向拉伸成结构件，支持水平横梁（X/Y）与立柱（Z）组成焊件框架。斜向构件仍显式拒绝。
成员行仍写 `tables/weldment.json`（minor 44），FeatureManager 节点与持久化不变。

## 1. 已接线

- **轴判定**：`|d|>1e-6` 的主轴必须唯一，其余两轴差 ≤1e-6；否则 `weldment.axis`
  （“structural members must be axis-aligned (X, Y or Z); skewed lines are not modelled”）。
- **截面方向**：
  - Z 线：XY 平面方截面，沿 ±Z 拉伸；
  - X 线：YZ 平面方截面，沿 ±X 拉伸；
  - Y 线：XZ 平面方截面，沿 ±Y 拉伸。
  截面边长 = size，起点取线的起点，长度 = 主轴跨度；其余校验/事务/撤销/表行与之前一致。
- **前端**：命令与按钮不变（选中线段后用尺寸框 / 结构件按钮）；树继续显示“结构件”行。
- **明确未实现**：斜向/非轴对齐构件、型材库/轮廓选择、构件端部斜切/修剪、焊件切割清单、
  焊件工程图与仿真域。

## 2. 验证

| 命令 | 结果 |
|---|---|
| `cargo test -p cad-app --lib --locked tests::drawing::weldment` | PASS（**6 passed**，含新增 X/Y 双构件写成一测试；斜线按 `weldment.axis` 拒绝） |
| `cargo test -p cad-app --lib --locked` | PASS（**3649 passed**） |
| `cad-host` / `cad-ui-core` / `cad-domain` / store / `app-web` | PASS（**517 / 1007 / 295 / 49 / 155 passed**） |
| `(cd apps/desktop-ui && npm test)` | PASS（**2196 passed**） |
| `cargo check --workspace --all-targets --locked` | PASS |
| fmt / clippy（6 crate，`-D warnings`）/ file-size / i18n（3972 keys）/ architecture / command-docs / fixture-manifest / `git diff --check` | PASS |
| 域 chrome 基线 | **6/6 0.000%**（工具栏未变，基线未改） |

**验收截图**：`apps/desktop-ui/test/golden/ui/mechanical-weldment-transverse.png`。fixture 为
三条轴对齐线（X 60、Y 40、Z 100，均从原点出发）+ `STRUCTURALMEMBER 5`：视口显示三根 5×5 方截面
构件组成的角部框架，FeatureManager 显示“焊件 (3)”与三行“结构件 5.00”。

## 3. NOT VERIFIED / 不在范围

- 只支持轴对齐 X/Y/Z 直构件；斜向/非轴对齐构件、型材库、端部斜切/修剪、切割清单与焊件工程图
  未实现。
- 截图是软件 Chromium 的布局/DOM 证据；真实 GPU、真机与 Windows/macOS/Android/Web 运行时
  **NOT VERIFIED**。仿真域未实现。
