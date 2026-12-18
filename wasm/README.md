# Osynic Osudb for WebAssembly

[![npm](https://img.shields.io/npm/v/@osynicite/osynic-osudb)](https://www.npmjs.com/package/@osynicite/osynic-osudb)
[![npm downloads](https://img.shields.io/npm/dm/@osynicite/osynic-osudb)](https://www.npmjs.com/package/@osynicite/osynic-osudb)
[![MIT License](https://img.shields.io/badge/license-MIT-green.svg)](../LICENSE)

[English](README_EN.md) · 中文 · [Rust 文档](../README.md)

这是 `osynic_osudb` 的 WebAssembly 绑定。当前绑定只负责**解析**，不会写入数据库。

## 能力

| 类 | 输入 | 结果 |
| --- | --- | --- |
| `OsuDB` | `osu!.db` 字节 | `version`、`player_name`、`beatmaps` 等 |
| `ScoresDB` | `scores.db` 字节 | `version`、`beatmaps: Scores[]` |
| `CollectionDB` | `collection.db` 字节 | `version`、`collections: Collection[]` |
| `getVersionConstants()` | 无 | 包名、版本、描述 |

独立 `.osr` 回放在 Rust API 中支持，但目前没有对应的 WASM 类，也没有写入接口。
当前生成的包面向支持静态 `*.wasm` 导入的 bundler（例如 Vite），不支持在没有
WASM 加载器的 Node.js 环境中直接 `import`。

## 安装

```bash
npm install @osynicite/osynic-osudb
```

## 使用

```ts
import { CollectionDB, OsuDB } from '@osynicite/osynic-osudb';
import type { OsuDB as OsuDBData } from '@osynicite/osynic-osudb';

async function readOsuDb(file: File) {
  const bytes = new Uint8Array(await file.arrayBuffer());
  const parsed = OsuDB.fromUint8Array(bytes); // 或 new OsuDB(bytes)

  try {
    const data = parsed.toObject() as OsuDBData;
    console.log(`version=${data.version}, beatmaps=${data.beatmaps.length}`);

    for (const beatmap of data.beatmaps.slice(0, 3)) {
      const artist = beatmap.artist_unicode ?? beatmap.artist_ascii ?? 'Unknown';
      const title = beatmap.title_unicode ?? beatmap.title_ascii ?? 'Unknown';
      console.log(`${artist} - ${title}`, beatmap.approach_rate);
    }
  } finally {
    parsed.free(); // 释放 WASM 线性内存中的对象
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

`ScoresDB` 同样通过 `fromUint8Array(bytes)` 或构造函数解析，再调用
`toObject()`；其结果是 `{ version, beatmaps: [{ hash, scores: [...] }] }`，不是以哈希为键的对象。

### 数据与类型约定

- `toObject()` 返回普通 JavaScript 对象，不是 Rust wrapper 的字段访问器。
- 数据库中的时间字段序列化为 **RFC 3339 字符串**（例如
  `new Date(beatmap.last_modified)`）；可空时间字段为 `string | null`，不是 `Date`。
- 成功构造的 wrapper 用完后应调用 `free()`；使用 `try/finally` 或 `using` 均可。
- 解析失败会抛出 JavaScript 异常，消息中包含 `Failed to parse OsuDB` / `ScoresDB` /
  `CollectionDB` 以及底层错误。输入必须是完整的数据库字节；尾随数据和截断都会失败。
- `getVersionConstants()` 返回包含 `name`、`version`、`description` 的 Map。

## Vite 配置参考

如果 bundler 不会自动处理依赖中的 WASM，可使用：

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

## 从源码构建

```bash
rustup target add wasm32-unknown-unknown
cargo install wasm-pack   # 如果尚未安装

cd wasm
wasm-pack build --release --target bundler --out-dir pkg --scope osynicite
```

- 生成的 `wasm/pkg/` 是构建产物，不应手工编辑或提交。
- 在仓库根目录做快速编译校验：

```bash
cargo check --manifest-path wasm/Cargo.toml --locked --target wasm32-unknown-unknown
```

- 示例工程位于 `wasm/examples/`；先构建 `wasm/pkg/`，再在其目录安装依赖并运行 `npm run dev`。

## 已知边界

- 绑定目前固定为只读解析；写入请使用 Rust API。
- 大文件解析会占用与文件大小相关的内存。对不可信文件，建议在 Web Worker 中运行，
  并自行限制上传大小与超时；本库不提供流式 API。
- 解析器以 `osu!.db` 的公开布局为依据，并非所有 osu! 客户端版本都经过验证。

## 许可

本项目以 [MIT License](../LICENSE) 开源；上游 `osu-db` 的 Unlicense 见
[licenses/LICENSE-osu-db](../licenses/LICENSE-osu-db)。
