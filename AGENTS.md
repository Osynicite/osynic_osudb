# AGENTS.md

本文件面向在该仓库中工作的编码 Agent 和自动维护工具。开始修改前先读完本文件；
面向人的贡献流程见 [CONTRIBUTING.md](CONTRIBUTING.md)。

## 项目概览

- `src/entity/`：可直接序列化的实体（`OsuDB`、`Beatmap`、`ScoresDB`、`CollectionDB`、`Replay`）与枚举。
- `src/io/read.rs`：nom 解析器、`from_bytes` / `from_file` 入口、回放动作与时间转换。
- `src/io/write.rs`：`Writable` trait 及所有二进制写入逻辑。
- `src/error.rs`：公开的 `Error` / `ErrorKind` / `Result`。
- `src/main.rs`：只读 `osynic-osudb-cli` 二进制（`inspect`/`beatmaps`/`collections`/`scores`/
  `replay`/`validate`/`export`/`interactive`）；`--json` 为脚本/Agent 的稳定接口。CLI 依赖仅在宿主
  target 启用，不要给 wasm32 引入 `clap`。
- `src/wasm.rs`：仅在同时启用 `wasm` 与 `export` feature 时编译的 WASM wrapper。
- `wasm/`：同一 Cargo workspace 中的 WASM 发布 crate（`publish = false`，只用于 npm 包）；
  `wasm/examples/` 是 Vue 示例；`wasm/pkg/` 是**生成物**。
- `tests/`：离线集成测试；`tests/common/mod.rs` 构造合成样本，不依赖真实 `osu!.db`。
- `README_EN.md` 通过 `#![doc = include_str!("../README_EN.md")]` 成为 crate 文档，其中的
  Rust 示例必须是能编译的 `no_run` doctest，不要改回 `ignore`。

## 必须遵守的不变量

1. **读写必须成对修改。** `read.rs` 与 `write.rs` 共用格式常量
   (`CHANGE_20140609`、`CHANGE_20191106`、`CHANGE_20250107`)。修改字段顺序、标签、
   宽度或版本分界时，必须检查两个方向，并为边界前后的版本增加或更新往返测试。
2. **`from_bytes` 必须完整消费输入。** 截断、尾随字节、非法标签、溢出长度应返回 `Err`，
   不 panic。低层 `IResult` 解析器保留剩余切片语义。
3. **不要信任输入中的长度。** 不得使用未受约束的 `Vec::with_capacity(len as usize)`；
   新循环需沿用“以剩余字节数为容量上界”等安全做法。
4. **公开错误类型不要 panic。** 返回 `Error`；测试中可以使用 `expect`，库代码不要新增
   对不可信数据的 `unwrap()`。
5. **保持 WASM 类型诚实。** 时间类型统一使用 `jiff::Timestamp`（不要重新引入 chrono）；
   `toObject()` 经 `serde_wasm_bindgen` 序列化：时间字段是 RFC 3339 字符串，`Option` 是
   `null`（必须经 `to_js_object` 的 missing-as-null serializer，不能用默认会产出 `undefined`
   的 `to_value`）。改字段类型时同步 `tsify` 注解、示例、`wasm/README*.md` 与
   `wasm/tests/contract.test.mjs`；`tests/wasm_fixtures.rs` 保证提交的契约 fixture 与生成器同步。
6. **不要提交私人数据或生成物。** 根目录 `osu!.db`、`archive/`、`target/`、
   `wasm/target/`、`wasm/pkg/` 不进入 Git。不要为了测试把真实数据库加入仓库；
   把最小化合成输入写入 `tests/`。
7. **路径写入必须安全。** `OsuDB::save` / `ScoresDB::save` / `CollectionDB::to_file` /
   `Replay::save` 必须保持“完整序列化 → 同目录临时文件 → flush/sync → rename”的顺序，
   失败时保留旧文件并清理临时文件；不要改回直接 `File::create`。`to_writer` 只提供低层流式
   写入，不承诺 flush/close 或原子替换。相关测试在 `tests/write_safety.rs`。

