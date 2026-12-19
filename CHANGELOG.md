# Change Log

## [0.1.8] - 2026-12-19

### Changed

- **Breaking:** 公开时间字段从 `chrono::DateTime<Utc>` 迁移为 `jiff::Timestamp`，移除
  `chrono` 依赖。`windows_ticks_to_datetime` / `datetime` 现在使用 `Timestamp`，ticks 超出
  jiff 可表示范围时返回错误，不再回绕；写入保持 100ns 精度，year 1 之前仍夹到 0。
  WASM/JSON 时间序列化仍为 RFC 3339 字符串。
- `OsuDB::save`、`ScoresDB::save`、`CollectionDB::to_file` 和 `Replay::save` 改为安全写入：
  完整序列化后写入同目录临时文件，显式 flush + sync，再替换目标；失败保留原文件并清理临时文件。
  `to_writer` 仍是低层流式接口，不负责 flush/close。

### Fixed

- 修复 WASM `toObject()` 将 `Option::None` 序列化为 `undefined` 的问题；现在输出真正的 `null`，
  与生成的 TypeScript 声明及文档一致（可空时间仍是 `string | null`）。

### Added

- 增加 Windows CI、WASM Node 契约测试 CI、rustdoc `-D warnings` 门禁和 docs.rs all-features 元数据；
  新增 `MIGRATION.md`（0.1.7 → 0.1.8），并配置 cargo / GitHub Actions / wasm 示例 npm 的每周
  Dependabot 分组更新。

## [0.1.7] - 2026-12-19

### Added

- 新增只读 CLI 二进制 `osynic-osudb-cli`：`inspect`、`beatmaps`、`collections`、`scores`、
  `replay`、`validate`、`export`；支持自动格式识别、筛选/分页、稳定 `--json` 输出、
  非零错误退出码、防止覆盖输入/已有输出文件，以及 CLI 集成测试。
- CLI 增加面向人类的 `interactive` 引导菜单：无参数终端自动进入，按当前目录识别并选择
  文件，默认值/返回/退出清晰；带参数或 `--json` 的调用永不提示，非 TTY 不阻塞。
  为 `beatmaps` 增加 `--search` 跨 artist/title/creator 搜索。

## [0.1.6] - 2026-12-18

### Fixed

- 修复 `OsuDB` 星数写入重复标签/值的问题，覆盖 `20250107` 前后的格式分支，并保证谱面数据可以写后读回。
- `from_bytes` 现在要求完整消费输入；截断文件、尾随数据和非法动作流会返回错误，不再静默忽略剩余数据。
- 使用可检查的 ULEB128 解码并按剩余输入限制预分配，避免畸形长度字段触发的溢出或大额内存请求。
- 清理过时的 `tsify` ABI 属性与 `Bit` helper 命名冲突，使 `clippy -D warnings` 通过。
- 修正 WASM 生成类型：可空/非可空时间分别为 `string | null` / `string`，与实际 `toObject()` 输出一致。
- 修复 WASM 示例的类型错误、星数列、总时长字段及不兼容的 Vite 插件；示例改为依赖本地生成的包。

### Added

- 离线测试套件：数据库与回放往返、版本分支、畸形输入、截断前缀、动作解析及位集合测试。
- CI 新增全目标 Clippy、测试、WASM 目标检查与 Rust 1.85.0 MSRV 任务。
- 重写中英文 README 与 WASM 文档，新增 `AGENTS.md`、`CONTRIBUTING.md`、Issue 表单与 PR 模板。
- 将根 crate 与 WASM crate 统一为单一 Cargo workspace/锁文件，并建立人工可控的
  crates.io + npm 发布流水线：手动指定版本、受保护的 `release` environment 审批、
  OIDC 发布、npm provenance、发布前校验、Tag/GitHub Release 与幂等恢复；提供默认
  dry-run、需显式 `--live` 的 `scripts/trigger-release.mjs` 手动触发脚本。

### Changed

- `from_bytes` 开始拒绝尾随字节；如果原本依赖宽松解析，请改用低层 `io::read` 解析函数。
- `io::bit::Bit` 的公开方法改为 `test_bit` / `assign_bit`，避免与未来标准库方法冲突。

## 0.0

### 0.0.11

- Upgrade dependency `nom` to `8.0.0`

### 0.0.13

- Support CHANGE_20250107 version of osu!db
  - The main change is the logic of the star_rating part
  - 0d -> 0c
  - double -> float

### 0.0.15

- Refer to the fix method of [fix(Listing): support breaking format change 20250107](https://github.com/kovaxis/osu-db/pull/5), adjusted the existing code

## 0.1

### 0.1.5

- Add `Unused` enum variant to `RankedStatus` to handle unused status values in osu! database files.
