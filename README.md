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
osynic_osudb = "0.1.6"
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

`toObject()` 返回普通 JavaScript 对象；`DateTime<Utc>` 字段序列化为 RFC 3339
字符串，可交给 `new Date(value)`。完整绑定、错误处理和构建方式见
[WASM 文档](wasm/README.md)。

## 解析与读写约定

- `from_bytes` 要求输入被完整消费；截断、尾随字节、非法标签或溢出的长度编码会返回错误。
- 低层解析函数（如 `io::read::osudb`）仍返回 nom 的剩余切片，供流式场景使用。
- 写入器按 `OsuDB.version` 选择字段布局。改变实体数据后，往返读写不保证字节级相同，但应保持语义相等。
- 错误统一为 `osynic_osudb::error::Error`。

## 开发

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --all-features --locked -- -D warnings
cargo test --workspace --all-features --locked
cargo check -p osynic-osudb --locked --target wasm32-unknown-unknown
node --test scripts/release-tools.test.mjs
```

- 贡献流程：[CONTRIBUTING.md](CONTRIBUTING.md)
- 发布流程：[RELEASING.md](RELEASING.md)
- 编码 Agent 指引：[AGENTS.md](AGENTS.md)
- 变更记录：[CHANGELOG.md](CHANGELOG.md)
- Rust API：[docs.rs/osynic_osudb](https://docs.rs/osynic_osudb)

## 致谢与许可

项目基于 [osu-db](https://crates.io/crates/osu-db) 重构，感谢其作者。上游的
Unlicense 文本见 [licenses/LICENSE-osu-db](licenses/LICENSE-osu-db)。

本项目以 [MIT License](LICENSE) 开源。