## 常用命令

从仓库根目录运行：

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --all-features --locked -- -D warnings
cargo test --workspace --all-features --locked
cargo check -p osynic-osudb --locked --target wasm32-unknown-unknown
RUSTDOCFLAGS="-D warnings" cargo doc -p osynic_osudb --no-deps --all-features --locked
node --test scripts/release-tools.test.mjs
```

设置 `WASM_PKG_DIR` 指向 `wasm-pack build wasm --release --target nodejs ...` 的输出目录后，
运行 `node --test wasm/tests/contract.test.mjs` 验证 JS 侧的 `null` / RFC 3339 契约。

本地快速验证至少运行 fmt、clippy、test；修改 `wasm/` 或 `src/wasm.rs` 时再加 WASM
目标检查。仓库声明的 MSRV 是 Rust 1.85.0；CI 也会验证该工具链。添加依赖前检查其 MSRV。

整个 workspace 共用根目录 `Cargo.lock`，`wasm/` 不再维护独立锁文件。依赖升级时运行：

```bash
cargo update
```

版本发布只能走人工确认的 [发布流程](RELEASING.md)：先准备并合并版本 PR，再由维护者在
GitHub Actions 手动指定版本并批准 `release` environment；不要在本地手动执行
`cargo publish` 或 `npm publish` 绕过审核、Tag 和可恢复性检查。
手动触发优先使用 `node scripts/trigger-release.mjs <version>`（默认 dry-run）；
只有维护者明确要真实发布时才传 `--live`，且仍不得自动批准 environment 或绕过 Review。

## 测试策略

- 使用 `tests/common/mod.rs` 的构造器和 `to_writer` 生成样本，再调用公开读取 API。
- 新格式分支至少覆盖：解析、写入后读回、空列表/`None`、截断、尾随垃圾。
- 不引入默认 ignored 的测试，不依赖网络、当前日期、本机路径或 `osu!.db`。
- `tests/robustness.rs` 中的截断前缀测试会遍历每个字节前缀，新的样本应保持体积小。
- 修改 bug 时优先先写能复现的测试，再修复实现。
- CLI 行为由 `tests/cli.rs` 通过真实子进程覆盖；修改命令参数、JSON 键或退出码时同步更新测试与
  README 的 CLI 约定，避免仅测内部函数而漏掉实际命令行。
- `tests/time.rs` 覆盖 Windows ticks/epoch/越界语义；`tests/write_safety.rs` 覆盖安全替换和失败
  清理；`tests/wasm_fixtures.rs` + `wasm/tests/contract.test.mjs` 覆盖 WASM JS 契约。
- 交互菜单仅用于人类 TTY（无参数 TTY 或 `interactive`）；普通带参数命令与 `--json` 永不提示，
  非 TTY 的 `interactive` 必须快速失败。不要给普通子命令增加确认/等待输入，避免阻塞 Agent。

## 工作方式

- 先检查 `git status`；不要覆盖或丢弃用户未提交的改动。提交时只 stage 本任务文件。
- 一个逻辑改动一个提交；提交/PR 描述中引用关联 Issue（如 `Fixes #1`）。
- 提交前查看 `git diff --check` 与完整 `git diff --stat`，推送后确认 CI 结果。
- 文档以实际 API 和可复现命令为准；不要加入未经测量的性能数字、绝对兼容性声明或
  已失效服务链接。
- 不要手工编辑 `wasm/pkg/` 下的生成文件；通过 `wasm-pack build` 重新生成。
- `scripts/` 下的发布检查必须有 `node --test scripts/release-tools.test.mjs` 覆盖；修改发布
  工作流时保持“仅 workflow_dispatch + `release` environment 人工审批”的闸门，不添加 push
  自动发布或长期 registry Token。
