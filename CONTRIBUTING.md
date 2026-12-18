# Contributing to Osynic Osudb

感谢你愿意改进这个项目。本文覆盖开发环境、质量门禁和提交要求；使用编码 Agent 时也请先读
[AGENTS.md](AGENTS.md)。

## 开发环境

- Rust 1.85.0 或更高版本（项目 MSRV 为 1.85.0）。
- 可选：`wasm32-unknown-unknown` target 与 `wasm-pack`，用于构建 WASM。
- 可选：Node.js 与 npm，用于运行 `wasm/examples/` 示例。

```bash
git clone https://github.com/Osynicite/osynic_osudb.git
cd osynic_osudb
git switch -c fix/short-description
```

## 提交前检查

在仓库根目录执行，CI 使用同一组命令：

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --all-features --locked -- -D warnings
cargo test --workspace --all-features --locked
cargo check -p osynic-osudb --locked --target wasm32-unknown-unknown
node --test scripts/release-tools.test.mjs
```

如果修改了 `wasm/README*.md` 或 `src/wasm.rs`，还应构建 WASM 包并检查生成的类型定义：

```bash
rustup target add wasm32-unknown-unknown
# 仅在未安装时运行：cargo install wasm-pack
cd wasm
wasm-pack build --release --target bundler --out-dir pkg --scope osynicite
```

`wasm/pkg/` 是忽略的生成目录，不要提交其中文件或手工修改 `.d.ts`。

## 测试与夹具

- 新功能或 bug 修复必须带测试；测试放在 `tests/`，用 Rust 内置测试运行。
- 优先基于 `tests/common/mod.rs` 构造最小合成样本，不依赖真实 `osu!.db`、网络或游戏安装。
- 真实数据库可能包含玩家名、本地路径和个人成绩，**不要**把它作为 Issue 附件、测试夹具或提交内容。
- 需要报告解析问题时，可手写最小字节序列，或用脚本生成脱敏夹具并说明生成方式。
- 涉及格式版本时，覆盖变更分界前后，并同时验证读取与写回。

## 发布版本

发布必须由维护者人工指定版本并经过 `release` environment 审批，**普通 PR 合并不会发布**。
版本准备、`workflow_dispatch` 试跑/正式发布、registry 配置与失败恢复步骤统一见
[RELEASING.md](RELEASING.md)。不要直接在本地执行 `cargo publish` 或 `npm publish`。
准备并合并版本 PR 后，推荐使用 `node scripts/trigger-release.mjs 0.1.6` 做只读试跑，
确认后显式运行 `node scripts/trigger-release.mjs 0.1.6 --live`，再到 GitHub 批准
`release` environment；脚本默认 dry-run 且绝不自动审批。
`wasm/` 通过 Cargo workspace 继承根 `[workspace.package]` 的版本；只需维护根版本号和根
`Cargo.lock`，不要再创建嵌套锁文件。

## 报告 Issue

使用仓库的 Issue 表单，尽量包含：

1. 复现所用的 crate 版本 / commit、Rust 或浏览器环境；
2. 出错的文件类型与格式版本（如 `OsuDB.version`）；
3. 最小输入、复现步骤、预期结果与实际错误；
4. 已尝试的排查方式。不要提供个人数据库原文。

安全敏感问题如果涉及未公开的个人数据处理缺陷，请先只描述必要信息，避免公开可定位的个人数据。

## Pull Request

- 一个 PR 聚焦一个主题，并在描述中写 `Fixes #<issue>` / `Closes #<issue>`。
- 说明行为变化、兼容性影响以及你执行过的验证命令。
- 涉及二进制格式时，确认读写两侧、测试和文档一起更新。
- 保持现有公共 API 的兼容性；如必须破坏兼容，明确写在 PR 描述和 `CHANGELOG.md` 中。
- 等待 `Format, lint and test`、`WASM crate target check` 和 `Minimum supported Rust version`
  三个 CI 任务通过后再合并。

## 代码风格

- 运行 `cargo fmt`，不手工争论格式。
- 面向不可信输入返回 `Error`，避免 panics 和未约束的大额预分配。
- 新增公开类型/函数应有简洁 rustdoc；注释解释原因而非复述代码。
- 不提交性能数字，除非附带可复现的基准方法和环境说明。

## License

提交贡献即表示你同意按仓库的 [MIT License](LICENSE) 授权你的贡献。上游 `osu-db` 的
Unlicense 文本位于 [licenses/LICENSE-osu-db](licenses/LICENSE-osu-db)。
