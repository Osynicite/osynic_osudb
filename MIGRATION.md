# Migrating to 0.1.8

0.1.8 contains three changes that are visible to library, WASM, and CLI users.

## Time types: `chrono` to `jiff`

Public time values are now `jiff::Timestamp` instead of
`chrono::DateTime<Utc>`:

- `Beatmap.last_modified`, `last_played`, `last_online_check`
- `OsuDB.unban_date`
- `Replay.timestamp`

Replace `chrono::{DateTime, Utc}` with `jiff::Timestamp` and use
`Timestamp::now()` instead of `Utc::now()`. The `Timestamp` Display value is
still an RFC 3339 UTC string, so JSON output and the WASM `string` /
`string | null` types are unchanged.

Windows ticks are still 100ns units since `0001-01-01T00:00:00Z`, but two helper
signatures changed:

```rust
// before (chrono)
// windows_ticks_to_datetime(ticks) -> DateTime<Utc>
// after (jiff)
windows_ticks_to_datetime(ticks) -> Result<jiff::Timestamp, jiff::Error>
```

- `datetime(bytes)` now returns `jiff::Timestamp` and rejects ticks outside
  jiff's range as a parse error.
- `datetime_to_windows_ticks(&Timestamp) -> u64` keeps the old precision rules:
  truncate below 100ns and clamp timestamps before year 1 to zero.
- Use `?` (or handle `jiff::Error`) after `windows_ticks_to_datetime`.

Reading and writing database files still produces the same on-disk format.

## WASM `Option::None` is now `null`

`toObject()` now serializes `Option::None` as JavaScript `null`, matching the
generated TypeScript declarations and the WASM documentation. Previously
`None` appeared as `undefined`, even though the declared types said
`string | null`.

If JavaScript code used strict checks such as `value === undefined`, update it
to `value === null` (or `value == null` if both are acceptable).

## Safer `save` / `to_file`

The path-based writers (`OsuDB::save`, `ScoresDB::save`,
`CollectionDB::to_file`, `Replay::save`) now serialize the complete payload,
write a same-directory temporary file, flush and sync it, and rename it over
the destination. A serialization or file operation failure leaves the existing
file untouched and removes the temporary file.

`to_writer` remains a low-level streaming API and does not flush or close the
caller's writer; it does not gain the atomic replacement guarantee.
