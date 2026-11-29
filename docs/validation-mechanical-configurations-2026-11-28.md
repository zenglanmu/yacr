# Mechanical 域：ConfigurationManager 列表与激活（2026-11-28）

把 mechanical 托盘里原本 `pending` 的 ConfigurationManager 换成真实面板：列出文档的命名参数
配置、标出当前生效项，并通过既有参数命令切换。切换后绑定几何由现有参数求值路径重新派生，
不是只换标签。

## 1. 已接线

- **数据**：`cad_param_list`（`paramList` host read）新增 `configurations`：
  `{ name, parent, active, overrides, suppressed }`（名字序），`active` 仍为当前配置/`null`。
  数据来自 `cad-db` 的 `ParamConfigTable` 与 `active_configuration()`，没有第二份状态。
- **命令**：`-PARAMETERS CONFIG [<name>]` 进入既有 `DashParametersOps::Config` →
  `ParamOp::Config`；裸形式回到基表，未知名字由数据库以 `param.unknown_config` 拒绝。
  切换走既有参数写路径（一次 revision / 一个 ChangeSet），**不可撤销**（没有“活动配置”的
  undo patch，文档已如此记录）。
- **UI**：`mechanical.configurations` 面板读取真实行；基表与每个配置各一行，活动行打勾；
  行显示父配置和“N 覆盖 · M 抑制”；点行发 `-PARAMETERS CONFIG …`，成功后重新读取列表；
  另有显式刷新按钮。空文档/无配置、错误、以及两条边界（活动配置**只在本次会话生效**；
  创建/编辑配置**尚未实现**）都在面板内明说。
- **验收 fixture**：`mechanical-configurations.ymodel`：一个圆绑定参数 `r`（半径 20），
  配置 `Thin` 覆盖 `r=5`/`wall=1`，`Wide` 覆盖 `r=30`。

## 2. 验证

| 命令 | 结果 |
|---|---|
| `cargo test -p cad-ui-core --locked` | PASS（**1007 passed**：`-PARAMETERS CONFIG` 语法/基表/命名切换/未知名字拒绝 + 列表 wire 的 configurations 往返） |
| `cargo test -p cad-host --lib --locked` | PASS（**510 passed**：`param_list` 暴露配置行、active 标记、override/suppress 计数） |
| `cargo test -p cad-app --lib --locked` | PASS（**3605 passed**） |
| `cargo test -p cad-domain --locked` | PASS（**294 passed**） |
| `cargo test -p cad-store-zip --lib --locked` | PASS（**49 passed**，配置表持久化未改） |
| `cargo test -p app-web --lib --locked` | PASS（**155 passed**） |
| `(cd apps/desktop-ui && npm test)` | PASS（**2177 passed**：配置行归一化/激活命令行、托盘 kind、既有机械域契约） |
| `cargo fmt --all -- --check` / clippy（受影响 crate）/ file-size / i18n / architecture / command-docs / fixture-manifest | PASS |
| 域 chrome 基线 | **5/5 0.000%**（软件 Chromium；文档无关布局未变） |

**验收截图**：`apps/desktop-ui/test/golden/ui/mechanical-configurations.png`，打开
`mechanical-configurations.ymodel`、切到 ConfigurationManager 并点 `Thin` 行。画面显示
“基础（无配置）/ Thin（2 覆盖 · 0 抑制）/ Wide（1 覆盖 · 0 抑制）”，`Thin` 打勾，画布上的圆从
半径 20 缩到 5——配置被真实重算，不只是列表高亮。

## 3. NOT VERIFIED / 不在范围

- 创建/重命名/删除配置、配置属性编辑（覆盖值/抑制项）没有 UI；配置只能随 `.ymodel` 进入。
- 活动配置是**会话状态**，不随文档保存；重开后回到基表（面板明文说明）。
- 特征求值（ADR-0043 P2 仍只有 schema）、装配体面/边/轴配合、工程图/焊件/仿真域仍缺失。
- 截图是软件 Chromium，仅布局/DOM 证据；真实 GPU、真机与 Windows/macOS/Android 运行时
  NOT VERIFIED。
