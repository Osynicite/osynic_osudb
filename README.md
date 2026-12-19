# Osynic Osudb

[![CI](https://github.com/Osynicite/osynic_osudb/actions/workflows/ci.yml/badge.svg)](https://github.com/Osynicite/osynic_osudb/actions/workflows/ci.yml)
[![crates.io](https://img.shields.io/crates/v/osynic_osudb)](https://crates.io/crates/osynic_osudb)
[![docs.rs](https://img.shields.io/docsrs/osynic_osudb)](https://docs.rs/osynic_osudb)
[![npm](https://img.shields.io/npm/v/@osynicite/osynic-osudb)](https://www.npmjs.com/package/@osynicite/osynic-osudb)
[![npm downloads](https://img.shields.io/npm/dm/@osynicite/osynic-osudb)](https://www.npmjs.com/package/@osynicite/osynic-osudb)
[![MIT License](https://img.shields.io/badge/license-MIT-green.svg)](LICENSE)

[English](README_EN.md) · 中文

`osynic_osudb` 是一个用于解析和写入 osu! 本地数据库文件的 Rust 库，基于
[osu-db](https://crates.io/crates/osu-db) 重构，并提供浏览器端使用的 WebAssembly 绑定。

## 支持范围

| 文件 | Rust | WebAssembly | 说明 |
| --- | --- | --- | --- |
| `osu!.db` | 读取 / 写入 | 读取 | 谱面列表数据库，按格式版本区分字段 |
| `collection.db` | 读取 / 写入 | 读取 | 收藏夹及谱面哈希列表 |
| `scores.db` | 读取 / 写入 | 读取 | 本地成绩；回放轨迹不内嵌在此文件中 |
| 独立 `.osr` 回放 | 读取 / 写入 | 未绑定 | 包含经 XZ 压缩的轨迹数据 |

库中显式处理了 `20140609`、`20191106` 和 `20250107` 三个格式变更点。没有测试夹具
覆盖的客户端版本或私有扩展不能保证兼容；不要把“可解析”理解为 osu! 格式的完整规范。

WebAssembly 绑定目前只暴露读取/转换为 JavaScript 对象的接口，不提供写入。

## 安装

```toml
[dependencies]
osynic_osudb = "0.1.8"
```

要求 Rust 1.85 及以上（edition 2024）。

## Rust 快速开始

下面的示例只读取元数据，不修改数据库文件：

```rust,no_run
use osynic_osudb::prelude::OsuDB;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let db = OsuDB::from_file("osu!.db")?;
    println!("格式版本: {}", db.version);

    for beatmap in db.beatmaps.iter().take(3) {
        let artist = beatmap
            .artist_unicode
            .as_deref()
            .or(beatmap.artist_ascii.as_deref())
            .unwrap_or("Unknown artist");
        let title = beatmap
            .title_unicode
            .as_deref()
            .or(beatmap.title_ascii.as_deref())
            .unwrap_or("Unknown title");
        let stars = beatmap
            .std_ratings
            .first()
            .map(|(_, rating)| *rating);

        println!("{artist} - {title} [AR {}]", beatmap.approach_rate);
        println!("  第一组 osu!standard 星数: {stars:?}");
    }

    Ok(())
}
```

可运行示例位于 `examples/`：

```bash
cargo run --example advanced
```

该示例默认读取当前目录下的 `osu!.db`。真实数据库包含个人信息，不应提交到仓库。

## WebAssembly 快速开始

npm 包名为 `@osynicite/osynic-osudb`，当前生成的包面向 Vite 等 bundler 目标：

```bash
npm install @osynicite/osynic-osudb
```

```ts
import { OsuDB } from '@osynicite/osynic-osudb';

const bytes = new Uint8Array(await file.arrayBuffer());
const db = OsuDB.fromUint8Array(bytes);

try {
  const data = db.toObject();
  console.log(`version=${data.version}, beatmaps=${data.beatmaps.length}`);
} finally {
  db.free();
}
```

`toObject()` 返回普通 JavaScript 对象；`jiff::Timestamp` 字段序列化为 RFC 3339
字符串，可交给 `new Date(value)`。完整绑定、错误处理和构建方式见
[WASM 文档](wasm/README.md)。

## 命令行工具

项目提供只读命令行工具 `osynic-osudb-cli`，适合终端使用，也适合由脚本或 Agent 以
非交互方式调用。它支持 `osu!.db`、`collection.db`、`scores.db` 和独立 `.osr`，不会修改
输入文件。

从当前源码安装：

```bash
cargo install --path . --locked --bin osynic-osudb-cli
```

在包含此二进制的新版本发布到 crates.io 后，也可以直接安装：

```bash
cargo install osynic_osudb --locked --bin osynic-osudb-cli
```

常用命令：

```bash
# 人类可读总览
osynic-osudb-cli inspect osu!.db

# 所有命令都支持 --json，stdout 只输出稳定 JSON
osynic-osudb-cli --json inspect collection.db
osynic-osudb-cli --json beatmaps osu!.db --mode mania --artist ClariS --min-stars 4 --limit 20
osynic-osudb-cli --json collections collection.db --hashes
osynic-osudb-cli --json scores scores.db --limit 10 --limit-scores 5
osynic-osudb-cli --json replay sample.osr --limit 20
osynic-osudb-cli --json validate osu!.db
osynic-osudb-cli export osu!.db --output beatmaps.json --pretty
osynic-osudb-cli interactive
osynic-osudb-cli --help
```

### 交互模式（面向人类）

在真实终端中直接运行不带参数的 `osynic-osudb-cli`，或显式执行
`osynic-osudb-cli interactive`，会进入简洁的引导菜单：自动列出当前目录里可识别的
`osu!.db`、`collection.db`、`scores.db` 与 `.osr`，按编号选择文件，再按提示选择操作与
少量选项（都有默认值，直接回车即可）。菜单支持返回上级（`b`）、退出（`0`/`q`），
单个文件出错不会退出整个会话。

- 查看概览 / 校验：选择文件即可。
- 浏览谱面：提示模式、最低星数、文本过滤和显示条数（默认 20）。
- 浏览收藏：询问是否显示哈希；浏览成绩：询问谱面组数与每组条数；查看回放：询问动作条数。
- 导出 JSON：给出默认输出路径，若文件已存在会先询问是否覆盖；不会覆盖输入文件。
- 只有 `interactive` 或“无参数 + 终端”会提问。**带任何子命令/参数的调用、`--json` 调用绝不进入提示**；stdin/stdout 非终端时不会等待输入，`interactive` 会立即报错退出，避免阻塞脚本或 Agent。

约定：

- `inspect` 按文件名或内容自动识别格式；未知文件名或内容存在歧义时使用 `--type osu|collection|scores|replay`。
- `beatmaps` 支持 `--mode`、`--artist`、`--title`、`--creator`、`--search`（同时搜索艺术家/标题/谱师）、`--min-stars`、`--offset` 与 `--limit`；`--limit 0` 表示不截断。
- `collections` 的 `--hashes` 会包含全部谱面哈希；`scores` 的 `--limit` 控制谱面组数，`--limit-scores` 控制每组输出成绩数。
- `validate` 只输出校验结果；解析失败时退出码为非零，错误写入 stderr。命令行参数错误由 clap 返回退出码 2，解析或 IO 错误返回 1。
- 普通命令不会改写输入数据库。`export` 输出完整实体的 JSON；不指定 `--output` 时写到 stdout，指定文件时默认拒绝覆盖已有文件（需显式 `--force`），并拒绝覆盖输入文件。
- `--json` 输出不夹杂日志或提示文字，便于 `jq` 或 Agent 直接解析。

## 解析与读写约定

- `from_bytes` 要求输入被完整消费；截断、尾随字节、非法标签或溢出的长度编码会返回错误。
- 低层解析函数（如 `io::read::osudb`）仍返回 nom 的剩余切片，供流式场景使用。
- 写入器按 `OsuDB.version` 选择字段布局。改变实体数据后，往返读写不保证字节级相同，但应保持语义相等。
- `save` / `to_file` 先完整序列化，再经同目录临时文件 flush、sync 后替换目标；失败会保留旧文件并清理临时文件。
  `to_writer` 是低层流式接口，不负责 flush/close，也不提供替换保证。
- 错误统一为 `osynic_osudb::error::Error`。

## 开发

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --all-features --locked -- -D warnings
cargo test --workspace --all-features --locked
cargo check -p osynic-osudb --locked --target wasm32-unknown-unknown
RUSTDOCFLAGS="-D warnings" cargo doc -p osynic_osudb --no-deps --all-features --locked
node --test scripts/release-tools.test.mjs
```

- 贡献流程：[CONTRIBUTING.md](CONTRIBUTING.md)
- 发布流程：[RELEASING.md](RELEASING.md)
- 0.1.8 迁移指南：[MIGRATION.md](MIGRATION.md)
- 编码 Agent 指引：[AGENTS.md](AGENTS.md)
- 变更记录：[CHANGELOG.md](CHANGELOG.md)
- Rust API：[docs.rs/osynic_osudb](https://docs.rs/osynic_osudb)

## 致谢与许可

项目基于 [osu-db](https://crates.io/crates/osu-db) 重构，感谢其作者。上游的
Unlicense 文本见 [licenses/LICENSE-osu-db](licenses/LICENSE-osu-db)。

本项目以 [MIT License](LICENSE) 开源。
