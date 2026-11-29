# 应用域模态框、机械域环绕、视图冻结修复验证（2026-11-29）

范围：

- 应用域切换器从右上角锚定 popover 改为**居中模态框**（选择先暂存，确定/关闭才生效），
  不再遮住右上角的视图立方；
- 视图立方在**不能环绕**时（2D 平面或载体拒绝）用共享错误条显式报告原因，而不是静默无反应；
- 透视缩放的**模型相对下限**（文档包围球半径的 1 %，且不低于 `MIN_3D_DISTANCE`），环绕也
  按同一下限回收已经塌缩的相机；
- `cad-engine` 的 **flags-only 发布补记 `prepared_identity`**：同一 base/highlight 的发布在
  `input_revision` 前进后不再让渲染门永久停在 `Preparing`；
- Linux WebKitGTK `web-process-crashed` 处理器返回 `gboolean`（`FALSE`），避免 crash hook
  自身 panic 中止整个应用。

## 1. 真实 GPU 冻结证据（修复前）

环境：本机 GNOME/Mutter Wayland + Vulkan `Quadro P620`，release 二进制（修复前），
`fixtures/perseverance_rover.glb`（本地未提交样本），`YACR_PROBE_CAD_SCRIPT` 合成 IPC
（不是真实鼠标）：

- 打开模型后状态为 `mode=3d`、252 个实体；脚本连续执行环绕与滚轮缩放，
- 第一次环绕后渲染门 `pan-wait gate=Preparing`，`prepared_token` 仍在前进但
  `prepared_identity=Some(5)`，`input_rev` 已到 `21`，`ready_rev=None`，
  `frames_rendered=50` 不再增长；`view_rev` 继续增长到 578（相机在动、画面停在最后一帧）。
  这正是“转/缩一段时间后视图不动，切回二维又恢复”的形态：2D 切换触发的完整发布绕开了
  这个永久 `Preparing`。
- 同一次运行随后 WebKit 报 `web-process-crashed`，host 的 crash hook 以
  `Signal 'web-process-crashed' ... required return value of type 'gboolean' but got None`
  panic 并中止进程；这是独立的宿主缺陷，已一并修复。
- WebKit 的**具体终止原因**：`web-process-crashed` 本身没有 reason 参数（原日志只能写
  “unknown”）；新增 `web-process-terminated` 监听后，真实运行打印
  `webview web-process-terminated: crashed`，即 `WEBKIT_WEB_PROCESS_CRASHED`（枚举 **0**），
  **不是** `exceeded-memory-limit`（1）或 `terminated-by-api`（2）。

这是一次**合成输入 + 真实 GPU**的有界运行，不是真实鼠标、像素、性能或产品验收；GLB 是
本机未提交样本。

## 2. 修复后的契约测试

```text
cargo test -p cad-app --lib camera:: --locked
# 37 passed

cargo test -p cad-app --lib view_zoom_floor --locked
# 1 passed

cargo test -p cad-engine --lib settle --locked
# 18 passed, 1 ignored

cargo test -p cad-engine --lib same_base_flags_only --locked
# 1 passed（未修复时该用例失败：prepared_identity Some(1) != Some(2)）

node --test test/domains.test.ts
# 15 passed

(cd apps/desktop-ui && npm test)
# tsc --noEmit + 2202 passed, 0 failed

(cd apps/desktop-ui && npm run build)
# exit 0

cargo test -p app-linux --lib every_existing_reset_trigger --locked
# 1 passed（crash hook 必须返回 gboolean）

cargo fmt --all -- --check
# 0
cargo clippy -p cad-app -p cad-engine -p app-linux --all-targets --locked -- -D warnings
# 0
python3 scripts/check-i18n.py
# 0（3989 keys）
python3 scripts/check-architecture.py
# 0（41 packages）
python3 scripts/check-file-size.py
# 1：仅既有 app_weldment.rs（2007）/ constraint.rs（1572）越界；本轮文件均 <1000
```

