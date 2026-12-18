# Osynic Osudb playground

使用 Vue 3、TypeScript、Vite 和本仓库生成的本地 WASM 包构建的 osu! 数据库查看器。
它演示了 `OsuDB`、`ScoresDB`、`CollectionDB` 的 `fromUint8Array` → `toObject` →
`free` 流程，不向服务端上传文件。

## 运行

先在 `wasm/` 目录生成包，然后安装本示例的依赖：

```bash
# 在仓库根目录
cd wasm
wasm-pack build --release --target bundler --out-dir pkg --scope osynicite

cd examples
npm install
npm run dev
```

`package.json` 通过 `file:../pkg` 引用本次构建的包；`wasm/pkg/` 是生成目录，不提交。
示例仅支持 `osu!.db`、`scores.db` 和 `collection.db` 的读取；`.osr` 回放尚未绑定。

## 检查

```bash
npm run build
```

生产构建输出位于 `dist/`，同样不应提交。请勿在浏览器中上传或分享包含个人信息的真实数据库。
