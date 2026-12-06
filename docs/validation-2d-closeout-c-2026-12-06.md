# 属性文件与 ViewCube 手势收口（2026-12-06）

本批把 `ATTOUT`/`ATTIN` 从“无属性模型”的过期拒绝改成真实宿主文件通道，并给 ViewCube 的
`cad_orbit` 增加 begin/end 边界。**命令计数不变**：`ATTOUT`/`ATTIN` 仍为部分实现，`VIEWBACK`/
`VIEWFORWARD` 仍为部分实现（pinch 未收口）。

## 1. 已接线

- **ATTOUT <path.csv>**：导出预选顶层 `INSERT` 的全部块属性为 RFC4180 CSV，表头
  `block,entity,tag,value`；`entity` 为十进制 `EntityId`。经宿主 `write_named_file` 写盘，只读、
  Viewer-legal。无选择/非 INSERT/无属性/坏路径具名拒绝；无文件系统
  `unsupported-runtime: attout`。
- **ATTIN <path.csv>**：经宿主 `read_named_file` 读同一 CSV；整文件先校验（表头、重复行、实体、
  块名、tag），再用一个 `AttributeCommand::Import` 事务应用全部值（一次修订/一步撤销）。未知实体/
  块/tag、重复行、坏文件写前拒绝；无文件系统 `unsupported-runtime: attin`。
  - 声明边界：只写 `INSERT` 上已存在的值 tag（不物化缺 tag）；不特判 `constant` 标记；只接受
    `.csv`（AutoCAD `.txt` 拼写按 `attin.path` 拒绝）；`ATTEXT`/`-ATTEXT`/`EATTEXT`/`-EATTEXT`
    保持具名拒绝。
- **ViewCube orbit phase**：`OrbitDelta` 增加 `phase`（`begin`/`update`/`end`，省略为 `update`），
  `cad_orbit` 接受可选参数；未知 phase → `orbit.unknown_phase`。`End` 调用
  `HostController::end_navigation_gesture`，不旋转、不碰相机；Begin/Update 走原路径。Linux/
  Windows/macOS/Android 的 owner tick 与 Web 内联/合成路径共用 `apply_orbit`。前端 coalescer 在首帧
  发 `begin`、后续 `update`、抬起/取消发一次 `end`；未发 begin 不发 end。
- **前端**：`ATTOUT`/`ATTIN` 的 `.csv` 参数语法、`requiresArgument`（裸选择子拒绝）、catalog 分类
  与两份 i18n 提示同步；`ATTEXT`/`EATTEXT` 仍是拒绝。

## 2. 验证（Linux x86_64，本机）

| 命令 | 结果 |
|---|---|
| `cargo test -p cad-ui-core attout --locked` | PASS（**6 passed**） |
| `cargo test -p cad-ui-core attin --locked` | PASS（**8 passed**） |
| `cargo test -p cad-ui-core orbit --locked` | PASS（**19 passed**） |
| `cargo test -p cad-app attribute --locked` | PASS（**43 passed**） |
| `cargo test -p cad-app attin --locked` | PASS（**5 passed**） |
| `cargo test -p cad-app navigation --locked` | PASS（**2 passed**） |
| `cargo test -p cad-app zoom_previous --locked` | PASS（**11 passed**） |
| `cargo check -p app-linux -p app-windows -p app-macos --all-targets --locked` | PASS |
| `cargo check -p app-android --target aarch64-linux-android --locked` | PASS（无 NDK 链接；仅类型检查） |
| `cargo test -p app-web --locked` | PASS（**155 passed**） |
| `cargo check -p app-web --target wasm32-unknown-unknown --locked` | PASS（既有 dead-code 警告） |
| `cargo clippy -p cad-ui-core -p cad-app -p cad-desktop-shell --all-targets --locked -- -D warnings` | PASS |
| `cargo fmt --all -- --check` | PASS |
| `(cd apps/desktop-ui && npx tsc --noEmit)` | PASS |
| `(cd apps/desktop-ui && npm test)` | PASS（**2288 passed, 0 failed**） |
| `python3 scripts/check-i18n.py` | PASS（4285 keys，两目录一致） |
| `python3 scripts/check-command-docs.py` | PASS |
| `python3 scripts/check-file-size.py` | PASS |
| `git diff --check` | PASS |

## 3. NOT VERIFIED / 不在范围

- 仅 Linux 本机 Rust/前端契约；**ATTOUT/ATTIN 的真实文件对话框路径、ViewCube 真实 GUI 拖拽**未做
  视觉/像素验证；GUI/GPU/像素/真机 **NOT VERIFIED**。
- Windows/macOS/Android/Web 运行时 **NOT VERIFIED**；本批只做跨目标编译/契约。
- `ATTEXT`/`EATTEXT` 的模板/格式提取、`ATTOUT`/`ATTIN` 的 `.txt` 拼写与 `constant` 语义、pinch
  手势起止边界仍是显式缺口。