新增/更新的契约：

- `crates/cad-app/src/tests/view_zoom_floor.rs`：
  `perspective_zoom_stops_at_the_model_relative_floor_and_orbit_keeps_it`；
- `crates/cad-engine/src/render/contracts/settle.rs`：
  `a_same_base_flags_only_publication_records_the_current_input_identity`；
- `apps/desktop-ui/test/domains.test.ts`：居中模态框、暂存选择、OK/Close、无锚定 popover；
- `apps/desktop-ui/test/viewcube.test.ts`：不可环绕的拖动走 `shell.reportError(orbitHint)`。

## 3. 修复后的真实 GPU 补跑

同一台机器、同一 `Quadro P620`、同一 release 构建（修复后）重新运行缩短版脚本（4 轮环绕 +
滚轮 + 悬停，1920×750 最大化窗口）：

- `pan-wait` 每个 identity 前进都恢复为 `gate=Ready`，且
  `prepared_identity` 与 `input_rev` 同步（例如 `Ready input_rev=6 ... prepared_identity=Some(6)`、
  `Ready input_rev=12 ... prepared_identity=Some(12)`），不再停留在旧 identity；
- `frames_rendered` 随 `view_rev` 继续增长（脚本结束时 `view_rev=132`、
  `frame_id≈2880`；旧构建同一位置停在 `frames_rendered=50`、`ready_rev=None`），
  `cad-frame` 持续 `complete=current_scene`；
- 脚本自身完成并读回 `mode=3d`、`distance=3.37`、`error=null`。

**同一次运行仍出现独立的 `web-process-crashed: unknown web process termination`**（脚本结束后，
 CAD surface 仍在出帧）。为排除是本轮导航修改引入，另跑了一次**不注入任何脚本、只打开 GLB**
 的基线：同样出现一次 `web-process-crashed`。因此：

- 本轮修复的是**渲染发布门冻结**（画面停止但 CAD 线程仍活；2D 切换可恢复）与 crash hook
  自身 panic；WebKit 子进程死亡本身**不在本轮修复范围**，在基线上也存在，归为独立的
  WebKit/环境问题，**NOT FIXED / NOT EXPLAINED**。
- 修复后的 crash hook 返回 `FALSE` 而不是 `None`，所以即使 web 进程死亡，host 也不会再
  以 “required return value of type gboolean but got None” 中止。

## 4. NOT RUN / 边界

- 修复后的 release 二进制真实 GPU 补跑：见 §3（已完成，合成输入）。
- WebKit 子进程死亡本身：**NOT FIXED / NOT EXPLAINED**。补充定位：不打开任何文档的
  **起始页**同样复现；`WEBKIT_DISABLE_DMABUF_RENDERER=1`、
  `WEBKIT_DISABLE_SANDBOX_THIS_IS_DANGEROUS=1`、`WEBKIT_DISABLE_COMPOSITING_MODE=1`
  都不能避免；因此不是 GLB/导航/DMABUF/沙箱/合成模式单独触发的。系统里同一
  `WebKitWebProcess` 的旧 apport 报告显示 **SIGABRT（signal 6）**；当前运行没有可用的
  新 core/符号化栈（core 被截断、系统 WebKit 无 dbgsym），具体 abort 断言仍未知。宿主已应用
  NVIDIA/Wayland 的 `__NV_DISABLE_EXPLICIT_SYNC=1` quirk（上游 WebKitGTK #280210），该崩溃
  仍出现。host 只保证不再因 crash hook 的返回类型而 abort，并把原因写进日志/宿主状态。
- 真实鼠标/触控拖动、像素差、帧率/性能、长时间压力：**NOT RUN**。
- Windows/macOS/Android/Web 运行时：**NOT RUN**；只有本机 Linux 编译/契约与上面的有界 GPU 运行。
- 该 GLB 是公开 NASA 资产的本地副本，未提交、不在 `fixtures/manifest`。
