# BIM R7 `LOADFAMILY` 验证记录（2026-12-30）

本子代理的交付约束禁止运行编译/测试命令，因此以下命令均 **NOT RUN**，不得写成已通过：

| 命令 | 结果 |
|---|---|
| `cargo test -p cad-connector-rvt --lib --locked` | **NOT RUN**（新增 `read_family_bytes` 与映射测试） |
| `cargo test -p cad-db --lib --locked` | **NOT RUN**（新增定义表整表写/upsert/history 接口） |
| `cargo test -p cad-history --lib --locked` | **NOT RUN**（新增独占 lane 与字节估算） |
| `cargo test -p cad-app --lib --locked -- --test-threads=1` | **NOT RUN**（新增 `tests/drawing/bim_r7_loadfamily.rs`） |
| `cargo test -p cad-ui-core --lib --locked` | **NOT RUN**（新增 `tests_commands/bim_r7_loadfamily.rs`） |
| `(cd apps/desktop-ui && npm test)` | **NOT RUN**（新增 `bim-r7-loadfamily.test.ts` 并同步 6 个快照） |
| `cargo check -p app-web --no-default-features --features viewer --locked` | **NOT RUN**（验证无 `formats-rvt` 时的 cfg 分支） |
| `cargo fmt --all -- --check` / clippy / `check-architecture.py` / `check-file-size.py` / `check-i18n.py` / `check-command-docs.py` | **NOT RUN** |

新增/修改的测试覆盖意图：

- `cad-connector-rvt`：`PartAtom` 字节读取（合成 CFB fixture）、无类型 scaffold 读成空类型、
  非 CFB 拒绝、taxonomy fallback category。
- `cad-app`：synthetic `FamilyMetadata` 的完整行 schema、确定性 id、幂等/更新计数、
  `LOADFAMILYTYPE` 精确选择与 `type_missing`/`empty` 零写入、undo/redo 整表恢复、
  合成 `synthetic-family.rfa` CFB 的完整解析命令路径、坏字节与缺 payload 零写入。
- `cad-ui-core`：命令归一化与 Work-only、路径/两段 split 语法、内存宿主读取成功写入并投影
  到 `cad_status.bimFamilies`、无文件系统 `unsupported-runtime: loadfamily`、`loadfamily.read`、
  `loadfamily.parse`、`loadfamily.empty`、`loadfamily.type_missing`、Viewer 拒绝且零写入。
- `apps/desktop-ui`：Arg 语法、大小写保留、BIM 域归属、catalog 行与已有中英文键。

未验证边界见 `docs/bim-r7-loadfamily.md` §9（1 MiB `read_named_file` 上限、无 PartAtom 族
fallback 未实现、插件子模块未初始化、真实 Autodesk 族样本未跑）。
