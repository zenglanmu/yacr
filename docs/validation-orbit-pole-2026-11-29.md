# 3D orbit 极点行为 + 2D/3D 状态可见（2026-11-29）

**目的**：修复 3D orbit 离开精确俯视时的视角跳变（旧路径旋转 `eye-target` 后从世界轴重推 `up`，
在极点会把屏幕翻 180°），把极点行为变成可选偏好；并在 UI 上直接显示当前是 2D 还是 3D 观察。

**形态**：

- `Camera::orbit_with_mode(yaw, pitch, OrbitPoleMode, min_distance)` 把 yaw/pitch 增量作为四元数
  作用在**整个视图基**上：yaw 绕世界 `+Z`（`Roll` 模式下近极点改为绕视线），pitch 绕 yaw 后的屏幕
  right；`up` 随帧旋转，不再从世界轴重推。`eye`/`target`/`up` 仍是**唯一持久状态**（wire/存档/
  `ViewCamera` 不变，没有新增冗余四元数字段或格式 minor）。
- `OrbitPoleMode`：`clamp`（默认，停在极点）/ `free`（可越过极点、模型可倒置）/ `roll`（近极点横向
  拖动改为屏幕 roll）。持久化 `interaction.orbitPoleMode`，wire/写键 `orbitPoleMode`，Options →
  Drafting「三维旋转极点行为」（1/2/3）。原生指针、ViewCube `cad_orbit`、wasm 会话都经
  `CadSession::orbit` / `HostCore::orbit_pole_mode` 读取同一偏好。
- 2D/3D 可见性：状态栏 `cad/view-mode.ts` 从 `cad_status.view` 显示固定宽度 `2D` /
  `3D · 透视` / `3D · 正交` 芯片；View 标签 `SWITCH2D3D`/`PROJECTION` 用同一份 host view 做
  `aria-pressed`（`activeView`）。缺失/未知 view 不显示、不猜。

## 证据

| 命令 | 结果 |
|---|---|
| `cargo test -p cad-app --lib camera:: --locked` | 43 passed, 0 failed |
| `cargo test -p cad-app viewer_config --locked` | exit 0 |
| `cargo test -p cad-host settings --locked` | 103 passed, 0 failed |
| `cargo test -p cad-ui-core session::tests::tests_settings --locked` | exit 0（含 `free` 越极点 / `clamp` 停住） |
| `cargo test -p cad-ui-core session::tests::tests_commands --locked` | exit 0 |
| `cargo test -p cad-desktop-shell --test setting_commands --locked` | 9 passed, 0 failed |
| `cargo test -p app-linux --lib host::tests::settings_tests --locked` | 2 passed, 0 failed |
| `cargo clippy -p cad-app -p cad-host -p cad-ui-core --all-targets --locked -- -D warnings` | exit 0 |
| `cargo fmt -p cad-app -p cad-host -p cad-ui-core -p cad-desktop-shell -p app-linux -- --check` | exit 0 |
| `python3 scripts/check-architecture.py` | `Architecture OK: 41 packages` |
| `python3 scripts/check-i18n.py` | `i18n OK: 4001 keys, 2 catalogs` |
| `(cd apps/desktop-ui && npx tsc --noEmit)` | exit 0 |
| `node --test options-orbit-pole-mode / options / options-orbit-sensitivity / view-mode / ibl-toggle` | 41 passed |
| `node --test statusbar / coords / mobile-layout / tool-open-ended / tool-parameters` | 93 passed |
| `python3 scripts/check-file-size.py` | **FAILED**：仅 `crates/cad-app/src/app_weldment.rs` 2007 行、`crates/cad-app/src/constraint.rs` 1572 行；两者在 `HEAD` 同为 2007/1572 且本轮未改，属既有红项。本轮触碰文件均 ≤1000（`command_payload.rs` 恰为 1000）。 |

## NOT RUN / 边界

- 未运行 `cargo test --workspace`、完整 `npm test`、`npm run build`、`linux-host-smoke`，以及
  `check-command-docs`/`check-tauri-capabilities`/`check-fixture-manifest`。
- 未做真实 GUI/GTK/WebView 运行、真实 GPU、像素或性能验证；Windows/macOS/Android/Web 运行时
  一律 **NOT VERIFIED**。本记录中的“通过”只是上述契约/单元测试与编译证据。
- `roll` 的“近极点”阈值是固定的 10°（`POLE_ROLL_BAND_RADIANS`），不是用户可调项。
- Web 的 Options 仍只在会话内持久；极点偏好同样按该载体既有规则工作，真实浏览器运行时未验证。
