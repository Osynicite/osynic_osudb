# Osynic Osudb

[![CI](https://github.com/Osynicite/osynic_osudb/actions/workflows/ci.yml/badge.svg)](https://github.com/Osynicite/osynic_osudb/actions/workflows/ci.yml)
[![crates.io](https://img.shields.io/crates/v/osynic_osudb)](https://crates.io/crates/osynic_osudb)
[![docs.rs](https://img.shields.io/docsrs/osynic_osudb)](https://docs.rs/osynic_osudb)
[![npm](https://img.shields.io/npm/v/@osynicite/osynic-osudb)](https://www.npmjs.com/package/@osynicite/osynic-osudb)
[![npm downloads](https://img.shields.io/npm/dm/@osynicite/osynic-osudb)](https://www.npmjs.com/package/@osynicite/osynic-osudb)
[![MIT License](https://img.shields.io/badge/license-MIT-green.svg)](https://github.com/Osynicite/osynic_osudb/blob/master/LICENSE)

English · [中文](https://github.com/Osynicite/osynic_osudb/blob/master/README.md)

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
osynic_osudb = "0.1.8"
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

`toObject()` returns a plain JavaScript object. `jiff::Timestamp` fields serialize
as RFC 3339 strings and can be passed to `new Date(value)`. See the
[WASM documentation](https://github.com/Osynicite/osynic_osudb/blob/master/wasm/README_EN.md) for the exported bindings, error handling,
and build instructions.

## Command-line interface

The repository also ships a read-only `osynic-osudb-cli` binary for terminal,
script, and agent use. It reads `osu!.db`, `collection.db`, `scores.db`, and
standalone `.osr` files without modifying the input database.

Install from this checkout:

```bash
cargo install --path . --locked --bin osynic-osudb-cli
```

After a crates.io release contains the binary, it can also be installed with:

```bash
cargo install osynic_osudb --locked --bin osynic-osudb-cli
```

Examples:

```bash
# Human-readable overview
osynic-osudb-cli inspect osu!.db

# Every command supports --json; stdout contains only stable JSON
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

### Interactive mode for humans

Run `osynic-osudb-cli` with no arguments in a real terminal, or run
`osynic-osudb-cli interactive`, to open a small guided menu. It lists recognizable
`osu!.db`, `collection.db`, `scores.db`, and `.osr` files in the current folder;
pick one by number, then answer only the options for that action (every option has
a default, so Enter accepts it). Use `b` to go back or `0`/`q` to exit; an error
for one file returns to the menu instead of closing the session.

- Inspect or validate: just pick a file.
- Browse beatmaps: optional mode, minimum stars, text search, and a display limit (default 20).
- Collections, scores, replay: ask only for hashes, group/score limits, or action count as relevant.
- Export JSON: proposes an output filename; an existing file requires explicit confirmation, and the input file is never overwritten.
- Only `interactive` or “no arguments in a terminal” prompts. **Calls with any subcommand/arguments, and every `--json` call, never prompt.** When stdin or stdout is not a terminal, the CLI never waits for input; `interactive` fails immediately, so scripts and agents cannot hang.

Conventions:

- `inspect` detects the format from the filename or content. Use `--type osu|collection|scores|replay` when the filename is unknown or the content is ambiguous.
- `beatmaps` supports `--mode`, `--artist`, `--title`, `--creator`, `--search` (artist, title, or mapper), `--min-stars`, `--offset`, and `--limit`. `--limit 0` returns every remaining match.
- `collections --hashes` includes all hashes. For `scores`, `--limit` limits beatmap groups and `--limit-scores` limits scores per group.
- Parse and IO failures exit with code 1 and print to stderr; clap usage errors exit with code 2. `validate` fails on invalid input.
- Read commands never modify the input database. `export` writes the complete entity tree as JSON; without `--output` it writes to stdout, and file output refuses to overwrite an existing file unless `--force` is passed. It also refuses to target the input file.
- `--json` stdout contains no logs or decorative text, so it can be piped directly into `jq` or an agent tool.

## Parsing and writing rules

- `from_bytes` requires the whole input to be consumed. Truncated input, trailing
  bytes, invalid tags, and overflowing length encodings return an error.
- Low-level parsers such as `io::read::osudb` still return nom's remaining slice
  for streaming use cases.
- Writers select the layout from `OsuDB.version`. A round-trip after mutating an
  entity is semantically equal, not necessarily byte-for-byte identical.
- `save` / `to_file` serialize the full payload first, then flush and sync a
  same-directory temporary file before replacing the destination; failures keep
  the old file and remove the temporary file. `to_writer` is a low-level
  streaming API and does not flush, close, or provide replacement guarantees.
- All public parse/write operations return `osynic_osudb::error::Error`.

## Development

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --all-features --locked -- -D warnings
cargo test --workspace --all-features --locked
cargo check -p osynic-osudb --locked --target wasm32-unknown-unknown
RUSTDOCFLAGS="-D warnings" cargo doc -p osynic_osudb --no-deps --all-features --locked
node --test scripts/release-tools.test.mjs
```

- Contribution workflow: [CONTRIBUTING.md](https://github.com/Osynicite/osynic_osudb/blob/master/CONTRIBUTING.md)
- Release process: [RELEASING.md](https://github.com/Osynicite/osynic_osudb/blob/master/RELEASING.md)
- Migration guide: [MIGRATION.md](https://github.com/Osynicite/osynic_osudb/blob/master/MIGRATION.md)
- Coding-agent guide: [AGENTS.md](https://github.com/Osynicite/osynic_osudb/blob/master/AGENTS.md)
- Release notes: [CHANGELOG.md](https://github.com/Osynicite/osynic_osudb/blob/master/CHANGELOG.md)
- Rust API docs: [docs.rs/osynic_osudb](https://docs.rs/osynic_osudb)

## Credits and license

This project is a refactor of [osu-db](https://crates.io/crates/osu-db); thanks
to its authors. The upstream Unlicense text is available at
[licenses/LICENSE-osu-db](https://github.com/Osynicite/osynic_osudb/blob/master/licenses/LICENSE-osu-db).

This project is licensed under the [MIT License](https://github.com/Osynicite/osynic_osudb/blob/master/LICENSE).
