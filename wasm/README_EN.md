# Osynic Osudb for WebAssembly

[![npm](https://img.shields.io/npm/v/@osynicite/osynic-osudb)](https://www.npmjs.com/package/@osynicite/osynic-osudb)
[![npm downloads](https://img.shields.io/npm/dm/@osynicite/osynic-osudb)](https://www.npmjs.com/package/@osynicite/osynic-osudb)
[![MIT License](https://img.shields.io/badge/license-MIT-green.svg)](../LICENSE)

English · [中文](README.md) · [Rust documentation](../README_EN.md)

These are the WebAssembly bindings for `osynic_osudb`. The current bindings are
**read-only**: they parse databases and do not write files.

## Capabilities

| Class | Input | Result |
| --- | --- | --- |
| `OsuDB` | `osu!.db` bytes | `version`, `player_name`, `beatmaps`, and related fields |
| `ScoresDB` | `scores.db` bytes | `version` and `beatmaps: Scores[]` |
| `CollectionDB` | `collection.db` bytes | `version` and `collections: Collection[]` |
| `getVersionConstants()` | none | package name, version, and description |

Standalone `.osr` replays are supported by the Rust API, but no WASM wrapper is
currently exported; writing is not exposed either. The generated package targets
bundlers that understand static `*.wasm` imports (such as Vite). Importing it
directly in a Node.js process without a WASM loader is not supported.

## Installation

```bash
npm install @osynicite/osynic-osudb
```

## Usage

```ts
import { OsuDB, CollectionDB } from '@osynicite/osynic-osudb';
import type { OsuDB as OsuDBData } from '@osynicite/osynic-osudb';

async function readOsuDb(file: File) {
  const bytes = new Uint8Array(await file.arrayBuffer());
  const parsed = OsuDB.fromUint8Array(bytes); // or new OsuDB(bytes)

  try {
    const data = parsed.toObject() as OsuDBData;
    console.log(`version=${data.version}, beatmaps=${data.beatmaps.length}`);

    for (const beatmap of data.beatmaps.slice(0, 3)) {
      const artist = beatmap.artist_unicode ?? beatmap.artist_ascii ?? 'Unknown';
      const title = beatmap.title_unicode ?? beatmap.title_ascii ?? 'Unknown';
      console.log(`${artist} - ${title}`, beatmap.approach_rate);
    }
  } finally {
    parsed.free(); // release the object stored in WASM linear memory
  }
}

const collections = CollectionDB.fromUint8Array(bytes);
try {
  const data = collections.toObject();
  console.log(data.collections.length);
} finally {
  collections.free();
}
```

`ScoresDB` is parsed through `fromUint8Array(bytes)` or its constructor, followed
by `toObject()`. Its shape is
`{ version, beatmaps: [{ hash, scores: [...] }] }`, not an object keyed by hash.

### Data and type rules

- `toObject()` returns a plain JavaScript object, not a wrapper with field getters.
- Database timestamps are serialized as **RFC 3339 strings** (pass them to
  `new Date(beatmap.last_modified)`). Nullable timestamps have the type
  `string | null`, not `Date`.
- Call `free()` when finished with a successfully constructed wrapper; use
  `try/finally` or `using`.
- Parse failures throw JavaScript exceptions whose messages contain
  `Failed to parse OsuDB`, `ScoresDB`, or `CollectionDB` plus the underlying
  error. Input must contain the entire database byte stream; trailing bytes and
  truncation are rejected.
- `getVersionConstants()` returns a Map with `name`, `version`, and `description`.

## Vite configuration reference

If your bundler does not handle WASM inside dependencies automatically, use:

```ts
// vite.config.ts
import { defineConfig } from 'vite';
import vue from '@vitejs/plugin-vue';
import wasm from 'vite-plugin-wasm';

export default defineConfig({
  plugins: [wasm(), vue()],
  optimizeDeps: {
    exclude: ['@osynicite/osynic-osudb'],
  },
});
```

## Building from source

```bash
rustup target add wasm32-unknown-unknown
cargo install wasm-pack   # if it is not installed yet

cd wasm
wasm-pack build --release --target bundler --out-dir pkg --scope osynicite
```

- Generated files under `wasm/pkg/` are build artifacts. Do not edit or commit them.
- Quick compile check from the repository root:

```bash
cargo check --manifest-path wasm/Cargo.toml --locked --target wasm32-unknown-unknown
```

- The sample app lives in `wasm/examples/`. Build `wasm/pkg/` first, then install
  its dependencies and run `npm run dev` from that directory.

## Known limitations

- The bindings are parsing-only; use the Rust API for writing.
- Parsing allocates memory in proportion to the input. For untrusted files, run
  the parser in a Web Worker and enforce your own upload-size and timeout limits;
  this crate does not provide a streaming API.
- The parser follows the documented `osu!.db` layout; not every osu! client
  version has been verified against it.

## License

This project is licensed under the [MIT License](../LICENSE). The upstream
`osu-db` Unlicense is available at
[licenses/LICENSE-osu-db](../licenses/LICENSE-osu-db).
