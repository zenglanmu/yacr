# 验证记录：solidcore 依赖升版与适配（2026-12-13）

范围：`cad-kernel-solidcore` 的五个 git 依赖（`solidcore` / `solidcore-convert` /
`solidcore-ops` / `solidcore-record` / `solidcore-tess`）从
`f17599cbfa99b420ea9bc24531ad2a808dbda34c`（2026-11-25 16:22 UTC）升到上游 `main` 的
**`f4351c352ce73b33552d15bb330cae94820f7fa8`**（2026-12-13 08:01 UTC，pin 之间 **1,582** 个上游
提交）。仍固定 revision，无 `[patch.crates-io]` 键，`vendor/` 未动，`Cargo.lock` 只改这组上游
crate（新增传递 crate `cad-geom` / `cad-mesh` / `cad-values` / `cad-refusals` 与若干
`solidcore-*`）。

**这不是能力验收**：本轮只证明编译、既有契约测试与静态门禁通过。上游在 1,582 个提交里继续
改动几何、record 版本与错误分类；本仓库的断言只覆盖 ADR-0036 已接线的操作。其它平台、真实
窗口/GPU/像素与第三方 CAD 接受性一律没有新证据。

环境：Linux x86_64，Rust 1.99.1（`rust-toolchain.toml`），全部 `--locked`，本轮命令带
`CARGO_NET_OFFLINE=true`（见 §3 网络说明）。

## 1. 适配改动

- `crates/cad-kernel-solidcore/Cargo.toml` / `Cargo.lock`：五个依赖 pin 更新；`UPSTREAM_REVISION`
  改为 `f4351c352ce7`、`UPSTREAM_VERSION` 改为 `1.0.1+f4351c352ce7`（上游 `solidcore` crate
  版本仍是 `1.0.1`）。
- `src/record/surface.rs`：上游新增 `Surface::Sweep { definition }`（螺旋扫掠壁的 definition
  label）。本轮只给它一个具名 `type_key("sweep")`，`to_brep` 仍按 `solid.lift_unsupported` 拒绝
  ——不把 `Face.nurbs` 当已证明的几何，也不新增能力声明。
- `src/error/lift_requires_planar.rs`：`solidcore_ops::Error::Status` 已被上游标为 deprecated
  （RFC 0024 §7.4：改用 `is_generic_kernel_failure()` 或 typed cause）。chamfer / fillet /
  extrude / revolve 的映射由 `Status(_)` 模式改为 `error if error.is_generic_kernel_failure()`
  守卫；稳定的 `solid.*_failed` / `solid.kernel_failed` 分流不变。
- `src/error.rs`：测试夹具的 `Error::TooLarge` 补上游新增的 `builds` / `below` 字段；测试模块
  保留对旧 `Status(1001)` 兼容映射的断言（`#[allow(deprecated)]`，只覆盖测试）。
- `tests/fillet/fillet_r.rs`：label census 补 `Surface::Sweep => "sweep"`。
- 文档：`docs/3d-solidcore-and-mesh-import.md`、`docs/adr/0036-…`（依赖表、注册串与 §13 的
  2026-12-13 附记）、`THIRD_PARTY_NOTICES.md` 的 pin 与同仓库传递 crate 事实同步。
- record 的 `VERSION` 由上游从 4 升到 5（新增 offset blend definition）；本适配器只写普通
  B-rep，版本号直接取上游 `VERSION` 常量，`Cargo.lock` / 既有测试自动跟随，无需改读取器。

## 2. 已运行

