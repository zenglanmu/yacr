# 机械设计域 UI / 能力复刻第 237 轮验收（2026-12-28）

本轮无 lane（主控真实宿主 UI 探针，**无代码改动**）：用项目自带截图基础设施验证近几轮新增的 Drawing 界面入口在真实宿主中的呈现：Drawing 功能区的“中心标记”“中心线”按钮（r236）、View Palette 的“等轴测/二轴测/三轴测”tile（r229/r230）、Symbols 面板的 6 种气泡形状下拉（r232/r235）。

## 1. 合入提交

| 提交 | 内容 |
|---|---|
| （主控） | 仅新增 `docs/evidence/mechanical-ui-r237-2026-12-28/`（2 探针脚本 + 2 png + 2 log，PNG/日志强制加入）与本文件 + 台账/兼容性说明；无源码/测试/i18n/命令 ID/schema/minor 变更。 |

## 2. 探针结果（Weston headless 1600×1000 + lavapipe 软件 Vulkan，内容区 1600×931；非 OS 键鼠）

输入 `docs/evidence/mechanical-ui-r96-2026-12-26/drawing-mechanical.ymodel`，点 `Sheet1` 进入纸面、切 `工程图` 选项卡：

- **View Palette 探针**（`r237-viewpalette.png/.log`）：ribbon 按钮列表实测含 `等轴测`、`中心标记`、`中心线`；点击 `视图调色板` 后 View Palette 显示 9 个 tile：前视/右视/左视/后视/仰视/**等轴测**/**二轴测**/**三轴测**/标准三视图（DOM `panelButtons` 实测 9 项）；目视布局正常（4 行 tile 网格，无文字截断/溢出；ribbon 注释组中 `中心标记`/`中心线` 两按钮正常显示）。
- **Symbols 面板探针**（`r237-symbols.png/.log`）：点击 `工程图符号` 打开面板；DOM `select` 实测形状下拉 6 项：`圆形/方形/三角形/六边形/菱形/旗形`；目视布局正常（形状下拉显示“圆形”，面板各输入行未重叠）。
- 两次探针 `activeSpace` 均为 paper(1)，`cad_status.error` 无错误；无崩溃/控制台错误。

## 3. 主控验证（2026-12-28，Linux 主开发宿主）

```text
scripts/capture-full.sh --no-build（两次，真实 debug 宿主 + 软件 Vulkan）   PASS（写出 PNG；目视检查通过）
```

未运行：Rust `cargo check`/`cargo test`/clippy/fmt（本轮无代码改动，沿用上一轮 `cad-app --lib` 5394 / `cad-ui-core --lib` 1611 等基线）；`npm test`/`npm run build`（本轮无前端改动，沿用上一轮 6758 通过基线）；`cargo test --workspace --locked` 全量；全量 clippy；web/wasm 构建；其它平台交叉编译；真实 GPU / 物理显示器 / OS 键鼠验收。

## 4. 证据边界

本轮仅为 **Weston headless + lavapipe 软件 Vulkan** 下项目自带截图基础设施得到的真实宿主界面证据，用于布局/文案/DOM 选项数量检查；不能推广为真实 GPU、真机、物理输入、像素 golden 或其它平台验收。无新增命令名（新命令 ID 计数保持 **36/100**；能力计数保持 **242**）；`.ymodel` minor 保持 **98**；无 schema 变更。

边界：探针通过合成 IPC 调用 `cad_command`/`cad_status` 并点击 ribbon 按钮；未在真实画布上执行 `CENTERMARK`/`CENTERLINE` 选中交互（纸面几何由 r236 测试覆盖）；`视图比例` 标签两行换行是既有布局；`Symbols` 提示段较长但未截断控件；截图仅证明当前窗口布局；证据目录强制加入 git。
