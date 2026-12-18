# Osynic Osudb

[![CI](https://github.com/Osynicite/osynic_osudb/actions/workflows/ci.yml/badge.svg)](https://github.com/Osynicite/osynic_osudb/actions/workflows/ci.yml)
[![crates.io](https://img.shields.io/crates/v/osynic_osudb)](https://crates.io/crates/osynic_osudb)
[![docs.rs](https://img.shields.io/docsrs/osynic_osudb)](https://docs.rs/osynic_osudb)
[![npm](https://img.shields.io/npm/v/@osynicite/osynic-osudb)](https://www.npmjs.com/package/@osynicite/osynic-osudb)
[![npm downloads](https://img.shields.io/npm/dm/@osynicite/osynic-osudb)](https://www.npmjs.com/package/@osynicite/osynic-osudb)
[![MIT License](https://img.shields.io/badge/license-MIT-green.svg)](LICENSE)

English · [中文](README.md)

`osynic_osudb` is a Rust library for reading and writing local osu! database files.
It is a refactor of [osu-db](https://crates.io/crates/osu-db) and also ships
WebAssembly bindings for browser-based parsing.

## Supported formats

| File | Rust | WebAssembly | Notes |
| --- | --- | --- | --- |
| `osu!.db` | Read / write | Read | Beatmap listing; layout depends on the format version |
| `collection.db` | Read / write | Read | Collections and beatmap hash lists |
| `scores.db` | Read / write | Read | Local scores; replay input data is not embedded in this file |
| Standalone `.osr` | Read / write | Not bound | Includes the XZ-compressed input stream |

The code has explicit branches for the `20140609`, `20191106`, and `20250107`
format changes. Client builds or private extensions that are not covered by the
test fixtures are not guaranteed to work. Parsing a file is not a claim of
complete support for every osu! database variant.

The WebAssembly bindings currently expose read-only parsing and conversion to
plain JavaScript objects. They do not expose writing.

## Installation

```toml
[dependencies]
osynic_osudb = "0.1.6"
```

Rust 1.85 or newer is required (edition 2024).

## Rust quick start

The example below only reads metadata and does not modify the database:

```rust,no_run
use osynic_osudb::prelude::OsuDB;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let db = OsuDB::from_file("osu!.db")?;
    println!("format version: {}", db.version);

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
        println!("  first osu!standard star rating entry: {stars:?}");
    }

    Ok(())
}
```

Runnable examples live in `examples/`:

```bash
cargo run --example advanced
```

This example reads `osu!.db` from the current directory. A real database contains
personal data and must not be committed to the repository.

## WebAssembly quick start

The npm package is `@osynicite/osynic-osudb`. The generated package currently
targets bundlers such as Vite:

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

`toObject()` returns a plain JavaScript object. `DateTime<Utc>` fields serialize
as RFC 3339 strings and can be passed to `new Date(value)`. See the
[WASM documentation](wasm/README_EN.md) for the exported bindings, error handling,
and build instructions.

## Parsing and writing rules

- `from_bytes` requires the whole input to be consumed. Truncated input, trailing
  bytes, invalid tags, and overflowing length encodings return an error.
- Low-level parsers such as `io::read::osudb` still return nom's remaining slice
  for streaming use cases.
- Writers select the layout from `OsuDB.version`. A round-trip after mutating an
  entity is semantically equal, not necessarily byte-for-byte identical.
- All public parse/write operations return `osynic_osudb::error::Error`.

## Development

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --all-features --locked -- -D warnings
cargo test --workspace --all-features --locked
cargo check -p osynic-osudb --locked --target wasm32-unknown-unknown
node --test scripts/release-tools.test.mjs
```

- Contribution workflow: [CONTRIBUTING.md](CONTRIBUTING.md)
- Release process: [RELEASING.md](RELEASING.md)
- Coding-agent guide: [AGENTS.md](AGENTS.md)
- Release notes: [CHANGELOG.md](CHANGELOG.md)
- Rust API docs: [docs.rs/osynic_osudb](https://docs.rs/osynic_osudb)

## Credits and license

This project is a refactor of [osu-db](https://crates.io/crates/osu-db); thanks
to its authors. The upstream Unlicense text is available at
[licenses/LICENSE-osu-db](licenses/LICENSE-osu-db).

This project is licensed under the [MIT License](LICENSE).
