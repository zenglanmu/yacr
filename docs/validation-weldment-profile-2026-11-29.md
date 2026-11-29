# 焊件型材库：WELDPROFILE + STRUCTURALMEMBER PROFILE（minor 48，2026-11-29）

文档级型材目录：`WELDPROFILE ADD <name> RECT <w> <h>` / `ADD <name> TUBE <size> <wall>` /
`RENAME <old> <new>` / `DELETE <name>`；`STRUCTURALMEMBER PROFILE <name>` 用目录截面建构件。
目录写 `tables/weldment-profiles.json`（minor 48），成员行记录所用型材名。

## 1. 已接线

- **目录**（`WeldProfile`）：名 1–32 位字母/数字/`_-.`；RECT 宽高 1–500；TUBE 为方管，wall
  正且小于半截面（`weldment.profile_wall`）；上限 32 条（`weldment.profile_cap`）、重名
  `weldment.profile_exists`、缺失 `weldment.profile_missing`；删除被构件引用的型材按
  `weldment.profile_in_use` 拒绝；RENAME 同步更新引用成员的 `profile` 名。
- **构件**：`STRUCTURALMEMBER PROFILE <name>` 解析目录截面；RECT 直接用矩形截面拉伸，TUBE 先按外
  方形拉伸、再沿同方向减去做内腔的棱柱（两端各延伸 1 单位，端部开放）；`STRUCTURALMEMBER <size>`
  仍是方形实截面。成员行新增可选 `profile` 字段（随 `tables/weldment.json` 保存），`size` 取
  截面较长边用于树显示。
- **持久化**：`tables/weldment-profiles.json`（minor **48**）行 `{name,kind,width,height,wall?}`；
  打开时校验名称唯一/尺寸合法。成员行的 `profile` 名在打开时原样恢复。
- **前端**：结构件工具栏新增“型材名”输入：留空用 `STRUCTURALMEMBER <size>`，填写则发
  `STRUCTURALMEMBER PROFILE <name>`；新增目录命令行 builders（前端契约测试覆盖）。
- **明确未实现**：型材库的 UI 目录编辑器（增删改目前走命令行）、轮廓/草图选择、端部斜切/修剪、
  焊件切割清单、焊缝符号与焊件工程图。

## 2. 验证

| 命令 | 结果 |
|---|---|
| `cargo test -p cad-app --lib --locked tests::drawing::weldment` | PASS（**8 passed**：型材目录 TUBE/RECT、方管布尔、RENAME 同步成员、DELETE 在用拒绝、重名/壁厚/缺失拒绝；既有构件/端盖/角撑板/焊缝） |
| `cargo test -p cad-app --test weldment_profiles --locked` | PASS（**1 passed**：目录与成员 profile 名保存/安装恢复） |
| `cargo test -p cad-store-zip --test weldment_minor --locked` | PASS（**5 passed**：44–48 档） |
| `cargo test -p cad-app --lib --locked` | PASS（**3651 passed**） |
| `cad-host` / `cad-ui-core` / `cad-domain` / store / `app-web` | PASS（**517 / 1007 / 295 / 49 / 155 passed**） |
| `(cd apps/desktop-ui && npm test)` | PASS（**2197 passed**：目录命令行、结构件型材输入） |
| `cargo check --workspace --all-targets --locked` | PASS |
| fmt / clippy（6 crate，`-D warnings`）/ file-size / i18n（3974 keys）/ architecture / command-docs / fixture-manifest / `git diff --check` | PASS |
| 域 chrome 基线 | **6/6 0.000%**（mechanical/assembly 基线因工具栏新增型材名输入已更新；软件 Chromium） |

**验收截图**：`apps/desktop-ui/test/golden/ui/mechanical-weldment-profile.png`。fixture 定义
`T40x4`（方管 40×4）与 `R30x20`（矩形 30×20），Z/X 两根用方管、Y 一根用矩形：视口可见两根
开口方管（端部空心）与一根实心矩形横梁；FeatureManager 显示“焊件 (3)”与三行“结构件”
（40.00/40.00/30.00）；工具栏含结构件尺寸 + 型材名输入。

## 3. NOT VERIFIED / 不在范围

- 目录编辑只有命令行入口；无型材轮廓库/草图轮廓、端部斜切/修剪、切割清单、焊件工程图与焊缝符号。
- 方管端部开口为布尔贯穿结果；无封口/斜接。
- 截图是软件 Chromium 的布局/DOM 证据；真实 GPU、真机与 Windows/macOS/Android/Web 运行时
  **NOT VERIFIED**。仿真域未实现。
