# 焊件切割清单：派生表 + FeatureManager 节点（minor 49，2026-11-29）

切割清单不是用户手填的表，而是从**已应用的结构件成员**派生：按坐标型材名（`STRUCTURALMEMBER
PROFILE <name>`）或 `SQUARE <size>`（按尺寸构件）分组，累加源 LINE 长度、统计件数。保存时写入
`tables/weldment-cutlist.json`（minor 49）；打开/读取树时按成员重新派生，不信任陈旧表。

## 1. 已接线

- **派生**（`cad_app::weldment_cut_rows`）：遍历 `session.weldment_members`，读取每条成员源 LINE
  的长度；源线丢失/非线/零长跳过（不猜测）。分组键 = 型材名或 `SQUARE <size>`；行含
  `{section, kind: profile|square, size, length, quantity}`，按 section 排序。
- **持久化**：保存时有成员则写 `tables/weldment-cutlist.json`（minor **49**）行；打开不把它当权威，
  FeatureManager 投影按成员重新派生，所以手工改表不会伪造清单。
- **FeatureManager**：新增 `cutlist` 行（token=section、inputs=quantity、value=总长度），前端显示
  “切割清单”文件夹与 “2 件 × 160.00” 行；总行数/节点数计入树。
- **无命令**：清单随成员自动更新（`STRUCTURALMEMBER` 成功即反映），没有 `CUTLIST` 写命令，
  避免出现可编辑但会立即被重算的假状态。
- **明确未实现**：构件端部斜切/修剪对长度的影响（当前取源线全长）、材料/质量列、切割清单模板/
  排序/分组选项、焊件工程图 BOM 与仿真域。

## 2. 验证

| 命令 | 结果 |
|---|---|
| `cargo test -p cad-app --lib --locked tests::drawing::weldment` | PASS（**9 passed**，含方管 2 件总长 160 + 方形 1 件 30 的分组断言） |
| `cargo test -p cad-app --test weldment_cutlist --locked` | PASS（**1 passed**：保存表行 + 重开后派生一致） |
| `cargo test -p cad-host --lib --locked weldment_cut_list` | PASS（**1 passed**：树 cutlist 行 token/qty/length） |
| `cargo test -p cad-store-zip --test weldment_minor --locked` | PASS（**6 passed**：44–49 档） |
| `cargo test -p cad-app --lib --locked` | PASS（**3652 passed**） |
| `cad-host` / `cad-ui-core` / `cad-domain` / store / `app-web` | PASS（**518 / 1007 / 295 / 49 / 155 passed**） |
| `(cd apps/desktop-ui && npm test)` | PASS（**2198 passed**：cutlist 行解析契约） |
| `cargo check --workspace --all-targets --locked` | PASS |
| fmt / clippy（6 crate，`-D warnings`）/ file-size / i18n（3976 keys）/ architecture / command-docs / fixture-manifest / `git diff --check` | PASS |
| 域 chrome 基线 | **6/6 0.000%**（无文档基线无切割清单，未变） |

**验收截图**：`apps/desktop-ui/test/golden/ui/mechanical-weldment-cutlist.png`（复用型材 fixture：
`T40x4` 方管 2 根 = 160、`R30x20` 矩形 1 根 = 40）。树显示“切割清单 (2)”与
`R30x20 1 件 × 40.00`、`T40x4 2 件 × 160.00`；视口仍是两根开口方管 + 实心矩形横梁。

## 3. NOT VERIFIED / 不在范围

- 长度取源线全长，未做端部斜切/修剪扣减；无材料/质量列、清单模板/排序选项、焊件工程图 BOM。
- 表格是派生缓存；打开后树以重新派生为准。
- 截图是软件 Chromium 的布局/DOM 证据；真实 GPU、真机与 Windows/macOS/Android/Web 运行时
  **NOT VERIFIED**。仿真域未实现。