| 命令 | 结果 |
|---|---|
| `cargo check -p cad-kernel-solidcore --all-targets --locked` | exit 0 |
| `cargo test -p cad-kernel-solidcore --locked -- --test-threads=1` | **141 passed**（70 + 3 + 22 + 8 + 8 + 9 + 6 + 2 + 5 + 1 + 7，另有 1 个空测试二进制 0 passed） |
| `cargo clippy -p cad-kernel-solidcore --all-targets --locked -- -D warnings` | exit 0 |
| `cargo check -p app-linux --all-targets --locked` | exit 0（1m30s） |
| `cargo check -p app-web --target wasm32-unknown-unknown --locked` | exit 0（仅既存 `dead_code` 警告） |
| `cargo test -p cad-kernel-adapter --test tessellator_seam --locked` | 8 passed |
| `cargo test -p cad-cli-tools --test solid_options --test solid_command --test solid_boolean_multi_shell --locked -- --test-threads=1` | 1 + 17 + 7 passed |
| `cargo fmt --all -- --check` | exit 0 |
| `python3 scripts/check-architecture.py` | `Architecture OK: 41 packages` |

`cad-cli-tools` 的 solid 用例链接真实内核，覆盖 `BOX`/`CYLINDER`/`SPHERE`/`TORUS`/`PYRAMID`
与布尔/倒角/圆角/`PRESSPULL` 等命令路径；`cad-kernel-solidcore` 的集成测试覆盖 primitive、
boolean、chamfer、fillet、offset face、extrude、revolve、mass properties 与 NURBS 显示。

## 3. 网络说明

本机直连 `github.com` 的 git pack 在传输末尾反复被 TLS/sideband 中断；`ghfast.top` 等镜像的
git 端点亦握手失败。实际采用：

1. `codeload.github.com` 的 commit tarball（75.6 MB，可完整下载）解开后，用
   `git write-tree` 复现出与原 commit **完全相同的 tree**（`c448d7a7…`），再写入原 commit
   对象，得到本地 `f4351c35…`；
2. 通过 `ghproxy.net` 对该仓库执行
   `git fetch --unshallow --filter=blob:none`，把 **5,715 个提交**的完整历史补进 Cargo 的 git
   缓存（非 shallow）；
3. blob-filtered fetch 不带齐 checkout 所需的全部 blob，因此把 tarball tree 的 loose objects
   补进同一缓存，再用 `cargo check` 验证 checkout；
4. `Cargo.lock` 记录的仍是 canonical GitHub 源，仓库不含镜像配置；上述只是本轮验证机上的
   缓存准备。

## 4. NOT RUN / NOT VERIFIED

- **全量门禁/测试**：`cargo test --workspace --locked -- --test-threads=1`、全量
  `cargo clippy --workspace …`、`check-tauri-capabilities.py`、`check-fixture-manifest.py`、
  `check-command-docs.py`、`check-i18n.py`、`check-workflows.py` **NOT RUN**。
- **其它载体**：Windows / macOS / Android 的编译或运行 **NOT RUN**；本轮只有 Linux 与 wasm
  目标检查。`native-below` 真实窗口、GPU、像素、性能 **NOT VERIFIED**。
- **上游几何差异**：1,582 个提交里的布尔/扫掠/圆角/record 格式变化没有逐用例 golden 对照；
  本仓只跑自己已接线的操作与既有断言。上游新增能力（shell、sweep/skin、STEP、HLR、deform、
  meshfit、threads 等）**未接线**。
- **`Surface::Sweep`**：只做了具名拒绝，没有做 definition 认证或 `Face.nurbs` 承载；真实螺旋
  扫掠体仍不可编辑/显示。
- **第三方接受性**：ACIS 写出仍只有本仓库/acadrust 自读证据；本轮没有改变写出器。

## 5. 边界结论

- “升版通过”只代表**编译 + 本仓既有内核契约 + 静态门禁**通过；不代表上游 1,582 个提交的几何
  行为与旧 pin 等价，也不代表新增上游能力可用。
- pin 选在 2026-12-13 08:01 的 `main` 提交（`f4351c35…`）。下一次升版应重新跑本文件 §2 的
  命令，不应直接沿用本轮结论。
- `Surface::Sweep` 与 `Error::Status` 的迁移是**编译/分类适配**，不是能力扩展；ADR-0036 的
  拒绝码表与能力位保持不变。
