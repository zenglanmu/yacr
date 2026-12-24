# 机械设计域 UI 复刻第 2 轮验收（2026-12-25）

本轮把第 1 轮留下的几个直接可见缺口落地：左侧管理器顶部收敛为 4 个主页签 + 更多菜单，
自有数值工具条默认收起；新增图形区左上选择面包屑；悬浮视图工具栏按官方分组重排；
CommandManager 支持官方手册记录的 Ctrl+PageUp / Ctrl+PageDown 切页。

**证据边界**：截图来自 Xvfb 1600×1000 虚拟显示上的真实 Linux X11 `native-below` 宿主；
本机没有可向该 X11 表面呈现的 Vulkan 设备（llvmpipe 不能 present），所以图形区在截图中为
黑色。截图与探针只作为 chrome/layout 证据，不是 GPU、画布像素、物理显示器或真实键鼠验收。
探针中的点击/输入/键盘事件为真实宿主页面内的合成 DOM 事件，不是 OS 级输入。其它平台
运行时 **NOT VERIFIED**。

## 1. 合入提交

| 提交 | 内容 |
|---|---|
| `ee2248a08` | CommandManager Ctrl+PageUp/PageDown 循环切页；仅机械域 below 模式监听，文本输入/popup/defaultPrevented 守卫，纯循环 helper |
| `0672567bd` | 左侧管理器 4 主页签 + More 菜单（配合/图纸），特征数值工具条默认折叠、编辑特征自动展开；新增 2 个 i18n key |
| `df05cb706` | Heads-up View toolbar 按 zoom/section/orientation/navigation 分组排序，3 个显式分隔元素替代 nth-child hack |
| `1a70f6630` | Selection Breadcrumbs 真实投影：文档 basename → 匹配的机械树行 → 选中对象类型/实体；可选择的真实 id 通过既有 `cad_select_entities`；新增 1 个 i18n key |

## 2. 本轮界面变化

- **管理器**：FeatureManager / PropertyManager / ConfigurationManager / 外观始终在页签条上；
  “配合”“图纸”收进 `…` 菜单，当前次要管理器会显示自己的活动页签。全部 6 个管理器仍可
  到达，原面板/命令未删除。
- **自有的特征编辑/焊件工具条**：仍在树上方，但默认折叠为“参数工具”一行；右键“编辑特征”
  或双击特征行会展开它，原字段、prefill、focus、命令和错误回调保持不变。
- **选择面包屑**：图形区左上角显示单选择路径，样式沿用参考图的浅灰前序块与蓝色当前块；
  多选/无选择/非机械域/移动端/viewer 不渲染。树读取带 live key + stale guard，失败时仍
  可用无树的“文档 → 类型 #id”回退，不造祖先。
- **Heads-up View toolbar**：现有真实入口顺序为 范围缩放 → 上一个视图 → 剖切平面 →
  等轴测 → 视觉样式 → 环绕 → 平移 → 放大 → 缩小；组间 3 个分隔符。官方图中有、而本仓库
  没有真实命令的 Hide/Show、Appearance、Scene、View Settings 仍不放按钮。
- **CommandManager 键盘**：仅机械域（tabs-below）响应 Ctrl+PageDown/Ctrl+PageUp，
  循环真实页签；只在真实切页时阻止默认行为，不碰文本输入、弹窗或已处理事件。

## 3. 主控验证

```text
(cd apps/desktop-ui && npm test)
  PASS: 5201 passed / 0 failed（含 tsc 多 tsconfig；第 1 轮基线 5168，本轮 +33）
  定向 round-2 测试：89 passed / 0 failed
(cd apps/desktop-ui && npm run build)
  PASS: EXIT 0
  dist/assets/index-76EvXCQq.css 722.39 kB
  dist/assets/index-BkIxalIk.js 4,466.43 kB
python3 scripts/check-i18n.py       PASS: 10571 keys，2 catalogs
python3 scripts/check-file-size.py  PASS: 6723 code files，limit 1000
python3 scripts/check-file-naming.py PASS
cargo build -p app-linux --bin yacr --features tauri/custom-protocol --locked
  PASS: EXIT 0（Finished dev profile，11.57s）
```

## 4. 真实宿主探针（Xvfb）

- 夹具：`apps/desktop-ui/test/fixtures/mechanical-feature-history.ymodel`，1600×1000，
  真实 X11 `native-below` 宿主；通过 `YACR_PROBE_CAD_SCRIPT_FILE` 在页面内执行探针脚本。
- **管理器/工具条**：`toolsDefaultOpen=false`，`toolsSummary="参数工具"`；点击 summary 后
  `toolsOpened=true`，再点后 `toolsClosedAgain=false`。主页签数 `4`，More 按钮存在，
  More 菜单项 `["配合","图纸"]`。
- **Heads-up 顺序**：按钮 title 依次为 范围缩放、上一个视图、剖切平面、等轴测、视觉样式
  （VSCURRENT）、环绕、平移、放大、缩小；`headsupSeparators=3`。
- **键盘**：合成 Ctrl+PageDown 前活动页签“特征”，后为“草图”；`dispatchEvent` 返回
  `false`（即被 `preventDefault`）；Ctrl+PageUp 恢复“特征”。
- **面包屑**：选择真实树行 `{kind:"body", id:100, token:"solid"}` 返回
  `{"accepted":true}`；`treeRows=5`；面包屑文本为
  `mechanical-feature-history.ymodel 拉伸 差集 抽壳 实体 #100`，分段
  `["mechanical-feature-history.ymodel","拉伸","差集","抽壳","实体 #100"]`。
  此夹具中三条特征历史行共享 target body id 100，所以真实匹配结果包含它们；没有合成
  不存在的节点。
- 产物：
  `docs/evidence/mechanical-ui-r2-2026-12-25/breadcrumb-default-xvfb.png`
  （默认折叠工具区 + 4 页签 + 面包屑 + Heads-up 分组）；
  `docs/evidence/mechanical-ui-r2-2026-12-25/manager-more-tools-open-xvfb.png`
  （More 菜单打开 + 参数工具展开）。
- 未能验证：真实 GPU/画布（截图黑色）、Wayland/P620、真实 OS 键鼠/IME/焦点、像素 diff、
  Windows/macOS/Android/Web 运行时；面包屑点击后再次选择未在本轮探针复测。

## 5. 与参考的剩余差距（下一轮候选）

1. 顶栏仍是通用标题栏/工作区选择；官方是 Menu Bar 内嵌应用标识 + Quick Access Tools /
   Search / Help 的顶层布局。
2. 左侧树根仍显示文档的完整路径；可改为与面包屑一致的真实 basename（不丢文档身份）。
3. 官方管理器 split bar（可拖拽带）与面板宽度拖拽尚未实现；当前 More 菜单只在有次要
   管理器时出现，无 `>` 溢出/重排弹出。
4. 官方面包屑的隐藏条件（打开 PropertyManager、注释/尺寸选择）、Show breadcrumbs 选项、
   指针放置与 D 键尚未接线；本轮只实现单选择 + 机械域 + 文档存在。
5. 官方 Heads-up 的 Hide/Show、Edit Appearance、Apply Scene、View Settings 仍无真实命令，
   不伪造；后续有真实后端后再补。
6. CommandManager 页签仍为固定 7 个已验证入口，未按零件/装配/工程图上下文动态切换；
   官方 Context-sensitive 行为留待后续。
7. 无参考图逐像素自动化 diff；上述真实宿主截图仍需人工审阅，且图形区无渲染。
