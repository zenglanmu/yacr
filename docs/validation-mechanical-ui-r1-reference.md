# Validation — mechanical UI reference r1（2026-12-25）

本记录只覆盖本轮“官方界面参考包”文档 lane，不是应用界面/像素/GPU 验收。

## 已执行

- 使用 `curl -L --max-time 25 -A 'Mozilla/5.0 (X11; Linux x86_64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0 Safari/537.36'`
  抓取 `help.solidworks.com/2026` 以下页面：
  `c_user_interface_overview.htm`、`c_commandmanager.htm`、`c_menu_bar.htm`、
  `c_featuremanager_design_tree.htm`、`t_filtering_the_featuremanager_design_tree.htm`、
  `r_pm_overview.htm`、`r_ConfigurationManager_configurations.htm`、
  `c_heads_up_view_toolbar.htm`、`c_selection_breadcrumbs.htm`、`r_task_pane.htm`、
  `c_toolbars.htm`、`c_graphics_area_solidworks.htm`、`c_search.htm`，以及
  `acadhelp/c_moving2d3d_screen_layout.htm`。
- 从页面 `__NEXT_DATA__` 的 `helpContentData.helpText` 提取正文；从正文 `<img src>` 下载官方
  `*.image` 原始字节，选出 12 张复制为
  `docs/reference/solidworks-2026/*.png`（未重编码/裁剪）。
- 用 `read_image` 逐张查看 12 张收录图（UI Overview 另做了顶部/左侧/管理器/过滤/面包屑等
  放大的裁切查看）；页面 HTML 未提交仓库。
- 用 Python/PIL 对 `ui-overview.png` 做行/列采样、颜色采样和坐标定位；结果写入
  `docs/reference/solidworks-2026/ui-spec.json` 与
  `docs/solidworks-2026-ui-reference.md`。示例断言可复现：
  `Image.open(...).size == (421, 512)`，`(300,35) == (192,192,192)` 等。
- 对 `commandmanager-features-sketch-tabs.png`（499×113）与
  `commandmanager-assembly-predictor.png`（678×212）做了页签带 y 坐标采样。
- 用 `git status --porcelain` 与显式路径暂存（仅 `docs/reference/solidworks-2026/**` 与
  `docs/solidworks-2026-ui-reference.md`、本文件）。

## 未执行（NOT RUN）

- `cargo test` / `cargo build` / `cargo check`：NOT RUN。
- `npm test` / `npm run build` / 任何前端构建：NOT RUN。
- 应用启动、真实界面截图、GPU/像素/性能验收：NOT RUN。
- 未验证 `Lifecycle and …` 的完整标签；未验证工程图等文档类型的页签顺序。
- 未验证 heads-up 工具栏每个图标的官方文字名称（只做了截图读图与顺序对比）。
- 未验证当前 mechanical 域行为（选择树滚动、PropertyManager 浮动/停靠、split bar 真实交互）；
  文档 §5 的代码差距是静态代码阅读结论。

## 证据边界

- 参考图是官方 2026 英文帮助插图，不是本机应用运行截图。
- 主图含官方蓝色编号标注（`#005686`），测量时已避开或注明被标注覆盖的行/列。
- `docs/` 下的参考数字只用于内部设计对齐；UI 用户可见文案不得写入参考产品名。
